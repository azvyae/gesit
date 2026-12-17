//! Gesit Cloud, for who does not want to set up an AI of their own: the
//! service picks the model and takes credits for each request. It is asked in
//! the OpenAI chat format, at one address for thinking with the screen and at
//! another for work with words alone.
//!
//! Every request has an id of its own, which stays the same when it is sent
//! again: the service then knows it and never takes credits twice. What goes
//! wrong comes back as a code ([`Refusal`]). Only codes are logged, never a
//! request, an answer or the token.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use futures_util::future::BoxFuture;
use reqwest::header::{CONTENT_TYPE, RETRY_AFTER};
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedSender;

use super::openai::{self, Event};
use super::sse::SseParser;
use super::{Part, Turn, Usage};
use crate::actions::shorten;
use crate::route::{Decision, RouteState, Router};

const THINK: &str = "/v1/think";
const WRITE: &str = "/v1/write";
const ROUTE: &str = "/v1/route";

/// How long is waited for a service that is busy and does not say how long,
/// and the longest wait it can ask for. In seconds.
const BUSY_WAIT: u64 = 2;
const LONGEST_WAIT: u64 = 60;

/// What stands where the picture was in a job for words alone. The model can
/// end its turn with a look, and the next one is asked with the picture.
const NOT_SHOWN: &str = "[the screenshot is left out because this is a writing job: end your turn with {\"do\":\"look\"} if you have to see the screen first]";

/// What the user is asked when one task has used a lot.
pub const GO_ON: &str =
    "This one task has used a lot of Gesit Cloud credits. Go on and use more of them";
/// What is said after a no, or no answer.
pub const STAYED: &str = "Stopped here, so that this task uses no more credits.";
/// What the user is asked when nothing is left.
pub const TOP_UP: &str =
    "Your Gesit Cloud credits have run out, so I stopped. Open the page where you can buy more";

