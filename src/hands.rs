//! The tool an agent on this computer reaches the desktop with: `gesit
//! hands`, a small server of the Model Context Protocol that such an agent
//! starts by itself. It carries nothing out. Every call goes to the running
//! Gesit, which checks it, asks the user where that is due, and acts.

use std::io::{BufRead, Write};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

use crate::ipc::Request;

/// What a call comes back with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seen {
    pub text: String,
    /// The screen afterwards, as a JPEG in base64.
    pub image: Option<String>,
}

/// One call of the tool, on its way to the request it belongs to.
pub struct Call {
    pub steps: Vec<Value>,
    pub reply: oneshot::Sender<Result<Seen, String>>,
}

/// Where the calls of the running request go. Calls of any other, such as
/// one that was stopped, are refused.
#[derive(Default)]
pub struct Desk(std::sync::Mutex<Option<(String, mpsc::UnboundedSender<Call>)>>);

impl Desk {
    /// Takes calls under this token until the returned guard is dropped.
    pub fn open(&self, token: &str) -> (Open<'_>, mpsc::UnboundedReceiver<Call>) {
        let (tx, rx) = mpsc::unbounded_channel();
        *self.0.lock().unwrap() = Some((token.to_string(), tx));
        let open = Open {
            desk: self,
            token: token.to_string(),
        };
        (open, rx)
    }

    pub async fn call(&self, token: &str, steps: Vec<Value>) -> Result<Seen> {
        let calls = match &*self.0.lock().unwrap() {
            Some((open, calls)) if !token.is_empty() && open == token => calls.clone(),
            _ => bail!("this request is over: stop here"),
        };
        let (reply, wait) = oneshot::channel();
        let gone = "the request was stopped";
        calls.send(Call { steps, reply }).ok().context(gone)?;
        wait.await.context(gone)?.map_err(anyhow::Error::msg)
    }
}

pub struct Open<'a> {
    desk: &'a Desk,
    token: String,
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        let mut open = self.desk.0.lock().unwrap();
        // The next request may have opened it for itself already.
        if matches!(&*open, Some((token, _)) if *token == self.token) {
            open.take();
        }
    }
}

/// The tool as an agent is told about it.
pub fn tool() -> Value {
    let text = |about: &str| json!({"type": "string", "description": about});
    let number = |about: &str| json!({"type": "number", "description": about});
    // By itself: one `json!` can only be nested so deep.
    let mut of_a_step = json!({
        "do": {
            "type": "string",
            "enum": ["click", "move", "drag", "scroll", "type", "key", "hold", "release", "turn", "pad", "watch", "wait", "look", "screen", "say", "done", "open", "find", "read", "remember", "forget", "set", "browser"],
        },
        "x": number("Pixels from the left of the newest screenshot. remember: where the thing is."),
        "y": number("Pixels from the top of the newest screenshot."),
        "to_x": number("drag: where to."),
        "to_y": number("drag: where to."),
        "button": {"type": "string", "enum": ["left", "right", "middle"]},
        "count": {"type": "integer", "description": "click: 2 for a double click."},
        "dx": {"type": "integer", "description": "scroll: wheel notches sideways. turn: pixels to the right."},
        "dy": {"type": "integer", "description": "scroll: wheel notches, positive is down. turn: pixels down."},
        "w": number("watch: how wide the part to watch is."),
        "h": number("watch: how high it is."),
        "s": number("watch: the longest wait, in seconds."),
        "text": text("type, say, done, remember, forget: the words."),
        "keys": text("key, hold, release: such as ctrl+l."),
        "ms": {"type": "integer", "description": "key, click, pad: how long to keep it down. wait: how long."},
        "app": text("open: an application. remember: the application or site the fact is about."),
        "about": text("remember: what that application is and what the user does there."),
        "path": text("open, read: a file or folder."),
        "url": text("open: a web address."),
        "name": text("find: part of a file's name."),
        "words": text("remember: names as they are spelled."),
        "what": text("set: which setting."),
        "to": text("set: its new value."),
        "risky": {"type": "boolean", "description": "True for anything that sends, pays, deletes, installs or runs a command: the user is asked first."},
        "why": text("What a risky action does, in a few words."),
    });
    of_a_step["tool"] = text(
        "browser: which of the browser's tools. Only when you are told a browser is connected; then everything in that browser goes through them.",
    );
    of_a_step["args"] = json!({"type": "object", "description": "browser: what that tool takes."});
    let stick = json!({
        "type": "array",
        "items": {"type": "number"},
        "minItems": 2,
        "maxItems": 2,
        "description": "pad: this stick, to the right and down, each from -1 to 1.",
    });
    of_a_step["left"] = stick.clone();
    of_a_step["right"] = stick;
    of_a_step["lt"] = number("pad: the left trigger, from 0 to 1.");
    of_a_step["rt"] = number("pad: the right trigger, from 0 to 1.");
    of_a_step["press"] = text("pad: buttons, such as a+rb.");
    of_a_step["n"] = json!({"type": "integer", "description": "screen: which one, from 1."});
    json!({
        "name": "act",
        "title": "Act on the desktop",
        "description": "Carries out actions on the user's desktop, in order, and returns what happened with a fresh screenshot. The actions are described in the request.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "steps": {
                    "type": "array",
                    "description": "The actions, in order. {\"do\":\"look\"} only takes a screenshot.",
                    "items": {
                        "type": "object",
                        "properties": of_a_step,
                        "required": ["do"],
                    },
                },
            },
            "required": ["steps"],
        },
    })
}

