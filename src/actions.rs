//! The action protocol: the model writes one JSON object per line and each
//! line is executed the moment it is complete, while the rest of the reply is
//! still being generated.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::frames::Zone;
use crate::pad::Wish;

/// The longest a key or a button is kept down by one action.
const LONGEST_HOLD_MS: u64 = 10_000;
/// The shortest press every application notices.
const SHORTEST_HOLD_MS: u64 = 12;
/// How long a watch lasts when the model does not say, and the most it may
/// ask for, in seconds.
const WATCH_S: f64 = 30.0;
const LONGEST_WATCH_S: f64 = 300.0;
/// The smallest side of a watched rectangle, in pixels.
const SMALLEST_WATCH: f64 = 8.0;
/// One step of a turn: what a hand moves a mouse between two reports.
const TURN_STEP: f64 = 40.0;
/// The most one turn may ask for in either direction, in pixels.
const LONGEST_TURN: f64 = 5_000.0;
/// Between two steps of a turn.
pub const TURN_PAUSE: Duration = Duration::from_millis(4);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Action {
    Click {
        x: f64,
        y: f64,
        #[serde(default)]
        button: Option<Button>,
        #[serde(default)]
        count: Option<u8>,
        /// How long the button stays down.
        #[serde(default)]
        ms: Option<u64>,
    },
    Move {
        x: f64,
        y: f64,
    },
    Drag {
        x: f64,
        y: f64,
        to_x: f64,
        to_y: f64,
    },
    Scroll {
        x: f64,
        y: f64,
        #[serde(default)]
        dx: i32,
        #[serde(default)]
        dy: i32,
    },
    Type {
        text: String,
    },
    Key {
        keys: String,
        /// How long the keys stay down.
        #[serde(default)]
        ms: Option<u64>,
    },
    /// Press keys or a button and keep them down.
    Hold {
        #[serde(default)]
        keys: Option<String>,
        #[serde(default)]
        button: Option<Button>,
    },
    /// Let go of what is held: these, or everything when none is named.
    Release {
        #[serde(default)]
        keys: Option<String>,
        #[serde(default)]
        button: Option<Button>,
    },
    /// Move the sticks and triggers of a game controller and press its
    /// buttons.
    Pad(Wish),
    /// Move the pointer by this much from where it is, for applications that
    /// take the pointer away and only look at its motion.
    Turn {
        #[serde(default)]
        dx: f64,
        #[serde(default)]
        dy: f64,
    },
    Wait {
        ms: u64,
    },
    /// End the turn and wait until a part of the screen changes, at most `s`
    /// seconds. Without a rectangle the whole screen counts.
    Watch {
        #[serde(default)]
        x: Option<f64>,
        #[serde(default)]
        y: Option<f64>,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        h: Option<f64>,
        #[serde(default)]
        s: Option<f64>,
    },
    Look,
    /// Look at another screen from now on, counted from 1. Ends the turn.
    Screen {
        n: usize,
    },
    Say {
        text: String,
    },
    Done {
        #[serde(default)]
        text: String,
    },
    /// Start an application by name, or open a file, folder or web address.
    Open {
        #[serde(default)]
        app: Option<String>,
        #[serde(default)]
        path: Option<String>,
        #[serde(default)]
        url: Option<String>,
    },
    /// Look for files and folders by name.
    Find {
        name: String,
    },
    /// Read a text file, or list a folder.
    Read {
        path: String,
    },
    /// Keep a fact about the user or an application, or the spelling of words
    /// they say.
    Remember {
        #[serde(default)]
        text: String,
        #[serde(default)]
        words: String,
        /// The application or site the fact is about.
        #[serde(default)]
        app: String,
        /// What that application is and what the user does there.
        #[serde(default)]
        about: String,
        /// Where what the fact names is, on the newest screenshot.
        #[serde(default)]
        x: Option<f64>,
        #[serde(default)]
        y: Option<f64>,
    },
    Forget {
        text: String,
    },
    /// Change one of Gesit's own settings because the user asked.
    Set {
        what: String,
        to: String,
    },
    /// Words the user will say for a while, each with what it does at once.
    /// None ends it.
    Live {
        #[serde(default)]
        words: std::collections::BTreeMap<String, crate::live::Does>,
        /// The application or game they are for, so that they can be used
        /// again when it is next in front.
        #[serde(default, rename = "for")]
        app: Option<String>,
        /// The user did not ask for them: the model expects them.
        #[serde(default)]
        prepared: bool,
    },
    /// Use one of the tools of the browser that is connected.
    Browser {
        tool: String,
        #[serde(default)]
        args: serde_json::Value,
    },
}

impl Action {
    /// Actions that touch the desktop, as opposed to talking or pacing.
    pub fn acts_on_desktop(&self) -> bool {
        matches!(
            self,
            Action::Click { .. }
                | Action::Move { .. }
                | Action::Drag { .. }
                | Action::Scroll { .. }
                | Action::Type { .. }
                | Action::Key { .. }
                | Action::Hold { .. }
                | Action::Release { .. }
                | Action::Turn { .. }
                | Action::Pad(_)
        )
    }

    /// Presses something and needs no place on the screen to do it: right
    /// wherever the window stands, also the next time.
    pub fn only_presses(&self) -> bool {
        matches!(
            self,
            Action::Key { .. }
                | Action::Hold { .. }
                | Action::Release { .. }
                | Action::Turn { .. }
                | Action::Pad(_)
        )
    }

    /// Presses keys that bring up something to be looked at before the next
    /// step: the launcher, the overview, another window, a terminal.
    pub fn opens_something(&self) -> bool {
        let Action::Key { keys, .. } = self else {
            return false;
        };
        let keys = keys.to_lowercase();
        let parts: Vec<&str> = keys.split('+').map(str::trim).collect();
        let has = |names: &[&str]| parts.iter().any(|part| names.contains(part));
        has(&["super", "meta", "win", "windows", "cmd", "command"])
            || (has(&["alt", "option"]) && has(&["tab", "t"]))
    }

