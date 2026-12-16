//! Model providers. Each one takes the conversation so far and streams the
//! reply as text deltas, so actions can run while the reply is still coming.

mod anthropic;
mod claude_code;
mod command;
mod openai;
pub mod sse;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::mpsc::UnboundedSender;

use crate::config::ProviderConfig;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Debug, Clone)]
pub enum Part {
    Text(String),
    /// An image the user attached (a file or a camera frame).
    Image {
        media_type: &'static str,
        data: Arc<Vec<u8>>,
    },
    /// A screenshot, always JPEG. Old ones are pruned from the conversation.
    Frame(Arc<Vec<u8>>),
}

impl Part {
    pub fn image(&self) -> Option<(&'static str, &Arc<Vec<u8>>)> {
        match self {
            Part::Image { media_type, data } => Some((*media_type, data)),
            Part::Frame(data) => Some(("image/jpeg", data)),
            Part::Text(_) => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Turn {
    pub role: Role,
    pub parts: Vec<Part>,
}

impl Turn {
    pub fn user(parts: Vec<Part>) -> Self {
        Self {
            role: Role::User,
            parts,
        }
    }

    pub fn assistant(text: String) -> Self {
        Self {
            role: Role::Assistant,
            parts: vec![Part::Text(text)],
        }
    }
}

/// Drops all but the newest `keep` screenshots once more than `2 * keep` have
/// piled up. Pruning in batches, not every turn, keeps the conversation
/// prefix stable between prunes so provider-side prompt caches keep hitting.
pub fn prune_frames(turns: &mut [Turn], keep: usize) {
    let total = turns
        .iter()
        .flat_map(|t| &t.parts)
        .filter(|p| matches!(p, Part::Frame(_)))
        .count();
    if total <= keep * 2 {
        return;
    }
    let mut to_drop = total - keep;
    for part in turns.iter_mut().flat_map(|t| &mut t.parts) {
        if to_drop == 0 {
            break;
        }
        if matches!(part, Part::Frame(_)) {
            *part = Part::Text("[older screenshot removed]".into());
            to_drop -= 1;
        }
    }
}

pub enum Provider {
    Anthropic(anthropic::Anthropic),
    OpenAi(openai::OpenAi),
    ClaudeCode(Box<claude_code::ClaudeCode>),
    Command(command::Command),
}

/// Selects the TLS implementation. Safe to call more than once.
///
/// ring is used because it builds with nothing but a C compiler, which keeps
/// installation to one command. rustls marks it deprecated for lacking
/// post-quantum key exchange; revisit when a pure Rust provider has it.
#[allow(deprecated)]
pub fn install_crypto() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

pub fn http_client() -> Result<reqwest::Client> {
    install_crypto();
    Ok(reqwest::Client::builder()
        .user_agent(concat!("gesit/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(120))
        .tcp_nodelay(true)
        // Keep the connection open between tasks so a request does not start
        // with a TLS handshake.
        .pool_idle_timeout(Duration::from_secs(300))
        .http2_keep_alive_interval(Duration::from_secs(30))
        .http2_keep_alive_while_idle(true)
        .build()?)
}

impl Provider {
    pub fn new(config: &ProviderConfig, http: reqwest::Client) -> Result<Self> {
        Ok(match config.clone() {
            ProviderConfig::Anthropic {
                base_url,
                model,
                api_key_env,
                effort,
                speed,
                max_tokens,
                refusal_fallback,
            } => Provider::Anthropic(anthropic::Anthropic {
                http,
                base_url,
                model,
                api_key_env,
                effort,
                speed,
                max_tokens,
                refusal_fallback,
                token: Default::default(),
            }),
            ProviderConfig::Openai {
                base_url,
                model,
                api_key_env,
                extra,
            } => Provider::OpenAi(openai::OpenAi {
                http,
                base_url,
                model,
                api_key_env,
                extra,
            }),
            ProviderConfig::ClaudeCode {
                bin,
                model,
                effort,
                extra_args,
            } => Provider::ClaudeCode(Box::new(claude_code::ClaudeCode::new(
                bin, model, effort, extra_args,
            ))),
            ProviderConfig::Command { command } => {
                Self::command(command, crate::config::runtime_dir())
            }
        })
    }

    pub fn command(command: Vec<String>, dir: std::path::PathBuf) -> Self {
        Provider::Command(command::Command { command, dir })
    }

    pub fn label(&self) -> String {
        match self {
            Provider::Anthropic(p) => format!("anthropic {}", p.model),
            Provider::OpenAi(p) => format!("openai-compatible {}", p.model),
            Provider::ClaudeCode(p) => format!("claude-code {}", p.model_label()),
            Provider::Command(p) => format!("command {}", p.command[0]),
        }
    }

    /// Pays start-up costs before the first request: opens the connection or
    /// starts the session process.
    pub async fn prewarm(&self, system: &str) {
        match self {
            Provider::Anthropic(p) => p.prewarm().await,
            Provider::OpenAi(p) => p.prewarm().await,
            Provider::ClaudeCode(p) => p.prewarm(system).await,
            Provider::Command(_) => {}
        }
    }

    /// Streams the reply to `turns` as text deltas into `out`. `task` is the
    /// same for every turn of one task and differs between tasks.
    pub async fn stream(
        &self,
        task: u64,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<()> {
        match self {
            Provider::Anthropic(p) => p.stream(system, turns, out).await,
            Provider::OpenAi(p) => p.stream(system, turns, out).await,
            Provider::ClaudeCode(p) => p.stream(task, system, turns, out).await,
            Provider::Command(p) => p.stream(system, turns, out).await,
        }
    }

    /// Releases what a finished or stopped task held.
    pub async fn end_task(&self) {
        if let Provider::ClaudeCode(p) = self {
            p.end_task().await;
        }
    }

    /// Releases everything, what was started ahead of time too: for a
    /// model that will not be asked again for a while.
    pub async fn rest(&self) {
        if let Provider::ClaudeCode(p) = self {
            p.rest().await;
        }
    }
}

/// The first characters of an error body, for a readable failure message.
pub(crate) fn snippet(body: &str) -> String {
    crate::actions::shorten(body.trim(), 400)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame_turn() -> Turn {
        Turn::user(vec![
            Part::Text("screen".into()),
            Part::Frame(Arc::new(vec![1])),
        ])
    }

    fn frames(turns: &[Turn]) -> usize {
        turns
            .iter()
            .flat_map(|t| &t.parts)
            .filter(|p| matches!(p, Part::Frame(_)))
            .count()
    }

    #[test]
    fn frames_are_kept_until_twice_the_limit() {
        let mut turns: Vec<Turn> = (0..8).map(|_| frame_turn()).collect();
        prune_frames(&mut turns, 4);
        assert_eq!(frames(&turns), 8);
    }

    #[test]
    fn pruning_keeps_the_newest_frames() {
        let mut turns: Vec<Turn> = (0..9).map(|_| frame_turn()).collect();
        prune_frames(&mut turns, 4);
        assert_eq!(frames(&turns), 4);
        assert!(matches!(turns[0].parts[1], Part::Text(_)));
        assert!(matches!(turns[4].parts[1], Part::Text(_)));
        assert!(matches!(turns[5].parts[1], Part::Frame(_)));
        assert!(matches!(turns[8].parts[1], Part::Frame(_)));
    }

    #[test]
    fn attached_images_are_never_pruned() {
        let attachment = Part::Image {
            media_type: "image/png",
            data: Arc::new(vec![2]),
        };
        let mut turns = vec![Turn::user(vec![attachment])];
        turns.extend((0..9).map(|_| frame_turn()));
        prune_frames(&mut turns, 2);
        assert!(matches!(turns[0].parts[0], Part::Image { .. }));
        assert_eq!(frames(&turns), 2);
    }
}
