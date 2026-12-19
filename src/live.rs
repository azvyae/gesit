//! Live commands: words the user agreed on with Gesit for a while, each tied
//! to one action. "When I say up, press up" in a game must not wait for a
//! model to think, so the model sets the words up once (the `live` action)
//! and from then on the daemon hears a word, finds it here and acts.
//!
//! The model also prepares them unasked: after "right" in a tile game it
//! expects the other three directions. Such a set ends sooner, and
//! `prepared.rs` keeps it for the next time that game is in front.
//!
//! They end when the user says stop, when the mode changes, when Gesit
//! restarts, or when nobody has used them for a while.

use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Duration;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::actions::Action;
use crate::agent::normalize;
use crate::voice::{FRAME_MS, MIN_WORD_MS, SAMPLE_RATE, span_ms};

/// Nobody used them for this long: they are forgotten.
pub const FORGET_AFTER: Duration = Duration::from_secs(15 * 60);
/// The same for words the model expected by itself and nobody agreed on.
const FORGET_PREPARED_AFTER: Duration = Duration::from_secs(5 * 60);
/// More words than this are not a handful agreed on for a game.
const MOST_WORDS: usize = 40;
/// The longest stretch of sound looked at for live commands. Longer than
/// this it is a sentence, and waits for its end like any other.
const LONGEST: usize = 4 * SAMPLE_RATE as usize;
/// The longest one command may keep a key or a button down: nothing else
/// that is said is acted on meanwhile.
const LONGEST_PRESS_MS: u64 = 2_000;
/// What a person needs to say one command. A transcript with more of them
/// than the voice had time for is not believed ([`trust`]): a speech model
/// with a hint fills noise with the words it was told to expect.
const A_COMMAND_MS: u64 = 350;
/// The same command this often in a row is the speech model echoing its hint.
const ECHOED: usize = 4;
/// A gap in the voice up to this long (60 ms, in samples) can be inside a
/// word.
const INSIDE_A_WORD: u64 = SAMPLE_RATE as u64 * 60 / 1000;
/// A voice this soon after a command (120 ms, in samples) is the next one
/// only when it lasts this long: else it is how the last one ended.
const CLOSE: u64 = SAMPLE_RATE as u64 * 120 / 1000;
const MIN_CLOSE_MS: u64 = 140;
/// The same for one command said again and again. Below this it is the
/// model that got stuck on a single word, which it does often: on 120
/// recordings of one word it wrote it twice or more for 35.
const PER_REPEAT_MS: u64 = 250;
/// Only in as short an utterance as this a word is taken for the command it
/// is a letter or two away from: in a sentence it is a word of its own.
const MOST_WORDS_TO_SNAP: usize = 2;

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
    "go", "swipe", "to", "the", "and", "then", "now", "press", "move", "please", "ke", "dan",
    "lalu", "terus", "ayo", "eh", "dong", "geser", "tekan", "oke", "ok", "okay",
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

/// Different ways to say one command, in English and in Indonesian. Where one
/// of them is a live command the others are understood as well. On their own
/// they do nothing.
const SAME: &[&[&str]] = &[
    &["up", "atas", "naik"],
    &["down", "bawah", "turun"],
    &["left", "kiri"],
    &["right", "kanan"],
    &["next", "lanjut", "berikutnya", "selanjutnya"],
    &["back", "kembali", "balik"],
    &["yes", "ya", "iya"],
    &["no", "tidak", "nggak", "enggak"],
];

/// What a word does, as the model writes it: keys to press, or an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Does {
    Keys(String),
    Act(Box<Action>),
}

#[derive(Debug, Clone, PartialEq)]
struct Command {
    /// The ways to say it, each as its words.
    said: Vec<Vec<String>>,
    /// Other ways, from [`SAME`], that nobody wrote down.
    also: Vec<Vec<String>>,
    action: Action,
}

impl Command {
    fn ways(&self) -> impl Iterator<Item = &Vec<String>> {
        self.said.iter().chain(&self.also)
    }
}

/// The live commands agreed on.
#[derive(Debug, Clone, PartialEq)]
pub struct Live {
    commands: Vec<Command>,
    /// The model set them up by itself.
    prepared: bool,
}

/// What was said, to somebody waiting for live commands.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// These commands, in this order.
    Commands(Vec<(String, Action)>),
    /// No more live commands.
    Stop,
    /// Nothing but live commands, and more of them than there was time to
    /// say: none of them is to be acted on.
    TooMany,
}

/// What to do with a transcript of nothing but live commands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Trust {
    Take,
    /// The speech model recited its hint: which of the words were said, if
    /// any, it can only tell without the hint.
    AskAgain,
}

/// Whether anybody can have said this many commands while the voice was
/// heard for `voiced_ms`: one for each 350 ms that were begun, and always one.
pub fn trust(commands: usize, voiced_ms: u64) -> Trust {
    if commands as u64 <= voiced_ms.div_ceil(A_COMMAND_MS).max(1) {
        Trust::Take
    } else {
        Trust::AskAgain
    }
}

