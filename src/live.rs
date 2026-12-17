//! Live commands: words the user agreed on with Gesit for a while, each tied
//! to one action. "When I say up, press up" in a game must not wait for a
//! model to think, so the model sets the words up once (the `live` action)
//! and from then on the daemon hears a word, finds it here and acts.
//!
//! They are kept in memory only and end when the user says stop, when the
//! mode changes, when Gesit restarts, or when nobody has used them for a
//! while.

use std::collections::BTreeMap;
use std::time::Duration;

use anyhow::{Result, bail};
use serde::Deserialize;

use crate::actions::Action;
use crate::agent::normalize;
use crate::voice::{FRAME_MS, MIN_WORD_MS, SAMPLE_RATE};

/// Nobody used them for this long: they are forgotten.
pub const FORGET_AFTER: Duration = Duration::from_secs(15 * 60);
/// More words than this are not a handful agreed on for a game.
const MOST_WORDS: usize = 40;
/// The longest stretch of sound looked at for live commands. Longer than
/// this it is a sentence, and waits for its end like any other.
const LONGEST: usize = 4 * SAMPLE_RATE as usize;
/// The longest one command may keep a key or a button down: nothing else
/// that is said is acted on meanwhile.
const LONGEST_PRESS_MS: u64 = 2_000;
/// How quickly one command can follow another in one breath. A transcript
/// with more commands than the voice had time for is the speech model
/// reciting its hint.
const PER_COMMAND_MS: u64 = 120;
/// A voice this soon after a command (120 ms, in samples) is the next one
/// only when it lasts this long: else it is how the last one ended.
const CLOSE: u64 = SAMPLE_RATE as u64 * 120 / 1000;
const MIN_CLOSE_MS: u64 = 140;
/// The same for one command said again and again. Below this it is the
/// model that got stuck on a single word, which it does often: on 120
/// recordings of one word it wrote it twice or more for 35.
const PER_REPEAT_MS: u64 = 250;

/// Ends live commands at once, unless one of them is such a word.
const STOP: &[&str] = &[
    "stop",
    "berhenti",
    "selesai",
    "udahan",
    "sudahan",
    "stop playing",
    "stop main",
    "game over",
];
/// Said around a command without changing it.
const AROUND: &[&str] = &[
    "go", "to", "the", "and", "then", "now", "press", "move", "please", "ke", "dan", "lalu",
    "terus", "ayo", "eh", "dong", "geser", "tekan", "oke", "ok", "okay",
];
/// What a speech model writes for a short word said on its own. Taken as
/// the word only where that word is a command.
const ALIKE: &[(&str, &[&str])] = &[
    ("up", &["app", "ap", "op", "upp", "ab", "hub", "um"]),
    ("down", &["town", "dawn", "done", "don"]),
    ("left", &["lift", "lef", "laughed", "web", "let"]),
    (
        "right",
        &["write", "wright", "ride", "rite", "bright", "rights"],
    ),
    ("kiri", &["kirim", "kirin", "giri", "kire"]),
    ("kanan", &["canan", "kana", "kenan"]),
    ("atas", &["attas", "ates", "atash"]),
    ("bawah", &["bawa", "baawah", "pawah"]),
];

/// What a word does, as the model writes it: keys to press, or an action.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Does {
    Keys(String),
    Act(Box<Action>),
}

#[derive(Debug, Clone, PartialEq)]
struct Command {
    /// The ways to say it, each as its words.
    said: Vec<Vec<String>>,
    action: Action,
}

/// The live commands agreed on.
#[derive(Debug, Clone, PartialEq)]
pub struct Live {
    commands: Vec<Command>,
}

/// What was said, to somebody waiting for live commands.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// These commands, in this order.
    Commands(Vec<(String, Action)>),
    /// No more live commands.
    Stop,
}

