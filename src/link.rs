//! Gesit Cloud, the paid way to run Gesit: linking this computer to an
//! account, and `gesit cloud`. The link is made in the browser. Gesit shows a
//! short code, the user signs in there and approves, and this computer gets a
//! token of its own. Nothing here is used until the user asks for it, and
//! Gesit never sees a password or a card.
//!
//! The token is kept in a file of its own that only the user may read
//! ([`token_path`]), beside the one for API keys. It is never logged, printed
//! or shown.

use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::actions::shorten;
use crate::config::{self, Config};
use crate::providers::cloud::{self, Me};

/// What the user agrees to before anything is sent. Shown by the command and
/// the settings window, word for word.
pub const NOTICE: &str = "When you use Gesit Cloud, the text of what you say or type is sent over the internet to Gesit Cloud and its AI provider. So is what a request needs besides it: a screenshot when the task has to see your screen, the titles of your windows, the names of your applications and home folders, what Gesit remembers about you, your earlier requests and the steps of the running task, other words Gesit heard in the last minutes, and files it reads for you. The server of Gesit Cloud passes this on and does not store it. With captions or meeting help on, that includes the text of what others say. Your voice itself stays on this computer. Linking also sends this computer's name and system.";
/// Who may use it, and where. Shown beside [`NOTICE`].
pub const OFFERED: &str = "You have to be at least 18 years old. Gesit Cloud is not offered in the European Economic Area, the United Kingdom and Switzerland. With your own AI, Gesit works everywhere.";

/// The longest name of a computer that is sent.
const NAME_ROOM: usize = 60;
/// How long one question to the server may take.
const ANSWER_WAIT: Duration = Duration::from_secs(20);
/// A server that asks for longer pauses than this is not followed.
const LONGEST_PAUSE: u64 = 60;

/// What `gesit cloud` is asked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wanted {
    Connect,
    Status,
    Disconnect,
}

// --- The token ------------------------------------------------------------

/// Where this computer's token is kept.
pub fn token_path() -> PathBuf {
    config::config_home().join("gesit/cloud-token")
}

/// The token in a file. None when there is none.
pub fn token_in(file: &Path) -> Option<String> {
    let token = std::fs::read_to_string(file).ok()?;
    let token = token.trim();
    (!token.is_empty()).then(|| token.to_string())
}

/// This computer was linked and has not been told to forget it.
pub fn is_linked() -> bool {
    token_in(&token_path()).is_some()
}

fn keep(file: &Path, token: &str) -> Result<()> {
    if let Some(dir) = file.parent() {
        crate::private::folder(dir)?;
    }
    crate::private::write(file, token)
}

/// Forgets the token. False when there was none.
pub fn forget(file: &Path) -> Result<bool> {
    match std::fs::remove_file(file) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("could not remove {}", file.display())),
    }
}

// --- Addresses ------------------------------------------------------------

/// The language the pages are opened in: Indonesian for who speaks that
/// first, English for everybody else. `system` is what the desktop is set to.
fn page_language(spoken: &[String], system: Option<&str>) -> &'static str {
    let first = spoken.first().map(String::as_str).or(system);
    if first.is_some_and(|language| language == "id" || language.starts_with("id_")) {
        "id"
    } else {
        "en"
    }
}

pub fn language(config: &Config) -> &'static str {
    let system = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()));
    page_language(&config.voice.languages(), system.as_deref())
}

/// A page of the website, such as `/pricing`.
fn page(base: &str, language: &str, path: &str) -> String {
    let base = base.trim_end_matches('/');
    if language == "id" {
        format!("{base}{path}")
    } else {
        format!("{base}/{language}{path}")
    }
}

/// Where credits are bought.
pub fn pricing_url(config: &Config) -> String {
    page(&config.cloud.url, language(config), "/pricing")
}

/// Where linked computers are listed and cut off.
pub fn devices_url(config: &Config) -> String {
    page(&config.cloud.url, language(config), "/account/devices")
}

// --- Linking --------------------------------------------------------------

/// What the server made of the wish to be linked. No `Debug`: the device code
/// is as good as the token.
#[derive(Deserialize)]
pub struct Waiting {
    device_code: String,
    /// What the page in the browser has to show as well.
    pub user_code: String,
    pub verify_url: String,
    /// In seconds, as is the next.
    expires_in: u64,
    interval: u64,
}

