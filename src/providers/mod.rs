//! Model providers. Each one takes the conversation so far and streams the
//! reply as text deltas, so actions can run while the reply is still coming.

mod anthropic;
pub mod catalog;
mod claude_code;
pub mod cloud;
mod command;
#[cfg(test)]
pub mod fake;
pub mod harness;
mod openai;
pub mod sse;

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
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

/// What stands where a screenshot was. Always the same words, so that a
/// conversation is changed once by a prune and never again.
const FRAME_GONE: &str = "[older screenshot removed]";
/// The fewest screenshots a prune takes out.
const FEWEST_PRUNED: usize = 4;

/// Drops all but the newest `keep` screenshots once `most` have piled up, and
/// changes nothing before that. A provider's prompt cache holds for as long as
/// the conversation only grows, and every prune starts it over: so prunes are
/// rare and take out several at once. True when there was one.
pub fn prune_frames(turns: &mut [Turn], keep: usize, most: usize) -> bool {
    let total = turns
        .iter()
        .flat_map(|t| &t.parts)
        .filter(|p| matches!(p, Part::Frame(_)))
        .count();
    if total < most.max(keep + FEWEST_PRUNED) {
        return false;
    }
    let mut to_drop = total - keep;
    for part in turns.iter_mut().flat_map(|t| &mut t.parts) {
        if to_drop == 0 {
            break;
        }
        if matches!(part, Part::Frame(_)) {
            *part = Part::Text(FRAME_GONE.into());
            to_drop -= 1;
        }
    }
    true
}

/// What a request cost, in tokens, as far as the provider says.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Usage {
    /// Everything that was read, the cached part included.
    pub input: u64,
    /// The part of `input` that came from the provider's prompt cache.
    pub cached: u64,
    pub output: u64,
}

impl Usage {
    /// How much of what was read came from the cache. None when nothing is
    /// known.
    pub fn cached_percent(&self) -> Option<u64> {
        (self.cached * 100).checked_div(self.input)
    }
}

impl std::ops::AddAssign for Usage {
    fn add_assign(&mut self, other: Self) {
        self.input += other.input;
        self.cached += other.cached;
        self.output += other.output;
    }
}

/// An id that says nothing about anybody: 16 random bytes in hexadecimal.
fn random_id() -> Result<String> {
    use ring::rand::SecureRandom;
    let mut bytes = [0u8; 16];
    ring::rand::SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| anyhow::anyhow!("the system has no random numbers"))?;
    Ok(crate::stt::hex(&bytes))
}

pub enum Provider {
    Anthropic(anthropic::Anthropic),
    OpenAi(openai::OpenAi),
    Cloud(Box<cloud::Cloud>),
    ClaudeCode(Box<claude_code::ClaudeCode>),
    Command(command::Command),
    /// An agent of its own, which Gesit lends its hands to.
    Harness(Arc<harness::Harness>),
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

/// Sites whose downloads are handed on to another host of theirs.
const HANDS_ON: [&str; 2] = ["github.com", "huggingface.co"];

/// Whether a request may follow where a server sends it. A request to a
/// model carries a key and a picture of the screen: those stay with the
/// host in the settings. Nothing that began encrypted goes on in the open.
fn may_follow(first: &reqwest::Url, last: &reqwest::Url, next: &reqwest::Url) -> bool {
    if last.scheme() == "https" && next.scheme() != "https" {
        return false;
    }
    let same = first.host_str() == next.host_str()
        && first.port_or_known_default() == next.port_or_known_default();
    same || first
        .host_str()
        .is_some_and(|host| HANDS_ON.contains(&host))
}

/// Fails when a key would cross the internet unencrypted. A server on this
/// computer or in the user's own network may speak plain http.
pub fn guard_key(base_url: &str) -> Result<()> {
    let url = reqwest::Url::parse(base_url)
        .with_context(|| format!("{base_url} is not a web address"))?;
    if url.scheme() == "https" || near(url.host_str().unwrap_or_default()) {
        return Ok(());
    }
    anyhow::bail!(
        "{base_url} is not encrypted, so anyone on the way could read your key: write https:// in the settings"
    )
}

/// Whether an address is on this computer or in the user's own network.
pub fn is_near(base_url: &str) -> bool {
    reqwest::Url::parse(base_url).is_ok_and(|url| near(url.host_str().unwrap_or_default()))
}

/// The answer of a provider that was asked for its models.
async fn model_list(request: reqwest::RequestBuilder) -> Result<serde_json::Value> {
    let response = request
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .context("it could not be reached")?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("it answered {status}: {}", snippet(&body));
    }
    response.json().await.context("its answer was not readable")
}

