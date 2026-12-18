//! The wire between the `gesit` command and the daemon: one JSON line in,
//! JSON lines out, over a Unix socket only the user can reach.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Ask {
        text: String,
        /// Absolute paths of files to attach.
        #[serde(default)]
        files: Vec<String>,
        #[serde(default)]
        camera: bool,
        /// False to answer without looking at or touching the screen.
        #[serde(default = "yes")]
        screen: bool,
    },
    Listen {
        mode: ListenMode,
    },
    Stop,
    Status,
    /// What the settings window shows: the same as `Status`, as JSON.
    State,
    Approve {
        yes: bool,
    },
    /// The config changed: start over with it.
    Reload,
    /// Change what is done with what is heard: captions, Assist.
    Hear {
        control: crate::wishes::Control,
    },
    /// What the panel shows: the mode, the talk, the help on offer.
    Board,
    /// Typed into the panel: what to say to the others, a question, or a
    /// request.
    Tell {
        text: String,
    },
    /// Asked for with a click: what helps now, or one kind of help.
    Help {
        #[serde(default)]
        want: Want,
    },
    /// Open the panel, or bring it to the front.
    Panel,
    /// Which screens Gesit can look at. `reshare` has the desktop ask the
    /// user anew which ones to share.
    Screens {
        #[serde(default)]
        reshare: bool,
    },
    /// Show on the bar where Gesit's feedback appears.
    Preview,
    /// An agent working on a request wants something done on the desktop
    /// (see `crate::hands`).
    Hands {
        token: String,
        steps: Vec<serde_json::Value>,
    },
    /// An AI app on this computer wants one of Gesit's tools used (see
    /// `crate::mcp`).
    Tool {
        /// What the app calls itself.
        #[serde(default)]
        from: String,
        name: String,
        #[serde(default)]
        arguments: serde_json::Value,
    },
    /// The names of the browsers that are connected, one a line, the one in
    /// use last; empty for none.
    Companions,
    /// A browser's companion is here: from now on this connection carries
    /// tool calls to it and what came of them (see `crate::companion`).
    Companion {
        browser: String,
    },
    /// Empty the memory or ground it again (`crate::memory`).
    Memory {
        act: MemoryAct,
    },
    Quit,
}

/// What is done to the memory from the settings window or `gesit memory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryAct {
    /// Empties it, keeps one backup, and grounds it again.
    Clear,
    /// Finds again what this computer is and how it is used.
    Ground,
}

/// The help that is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Want {
    /// Whatever fits what is going on.
    #[default]
    Best,
    /// Words to say.
    Reply,
    /// What was just said, in plain words.
    Plain,
    /// The code for what is asked or on the screen.
    Code,
}

/// What Gesit is doing, for the settings window.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// `idle`, `listening`, `working`, `asking` or `locked`.
    pub activity: String,
    /// The microphone is open.
    pub listening: bool,
    /// Voice input is wanted, whether or not the microphone is open now.
    pub wants_listening: bool,
    pub screen_shared: bool,
    /// The risky action waiting for approval, if one is.
    pub question: String,
    pub provider: String,
    pub speech: String,
    /// Why Gesit is not listening although it should be.
    pub trouble: String,
    /// The speech engine is being downloaded: the bytes so far and all.
    pub fetching: Option<(u64, u64)>,
    pub version: String,
    /// What the computer plays is being listened to.
    pub hears_computer: bool,
    pub captions: bool,
    /// The language captions are put into; empty for none.
    pub translate: String,
    pub meeting: bool,
    /// Where the running meeting is being written down.
    pub meeting_file: String,
    /// What Gesit is there for right now.
    pub mode: crate::wishes::Mode,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ListenMode {
    On,
    Off,
    Toggle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", content = "text", rename_all = "snake_case")]
pub enum Reply {
    Status(String),
    Say(String),
    Confirm(String),
    Done(String),
    Error(String),
}

impl Reply {
    /// True for the reply that ends a conversation with the daemon.
    pub fn is_final(&self) -> bool {
        matches!(self, Reply::Done(_) | Reply::Error(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_round_trip() {
        let request = Request::Ask {
            text: "open the calendar".into(),
            files: vec!["/tmp/a.png".into()],
            camera: false,
            screen: true,
        };
        let line = serde_json::to_string(&request).unwrap();
        assert!(line.starts_with(r#"{"cmd":"ask""#), "{line}");
        assert_eq!(serde_json::from_str::<Request>(&line).unwrap(), request);
    }

    #[test]
    fn what_to_do_with_what_is_heard_goes_over_the_wire() {
        use crate::wishes::Control;
        for control in [
            Control::Meeting(true),
            Control::Captions(false),
            Control::HearComputer(true),
            Control::Translate("Bahasa Indonesia".into()),
            Control::Mode(crate::wishes::Mode::Assist),
            Control::Context {
                about: "The weekly".into(),
                path: "~/agenda.md".into(),
            },
            Control::PanelOnTop(false),
            Control::Replies(crate::config::Replies::Translate),
            Control::Transcript(false),
            Control::MeetingLanguage("English".into()),
        ] {
            let request = Request::Hear { control };
            let line = serde_json::to_string(&request).unwrap();
            assert!(line.starts_with(r#"{"cmd":"hear""#), "{line}");
            assert_eq!(serde_json::from_str::<Request>(&line).unwrap(), request);
        }
    }

    #[test]
    fn the_state_survives_the_wire_and_tolerates_missing_fields() {
        let state = State {
            activity: "listening".into(),
            listening: true,
            wants_listening: true,
            screen_shared: true,
            provider: "claude-code claude-sonnet-5-5".into(),
            ..State::default()
        };
        let line = serde_json::to_string(&state).unwrap();
        assert_eq!(serde_json::from_str::<State>(&line).unwrap(), state);
        // A newer window reading an older daemon, or the other way round.
        let partial: State = serde_json::from_str(r#"{"listening":true,"new_field":1}"#).unwrap();
        assert!(partial.listening && partial.activity.is_empty());
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"cmd":"reload"}"#).unwrap(),
            Request::Reload
        );
        // As the panel and scripts sent them while there were three modes.
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"cmd":"help"}"#).unwrap(),
            Request::Help { want: Want::Best }
        );
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"cmd":"hear","control":{"mode":"coding"}}"#)
                .unwrap(),
            Request::Hear {
                control: crate::wishes::Control::Mode(crate::wishes::Mode::Assist)
            }
        );
    }

    #[test]
    fn ask_defaults_to_using_the_screen() {
        let request: Request = serde_json::from_str(r#"{"cmd":"ask","text":"hi"}"#).unwrap();
        assert_eq!(
            request,
            Request::Ask {
                text: "hi".into(),
                files: vec![],
                camera: false,
                screen: true
            }
        );
    }

    #[test]
    fn replies_are_tagged_and_final_ones_are_known() {
        let line = serde_json::to_string(&Reply::Done("ok".into())).unwrap();
        assert_eq!(line, r#"{"t":"done","text":"ok"}"#);
        assert!(Reply::Error("x".into()).is_final());
        assert!(!Reply::Say("x".into()).is_final());
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"cmd":"listen","mode":"toggle"}"#).unwrap(),
            Request::Listen {
                mode: ListenMode::Toggle
            }
        );
    }
}
