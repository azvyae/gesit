//! Gesit Cloud: it makes one quick decision about something that was said,
//! from the recording itself and what is going on, for credits. It neither
//! thinks nor writes: that is done by the user's own AI.
//!
//! Every request has an id of its own, which stays the same when it is sent
//! again: the service then knows it and never takes credits twice. What goes
//! wrong comes back as a code ([`Refusal`]). Only codes are logged, never a
//! recording, a picture, a request, an answer or the token.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures_util::future::BoxFuture;
use reqwest::header::RETRY_AFTER;
use serde_json::{Value, json};

use crate::actions::shorten;
use crate::route::{Decision, RouteState, Router};

const DECIDE: &str = "/v1/decide";
/// The same from words alone, for a server that has no [`DECIDE`] yet.
const ROUTE: &str = "/v1/route";

/// How long is waited for a service that is busy and does not say how long,
/// and the longest wait it can ask for. In seconds.
const BUSY_WAIT: u64 = 2;
const LONGEST_WAIT: u64 = 60;
/// How long nothing is sent to a service that said it will not answer: what
/// was said is not to leave the computer for nothing.
const REST: Duration = Duration::from_secs(5 * 60);

/// Why Gesit Cloud did not do what it was asked.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    NoCredits,
    SessionLimit,
    DailyLimit,
    Busy,
    Paused,
    Unavailable,
    /// The recording or the picture was larger than it takes.
    TooLarge,
    /// The server is older than this request.
    NotThere,
    /// This computer has no token.
    NotLinked,
    /// The token is no longer good.
    Unlinked,
    /// What is sent has changed since the user agreed to it.
    NotAgreed,
    /// Anything else, with the code for it.
    Other(String),
}

impl Refusal {
    /// It will say the same to the next request.
    fn lasts(&self) -> bool {
        matches!(
            self,
            Refusal::NoCredits | Refusal::DailyLimit | Refusal::Paused | Refusal::Unlinked
        )
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Refusal::NoCredits => {
                "your Gesit Cloud credits have run out. Buy more on the Model page of the settings"
            }
            Refusal::SessionLimit => "this used a lot of Gesit Cloud credits at once",
            Refusal::DailyLimit => {
                "Gesit Cloud's limit for one day is reached. It goes on tomorrow"
            }
            Refusal::Busy => "Gesit Cloud is busy right now",
            Refusal::Paused => "Gesit Cloud is paused for the moment",
            Refusal::Unavailable => "Gesit Cloud is not available right now",
            Refusal::TooLarge => "that was more than Gesit Cloud takes at once",
            Refusal::NotThere => "this Gesit Cloud does not take recordings yet",
            Refusal::NotLinked => {
                "this computer is not linked to Gesit Cloud yet. Connect it on the Model page of the settings, or with `gesit cloud connect`"
            }
            Refusal::Unlinked => {
                "this computer has to be linked to Gesit Cloud again. Connect it on the Model page of the settings, or with `gesit cloud connect`"
            }
            Refusal::NotAgreed => {
                "what is sent to Gesit Cloud has changed. Read it and agree on the Model page of the settings, or with `gesit cloud connect`"
            }
            Refusal::Other(code) => {
                return write!(f, "Gesit Cloud did not take the request ({code})");
            }
        })
    }
}

impl std::error::Error for Refusal {}

/// The refusal in an error, where it is one.
pub fn refusal(error: &anyhow::Error) -> Option<&Refusal> {
    error.downcast_ref()
}

/// Reads what the service answered instead of a decision, and how long it
/// wants to be left alone, in seconds. `waits` is its `Retry-After`.
fn read_refusal(status: u16, body: &str, waits: Option<u64>) -> (Refusal, Option<u64>) {
    let answer: Value = serde_json::from_str(body).unwrap_or_default();
    let wait = answer["retry_after"].as_u64().or(waits);
    let refusal = match answer["error"].as_str() {
        Some("no_credits") => Refusal::NoCredits,
        Some("session_limit") => Refusal::SessionLimit,
        Some("daily_limit") => Refusal::DailyLimit,
        Some("rate_limited" | "busy") => Refusal::Busy,
        Some("paused") => Refusal::Paused,
        Some("model_unavailable") => Refusal::Unavailable,
        Some("unauthorized") => Refusal::Unlinked,
        Some("too_large") => Refusal::TooLarge,
        // What is wrong is named, what stood there is not.
        Some(code) => Refusal::Other(match answer["field"].as_str() {
            Some(field) => shorten(&format!("{code}: {field}"), 80),
            None => shorten(code, 80),
        }),
        None if status == 404 => Refusal::NotThere,
        None if status == 413 => Refusal::TooLarge,
        None if status >= 500 => Refusal::Unavailable,
        None => Refusal::Other(status.to_string()),
    };
    (refusal, wait)
}

