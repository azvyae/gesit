//! Asking the desktop again to share the screen, from Home: after the user
//! refused, or the shared screen was lost. The same as
//! `gesit screens --reshare`: the daemon drops what the desktop remembered
//! and opens a new session, screens and pointer and keyboard together.

use std::io::{BufRead, BufReader, Write};
use std::sync::Mutex;
use std::time::Duration;

use anyhow::Result;
use eframe::egui;

use crate::ipc::{Reply, Request};
use crate::pipe;

/// How long the desktop's dialog may stay open before the window stops
/// waiting for the answer.
const DIALOG: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, PartialEq)]
pub enum Asking {
    /// Not asked, or the answer was put away.
    Idle,
    /// The desktop is asking the user.
    Waiting,
    /// The screens that are shared now, or why none is.
    Answered(Result<String, String>),
}

static ASKING: Mutex<Asking> = Mutex::new(Asking::Idle);

/// Where the asking stands.
pub fn now() -> Asking {
    ASKING.lock().unwrap().clone()
}

/// Has the daemon ask the desktop again, unless it is asking already.
pub fn ask(ctx: &egui::Context) {
    {
        let mut asking = ASKING.lock().unwrap();
        if *asking == Asking::Waiting {
            return;
        }
        *asking = Asking::Waiting;
    }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let answer = outcome(tell(&Request::Screens { reshare: true }));
        *ASKING.lock().unwrap() = Asking::Answered(answer);
        ctx.request_repaint();
    });
}

/// Like the window's own `tell`, with time for the user to answer the
/// desktop's dialog.
fn tell(request: &Request) -> Result<Reply> {
    let mut stream = pipe::connect()?;
    pipe::limit(&stream, DIALOG, Duration::from_secs(2))?;
    let mut line = serde_json::to_vec(request)?;
    line.push(b'\n');
    stream.write_all(&line)?;
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply)?;
    Ok(serde_json::from_str(&reply)?)
}

/// What the answer says, in words for Home.
pub fn outcome(reply: Result<Reply>) -> Result<String, String> {
    match reply {
        Ok(Reply::Done(screens)) => {
            let screens = screens.trim();
            Ok(if screens.is_empty() {
                "The screen is shared again.".to_string()
            } else {
                format!("The screen is shared again. {}.", capital_lines(screens))
            })
        }
        Ok(Reply::Error(why)) => Err(why),
        Ok(other) => Err(format!("Gesit answered something unexpected: {other:?}")),
        Err(e) => Err(format!("Gesit did not answer: {e:#}")),
    }
}

/// "screen 1: ...\nscreen 2: ..." as one sentence.
fn capital_lines(text: &str) -> String {
    let joined = text.lines().collect::<Vec<_>>().join("; ");
    let mut chars = joined.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => joined,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_says_what_is_shared_or_why_not() {
        let shared = outcome(Ok(Reply::Done(
            "screen 1: 1920x1080, the one Gesit looks at\nscreen 2: 1280x1024".into(),
        )));
        assert_eq!(
            shared,
            Ok("The screen is shared again. Screen 1: 1920x1080, the one Gesit looks at; screen 2: 1280x1024.".into())
        );
        assert_eq!(
            outcome(Ok(Reply::Error("the screen is locked".into()))),
            Err("the screen is locked".into())
        );
        assert!(
            outcome(Err(anyhow::anyhow!("no socket")))
                .unwrap_err()
                .starts_with("Gesit did not answer")
        );
    }
}
