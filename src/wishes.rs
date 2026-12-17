//! Settings the user changes by saying so: "call yourself Jarvis", "only
//! wake up when I say computer", "show captions". The model turns the wish
//! into a `set` action; this turns the action into a change of the config
//! file, so that what was said holds after a restart and shows in the
//! settings window like any other setting.
//!
//! Only what is listed here can be set this way. Which model runs, what it
//! may do without asking and where requests are sent stay out of reach of
//! anything a model writes.

use anyhow::{Result, bail};

use crate::config::{Pace, Replies, Theme, languages};
use crate::edit::Change;
use crate::voice::Source;

/// What Gesit is there for right now.
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// What is said is a request, and Gesit does it.
    #[default]
    Assistant,
    /// Beside the user while they talk with people, work on code, or both:
    /// Gesit follows the talk and helps in a panel. It acts only when called
    /// by name. Until 0.3 these were two modes, whose names still work.
    #[serde(alias = "meeting", alias = "coding")]
    Assist,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Assistant, Mode::Assist];

    pub fn key(self) -> &'static str {
        match self {
            Mode::Assistant => "assistant",
            Mode::Assist => "assist",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Assistant => "Requests",
            Mode::Assist => "Assist",
        }
    }

    /// The mode a word names, in the words people use for them.
    pub fn named(word: &str) -> Option<Self> {
        match crate::agent::normalize(word).as_str() {
            "assistant" | "requests" | "auto" | "normal" | "asisten" | "default" | "off" => {
                Some(Mode::Assistant)
            }
            "assist" | "meeting" | "rapat" | "meet" | "call" | "coding" | "code" | "interview"
            | "koding" | "programming" => Some(Mode::Assist),
            _ => None,
        }
    }

    /// Talk is not a request in this mode: Gesit acts when called by name.
    pub fn among_people(self) -> bool {
        self != Mode::Assistant
    }
}

/// Something the running daemon does at once, without starting over.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    HearComputer(bool),
    Captions(bool),
    /// The language to translate captions into; empty turns that off.
    Translate(String),
    Meeting(bool),
    Mode(Mode),
    /// How Gesit helps with answers in a meeting.
    Replies(Replies),
    /// Show the conversation in the panel, or not.
    Transcript(bool),
    /// The language the meeting is held in.
    MeetingLanguage(String),
    /// What the user is helped with: a few lines, and a file or a folder to
    /// read. Empty for none.
    Context {
        #[serde(default)]
        about: String,
        #[serde(default)]
        path: String,
    },
    /// Keep the panel above the other windows.
    PanelOnTop(bool),
    /// How long Gesit waits before what was said counts as said.
    Pace(Pace),
}

/// How a wish takes effect.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Read the config again, once the request that asked is over.
    Restart,
    Now(Control),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wish {
    /// The keys in the config file and their new values. None for what
    /// lasts only as long as it is on, like a meeting.
    pub changes: Vec<(&'static [&'static str], Change)>,
    pub effect: Effect,
}

/// The settings that can be asked for, as the model is told them.
pub const KEYS: &str = "name, wake_word, language, theme, bar, microphone, hear_computer, captions, translate, meeting, mode, replies, transcript, meeting_language, listening";

fn switch(to: &str) -> Result<bool> {
    match crate::agent::normalize(to).as_str() {
        "on" | "true" | "yes" | "1" | "start" | "nyala" | "hidup" | "aktif" | "ya" => Ok(true),
        "off" | "false" | "no" | "0" | "stop" | "none" | "mati" | "nonaktif" | "tidak" => Ok(false),
        other => bail!("\"{other}\" is neither on nor off"),
    }
}

/// Words that mean "nothing" for a setting that holds text.
fn nothing(to: &str) -> bool {
    matches!(
        crate::agent::normalize(to).as_str(),
        "" | "none" | "off" | "no" | "nothing" | "default" | "false"
    )
}