    /// A short human description, used when asking for approval.
    pub fn describe(&self) -> String {
        match self {
            Action::Click {
                x,
                y,
                button,
                count,
                ms,
            } => {
                let button = match button {
                    Some(Button::Right) => "right click",
                    Some(Button::Middle) => "middle click",
                    _ if count.unwrap_or(1) > 1 => "double click",
                    _ => "click",
                };
                format!("{button} at {x:.0},{y:.0}{}", for_ms(*ms))
            }
            Action::Move { x, y } => format!("move to {x:.0},{y:.0}"),
            Action::Drag { x, y, to_x, to_y } => {
                format!("drag {x:.0},{y:.0} to {to_x:.0},{to_y:.0}")
            }
            Action::Scroll { dx, dy, .. } => format!("scroll {dx},{dy}"),
            Action::Type { text } => format!("type \"{}\"", shorten(text, 80)),
            Action::Key { keys, ms } => format!("press {keys}{}", for_ms(*ms)),
            Action::Hold { keys, button } => {
                format!("hold {}", what_is_held(keys.as_deref(), *button))
            }
            Action::Release {
                keys: None,
                button: None,
            } => "let go of everything".into(),
            Action::Release { keys, button } => {
                format!("let go of {}", what_is_held(keys.as_deref(), *button))
            }
            Action::Turn { dx, dy } => format!("turn {dx:.0},{dy:.0}"),
            Action::Pad(wish) => wish.describe(),
            Action::Wait { ms } => format!("wait {ms} ms"),
            Action::Watch { .. } => match self.watched((0, 0)) {
                Some((None, most)) => format!("watch the screen for {} s", most.as_secs()),
                _ => "watch part of the screen".into(),
            },
            Action::Look => "look".into(),
            Action::Screen { n } => format!("look at screen {n}"),
            Action::Say { text } => format!("say \"{}\"", shorten(text, 80)),
            Action::Done { .. } => "done".into(),
            Action::Open { app, path, url } => {
                let what = app.as_ref().or(path.as_ref()).or(url.as_ref());
                format!("open {}", shorten(what.map_or("", String::as_str), 80))
            }
            Action::Find { name } => format!("find \"{}\"", shorten(name, 60)),
            Action::Read { path } => format!("read {}", shorten(path, 80)),
            Action::Remember {
                text, words, about, ..
            } => {
                let what = [text, about, words]
                    .into_iter()
                    .find(|what| !what.is_empty())
                    .unwrap_or(text);
                format!("remember \"{}\"", shorten(what, 80))
            }
            Action::Forget { text } => format!("forget \"{}\"", shorten(text, 60)),
            Action::Set { what, to } => format!("set {what} to \"{}\"", shorten(to, 40)),
            Action::Live { words, .. } if words.is_empty() => "end live commands".into(),
            Action::Live { words, .. } => match crate::live::Live::new(words) {
                Ok(live) => format!("act on these words at once: {}", live.describe()),
                Err(_) => "act on words at once".into(),
            },
            Action::Browser { tool, args } => {
                let what = ["url", "text", "key", "code", "query"]
                    .iter()
                    .find_map(|name| args[*name].as_str())
                    .map(|what| format!(" \"{}\"", shorten(what, 80)));
                format!(
                    "{}{} in the browser",
                    tool.replace('_', " "),
                    what.unwrap_or_default()
                )
            }
        }
    }
}

impl Action {
    /// What a `watch` looks at, on a screenshot of this size, and for how
    /// long at most. None for every other action.
    pub fn watched(&self, (width, height): (u32, u32)) -> Option<(Option<Zone>, Duration)> {
        let Action::Watch { x, y, w, h, s } = self else {
            return None;
        };
        let most = Duration::from_secs_f64(s.unwrap_or(WATCH_S).clamp(1.0, LONGEST_WATCH_S));
        if [x, y, w, h].iter().all(|side| side.is_none()) {
            return Some((None, most));
        }
        // What was left out reaches to the edge.
        let (width, height) = (f64::from(width.max(1)), f64::from(height.max(1)));
        let span = |start: Option<f64>, length: Option<f64>, whole: f64| {
            let start = start.unwrap_or(0.0).clamp(0.0, whole);
            let end = length.map_or(whole, |length| start + length.max(SMALLEST_WATCH));
            // One at the very edge keeps its smallest size.
            let start = start.min((whole - SMALLEST_WATCH).max(0.0));
            (
                (start / whole) as f32,
                (end.clamp(start, whole) / whole) as f32,
            )
        };
        let (left, right) = span(*x, *w, width);
        let (top, bottom) = span(*y, *h, height);
        Some((Some([left, top, right, bottom]), most))
    }
}

fn for_ms(ms: Option<u64>) -> String {
    ms.map_or_else(String::new, |ms| format!(" for {ms} ms"))
}

/// The keys and the button of a `hold` or a `release`, in words.
fn what_is_held(keys: Option<&str>, button: Option<Button>) -> String {
    let button = button.map(|button| match button {
        Button::Left => "the left button",
        Button::Right => "the right button",
        Button::Middle => "the middle button",
    });
    match (keys, button) {
        (Some(keys), Some(button)) => format!("{keys} and {button}"),
        (Some(one), None) | (None, Some(one)) => one.to_string(),
        (None, None) => "nothing".into(),
    }
}

/// How long one press lasts: as asked, within reason, or just long enough to
/// be noticed.
pub fn press_time(ms: Option<u64>) -> Duration {
    Duration::from_millis(
        ms.unwrap_or(SHORTEST_HOLD_MS)
            .clamp(SHORTEST_HOLD_MS, LONGEST_HOLD_MS),
    )
}

/// One parsed line: the action plus the model's own risk flag.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub action: Action,
    pub risky: bool,
    pub why: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Line {
    Step(Step),
    /// Not an action at all (prose, a fence, a blank line).
    Other,
    /// Looked like an action but could not be used; reported back to the model.
    Invalid(String),
}

pub fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    format!("{cut}…")
}

/// Parses one line of model output.
pub fn parse_line(line: &str) -> Line {
    let line = line.trim().trim_matches('`').trim().trim_end_matches(',');
    if !(line.starts_with('{') && line.ends_with('}')) {
        return Line::Other;
    }
    let value: serde_json::Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(e) => return Line::Invalid(format!("{} ({e})", shorten(line, 120))),
    };
    if value.get("do").is_none() {
        return Line::Other;
    }
    let risky = value
        .get("risky")
        // Some models write it as text.
        .is_some_and(|v| v == true || v.as_str().is_some_and(|v| v.eq_ignore_ascii_case("true")));
    let why = value
        .get("why")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    match serde_json::from_value::<Action>(value) {
        Ok(action) => Line::Step(Step { action, risky, why }),
        Err(e) => Line::Invalid(format!("{} ({e})", shorten(line, 120))),
    }
}