/// A random UUID, version 4.
fn uuid() -> Result<String> {
    let mut hex = super::random_id()?;
    hex.replace_range(12..13, "4");
    hex.replace_range(16..17, "8");
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

/// What the account has left.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Me {
    pub credits: u64,
    /// None while the service cannot tell.
    pub approx_requests: Option<u64>,
    pub paused: bool,
}

/// Credits as whole numbers, however they were written.
fn count(value: &Value) -> Option<u64> {
    value.as_f64().map(|number| number.max(0.0) as u64)
}

fn read_me(answer: &Value) -> Option<Me> {
    Some(Me {
        credits: count(&answer["credits"])?,
        approx_requests: count(&answer["approx_requests"]),
        paused: answer["paused"] == true,
    })
}

/// What was used since Gesit started.
#[derive(Debug, Default)]
pub struct Spent {
    asked: AtomicU64,
    used: AtomicU64,
    out: AtomicBool,
}

impl Spent {
    /// The decisions that were answered.
    pub fn asked(&self) -> u64 {
        self.asked.load(Ordering::Relaxed)
    }

    /// The credits they cost, as far as the service says.
    pub fn used(&self) -> u64 {
        self.used.load(Ordering::Relaxed)
    }

    /// The last request was refused because nothing is left.
    pub fn is_out(&self) -> bool {
        self.out.load(Ordering::Relaxed)
    }
}

/// The count of this process.
pub static SPENT: LazyLock<Arc<Spent>> = LazyLock::new(Default::default);

pub struct Cloud {
    http: reqwest::Client,
    /// Without a slash at its end.
    url: String,
    /// Read for every request, so that a new link counts at once.
    token_file: PathBuf,
    spent: Arc<Spent>,
}

impl Cloud {
    pub fn new(http: reqwest::Client, url: &str, token_file: PathBuf) -> Self {
        Self {
            http,
            url: url.trim_end_matches('/').to_string(),
            token_file,
            spent: SPENT.clone(),
        }
    }

    fn token(&self) -> Result<String> {
        super::guard_key(&self.url)?;
        Ok(crate::link::token_in(&self.token_file).ok_or(Refusal::NotLinked)?)
    }

    /// Opens the connection, where it will be needed.
    pub async fn prewarm(&self) {
        if self.token().is_ok() {
            let _ = self.http.head(&self.url).send().await;
        }
    }

    /// The credits that are left.
    pub async fn me(&self) -> Result<Me> {
        let response = self
            .http
            .get(format!("{}/v1/me", self.url))
            .bearer_auth(self.token()?)
            .timeout(Duration::from_secs(15))
            .send()
            .await
            .context("Gesit Cloud could not be reached")?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(read_refusal(status.as_u16(), &body, None).0.into());
        }
        let answer: Value = response.json().await.unwrap_or_default();
        read_me(&answer).context("the answer of Gesit Cloud could not be read")
    }

    /// Sends one request until it is answered or refused. What was lost on
    /// the way and what came while the service was busy is sent once more,
    /// under the same id.
    async fn call(&self, path: &str, mut body: Value) -> Result<Value> {
        let token = self.token()?;
        body["request_id"] = uuid()?.into();
        body["session"] = super::random_id()?.into();
        let (mut resent, mut waited) = (false, false);
        loop {
            let sent = self
                .http
                .post(format!("{}{path}", self.url))
                .bearer_auth(&token)
                .json(&body)
                .send()
                .await;
            let response = match sent {
                Ok(response) => response,
                Err(e) if !resent && !e.is_timeout() => {
                    resent = true;
                    continue;
                }
                Err(e) => return Err(e).context("Gesit Cloud could not be reached"),
            };
            let status = response.status().as_u16();
            if status == 200 {
                let answer: Value = response
                    .json()
                    .await
                    .context("the answer of Gesit Cloud could not be read")?;
                let used = count(&answer["usage"]["credits"]).unwrap_or(0);
                self.spent.asked.fetch_add(1, Ordering::Relaxed);
                self.spent.used.fetch_add(used, Ordering::Relaxed);
                self.spent.out.store(false, Ordering::Relaxed);
                return Ok(answer);
            }
            let waits = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok()?.trim().parse().ok());
            let text = response.text().await.unwrap_or_default();
            let (refusal, wait) = read_refusal(status, &text, waits);
            log!("{}", refusal_line(status, &refusal));
            if refusal == Refusal::Busy && !waited {
                waited = true;
                let wait = wait.unwrap_or(BUSY_WAIT).min(LONGEST_WAIT);
                tokio::time::sleep(Duration::from_secs(wait)).await;
                continue;
            }
            if refusal == Refusal::NoCredits {
                self.spent.out.store(true, Ordering::Relaxed);
            }
            return Err(refusal.into());
        }
    }
}