/// A host of this computer or of a private network.
fn near(host: &str) -> bool {
    use std::net::IpAddr;
    let host = host.trim_matches(['[', ']']);
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => {
            let [a, b, ..] = ip.octets();
            // The last is what private overlay networks hand out.
            ip.is_loopback()
                || ip.is_private()
                || ip.is_link_local()
                || (a == 100 && b & 0xc0 == 64)
        }
        Ok(IpAddr::V6(ip)) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
        // A name without a dot is one from the local network.
        Err(_) => {
            !host.is_empty()
                && (!host.contains('.')
                    || [".localhost", ".local", ".lan", ".internal", ".home.arpa"]
                        .iter()
                        .any(|end| host.ends_with(end)))
        }
    }
}

pub fn http_client() -> Result<reqwest::Client> {
    install_crypto();
    Ok(reqwest::Client::builder()
        .user_agent(concat!("gesit/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(120))
        .tcp_nodelay(true)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let passed = attempt.previous();
            let allowed = match (passed.first(), passed.last()) {
                (Some(first), Some(last)) => may_follow(first, last, attempt.url()),
                _ => true,
            };
            if !allowed {
                attempt.error("the server pointed to another address")
            } else if passed.len() > 10 {
                attempt.error("too many redirects")
            } else {
                attempt.follow()
            }
        }))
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
                session: Default::default(),
                no_usage: Default::default(),
            }),
            ProviderConfig::GesitCloud { url } => Provider::Cloud(Box::new(cloud::Cloud::new(
                http,
                &url,
                crate::link::token_path(),
            ))),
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
            ProviderConfig::Harness {
                cli,
                bin,
                command,
                model,
                effort,
            } => Provider::Harness(Arc::new(harness::Harness::new(
                &cli,
                bin,
                command,
                model,
                effort,
                crate::config::runtime_dir().join("agent"),
            )?)),
        })
    }

    pub fn command(command: Vec<String>, dir: std::path::PathBuf) -> Self {
        Provider::Command(command::Command { command, dir })
    }

    pub fn label(&self) -> String {
        match self {
            Provider::Anthropic(p) => format!("anthropic {}", p.model),
            Provider::OpenAi(p) => format!("openai-compatible {}", p.model),
            Provider::Cloud(_) => "gesit cloud".to_string(),
            Provider::ClaudeCode(p) => format!("claude-code {}", p.model_label()),
            Provider::Command(p) => format!("command {}", p.command[0]),
            Provider::Harness(p) => p.label(),
        }
    }

    /// Pays start-up costs before the first request: opens the connection or
    /// starts the session process.
    pub async fn prewarm(&self, system: &str) {
        match self {
            Provider::Anthropic(p) => p.prewarm().await,
            Provider::OpenAi(p) => p.prewarm().await,
            Provider::Cloud(p) => p.prewarm().await,
            Provider::ClaudeCode(p) => p.prewarm(system).await,
            Provider::Command(_) => {}
            // Only what acts on the desktop needs Gesit's tool.
            Provider::Harness(p) => p.prewarm(system == crate::prompt::SYSTEM).await,
        }
    }

    /// Says that a task begins and whether it is a text to be written, for
    /// the provider that treats those another way.
    pub fn begin_task(&self, task: u64, writing: bool) {
        if let Provider::Cloud(p) = self {
            p.begin(task, writing);
        }
    }

    /// The user agreed that a task may use more than the provider lets one
    /// have unasked.
    pub fn go_on(&self, task: u64) {
        if let Provider::Cloud(p) = self {
            p.go_on(task);
        }
    }

    /// Streams the reply to `turns` as text deltas into `out`. `task` is the
    /// same for every turn of one task and differs between tasks. Returns
    /// what the request cost; nothing where the provider does not say.
    pub async fn stream(
        &self,
        task: u64,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<Usage> {
        match self {
            Provider::Anthropic(p) => return p.stream(system, turns, out).await,
            Provider::OpenAi(p) => return p.stream(task, system, turns, out).await,
            Provider::Cloud(p) => return p.stream(task, system, turns, out).await,
            Provider::ClaudeCode(p) => p.stream(task, system, turns, out).await?,
            Provider::Command(p) => p.stream(system, turns, out).await?,
            Provider::Harness(p) => p.stream(system, turns, out).await?,
        }
        Ok(Usage::default())
    }

    /// Whether a reply ends with what it cost, so that its end is worth
    /// reading after everything useful in it is known.
    pub fn tells_usage(&self) -> bool {
        matches!(
            self,
            Provider::Anthropic(_) | Provider::OpenAi(_) | Provider::Cloud(_)
        )
    }

    /// Releases what a finished or stopped task held.
    pub async fn end_task(&self) {
        match self {
            Provider::ClaudeCode(p) => p.end_task().await,
            Provider::OpenAi(p) => p.end_task(),
            Provider::Cloud(p) => p.end_task(),
            _ => {}
        }
    }

    /// The request as it would be sent.
    #[cfg(test)]
    pub fn body(&self, system: &str, turns: &[Turn]) -> serde_json::Value {
        match self {
            Provider::Anthropic(p) => p.body(system, turns),
            Provider::OpenAi(p) => p.body(system, turns).unwrap(),
            _ => unreachable!("only for providers that are sent the conversation"),
        }
    }

    /// Releases everything, what was started ahead of time too: for a
    /// model that will not be asked again for a while.
    pub async fn rest(&self) {
        match self {
            Provider::ClaudeCode(p) => p.rest().await,
            Provider::Harness(p) => p.rest().await,
            _ => {}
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

    #[test]
    fn a_local_service_is_told_from_one_online() {
        for near in ["http://127.0.0.1:11434/v1", "http://localhost:1234/v1"] {
            assert!(is_near(near), "{near}");
        }
        for far in ["https://api.openai.com/v1", "", "not an address"] {
            assert!(!is_near(far), "{far}");
        }
    }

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
    fn a_key_travels_encrypted_or_not_far() {
        for fine in [
            "https://api.example.com/v1",
            "http://127.0.0.1:11434/v1",
            "http://localhost:8080",
            "http://[::1]:8080/v1",
            "http://192.168.1.20:8000/v1",
            "http://10.0.0.2/v1",
            "http://100.101.102.103/v1",
            "http://nas/v1",
            "http://studio.local:1234/v1",
        ] {
            assert!(guard_key(fine).is_ok(), "{fine}");
        }
        for open in [
            "http://api.example.com/v1",
            "http://8.8.8.8/v1",
            "http://100.1.2.3/v1",
            "http://localhost.example.com/v1",
            "http://[2606:4700::1111]/v1",
            "api.example.com",
        ] {
            assert!(guard_key(open).is_err(), "{open}");
        }
    }

    #[test]
    fn a_request_stays_with_its_host() {
        let url = |text: &str| reqwest::Url::parse(text).unwrap();
        let follows = |first: &str, next: &str| may_follow(&url(first), &url(first), &url(next));
        assert!(follows("https://api.a.com/v1", "https://api.a.com/v2"));
        assert!(!follows("https://api.a.com/v1", "https://b.com/v1"));
        assert!(!follows("https://api.a.com/v1", "http://api.a.com/v1"));
        assert!(!follows("http://127.0.0.1:1/v1", "http://127.0.0.1:2/v1"));
        // Downloads are handed on, encrypted.
        assert!(follows(
            "https://github.com/x",
            "https://objects.example.com/x"
        ));
        assert!(!follows(
            "https://github.com/x",
            "http://objects.example.com/x"
        ));
    }

    /// What the model is sent, as bytes, up to the end of the newest turn.
    fn sent(provider: &Provider, turns: &[Turn]) -> String {
        let body = provider.body(crate::prompt::SYSTEM, turns);
        let messages = serde_json::to_string(&body["messages"]).unwrap();
        messages.strip_suffix(']').unwrap().to_string()
    }

    fn http_providers() -> Vec<Provider> {
        let http = http_client().unwrap();
        [
            "kind = \"openai\"\nbase_url = \"http://127.0.0.1:1/v1\"\nmodel = \"m\"",
            "kind = \"anthropic\"\nmodel = \"m\"",
        ]
        .iter()
        .map(|text| Provider::new(&toml::from_str(text).unwrap(), http.clone()).unwrap())
        .collect()
    }

    /// A turn of a running task, unlike every other.
    fn numbered(n: u8) -> Turn {
        Turn::user(vec![
            Part::Text(format!("screen {n}")),
            Part::Frame(Arc::new(vec![n])),
        ])
    }

    #[test]
    fn a_conversation_only_grows_below_the_mark() {
        for provider in http_providers() {
            let mut turns = vec![numbered(0)];
            let mut before = sent(&provider, &turns);
            for n in 1..11 {
                turns.push(Turn::assistant(format!("{{\"do\":\"wait\",\"ms\":{n}}}")));
                turns.push(numbered(n));
                assert!(!prune_frames(&mut turns, 4, 12), "turn {n}");
                let now = sent(&provider, &turns);
                assert!(now.starts_with(&before), "turn {n} changed what was sent");
                before = now;
            }
            // The twelfth reaches the mark: one prune, and it grows again.
            turns.push(numbered(11));
            assert!(prune_frames(&mut turns, 4, 12));
            assert!(!sent(&provider, &turns).starts_with(&before));
            before = sent(&provider, &turns);
            turns.push(numbered(12));
            assert!(!prune_frames(&mut turns, 4, 12));
            assert!(sent(&provider, &turns).starts_with(&before));
        }
    }

    #[test]
    fn a_prune_takes_out_several_and_leaves_the_words_alone() {
        for (keep, most) in [(1, 1), (1, 3), (2, 6), (4, 12), (8, 0)] {
            let mut turns: Vec<Turn> = Vec::new();
            loop {
                turns.push(numbered(turns.len() as u8));
                let (had, whole) = (frames(&turns), turns.clone());
                if !prune_frames(&mut turns, keep, most) {
                    assert!(had < 40, "never pruned: {keep}, {most}");
                    continue;
                }
                assert_eq!(frames(&turns), keep);
                assert!(had - keep >= 4, "{had} down to {keep}");
                for (now, then) in turns.iter().zip(&whole) {
                    assert_eq!(now.parts.len(), then.parts.len());
                    let words = |turn: &Turn| match &turn.parts[0] {
                        Part::Text(text) => text.clone(),
                        other => panic!("{other:?}"),
                    };
                    assert_eq!(words(now), words(then));
                    if let Part::Text(text) = &now.parts[1] {
                        assert_eq!(text, FRAME_GONE);
                    }
                }
                break;
            }
        }
    }

    #[test]
    fn usage_adds_up_and_knows_its_cached_share() {
        assert_eq!(Usage::default().cached_percent(), None);
        let mut all = Usage {
            input: 1000,
            cached: 0,
            output: 10,
        };
        all += Usage {
            input: 1000,
            cached: 900,
            output: 20,
        };
        assert_eq!(all.cached_percent(), Some(45));
        assert_eq!(all.output, 30);
    }

    #[test]
    fn pruning_keeps_the_newest_frames() {
        let mut turns: Vec<Turn> = (0..9).map(|_| frame_turn()).collect();
        assert!(prune_frames(&mut turns, 4, 9));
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
        assert!(prune_frames(&mut turns, 2, 6));
        assert!(matches!(turns[0].parts[0], Part::Image { .. }));
        assert_eq!(frames(&turns), 2);
    }
}