/// Has a stretch of speech made out for live commands. `ask` transcribes it,
/// with the words to expect or with none. What comes back with them and is
/// not to be trusted is asked for once more without. Returns the transcript
/// to go by, and how many commands the first one had when there was a second.
pub async fn transcript<F>(
    live: &Live,
    voiced_ms: u64,
    ask: impl Fn(Option<String>) -> F,
) -> Result<(String, Option<usize>)>
where
    F: Future<Output = Result<String>>,
{
    let text = ask(Some(live.hint())).await?;
    match live.read_counted(&text, voiced_ms) {
        Some((Said::TooMany, heard)) => Ok((ask(None).await?, Some(heard))),
        _ => Ok((text, None)),
    }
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
            commands.push(Command {
                said,
                also: Vec::new(),
                action,
            });
        }
        if commands.is_empty() {
            bail!("no words to listen for");
        }
        widen(&mut commands);
        Ok(Self {
            commands,
            prepared: false,
        })
    }

    /// Marks them as set up by the model without being asked, or not.
    pub fn prepared(self, prepared: bool) -> Self {
        Self { prepared, ..self }
    }

    pub fn is_prepared(&self) -> bool {
        self.prepared
    }

    /// How long they stay without being used.
    pub fn forget_after(&self) -> Duration {
        if self.prepared {
            FORGET_PREPARED_AFTER
        } else {
            FORGET_AFTER
        }
    }

    /// Every way to say every command, for the speech model to expect. Only
    /// what was written down: the model names the languages the user speaks,
    /// and words of another one would draw the speech model towards it.
    pub fn hint(&self) -> String {
        let ways: Vec<String> = self
            .commands
            .iter()
            .flat_map(|command| command.said.iter().map(|way| way.join(" ")))
            .collect();
        format!("{}.", ways.join(", "))
    }

    /// One way to say each command, in the order they were written.
    pub fn words(&self) -> Vec<String> {
        self.commands
            .iter()
            .map(|command| command.said[0].join(" "))
            .collect()
    }

    /// What each command does, in words.
    pub fn describe(&self) -> String {
        let mut words = self
            .commands
            .iter()
            .map(|command| {
                format!(
                    "{}: {}",
                    command.said[0].join(" "),
                    command.action.describe()
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        if self.prepared {
            words.push_str(&format!(
                "; prepared ahead, so they end after {} minutes without use",
                FORGET_PREPARED_AFTER.as_secs() / 60
            ));
        }
        words
    }

    fn exactly(&self, heard: &[String]) -> Option<(usize, &Command)> {
        self.commands
            .iter()
            .flat_map(|command| command.ways().map(move |way| (way, command)))
            .filter(|(way, _)| heard.starts_with(way))
            .map(|(way, command)| (way.len(), command))
            .max_by_key(|(length, _)| *length)
    }

    /// A word that is not a command but sounds like exactly one. `alone`:
    /// little else was said, so it is more likely meant as one.
    fn nearly(&self, heard: &str, alone: bool) -> Option<&Command> {
        let mut found: Option<&Command> = None;
        for command in &self.commands {
            let fits = command
                .ways()
                .any(|way| way.len() == 1 && alike(heard, &way[0]));
            if fits {
                if found.is_some() {
                    return None;
                }
                found = Some(command);
            }
        }
        if found.is_some() || !alone {
            return found;
        }
        let words: Vec<&str> = self
            .commands
            .iter()
            .flat_map(|command| command.ways().filter(|way| way.len() == 1))
            .map(|way| way[0].as_str())
            .collect();
        let meant = snap(heard, &words)?;
        self.commands
            .iter()
            .find(|command| command.ways().any(|way| way.len() == 1 && way[0] == meant))
    }

    /// Whether this is how one of the words begins.
    fn begins(&self, heard: &str) -> bool {
        self.commands
            .iter()
            .flat_map(|command| command.ways().flatten())
            .any(|word| word.starts_with(heard))
    }

    /// Makes out what was said. None when it was anything else than live
    /// commands from beginning to end: that is for the model. `voiced_ms`
    /// is how long the voice was heard.
    pub fn read(&self, text: &str, voiced_ms: u64) -> Option<Said> {
        self.read_counted(text, voiced_ms).map(|(said, _)| said)
    }

    /// The same, with the number of commands in the text before echoes were
    /// dropped.
    pub fn read_counted(&self, text: &str, voiced_ms: u64) -> Option<(Said, usize)> {
        let text = normalize(text);
        let heard: Vec<String> = text.split(' ').map(str::to_string).collect();
        // "Stop" is never a misheard something else.
        if STOP.contains(&text.as_str()) && self.exactly(&heard).is_none() {
            return Some((Said::Stop, 1));
        }
        let alone = heard.len() <= MOST_WORDS_TO_SNAP;
        let mut hits = Vec::new();
        let mut at = 0;
        while at < heard.len() {
            let (length, command) = match self.exactly(&heard[at..]) {
                Some(hit) => hit,
                None if AROUND.contains(&heard[at].as_str()) => {
                    at += 1;
                    continue;
                }
                None => match self.nearly(&heard[at], alone) {
                    Some(command) => (1, command),
                    // Cut off in the middle of a word it was stuck on.
                    None if at + 1 == heard.len() && at > 0 && self.begins(&heard[at]) => {
                        break;
                    }
                    None => return None,
                },
            };
            hits.push((command.said[0].join(" "), command.action.clone()));
            at += length;
        }
        let heard = hits.len();
        once_where_stuck(&mut hits, voiced_ms);
        if hits.is_empty() {
            return None;
        }
        let said = match trust(hits.len(), voiced_ms) {
            Trust::Take => Said::Commands(hits),
            Trust::AskAgain => Said::TooMany,
        };
        Some((said, heard))
    }

    /// The command an embedder `named` from the sound of a stretch alone,
    /// when that may be carried out before the words are made out. An
    /// embedder names one command, so only a stretch too short to be more
    /// than that one is its own: [`A_COMMAND_MS`] of voice for each word of
    /// the command, as [`trust`] counts. "Stop" and its kind are always left
    /// for the words, which tell "stop the music" apart. None for anything
    /// else, which waits for the words as ever.
    pub fn by_sound(&self, named: &str, voiced_ms: u64) -> Option<(String, Action)> {
        let Some(Said::Commands(mut commands)) = self.read(named, voiced_ms) else {
            return None;
        };
        if commands.len() != 1 {
            return None;
        }
        let (word, action) = commands.remove(0);
        let stops = |said: &str| STOP.contains(&normalize(said).as_str());
        let words = word.split(' ').count() as u64;
        if stops(named) || stops(&word) || voiced_ms > A_COMMAND_MS * words {
            return None;
        }
        Some((word, action))
    }

    /// The command an embedder `named` from the words of a stretch, in
    /// streaming mode, where nothing in them was a live command exactly.
    /// One command, and never "stop" or its kind: a guess must not end
    /// anything.
    pub fn by_text(&self, named: &str) -> Option<(String, Action)> {
        let words = normalize(named).split(' ').count() as u64;
        let Some(Said::Commands(mut commands)) = self.read(named, A_COMMAND_MS * words) else {
            return None;
        };
        if commands.len() != 1 {
            return None;
        }
        let (word, action) = commands.remove(0);
        let stops = |said: &str| STOP.contains(&normalize(said).as_str());
        if stops(named) || stops(&word) {
            return None;
        }
        Some((word, action))
    }
}

/// Adds to each command the other ways to say it, except those that are
/// another command already. Where two commands say the same thing in two ways
/// ("up" and "naik"), the rest goes to the one that says it first in [`SAME`].
fn widen(commands: &mut [Command]) {
    // The one word a way comes down to: "go up" and "geser atas" are a
    // direction with something around it.
    let core = |way: &Vec<String>| {
        let mut words = way
            .iter()
            .skip_while(|word| AROUND.contains(&word.as_str()))
            .cloned();
        words.next().filter(|_| words.next().is_none())
    };
    // The plain ones first: they say it more directly.
    let (mut plain, mut around) = (Vec::new(), Vec::new());
    for (at, command) in commands.iter().enumerate() {
        for way in &command.said {
            if let Some(word) = core(way) {
                let kind = if way.len() == 1 {
                    &mut plain
                } else {
                    &mut around
                };
                kind.push((word, at));
            }
        }
    }
    for group in SAME {
        let says = |list: &[(String, usize)], word: &str| {
            list.iter()
                .find(|(said, _)| said == word)
                .map(|(_, at)| *at)
        };
        let owner = group
            .iter()
            .find_map(|word| says(&plain, word))
            .or_else(|| group.iter().find_map(|word| says(&around, word)));
        let Some(owner) = owner else { continue };
        for word in *group {
            if says(&plain, word).is_none() {
                commands[owner].also.push(vec![word.to_string()]);
            }
        }
    }
}

/// The expected word that `heard` most likely is, when a speech model wrote
/// it a letter or two off: "bawa" for "bawah". None when it could be several,
/// and never a word that ends the live commands.
pub fn snap<'a>(heard: &str, expected: &[&'a str]) -> Option<&'a str> {
    let mut near = expected.iter().copied().filter(|word| {
        let most = match word.chars().count() {
            0..=3 => return false,
            4 | 5 => 1,
            _ => 2,
        };
        !STOP.contains(word) && distance(heard, word) <= most
    });
    let found = near.next()?;
    near.all(|other| other == found).then_some(found)
}

