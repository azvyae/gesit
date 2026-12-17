//! An agent the user already has on this computer: Codex, OpenCode,
//! Antigravity CLI, or any other that speaks the Agent Client Protocol.
//!
//! Such an agent is not used as a model. It signs in by itself, picks its
//! own model and runs its own loop; Gesit hands it the request and lends it
//! one tool that sees and works the desktop (see `crate::hands`). Gesit
//! never reads, stores or passes on the agent's sign-in, and starts the
//! program exactly as its maker ships it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use base64::Engine;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{Mutex, oneshot};

use super::{Part, Turn, snippet};

/// How long an agent may take to start and open a session.
const START: Duration = Duration::from_secs(60);

/// How long one call of Gesit's tool may take: the user may be asked in it.
const TOOL_WAIT_S: u64 = 900;

/// How an agent is spoken to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wire {
    /// The Agent Client Protocol over the program's input and output.
    Acp,
    /// `codex exec --json`: one process per request.
    Codex,
}

/// An agent Gesit knows how to start.
#[derive(Debug, PartialEq)]
pub struct Known {
    /// What it is called in the settings file.
    pub id: &'static str,
    pub name: &'static str,
    pub bin: &'static str,
    args: &'static [&'static str],
    wire: Wire,
    /// What the user runs to sign in. Gesit never does it for them.
    pub sign_in: &'static str,
    /// Where its maker says how to install it.
    pub get: &'static str,
    pub about: About,
}

/// What is known about an AI app besides how to talk to it.
#[derive(Debug, PartialEq)]
pub struct About {
    /// What its maker says to run for an update. Shown, never run.
    pub update: &'static str,
    pub newest: Newest,
    pub lists: Lists,
    /// Models Gesit offers by itself, where the app cannot be asked: what
    /// stands in the settings, and what it is called.
    pub models: &'static [(&'static str, &'static str)],
}

/// Where the newest version of an app can be read by a program.
#[derive(Debug, PartialEq)]
pub enum Newest {
    /// Packages of the npm registry, each with the first generation it is
    /// for, newest generation first.
    Npm(&'static [(u64, &'static str)]),
    /// Files named after the system and the processor.
    Manifest(&'static str),
}

/// How an app lists its models, with the arguments that make it do so.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lists {
    /// It has no command for it.
    Nothing,
    /// Codex's catalogue, as JSON.
    Codex(&'static [&'static str]),
    /// One `provider/model` on each line.
    Routes(&'static [&'static str]),
    /// One model on each line, written for people.
    Lines(&'static [&'static str]),
}

/// Claude Code is spoken to in `claude_code.rs`; what there is to know
/// about it as an app stands here with the others.
pub const CLAUDE_CODE: About = About {
    update: "claude update",
    newest: Newest::Npm(&[(0, "@anthropic-ai/claude-code")]),
    lists: Lists::Nothing,
    // As of 2026-12-17, from https://code.claude.com/docs/en/model-config:
    // the names that always stand for the newest model of their kind.
    models: &[
        ("opus", "Opus, the newest"),
        ("sonnet", "Sonnet, the newest"),
        ("haiku", "Haiku, the newest"),
        ("fable", "Fable, the newest"),
    ],
};

pub const KNOWN: [Known; 3] = [
    Known {
        id: "codex",
        name: "Codex",
        bin: "codex",
        args: &[],
        wire: Wire::Codex,
        sign_in: "codex login",
        get: "https://github.com/openai/codex",
        about: About {
            update: "codex update",
            newest: Newest::Npm(&[(0, "@openai/codex")]),
            lists: Lists::Codex(&["debug", "models"]),
            // For a Codex that has no such command. As of 2026-12-17, from
            // codex-rs/models-manager/models.json in its repository.
            models: &[
                ("gpt-6.3-astra", "GPT-6.3-Astra"),
                ("gpt-6.2-sol", "GPT-6.2-Sol"),
                ("gpt-6.1-terra", "GPT-6.1 Terra"),
                ("gpt-6-luna", "GPT-6-Luna"),
            ],
        },
    },
    Known {
        id: "opencode",
        name: "OpenCode",
        bin: "opencode",
        args: &["acp"],
        wire: Wire::Acp,
        sign_in: "opencode auth login",
        get: "https://opencode.ai/docs/",
        about: About {
            update: "opencode upgrade",
            // Two generations are kept up, each as a package of its own.
            newest: Newest::Npm(&[(2, "@opencode/cli"), (0, "opencode-ai")]),
            lists: Lists::Routes(&["models"]),
            models: &[],
        },
    },
    Known {
        id: "agy",
        name: "Antigravity CLI",
        bin: "agy",
        args: &["acp"],
        wire: Wire::Acp,
        sign_in: "agy",
        get: "https://antigravity.google/docs/install/",
        about: About {
            update: "agy update",
            // Where the maker's own install script asks.
            newest: Newest::Manifest(
                "https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests",
            ),
            lists: Lists::Lines(&["models"]),
            models: &[],
        },
    },
];