/// A line as the actions on it: one, as asked for, or several that a model
/// ran together without a line break. Anything else comes back whole.
pub fn objects(line: &str) -> Vec<&str> {
    let text = line.trim();
    if !text.starts_with('{') {
        return vec![line];
    }
    let mut pieces = Vec::new();
    let mut stream = serde_json::Deserializer::from_str(text).into_iter::<serde_json::Value>();
    let mut start = 0;
    while let Some(Ok(_)) = stream.next() {
        let end = stream.byte_offset();
        pieces.push(&text[start..end]);
        start = end;
    }
    if pieces.len() < 2 || !text[start..].trim().is_empty() {
        return vec![line];
    }
    pieces
}

/// What a model that answered in prose said to the user, without anything
/// written in the action protocol: that is for the log, not for a person.
pub fn prose(reply: &str) -> String {
    let mut tags = Unwrap::default();
    let mut lines: Vec<String> = reply.lines().flat_map(|line| tags.feed(line)).collect();
    lines.extend(tags.finish());
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .filter(|line| !line.starts_with(['{', '[', '`']))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Takes actions out of the tool-call markup some models wrap them in, no
/// matter what the prompt says:
///
/// ```text
/// <invoke>{"do":"look"}</invoke>
/// <invoke>
/// <parameter name="do">say</parameter>
/// <parameter name="text">Which one?</parameter>
/// </invoke>
/// ```
///
/// Lines go in as the model writes them; what comes out is the same reply
/// as plain lines, each action a JSON object as the protocol asks. The
/// markup itself never comes out, so it is neither shown nor lost.
#[derive(Default)]
pub struct Unwrap {
    /// The call being read, between `<invoke>` and `</invoke>`.
    call: Option<Call>,
}

#[derive(Default)]
struct Call {
    /// From `<invoke name="...">`: the action, when no parameter names it.
    name: Option<String>,
    params: serde_json::Map<String, serde_json::Value>,
    /// The parameter being read: its name and its value so far.
    open: Option<(String, String)>,
    /// What stood between the tags besides parameters.
    body: String,
}

/// Fields that are words even when they look like a number or a flag.
const WORDS: [&str; 7] = ["do", "text", "keys", "button", "press", "why", "for"];

/// The tag that starts at the beginning of `text`: its name, with a leading
/// slash for a closing tag, what else stands inside the brackets, and its
/// length. None for a `<` that does not start a tag.
fn tag(text: &str) -> Option<(&str, &str, usize)> {
    let inside = text.strip_prefix('<')?;
    let end = inside.find('>')?;
    let inside = &inside[..end];
    let name_end = inside
        .char_indices()
        .find(|&(at, c)| {
            !(c.is_ascii_alphanumeric() || "_:-.".contains(c) || (at == 0 && c == '/'))
        })
        .map_or(inside.len(), |(at, _)| at);
    let (name, rest) = inside.split_at(name_end);
    let bare = name.trim_start_matches('/');
    let named = bare.starts_with(|c: char| c.is_ascii_alphabetic());
    // A tag has a name and, after it, nothing or attributes: `a < b` and
    // `<3` are not tags.
    if !named || !(rest.is_empty() || rest.starts_with(char::is_whitespace) || rest == "/") {
        return None;
    }
    Some((name, rest, end + 2))
}

/// The value of `name="..."` among a tag's attributes.
fn attribute<'a>(attributes: &'a str, name: &str) -> Option<&'a str> {
    let at = attributes.find(&format!("{name}="))?;
    let value = &attributes[at + name.len() + 1..];
    let quote = value.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let value = &value[1..];
    Some(&value[..value.find(quote)?])
}

/// What kind of tool-call markup a tag is: its name without any prefix,
/// and whether it closes. None for every other tag.
fn markup(name: &str) -> Option<(&str, bool)> {
    let closes = name.starts_with('/');
    let name = name.trim_start_matches('/');
    let name = name.rsplit(':').next().unwrap_or(name);
    matches!(
        name,
        "invoke" | "parameter" | "function_calls" | "tool_call" | "tool_calls" | "tool_use"
    )
    .then_some((name, closes))
}

/// A line without the tags around the action on it, whatever they are
/// called: `<action>{"do":"look"}</action>` is the action. A line that is
/// not an action between tags comes back as it is, and one that is only
/// tags comes back empty.
fn bare(line: &str) -> &str {
    let mut text = line.trim();
    while let Some((_, _, length)) = tag(text) {
        text = text[length..].trim_start();
    }
    while text.ends_with('>')
        && let Some(at) = text.rfind('<')
        && tag(&text[at..]).is_some_and(|(_, _, length)| at + length == text.len())
    {
        text = text[..at].trim_end();
    }
    // Nothing but tags is nothing at all.
    if text.is_empty() || text.starts_with('{') {
        text
    } else {
        line
    }
}

impl Call {
    /// The call as one line of the protocol.
    fn line(mut self) -> Option<String> {
        let body = self.body.trim();
        if self.params.is_empty() {
            // Only text between the tags: an action already, or words.
            return (!body.is_empty()).then(|| bare(body).to_string());
        }
        if !self.params.contains_key("do") {
            // The whole action as one parameter's value.
            for value in self.params.values() {
                if let Some(text) = value.as_str()
                    && matches!(parse_line(text), Line::Step(_))
                {
                    return Some(text.trim().to_string());
                }
            }
            if let Some(name) = self.name.take() {
                self.params.insert("do".into(), name.into());
            }
        }
        Some(serde_json::Value::Object(self.params).to_string())
    }