/// How the wish to be linked ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    Linked,
    Denied,
    Expired,
    /// Called off here.
    Stopped,
}

impl Outcome {
    /// What the user is told.
    pub fn said(self) -> &'static str {
        match self {
            Outcome::Linked => "This computer is linked to Gesit Cloud.",
            Outcome::Denied => "The link was refused in the browser, so nothing was linked.",
            Outcome::Expired => {
                "Nobody approved the link in time, so nothing was linked. Start again when you are ready."
            }
            Outcome::Stopped => "Nothing was linked.",
        }
    }
}

/// Who asks to be linked: this computer's name, its system and the language
/// of the page.
fn introduction(language: &str) -> Value {
    let name = crate::os::computer_name();
    let name = match name.trim() {
        "" => "Computer with Gesit",
        name => name,
    };
    json!({
        "device_name": shorten(name, NAME_ROOM),
        "platform": std::env::consts::OS,
        "locale": language,
    })
}

/// Whether an answer of the server may be opened in the browser.
fn is_web_address(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://"))
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// One question to the server, which says what is wrong in `message`.
async fn post(http: &reqwest::Client, url: String, body: &Value) -> Result<(u16, Value)> {
    let response = http
        .post(url)
        .timeout(ANSWER_WAIT)
        .json(body)
        .send()
        .await
        .context("Gesit Cloud could not be reached")?;
    let status = response.status().as_u16();
    // What cannot be read is told by the status.
    Ok((status, response.json().await.unwrap_or_default()))
}

/// Links this computer: asks for a code, has `show` put it before the user,
/// and waits until it was approved in the browser, refused, or ran out.
/// The token goes into `file`.
pub async fn link(
    http: &reqwest::Client,
    base: &str,
    language: &str,
    file: &Path,
    stop: &AtomicBool,
    show: impl FnOnce(&Waiting),
) -> Result<Outcome> {
    let base = base.trim_end_matches('/');
    crate::providers::guard_key(base)?;
    let (status, answer) = post(
        http,
        format!("{base}/v1/device/start"),
        &introduction(language),
    )
    .await?;
    if status == 429 {
        bail!("Gesit Cloud was asked too often from here: wait a few minutes and try again");
    }
    if status != 200 {
        bail!("Gesit Cloud could not start the link (it answered {status}): try again later");
    }
    let waiting: Waiting =
        serde_json::from_value(answer).context("the answer of Gesit Cloud could not be read")?;
    if !is_web_address(&waiting.verify_url) {
        bail!("Gesit Cloud named no page to approve the link on");
    }
    let started = Instant::now();
    let ends = Duration::from_secs(waiting.expires_in);
    let pause = Duration::from_secs(waiting.interval.min(LONGEST_PAUSE));
    show(&waiting);

    let question = json!({"device_code": waiting.device_code});
    loop {
        tokio::time::sleep(pause).await;
        if stop.load(Ordering::Relaxed) {
            return Ok(Outcome::Stopped);
        }
        if started.elapsed() > ends {
            return Ok(Outcome::Expired);
        }
        // A question that got lost, or came too soon, is asked again.
        let Ok((200, answer)) = post(http, format!("{base}/v1/device/token"), &question).await
        else {
            tokio::time::sleep(pause).await;
            continue;
        };
        match answer["status"].as_str() {
            Some("pending") => {}
            Some("denied") => return Ok(Outcome::Denied),
            Some("expired") => return Ok(Outcome::Expired),
            Some("approved") => {
                let token = answer["token"].as_str().unwrap_or_default();
                let usable = !token.is_empty() && token.chars().all(|c| c.is_ascii_graphic());
                if !usable {
                    bail!("Gesit Cloud approved the link and sent no access key: try again");
                }
                if stop.load(Ordering::Relaxed) {
                    return Ok(Outcome::Stopped);
                }
                keep(file, token)?;
                return Ok(Outcome::Linked);
            }
            _ => bail!("the answer of Gesit Cloud could not be read"),
        }
    }
}

// --- In words -------------------------------------------------------------

/// A number with its thousands apart: 49,000.
pub fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// How many requests the credits are good for, as far as that is known.
pub fn requests_left(me: &Me) -> String {
    match me.approx_requests {
        Some(requests) => format!("About {} requests left.", grouped(requests)),
        None => "How many requests that is depends on what you ask for.".to_string(),
    }
}

// --- gesit cloud ----------------------------------------------------------

fn runtime() -> Result<tokio::runtime::Runtime> {
    Ok(tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?)
}

fn connect(config: &Config) -> Result<()> {
    if !std::io::stdin().is_terminal() {
        bail!(
            "linking needs your consent: run `gesit cloud connect` in a terminal, or use the Model page of the settings"
        );
    }
    println!("{NOTICE}\n\n{OFFERED}\n");
    print!("Do you agree? [y/N] ");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer)?;
    if !matches!(answer.trim(), "y" | "Y" | "yes") {
        println!("Nothing was sent and nothing was linked.");
        return Ok(());
    }
    let http = crate::providers::http_client()?;
    let outcome = runtime()?.block_on(link(
        &http,
        &config.cloud.url,
        language(config),
        &token_path(),
        &AtomicBool::new(false),
        |waiting| {
            println!(
                "\nYour browser opens {}\nCheck that it shows the code {}, then approve it there.",
                waiting.verify_url, waiting.user_code
            );
            // Without a browser the address above is still there to open.
            let _ = crate::os::open(Path::new(&waiting.verify_url));
        },
    ))?;
    println!("{}", outcome.said());
    if outcome == Outcome::Linked && !config.uses_cloud() {
        println!("To use it, choose Gesit Cloud on the Model page of the settings.");
    }
    if outcome == Outcome::Linked {
        Ok(())
    } else {
        bail!("not linked")
    }
}

