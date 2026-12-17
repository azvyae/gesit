//! The Claude API over raw HTTP (there is no official Rust SDK): streaming
//! Messages requests with automatic prompt caching.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::sync::Mutex;
use tokio::sync::mpsc::UnboundedSender;

use super::sse::SseParser;
use super::{Part, Role, Turn, Usage, snippet};

const API_VERSION: &str = "2026-10-21";
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";

pub struct Anthropic {
    pub http: reqwest::Client,
    pub base_url: String,
    pub model: String,
    pub api_key_env: String,
    pub effort: Option<String>,
    pub speed: Option<String>,
    pub max_tokens: u32,
    pub refusal_fallback: bool,
    /// A short-lived token from `ant auth`, cached between requests.
    pub token: Mutex<Option<(String, Instant)>>,
}

enum Auth {
    Key(String),
    Bearer(String),
}

/// Models whose requests can name a server-side fallback for refusals.
pub fn supports_fallback(model: &str) -> bool {
    [
        "claude-fable-5-2",
        "claude-fable-5-1",
        "claude-opus-5-5",
        "claude-opus-5",
        "claude-sonnet-5-5",
    ]
    .contains(&model)
}

fn content(parts: &[Part]) -> Vec<Value> {
    parts
        .iter()
        .map(|part| match part {
            Part::Text(text) => json!({"type": "text", "text": text}),
            other => {
                let (media_type, data) = other.image().expect("non-text parts are images");
                json!({
                    "type": "image",
                    "source": {
                        "type": "base64",
                        "media_type": media_type,
                        "data": base64::engine::general_purpose::STANDARD.encode(data.as_slice()),
                    }
                })
            }
        })
        .collect()
}

impl Anthropic {
    /// The request body, separate from sending so it can be tested.
    pub fn body(&self, system: &str, turns: &[Turn]) -> Value {
        let messages: Vec<Value> = turns
            .iter()
            .map(|turn| {
                json!({
                    "role": if turn.role == Role::User { "user" } else { "assistant" },
                    "content": content(&turn.parts),
                })
            })
            .collect();
        let mut body = json!({
            "model": self.model,
            "max_tokens": self.max_tokens,
            "stream": true,
            "system": system,
            // Automatic caching: the breakpoint follows the conversation, so
            // each turn re-reads the previous screenshots from cache.
            "cache_control": {"type": "ephemeral"},
            "messages": messages,
        });
        if let Some(effort) = &self.effort {
            body["output_config"] = json!({"effort": effort});
        }
        if let Some(speed) = &self.speed {
            body["speed"] = json!(speed);
        }
        if self.use_fallback() {
            body["fallbacks"] = json!("default");
        }
        body
    }

    fn use_fallback(&self) -> bool {
        self.refusal_fallback && supports_fallback(&self.model)
    }

    async fn auth(&self) -> Result<Auth> {
        if let Some(key) = crate::config::env_var(&self.api_key_env) {
            return Ok(Auth::Key(key));
        }
        let mut cached = self.token.lock().await;
        if let Some((token, at)) = cached.as_ref()
            && at.elapsed() < Duration::from_secs(240)
        {
            return Ok(Auth::Bearer(token.clone()));
        }
        let output = crate::os::program("ant")
            .args(["auth", "print-credentials", "--access-token"])
            .output()
            .await
            .map_err(|_| {
                anyhow!(
                    "no Claude API credentials: run `ant auth login`, or export {}",
                    self.api_key_env
                )
            })?;
        let token = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !output.status.success() || token.is_empty() {
            bail!(
                "no Claude API credentials: run `ant auth login`, or export {}",
                self.api_key_env
            );
        }
        *cached = Some((token.clone(), Instant::now()));
        Ok(Auth::Bearer(token))
    }