    fn close_parameter(&mut self) {
        let Some((name, value)) = self.open.take() else {
            return;
        };
        let typed = if WORDS.contains(&name.as_str()) {
            None
        } else {
            serde_json::from_str::<serde_json::Value>(value.trim())
                .ok()
                .filter(|v| {
                    v.is_number()
                        || v.is_boolean()
                        || (v.is_object() && matches!(name.as_str(), "words" | "args"))
                        || (v.is_array() && matches!(name.as_str(), "left" | "right"))
                })
        };
        // A value on lines of its own loses those line breaks, nothing else.
        let value = value.strip_prefix('\n').unwrap_or(&value);
        let value = value.strip_suffix('\n').unwrap_or(value);
        let value = match name.as_str() {
            "do" | "button" => value.trim(),
            _ => value,
        };
        self.params
            .insert(name, typed.unwrap_or_else(|| value.into()));
    }
}

impl Unwrap {
    /// Takes one line of the reply and returns the lines it completes.
    pub fn feed(&mut self, line: &str) -> Vec<String> {
        let mut out = Vec::new();
        // What of this line stands outside any call.
        let mut plain = String::new();
        let mut rest = line;
        while !rest.is_empty() {
            let Some(at) = rest.find('<') else {
                self.text(rest, &mut plain);
                break;
            };
            self.text(&rest[..at], &mut plain);
            rest = &rest[at..];
            let found = tag(rest).and_then(|(name, attributes, length)| {
                markup(name).map(|(kind, closes)| (kind, closes, attributes, length))
            });
            let Some((kind, closes, attributes, length)) = found else {
                // Not markup: a character like any other.
                self.text("<", &mut plain);
                rest = &rest[1..];
                continue;
            };
            let whole = &rest[..length];
            rest = &rest[length..];
            let in_value = self.call.as_ref().is_some_and(|call| call.open.is_some());
            match (kind, closes) {
                ("parameter", true) => {
                    if let Some(call) = &mut self.call {
                        call.close_parameter();
                    }
                }
                // Inside a value only its own closing tag means anything.
                _ if in_value => self.text(whole, &mut plain),
                ("invoke", false) => {
                    out.push(bare(&plain).to_string());
                    plain.clear();
                    // A call that was never closed ends where the next begins.
                    out.extend(self.call.take().and_then(Call::line));
                    self.call = Some(Call {
                        name: attribute(attributes, "name").map(str::to_string),
                        ..Call::default()
                    });
                }
                ("invoke", true) => out.extend(self.call.take().and_then(Call::line)),
                ("parameter", false) => {
                    if let Some(call) = &mut self.call {
                        let name = attribute(attributes, "name").unwrap_or_default();
                        call.open = Some((name.to_string(), String::new()));
                    }
                }
                // Wrappers around calls: dropped.
                _ => {}
            }
        }
        match &mut self.call {
            // The line ended inside a call: its text goes on.
            Some(call) => match &mut call.open {
                Some((_, value)) => value.push('\n'),
                None => call.body.push('\n'),
            },
            None => out.push(bare(&plain).to_string()),
        }
        out.retain(|text| !text.trim().is_empty());
        out
    }

    fn text(&mut self, text: &str, plain: &mut String) {
        match &mut self.call {
            Some(call) => match &mut call.open {
                Some((_, value)) => value.push_str(text),
                None => call.body.push_str(text),
            },
            None => plain.push_str(text),
        }
    }

    /// The reply is over. A call cut off between its parameters still
    /// counts; one cut off inside a value does not, for half a sentence or
    /// half a number is not what the model meant.
    pub fn finish(&mut self) -> Option<String> {
        let call = self.call.take()?;
        if call.open.is_some() {
            return None;
        }
        call.line()
    }
}

/// Splits a stream of text deltas into complete lines.
#[derive(Default)]
pub struct LineSplitter {
    buf: String,
}

impl LineSplitter {
    pub fn feed(&mut self, delta: &str) -> Vec<String> {
        self.buf.push_str(delta);
        let mut lines = Vec::new();
        while let Some(pos) = self.buf.find('\n') {
            let line: String = self.buf.drain(..=pos).collect();
            lines.push(line.trim_end_matches(['\n', '\r']).to_string());
        }
        lines
    }

    /// The last line, which has no trailing newline.
    pub fn finish(&mut self) -> Option<String> {
        if self.buf.trim().is_empty() {
            self.buf.clear();
            return None;
        }
        Some(std::mem::take(&mut self.buf))
    }
}

/// One of the screens there are, as the user and the model count them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenInfo {
    /// From 1.
    pub n: usize,
    /// Its size in the desktop's own units.
    pub width: u32,
    pub height: u32,
    /// Where it stands among the others, in the same units.
    pub at: (i32, i32),
    /// The one Gesit sees and acts on.
    pub active: bool,
}

/// What the model is told with each screenshot when there are several
/// screens; nothing when there is one.
pub fn screens_note(screens: &[ScreenInfo]) -> String {
    let others: Vec<String> = screens
        .iter()
        .filter(|screen| !screen.active)
        .map(|screen| screen.n.to_string())
        .collect();
    let Some(active) = screens.iter().find(|screen| screen.active) else {
        return String::new();
    };
    let Some(first) = others.first() else {
        return String::new();
    };
    format!(
        "Screen {} of {} (the other{}: {}). {{\"do\":\"screen\",\"n\":{first}}} shows another.",
        active.n,
        screens.len(),
        if others.len() > 1 { "s" } else { "" },
        others.join(", "),
    )
}

/// The place in the list of the screen the model calls `n`.
pub fn screen_index(n: usize, screens: usize) -> Result<usize, String> {
    if (1..=screens).contains(&n) {
        return Ok(n - 1);
    }
    Err(match screens {
        0 | 1 => "there is only one screen to look at".into(),
        _ => format!("there is no screen {n}: they are numbered 1 to {screens}"),
    })
}

/// Where a screen lies among the others, in the units the system lists its
/// screens in.
#[cfg(any(not(target_os = "linux"), test))]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// The same screen in the units the pointer is moved in. Those can differ
/// from the units screens are listed in, on Windows for a program that does
/// not ask for the real pixels, but by the same factor for every screen:
/// the one between the main screen as listed and `pointer_main`, its size
/// as the input interface has it.
#[cfg(any(not(target_os = "linux"), test))]
pub fn in_pointer_units(area: Area, main: Area, pointer_main: (i32, i32)) -> Area {
    let (wide, high) = (pointer_main.0.max(1), pointer_main.1.max(1));
    if area.width == 0 || area.height == 0 || main.width == 0 || main.height == 0 {
        // Nothing is known about it: the main screen.
        return Area {
            x: 0,
            y: 0,
            width: wide as u32,
            height: high as u32,
        };
    }
    let across = f64::from(wide) / f64::from(main.width);
    let down = f64::from(high) / f64::from(main.height);
    Area {
        x: (f64::from(area.x) * across).round() as i32,
        y: (f64::from(area.y) * down).round() as i32,
        width: (f64::from(area.width) * across).round() as u32,
        height: (f64::from(area.height) * down).round() as u32,
    }
}