impl Live {
    /// Reads what the model wrote. A key may hold several ways to say the
    /// same thing: "up, atas".
    pub fn new(words: &BTreeMap<String, Does>) -> Result<Self> {
        if words.len() > MOST_WORDS {
            bail!("at most {MOST_WORDS} live commands");
        }
        let mut commands = Vec::new();
        for (key, does) in words {
            let said: Vec<Vec<String>> = key
                .split([',', '/', '|'])
                .map(|way| normalize(way).split(' ').map(str::to_string).collect())
                .filter(|way: &Vec<String>| !way[0].is_empty())
                .collect();
            if said.is_empty() || said.iter().any(|way| way.len() > 4) {
                bail!("\"{key}\" is not a word or two to listen for");
            }
            let action = match does {
                Does::Keys(keys) => Action::Key {
                    keys: keys.clone(),
                    ms: None,
                },
                Does::Act(action) => (**action).clone(),
            };
            match &action {
                Action::Key { keys, .. }
                | Action::Hold {
                    keys: Some(keys), ..
                }
                | Action::Release {
                    keys: Some(keys), ..
                } => {
                    crate::keys::parse_combo(keys).map_err(anyhow::Error::msg)?;
                }
                Action::Hold {
                    keys: None,
                    button: None,
                } => bail!("\"{key}\" holds nothing: name keys or a button"),
                Action::Pad(wish) => {
                    wish.read()?;
                }
                _ => {}
            }
            if let Action::Key { ms: Some(ms), .. }
            | Action::Click { ms: Some(ms), .. }
            | Action::Pad(crate::pad::Wish { ms: Some(ms), .. }) = &action
                && *ms > LONGEST_PRESS_MS
            {
                bail!(
                    "\"{key}\" presses for longer than {LONGEST_PRESS_MS} ms: use one word to hold and another to release"
                );
            }
            if !action.acts_on_desktop() {
                bail!(
                    "\"{key}\" can only press, hold, release, turn, type, click, drag, scroll or use the controller"
                );
            }
            commands.push(Command { said, action });
        }
        if commands.is_empty() {
            bail!("no words to listen for");
        }
        Ok(Self { commands })
    }

    /// Every way to say every command, for the speech model to expect.
    pub fn hint(&self) -> String {
        let ways: Vec<String> = self
            .commands
            .iter()
            .flat_map(|command| command.said.iter().map(|way| way.join(" ")))
            .collect();
        format!("{}.", ways.join(", "))
    }

