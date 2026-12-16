//! Claude Code as a provider, for people who have a Claude Code sign-in and
//! no API key. Starting the CLI costs over a second, so one process is kept
//! per task and fed turn after turn on its standard input, and a spare is
//! started ahead of time so a new task never waits for the start-up.

use std::process::Stdio;

use anyhow::{Context, Result, bail};
use base64::Engine;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::sync::Mutex;
use tokio::sync::mpsc::UnboundedSender;

use super::{Part, Turn, snippet};

pub struct ClaudeCode {
    bin: String,
    model: Option<String>,
    effort: Option<String>,
    extra_args: Vec<String>,
    /// A started process that has not been given a task yet, and the
    /// system prompt it was started with.
    spare: Mutex<Option<(String, Session)>>,
    /// The process serving the current task.
    active: Mutex<Option<(u64, Session)>>,
}

struct Session {
    child: Child,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
}

/// One user turn in the CLI's streaming input format.
pub fn user_message(parts: &[Part]) -> Value {
    let content: Vec<Value> = parts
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
        .collect();
    json!({"type": "user", "message": {"role": "user", "content": content}})
}

#[derive(Debug, PartialEq)]
pub enum Event {
    Text(String),
    /// The turn is complete.
    Result,
    Other,
}

/// Interprets one line of the CLI's streaming output.
pub fn read_line(line: &str) -> Result<Event> {
    let Ok(event) = serde_json::from_str::<Value>(line) else {
        return Ok(Event::Other);
    };
    match event["type"].as_str().unwrap_or_default() {
        "stream_event" => {
            let delta = &event["event"]["delta"];
            match delta["text"].as_str() {
                Some(text) if delta["type"] == "text_delta" => Ok(Event::Text(text.into())),
                _ => Ok(Event::Other),
            }
        }
        "result" => {
            if event["is_error"].as_bool().unwrap_or(false) {
                let reason = event["result"]
                    .as_str()
                    .or(event["subtype"].as_str())
                    .unwrap_or("unknown error");
                bail!("Claude Code failed: {}", snippet(reason));
            }
            Ok(Event::Result)
        }
        _ => Ok(Event::Other),
    }
}

impl ClaudeCode {
    pub fn new(
        bin: String,
        model: Option<String>,
        effort: Option<String>,
        extra_args: Vec<String>,
    ) -> Self {
        Self {
            bin,
            model,
            effort,
            extra_args,
            spare: Mutex::new(None),
            active: Mutex::new(None),
        }
    }

    pub fn model_label(&self) -> &str {
        self.model.as_deref().unwrap_or("default model")
    }

    pub fn args(&self, system: &str) -> Vec<String> {
        let mut args: Vec<String> = [
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--no-session-persistence",
            "--strict-mcp-config",
            "--disable-slash-commands",
            // No tools: this session only reads screenshots and writes
            // actions. Gesit itself is what acts.
            "--tools",
            "",
            "--system-prompt",
            system,
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        if let Some(model) = &self.model {
            args.extend(["--model".to_string(), model.clone()]);
        }
        if let Some(effort) = &self.effort {
            args.extend(["--effort".to_string(), effort.clone()]);
        }
        args.extend(self.extra_args.iter().cloned());
        args
    }

    async fn spawn(&self, system: &str) -> Result<Session> {
        let dir = crate::config::runtime_dir();
        tokio::fs::create_dir_all(&dir).await?;
        let mut child = crate::os::program(&self.bin)
            .args(self.args(system))
            // A scratch directory, so no project instructions are loaded.
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("could not start {} (is Claude Code installed?)", self.bin))?;
        let stdin = child.stdin.take().context("no stdin")?;
        let stdout = child.stdout.take().context("no stdout")?;
        Ok(Session {
            child,
            stdin,
            lines: BufReader::new(stdout).lines(),
        })
    }

    pub async fn prewarm(&self, system: &str) {
        let mut spare = self.spare.lock().await;
        if !matches!(&*spare, Some((made_for, _)) if made_for == system) {
            match self.spawn(system).await {
                Ok(session) => *spare = Some((system.to_string(), session)),
                Err(e) => crate::log!("claude-code: {e:#}"),
            }
        }
    }

    pub async fn end_task(&self) {
        // Dropping the session kills its process.
        self.active.lock().await.take();
    }