/// A point of a screen, given as fractions of its width and height, among
/// all of them.
#[cfg(any(not(target_os = "linux"), test))]
pub fn on_screen(x: f64, y: f64, area: Area) -> (i32, i32) {
    let picture = (area.width, area.height);
    // `to_desktop` takes a point of a picture; a picture as large as the
    // screen makes the fractions into its coordinates.
    let (dx, dy) = to_desktop(
        x * f64::from(area.width),
        y * f64::from(area.height),
        picture,
        (area.width as i32, area.height as i32),
    );
    (area.x + dx as i32, area.y + dy as i32)
}

/// A `turn` as the small motions it is made with, in the desktop's units: an
/// application that follows the pointer misses one large jump.
pub fn turn_steps(dx: f64, dy: f64, image: (u32, u32), desktop: (i32, i32)) -> Vec<(f64, f64)> {
    let scaled = |by: f64, image: u32, desktop: i32| {
        by.clamp(-LONGEST_TURN, LONGEST_TURN) * f64::from(desktop.max(1)) / f64::from(image.max(1))
    };
    let dx = scaled(dx, image.0, desktop.0);
    let dy = scaled(dy, image.1, desktop.1);
    let steps = (dx.abs().max(dy.abs()) / TURN_STEP).ceil();
    vec![(dx / steps, dy / steps); steps as usize]
}

/// The same steps for a system that takes whole units only. What rounding
/// drops from one step goes into the next, so the turn ends where it should.
#[cfg(any(not(target_os = "linux"), test))]
pub fn whole_steps(steps: &[(f64, f64)]) -> Vec<(i32, i32)> {
    let (mut to, mut at) = ((0.0, 0.0), (0, 0));
    steps
        .iter()
        .map(|(dx, dy)| {
            to = (to.0 + dx, to.1 + dy);
            let next = (to.0.round() as i32, to.1.round() as i32);
            let step = (next.0 - at.0, next.1 - at.1);
            at = next;
            step
        })
        .collect()
}