/// Keeps a command once where it is repeated more often than the voice had
/// time for, or so often that it is the speech model's echo of its hint.
fn once_where_stuck(hits: &mut Vec<(String, Action)>, voiced_ms: u64) {
    let time_for = (voiced_ms / PER_REPEAT_MS).max(1) as usize;
    let mut kept: Vec<(String, Action)> = Vec::new();
    for run in hits.chunk_by(|a, b| a.0 == b.0) {
        let stuck = run.len() > time_for || run.len() >= ECHOED;
        let times = if stuck { 1 } else { run.len() };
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
    /// The commands in it that were carried out while the user was still
    /// speaking, in order: what is left is told by [`after_done`].
    pub done: Vec<String>,
}

impl Clip {
    /// How long the voice was heard.
    pub fn voiced_ms(&self) -> u64 {
        self.voiced.len() as u64 * FRAME_MS
    }

    /// How long was spoken in it, from the first sound to the last.
    pub fn spoken_ms(&self) -> u64 {
        span_ms(&self.voiced)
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

/// Where in `commands` those begin that were not carried out yet. The ones in
/// `done` are found by what they are and not only counted: a later look may
/// make out one more word before them, and counting alone would then take the
/// last one done for a new one.
pub fn after_done(done: &[String], commands: &[(String, Action)]) -> usize {
    let mut at = 0;
    for word in done {
        match commands[at..].iter().position(|(one, _)| one == word) {
            Some(skipped) => at += skipped + 1,
            // It is made out differently now: it still was one of them.
            None => return at.max(done.len().min(commands.len())),
        }
    }
    at
}

/// What to do next with what was heard.
#[derive(Debug, PartialEq)]
pub enum Next {
    /// Look for live commands in this, and say so with [`Takes::tried`].
    Try(Clip),
    /// The same, while the user is still speaking: ask [`Takes::fresh`] what
    /// of it to act on, and say so with [`Takes::looked`].
    Look(Clip),
    /// The user stopped speaking. What is left was no live command: a
    /// request like any other, if there is anything left.
    Over(Option<Clip>),
    /// Wait for more.
    Wait,
}

/// Keeps the pauses of live commands in order. One stretch is looked at at
/// a time, always the newest, and what was acted on is never looked at
/// again, however the stretches overlap.
///
/// Speech that does not pause is looked at as it goes on. There the words
/// have no place in time yet, only an order, so they are counted: a look
/// finds "right", the next one "right right", and only the second is new. The
/// last word of a look may be half a word or the start of a sentence ("next
/// week..."), so it counts once another command follows it, or once the next
/// look finds nothing after it. A look can end in the middle of a word that
/// it makes out all the same; what is left of that word is cut out with it,
/// or the speech model would make the same word of the rest.
///
/// A stretch tried at a pause can also be settled by its sound, by an
/// embedder that answers before the words are made out
/// ([`Takes::sound_may_settle`], [`Takes::settled_by_sound`]). It is then cut
/// out like any command, the next stretch is looked at at once, and its words
/// are for nothing when they come ([`Takes::words_wanted`]). Only an unbroken
/// stretch after which the user stayed silent goes by its sound, and never a
/// look: on the owner's recordings the fragments of a sentence ("bentar",
/// "eh") came as near to a command as the commands did.
#[derive(Default)]
pub struct Takes {
    taken: u64,
    trying: bool,
    /// The end of the stretch tried at a pause that is being made out, when
    /// its sound may settle it: nothing in it was carried out yet.
    trying_at: Option<u64>,
    /// The ends of stretches settled by their sound whose words are still on
    /// the way.
    by_sound: Vec<u64>,
    /// A pause since the last cut was no command: what is said now has a
    /// pause in it, and may be a sentence in the making.
    paused_in_it: bool,
    going: Option<Clip>,
    paused: Option<Clip>,
    over: Option<Clip>,
    /// Commands carried out since `taken`.
    done: Vec<String>,
    /// Where the voice was heard in the look that is under way.
    looking: Vec<u64>,
    /// Streaming mode: a look that comes while a stretch is being made out is
    /// skipped, not kept for later ([`keeps_look`]).
    streaming: bool,
    /// The last look: where it ended and how many commands were in it.
    seen: Option<(u64, usize)>,
}

/// Whether a look that came now is kept for when the stretch being made
/// out is done with. In streaming mode it is skipped instead: the next one
/// comes 150 ms later with newer sound, and the speech engine runs back to
/// back at most, never behind.
pub fn keeps_look(streaming: bool, busy: bool) -> bool {
    !(streaming && busy)
}

impl Takes {
    pub fn streaming(streaming: bool) -> Self {
        Self {
            streaming,
            ..Self::default()
        }
    }

    pub fn going(&mut self, clip: Clip) {
        if keeps_look(self.streaming, self.trying) {
            self.going = Some(clip);
        }
    }

    pub fn paused(&mut self, clip: Clip) {
        self.going = None;
        self.paused = Some(clip);
    }

    pub fn over(&mut self, clip: Clip) {
        self.going = None;
        self.over = Some(clip);
    }

    /// What was said turned out to be nothing: the next utterance starts
    /// from the beginning.
    pub fn dropped(&mut self) {
        (self.going, self.paused) = (None, None);
        self.start_counting();
    }

    fn start_counting(&mut self) {
        self.done.clear();
        self.seen = None;
        self.paused_in_it = false;
    }

    /// Which of the `found` commands in a look are to be carried out now.
    pub fn fresh(&self, commands: &[(String, Action)]) -> Range<usize> {
        let found = commands.len();
        let before = self.seen.map_or(0, |(_, before)| before);
        let sure = if before >= found {
            found
        } else {
            found.saturating_sub(1)
        };
        after_done(&self.done, commands).min(sure)..sure
    }

    /// A look that ended at `end` is done with: it had these `commands`, and
    /// the first `did` of the [`Takes::fresh`] ones were carried out. Returns
    /// the place up to which everything is settled, when that has moved.
    pub fn looked(&mut self, end: u64, commands: &[(String, Action)], did: usize) -> Option<u64> {
        self.trying = false;
        let found = commands.len();
        let fresh = self.fresh(commands);
        let carried_out = commands[fresh].iter().take(did);
        self.done.extend(carried_out.map(|(word, _)| word.clone()));
        if let Some((before_end, before)) = self.seen
            && found > 0
            && before == found
            && after_done(&self.done, commands) >= found
        {
            // Nothing new came after the last look: all of it was said by
            // then, except for the rest of a word that was not over yet.
            let upto = self.word_end(before_end).min(end);
            self.taken = self.taken.max(upto);
            self.start_counting();
            return Some(upto);
        }
        self.seen = Some((end, found));
        None
    }

    /// Where the word ends that was being said at `at`: `at` itself in a
    /// silence. In a voice that never pauses, no further than one word lasts.
    fn word_end(&self, at: u64) -> u64 {
        let most = at + A_COMMAND_MS * SAMPLE_RATE as u64 / 1000;
        let mut end = at;
        for &voice in self.looking.iter().filter(|&&voice| voice > at) {
            if voice > end + INSIDE_A_WORD {
                break;
            }
            end = voice;
        }
        end.min(most)
    }

    /// The stretch that was tried is done with; `settled` names its end when
    /// it was a command, or when it is to be thrown away. A look that is
    /// thrown away ends here as well.
    pub fn tried(&mut self, settled: Option<u64>) {
        self.trying = false;
        self.trying_at = None;
        match settled {
            Some(end) => {
                self.taken = self.taken.max(end);
                self.start_counting();
            }
            None => self.paused_in_it = true,
        }
    }

    /// Whether the sound of the stretch tried at a pause, which ends at `end`,
    /// may still settle it: its words are not made out yet, nothing in it was
    /// carried out while the user was speaking, it has no earlier pause in it
    /// ("bentar, eh": the sound cannot tell that from "new tab"), and the
    /// user has not gone on speaking since ([`Takes::went_on`]).
    pub fn sound_may_settle(&self, end: u64) -> bool {
        self.trying && self.trying_at == Some(end)
    }

    /// The user went on speaking after the pause: the stretch tried there may
    /// be the start of a sentence ("bentar, eh, ..."), and only its words can
    /// tell. Its sound no longer settles it.
    pub fn went_on(&mut self) {
        self.trying_at = None;
    }

    /// The stretch tried at a pause, which ends at `end`, was a command by its
    /// sound and was carried out. What follows it is looked at from now on,
    /// and its own words are for nothing when they come.
    pub fn settled_by_sound(&mut self, end: u64) {
        self.tried(Some(end));
        self.by_sound.push(end);
        // Words that never came are not waited for for ever.
        if self.by_sound.len() > 8 {
            self.by_sound.remove(0);
        }
    }

    /// Whether the words made out of the stretch that ended at `end` are of
    /// any use: not when its sound settled it first. Asked once for each.
    pub fn words_wanted(&mut self, end: u64) -> bool {
        match self.by_sound.iter().position(|&at| at == end) {
            Some(at) => {
                self.by_sound.remove(at);
                false
            }
            None => true,
        }
    }

    pub fn next(&mut self) -> Next {
        if self.trying {
            return Next::Wait;
        }
        let done = self.done.clone();
        let counted = |clip: Clip| Clip { done, ..clip };
        if let Some(clip) = self.paused.take().and_then(|clip| clip.after(self.taken))
            && clip.audio.len() <= LONGEST
        {
            self.trying = true;
            let unbroken = self.done.is_empty() && !self.paused_in_it;
            self.trying_at = unbroken.then_some(clip.end);
            return Next::Try(counted(clip));
        }
        if let Some(clip) = self.going.take().and_then(|clip| clip.after(self.taken)) {
            self.trying = true;
            self.trying_at = None;
            self.looking.clone_from(&clip.voiced);
            return Next::Look(counted(clip));
        }
        match self.over.take() {
            Some(clip) => {
                self.start_counting();
                Next::Over(clip.after(self.taken).map(counted))
            }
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
        assert_eq!(keys(game.read("up up up", 1000)), ["up"; 3]);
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
    fn a_word_a_letter_or_two_off_is_the_one_expected() {
        let both = ["down", "bawah", "kanan", "kiri", "berikutnya", "up"];
        assert_eq!(snap("bawa", &both), Some("bawah"));
        assert_eq!(snap("kanaan", &both), Some("kanan"));
        assert_eq!(snap("berikutna", &both), Some("berikutnya"));
        assert_eq!(snap("brikutna", &both), Some("berikutnya"));
        assert_eq!(snap("dawn", &both), Some("down"));
        // Too far off, or too short to tell.
        assert_eq!(snap("bawang merah", &both), None);
        assert_eq!(snap("banana", &both), None);
        assert_eq!(snap("app", &both), None);
        // It could be either.
        assert_eq!(snap("lift", &["left", "list"]), None);
        // Nothing is ever taken for the end.
        assert_eq!(snap("stopp", &["stop"]), None);
        assert_eq!(snap("selesa", &["selesai"]), None);
    }

    #[test]
    fn words_are_only_guessed_at_in_a_short_utterance() {
        let player = live(r#"{"pause":"space","next":"n"}"#).unwrap();
        assert_eq!(keys(player.read("Paus.", 300)), ["space"]);
        assert_eq!(keys(player.read("ok nexd", 400)), ["n"]);
        assert_eq!(player.read("nexd nexd nexd", 2000), None);
        // "Stop" is not "step", misheard.
        let walk = live(r#"{"step":"w"}"#).unwrap();
        assert_eq!(walk.read("stop", 300), Some(Said::Stop));
    }

    #[test]
    fn the_same_command_is_understood_in_the_other_language() {
        let game = live(r#"{"up":"w","right":"d","next":"n"}"#).unwrap();
        assert_eq!(keys(game.read("atas", 300)), ["w"]);
        assert_eq!(keys(game.read("geser kanan", 500)), ["d"]);
        assert_eq!(keys(game.read("swipe right", 500)), ["d"]);
        assert_eq!(keys(game.read("ke kanan, naik", 900)), ["d", "w"]);
        assert_eq!(keys(game.read("selanjutnya", 500)), ["n"]);
        // Only where the command exists.
        assert_eq!(game.read("kiri", 300), None);
        assert_eq!(game.read("iya", 300), None);
        // The set's own meaning comes first.
        let own = live(r#"{"naik":"space","up":"w"}"#).unwrap();
        assert_eq!(keys(own.read("naik", 300)), ["space"]);
        assert_eq!(keys(own.read("atas", 300)), ["w"]);
        let around = live(r#"{"geser kiri":"a"}"#).unwrap();
        assert_eq!(keys(around.read("left", 300)), ["a"]);
        assert_eq!(keys(around.read("kiri", 300)), ["a"]);
        // The speech model is told only of the words that were agreed on.
        assert_eq!(around.hint(), "geser kiri.");
    }

    #[test]
    fn a_prepared_set_ends_sooner_and_says_so() {
        let asked = game();
        assert_eq!(asked.forget_after(), FORGET_AFTER);
        assert!(!asked.describe().contains("minutes"));
        let prepared = asked.prepared(true);
        assert!(prepared.is_prepared());
        assert_eq!(prepared.forget_after(), Duration::from_secs(300));
        assert!(prepared.describe().contains("after 5 minutes without use"));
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
        let recited = "up, down, left, right";
        assert_eq!(game.read(recited, 200), Some(Said::TooMany));
        assert_eq!(keys(game.read(recited, 1400)).len(), 4);
    }

    #[test]
    fn more_commands_than_there_was_time_for_are_asked_for_again() {
        assert_eq!(trust(8, 1100), Trust::AskAgain);
        assert_eq!(trust(4, 1100), Trust::Take);
        assert_eq!(trust(1, 300), Trust::Take);
        assert_eq!(trust(3, 600), Trust::AskAgain);
        // Even next to nothing can be one.
        assert_eq!(trust(1, 0), Trust::Take);
        assert_eq!(trust(2, 350), Trust::AskAgain);
        assert_eq!(trust(2, 351), Trust::Take);
    }

    /// What is made of a stretch the speech model hears as `with` when it is
    /// told the words to expect and as `without` when it is not, and how
    /// often it was asked.
    async fn asked(with: &str, without: &str, voiced: u64) -> (String, Option<usize>, usize) {
        let times = std::cell::Cell::new(0);
        let (text, again) = transcript(&game(), voiced, |words| {
            times.set(times.get() + 1);
            let text = if words.is_some() { with } else { without };
            async move { Ok(text.to_string()) }
        })
        .await
        .unwrap();
        (text, again, times.get())
    }

    #[tokio::test]
    async fn a_recited_hint_is_asked_again_once_without_it() {
        let game = game();
        let recited = "up, atas, down, bawah, left, kiri, right, kanan";
        let (text, again, times) = asked(recited, "Right.", 1100).await;
        assert_eq!((again, times), (Some(8), 2));
        assert_eq!(keys(game.read(&text, 1100)), ["right"]);
        // The same without the hint: nothing of it is taken, nor asked again.
        let (text, again, times) = asked(recited, recited, 1100).await;
        assert_eq!((again, times), (Some(8), 2));
        assert_eq!(game.read(&text, 1100), Some(Said::TooMany));
        // What can have been said is believed at once, and so is an echo of
        // one word, and what is no command.
        for text in ["right, down", &"right ".repeat(8), "open the browser"] {
            assert_eq!(
                asked(text, "up", 1100).await,
                (text.to_string(), None, 1),
                "{text}"
            );
        }
    }

    #[test]
    fn no_more_commands_than_a_person_can_say() {
        let game = game();
        // One for each 350 ms of voice that was begun, or none at all.
        let recited = "right, down, right, down, right, down, right, down";
        for voiced in [1050, 1100, 2450] {
            let found = game.read_counted(recited, voiced);
            assert_eq!(found, Some((Said::TooMany, 8)), "{voiced} ms");
        }
        assert_eq!(keys(game.read(recited, 2451)).len(), 8);
        assert_eq!(game.read("right, down", 340), Some(Said::TooMany));
        assert_eq!(keys(game.read("right, down", 360)), ["right", "down"]);
        // Even next to nothing can be one.
        assert_eq!(keys(game.read("right", 0)), ["right"]);
        // The stricter rule for one word again and again stays.
        assert_eq!(keys(game.read("right right right", 740)), ["right"]);
        assert_eq!(keys(game.read("right right right", 750)), ["right"; 3]);
    }

    #[test]
    fn an_echoed_hint_is_one_command() {
        let game = game();
        // In 1.4 s there was time for four.
        let echo = "right right right right right right right right";
        let (said, heard) = game.read_counted(echo, 1400).unwrap();
        assert_eq!((keys(Some(said)), heard), (vec!["right".to_string()], 8));
        // However long the voice was, and in whichever language.
        assert_eq!(keys(game.read(echo, 4000)), ["right"]);
        assert_eq!(keys(game.read("right kanan right kanan", 2500)), ["right"]);
        assert_eq!(keys(game.read("right right right", 1400)), ["right"; 3]);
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
            done: Vec::new(),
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

    /// The commands in `text`, however quickly they were said.
    fn found(text: &str) -> Vec<(String, Action)> {
        text.split_whitespace()
            .map(|word| match game().read(word, 300) {
                Some(Said::Commands(mut hits)) => hits.remove(0),
                _ => panic!("{word} is no command"),
            })
            .collect()
    }

    /// Looks at `clip` and finds the commands in `text` in it. Returns which
    /// of them were new.
    fn look(takes: &mut Takes, clip: Clip, text: &str) -> (Range<usize>, Option<u64>) {
        takes.going(clip);
        let Next::Look(clip) = takes.next() else {
            panic!("nothing to look at");
        };
        let commands = found(text);
        let fresh = takes.fresh(&commands);
        let did = fresh.len();
        (fresh, takes.looked(clip.end, &commands, did))
    }

    /// A voice without a gap in it from `from` to `end`.
    fn unbroken(from: u64, end: u64) -> Clip {
        Clip {
            voiced: (from / 320 + 1..=end / 320).map(|at| at * 320).collect(),
            ..clip(0, end, &[])
        }
    }

    #[test]
    fn overlapping_looks_act_on_a_word_once() {
        let mut takes = Takes::default();
        // "Right", from 4000 to 10880, and nothing after it. The first look
        // ends in the middle of the word and makes it out all the same.
        let word = |end: u64| Clip {
            voiced: unbroken(4000, 10880).voiced,
            ..clip(0, end, &[])
        };
        let first = unbroken(4000, 5760);
        assert_eq!(look(&mut takes, first, "right"), (0..0, None));
        assert_eq!(look(&mut takes, word(11360), "right"), (0..1, Some(10880)));
        // The rest of it is in neither the next look, the pause nor the end.
        takes.going(word(16960));
        assert_eq!(takes.next(), Next::Wait);
        takes.paused(word(12480));
        assert_eq!(takes.next(), Next::Wait);
        takes.over(word(20000));
        assert_eq!(takes.next(), Next::Over(None));
    }

    #[test]
    fn a_look_that_is_asked_again_is_not_acted_on_twice() {
        let mut takes = Takes::default();
        look(&mut takes, clip(0, 5600, &[4000]), "right");
        // This one is asked again. The next look and the pause come
        // meanwhile and wait for it.
        takes.going(clip(0, 11200, &[4000, 9000]));
        let Next::Look(doubted) = takes.next() else {
            panic!("nothing to look at");
        };
        takes.going(clip(0, 16800, &[4000, 9000, 15000]));
        assert_eq!(takes.next(), Next::Wait);
        // The second answer: what is acted on is remembered as ever.
        let second = found("right down");
        assert_eq!(takes.fresh(&second), 0..1);
        assert_eq!(takes.looked(doubted.end, &second, 1), None);
        let Next::Look(later) = takes.next() else {
            panic!("the next look was lost");
        };
        assert_eq!(later.done, ["right"]);
        assert_eq!(takes.fresh(&found("right down")), 1..2);
        // That one is not to be believed either time: all of it is thrown
        // away, and what comes after is looked at on its own.
        takes.paused(clip(0, 22400, &[4000, 9000, 15000, 21000]));
        takes.tried(Some(later.end));
        let Next::Try(rest) = takes.next() else {
            panic!("the rest was lost");
        };
        assert_eq!((rest.audio.len(), rest.done), (22400 - 16800, vec![]));
    }

    #[test]
    fn a_voice_without_a_gap_loses_no_more_than_a_word() {
        let mut takes = Takes::default();
        look(&mut takes, unbroken(0, 5760), "right");
        // The next look came late: 350 ms past the first is settled.
        let (fresh, upto) = look(&mut takes, unbroken(0, 24000), "right");
        assert_eq!((fresh, upto), (0..1, Some(5760 + 5600)));
        takes.going(unbroken(0, 28800));
        assert!(matches!(takes.next(), Next::Look(clip) if clip.audio.len() == 28800 - 11360));
    }

    #[test]
    fn a_word_made_out_late_does_not_repeat_the_one_after_it() {
        let mut takes = Takes::default();
        look(&mut takes, clip(0, 5600, &[4000]), "right");
        let two = clip(0, 11200, &[4000, 9000]);
        assert_eq!(look(&mut takes, two, "right down").0, 0..1);
        // Now there is a word before the one that was carried out.
        let three = clip(0, 16800, &[4000, 9000, 15000]);
        assert_eq!(look(&mut takes, three, "left right down").0, 2..2);
        // The pause finds the same, and only "down" is left.
        takes.paused(clip(0, 19000, &[4000, 9000, 15000]));
        let Next::Try(whole) = takes.next() else {
            panic!("the pause was lost");
        };
        assert_eq!(whole.done, ["right"]);
        assert_eq!(after_done(&whole.done, &found("left right down")), 2);
        // Made out as something else, it is counted.
        assert_eq!(after_done(&whole.done, &found("up down")), 1);
        assert_eq!(after_done(&whole.done, &[]), 0);
        // Echoed and cut down to one, there is nothing left.
        let twice = ["right".to_string(), "right".to_string()];
        assert_eq!(after_done(&twice, &found("right")), 1);
    }

    #[test]
    fn a_word_said_without_a_pause_is_acted_on_once() {
        let mut takes = Takes::default();
        // "Right": it may be the start of anything.
        assert_eq!(
            look(&mut takes, clip(0, 5600, &[4000]), "right"),
            (0..0, None)
        );
        // "Right right": the first one was it.
        let two = clip(0, 11200, &[4000, 9000]);
        assert_eq!(look(&mut takes, two, "right right"), (0..1, None));
        // Nothing after the second: that one too, and both are settled.
        let still = clip(0, 16800, &[4000, 9000, 15000]);
        assert_eq!(look(&mut takes, still, "right right"), (1..2, Some(11200)));
        // What comes after is counted from there.
        takes.going(clip(0, 22400, &[4000, 9000, 15000, 21000]));
        let Next::Look(rest) = takes.next() else {
            panic!("the rest was lost");
        };
        assert_eq!((rest.audio.len(), rest.done), (11200, vec![]));
        assert_eq!(takes.fresh(&found("right")), 0..0);
    }

    #[test]
    fn the_pause_acts_only_on_what_is_left() {
        let mut takes = Takes::default();
        look(&mut takes, clip(0, 5600, &[4000]), "right");
        look(&mut takes, clip(0, 11200, &[4000, 9000]), "right right");
        // One was carried out when the pause came.
        takes.paused(clip(0, 14000, &[4000, 9000]));
        let Next::Try(whole) = takes.next() else {
            panic!("the pause was lost");
        };
        assert_eq!((whole.end, whole.done), (14000, vec!["right".to_string()]));
        takes.tried(Some(whole.end));
        takes.over(clip(0, 20000, &[4000, 9000]));
        assert_eq!(takes.next(), Next::Over(None));
        // The next utterance owes nothing to this one.
        takes.paused(clip(20000, 26000, &[24000]));
        assert!(matches!(takes.next(), Next::Try(clip) if clip.done.is_empty()));
    }

    #[test]
    fn a_sentence_that_starts_with_a_command_is_left_whole() {
        let mut takes = Takes::default();
        // "Next", "next week", "next week I..."
        assert_eq!(look(&mut takes, clip(0, 5600, &[4000]), "right").0, 0..0);
        assert_eq!(look(&mut takes, clip(0, 11200, &[4000, 9000]), "").0, 0..0);
        takes.over(clip(0, 20000, &[4000, 9000, 15000]));
        let Next::Over(Some(whole)) = takes.next() else {
            panic!("the sentence was lost");
        };
        assert_eq!((whole.audio.len(), whole.done), (20000, vec![]));
        // A pause makes a look pointless, and only one runs at a time.
        takes.going(clip(20000, 26000, &[24000]));
        takes.paused(clip(20000, 27000, &[24000]));
        assert!(matches!(takes.next(), Next::Try(_)));
        takes.going(clip(20000, 30000, &[24000, 29000]));
        assert_eq!(takes.next(), Next::Wait);
        takes.dropped();
        takes.tried(None);
        assert_eq!(takes.next(), Next::Wait);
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

    #[test]
    fn only_a_stretch_as_short_as_one_command_goes_by_its_sound() {
        let game = game();
        let (word, action) = game.by_sound("right", 340).unwrap();
        assert_eq!((word.as_str(), action), ("right", game_key("right")));
        assert_eq!(game.by_sound("right", A_COMMAND_MS).unwrap().0, "right");
        // Long enough for two: which of them it was, the words tell.
        assert_eq!(game.by_sound("right", A_COMMAND_MS + 20), None);
        // A command of two words has time for both.
        let browser = live(r#"{"new tab":"ctrl+t","close tab":"ctrl+w"}"#).unwrap();
        assert_eq!(
            browser.by_sound("new tab", 2 * A_COMMAND_MS).unwrap().0,
            "new tab"
        );
        assert_eq!(browser.by_sound("new tab", 2 * A_COMMAND_MS + 20), None);
        // Only one of those that are on, and never one that ends them.
        assert_eq!(game.by_sound("jump", 200), None);
        assert_eq!(game.by_sound("", 200), None);
        assert_eq!(game.by_sound("stop", 200), None);
        let music = live(r#"{"stop":"space","next":"n"}"#).unwrap();
        assert_eq!(music.by_sound("stop", 200), None);
        assert_eq!(music.by_sound("next", 200).unwrap().0, "next");
    }

    #[test]
    fn a_guess_from_the_words_is_one_command_and_never_stop() {
        let game = game();
        assert_eq!(game.by_text("left").unwrap().1, game_key("left"));
        assert_eq!(game.by_text("kiri").unwrap().0, "left");
        assert_eq!(game.by_text("jump"), None);
        assert_eq!(game.by_text(""), None);
        assert_eq!(game.by_text("stop"), None);
        let music = live(r#"{"stop":"space","next":"n"}"#).unwrap();
        assert_eq!(music.by_text("stop"), None, "a guess ends nothing");
        let browser = live(r#"{"new tab":"ctrl+t","close tab":"ctrl+w"}"#).unwrap();
        assert_eq!(browser.by_text("new tab").unwrap().0, "new tab");
    }

    #[test]
    fn streaming_skips_a_look_while_one_is_made_out() {
        assert!(keeps_look(false, true));
        assert!(keeps_look(true, false));
        assert!(!keeps_look(true, true));

        let mut takes = Takes::streaming(true);
        takes.going(unbroken(0, 4800));
        assert!(matches!(takes.next(), Next::Look(_)));
        // Still being made out: the next look is not kept for later.
        takes.going(unbroken(0, 7200));
        assert_eq!(takes.next(), Next::Wait);
        takes.looked(4800, &[], 0);
        assert_eq!(takes.next(), Next::Wait, "it was skipped, not queued");
        takes.going(unbroken(0, 9600));
        assert!(matches!(takes.next(), Next::Look(_)));

        // Without streaming the newest one waits its turn, as ever.
        let mut takes = Takes::default();
        takes.going(unbroken(0, 4800));
        assert!(matches!(takes.next(), Next::Look(_)));
        takes.going(unbroken(0, 7200));
        takes.looked(4800, &[], 0);
        assert!(matches!(takes.next(), Next::Look(_)));
    }

    #[test]
    fn a_look_settled_by_a_guess_is_cut_out() {
        let mut takes = Takes::streaming(true);
        takes.going(unbroken(0, 8000));
        assert!(matches!(takes.next(), Next::Look(_)));
        // The embedder named a command in its words: carried out, cut out.
        takes.tried(Some(8000));
        takes.going(unbroken(0, 8000));
        assert_eq!(takes.next(), Next::Wait, "nothing is acted on twice");
        takes.going(unbroken(0, 12000));
        let Next::Look(rest) = takes.next() else {
            panic!("what followed was lost");
        };
        assert_eq!(rest.audio.len(), 4000);
    }

    fn game_key(keys: &str) -> Action {
        Action::Key {
            keys: keys.into(),
            ms: None,
        }
    }

    #[test]
    fn a_stretch_settled_by_its_sound_is_not_acted_on_by_its_words() {
        let mut takes = Takes::default();
        takes.paused(clip(0, 5000, &[4000]));
        assert!(matches!(takes.next(), Next::Try(_)));
        // Only the stretch under way, and only while its words are coming.
        assert!(!takes.sound_may_settle(4000));
        assert!(takes.sound_may_settle(5000));
        takes.settled_by_sound(5000);
        assert!(
            !takes.sound_may_settle(5000),
            "a second answer does nothing"
        );
        // The next word is looked at without waiting for the first's words.
        takes.paused(Clip {
            voiced: (0..7).map(|frame| 6080 + frame * 320).collect(),
            ..clip(0, 9000, &[])
        });
        let Next::Try(second) = takes.next() else {
            panic!("the next word waited for words of no use");
        };
        assert_eq!((second.audio.len(), second.end), (4000, 9000));
        // The first one's words come: they are for nothing, and the second
        // one is still being tried.
        assert!(!takes.words_wanted(5000));
        assert!(takes.sound_may_settle(9000));
        assert!(takes.words_wanted(9000));
        takes.tried(None);
        assert!(!takes.sound_may_settle(9000), "its words came first");
        // The end has nothing left of the first word.
        takes.over(clip(0, 12000, &[4000, 10000]));
        let Next::Over(Some(rest)) = takes.next() else {
            panic!("what came later was lost");
        };
        assert_eq!(rest.audio.len(), 12000 - 5000);
    }

    #[test]
    fn a_stretch_part_of_which_was_acted_on_waits_for_its_words() {
        let mut takes = Takes::default();
        look(&mut takes, clip(0, 5600, &[4000]), "right");
        look(&mut takes, clip(0, 11200, &[4000, 9000]), "right right");
        takes.paused(clip(0, 14000, &[4000, 9000]));
        let Next::Try(whole) = takes.next() else {
            panic!("the pause was lost");
        };
        // Its sound holds a word that was carried out already.
        assert!(!whole.done.is_empty());
        assert!(!takes.sound_may_settle(whole.end));
        // Nor one with a pause in it that was no command: "new... tab" and
        // "bentar, eh..." sound alike, the words tell them apart.
        let mut takes = Takes::default();
        takes.paused(clip(0, 5000, &[4000]));
        assert!(matches!(takes.next(), Next::Try(_)));
        takes.tried(None);
        takes.paused(clip(0, 9000, &[4000, 8000]));
        let Next::Try(longer) = takes.next() else {
            panic!("the pause was lost");
        };
        assert!(!takes.sound_may_settle(longer.end));
        // After a cut, or in the next utterance, the sound may decide again.
        takes.tried(Some(longer.end));
        takes.paused(clip(0, 14000, &[4000, 8000, 13000]));
        assert!(matches!(takes.next(), Next::Try(clip) if takes.sound_may_settle(clip.end)));
        // Nor one after which the user went on speaking.
        let mut takes = Takes::default();
        takes.paused(clip(0, 5000, &[4000]));
        assert!(matches!(takes.next(), Next::Try(_)));
        takes.went_on();
        assert!(!takes.sound_may_settle(5000));
        // Nor is a look ever settled by its sound.
        let mut takes = Takes::default();
        takes.going(clip(0, 5600, &[4000]));
        assert!(matches!(takes.next(), Next::Look(_)));
        assert!(!takes.sound_may_settle(5600));
    }
}