    /// What the API says about its models, signed in as for a request.
    pub async fn models(&self) -> Result<Value> {
        super::guard_key(&self.base_url)?;
        let base = self.base_url.trim_end_matches('/');
        let request = self
            .http
            .get(format!("{base}/v1/models?limit=1000"))
            .header("anthropic-version", API_VERSION);
        let request = match self.auth().await? {
            Auth::Key(key) => request.header("x-api-key", key),
            Auth::Bearer(token) => request.bearer_auth(token),
        };
        super::model_list(request).await
    }

    pub async fn prewarm(&self) {
        // Any response opens the connection; the answer itself is not used.
        let _ = self.http.head(&self.base_url).send().await;
    }

    /// Reads the reply to its end, also when nobody listens any more: what it
    /// cost comes last. Dropping this is what stops it.
    pub async fn stream(
        &self,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<Usage> {
        let url = format!("{}/v1/messages", self.base_url.trim_end_matches('/'));
        let mut request = self
            .http
            .post(url)
            .header("anthropic-version", API_VERSION)
            .json(&self.body(system, turns));
        super::guard_key(&self.base_url)?;
        request = match self.auth().await? {
            Auth::Key(key) => request.header("x-api-key", key),
            Auth::Bearer(token) => request.bearer_auth(token),
        };
        if self.use_fallback() {
            request = request.header("anthropic-beta", FALLBACK_BETA);
        }

        let response = request
            .send()
            .await
            .context("could not reach the Claude API")?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            bail!("Claude API returned {status}: {}", snippet(&body));
        }

        let mut usage = Usage::default();
        let mut parser = SseParser::default();
        let mut bytes = response.bytes_stream();
        while let Some(chunk) = bytes.next().await {
            let chunk = chunk.context("the Claude API stream broke off")?;
            for data in parser.push(&chunk) {
                read_usage(&data, &mut usage);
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

/// Takes over what an event says the request cost. The start of a reply says
/// what was read, the end what was written; each number counts the whole
/// request. What was read is told in three parts: new, written to the cache,
/// and read from it.
pub fn read_usage(data: &str, usage: &mut Usage) {
    if !data.contains("\"usage\"") {
        return;
    }
    let Ok(event) = serde_json::from_str::<Value>(data) else {
        return;
    };
    let told = match event["type"].as_str() {
        Some("message_start") => &event["message"]["usage"],
        Some("message_delta") => &event["usage"],
        _ => return,
    };
    if let Some(new) = told["input_tokens"].as_u64() {
        usage.cached = told["cache_read_input_tokens"].as_u64().unwrap_or(0);
        usage.input =
            new + usage.cached + told["cache_creation_input_tokens"].as_u64().unwrap_or(0);
    }
    if let Some(written) = told["output_tokens"].as_u64() {
        usage.output = written;
    }
}

#[derive(Debug, PartialEq)]
pub enum Event {
    Text(String),
    Stop,
    Other,
}

/// Interprets one streamed event. Refusals and API errors become errors.
pub fn read_event(data: &str) -> Result<Event> {
    let Ok(event) = serde_json::from_str::<Value>(data) else {
        return Ok(Event::Other);
    };
    match event["type"].as_str().unwrap_or_default() {
        "content_block_delta" => match event["delta"]["text"].as_str() {
            Some(text) if event["delta"]["type"] == "text_delta" => Ok(Event::Text(text.into())),
            _ => Ok(Event::Other),
        },
        "message_delta" => match event["delta"]["stop_reason"].as_str() {
            Some("refusal") => {
                let category = event["delta"]["stop_details"]["category"]
                    .as_str()
                    .unwrap_or("policy");
                bail!("the model declined this request ({category})")
            }
            Some("max_tokens") => {
                bail!("the reply was cut off at max_tokens; raise it in the config")
            }
            _ => Ok(Event::Other),
        },
        "message_stop" => Ok(Event::Stop),
        "error" => {
            let message = event["error"]["message"]
                .as_str()
                .unwrap_or("unknown error");
            bail!("Claude API error: {message}")
        }
        _ => Ok(Event::Other),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn provider(model: &str) -> Anthropic {
        crate::providers::install_crypto();
        Anthropic {
            http: reqwest::Client::new(),
            base_url: "https://api.anthropic.com".into(),
            model: model.into(),
            api_key_env: "ANTHROPIC_API_KEY".into(),
            effort: Some("low".into()),
            speed: None,
            max_tokens: 16000,
            refusal_fallback: true,
            token: Default::default(),
        }
    }

    #[test]
    fn body_carries_images_effort_and_caching() {
        let turns = vec![
            Turn::user(vec![
                Part::Text("open settings".into()),
                Part::Frame(Arc::new(vec![1, 2, 3])),
            ]),
            Turn::assistant("{\"do\":\"look\"}".into()),
        ];
        let body = provider("claude-opus-5-5").body("sys", &turns);
        assert_eq!(body["system"], "sys");
        assert_eq!(body["stream"], true);
        assert_eq!(body["output_config"]["effort"], "low");
        assert_eq!(body["cache_control"]["type"], "ephemeral");
        assert_eq!(body["messages"][0]["role"], "user");
        assert_eq!(
            body["messages"][0]["content"][1]["source"]["media_type"],
            "image/jpeg"
        );
        assert_eq!(body["messages"][0]["content"][1]["source"]["data"], "AQID");
        assert_eq!(body["messages"][1]["role"], "assistant");
        // Never sent: these are rejected by current models.
        assert!(body.get("temperature").is_none());
        assert!(body.get("thinking").is_none());
    }

    #[test]
    fn fallback_is_only_named_for_models_that_support_it() {
        assert_eq!(
            provider("claude-opus-5-5").body("s", &[])["fallbacks"],
            "default"
        );
        assert!(
            provider("claude-haiku-5-5")
                .body("s", &[])
                .get("fallbacks")
                .is_none()
        );
        let mut off = provider("claude-opus-5-5");
        off.refusal_fallback = false;
        assert!(off.body("s", &[]).get("fallbacks").is_none());
    }

    #[test]
    fn text_deltas_are_read_and_thinking_is_skipped() {
        let text =
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hi"}}"#;
        assert_eq!(read_event(text).unwrap(), Event::Text("hi".into()));
        let thinking = r#"{"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":"hm"}}"#;
        assert_eq!(read_event(thinking).unwrap(), Event::Other);
        assert_eq!(
            read_event(r#"{"type":"message_stop"}"#).unwrap(),
            Event::Stop
        );
        assert_eq!(read_event("not json").unwrap(), Event::Other);
    }

    #[test]
    fn what_a_request_cost_is_read_from_its_start_and_its_end() {
        let mut usage = Usage::default();
        read_usage(
            r#"{"type":"message_start","message":{"usage":{"input_tokens":20,"cache_creation_input_tokens":100,"cache_read_input_tokens":880,"output_tokens":1}}}"#,
            &mut usage,
        );
        read_usage(
            r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":42}}"#,
            &mut usage,
        );
        assert_eq!(
            usage,
            Usage {
                input: 1000,
                cached: 880,
                output: 42
            }
        );
        // Words that only mention it change nothing.
        read_usage(
            r#"{"type":"content_block_delta","delta":{"type":"text_delta","text":"\"usage\""}}"#,
            &mut usage,
        );
        assert_eq!(usage.input, 1000);
    }

    #[test]
    fn refusals_and_errors_surface() {
        let refusal = r#"{"type":"message_delta","delta":{"stop_reason":"refusal","stop_details":{"type":"refusal","category":"cyber"}}}"#;
        assert!(
            read_event(refusal)
                .unwrap_err()
                .to_string()
                .contains("cyber")
        );
        let error =
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
        assert!(
            read_event(error)
                .unwrap_err()
                .to_string()
                .contains("Overloaded")
        );
        let normal = r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"}}"#;
        assert_eq!(read_event(normal).unwrap(), Event::Other);
    }
}
