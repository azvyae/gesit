//! The action protocol: the model writes one JSON object per line and each
//! line is executed the moment it is complete, while the rest of the reply is
//! still being generated.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Action {
    Click {
        x: f64,
        y: f64,
        #[serde(default)]
        button: Option<Button>,
        #[serde(default)]
        count: Option<u8>,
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
    },
    Wait {
        ms: u64,
    },
    Look,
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
    /// Keep a fact about the user, or the spelling of words they say.
    Remember {
        #[serde(default)]
        text: String,
        #[serde(default)]
        words: String,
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
        )
    }

    /// A short human description, used when asking for approval.
    pub fn describe(&self) -> String {
        match self {
            Action::Click {
                x,
                y,
                button,
                count,
            } => {
                let button = match button {
                    Some(Button::Right) => "right click",
                    Some(Button::Middle) => "middle click",
                    _ if count.unwrap_or(1) > 1 => "double click",
                    _ => "click",
                };
                format!("{button} at {x:.0},{y:.0}")
            }
            Action::Move { x, y } => format!("move to {x:.0},{y:.0}"),
            Action::Drag { x, y, to_x, to_y } => {
                format!("drag {x:.0},{y:.0} to {to_x:.0},{to_y:.0}")
            }
            Action::Scroll { dx, dy, .. } => format!("scroll {dx},{dy}"),
            Action::Type { text } => format!("type \"{}\"", shorten(text, 80)),
            Action::Key { keys } => format!("press {keys}"),
            Action::Wait { ms } => format!("wait {ms} ms"),
            Action::Look => "look".into(),
            Action::Say { text } => format!("say \"{}\"", shorten(text, 80)),
            Action::Done { .. } => "done".into(),
            Action::Open { app, path, url } => {
                let what = app.as_ref().or(path.as_ref()).or(url.as_ref());
                format!("open {}", shorten(what.map_or("", String::as_str), 80))
            }
            Action::Find { name } => format!("find \"{}\"", shorten(name, 60)),
            Action::Read { path } => format!("read {}", shorten(path, 80)),
            Action::Remember { text, words } => {
                let what = if text.is_empty() { words } else { text };
                format!("remember \"{}\"", shorten(what, 80))
            }
            Action::Forget { text } => format!("forget \"{}\"", shorten(text, 60)),
            Action::Set { what, to } => format!("set {what} to \"{}\"", shorten(to, 40)),
            Action::Live { words } if words.is_empty() => "end live commands".into(),
            Action::Live { words } => match crate::live::Live::new(words) {
                Ok(live) => format!("act on these words at once: {}", live.describe()),
                Err(_) => "act on words at once".into(),
            },
        }
    }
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
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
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
const WORDS: [&str; 5] = ["do", "text", "keys", "button", "why"];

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
                .filter(|v| v.is_number() || v.is_boolean() || (v.is_object() && name == "words"))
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
                    count: None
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
                count: Some(2)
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
                words: [("up".to_string(), crate::live::Does::Keys("up".into()))].into()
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
                count: None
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
                count: Some(2)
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
                keys: "enter".into()
            }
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