    /// Lets go of every process, the spare one too.
    pub async fn rest(&self) {
        self.spare.lock().await.take();
        self.active.lock().await.take();
    }

    pub async fn stream(
        &self,
        task: u64,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<()> {
        let Some(last) = turns.last() else {
            bail!("nothing to send")
        };
        let mut active = self.active.lock().await;

        // The process remembers the conversation, so a running task only
        // sends its newest turn. A new task gets a fresh process.
        let continuing = matches!(active.as_ref(), Some((id, _)) if *id == task);
        if !continuing {
            // A spare may have exited while it sat idle, or been started
            // for another job: only a live one with this prompt is used.
            let spare = self.spare.lock().await.take();
            let session = match spare {
                Some((made_for, mut spare)) if made_for == system => match spare.child.try_wait() {
                    Ok(None) => spare,
                    _ => self.spawn(system).await?,
                },
                _ => self.spawn(system).await?,
            };
            *active = Some((task, session));
        }
        let (_, session) = active.as_mut().expect("just set");

        let mut message = serde_json::to_vec(&user_message(&last.parts))?;
        message.push(b'\n');
        if session.stdin.write_all(&message).await.is_err() {
            let detail = exit_detail(&mut session.child).await;
            active.take();
            bail!("Claude Code is not running: {detail}");
        }
        session.stdin.flush().await?;

        loop {
            let Some(line) = session.lines.next_line().await? else {
                let detail = exit_detail(&mut session.child).await;
                active.take();
                bail!("Claude Code stopped: {detail}");
            };
            match read_line(&line) {
                Ok(Event::Text(text)) => {
                    // Keep reading to the end of the turn even if nobody
                    // listens, so the next turn starts from a clean stream.
                    let _ = out.send(text);
                }
                Ok(Event::Result) => return Ok(()),
                Ok(Event::Other) => {}
                Err(e) => {
                    active.take();
                    return Err(e);
                }
            }
        }
    }
}

async fn exit_detail(child: &mut Child) -> String {
    let mut text = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let read = stderr.read_to_string(&mut text);
        let _ = tokio::time::timeout(std::time::Duration::from_millis(500), read).await;
    }
    if text.trim().is_empty() {
        "it exited without a message (try `claude -p hello`)".to_string()
    } else {
        snippet(&text)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn user_messages_carry_text_and_images() {
        let message = user_message(&[
            Part::Text("hi".into()),
            Part::Frame(Arc::new(vec![1, 2, 3])),
        ]);
        assert_eq!(message["type"], "user");
        assert_eq!(message["message"]["content"][0]["text"], "hi");
        assert_eq!(message["message"]["content"][1]["source"]["data"], "AQID");
    }

    #[test]
    fn output_lines_are_read() {
        // Shapes copied from Claude Code 2.1 stream-json output.
        let delta = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"{\"do\":"}},"session_id":"s"}"#;
        assert_eq!(read_line(delta).unwrap(), Event::Text("{\"do\":".into()));
        let start = r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}}"#;
        assert_eq!(read_line(start).unwrap(), Event::Other);
        let init = r#"{"type":"system","subtype":"init","tools":[]}"#;
        assert_eq!(read_line(init).unwrap(), Event::Other);
        let result = r#"{"type":"result","subtype":"success","is_error":false,"result":"ok"}"#;
        assert_eq!(read_line(result).unwrap(), Event::Result);
    }

    #[test]
    fn failed_results_are_errors() {
        let failed = r#"{"type":"result","subtype":"error_during_execution","is_error":true,"result":"Not logged in"}"#;
        assert!(
            read_line(failed)
                .unwrap_err()
                .to_string()
                .contains("Not logged in")
        );
    }

    #[test]
    fn the_session_has_no_tools_and_takes_the_system_prompt() {
        let provider = ClaudeCode::new(
            "claude".into(),
            Some("m".into()),
            Some("low".into()),
            vec![],
        );
        let args = provider.args("SYS");
        let at = |flag: &str| args.iter().position(|a| a == flag).unwrap();
        assert_eq!(args[at("--tools") + 1], "");
        assert_eq!(args[at("--system-prompt") + 1], "SYS");
        assert_eq!(args[at("--model") + 1], "m");
        assert_eq!(args[at("--effort") + 1], "low");
    }
}