/// Maps a point in the screenshot the model saw to desktop coordinates.
pub fn to_desktop(x: f64, y: f64, image: (u32, u32), desktop: (i32, i32)) -> (f64, f64) {
    let (iw, ih) = (image.0.max(1) as f64, image.1.max(1) as f64);
    let (dw, dh) = (desktop.0.max(1) as f64, desktop.1.max(1) as f64);
    let dx = (x.clamp(0.0, iw - 1.0) + 0.5) * dw / iw;
    let dy = (y.clamp(0.0, ih - 1.0) + 0.5) * dh / ih;
    (dx.min(dw - 1.0), dy.min(dh - 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(line: &str) -> Step {
        match parse_line(line) {
            Line::Step(step) => step,
            other => panic!("expected a step, got {other:?}"),
        }
    }

    #[test]
    fn actions_run_together_on_one_line_are_told_apart() {
        assert_eq!(
            objects(r#"{"do":"wait","ms":2000}{"do":"look"}"#),
            vec![r#"{"do":"wait","ms":2000}"#, r#"{"do":"look"}"#]
        );
        assert_eq!(objects(r#"{"do":"wait","ms":2000} {"do":"look"}"#).len(), 2);
        // One action, prose and broken lines stay as they are.
        for whole in [
            r#"{"do":"look"}"#,
            "It is a settings window.",
            r#"{"do":"look"}{"do":"#,
            r#"{"do":"look"}, then wait"#,
            "",
        ] {
            assert_eq!(objects(whole), vec![whole], "{whole:?}");
        }
    }

    /// A whole reply through the unwrapper, as the agent feeds it.
    fn unwrapped(reply: &str) -> Vec<String> {
        let mut tags = Unwrap::default();
        let mut lines: Vec<String> = reply.lines().flat_map(|line| tags.feed(line)).collect();
        lines.extend(tags.finish());
        lines
    }

    fn steps(reply: &str) -> Vec<Action> {
        unwrapped(reply)
            .iter()
            .flat_map(|line| objects(line))
            .map(|piece| step(piece).action)
            .collect()
    }

    #[test]
    fn actions_between_tool_call_tags_are_actions() {
        // Both as seen on the bar, which showed them instead of doing them.
        assert_eq!(
            steps(
                r#"<invoke>{"do":"click","x":545,"y":522,"button":"right"}</invoke> <invoke>{"do":"look"}</invoke>"#
            ),
            vec![
                Action::Click {
                    x: 545.0,
                    y: 522.0,
                    button: Some(Button::Right),
                    count: None,
                    ms: None
                },
                Action::Look
            ]
        );
        let spelled_out = "<invoke>\n<parameter name=\"do\">say</parameter>\n<parameter name=\"text\">Mau balas apa ke pesan \"mitra keluarga bekasi timur\"?</parameter>\n</invoke>\n<invoke>\n<parameter name=\"do\">done</parameter>\n<parameter name=\"text\">Menunggu.</parameter>\n</invoke>";
        let expected = vec![
            Action::Say {
                text: "Mau balas apa ke pesan \"mitra keluarga bekasi timur\"?".into(),
            },
            Action::Done {
                text: "Menunggu.".into(),
            },
        ];
        assert_eq!(steps(spelled_out), expected);
        // The same on one line, and inside the wrapper some models add.
        assert_eq!(steps(&spelled_out.replace('\n', " ")), expected);
        assert_eq!(
            steps(&format!(
                "<function_calls>\n{spelled_out}\n</function_calls>"
            )),
            expected
        );
    }

    #[test]
    fn parameters_become_the_kind_of_value_the_action_takes() {
        assert_eq!(
            steps(
                "<invoke name=\"click\">\n<parameter name=\"x\">640</parameter>\n<parameter name=\"y\">360.5</parameter>\n<parameter name=\"count\">2</parameter>\n</invoke>"
            ),
            vec![Action::Click {
                x: 640.0,
                y: 360.5,
                button: None,
                count: Some(2),
                ms: None
            }]
        );
        // Text stays text even when it reads as a number, and keeps its
        // line breaks and its angle brackets.
        assert_eq!(
            steps(
                "<invoke>\n<parameter name=\"do\">type</parameter>\n<parameter name=\"text\">2026</parameter>\n</invoke>\n<invoke><parameter name=\"do\">type</parameter><parameter name=\"text\">if a < b:\n  <b>x</b></parameter></invoke>"
            ),
            vec![
                Action::Type {
                    text: "2026".into()
                },
                Action::Type {
                    text: "if a < b:\n  <b>x</b>".into()
                }
            ]
        );
        // The words of live commands are an object.
        assert_eq!(
            steps(
                "<invoke name=\"live\"><parameter name=\"words\">{\"up\":\"up\"}</parameter></invoke>"
            ),
            vec![Action::Live {
                words: [("up".to_string(), crate::live::Does::Keys("up".into()))].into(),
                app: None,
                prepared: false,
            }]
        );
        let risky = unwrapped(
            "<invoke><parameter name=\"do\">key</parameter><parameter name=\"keys\">enter</parameter><parameter name=\"risky\">true</parameter><parameter name=\"why\">sends it</parameter></invoke>",
        );
        let risky = step(&risky[0]);
        assert!(risky.risky);
        assert_eq!(risky.why.as_deref(), Some("sends it"));
        // The whole action as one parameter.
        assert_eq!(
            steps(
                "<invoke name=\"act\"><parameter name=\"action\">{\"do\":\"look\"}</parameter></invoke>"
            ),
            vec![Action::Look]
        );
    }

    #[test]
    fn prepared_live_commands_say_what_they_are_for() {
        assert_eq!(
            steps(r#"{"do":"live","words":{"up":"up"},"for":"2048","prepared":true}"#),
            vec![Action::Live {
                words: [("up".to_string(), crate::live::Does::Keys("up".into()))].into(),
                app: Some("2048".into()),
                prepared: true,
            }]
        );
    }

    #[test]
    fn a_press_is_told_from_what_needs_a_place_or_a_look() {
        let one = |line: &str| steps(line).remove(0);
        for line in [
            r#"{"do":"key","keys":"right"}"#,
            r#"{"do":"hold","keys":"w"}"#,
            r#"{"do":"release"}"#,
            r#"{"do":"turn","dx":240,"dy":0}"#,
        ] {
            assert!(one(line).only_presses(), "{line}");
            assert!(!one(line).opens_something(), "{line}");
        }
        for line in [
            r#"{"do":"click","x":1,"y":2}"#,
            r#"{"do":"type","text":"a"}"#,
            r#"{"do":"look"}"#,
        ] {
            assert!(!one(line).only_presses(), "{line}");
        }
        for keys in ["super", "Super+d", "alt+tab", "ctrl+alt+t", "cmd+space"] {
            let line = format!(r#"{{"do":"key","keys":"{keys}"}}"#);
            assert!(one(&line).opens_something(), "{keys}");
        }
        for keys in ["ctrl+t", "alt+left", "t", "tab"] {
            let line = format!(r#"{{"do":"key","keys":"{keys}"}}"#);
            assert!(!one(&line).opens_something(), "{keys}");
        }
    }

    #[test]
    fn other_tags_around_an_action_are_dropped_and_plain_replies_pass() {
        assert_eq!(
            steps("<tool_call>{\"do\":\"look\"}</tool_call>"),
            vec![Action::Look]
        );
        assert_eq!(
            steps("<action>\n{\"do\":\"wait\",\"ms\":5}\n</action>"),
            vec![Action::Wait { ms: 5 }]
        );
        assert_eq!(steps("<json>{\"do\":\"look\"}</json>"), vec![Action::Look]);
        // What the protocol asks for goes through untouched.
        for plain in [
            r#"{"do":"type","text":"a < b and <b>bold</b>"}"#,
            r#"{"do":"click","x":1,"y":2}"#,
            "It is a settings window.",
            "1 < 2, and I <3 this.",
        ] {
            assert_eq!(unwrapped(plain), vec![plain], "{plain:?}");
        }
    }

    #[test]
    fn a_call_cut_off_inside_a_value_is_not_carried_out() {
        assert_eq!(
            unwrapped(
                "<invoke>\n<parameter name=\"do\">type</parameter>\n<parameter name=\"text\">half a sen"
            ),
            Vec::<String>::new()
        );
        // Cut off after its last parameter, it is whole.
        assert_eq!(
            steps("<invoke>\n<parameter name=\"do\">look</parameter>"),
            vec![Action::Look]
        );
        // A call that names no action is not one, and is not prose either.
        let nameless = "<invoke>\n<parameter name=\"x\">1</parameter>\n</invoke>";
        assert_eq!(parse_line(&unwrapped(nameless)[0]), Line::Other);
        assert_eq!(prose(nameless), "");
    }

    #[test]
    fn tool_call_tags_are_never_words_for_a_person() {
        assert_eq!(
            prose(
                "<invoke> <parameter name=\"do\">say</parameter> <parameter name=\"text\">Hi</parameter> </invoke>"
            ),
            ""
        );
        assert_eq!(
            prose("<invoke>{\"do\":\"look\"}</invoke>\nI will look."),
            "I will look."
        );
    }

    #[test]
    fn only_words_for_a_person_are_passed_on_as_prose() {
        assert_eq!(
            prose("It is a settings window."),
            "It is a settings window."
        );
        assert_eq!(prose("One.\n\n  Two.  \n"), "One.\nTwo.");
        assert_eq!(
            prose("{\"do\":\"wait\",\"ms\":2000}\n{\"do\":\"look\"}"),
            ""
        );
        assert_eq!(
            prose("```json\n{\"do\":\"look\"}\n```\nI will look."),
            "I will look."
        );
    }

    #[test]
    fn parses_a_click_with_defaults() {
        let s = step(r#"{"do":"click","x":640,"y":360}"#);
        assert_eq!(
            s.action,
            Action::Click {
                x: 640.0,
                y: 360.0,
                button: None,
                count: None,
                ms: None
            }
        );
        assert!(!s.risky);
    }

    #[test]
    fn parses_buttons_counts_and_floats() {
        let s = step(r#"{"do":"click","x":10.5,"y":2,"button":"right","count":2}"#);
        assert_eq!(
            s.action,
            Action::Click {
                x: 10.5,
                y: 2.0,
                button: Some(Button::Right),
                count: Some(2),
                ms: None
            }
        );
    }

    #[test]
    fn risk_flag_and_reason_are_kept() {
        let s = step(r#"{"do":"key","keys":"enter","risky":true,"why":"sends the email"}"#);
        assert!(s.risky);
        assert_eq!(s.why.as_deref(), Some("sends the email"));
        assert_eq!(
            s.action,
            Action::Key {
                keys: "enter".into(),
                ms: None
            }
        );
    }

    #[test]
    fn keys_and_buttons_can_be_held_and_let_go() {
        let walk = step(r#"{"do":"key","keys":"w","ms":800}"#).action;
        assert_eq!(
            walk,
            Action::Key {
                keys: "w".into(),
                ms: Some(800)
            }
        );
        assert_eq!(walk.describe(), "press w for 800 ms");
        let dig = step(r#"{"do":"click","x":5,"y":6,"ms":1500}"#).action;
        assert_eq!(dig.describe(), "click at 5,6 for 1500 ms");
        for (line, said) in [
            (r#"{"do":"hold","keys":"shift+w"}"#, "hold shift+w"),
            (r#"{"do":"hold","button":"left"}"#, "hold the left button"),
            (r#"{"do":"release","keys":"w"}"#, "let go of w"),
            (
                r#"{"do":"release","keys":"w","button":"right"}"#,
                "let go of w and the right button",
            ),
            (r#"{"do":"release"}"#, "let go of everything"),
            (r#"{"do":"turn","dx":240,"dy":0}"#, "turn 240,0"),
            (r#"{"do":"turn","dy":-30}"#, "turn 0,-30"),
        ] {
            let action = step(line).action;
            assert_eq!(action.describe(), said);
            assert!(action.acts_on_desktop(), "{line}");
        }
        assert_eq!(press_time(None), Duration::from_millis(12));
        assert_eq!(press_time(Some(0)), Duration::from_millis(12));
        assert_eq!(press_time(Some(800)), Duration::from_millis(800));
        assert_eq!(press_time(Some(99_000)), Duration::from_secs(10));
    }

    #[test]
    fn a_watch_names_a_part_of_the_screen_and_a_limit() {
        let size = (1280, 720);
        let watch = |line: &str| step(line).action.watched(size).unwrap();
        assert_eq!(
            watch(r#"{"do":"watch","x":320,"y":180,"w":640,"h":360,"s":60}"#),
            (Some([0.25, 0.25, 0.75, 0.75]), Duration::from_secs(60))
        );
        assert_eq!(watch(r#"{"do":"watch"}"#), (None, Duration::from_secs(30)));
        // Kept within bounds, whatever the model wrote.
        assert_eq!(watch(r#"{"do":"watch","s":0}"#).1, Duration::from_secs(1));
        assert_eq!(
            watch(r#"{"do":"watch","s":9999}"#).1,
            Duration::from_secs(300)
        );
        assert_eq!(
            watch(r#"{"do":"watch","x":640,"w":9000}"#).0,
            Some([0.5, 0.0, 1.0, 1.0])
        );
        // Nothing is too small to see a change in.
        for line in [
            r#"{"do":"watch","x":100,"y":100,"w":0,"h":0}"#,
            r#"{"do":"watch","x":5000,"y":5000,"w":10,"h":10}"#,
        ] {
            let [left, top, right, bottom] = watch(line).0.unwrap();
            assert!((right - left) * 1280.0 > 7.9, "{line}");
            assert!((bottom - top) * 720.0 > 7.9, "{line}");
            assert!(right <= 1.0 && bottom <= 1.0, "{line}");
        }
        let action = step(r#"{"do":"watch"}"#).action;
        assert!(!action.acts_on_desktop());
        assert_eq!(action.describe(), "watch the screen for 30 s");
        assert_eq!(Action::Look.watched(size), None);
    }

    #[test]
    fn a_turn_is_made_in_small_steps_that_add_up() {
        // A 1280x720 screenshot of a 2560x1440 desktop.
        let steps = turn_steps(240.0, -30.0, (1280, 720), (2560, 1440));
        assert_eq!(steps.len(), 12);
        let sum = steps.iter().fold((0.0, 0.0), |a, s| (a.0 + s.0, a.1 + s.1));
        assert!((sum.0 - 480.0).abs() < 0.001 && (sum.1 + 60.0).abs() < 0.001);
        assert!(steps.iter().all(|s| s.0.abs() <= 40.0 && s.1.abs() <= 40.0));
        assert!(turn_steps(0.0, 0.0, (1280, 720), (1280, 720)).is_empty());
        assert_eq!(turn_steps(3.0, 0.0, (4, 4), (4, 4)), [(3.0, 0.0)]);
        // One that would never end is cut short.
        assert_eq!(turn_steps(1e12, 0.0, (4, 4), (4, 4)).len(), 125);
        // Whole units lose nothing on the way.
        let whole = whole_steps(&[(0.4, -0.4); 10]);
        assert!(whole.iter().all(|s| s.0.abs() <= 1 && s.1.abs() <= 1));
        let sum = whole.iter().fold((0, 0), |a, s| (a.0 + s.0, a.1 + s.1));
        assert_eq!(sum, (4, -4));
    }

    #[test]
    fn a_controller_action_takes_any_of_its_parts() {
        let all = step(
            r#"{"do":"pad","left":[0.7,-1],"right":[0,0],"lt":0,"rt":1.0,"press":"a+rb","ms":400}"#,
        )
        .action;
        assert!(all.acts_on_desktop());
        let Action::Pad(wish) = &all else {
            panic!("not a controller action: {all:?}")
        };
        assert_eq!(wish.left, Some([0.7, -1.0]));
        assert_eq!(
            (wish.lt, wish.rt, wish.ms),
            (Some(0.0), Some(1.0), Some(400))
        );
        assert_eq!(wish.press.as_deref(), Some("a+rb"));
        assert_eq!(
            step(r#"{"do":"pad","press":"start","risky":true}"#).action,
            Action::Pad(Wish {
                press: Some("start".into()),
                ..Wish::default()
            })
        );
        // A stick has two directions.
        assert!(matches!(
            parse_line(r#"{"do":"pad","left":[0.7]}"#),
            Line::Invalid(_)
        ));
        // The same as a tool call.
        assert_eq!(
            steps(
                "<invoke name=\"pad\"><parameter name=\"left\">[0.5, 0]</parameter><parameter name=\"press\">a</parameter></invoke>"
            ),
            vec![Action::Pad(Wish {
                left: Some([0.5, 0.0]),
                press: Some("a".into()),
                ..Wish::default()
            })]
        );
    }

    #[test]
    fn the_model_is_told_about_other_screens_only_when_there_are_any() {
        let screens = |count: usize, active: usize| -> Vec<ScreenInfo> {
            (1..=count)
                .map(|n| ScreenInfo {
                    n,
                    width: 1920,
                    height: 1080,
                    at: (0, 0),
                    active: n == active,
                })
                .collect()
        };
        assert_eq!(screens_note(&[]), "");
        assert_eq!(screens_note(&screens(1, 1)), "");
        assert_eq!(
            screens_note(&screens(2, 1)),
            r#"Screen 1 of 2 (the other: 2). {"do":"screen","n":2} shows another."#
        );
        assert_eq!(
            screens_note(&screens(3, 2)),
            r#"Screen 2 of 3 (the others: 1, 3). {"do":"screen","n":1} shows another."#
        );
        let action = step(r#"{"do":"screen","n":2}"#).action;
        assert_eq!(action, Action::Screen { n: 2 });
        assert!(!action.acts_on_desktop());
        assert_eq!(screen_index(2, 2), Ok(1));
        assert_eq!(screen_index(1, 1), Ok(0));
        for (n, count) in [(0, 2), (3, 2), (2, 1), (1, 0)] {
            assert!(screen_index(n, count).is_err(), "{n} of {count}");
        }
    }

    #[test]
    fn a_point_lands_on_the_right_screen() {
        let area = |x, y, width, height| Area {
            x,
            y,
            width,
            height,
        };
        let main = area(0, 0, 2560, 1440);
        // The pointer counts as the list does.
        let same = |screen| in_pointer_units(screen, main, (2560, 1440));
        assert_eq!(on_screen(0.5, 0.5, same(main)), (1280, 720));
        let left = area(-1920, 360, 1920, 1080);
        assert_eq!(same(left), left);
        assert_eq!(on_screen(0.0, 0.0, same(left)), (-1920, 360));
        assert_eq!(on_screen(1.0, 1.0, same(left)), (-1, 1439));
        // A program that sees the main screen at half its pixels.
        let half = in_pointer_units(area(2560, 0, 1920, 1080), main, (1280, 720));
        assert_eq!(half, area(1280, 0, 960, 540));
        // Nothing known about the list: the main screen, as before.
        assert_eq!(
            in_pointer_units(Area::default(), Area::default(), (1280, 720)),
            area(0, 0, 1280, 720)
        );
    }

    #[test]
    fn prose_and_fences_are_ignored() {
        assert_eq!(parse_line("I will click the button."), Line::Other);
        assert_eq!(parse_line("```json"), Line::Other);
        assert_eq!(parse_line(""), Line::Other);
        assert_eq!(parse_line(r#"{"note":"no do key"}"#), Line::Other);
    }

    #[test]
    fn fenced_or_comma_terminated_actions_still_parse() {
        assert_eq!(step(r#"`{"do":"look"}`"#).action, Action::Look);
        assert_eq!(step(r#"{"do":"look"},"#).action, Action::Look);
    }

    #[test]
    fn unknown_or_broken_actions_are_invalid() {
        assert!(matches!(
            parse_line(r#"{"do":"teleport"}"#),
            Line::Invalid(_)
        ));
        assert!(matches!(
            parse_line(r#"{"do":"click","x":1}"#),
            Line::Invalid(_)
        ));
        assert!(matches!(
            parse_line(r#"{"do":"click" "x":1}"#),
            Line::Invalid(_)
        ));
    }

    #[test]
    fn done_text_is_optional() {
        assert_eq!(
            step(r#"{"do":"done"}"#).action,
            Action::Done {
                text: String::new()
            }
        );
    }

    #[test]
    fn splitter_yields_lines_as_they_complete() {
        let mut s = LineSplitter::default();
        assert!(s.feed(r#"{"do":"cl"#).is_empty());
        assert_eq!(
            s.feed("ick\",\"x\":1,\"y\":2}\n{\"do\":"),
            vec![r#"{"do":"click","x":1,"y":2}"#.to_string()]
        );
        assert_eq!(
            s.feed("\"look\"}\r\n"),
            vec![r#"{"do":"look"}"#.to_string()]
        );
        assert_eq!(s.finish(), None);
    }

    #[test]
    fn splitter_returns_the_unterminated_last_line() {
        let mut s = LineSplitter::default();
        s.feed("{\"do\":\"done\"}");
        assert_eq!(s.finish().as_deref(), Some("{\"do\":\"done\"}"));
        assert_eq!(s.finish(), None);
    }

    #[test]
    fn coordinates_scale_to_the_desktop() {
        // A 1280x720 screenshot of a 2560x1440 desktop.
        let (x, y) = to_desktop(640.0, 360.0, (1280, 720), (2560, 1440));
        assert!((x - 1281.0).abs() < 0.01 && (y - 721.0).abs() < 0.01);
    }

    #[test]
    fn coordinates_are_clamped_to_the_screen() {
        let (x, y) = to_desktop(5000.0, -20.0, (1280, 720), (1920, 1080));
        assert!(x <= 1919.0 && x > 1900.0);
        assert!((0.0..1.0).contains(&y));
    }

    #[test]
    fn long_text_is_shortened_on_a_character_boundary() {
        assert_eq!(shorten("héllo wörld", 5), "héllo…");
        assert_eq!(shorten("short", 10), "short");
    }
}