/// The microphone meant by `wanted` among the ones the system has: the
/// one whose name contains it. Returns the name the system knows it by.
fn microphone(wanted: &str, known: &[Source]) -> Result<String> {
    let key = crate::agent::normalize(wanted);
    let hits: Vec<&Source> = known
        .iter()
        .filter(|source| crate::agent::normalize(&source.label).contains(&key))
        .collect();
    let labels = |sources: &[&Source]| {
        sources
            .iter()
            .map(|source| source.label.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    };
    match hits.as_slice() {
        [one] => Ok(one.name.clone()),
        [] if known.is_empty() => bail!("the system reports no microphone"),
        [] => bail!(
            "no microphone is called \"{wanted}\"; there are: {}",
            labels(&known.iter().collect::<Vec<_>>())
        ),
        several => bail!("\"{wanted}\" fits several microphones: {}", labels(several)),
    }
}

/// Turns `set what to` into a change. `microphones` are the names of the
/// ones the system has now.
pub fn wish(what: &str, to: &str, microphones: &[Source]) -> Result<Wish> {
    let to = to.trim();
    let text = |path: &'static [&'static str], value: String| Wish {
        changes: vec![(path, Change::Text(value))],
        effect: Effect::Restart,
    };
    let key = crate::agent::normalize(what).replace(' ', "_");
    Ok(match key.as_str() {
        "name" => {
            if nothing(to) || to.chars().count() > 30 || to.contains(['\n', '"']) {
                bail!("a name is a word or two");
            }
            text(&["app", "name"], to.to_string())
        }
        "wake_word" | "wakeword" => {
            if to.chars().count() > 40 || to.contains(['\n', '"']) {
                bail!("a wake word is a word or two");
            }
            let word = if nothing(to) { "" } else { to };
            text(&["voice", "wake_word"], word.to_string())
        }
        "language" | "languages" => {
            let codes = languages(to);
            let bad = codes.iter().find(|code| {
                !(2..=3).contains(&code.len()) || !code.chars().all(|c| c.is_ascii_lowercase())
            });
            if let Some(bad) = bad {
                bail!("languages are given as codes such as en or id, not \"{bad}\"");
            }
            text(&["voice", "language"], codes.join(","))
        }
        "theme" => {
            let wanted = crate::agent::normalize(to);
            let Some(theme) = Theme::ALL.iter().find(|theme| theme.key() == wanted) else {
                bail!("the themes are: {}", Theme::ALL.map(Theme::key).join(", "));
            };
            text(&["app", "theme"], theme.key().to_string())
        }
        "bar" | "bar_position" => match crate::agent::normalize(to).as_str() {
            edge @ ("top" | "bottom") => text(&["app", "overlay_position"], edge.to_string()),
            _ => bail!("the bar sits at the top or the bottom"),
        },
        "microphone" | "mic" => {
            let name = if nothing(to) || crate::agent::normalize(to) == "system" {
                String::new()
            } else {
                microphone(to, microphones)?
            };
            text(&["voice", "microphone"], name)
        }
        "hear_computer" => {
            let on = switch(to)?;
            Wish {
                changes: vec![(&["hearing", "computer"], Change::Flag(on))],
                effect: Effect::Now(Control::HearComputer(on)),
            }
        }
        "captions" => {
            let on = switch(to)?;
            let mut changes: Vec<(&'static [&'static str], Change)> =
                vec![(&["hearing", "captions"], Change::Flag(on))];
            if !on {
                // A translation is a caption too: off means none of either.
                changes.push((&["hearing", "translate"], Change::Text(String::new())));
            }
            Wish {
                changes,
                effect: Effect::Now(Control::Captions(on)),
            }
        }
        "translate" => {
            if to.chars().count() > 40 || to.contains(['\n', '"']) {
                bail!("name one language to translate into");
            }
            let language = if nothing(to) { "" } else { to };
            Wish {
                changes: vec![(
                    &["hearing", "translate"],
                    Change::Text(language.to_string()),
                )],
                effect: Effect::Now(Control::Translate(language.to_string())),
            }
        }
        "meeting" => Wish {
            changes: Vec::new(),
            effect: Effect::Now(Control::Meeting(switch(to)?)),
        },
        "mode" => {
            let Some(mode) = Mode::named(to) else {
                bail!("the modes are: {}", Mode::ALL.map(Mode::key).join(", "));
            };
            Wish {
                changes: Vec::new(),
                effect: Effect::Now(Control::Mode(mode)),
            }
        }
        "replies" | "reply" => {
            let wanted = crate::agent::normalize(to);
            let Some(replies) = Replies::ALL.iter().find(|kind| kind.key() == wanted) else {
                bail!(
                    "replies are one of: {}",
                    Replies::ALL.map(Replies::key).join(", ")
                );
            };
            Wish {
                changes: vec![(
                    &["hearing", "reply"],
                    Change::Text(replies.key().to_string()),
                )],
                effect: Effect::Now(Control::Replies(*replies)),
            }
        }
        "transcript" => {
            let on = switch(to)?;
            Wish {
                changes: vec![(&["hearing", "transcript"], Change::Flag(on))],
                effect: Effect::Now(Control::Transcript(on)),
            }
        }
        "meeting_language" => {
            if nothing(to) || to.chars().count() > 40 || to.contains(['\n', '"']) {
                bail!("name the one language the meeting is held in");
            }
            Wish {
                changes: vec![(
                    &["hearing", "meeting_language"],
                    Change::Text(to.to_string()),
                )],
                effect: Effect::Now(Control::MeetingLanguage(to.to_string())),
            }
        }
        "listening" | "pace" | "listening_speed" => {
            let pace = match crate::agent::normalize(to).as_str() {
                "fast" | "faster" | "quick" | "quicker" | "cepat" => Pace::Fast,
                "normal" | "default" | "slow" | "slower" | "biasa" => Pace::Normal,
                _ => bail!("listening is fast or normal"),
            };
            Wish {
                changes: vec![(&["voice", "pace"], Change::Text(pace.key().to_string()))],
                effect: Effect::Now(Control::Pace(pace)),
            }
        }
        other => bail!("\"{other}\" cannot be set by asking; what can: {KEYS}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(what: &str, to: &str) -> Result<Wish> {
        let mic = |name: &str, label: &str| Source {
            name: name.into(),
            label: label.into(),
        };
        let mics = [
            mic("alsa_input.usb-nyk", "NYK NEMESIS Analog Stereo"),
            mic("alsa_input.mic1", "Built-in Digital Microphone"),
        ];
        wish(what, to, &mics)
    }

    fn written(what: &str, to: &str) -> (Vec<&'static str>, Change) {
        let (path, change) = set(what, to).unwrap().changes.remove(0);
        (path.to_vec(), change)
    }

    #[test]
    fn a_name_and_a_wake_word_go_into_the_config() {
        assert_eq!(
            written("name", " Jarvis "),
            (vec!["app", "name"], Change::Text("Jarvis".into()))
        );
        assert_eq!(set("name", "Jarvis").unwrap().effect, Effect::Restart);
        assert!(set("name", "").is_err());
        assert!(set("name", &"x".repeat(31)).is_err());
        assert_eq!(
            written("wake word", "hey jarvis"),
            (
                vec!["voice", "wake_word"],
                Change::Text("hey jarvis".into())
            )
        );
        // Saying there should be none takes it away.
        assert_eq!(written("wake_word", "none").1, Change::Text(String::new()));
        assert_eq!(written("Wake_Word", "off").1, Change::Text(String::new()));
    }

    #[test]
    fn looks_and_languages_take_only_what_exists() {
        assert_eq!(written("theme", "Paper").1, Change::Text("paper".into()));
        assert!(
            set("theme", "disco")
                .unwrap_err()
                .to_string()
                .contains("quiet")
        );
        assert_eq!(written("bar", "top").1, Change::Text("top".into()));
        assert!(set("bar", "left").is_err());
        assert_eq!(
            written("language", "EN, id").1,
            Change::Text("en,id".into())
        );
        assert_eq!(written("language", "").1, Change::Text(String::new()));
        assert!(set("language", "indonesian").is_err());
    }

    #[test]
    fn a_microphone_is_named_by_any_part_of_its_name() {
        assert_eq!(
            written("microphone", "nemesis"),
            (
                vec!["voice", "microphone"],
                Change::Text("alsa_input.usb-nyk".into())
            )
        );
        assert_eq!(written("mic", "default").1, Change::Text(String::new()));
        assert_eq!(written("mic", "system").1, Change::Text(String::new()));
        let none = set("microphone", "yeti").unwrap_err().to_string();
        assert!(
            none.contains("NYK NEMESIS") && none.contains("Built-in"),
            "{none}"
        );
        // "microphone" is in one name only by accident of case; "i" is in both.
        assert!(
            set("microphone", "i")
                .unwrap_err()
                .to_string()
                .contains("several")
        );
    }

    #[test]
    fn what_is_heard_changes_at_once_and_is_kept() {
        let wish = set("captions", "on").unwrap();
        assert_eq!(wish.effect, Effect::Now(Control::Captions(true)));
        assert_eq!(
            wish.changes,
            vec![(&["hearing", "captions"][..], Change::Flag(true))]
        );
        // Off takes the translation with it, or captions would come back.
        let off = set("captions", "off").unwrap();
        assert_eq!(off.effect, Effect::Now(Control::Captions(false)));
        assert_eq!(
            off.changes,
            vec![
                (&["hearing", "captions"][..], Change::Flag(false)),
                (&["hearing", "translate"][..], Change::Text(String::new())),
            ]
        );
        assert_eq!(
            set("hear_computer", "mati").unwrap().effect,
            Effect::Now(Control::HearComputer(false))
        );
        assert_eq!(
            set("translate", "English").unwrap().effect,
            Effect::Now(Control::Translate("English".into()))
        );
        assert_eq!(
            set("translate", "off").unwrap().effect,
            Effect::Now(Control::Translate(String::new()))
        );
        assert!(set("captions", "maybe").is_err());
        // A meeting is on while it lasts and is no setting.
        let meeting = set("meeting", "start").unwrap();
        assert!(meeting.changes.is_empty());
        assert_eq!(meeting.effect, Effect::Now(Control::Meeting(true)));
    }

    #[test]
    fn listening_gets_quicker_at_once_and_stays_so() {
        let wish = set("listening", "Faster").unwrap();
        assert_eq!(wish.effect, Effect::Now(Control::Pace(Pace::Fast)));
        assert_eq!(
            wish.changes,
            vec![(&["voice", "pace"][..], Change::Text("fast".into()))]
        );
        assert_eq!(
            set("listening", "normal").unwrap().effect,
            Effect::Now(Control::Pace(Pace::Normal))
        );
        assert!(set("listening", "sideways").is_err());
    }

    #[test]
    fn nothing_else_can_be_set_by_asking() {
        for key in [
            "provider",
            "autonomy",
            "agent.autonomy",
            "debug",
            "model",
            "api_key_env",
        ] {
            let refused = set(key, "auto").unwrap_err().to_string();
            assert!(
                refused.contains("cannot be set by asking"),
                "{key}: {refused}"
            );
        }
    }

    #[test]
    fn a_mode_is_chosen_by_its_name_in_either_language() {
        assert_eq!(
            set("mode", "meeting").unwrap().effect,
            Effect::Now(Control::Mode(Mode::Assist))
        );
        for old in ["assist", "Coding", "rapat"] {
            assert_eq!(
                set("mode", old).unwrap().effect,
                Effect::Now(Control::Mode(Mode::Assist)),
                "{old}"
            );
        }
        assert_eq!(
            set("mode", "auto").unwrap().effect,
            Effect::Now(Control::Mode(Mode::Assistant))
        );
        // A mode lasts while it is on: nothing is written to the config.
        assert!(set("mode", "meeting").unwrap().changes.is_empty());
        assert!(set("mode", "party").is_err());
        assert!(!Mode::Assistant.among_people());
        assert!(Mode::Assist.among_people());
        // The two modes of old still go over the wire.
        for old in ["\"meeting\"", "\"coding\"", "\"assist\""] {
            assert_eq!(serde_json::from_str::<Mode>(old).unwrap(), Mode::Assist);
        }
    }

    #[test]
    fn how_a_meeting_is_helped_can_be_asked_for() {
        assert_eq!(
            written("replies", "translate"),
            (vec!["hearing", "reply"], Change::Text("translate".into()))
        );
        assert_eq!(
            set("replies", "off").unwrap().effect,
            Effect::Now(Control::Replies(Replies::Off))
        );
        assert!(set("replies", "loudly").is_err());
        assert_eq!(
            written("transcript", "off"),
            (vec!["hearing", "transcript"], Change::Flag(false))
        );
        assert_eq!(
            written("meeting language", "Japanese"),
            (
                vec!["hearing", "meeting_language"],
                Change::Text("Japanese".into())
            )
        );
        assert!(set("meeting language", "").is_err());
    }
}
