//! Any OpenAI-compatible chat completions endpoint, hosted or local.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use base64::Engine;
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;

use super::sse::SseParser;
use super::{Part, Role, Turn, snippet};

pub struct OpenAi {
    pub http: reqwest::Client,
    pub base_url: String,
    pub model: String,
    pub api_key_env: Option<String>,
    pub extra: BTreeMap<String, toml::Value>,
}

fn content(parts: &[Part]) -> Value {
    // Plain text stays a string: some servers only accept that form.
    if let [Part::Text(text)] = parts {
        return json!(text);
    }
    parts
        .iter()
        .map(|part| match part {
            Part::Text(text) => json!({"type": "text", "text": text}),
            other => {
                let (media_type, data) = other.image().expect("non-text parts are images");
                let encoded = base64::engine::general_purpose::STANDARD.encode(data.as_slice());
                json!({
                    "type": "image_url",
                    "image_url": {"url": format!("data:{media_type};base64,{encoded}")},
                })
            }
        })
        .collect()
}

impl OpenAi {
    pub fn body(&self, system: &str, turns: &[Turn]) -> Result<Value> {
        let mut messages = vec![json!({"role": "system", "content": system})];
        for turn in turns {
            messages.push(json!({
                "role": if turn.role == Role::User { "user" } else { "assistant" },
                "content": content(&turn.parts),
            }));
        }
        let mut body = json!({"model": self.model, "stream": true, "messages": messages});
        for (key, value) in &self.extra {
            body[key.as_str()] = serde_json::to_value(value)
                .with_context(|| format!("providers extra.{key} is not valid JSON"))?;
        }
        Ok(body)
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{path}", self.base_url.trim_end_matches('/'))
    }

    fn key(&self) -> Result<Option<String>> {
        let Some(name) = &self.api_key_env else {
            return Ok(None);
        };
        match crate::config::env_var(name) {
            Some(key) => Ok(Some(key)),
            None => bail!("{name} is not set"),
        }
    }

    /// What the service says about its models. A key that is named and not
    /// set is an error before anything is asked.
    pub async fn models(&self) -> Result<Value> {
        let mut request = self.http.get(self.url("models"));
        if let Some(key) = self.key()? {
            super::guard_key(&self.base_url)?;
            request = request.bearer_auth(key);
        }
        super::model_list(request).await
    }

    pub async fn prewarm(&self) {
        let _ = self.http.get(self.url("models")).send().await;
    }

    pub async fn stream(
        &self,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<()> {
        let mut request = self
            .http
            .post(self.url("chat/completions"))
            .json(&self.body(system, turns)?);
        if let Some(key) = self.key()? {
            super::guard_key(&self.base_url)?;
            request = request.bearer_auth(key);
        }
        let response = request
            .send()
            .await
            .with_context(|| format!("could not reach {}", self.base_url))?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            bail!("{} returned {status}: {}", self.base_url, snippet(&body));
        }

        let mut parser = SseParser::default();
        let mut bytes = response.bytes_stream();
        while let Some(chunk) = bytes.next().await {
            let chunk = chunk.context("the model stream broke off")?;
            for data in parser.push(&chunk) {
                match read_event(&data)? {
                    Event::Text(text) => {
                        if out.send(text).is_err() {
                            return Ok(());
                        }
                    }
                    Event::Stop => return Ok(()),
                    Event::Other => {}
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub enum Event {
    Text(String),
    Stop,
    Other,
}

pub fn read_event(data: &str) -> Result<Event> {
    if data.trim() == "[DONE]" {
        return Ok(Event::Stop);
    }
    let Ok(event) = serde_json::from_str::<Value>(data) else {
        return Ok(Event::Other);
    };
    if let Some(message) = event["error"]["message"].as_str() {
        bail!("model error: {message}");
    }
    let choice = &event["choices"][0];
    if choice["finish_reason"] == "content_filter" {
        bail!("the model declined this request (content filter)");
    }
    match choice["delta"]["content"].as_str() {
        Some(text) if !text.is_empty() => Ok(Event::Text(text.into())),
        _ => Ok(Event::Other),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn provider() -> OpenAi {
        crate::providers::install_crypto();
        let mut extra = BTreeMap::new();
        extra.insert("temperature".to_string(), toml::Value::Float(0.2));
        OpenAi {
            http: reqwest::Client::new(),
            base_url: "http://127.0.0.1:11434/v1/".into(),
            model: "m".into(),
            api_key_env: None,
            extra,
        }
    }

    #[test]
    fn body_uses_data_urls_and_merges_extra_fields() {
        let turns = vec![
            Turn::user(vec![
                Part::Text("hi".into()),
                Part::Frame(Arc::new(vec![1, 2, 3])),
            ]),
            Turn::assistant("ok".into()),
        ];
        let body = provider().body("sys", &turns).unwrap();
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(
            body["messages"][1]["content"][1]["image_url"]["url"],
            "data:image/jpeg;base64,AQID"
        );
        assert_eq!(body["messages"][2]["content"], "ok");
        assert_eq!(body["temperature"], 0.2);
        assert_eq!(body["stream"], true);
    }

    #[test]
    fn urls_join_without_double_slashes() {
        assert_eq!(
            provider().url("chat/completions"),
            "http://127.0.0.1:11434/v1/chat/completions"
        );
    }

    #[test]
    fn stream_events_are_read() {
        let delta = r#"{"choices":[{"index":0,"delta":{"content":"hi"},"finish_reason":null}]}"#;
        assert_eq!(read_event(delta).unwrap(), Event::Text("hi".into()));
        let role_only = r#"{"choices":[{"index":0,"delta":{"role":"assistant","content":""}}]}"#;
        assert_eq!(read_event(role_only).unwrap(), Event::Other);
        assert_eq!(read_event("[DONE]").unwrap(), Event::Stop);
        let usage_only = r#"{"choices":[],"usage":{"total_tokens":3}}"#;
        assert_eq!(read_event(usage_only).unwrap(), Event::Other);
    }

    #[test]
    fn errors_and_filters_surface() {
        let error = r#"{"error":{"message":"model not found","type":"invalid_request_error"}}"#;
        assert!(
            read_event(error)
                .unwrap_err()
                .to_string()
                .contains("model not found")
        );
        let filtered = r#"{"choices":[{"index":0,"delta":{},"finish_reason":"content_filter"}]}"#;
        assert!(read_event(filtered).is_err());
    }
}