fn status(config: &Config) -> Result<()> {
    let http = crate::providers::http_client()?;
    let cloud = cloud::Cloud::new(http, &config.cloud.url, token_path());
    let me = runtime()?.block_on(cloud.me())?;
    println!("credits left: {}", grouped(me.credits));
    println!("{}", requests_left(&me));
    if me.paused {
        println!("Gesit Cloud is paused for the moment.");
    }
    let used = if config.uses_cloud() { "yes" } else { "no" };
    println!("in use: {used}");
    Ok(())
}

pub fn command(wanted: Wanted) -> Result<()> {
    crate::setup::ensure_config()?;
    let config = Config::load()?;
    match wanted {
        Wanted::Connect => connect(&config),
        Wanted::Status => status(&config),
        Wanted::Disconnect => {
            if forget(&token_path())? {
                println!(
                    "This computer has forgotten its access key. To end its access for good, remove it on {}",
                    devices_url(&config)
                );
            } else {
                println!("This computer is not linked to Gesit Cloud.");
            }
            if config.uses_cloud() {
                println!(
                    "Gesit Cloud is still the AI in your settings: choose your own on the Model page."
                );
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::fake;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gesit-link-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("gesit/cloud-token")
    }

    fn start(expires_in: u64) -> (u16, String) {
        let answer = json!({
            "device_code": "secret-device-code",
            "user_code": "BCDF-GHJK",
            "verify_url": "https://example.test/en/connect?code=BCDF-GHJK",
            "expires_in": expires_in,
            "interval": 0,
        });
        (200, answer.to_string())
    }

    fn said(status: &str) -> (u16, String) {
        (200, json!({"status": status}).to_string())
    }

    /// Links against a server that gives these answers. Returns how it ended,
    /// the code that was shown, the requests and where the token would be.
    async fn linked(
        name: &str,
        answers: Vec<(u16, String)>,
    ) -> (Result<Outcome>, String, Vec<String>, PathBuf) {
        let (base, mut asked) = fake::server(answers).await;
        let file = scratch(name);
        let mut shown = String::new();
        let http = crate::providers::http_client().unwrap();
        let never = AtomicBool::new(false);
        let outcome = link(&http, &base, "en", &file, &never, |waiting| {
            shown = waiting.user_code.clone();
        })
        .await;
        let mut requests = Vec::new();
        while let Ok(request) = asked.try_recv() {
            requests.push(request);
        }
        (outcome, shown, requests, file)
    }

    #[tokio::test]
    async fn an_approved_link_leaves_a_token_only_the_user_can_read() {
        let approved = json!({"status": "approved", "token": "gc_abc"}).to_string();
        let answers = vec![
            start(600),
            said("pending"),
            said("pending"),
            (200, approved),
        ];
        let (outcome, shown, requests, file) = linked("approved", answers).await;
        assert_eq!(outcome.unwrap(), Outcome::Linked);
        assert_eq!(shown, "BCDF-GHJK");
        assert_eq!(requests.len(), 4);
        assert!(requests[0].starts_with("POST /v1/device/start"));
        assert!(requests[0].contains("\"platform\""), "{}", requests[0]);
        for asked in &requests[1..] {
            assert!(asked.starts_with("POST /v1/device/token"));
            assert!(asked.contains("secret-device-code"));
        }
        assert_eq!(token_in(&file).as_deref(), Some("gc_abc"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(forget(&file).unwrap());
        assert_eq!(token_in(&file), None);
        assert!(!forget(&file).unwrap(), "there is nothing left to forget");
    }

    #[tokio::test]
    async fn a_link_that_was_refused_or_ran_out_leaves_nothing() {
        for (name, answers, wanted) in [
            (
                "denied",
                vec![start(600), said("pending"), said("denied")],
                Outcome::Denied,
            ),
            (
                "expired",
                vec![start(600), said("expired")],
                Outcome::Expired,
            ),
            // The server never says so: the time given is over.
            ("late", vec![start(0), said("pending")], Outcome::Expired),
        ] {
            let (outcome, _, _, file) = linked(name, answers).await;
            assert_eq!(outcome.unwrap(), wanted, "{name}");
            assert_eq!(token_in(&file), None, "{name}");
        }
    }

    #[tokio::test]
    async fn a_question_that_failed_is_asked_again() {
        let busy = (429, json!({"error": "rate_limited"}).to_string());
        let approved = json!({"status": "approved", "token": "gc_abc"}).to_string();
        let (outcome, ..) = linked("again", vec![start(600), busy, (200, approved)]).await;
        assert_eq!(outcome.unwrap(), Outcome::Linked);
    }

    #[tokio::test]
    async fn a_link_that_cannot_start_says_so_without_the_code() {
        let odd = json!({
            "device_code": "secret-device-code", "user_code": "X", "verify_url": "file:///etc",
            "expires_in": 600, "interval": 0,
        });
        for (name, answer) in [
            ("busy", (429, "{}".to_string())),
            ("down", (503, "not json".to_string())),
            ("odd", (200, odd.to_string())),
            ("empty", (200, "{}".to_string())),
        ] {
            let (outcome, shown, ..) = linked(name, vec![answer]).await;
            let error = format!("{:#}", outcome.unwrap_err());
            assert!(!error.contains("secret"), "{error}");
            assert_eq!(shown, "", "{name}");
        }
    }

    #[tokio::test]
    async fn a_link_called_off_here_keeps_no_token() {
        let approved = json!({"status": "approved", "token": "gc_abc"}).to_string();
        let (base, _asked) = fake::server(vec![start(600), (200, approved)]).await;
        let file = scratch("stopped");
        let http = crate::providers::http_client().unwrap();
        let stop = AtomicBool::new(false);
        let outcome = link(&http, &base, "id", &file, &stop, |_| {
            stop.store(true, Ordering::Relaxed);
        })
        .await;
        assert_eq!(outcome.unwrap(), Outcome::Stopped);
        assert_eq!(token_in(&file), None);
    }

    #[test]
    fn pages_open_in_the_users_language() {
        let spoken = |codes: &[&str]| codes.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        assert_eq!(page_language(&spoken(&["id", "en"]), None), "id");
        assert_eq!(
            page_language(&spoken(&["en", "id"]), Some("id_ID.UTF-8")),
            "en"
        );
        assert_eq!(page_language(&[], Some("id_ID.UTF-8")), "id");
        assert_eq!(page_language(&[], Some("C")), "en");
        assert_eq!(page_language(&[], None), "en");
        assert_eq!(
            page("https://a.test/", "id", "/pricing"),
            "https://a.test/pricing"
        );
        assert_eq!(
            page("https://a.test", "en", "/pricing"),
            "https://a.test/en/pricing"
        );
    }

    #[test]
    fn the_notice_says_what_leaves_and_what_stays() {
        for needed in [
            "what you say",
            "screenshot",
            "AI provider",
            "voice itself stays",
        ] {
            assert!(NOTICE.contains(needed), "{needed}");
        }
    }

    #[test]
    fn numbers_are_grouped() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1234567), "1,234,567");
    }
}
