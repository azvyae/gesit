//! Any OpenAI-compatible chat completions endpoint, hosted or local.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result, bail};
use base64::Engine;
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;

use super::sse::SseParser;
use super::{Part, Role, Turn, Usage, snippet};

pub struct OpenAi {
    pub http: reqwest::Client,
    pub base_url: String,
    pub model: String,
    pub api_key_env: Option<String>,
    pub extra: BTreeMap<String, toml::Value>,
    /// The task that is running and the id its requests carry.
    pub session: Mutex<Option<(u64, String)>>,
    /// The server does not take the wish to be told what a request cost.
    pub no_usage: AtomicBool,
}

/// Sends the requests of one task to the same machine, where the provider
/// has several and each keeps a prompt cache of its own.
const SESSION_HEADER: &str = "x-session-affinity";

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

/// The conversation in the chat format, the system prompt first.
pub fn messages(system: &str, turns: &[Turn]) -> Vec<Value> {
    let mut messages = vec![json!({"role": "system", "content": system})];
    for turn in turns {
        messages.push(json!({
            "role": if turn.role == Role::User { "user" } else { "assistant" },
            "content": content(&turn.parts),
        }));
    }
    messages
}

impl OpenAi {
    pub fn body(&self, system: &str, turns: &[Turn]) -> Result<Value> {
        let messages = messages(system, turns);
        let mut body = json!({"model": self.model, "stream": true, "messages": messages});
        if !self.no_usage.load(Ordering::Relaxed) {
            // Without it a streamed reply does not say what it cost.
            body["stream_options"] = json!({"include_usage": true});
        }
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

    /// The id of a task's requests: random, the same for all its turns, and
    /// another one for the next task.
    fn session_id(&self, task: u64) -> Result<String> {
        let mut session = self.session.lock().unwrap();
        if let Some((of, id)) = &*session
            && *of == task
        {
            return Ok(id.clone());
        }
        let id = super::random_id()?;
        *session = Some((task, id.clone()));
        Ok(id)
    }

    pub fn end_task(&self) {
        self.session.lock().unwrap().take();
    }

    async fn send(&self, task: u64, system: &str, turns: &[Turn]) -> Result<reqwest::Response> {
        let mut request = self
            .http
            .post(self.url("chat/completions"))
            .header(SESSION_HEADER, self.session_id(task)?)
            .json(&self.body(system, turns)?);
        if let Some(key) = self.key()? {
            super::guard_key(&self.base_url)?;
            request = request.bearer_auth(key);
        }
        request
            .send()
            .await
            .with_context(|| format!("could not reach {}", self.base_url))
    }

    /// Reads the reply to its end, also when nobody listens any more: what it
    /// cost comes last. Dropping this is what stops it.
    pub async fn stream(
        &self,
        task: u64,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<Usage> {
        let mut response = self.send(task, system, turns).await?;
        if !response.status().is_success() {
            let mut status = response.status();
            let mut body = response.text().await.unwrap_or_default();
            let asked = !self.no_usage.load(Ordering::Relaxed);
            if !(asked && refuses_usage(status.as_u16(), &body)) {
                bail!("{} returned {status}: {}", self.base_url, snippet(&body));
            }
            // A server that is strict about fields it does not know.
            self.no_usage.store(true, Ordering::Relaxed);
            response = self.send(task, system, turns).await?;
            status = response.status();
            if !status.is_success() {
                body = response.text().await.unwrap_or_default();
                bail!("{} returned {status}: {}", self.base_url, snippet(&body));
            }
        }

        let mut usage = Usage::default();
        let mut parser = SseParser::default();
        let mut bytes = response.bytes_stream();
        while let Some(chunk) = bytes.next().await {
            let chunk = chunk.context("the model stream broke off")?;
            for data in parser.push(&chunk) {
                if let Some(told) = read_usage(&data) {
                    usage = told;
                }
                match read_event(&data)? {
                    Event::Text(text) => {
                        let _ = out.send(text);
                    }
                    Event::Stop => return Ok(usage),
                    Event::Other => {}
                }
            }
        }
        Ok(usage)
    }
}

/// Whether a server turned a request down for asking what it costs.
fn refuses_usage(status: u16, body: &str) -> bool {
    matches!(status, 400 | 422)
        && (body.contains("stream_options") || body.contains("include_usage"))
}

/// What a request cost, when an event says so. It counts the whole request,
/// so a later one replaces an earlier one.
pub fn read_usage(data: &str) -> Option<Usage> {
    if !data.contains("\"usage\"") {
        return None;
    }
    let event = serde_json::from_str::<Value>(data).ok()?;
    let usage = event["usage"].as_object()?;
    let count = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| usage.get(*name)?.as_u64())
            .unwrap_or(0)
    };
    let cached = event["usage"]["prompt_tokens_details"]["cached_tokens"]
        .as_u64()
        .unwrap_or_else(|| count(&["cached_tokens", "cache_read_input_tokens"]));
    Some(Usage {
        input: count(&["prompt_tokens", "input_tokens"]),
        cached,
        output: count(&["completion_tokens", "output_tokens"]),
    })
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
            session: Default::default(),
            no_usage: Default::default(),
        }
    }

    #[test]
    fn one_random_id_goes_with_all_turns_of_a_task() {
        let provider = provider();
        let first = provider.session_id(1).unwrap();
        assert_eq!(first.len(), 32);
        assert!(first.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(provider.session_id(1).unwrap(), first);
        let second = provider.session_id(2).unwrap();
        assert_ne!(second, first);
        provider.end_task();
        assert_ne!(provider.session_id(2).unwrap(), second);
    }

    #[test]
    fn what_a_request_cost_is_read_in_every_spelling() {
        let of = |usage: &str| read_usage(&format!(r#"{{"choices":[],"usage":{usage}}}"#));
        let told = Some(Usage {
            input: 100,
            cached: 80,
            output: 5,
        });
        assert_eq!(
            of(
                r#"{"prompt_tokens":100,"completion_tokens":5,"prompt_tokens_details":{"cached_tokens":80}}"#
            ),
            told
        );
        assert_eq!(
            of(r#"{"prompt_tokens":100,"completion_tokens":5,"cached_tokens":80}"#),
            told
        );
        assert_eq!(
            of(r#"{"prompt_tokens":100,"completion_tokens":5,"cache_read_input_tokens":80}"#),
            told
        );
        let plain =
            of(r#"{"prompt_tokens":100,"completion_tokens":5,"prompt_tokens_details":null}"#);
        assert_eq!(plain.unwrap().cached, 0);
        // Every chunk before the last says null.
        assert_eq!(of("null"), None);
        assert_eq!(read_usage("[DONE]"), None);
        assert_eq!(read_usage(r#"{"choices":[]}"#), None);
    }

    #[test]
    fn usage_is_asked_for_until_a_server_says_no() {
        let provider = provider();
        let body = provider.body("s", &[]).unwrap();
        assert_eq!(body["stream_options"]["include_usage"], true);
        assert!(refuses_usage(400, "Unrecognized field: stream_options"));
        assert!(!refuses_usage(400, "the image is too large"));
        assert!(!refuses_usage(500, "stream_options"));
        provider.no_usage.store(true, Ordering::Relaxed);
        let body = provider.body("s", &[]).unwrap();
        assert!(body.get("stream_options").is_none());
    }

    /// The header and the last numbers, from a server that only plays one.
    #[tokio::test]
    async fn a_reply_is_read_to_the_numbers_at_its_end() {
        let reply = "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}],\"usage\":null}\n\n\
                     data: {\"choices\":[],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":2,\"prompt_tokens_details\":{\"cached_tokens\":8}}}\n\n\
                     data: [DONE]\n\n";
        let (base, mut asked) = crate::providers::fake::server(vec![(200, reply.into())]).await;
        let mut provider = provider();
        provider.base_url = base;
        // Nobody listens any more: the numbers are still read.
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        drop(rx);
        let turns = [Turn::user(vec![Part::Text("x".into())])];
        let usage = provider.stream(7, "s", &turns, &tx).await.unwrap();
        assert_eq!((usage.input, usage.cached, usage.output), (10, 8, 2));
        let request = asked.recv().await.unwrap();
        let id = provider.session_id(7).unwrap();
        assert!(
            request.contains(&format!("x-session-affinity: {id}")),
            "{request}"
        );
    }

    #[tokio::test]
    async fn a_strict_server_is_asked_again_without_the_wish() {
        let (base, mut asked) = crate::providers::fake::server(vec![
            (400, r#"{"error":"unknown field stream_options"}"#.into()),
            (200, "data: [DONE]\n\n".into()),
        ])
        .await;
        let mut provider = provider();
        provider.base_url = base;
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let turns = [Turn::user(vec![Part::Text("x".into())])];
        let usage = provider.stream(7, "s", &turns, &tx).await.unwrap();
        assert_eq!(usage, Usage::default());
        assert!(asked.recv().await.unwrap().contains("stream_options"));
        assert!(!asked.recv().await.unwrap().contains("stream_options"));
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