/// The line the log gets for a refusal: the code and nothing else.
fn refusal_line(status: u16, refusal: &Refusal) -> String {
    let name = match refusal {
        Refusal::Other(code) => code.as_str(),
        Refusal::NoCredits => "no credits",
        Refusal::SessionLimit => "limit for one session",
        Refusal::DailyLimit => "limit for one day",
        Refusal::Busy => "busy",
        Refusal::Paused => "paused",
        Refusal::Unavailable => "model not available",
        Refusal::TooLarge => "too large",
        Refusal::NotThere => "no such request there",
        Refusal::NotLinked | Refusal::Unlinked => "not linked",
        Refusal::NotAgreed => "not agreed to",
    };
    format!("gesit cloud: {status}, {name}")
}

/// The router of Gesit Cloud. It hears the recording itself, so it is asked
/// while the words are still being made out. It may do no more than the local
/// one: whatever goes wrong, the user's own AI decides.
pub struct Remote {
    cloud: Cloud,
    /// The server does not know [`DECIDE`]: it gets words alone, as long as
    /// Gesit runs.
    old_server: AtomicBool,
    resting: Mutex<Option<Instant>>,
}

impl Remote {
    pub fn new(cloud: Cloud) -> Self {
        Self {
            cloud,
            old_server: AtomicBool::new(false),
            resting: Mutex::new(None),
        }
    }

    pub async fn prewarm(&self) {
        self.cloud.prewarm().await;
    }

    async fn ask(&self, state: &RouteState) -> Result<Decision> {
        let answer = self.answer(state).await.inspect_err(|e| {
            if refusal(e).is_some_and(Refusal::lasts) {
                *self.resting.lock().unwrap() = Some(Instant::now() + REST);
            }
        })?;
        crate::route::read_decision(&answer).context("its answer made no sense")
    }

    async fn answer(&self, state: &RouteState) -> Result<Value> {
        if !self.old_server.load(Ordering::Relaxed) {
            let body = crate::route::asked_with_sound(state)?;
            match self.cloud.call(DECIDE, body).await {
                Err(e) if refusal(&e) == Some(&Refusal::NotThere) => {
                    self.old_server.store(true, Ordering::Relaxed);
                }
                answer => return answer,
            }
        }
        // Without the words there is nothing to ask this one: that is an
        // error here, and it is asked again when they are made out.
        let words = crate::route::asked(state)?;
        self.cloud.call(ROUTE, json!({"state": words})).await
    }
}

impl Router for Remote {
    fn decide<'a>(&'a self, state: &'a RouteState) -> BoxFuture<'a, Result<Decision>> {
        Box::pin(self.ask(state))
    }

    /// The service has held its answer against a limit of its own.
    fn is_sure(&self) -> bool {
        true
    }

    fn hears(&self) -> bool {
        !self.old_server.load(Ordering::Relaxed)
    }

    /// The recording travels while the speech engine works on it.
    fn time_limit(&self, config: &crate::config::Routing) -> Duration {
        Duration::from_millis(config.cloud_timeout_ms)
    }