    /// What each command does, in words.
    pub fn describe(&self) -> String {
        self.commands
            .iter()
            .map(|command| {
                format!(
                    "{}: {}",
                    command.said[0].join(" "),
                    command.action.describe()
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn exactly(&self, heard: &[String]) -> Option<(usize, &Command)> {
        self.commands
            .iter()
            .flat_map(|command| command.said.iter().map(move |way| (way, command)))
            .filter(|(way, _)| heard.starts_with(way))
            .map(|(way, command)| (way.len(), command))
            .max_by_key(|(length, _)| *length)
    }

    /// A word that is not a command but sounds like exactly one.
    fn nearly(&self, heard: &str) -> Option<&Command> {
        let mut found: Option<&Command> = None;
        for command in &self.commands {
            let fits = command
                .said
                .iter()
                .any(|way| way.len() == 1 && alike(heard, &way[0]));
            if fits {
                if found.is_some() {
                    return None;
                }
                found = Some(command);
            }
        }
        found
    }

    /// Whether this is how one of the words begins.
    fn begins(&self, heard: &str) -> bool {
        self.commands
            .iter()
            .flat_map(|command| command.said.iter().flatten())
            .any(|word| word.starts_with(heard))
    }

    /// Makes out what was said. None when it was anything else than live
    /// commands from beginning to end: that is for the model. `voiced_ms`
    /// is how long the voice was heard.
    pub fn read(&self, text: &str, voiced_ms: u64) -> Option<Said> {
        let text = normalize(text);
        let heard: Vec<String> = text.split(' ').map(str::to_string).collect();
        let mut hits = Vec::new();
        let mut at = 0;
        while at < heard.len() {
            let (length, command) = match self.exactly(&heard[at..]) {
                Some(hit) => hit,
                None if AROUND.contains(&heard[at].as_str()) => {
                    at += 1;
                    continue;
                }
                None => match self.nearly(&heard[at]) {
                    Some(command) => (1, command),
                    // Cut off in the middle of a word it was stuck on.
                    None if at + 1 == heard.len() && at > 0 && self.begins(&heard[at]) => {
                        break;
                    }
                    None => {
                        return STOP.contains(&text.as_str()).then_some(Said::Stop);
                    }
                },
            };
            hits.push((command.said[0].join(" "), command.action.clone()));
            at += length;
        }
        once_where_stuck(&mut hits, voiced_ms);
        let time_for = voiced_ms / PER_COMMAND_MS + 1;
        (!hits.is_empty() && hits.len() as u64 <= time_for).then_some(Said::Commands(hits))
    }
}

/// Keeps a command once where it is repeated more often than the voice had
/// time for.
fn once_where_stuck(hits: &mut Vec<(String, Action)>, voiced_ms: u64) {
    let time_for = (voiced_ms / PER_REPEAT_MS).max(1) as usize;
    let mut kept: Vec<(String, Action)> = Vec::new();
    for run in hits.chunk_by(|a, b| a.0 == b.0) {
        let times = if run.len() > time_for { 1 } else { run.len() };
        kept.extend_from_slice(&run[..times]);
    }
    *hits = kept;
}

/// Whether `heard` is most likely `word`, misspelled by a speech model.
fn alike(heard: &str, word: &str) -> bool {
    ALIKE
        .iter()
        .any(|(one, others)| *one == word && others.contains(&heard))
        // One letter off says little about a short word.
        || (word.chars().count() >= 5 && distance(heard, word) <= 1)
}

/// How many letters to add, drop or change to get from one to the other.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = corner + usize::from(x != *y);
            corner = row[j + 1];
            row[j + 1] = change.min(corner + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// A stretch of what the microphone heard. Places count samples since the
/// microphone was opened.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Clip {
    pub audio: Vec<i16>,
    /// Where it ends.
    pub end: u64,
    /// Where in it the voice was heard: the end of each such frame.
    pub voiced: Vec<u64>,
}

impl Clip {
    /// How long the voice was heard.
    pub fn voiced_ms(&self) -> u64 {
        self.voiced.len() as u64 * FRAME_MS
    }

    /// What is left of it after `taken`: nothing when the voice had stopped
    /// there, or when only the last sound of the word came later, as the
    /// "t" of "left" does.
    fn after(mut self, taken: u64) -> Option<Clip> {
        self.voiced.retain(|&at| at > taken);
        let close = taken > 0 && *self.voiced.first()? <= taken + CLOSE;
        let least = if close { MIN_CLOSE_MS } else { MIN_WORD_MS };
        if self.voiced_ms() < least {
            return None;
        }
        let start = self.end.saturating_sub(self.audio.len() as u64);
        let cut = (taken.saturating_sub(start) as usize).min(self.audio.len());
        self.audio.drain(..cut);
        Some(self)
    }
}

/// What to do next with what was heard.
#[derive(Debug, PartialEq)]
pub enum Next {
    /// Look for live commands in this, and say so with [`Takes::tried`].
    Try(Clip),
    /// The user stopped speaking. What is left was no live command: a
    /// request like any other, if there is anything left.
    Over(Option<Clip>),
    /// Wait for more.
    Wait,
}

/// Keeps the pauses of live commands in order. One stretch is looked at at
/// a time, always the newest, and what was acted on is never looked at
/// again, however the stretches overlap.
#[derive(Default)]
pub struct Takes {
    taken: u64,
    trying: bool,
    paused: Option<Clip>,
    over: Option<Clip>,
}

impl Takes {
    pub fn paused(&mut self, clip: Clip) {
        self.paused = Some(clip);
    }

    pub fn over(&mut self, clip: Clip) {
        self.over = Some(clip);
    }

    /// The stretch that was tried is done with; `acted` names its end when
    /// it was a command.
    pub fn tried(&mut self, acted: Option<u64>) {
        self.trying = false;
        if let Some(end) = acted {
            self.taken = self.taken.max(end);
        }
    }

    pub fn next(&mut self) -> Next {
        if self.trying {
            return Next::Wait;
        }
        if let Some(clip) = self.paused.take().and_then(|clip| clip.after(self.taken))
            && clip.audio.len() <= LONGEST
        {
            self.trying = true;
            return Next::Try(clip);
        }
        match self.over.take() {
            Some(clip) => Next::Over(clip.after(self.taken)),
            None => Next::Wait,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live(json: &str) -> Result<Live> {
        Live::new(&serde_json::from_str(json).unwrap())
    }

    fn game() -> Live {
        live(r#"{"up, atas":"up","down/bawah":"down","left|kiri":"left","right, kanan":"right"}"#)
            .unwrap()
    }

    fn keys(said: Option<Said>) -> Vec<String> {
        match said {
            Some(Said::Commands(hits)) => hits
                .into_iter()
                .map(|(_, action)| match action {
                    Action::Key { keys, ms: None } => keys,
                    other => other.describe(),
                })
                .collect(),
            _ => vec![],
        }
    }

    #[test]
    fn a_word_is_its_action_in_either_language() {
        let game = game();
        assert_eq!(keys(game.read("Up.", 200)), ["up"]);
        assert_eq!(keys(game.read(" Kanan!", 200)), ["right"]);
        assert_eq!(keys(game.read("Right, down", 500)), ["right", "down"]);
        assert_eq!(keys(game.read("up up up up", 1000)), ["up"; 4]);
        assert_eq!(keys(game.read("geser ke kiri dong", 700)), ["left"]);
        assert_eq!(keys(game.read("go left", 400)), ["left"]);
    }

    #[test]
    fn a_word_the_speech_model_misspelled_still_counts() {
        let game = game();
        assert_eq!(keys(game.read("Write.", 200)), ["right"]);
        assert_eq!(keys(game.read("App", 200)), ["up"]);
        assert_eq!(keys(game.read("bawahh", 300)), ["down"]);
        // Only where the word it stands for is a command.
        let jump = live(r#"{"jump":"space"}"#).unwrap();
        assert_eq!(jump.read("Write.", 200), None);
        assert_eq!(keys(jump.read("jump", 200)), ["space"]);
    }

    #[test]
    fn anything_else_is_left_for_the_model() {
        let game = game();
        for text in [
            "open the browser",
            "right, so open Chrome",
            "",
            "go",
            "what",
        ] {
            assert_eq!(game.read(text, 2000), None, "{text}");
        }
    }

    #[test]
    fn a_recited_hint_is_not_four_commands() {
        let game = game();
        assert_eq!(game.read("up, down, left, right", 200), None);
        assert_eq!(keys(game.read("up, down, left, right", 900)).len(), 4);
    }

    #[test]
    fn a_word_the_model_got_stuck_on_counts_once() {
        let game = game();
        assert_eq!(keys(game.read("Right. Right.", 340)), ["right"]);
        assert_eq!(keys(game.read(&"Down. ".repeat(24), 300)), ["down"]);
        // Cut off when it ran out of room.
        assert_eq!(keys(game.read("kanan kanan kanan kan", 300)), ["right"]);
        assert_eq!(game.read("kan", 300), None);
    }

    #[test]
    fn stop_ends_them_unless_it_is_a_command() {
        assert_eq!(game().read("Stop.", 300), Some(Said::Stop));
        assert_eq!(game().read("selesai", 300), Some(Said::Stop));
        let player = live(r#"{"stop":"space"}"#).unwrap();
        assert_eq!(keys(player.read("stop", 300)), ["space"]);
    }

    #[test]
    fn only_what_moves_the_pointer_or_the_keys_can_be_tied_to_a_word() {
        let click = live(r#"{"fire":{"do":"click","x":3,"y":4}}"#).unwrap();
        assert_eq!(keys(click.read("fire", 300)), ["click at 3,4"]);
        assert!(live(r#"{"go":{"do":"open","app":"Files"}}"#).is_err());
        assert!(live(r#"{"go":"no such key"}"#).is_err());
        assert!(live(r#"{" , ":"up"}"#).is_err());
        assert!(live("{}").is_err());
    }

    #[test]
    fn a_word_can_hold_let_go_and_turn() {
        let walk = live(
            r#"{"go":{"do":"hold","keys":"w"},"halt":{"do":"release"},"jump":{"do":"key","keys":"space","ms":300},"around":{"do":"turn","dx":600}}"#,
        )
        .unwrap();
        for (word, does) in [
            ("go", "hold w"),
            ("halt", "let go of everything"),
            ("jump", "press space for 300 ms"),
            ("around", "turn 600,0"),
        ] {
            assert_eq!(keys(walk.read(word, 300)), [does]);
        }
        assert!(live(r#"{"go":{"do":"hold","keys":"no such key"}}"#).is_err());
        assert!(live(r#"{"go":{"do":"hold"}}"#).is_err());
        assert!(live(r#"{"go":{"do":"watch"}}"#).is_err());
        // The controller is tied to a word the same way.
        let drive = live(r#"{"gas":{"do":"pad","rt":1},"shoot":{"do":"pad","press":"b"}}"#);
        assert_eq!(
            keys(drive.unwrap().read("gas", 300)),
            ["controller: right trigger 1"]
        );
        assert!(live(r#"{"go":{"do":"pad","press":"turbo"}}"#).is_err());
        assert!(live(r#"{"go":{"do":"pad","rt":1,"ms":9000}}"#).is_err());
        assert!(live(r#"{"go":{"do":"screen","n":2}}"#).is_err());
        // Nothing would be heard for that long.
        assert!(live(r#"{"go":{"do":"key","keys":"w","ms":9000}}"#).is_err());
    }

    #[test]
    fn the_hint_names_every_way_to_say_it() {
        let hint = game().hint();
        for word in ["up", "atas", "bawah", "kanan"] {
            assert!(hint.contains(word), "{hint}");
        }
        assert!(game().describe().contains("up: press up"));
    }

    /// A stretch with a voice in it for the 100 ms before each of `voiced`.
    fn clip(start: u64, end: u64, voiced: &[u64]) -> Clip {
        Clip {
            audio: vec![1; (end - start) as usize],
            end,
            voiced: voiced
                .iter()
                .flat_map(|&until| (0..5).rev().map(move |back| until - back * 320))
                .collect(),
        }
    }

    #[test]
    fn what_was_acted_on_is_never_acted_on_again() {
        let mut takes = Takes::default();
        takes.paused(clip(0, 5000, &[4000]));
        assert_eq!(takes.next(), Next::Try(clip(0, 5000, &[4000])));
        // The next word came while the first was being made out, and its
        // stretch still holds both.
        takes.paused(Clip {
            voiced: (0..7).map(|frame| 6080 + frame * 320).collect(),
            ..clip(0, 9000, &[])
        });
        assert_eq!(takes.next(), Next::Wait);
        takes.tried(Some(5000));
        let Next::Try(second) = takes.next() else {
            panic!("the second word was lost");
        };
        assert_eq!((second.audio.len(), second.end), (4000, 9000));
        assert_eq!(second.voiced_ms(), 140);
        // And the end of it all finds nothing left to do.
        takes.over(clip(0, 12000, &[4000, 8000]));
        takes.tried(Some(9000));
        assert_eq!(takes.next(), Next::Over(None));
        assert_eq!(takes.next(), Next::Wait);
    }

    #[test]
    fn the_last_sound_of_a_word_is_not_the_word_again() {
        let mut takes = Takes::default();
        takes.paused(clip(0, 5000, &[4000]));
        assert!(matches!(takes.next(), Next::Try(_)));
        // The "t" of "left", 100 ms of it, right after the pause.
        let mut late = clip(0, 8000, &[4000]);
        late.voiced.extend([5760, 6080, 6400, 6720, 7040]);
        takes.paused(late.clone());
        takes.over(late);
        takes.tried(Some(5000));
        assert_eq!(takes.next(), Next::Over(None));
    }

    #[test]
    fn a_sentence_comes_out_whole_at_its_end() {
        let mut takes = Takes::default();
        takes.paused(clip(0, 5000, &[4000]));
        assert!(matches!(takes.next(), Next::Try(_)));
        takes.over(clip(0, 20000, &[4000, 15000]));
        assert_eq!(takes.next(), Next::Wait);
        takes.tried(None);
        assert_eq!(
            takes.next(),
            Next::Over(Some(clip(0, 20000, &[4000, 15000])))
        );
        // One that goes on for long is not looked at at every breath.
        takes.paused(clip(0, LONGEST as u64 + 1, &[60000]));
        assert_eq!(takes.next(), Next::Wait);
    }
}