pub fn known(id: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|known| known.id == id)
}

/// What an agent tells while it works.
#[derive(Debug)]
pub enum Told {
    /// Part of what it says to the user.
    Text(String),
    /// It started using a tool.
    Tool(String),
    /// It wants to use a tool of its own that needs a yes.
    Permission {
        what: String,
        answer: oneshot::Sender<bool>,
    },
    /// It is finished, or failed.
    End(Result<()>),
}

pub struct Harness {
    name: String,
    bin: String,
    args: Vec<String>,
    wire: Wire,
    sign_in: Option<&'static str>,
    model: Option<String>,
    effort: Option<String>,
    /// Where it is run: a folder of its own, so it finds no project there.
    dir: PathBuf,
    /// A session opened ahead of time, and whether it has Gesit's tool.
    spare: Mutex<Option<(bool, Session)>>,
}

/// An agent that is ready for one request.
pub struct Session {
    /// What its calls of Gesit's tool are known by. Empty without the tool.
    pub token: String,
    way: Way,
}

enum Way {
    Acp(Box<Acp>),
    /// Nothing runs yet: the request is part of the command line.
    Codex,
}

/// A process and everything it started, ended together: several of these
/// programs are small scripts that start the real one.
struct Tree(Child);

impl Drop for Tree {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(pid) = self
            .0
            .id()
            .and_then(|id| rustix::process::Pid::from_raw(id as i32))
        {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        }
        let _ = self.0.start_kill();
    }
}

struct Acp {
    child: Tree,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    session: String,
    next_id: u64,
    /// It takes pictures in a request.
    images: bool,
}