    fn rests(&self) -> bool {
        self.resting
            .lock()
            .unwrap()
            .is_some_and(|until| Instant::now() < until)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::config::Routing;
    use crate::providers::fake;
    use crate::route::{Attached, Route, decide};

    pub const TOKEN: &str = "gc_very-secret-token";
    const WORDS: &str = "the words of the user";

    /// A client of the server at `base`, with a token, or without one.
    pub fn cloud(base: &str, name: &str, linked: bool) -> Cloud {
        let file = std::env::temp_dir().join(format!("gesit-cloud-{}-{name}", std::process::id()));
        if linked {
            std::fs::write(&file, TOKEN).unwrap();
        } else {
            let _ = std::fs::remove_file(&file);
        }
        Cloud {
            spent: Default::default(),
            ..Cloud::new(crate::providers::http_client().unwrap(), base, file)
        }
    }

    pub fn remote(base: &str, name: &str) -> Remote {
        Remote::new(cloud(base, name, true))
    }

    pub fn no(status: u16, code: &str) -> (u16, String) {
        (status, json!({"error": code, "retry_after": 0}).to_string())
    }

    pub fn picked(route: &str, command: &str) -> (u16, String) {
        let answer = json!({"route": route, "command": command, "confidence": 0.6});
        (200, answer.to_string())
    }

    fn state() -> RouteState {
        RouteState {
            transcript: WORDS.into(),
            commands: vec!["left".into(), "right".into()],
            ..RouteState::default()
        }
    }

    fn patient() -> Routing {
        Routing {
            cloud_timeout_ms: 10_000,
            ..Routing::default()
        }
    }

    pub fn body(request: &str) -> Value {
        serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap()
    }

    #[tokio::test]
    async fn every_refusal_has_its_own_outcome_and_leaves_it_to_the_users_ai() {
        for (status, code, wanted) in [
            (402, "no_credits", Refusal::NoCredits),
            (409, "session_limit", Refusal::SessionLimit),
            (429, "daily_limit", Refusal::DailyLimit),
            (413, "too_large", Refusal::TooLarge),
            (503, "paused", Refusal::Paused),
            (503, "model_unavailable", Refusal::Unavailable),
            (401, "unauthorized", Refusal::Unlinked),
            (400, "bad_request", Refusal::Other("bad_request".into())),
        ] {
            let (base, mut seen) = fake::server(vec![no(status, code)]).await;
            let remote = remote(&base, code);
            let error = remote.ask(&state()).await.unwrap_err();
            assert_eq!(refusal(&error), Some(&wanted), "{code}");
            assert_eq!(remote.cloud.spent.is_out(), code == "no_credits");
            assert_eq!(remote.rests(), wanted.lasts(), "{code}");
            assert!(seen.recv().await.unwrap().starts_with("POST /v1/decide "));
            assert!(seen.recv().await.is_none(), "{code} is not tried again");
            // Neither what is shown nor what is logged has more than that.
            let shown = format!(
                "{error:#} {error:?} {}",
                refusal_line(status, refusal(&error).unwrap())
            );
            assert!(!shown.contains(TOKEN) && !shown.contains(WORDS), "{shown}");

            let (base, _seen) = fake::server(vec![no(status, code)]).await;
            let remote = self::remote(&base, code);
            let decision = decide(&remote, &state(), &patient()).await;
            assert_eq!(decision.route, Route::Think, "{code}");
        }
    }

    #[tokio::test]
    async fn a_busy_service_is_waited_for_once_with_the_same_id() {
        for code in ["busy", "rate_limited"] {
            let (base, mut seen) = fake::server(vec![no(429, code), picked("write", "")]).await;
            let remote = remote(&base, &format!("wait-{code}"));
            assert_eq!(remote.ask(&state()).await.unwrap().route, Route::Write);
            let first = body(&seen.recv().await.unwrap());
            let second = body(&seen.recv().await.unwrap());
            assert_eq!(first, second, "the same request under the same id");
        }
        let (base, _seen) = fake::server(vec![no(429, "busy"), no(429, "busy")]).await;
        let error = remote(&base, "busy-twice").ask(&state()).await.unwrap_err();
        assert_eq!(refusal(&error), Some(&Refusal::Busy));
    }

    #[tokio::test]
    async fn the_recording_and_the_picture_are_sent_before_there_are_words() {
        let answer = json!({"route": "direct", "command": "left", "confidence": 0.6, "usage": {"credits": 18}});
        let (base, mut seen) = fake::server(vec![(200, answer.to_string())]).await;
        let remote = remote(&base, "sound");
        let heard = RouteState {
            transcript: String::new(),
            app: Some("Mail".into()),
            note: Some("two screens".into()),
            listening: true,
            audio: Some(Attached::new(vec![1, 2, 3])),
            screen: Some(Attached::new(vec![4, 5, 6])),
            ..state()
        };
        let decision = decide(&remote, &heard, &patient()).await;
        assert_eq!(decision.route, Route::Direct("left".into()));
        let asked = seen.recv().await.unwrap();
        assert!(asked.starts_with("POST /v1/decide "), "{asked}");
        assert!(asked.contains(&format!("authorization: Bearer {TOKEN}")));
        let asked = body(&asked);
        assert_eq!(
            asked["audio"],
            json!({"content_type": "audio/wav", "data": "AQID"})
        );
        assert_eq!(
            asked["screen"],
            json!({"content_type": "image/jpeg", "data": "BAUG"})
        );
        let told = json!({
            "app": "Mail", "commands": ["left", "right"],
            "note": "two screens", "mode": "listen",
        });
        assert_eq!(asked["state"], told, "and no transcript");
        assert!(asked["request_id"].is_string() && asked["session"].is_string());
        assert_eq!(
            (remote.cloud.spent.asked(), remote.cloud.spent.used()),
            (1, 18)
        );
    }

    #[tokio::test]
    async fn an_older_server_is_asked_with_the_words_from_then_on() {
        let gone = || (404, json!({"message": "Not Found"}).to_string());
        let answers = vec![gone(), picked("direct", "left"), picked("ignore", "")];
        let (base, mut seen) = fake::server(answers).await;
        let remote = remote(&base, "older");
        let config = patient();
        assert!(remote.hears());
        // There is only the recording so far: the words are waited for.
        let heard = RouteState {
            transcript: String::new(),
            audio: Some(Attached::new(vec![1, 2, 3])),
            ..state()
        };
        assert_eq!(decide(&remote, &heard, &config).await.route, Route::Think);
        assert!(!remote.hears());
        let said = RouteState {
            transcript: "go left".into(),
            ..heard
        };
        let decision = decide(&remote, &said, &config).await;
        assert_eq!(decision.route, Route::Direct("left".into()));
        assert_eq!(decide(&remote, &said, &config).await.route, Route::Ignore);
        let mut asked = Vec::new();
        while let Some(request) = seen.recv().await {
            asked.push(request);
        }
        assert_eq!(asked.len(), 3, "asked for the new one once");
        assert!(asked[0].starts_with("POST /v1/decide "));
        for request in &asked[1..] {
            assert!(request.starts_with("POST /v1/route "), "{request}");
            let sent = body(request);
            assert_eq!(sent["state"]["transcript"], "go left");
            assert!(sent.get("audio").is_none());
        }
    }

    #[tokio::test]
    async fn without_a_link_nothing_is_sent() {
        let (base, mut seen) = fake::server(vec![picked("ignore", "")]).await;
        let remote = Remote::new(cloud(&base, "unlinked", false));
        let error = remote.ask(&state()).await.unwrap_err();
        assert_eq!(refusal(&error), Some(&Refusal::NotLinked));
        assert!(remote.cloud.me().await.is_err());
        assert!(seen.try_recv().is_err());
    }

    #[tokio::test]
    async fn the_account_is_told_in_credits() {
        let answer = json!({"credits": 49000, "approx_requests": 120, "paused": false});
        let (base, mut seen) = fake::server(vec![(200, answer.to_string())]).await;
        let me = cloud(&base, "me", true).me().await.unwrap();
        assert_eq!((me.credits, me.approx_requests), (49000, Some(120)));
        assert!(seen.recv().await.unwrap().starts_with("GET /v1/me "));
        let unknown = read_me(&json!({"credits": 12.9, "approx_requests": null})).unwrap();
        assert_eq!((unknown.credits, unknown.approx_requests), (12, None));
        assert_eq!(read_me(&json!({})), None);
    }

    #[tokio::test]
    async fn the_remote_router_only_picks_and_gives_way_when_it_is_slow() {
        for (answer, wanted) in [
            // The service has its own idea of sure enough.
            (picked("direct", "left"), Route::Direct("left".into())),
            (picked("direct", "format"), Route::Think),
            (picked("write", ""), Route::Write),
            (picked("ignore", ""), Route::Ignore),
            (picked("dance", ""), Route::Think),
            ((200, json!({"duplicate": true}).to_string()), Route::Think),
        ] {
            let (base, _seen) = fake::server(vec![answer]).await;
            let remote = remote(&base, "router");
            assert_eq!(decide(&remote, &state(), &patient()).await.route, wanted);
        }
        let (base, _seen) =
            fake::slow_server(vec![picked("ignore", "")], Duration::from_secs(5)).await;
        let hurried = Routing {
            cloud_timeout_ms: 50,
            ..Routing::default()
        };
        let remote = remote(&base, "router-slow");
        assert_eq!(
            decide(&remote, &state(), &hurried).await.route,
            Route::Think
        );
    }

    #[test]
    fn ids_are_uuids() {
        let id = uuid().unwrap();
        let lengths: Vec<usize> = id.split('-').map(str::len).collect();
        assert_eq!(lengths, [8, 4, 4, 4, 12]);
        assert_eq!((&id[14..15], &id[19..20]), ("4", "8"));
        assert_ne!(id, uuid().unwrap());
    }
}