/// The steps of a call. Some models send the list as text.
pub fn steps(arguments: &Value) -> Result<Vec<Value>> {
    let steps = match &arguments["steps"] {
        Value::String(text) => serde_json::from_str(text).context("steps is not a list")?,
        other => other.clone(),
    };
    match steps {
        Value::Array(steps) => Ok(steps),
        step @ Value::Object(_) => Ok(vec![step]),
        _ => bail!("steps must be a list of actions"),
    }
}

/// The one tool, with what carries its steps out.
struct Act<F>(F);

impl<F: Fn(Vec<Value>) -> Result<Seen>> crate::mcp::Offer for Act<F> {
    fn tools(&self) -> Vec<Value> {
        vec![tool()]
    }

    fn call(&self, name: &str, arguments: &Value) -> Option<Result<Seen>> {
        (name == "act").then(|| steps(arguments).and_then(&self.0))
    }
}

/// Answers one message, or nothing when it wants no answer.
fn answer(message: &Value, act: impl Fn(Vec<Value>) -> Result<Seen>) -> Option<Value> {
    crate::mcp::answer(message, &Act(act))
}

/// Passes a call on to the running Gesit. It is never started for this.
fn pass_on(token: &str, steps: Vec<Value>) -> Result<Seen> {
    use crate::mcp::Line as _;
    let request = Request::Hands {
        token: token.to_string(),
        steps,
    };
    crate::mcp::seen(crate::mcp::Socket.ask(&request, &Default::default())?)
}

/// Serves one agent until it closes the connection.
pub fn serve(token: &str) -> Result<()> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(message) = serde_json::from_str::<Value>(&line?) else {
            continue;
        };
        if let Some(answer) = answer(&message, |steps| pass_on(token, steps)) {
            let mut line = serde_json::to_vec(&answer)?;
            line.push(b'\n');
            out.write_all(&line)?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nobody(_: Vec<Value>) -> Result<Seen> {
        panic!("nothing is to be done")
    }

    #[test]
    fn an_agent_is_greeted_and_told_about_the_tool() {
        let hello =
            json!({"id": 0, "method": "initialize", "params": {"protocolVersion": "2025-11-25"}});
        let hello_back = answer(&hello, nobody).unwrap();
        assert_eq!(hello_back["result"]["protocolVersion"], "2025-11-25");
        let note = json!({"method": "notifications/initialized"});
        assert!(answer(&note, nobody).is_none());
        let list = answer(&json!({"id": 1, "method": "tools/list"}), nobody).unwrap();
        assert_eq!(list["result"]["tools"][0]["name"], "act");
        let other = answer(&json!({"id": 2, "method": "resources/list"}), nobody).unwrap();
        assert_eq!(other["error"]["code"], -32601);
    }

    #[test]
    fn the_tool_offers_every_action_there_is() {
        let names =
            tool()["inputSchema"]["properties"]["steps"]["items"]["properties"]["do"]["enum"]
                .clone();
        for name in names.as_array().unwrap() {
            let name = name.as_str().unwrap();
            let example = format!("{{\"do\":\"{name}\"");
            assert!(
                crate::prompt::HANDS.contains(&example)
                    || crate::companion::NOTE.contains(&example),
                "{name} is not explained"
            );
        }
    }

    #[test]
    fn a_call_comes_back_with_words_and_a_picture() {
        let call = |arguments: Value| json!({"id": 3, "method": "tools/call", "params": {"name": "act", "arguments": arguments}});
        let act = |steps: Vec<Value>| {
            assert_eq!(steps[0]["do"], "look");
            Ok(Seen {
                text: "Screenshot".into(),
                image: Some("AQID".into()),
            })
        };
        let seen = answer(&call(json!({"steps": [{"do": "look"}]})), act).unwrap();
        assert_eq!(seen["result"]["content"][1]["data"], "AQID");
        // The same list, written as text.
        assert!(answer(&call(json!({"steps": "[{\"do\":\"look\"}]"})), act).is_some());
        let wrong = answer(&call(json!({})), nobody).unwrap();
        assert_eq!(wrong["result"]["isError"], true);
    }

    #[tokio::test]
    async fn only_the_running_request_is_served() {
        let desk = Desk::default();
        assert!(desk.call("a", vec![]).await.is_err());
        let (open, mut calls) = desk.open("a");
        assert!(desk.call("b", vec![]).await.is_err());
        let (seen, ()) = tokio::join!(desk.call("a", vec![json!({"do": "look"})]), async {
            let call = calls.recv().await.unwrap();
            assert_eq!(call.steps.len(), 1);
            let _ = call.reply.send(Ok(Seen {
                text: "ok".into(),
                image: None,
            }));
        });
        assert_eq!(seen.unwrap().text, "ok");
        drop(open);
        assert!(desk.call("a", vec![]).await.is_err());
    }
}