/// Why Gesit Cloud did not do what it was asked.
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    NoCredits,
    /// One task has used a lot: the user is asked whether to go on.
    SessionLimit,
    DailyLimit,
    Busy,
    Paused,
    Unavailable,
    /// This computer has no token.
    NotLinked,
    /// The token is no longer good.
    Unlinked,
    /// The request arrived and its answer did not.
    Lost,
    /// Anything else, with the code for it.
    Other(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Refusal::NoCredits => {
                "your Gesit Cloud credits have run out. Buy more, or choose your own AI, on the Model page of the settings"
            }
            Refusal::SessionLimit => "this used a lot of Gesit Cloud credits at once, so it stopped",
            Refusal::DailyLimit => {
                "Gesit Cloud's limit for one day is reached. Go on tomorrow, or choose your own AI on the Model page of the settings"
            }
            Refusal::Busy => "Gesit Cloud is busy right now. Try again in a moment",
            Refusal::Paused => {
                "Gesit Cloud is paused for the moment. Try again later, or choose your own AI on the Model page of the settings"
            }
            Refusal::Unavailable => {
                "the AI of Gesit Cloud is not available right now. Try again later, or choose your own AI on the Model page of the settings"
            }
            Refusal::NotLinked => {
                "this computer is not linked to Gesit Cloud yet. Connect it on the Model page of the settings, or with `gesit cloud connect`"
            }
            Refusal::Unlinked => {
                "this computer has to be linked to Gesit Cloud again. Connect it on the Model page of the settings, or with `gesit cloud connect`"
            }
            Refusal::Lost => {
                "the connection to Gesit Cloud broke off and the answer was lost. Ask again"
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

/// Reads what the service answered instead of a reply, and how long it wants
/// to be left alone, in seconds. `waits` is its `Retry-After`.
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
        // What is wrong is named, what stood there is not.
        Some(code) => Refusal::Other(match answer["field"].as_str() {
            Some(field) => shorten(&format!("{code}: {field}"), 80),
            None => shorten(code, 80),
        }),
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

/// What was used since Gesit started, over everything that asks.
#[derive(Debug, Default)]
pub struct Spent {
    used: AtomicU64,
    out: AtomicBool,
}

impl Spent {
    /// In credits. A reply nobody read to its end is not in it.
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

/// The task that is running.
struct Task {
    number: u64,
    /// Random, the same for all its requests.
    session: String,
    /// A text is to be written.
    writing: bool,
    /// The user agreed to go on: told to the service once.
    agreed: bool,
    /// The id of a request that was put off, to be sent again under it.
    again: Option<String>,
}

/// The task with this number, begun if it is a new one.
fn current(held: &mut Option<Task>, number: u64) -> Result<&mut Task> {
    if !matches!(&*held, Some(task) if task.number == number) {
        *held = Some(Task {
            number,
            session: super::random_id()?,
            writing: false,
            agreed: false,
            again: None,
        });
    }
    held.as_mut().context("no task is running")
}

pub struct Cloud {
    http: reqwest::Client,
    /// Without a slash at its end.
    url: String,
    /// Read for every request, so that a new link counts at once.
    token_file: PathBuf,
    task: Mutex<Option<Task>>,
    spent: Arc<Spent>,
}

impl Cloud {
    pub fn new(http: reqwest::Client, url: &str, token_file: PathBuf) -> Self {
        Self {
            http,
            url: url.trim_end_matches('/').to_string(),
            token_file,
            task: Mutex::new(None),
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

    /// Says what kind of task begins.
    pub fn begin(&self, task: u64, writing: bool) {
        if let Ok(task) = current(&mut self.task.lock().unwrap(), task) {
            task.writing = writing;
        }
    }

    /// The user agreed that the task uses more. Its request that was put off
    /// is the next one.
    pub fn go_on(&self, task: u64) {
        if let Ok(task) = current(&mut self.task.lock().unwrap(), task) {
            task.agreed = true;
        }
    }

    pub fn end_task(&self) {
        self.task.lock().unwrap().take();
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
        let me = read_me(&answer).context("the answer of Gesit Cloud could not be read")?;
        if me.credits > 0 {
            self.spent.out.store(false, Ordering::Relaxed);
        }
        Ok(me)
    }

    /// Sends one request until it is answered or refused. What was lost on
    /// the way and what came while the service was busy is sent once more,
    /// under the same id. Only when the service says that it tried that one
    /// in vain, and took nothing for it, does the request get a new id.
    async fn call(&self, path: &str, body: &mut Value) -> Result<reqwest::Response> {
        let token = self.token()?;
        let (mut resent, mut waited, mut renewed) = (false, false, false);
        loop {
            let sent = self
                .http
                .post(format!("{}{path}", self.url))
                .bearer_auth(&token)
                .json(&*body)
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
                if !is_json(&response) || path == ROUTE {
                    return Ok(response);
                }
                // A reply is always streamed. This says what became of a
                // request the service had seen before.
                let answer: Value = response.json().await.unwrap_or_default();
                if answer["status"] == "failed" && !renewed {
                    renewed = true;
                    body["request_id"] = uuid()?.into();
                    continue;
                }
                log!("gesit cloud: no answer to a request that was sent before");
                return Err(Refusal::Lost.into());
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

    /// Streams the reply to `turns`. What it cost comes last, in credits: it
    /// goes into [`Spent`], since the service counts no tokens.
    pub async fn stream(
        &self,
        number: u64,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<Usage> {
        let (path, mut body) = {
            let mut held = self.task.lock().unwrap();
            let task = current(&mut held, number)?;
            let id = match task.again.take() {
                Some(id) => id,
                None => uuid()?,
            };
            let (path, messages) = if is_words_alone(system, turns, task.writing) {
                (WRITE, openai::messages(system, &without_frames(turns)))
            } else {
                (THINK, openai::messages(system, turns))
            };
            let mut body = json!({
                "request_id": id,
                "session": task.session,
                "stream": true,
                "messages": messages,
            });
            if std::mem::take(&mut task.agreed) {
                body["confirm_session"] = true.into();
            }
            (path, body)
        };
        let response = match self.call(path, &mut body).await {
            Ok(response) => response,
            Err(e) => {
                if refusal(&e) == Some(&Refusal::SessionLimit) {
                    let mut held = self.task.lock().unwrap();
                    current(&mut held, number)?.again =
                        body["request_id"].as_str().map(str::to_string);
                }
                return Err(e);
            }
        };

        let mut parser = SseParser::default();
        let mut bytes = response.bytes_stream();
        while let Some(chunk) = bytes.next().await {
            let chunk = chunk.map_err(|_| Refusal::Lost)?;
            for data in parser.push(&chunk) {
                if self.read_cost(&data)? {
                    continue;
                }
                match openai::read_event(&data)? {
                    Event::Text(text) => {
                        let _ = out.send(text);
                    }
                    Event::Stop => return Ok(Usage::default()),
                    Event::Other => {}
                }
            }
        }
        Ok(Usage::default())
    }

    /// Takes the piece that says what a reply cost. False for any other. An
    /// error when the reply broke off at the service.
    fn read_cost(&self, data: &str) -> Result<bool> {
        if !data.contains("gesit.usage") {
            return Ok(false);
        }
        let Ok(piece) = serde_json::from_str::<Value>(data) else {
            return Ok(false);
        };
        if piece["object"] != "gesit.usage" {
            return Ok(false);
        }
        let used = count(&piece["usage"]["credits"]).unwrap_or(0);
        self.spent.used.fetch_add(used, Ordering::Relaxed);
        self.spent.out.store(false, Ordering::Relaxed);
        if !piece["error"].is_null() {
            log!("gesit cloud: a reply broke off");
            return Err(Refusal::Unavailable.into());
        }
        Ok(true)
    }

    /// Asks what is to become of something that was said.
    async fn route(&self, state: Value) -> Result<Value> {
        let mut body = json!({
            "request_id": uuid()?,
            "session": super::random_id()?,
            "state": state,
        });
        let response = self.call(ROUTE, &mut body).await?;
        response
            .json()
            .await
            .context("the answer of Gesit Cloud could not be read")
    }
}

fn is_json(response: &reqwest::Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|kind| kind.starts_with("application/json"))
}

/// The line the log gets for a refusal: the code and nothing else.
fn refusal_line(status: u16, refusal: &Refusal) -> String {
    let name = match refusal {
        Refusal::Other(code) => code.as_str(),
        Refusal::NoCredits => "no credits",
        Refusal::SessionLimit => "limit for one task",
        Refusal::DailyLimit => "limit for one day",
        Refusal::Busy => "busy",
        Refusal::Paused => "paused",
        Refusal::Unavailable => "model not available",
        Refusal::NotLinked | Refusal::Unlinked => "not linked",
        Refusal::Lost => "answer lost",
    };
    format!("gesit cloud: {status}, {name}")
}

/// Whether a request is work with words alone: a text to be written, as long
/// as nothing has been done yet, or one of the small jobs in a meeting.
/// A picture the user attached has to be seen.
fn is_words_alone(system: &str, turns: &[Turn], writing: bool) -> bool {
    let parts = || turns.iter().flat_map(|turn| &turn.parts);
    if parts().any(|part| matches!(part, Part::Image { .. })) {
        return false;
    }
    if system == crate::prompt::SYSTEM {
        return writing && turns.len() == 1;
    }
    system != crate::hearing::CODE && !parts().any(|part| matches!(part, Part::Frame(_)))
}

fn without_frames(turns: &[Turn]) -> Vec<Turn> {
    let words = |part: &Part| match part {
        Part::Frame(_) => Part::Text(NOT_SHOWN.into()),
        other => other.clone(),
    };
    turns
        .iter()
        .map(|turn| Turn {
            role: turn.role,
            parts: turn.parts.iter().map(words).collect(),
        })
        .collect()
}

/// The router of Gesit Cloud. It is asked the way the local one is and may do
/// no more: whatever goes wrong, the model decides.
pub struct Remote(pub Cloud);

impl Remote {
    async fn ask(&self, state: &RouteState) -> Result<Decision> {
        let answer = self.0.route(crate::route::asked(state)?).await?;
        crate::route::read_decision(&answer).context("its answer made no sense")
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
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::config::Routing;
    use crate::prompt::SYSTEM;
    use crate::providers::fake;
    use crate::route::{Route, decide};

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

    /// A streamed reply of one piece, and what it cost.
    pub fn reply(text: &str, credits: u64) -> (u16, String) {
        let piece = json!({"choices": [{"index": 0, "delta": {"content": text}}]});
        let cost = json!({
            "choices": [], "object": "gesit.usage",
            "usage": {"credits": credits, "credits_left": 100, "approx_requests": null},
        });
        (
            200,
            format!("data: {piece}\n\ndata: {cost}\n\ndata: [DONE]\n\n"),
        )
    }

    pub fn no(status: u16, code: &str) -> (u16, String) {
        (status, json!({"error": code, "retry_after": 0}).to_string())
    }

    fn turns() -> Vec<Turn> {
        vec![Turn::user(vec![
            Part::Text(WORDS.into()),
            Part::Frame(Arc::new(vec![1, 2, 3])),
        ])]
    }

    async fn asked(cloud: &Cloud, system: &str, turns: &[Turn]) -> Result<String> {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        cloud.stream(1, system, turns, &tx).await?;
        drop(tx);
        let mut text = String::new();
        while let Some(delta) = rx.recv().await {
            text.push_str(&delta);
        }
        Ok(text)
    }

    fn body(request: &str) -> Value {
        serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap()
    }

    #[tokio::test]
    async fn a_task_thinks_in_one_session_with_an_id_for_each_request() {
        let (base, mut seen) = fake::server(vec![reply("one", 7), reply("two", 5)]).await;
        let cloud = cloud(&base, "session", true);
        assert_eq!(asked(&cloud, SYSTEM, &turns()).await.unwrap(), "one");
        assert_eq!(asked(&cloud, SYSTEM, &turns()).await.unwrap(), "two");
        let (first, second) = (seen.recv().await.unwrap(), seen.recv().await.unwrap());
        assert!(first.starts_with("POST /v1/think "), "{first}");
        assert!(first.contains(&format!("authorization: Bearer {TOKEN}")));
        let (first, second) = (body(&first), body(&second));
        assert_eq!(first["session"], second["session"]);
        assert_ne!(first["request_id"], second["request_id"]);
        assert_eq!(first["stream"], true);
        assert_eq!(first["messages"][0]["role"], "system");
        assert_eq!(first["messages"][1]["content"][1]["type"], "image_url");
        assert!(first.get("confirm_session").is_none());
        assert!(first.get("model").is_none());
        assert_eq!(cloud.spent.used(), 12);
    }

    #[tokio::test]
    async fn every_refusal_has_its_own_outcome() {
        for (status, code, wanted) in [
            (402, "no_credits", Refusal::NoCredits),
            (409, "session_limit", Refusal::SessionLimit),
            (429, "daily_limit", Refusal::DailyLimit),
            (503, "paused", Refusal::Paused),
            (503, "model_unavailable", Refusal::Unavailable),
            (401, "unauthorized", Refusal::Unlinked),
            (400, "bad_request", Refusal::Other("bad_request".into())),
        ] {
            let (base, mut seen) = fake::server(vec![no(status, code)]).await;
            let cloud = cloud(&base, code, true);
            let error = asked(&cloud, SYSTEM, &turns()).await.unwrap_err();
            assert_eq!(refusal(&error), Some(&wanted), "{code}");
            assert_eq!(cloud.spent.is_out(), code == "no_credits");
            seen.recv().await.unwrap();
            assert!(seen.recv().await.is_none(), "{code} is not tried again");
            // Neither what is shown nor what is logged has more than that.
            let shown = format!(
                "{error:#} {error:?} {}",
                refusal_line(status, refusal(&error).unwrap())
            );
            assert!(!shown.contains(TOKEN) && !shown.contains(WORDS), "{shown}");
        }
    }

    #[tokio::test]
    async fn a_busy_service_is_waited_for_once_with_the_same_id() {
        for code in ["busy", "rate_limited"] {
            let (base, mut seen) = fake::server(vec![no(429, code), reply("ok", 1)]).await;
            let cloud = cloud(&base, &format!("wait-{code}"), true);
            assert_eq!(asked(&cloud, SYSTEM, &turns()).await.unwrap(), "ok");
            let first = body(&seen.recv().await.unwrap());
            let second = body(&seen.recv().await.unwrap());
            assert_eq!(first, second, "the same request under the same id");
        }
        let (base, _seen) = fake::server(vec![no(429, "busy"), no(429, "busy")]).await;
        let error = asked(&cloud(&base, "busy-twice", true), SYSTEM, &turns())
            .await
            .unwrap_err();
        assert_eq!(refusal(&error), Some(&Refusal::Busy));
    }

    #[tokio::test]
    async fn a_request_the_service_tried_in_vain_gets_a_new_id() {
        let known = |status: &str| {
            let answer = json!({"duplicate": true, "status": status});
            (200, answer.to_string())
        };
        let answers = vec![no(429, "busy"), known("failed"), reply("ok", 1)];
        let (base, mut seen) = fake::server(answers).await;
        let client = cloud(&base, "in-vain", true);
        assert_eq!(asked(&client, SYSTEM, &turns()).await.unwrap(), "ok");
        let mut ids = Vec::new();
        while let Some(request) = seen.recv().await {
            ids.push(body(&request)["request_id"].clone());
        }
        assert_eq!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        // One that was answered was paid for: never again by itself.
        for status in ["done", "running"] {
            let (base, _seen) = fake::server(vec![known(status)]).await;
            let error = asked(&cloud(&base, status, true), SYSTEM, &turns())
                .await
                .unwrap_err();
            assert_eq!(refusal(&error), Some(&Refusal::Lost));
        }
    }

    #[tokio::test]
    async fn a_task_goes_on_with_the_same_request_once_the_user_agreed() {
        let answers = vec![no(409, "session_limit"), reply("a", 1), reply("b", 1)];
        let (base, mut seen) = fake::server(answers).await;
        let cloud = cloud(&base, "go-on", true);
        assert!(asked(&cloud, SYSTEM, &turns()).await.is_err());
        cloud.go_on(1);
        assert_eq!(asked(&cloud, SYSTEM, &turns()).await.unwrap(), "a");
        assert_eq!(asked(&cloud, SYSTEM, &turns()).await.unwrap(), "b");
        let mut sent = Vec::new();
        while let Some(request) = seen.recv().await {
            sent.push(body(&request));
        }
        assert!(sent[0].get("confirm_session").is_none());
        assert_eq!(sent[1]["confirm_session"], true);
        assert_eq!(sent[0]["request_id"], sent[1]["request_id"]);
        assert_eq!(sent[0]["session"], sent[1]["session"]);
        assert!(sent[2].get("confirm_session").is_none(), "agreed to once");
    }

    #[tokio::test]
    async fn work_with_words_alone_goes_without_the_picture() {
        let (base, mut seen) = fake::server(vec![reply("x", 1); 4]).await;
        let cloud = cloud(&base, "write", true);
        cloud.begin(1, true);
        asked(&cloud, SYSTEM, &turns()).await.unwrap();
        let written = seen.recv().await.unwrap();
        assert!(written.starts_with("POST /v1/write "), "{written}");
        assert!(!written.contains("image_url") && written.contains(WORDS));
        // It looked: from then on the screen is needed.
        let mut later = turns();
        later.push(Turn::assistant("{\"do\":\"look\"}".into()));
        later.extend(turns());
        asked(&cloud, SYSTEM, &later).await.unwrap();
        let seen_again = seen.recv().await.unwrap();
        assert!(seen_again.starts_with("POST /v1/think "));
        assert!(seen_again.contains("image_url"));
        // A caption is words alone, code for what is on the screen is not.
        let line = [Turn::user(vec![Part::Text("CAPTION".into())])];
        asked(&cloud, crate::hearing::QUICK, &line).await.unwrap();
        assert!(seen.recv().await.unwrap().starts_with("POST /v1/write "));
        asked(&cloud, crate::hearing::CODE, &turns()).await.unwrap();
        assert!(seen.recv().await.unwrap().starts_with("POST /v1/think "));
    }

    #[tokio::test]
    async fn a_reply_that_broke_off_is_an_error() {
        let piece = json!({"object": "gesit.usage", "error": "model_unavailable", "choices": []});
        let (base, _seen) = fake::server(vec![(200, format!("data: {piece}\n\n"))]).await;
        let error = asked(&cloud(&base, "broken", true), SYSTEM, &turns())
            .await
            .unwrap_err();
        assert_eq!(refusal(&error), Some(&Refusal::Unavailable));
    }

    #[tokio::test]
    async fn without_a_link_nothing_is_sent() {
        let (base, mut seen) = fake::server(vec![reply("x", 1)]).await;
        let cloud = cloud(&base, "unlinked", false);
        let error = asked(&cloud, SYSTEM, &turns()).await.unwrap_err();
        assert_eq!(refusal(&error), Some(&Refusal::NotLinked));
        assert!(cloud.me().await.is_err());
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
    async fn the_remote_router_only_picks_and_gives_way_when_it_fails() {
        let state = RouteState {
            transcript: "go left".into(),
            app: Some("2048".into()),
            last_action: None,
            commands: vec!["left".into(), "right".into()],
        };
        let config = Routing {
            timeout_ms: 10_000,
            ..Routing::default()
        };
        let picked = |route: &str, command: &str| {
            let answer = json!({"route": route, "command": command, "confidence": 0.6});
            (200, answer.to_string())
        };
        for (answer, wanted) in [
            // The service has its own idea of sure enough.
            (picked("direct", "left"), Route::Direct("left".into())),
            (picked("direct", "format"), Route::Think),
            (picked("write", ""), Route::Write),
            (picked("ignore", ""), Route::Ignore),
            (picked("dance", ""), Route::Think),
            (no(402, "no_credits"), Route::Think),
            (no(503, "paused"), Route::Think),
        ] {
            let (base, mut seen) = fake::server(vec![answer]).await;
            let remote = Remote(cloud(&base, "router", true));
            let decision = decide(&remote, &state, &config).await;
            assert_eq!(decision.route, wanted);
            let sent = seen.recv().await.unwrap();
            assert!(sent.starts_with("POST /v1/route "));
            let sent = body(&sent);
            assert_eq!(sent["state"]["transcript"], "go left");
            assert_eq!(sent["state"]["commands"], json!(["left", "right"]));
        }
        let (base, _seen) =
            fake::slow_server(vec![picked("ignore", "")], Duration::from_secs(5)).await;
        let hurried = Routing {
            timeout_ms: 50,
            ..Routing::default()
        };
        let remote = Remote(cloud(&base, "router-slow", true));
        assert_eq!(decide(&remote, &state, &hurried).await.route, Route::Think);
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