/// A request being worked on. Dropping it stops the agent.
pub struct Run {
    pub told: UnboundedReceiver<Told>,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Run {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Runs a program that prints something and ends, such as `codex --version`,
/// and gives back what it printed. It gets nothing to read, and is stopped
/// with everything it started when it takes longer than `limit`.
pub async fn ask_program(program: &str, args: &[&str], limit: Duration) -> Result<String> {
    /// Programs that leave a helper running may keep their output open.
    const AFTER_END: Duration = Duration::from_millis(300);
    const MOST: usize = 8 << 20;
    let shown = format!("{program} {}", args.join(" "));
    let mut command = crate::os::program(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    // A directory of Gesit's own, so it finds no project to look into.
    let dir = crate::config::runtime_dir();
    if dir.is_dir() {
        command.current_dir(dir);
    }
    #[cfg(unix)]
    command.process_group(0);
    let mut child = Tree(
        command
            .spawn()
            .with_context(|| format!("could not start {program}"))?,
    );
    let mut stdout = child.0.stdout.take().context("no stdout")?;
    let run = async {
        let (mut printed, mut chunk) = (Vec::new(), [0u8; 8192]);
        let mut ended = None;
        loop {
            tokio::select! {
                biased;
                read = stdout.read(&mut chunk) => match read? {
                    0 => break,
                    n => printed.extend_from_slice(&chunk[..n]),
                },
                status = child.0.wait(), if ended.is_none() => ended = Some(status?),
                _ = tokio::time::sleep(AFTER_END), if ended.is_some() => break,
            }
            if printed.len() > MOST {
                bail!("`{shown}` printed too much");
            }
        }
        let status = match ended {
            Some(status) => status,
            None => child.0.wait().await?,
        };
        if !status.success() {
            bail!("`{shown}` did not work ({status})");
        }
        Ok(String::from_utf8_lossy(&printed).into_owned())
    };
    tokio::time::timeout(limit, run)
        .await
        .with_context(|| format!("`{shown}` took too long"))?
}

/// A word nobody can guess, for telling one request's calls from another's.
fn token() -> String {
    use std::hash::{BuildHasher, RandomState};
    let part = || RandomState::new().hash_one(std::time::SystemTime::now());
    format!("{:016x}{:016x}", part(), part())
}

impl Harness {
    pub fn new(
        cli: &str,
        bin: Option<String>,
        command: Vec<String>,
        model: Option<String>,
        effort: Option<String>,
        dir: PathBuf,
    ) -> Result<Self> {
        let known = known(cli);
        let mut command = command.into_iter();
        let (bin, args, wire) = match (command.next(), known) {
            // Any other agent that speaks the protocol.
            (Some(program), _) => (program, command.collect(), Wire::Acp),
            (None, Some(known)) => (
                bin.unwrap_or_else(|| known.bin.to_string()),
                known.args.iter().map(|arg| arg.to_string()).collect(),
                known.wire,
            ),
            (None, None) => bail!("no agent called \"{cli}\" is known; give its command"),
        };
        Ok(Self {
            name: known.map_or(cli, |known| known.name).to_string(),
            bin,
            args,
            wire,
            sign_in: known.map(|known| known.sign_in),
            model,
            effort,
            dir,
            spare: Mutex::new(None),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn label(&self) -> String {
        match &self.model {
            Some(model) => format!("{} {model}", self.name),
            None => self.name.clone(),
        }
    }

    /// Opens a session ahead of time, so that a request does not wait.
    pub async fn prewarm(&self, hands: bool) {
        if self.wire != Wire::Acp {
            return;
        }
        let mut spare = self.spare.lock().await;
        if matches!(&*spare, Some((had, _)) if *had == hands) {
            return;
        }
        spare.take();
        match self.open(hands).await {
            Ok(session) => *spare = Some((hands, session)),
            Err(e) => crate::log!("{}: {e:#}", self.name),
        }
    }

    pub async fn rest(&self) {
        self.spare.lock().await.take();
    }

    /// A session for one request, with Gesit's tool or without.
    pub async fn session(&self, hands: bool) -> Result<Session> {
        let spare = self.spare.lock().await.take();
        if let Some((had, mut session)) = spare
            && had == hands
            && session.alive()
        {
            return Ok(session);
        }
        self.open(hands).await
    }

    async fn open(&self, hands: bool) -> Result<Session> {
        let token = if hands { token() } else { String::new() };
        let way = match self.wire {
            Wire::Codex => Way::Codex,
            Wire::Acp => {
                let opened = tokio::time::timeout(START, self.open_acp(&token)).await;
                Way::Acp(Box::new(opened.with_context(|| {
                    format!("{} took too long to start", self.name)
                })??))
            }
        };
        Ok(Session { token, way })
    }

    fn prepare(&self) -> Result<()> {
        crate::private::runtime_folder(&crate::config::runtime_dir())?;
        crate::private::folder(&self.dir)?;
        // OpenCode runs commands without asking unless told otherwise.
        // Gesit asks its user, so in this folder OpenCode asks Gesit. Its
        // "execute" wraps every tool in a script; without it the tool is
        // called as it is, and its pictures arrive.
        crate::private::write(
            &self.dir.join("opencode.json"),
            serde_json::to_vec_pretty(&json!({
                "$schema": "https://opencode.ai/config.json",
                "permission": {
                    "edit": "ask", "bash": "ask", "execute": "deny", "gesit_act": "allow",
                },
            }))?,
        )
    }

    fn command(&self) -> tokio::process::Command {
        let mut command = crate::os::program(&self.bin);
        command
            .current_dir(&self.dir)
            // Its own `gesit mcp`, if the user registered that, keeps quiet.
            .env(crate::mcp::STARTED_BY_GESIT, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(unix)]
        command.process_group(0);
        command
    }

    fn missing(&self) -> String {
        format!("could not start {} (is {} installed?)", self.bin, self.name)
    }

    /// An error of the agent's, with what to do when it is about signing in.
    fn explain(&self, reason: &str) -> anyhow::Error {
        let lower = reason.to_lowercase();
        let signing = [
            "auth",
            "401",
            "log in",
            "login",
            "sign in",
            "signed in",
            "credential",
        ]
        .iter()
        .any(|word| lower.contains(word));
        match self.sign_in {
            Some(command) if signing => anyhow::anyhow!(
                "{} is not signed in: run `{command}` in a terminal ({})",
                self.name,
                snippet(reason)
            ),
            _ => anyhow::anyhow!("{}: {}", self.name, snippet(reason)),
        }
    }

    async fn open_acp(&self, token: &str) -> Result<Acp> {
        self.prepare()?;
        let mut child = self
            .command()
            .args(&self.args)
            .spawn()
            .with_context(|| self.missing())?;
        let stdin = child.stdin.take().context("no stdin")?;
        let stdout = child.stdout.take().context("no stdout")?;
        let mut acp = Acp {
            child: Tree(child),
            stdin,
            lines: BufReader::new(stdout).lines(),
            session: String::new(),
            next_id: 0,
            images: false,
        };
        let hello = self
            .call(
                &mut acp,
                "initialize",
                json!({
                    "protocolVersion": 1,
                    "clientCapabilities": {
                        "fs": {"readTextFile": false, "writeTextFile": false},
                        "terminal": false,
                    },
                    "clientInfo": {
                        "name": "gesit",
                        "title": "Gesit",
                        "version": env!("CARGO_PKG_VERSION"),
                    },
                }),
            )
            .await?;
        acp.images = hello["agentCapabilities"]["promptCapabilities"]["image"]
            .as_bool()
            .unwrap_or(false);
        let servers = if token.is_empty() {
            json!([])
        } else {
            json!([tool_server(token)?])
        };
        let opened = self
            .call(
                &mut acp,
                "session/new",
                json!({"cwd": self.dir, "mcpServers": servers}),
            )
            .await?;
        acp.session = opened["sessionId"]
            .as_str()
            .context("the agent opened no session")?
            .to_string();
        for (configured, value) in wanted_options(
            &opened["configOptions"],
            self.model.as_deref(),
            self.effort.as_deref(),
        )
        .with_context(|| self.name.clone())?
        {
            let session = acp.session.clone();
            self.call(
                &mut acp,
                "session/set_config_option",
                json!({"sessionId": session, "configId": configured, "value": value}),
            )
            .await?;
        }
        Ok(acp)
    }

    /// One request of the protocol while nothing else is going on.
    async fn call(&self, acp: &mut Acp, method: &str, params: Value) -> Result<Value> {
        let id = acp.send(method, params).await?;
        loop {
            let Some(message) = acp.next().await? else {
                bail!(self.explain(&exit_detail(&mut acp.child.0).await));
            };
            if message.get("method").is_some() || message["id"] != json!(id) {
                continue;
            }
            if let Some(error) = message.get("error") {
                return Err(self.explain(&error_text(error)));
            }
            return Ok(message["result"].clone());
        }
    }

    /// Gives a session its request.
    pub async fn ask(
        self: &std::sync::Arc<Self>,
        session: Session,
        parts: Vec<Part>,
    ) -> Result<Run> {
        let (out, told) = unbounded_channel();
        let harness = self.clone();
        let task = tokio::spawn(async move {
            let Session { token, way } = session;
            let end = match way {
                Way::Acp(acp) => harness.follow_acp(*acp, &parts, &out).await,
                Way::Codex => harness.follow_codex(&token, &parts, &out).await,
            };
            let _ = out.send(Told::End(end));
        });
        Ok(Run { told, task })
    }

    async fn follow_acp(
        &self,
        mut acp: Acp,
        parts: &[Part],
        out: &UnboundedSender<Told>,
    ) -> Result<()> {
        let prompt: Vec<Value> = parts
            .iter()
            .filter(|part| acp.images || part.image().is_none())
            .map(|part| match part {
                Part::Text(text) => json!({"type": "text", "text": text}),
                other => {
                    let (media_type, data) = other.image().expect("non-text parts are images");
                    json!({"type": "image", "mimeType": media_type, "data": encode(data)})
                }
            })
            .collect();
        let session = acp.session.clone();
        let id = acp
            .send(
                "session/prompt",
                json!({"sessionId": session, "prompt": prompt}),
            )
            .await?;
        let mut tools: HashMap<String, Value> = HashMap::new();
        loop {
            let Some(message) = acp.next().await? else {
                return Err(self.explain(&exit_detail(&mut acp.child.0).await));
            };
            match message["method"].as_str() {
                Some("session/update") => {
                    let update = &message["params"]["update"];
                    if let Some(told) = read_update(update, &mut tools) {
                        let _ = out.send(told);
                    }
                }
                Some("session/request_permission") => {
                    let params = &message["params"];
                    let call = with_earlier(&params["toolCall"], &tools);
                    let yes = if is_own_tool(&call) {
                        // Gesit asks by itself, action by action.
                        true
                    } else {
                        let (answer, wait) = oneshot::channel();
                        let what = format!("{} wants to {}", self.name, wish(&call));
                        let _ = out.send(Told::Permission { what, answer });
                        wait.await.unwrap_or(false)
                    };
                    acp.reply(&message["id"], outcome(&params["options"], yes))
                        .await?;
                }
                Some(_) if message.get("id").is_some() => {
                    acp.refuse(&message["id"]).await?;
                }
                Some(_) => {}
                None if message["id"] == json!(id) => {
                    if let Some(error) = message.get("error") {
                        return Err(self.explain(&error_text(error)));
                    }
                    return match message["result"]["stopReason"].as_str() {
                        Some("refusal") => bail!("{} declined the request", self.name),
                        Some("max_tokens" | "max_turn_requests") => {
                            bail!("{} reached its own limit before it was done", self.name)
                        }
                        _ => Ok(()),
                    };
                }
                None => {}
            }
        }
    }

    /// The command line for one request to Codex.
    fn codex_args(&self, token: &str, images: &[PathBuf]) -> Result<Vec<String>> {
        let mut args: Vec<String> = [
            "exec",
            "--json",
            "--ephemeral",
            "--skip-git-repo-check",
            // Codex cannot ask anybody in this mode, so it goes without a
            // shell of its own: what it does, it does through Gesit.
            "--sandbox",
            "read-only",
            "--disable",
            "shell_tool",
        ]
        .iter()
        .map(|arg| arg.to_string())
        .collect();
        if let Some(model) = &self.model {
            args.extend(["--model".into(), model.clone()]);
        }
        let mut set = |key: &str, value: Value| {
            args.extend(["-c".into(), format!("{key}={}", toml_text(&value))]);
        };
        if let Some(effort) = &self.effort {
            set("model_reasoning_effort", json!(effort));
        }
        if !token.is_empty() {
            let server = tool_server(token)?;
            set("mcp_servers.gesit.command", server["command"].clone());
            set("mcp_servers.gesit.args", server["args"].clone());
            for pair in server["env"].as_array().into_iter().flatten() {
                set(
                    &format!(
                        "mcp_servers.gesit.env.{}",
                        pair["name"].as_str().unwrap_or_default()
                    ),
                    pair["value"].clone(),
                );
            }
            set("mcp_servers.gesit.tool_timeout_sec", json!(TOOL_WAIT_S));
            // Gesit asks by itself, action by action.
            set(
                "mcp_servers.gesit.default_tools_approval_mode",
                json!("approve"),
            );
        }
        for image in images {
            args.extend(["--image".into(), image.to_string_lossy().into_owned()]);
        }
        // The request comes on standard input.
        args.push("-".into());
        Ok(args)
    }

    async fn follow_codex(
        &self,
        token: &str,
        parts: &[Part],
        out: &UnboundedSender<Told>,
    ) -> Result<()> {
        self.prepare()?;
        let mut text = String::new();
        let mut images = Vec::new();
        for part in parts {
            match part {
                Part::Text(words) => {
                    text.push_str(words);
                    text.push('\n');
                }
                other => {
                    let (media_type, data) = other.image().expect("non-text parts are images");
                    let ending = media_type.rsplit('/').next().unwrap_or("jpeg");
                    let path = self.dir.join(format!("picture-{}.{ending}", images.len()));
                    crate::private::write(&path, data.as_slice())?;
                    text.push_str(&format!("[attached picture {}]\n", images.len() + 1));
                    images.push(path);
                }
            }
        }
        let mut child = self
            .command()
            .args(self.codex_args(token, &images)?)
            .spawn()
            .with_context(|| self.missing())?;
        let mut stdin = child.stdin.take().context("no stdin")?;
        let stdout = child.stdout.take().context("no stdout")?;
        let mut child = Tree(child);
        // One that ends without reading is judged by what it says below.
        let _ = stdin.write_all(text.as_bytes()).await;
        drop(stdin);
        let mut lines = BufReader::new(stdout).lines();
        while let Some(line) = lines.next_line().await? {
            match read_codex(&line) {
                Codex::Told(told) => {
                    let _ = out.send(told);
                }
                Codex::Done => return Ok(()),
                Codex::Failed(reason) => return Err(self.explain(&reason)),
                Codex::Other => {}
            }
        }
        Err(self.explain(&exit_detail(&mut child.0).await))
    }

    /// Words only, without the tool: for captions, notes and replies.
    pub async fn stream(
        self: &std::sync::Arc<Self>,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<()> {
        let mut parts = vec![Part::Text(system.to_string())];
        parts.extend(turns.iter().flat_map(|turn| turn.parts.iter().cloned()));
        let session = self.session(false).await?;
        let mut run = self.ask(session, parts).await?;
        while let Some(told) = run.told.recv().await {
            match told {
                Told::Text(text) => {
                    let _ = out.send(text);
                }
                // Words need no tools.
                Told::Permission { answer, .. } => {
                    let _ = answer.send(false);
                }
                Told::Tool(_) => {}
                Told::End(end) => return end,
            }
        }
        bail!("{} stopped", self.name)
    }
}

impl Session {
    fn alive(&mut self) -> bool {
        match &mut self.way {
            Way::Acp(acp) => matches!(acp.child.0.try_wait(), Ok(None)),
            Way::Codex => true,
        }
    }
}

impl Acp {
    async fn write(&mut self, message: &Value) -> Result<()> {
        let mut line = serde_json::to_vec(message)?;
        line.push(b'\n');
        self.stdin.write_all(&line).await?;
        self.stdin.flush().await?;
        Ok(())
    }

    async fn send(&mut self, method: &str, params: Value) -> Result<u64> {
        let id = self.next_id;
        self.next_id += 1;
        // A process that is gone is noticed, with its reason, on reading.
        let _ = self
            .write(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await;
        Ok(id)
    }

    async fn reply(&mut self, id: &Value, result: Value) -> Result<()> {
        self.write(&json!({"jsonrpc": "2.0", "id": id, "result": result}))
            .await
    }

    async fn refuse(&mut self, id: &Value) -> Result<()> {
        self.write(&json!({
            "jsonrpc": "2.0", "id": id,
            "error": {"code": -32601, "message": "Gesit does not offer this"},
        }))
        .await
    }

    /// The next message. Anything that is not one is skipped.
    async fn next(&mut self) -> Result<Option<Value>> {
        while let Some(line) = self.lines.next_line().await? {
            if let Ok(message) = serde_json::from_str::<Value>(&line)
                && message.is_object()
            {
                return Ok(Some(message));
            }
        }
        Ok(None)
    }
}

fn encode(data: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(data)
}

/// How an agent starts Gesit's tool: this same program, told which request
/// it serves and where to find the running Gesit.
fn tool_server(token: &str) -> Result<Value> {
    let program = crate::os::own_program()?;
    let env: Vec<Value> = [
        "XDG_RUNTIME_DIR",
        "TMPDIR",
        "TEMP",
        "USER",
        "USERNAME",
        "HOME",
    ]
    .iter()
    .filter_map(|name| {
        let value = std::env::var(name).ok().filter(|value| !value.is_empty())?;
        Some(json!({"name": name, "value": value}))
    })
    .collect();
    Ok(json!({
        "name": "gesit",
        "command": program,
        "args": ["hands", token],
        "env": env,
    }))
}

/// A value as TOML, which is what `codex -c` reads. Strings and lists of
/// strings are written the same way in JSON, but for what JSON leaves as it
/// is and TOML does not allow: control characters, which are escaped alike.
fn toml_text(value: &Value) -> String {
    value.to_string()
}

/// The options to set on a new session, as (option, value), for the model
/// and the effort the user wrote down.
fn wanted_options(
    offered: &Value,
    model: Option<&str>,
    effort: Option<&str>,
) -> Result<Vec<(String, String)>> {
    let find = |category: &str| {
        offered.as_array().into_iter().flatten().find(|option| {
            option["category"].as_str() == Some(category) || option["id"].as_str() == Some(category)
        })
    };
    let values = |option: &Value| -> Vec<String> {
        // Options may stand in groups.
        option["options"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|entry| match entry["options"].as_array() {
                Some(group) => group.clone(),
                None => vec![entry.clone()],
            })
            .filter_map(|entry| entry["value"].as_str().map(str::to_string))
            .collect()
    };
    let mut wanted = Vec::new();
    if let Some(model) = model {
        let option = find("model").context("it does not let others choose its model")?;
        let offers = values(option);
        if !offers.iter().any(|offer| offer == model) {
            bail!(
                "it has no model called \"{model}\"; it offers {}",
                crate::actions::shorten(&offers.join(", "), 600)
            );
        }
        wanted.push((
            option["id"].as_str().unwrap_or("model").into(),
            model.into(),
        ));
    }
    // The levels differ from model to model: one it does not have is left.
    if let Some(effort) = effort
        && let Some(option) = find("thought_level")
        && values(option).iter().any(|offer| offer == effort)
    {
        wanted.push((
            option["id"].as_str().unwrap_or("thought_level").into(),
            effort.into(),
        ));
    }
    Ok(wanted)
}

fn error_text(error: &Value) -> String {
    let message = error["message"].as_str().unwrap_or("unknown error");
    let detail = ["message", "details", "error"]
        .iter()
        .find_map(|key| error["data"][key].as_str())
        .or(error["data"].as_str());
    match detail {
        Some(detail) if detail != message => format!("{message}: {detail}"),
        _ => message.to_string(),
    }
}

/// What a session update means, if it means anything here.
fn read_update(update: &Value, tools: &mut HashMap<String, Value>) -> Option<Told> {
    match update["sessionUpdate"].as_str()? {
        "agent_message_chunk" => Some(Told::Text(update["content"]["text"].as_str()?.into())),
        kind @ ("tool_call" | "tool_call_update") => {
            let id = update["toolCallId"].as_str()?.to_string();
            let call = with_earlier(update, tools);
            let title = call["title"].as_str().unwrap_or("a tool").to_string();
            tools.insert(id, call);
            (kind == "tool_call").then_some(Told::Tool(title))
        }
        _ => None,
    }
}

/// A tool call with what was said about it before.
fn with_earlier(call: &Value, tools: &HashMap<String, Value>) -> Value {
    let mut whole = call["toolCallId"]
        .as_str()
        .and_then(|id| tools.get(id))
        .cloned()
        .unwrap_or_else(|| json!({}));
    for (key, value) in call.as_object().into_iter().flatten() {
        if !value.is_null() {
            whole[key] = value.clone();
        }
    }
    whole
}

/// Whether a call is for Gesit's own tool. Only its name counts, in the
/// ways agents write it: a command that merely mentions it is asked about
/// like any other. One that is not recognised costs a question, no more.
fn is_own_tool(call: &Value) -> bool {
    if matches!(
        call["kind"].as_str(),
        Some("execute" | "edit" | "delete" | "move")
    ) {
        return false;
    }
    let input = &call["rawInput"];
    if input["ServerName"] == "gesit" && input["ToolName"] == "act" {
        return true;
    }
    [&call["name"], &call["title"]].iter().any(|said| {
        let lower = said.as_str().unwrap_or_default().to_lowercase();
        let mut words: Vec<&str> = lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !matches!(*word, "" | "mcp" | "tool" | "server"))
            .collect();
        words.sort_unstable();
        words == ["act", "gesit"]
    })
}

/// What an agent wants to do, to follow "wants to".
fn wish(call: &Value) -> String {
    let title = call["title"].as_str().unwrap_or("something").trim();
    let title = match call["rawInput"]["command"].as_str() {
        Some(command) if call["kind"] == "execute" => command,
        _ => title,
    };
    let title = crate::actions::shorten(title, 300);
    match call["kind"].as_str() {
        Some("execute") => format!("run the command: {title}"),
        Some("edit") => format!("change a file: {title}"),
        Some("delete") => format!("delete: {title}"),
        Some("move") => format!("move: {title}"),
        Some("read") => format!("read: {title}"),
        Some("fetch") => format!("open on the web: {title}"),
        _ => format!("use {title}"),
    }
}

/// The answer to a permission request. A yes is for this once only.
fn outcome(options: &Value, yes: bool) -> Value {
    let wanted: &[&str] = if yes {
        &["allow_once", "allow_always"]
    } else {
        &["reject_once", "reject_always"]
    };
    let picked = wanted.iter().find_map(|kind| {
        options
            .as_array()?
            .iter()
            .find(|option| option["kind"].as_str() == Some(kind))
            .map(|option| option["optionId"].clone())
    });
    match picked {
        Some(id) => json!({"outcome": {"outcome": "selected", "optionId": id}}),
        None => json!({"outcome": {"outcome": "cancelled"}}),
    }
}

#[derive(Debug)]
enum Codex {
    Told(Told),
    Done,
    Failed(String),
    Other,
}

/// Interprets one line of `codex exec --json`.
fn read_codex(line: &str) -> Codex {
    let Ok(event) = serde_json::from_str::<Value>(line) else {
        return Codex::Other;
    };
    let item = &event["item"];
    match event["type"].as_str().unwrap_or_default() {
        "item.completed" if item["type"] == "agent_message" => {
            Codex::Told(Told::Text(item["text"].as_str().unwrap_or_default().into()))
        }
        "item.started" => match item["type"].as_str() {
            Some("mcp_tool_call") => Codex::Told(Told::Tool("gesit act".into())),
            Some("command_execution") => Codex::Told(Told::Tool(
                item["command"].as_str().unwrap_or("a command").into(),
            )),
            _ => Codex::Other,
        },
        "turn.completed" => Codex::Done,
        "turn.failed" => Codex::Failed(
            event["error"]["message"]
                .as_str()
                .unwrap_or("it failed without a message")
                .into(),
        ),
        // "error" also reports a connection being tried again, so it does
        // not end anything by itself.
        _ => Codex::Other,
    }
}

async fn exit_detail(child: &mut Child) -> String {
    let mut text = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let read = stderr.read_to_string(&mut text);
        let _ = tokio::time::timeout(Duration::from_millis(500), read).await;
    }
    if text.trim().is_empty() {
        "it stopped without a message".into()
    } else {
        text.trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn harness(cli: &str) -> Harness {
        Harness::new(
            cli,
            None,
            vec![],
            None,
            Some("low".into()),
            std::env::temp_dir(),
        )
        .unwrap()
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_program_is_asked_and_never_waited_for_without_end() {
        let wait = Duration::from_secs(20);
        let said = ask_program("sh", &["-c", "echo 1.2.3; echo no >&2"], wait).await;
        assert_eq!(said.unwrap(), "1.2.3\n");
        assert!(ask_program("sh", &["-c", "exit 3"], wait).await.is_err());
        // A helper it leaves behind keeps the output open.
        let left = ask_program("sh", &["-c", "sleep 30 & echo 4.5.6"], wait).await;
        assert_eq!(left.unwrap(), "4.5.6\n");
        let short = Duration::from_millis(200);
        let slow = ask_program("sh", &["-c", "sleep 30"], short).await;
        assert!(slow.unwrap_err().to_string().contains("took too long"));
    }

    #[test]
    fn what_stands_in_for_a_list_has_no_empty_or_double_entry() {
        let all = KNOWN.iter().map(|known| &known.about);
        for about in all.chain([&CLAUDE_CODE]) {
            for (index, (id, name)) in about.models.iter().enumerate() {
                assert!(!id.is_empty() && !name.is_empty());
                assert!(!about.models[..index].iter().any(|(other, _)| other == id));
            }
        }
    }

    #[test]
    fn every_known_agent_can_be_started_and_found() {
        for known in &KNOWN {
            let made = harness(known.id);
            assert_eq!(made.name(), known.name);
            assert!(known.get.starts_with("https://"));
            assert!(!known.sign_in.is_empty());
        }
        let missing = Harness::new("nobody", None, vec![], None, None, std::env::temp_dir());
        assert!(missing.is_err());
        let own = Harness::new(
            "goose",
            None,
            vec!["goose".into(), "acp".into()],
            None,
            None,
            std::env::temp_dir(),
        )
        .unwrap();
        assert_eq!((own.name(), own.wire), ("goose", Wire::Acp));
        assert_eq!(own.args, ["acp"]);
    }

    #[test]
    fn codex_gets_the_tool_and_may_not_touch_by_itself() {
        let args = harness("codex").codex_args("t0k3n", &["/tmp/a.jpeg".into()]);
        let args = args.unwrap();
        let after = |flag: &str| &args[args.iter().position(|a| a == flag).unwrap() + 1];
        assert_eq!(after("--sandbox"), "read-only");
        assert_eq!(after("--image"), "/tmp/a.jpeg");
        assert_eq!(args.last().unwrap(), "-");
        assert!(args.contains(&r#"mcp_servers.gesit.args=["hands","t0k3n"]"#.to_string()));
        assert!(args.contains(&r#"model_reasoning_effort="low""#.to_string()));
        assert!(!args.iter().any(|arg| arg.contains("dangerously")));
        // Without the tool, nothing of it is mentioned.
        let plain = harness("codex").codex_args("", &[]).unwrap();
        assert!(!plain.iter().any(|arg| arg.contains("mcp_servers")));
    }

    #[test]
    fn codex_events_are_read() {
        let said = r#"{"type":"item.completed","item":{"id":"item_3","type":"agent_message","text":"Chrome is closed."}}"#;
        assert!(
            matches!(read_codex(said), Codex::Told(Told::Text(text)) if text == "Chrome is closed.")
        );
        assert!(matches!(
            read_codex(r#"{"type":"turn.completed","usage":{}}"#),
            Codex::Done
        ));
        let failed = r#"{"type":"turn.failed","error":{"message":"unexpected status 401"}}"#;
        let Codex::Failed(reason) = read_codex(failed) else {
            panic!("a failed turn is a failure")
        };
        let told = harness("codex").explain(&reason).to_string();
        assert!(told.contains("codex login"), "{told}");
    }

    #[test]
    fn updates_become_words_and_tools() {
        // Shapes copied from OpenCode 1.19 and 2.5.
        let mut tools = HashMap::new();
        let words = json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "hi"}});
        assert!(matches!(read_update(&words, &mut tools), Some(Told::Text(text)) if text == "hi"));
        let thought = json!({"sessionUpdate": "agent_thought_chunk", "content": {"type": "text", "text": "hm"}});
        assert!(read_update(&thought, &mut tools).is_none());
        let call = json!({"sessionUpdate": "tool_call", "toolCallId": "1", "title": "bash", "kind": "execute"});
        assert!(matches!(
            read_update(&call, &mut tools),
            Some(Told::Tool(_))
        ));
        let more = json!({"sessionUpdate": "tool_call_update", "toolCallId": "1", "rawInput": {"command": "echo hi"}});
        assert!(read_update(&more, &mut tools).is_none());
        // The question itself may carry no more than the number.
        let asked = with_earlier(&json!({"toolCallId": "1"}), &tools);
        assert_eq!(wish(&asked), "run the command: echo hi");
    }

    #[test]
    fn only_gesits_own_tool_goes_unasked() {
        for title in [
            "gesit_act",
            "gesit/act",
            "mcp__gesit__act",
            "mcp_gesit_act",
            "gesit: act",
            "MCP tool: act (gesit)",
        ] {
            assert!(is_own_tool(&json!({"title": title})), "{title}");
        }
        assert!(!is_own_tool(
            &json!({"title": "gesit_act", "kind": "execute"})
        ));
        assert!(!is_own_tool(&json!({"title": "rm -rf gesit_act"})));
        assert!(!is_own_tool(&json!({"title": "bash"})));
        assert!(is_own_tool(&json!({
            "title": "Call a tool",
            "rawInput": {"ServerName": "gesit", "ToolName": "act"},
        })));
    }

    #[test]
    fn a_yes_is_for_once_and_a_no_is_a_no() {
        let options = json!([
            {"optionId": "once", "kind": "allow_once"},
            {"optionId": "always", "kind": "allow_always"},
            {"optionId": "reject", "kind": "reject_once"},
        ]);
        assert_eq!(outcome(&options, true)["outcome"]["optionId"], "once");
        assert_eq!(outcome(&options, false)["outcome"]["optionId"], "reject");
        assert_eq!(
            outcome(&json!([]), false)["outcome"]["outcome"],
            "cancelled"
        );
    }

    #[test]
    fn a_model_is_chosen_among_those_on_offer() {
        let offered = json!([
            {"id": "model", "category": "model", "options": [{"value": "a/b"}, {"options": [{"value": "c/d"}]}]},
            {"id": "thinking", "category": "thought_level", "options": [{"value": "low"}]},
        ]);
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            wanted_options(&offered, Some("c/d"), Some("low")).unwrap(),
            [pair("model", "c/d"), pair("thinking", "low")]
        );
        assert_eq!(wanted_options(&offered, None, Some("max")).unwrap(), []);
        let wrong = wanted_options(&offered, Some("x"), None).unwrap_err();
        assert!(wrong.to_string().contains("a/b, c/d"), "{wrong}");
    }
}
