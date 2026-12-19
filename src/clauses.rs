//! Streaming mode (`voice.streaming`): what Gesit does by itself from words
//! that are still being said. A partial transcript is cut into clauses at the
//! command verbs and the joiners ("open google chrome, open instagram and
//! open x"); a clause that opens an installed application or a known website
//! is an action Gesit can carry out without the model, and it is carried out
//! the moment it is complete: when its name is clear and no other known name
//! goes on from it. It does not wait for the next clause, nor for the pause.
//!
//! The looks that make out the words run several at once (`Looks`), and the
//! newest one handled wins. Each clause acts once in an utterance (`Done`),
//! however many looks read it again, and at the pause only what was not
//! carried out goes to the user's AI (`remainder`), with a note of what was.
//!
//! Pure: nothing here hears, acts or asks. `daemon.rs` does.

use crate::actions::Action;
use crate::agent::normalize;

/// How many looks are made out at once. The speech server of Parakeet
/// (CrispASR 0.8.60) serves one request at a time on one model unless it is
/// started with more workers, each a whole copy of the model, which Gesit
/// does not do: the requests wait at the server, so the next starts the
/// instant one ends.
pub const LOOKS_AT_ONCE: usize = 3;

/// The most names the embedder is offered for one it did not know, as many
/// as a router takes.
pub const MOST_ANCHORS: usize = 32;

/// The words that begin a clause, and what each does. Two-word ones first.
const VERBS: &[(&[&str], Verb)] = &[
    (&["go", "to"], Verb::Open),
    (&["switch", "to"], Verb::Other),
    (&["open"], Verb::Open),
    (&["launch"], Verb::Open),
    (&["start"], Verb::Open),
    (&["close"], Verb::Other),
];

/// Words that end a clause without beginning another verb.
const JOINERS: &[&str] = &["and", "then", "also"];

/// Words around a name that are not part of it: "open up the chrome app".
const BEFORE_NAME: &[&str] = &["up", "the", "my", "a", "an"];
const AFTER_NAME: &[&str] = &[
    "please",
    "now",
    "for",
    "me",
    "app",
    "application",
    "website",
    "site",
    "page",
    "dot",
    "com",
];

/// What is left over that asks for nothing.
const FILLER: &[&str] = &[
    "please", "now", "um", "uh", "eh", "okay", "ok", "so", "hey", "thanks", "thank", "you", "and",
    "then", "also", "oh", "well", "yeah", "yes", "alright", "right",
];

/// Websites Gesit opens by their name: what is said, how it is shown, the
/// address.
const SITES: &[(&str, &str, &str)] = &[
    ("instagram", "instagram.com", "https://www.instagram.com/"),
    ("x", "x.com", "https://x.com/"),
    ("twitter", "x.com", "https://x.com/"),
    ("youtube", "youtube.com", "https://www.youtube.com/"),
    ("gmail", "gmail.com", "https://mail.google.com/"),
    ("github", "github.com", "https://github.com/"),
    ("facebook", "facebook.com", "https://www.facebook.com/"),
    (
        "whatsapp web",
        "web.whatsapp.com",
        "https://web.whatsapp.com/",
    ),
    ("whatsapp", "web.whatsapp.com", "https://web.whatsapp.com/"),
    ("linkedin", "linkedin.com", "https://www.linkedin.com/"),
    ("google", "google.com", "https://www.google.com/"),
    ("reddit", "reddit.com", "https://www.reddit.com/"),
    ("tiktok", "tiktok.com", "https://www.tiktok.com/"),
    ("tik tok", "tiktok.com", "https://www.tiktok.com/"),
    ("chatgpt", "chatgpt.com", "https://chatgpt.com/"),
    ("chat gpt", "chatgpt.com", "https://chatgpt.com/"),
    ("claude", "claude.ai", "https://claude.ai/"),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Verb {
    /// Open, start or go to something.
    Open,
    /// Close or switch to: no step of Gesit's own does that, so the user's
    /// AI does.
    Other,
}

/// What a clause opens.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// An installed application, by its name in the menu.
    App(String),
    /// A website from [`SITES`].
    Site {
        label: &'static str,
        url: &'static str,
    },
}

impl Target {
    /// What tells two targets apart, whatever words named them.
    fn key(&self) -> String {
        match self {
            Target::App(name) => format!("app:{}", normalize(name)),
            Target::Site { url, .. } => format!("site:{url}"),
        }
    }

    /// The step of the action protocol that opens it.
    pub fn action(&self) -> Action {
        match self {
            Target::App(name) => Action::Open {
                app: Some(name.clone()),
                path: None,
                url: None,
            },
            Target::Site { url, .. } => Action::Open {
                app: None,
                path: None,
                url: Some(url.to_string()),
            },
        }
    }

    /// How it is shown on the bar.
    pub fn shown(&self) -> String {
        match self {
            Target::App(name) => name.clone(),
            Target::Site { label, .. } => label.to_string(),
        }
    }
}

/// One clause of what was said.
#[derive(Debug, Clone, PartialEq)]
pub struct Clause {
    /// Its words, as plain lowercase words, the verb included when it was
    /// said.
    pub text: String,
    /// What it opens, when it is something Gesit opens by itself.
    pub target: Option<Target>,
    /// Its target is clear: nothing said after it can change it.
    pub complete: bool,
    /// The name that was not found, when it opens something: the embedder
    /// may still know it (`Known::anchors`).
    pub unknown: Option<String>,
}

impl Clause {
    /// Gesit carries it out by itself, now.
    pub fn is_ready(&self) -> bool {
        self.target.is_some() && self.complete
    }
}

/// The names Gesit can open: the installed applications and [`SITES`].
#[derive(Debug, Clone, Default)]
pub struct Known {
    names: Vec<(String, Target)>,
}

impl Known {
    /// From the names of the installed applications. An application wins
    /// over a site of the same name; one of several words is also known by
    /// the rest of its name ("chrome" for "Google Chrome") where that is
    /// nobody else's.
    pub fn new(apps: &[String]) -> Self {
        let mut names: Vec<(String, Target)> = Vec::new();
        for app in apps {
            let key = normalize(app);
            if !key.is_empty() && !names.iter().any(|(known, _)| *known == key) {
                names.push((key, Target::App(app.clone())));
            }
        }
        let mut aliases: Vec<(String, Target)> = Vec::new();
        for app in apps {
            let key = normalize(app);
            let Some((_, rest)) = key.split_once(' ') else {
                continue;
            };
            if rest.len() < 4 || names.iter().any(|(known, _)| known == rest) {
                continue;
            }
            match aliases.iter().position(|(known, _)| known == rest) {
                // Two applications end the same way: it is neither's.
                Some(at) => aliases[at].1 = Target::App(String::new()),
                None => aliases.push((rest.to_string(), Target::App(app.clone()))),
            }
        }
        names.extend(
            aliases
                .into_iter()
                .filter(|(_, target)| *target != Target::App(String::new())),
        );
        for (said, label, url) in SITES {
            if !names.iter().any(|(known, _)| known == said) {
                names.push((said.to_string(), Target::Site { label, url }));
            }
        }
        Self { names }
    }

    /// The name these words are and what it opens: the same words, the same
    /// without spaces, or a letter or two off on a longer name.
    fn find(&self, words: &str) -> Option<(&str, &Target)> {
        if words.is_empty() {
            return None;
        }
        let squeezed = words.replace(' ', "");
        let same = self
            .names
            .iter()
            .find(|(key, _)| key == words || key.replace(' ', "") == squeezed);
        if let Some((key, target)) = same {
            return Some((key, target));
        }
        let keys: Vec<&str> = self.names.iter().map(|(key, _)| key.as_str()).collect();
        let near = crate::live::snap(words, &keys)?;
        self.names
            .iter()
            .find(|(key, _)| key == near)
            .map(|(key, target)| (key.as_str(), target))
    }

    /// Another name, for something else, goes on from `key`: "google" may
    /// still become "google chrome".
    fn goes_on(&self, key: &str, target: &Target) -> bool {
        let start = format!("{key} ");
        self.names
            .iter()
            .any(|(other, to)| other.starts_with(&start) && to.key() != target.key())
    }

    /// What the embedder is offered for a name that was not found: "open"
    /// and each name that shares the most with it, at most `most`.
    pub fn anchors(&self, words: &str, most: usize) -> Vec<String> {
        let grams = |text: &str| -> Vec<String> {
            let chars: Vec<char> = format!(" {text} ").chars().collect();
            chars
                .windows(3)
                .map(|three| three.iter().collect())
                .collect()
        };
        let wanted = grams(words);
        let mut scored: Vec<(usize, &str)> = self
            .names
            .iter()
            .map(|(key, _)| {
                let shared = grams(key).iter().filter(|g| wanted.contains(g)).count();
                (shared, key.as_str())
            })
            .filter(|(shared, _)| *shared > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
        scored
            .into_iter()
            .take(most)
            .map(|(_, key)| format!("open {key}"))
            .collect()
    }

    /// What an anchor of [`Known::anchors`] opens.
    pub fn by_anchor(&self, anchor: &str) -> Option<Target> {
        let anchor = normalize(anchor);
        let key = anchor.strip_prefix("open ")?;
        self.names
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, target)| target.clone())
    }
}

/// A clause before it is held against the names.
#[derive(Default)]
struct Piece {
    verb: Option<Verb>,
    /// The verb's words, when it was said: "and instagram" has the verb of
    /// the clause before it, unsaid.
    said_verb: Vec<String>,
    words: Vec<String>,
    /// Something came after it: a joiner, another verb or a comma.
    closed: bool,
}

/// The verb that starts at `words[at]`, and how many words it is.
fn verb_at(words: &[String], at: usize) -> Option<(Verb, usize)> {
    VERBS.iter().find_map(|(said, verb)| {
        let end = at + said.len();
        (end <= words.len() && words[at..end].iter().zip(said.iter()).all(|(a, b)| a == b))
            .then_some((*verb, said.len()))
    })
}

/// The text in parts at commas and the like. A full stop counts only
/// between sentences, not in "x.com". Speech engines end every transcript
/// with one, so what ends the text closes nothing.
fn segments(text: &str) -> Vec<String> {
    let ends = |c: char| c.is_whitespace() || matches!(c, '.' | ',' | ';' | '!' | '?' | ':');
    let chars: Vec<char> = text.trim_end_matches(ends).chars().collect();
    let mut parts = vec![String::new()];
    for (at, &c) in chars.iter().enumerate() {
        let next = chars.get(at + 1);
        let splits = matches!(c, ',' | ';' | '!' | '?' | ':')
            || (c == '.' && next.is_none_or(|next| next.is_whitespace()));
        match parts.last_mut() {
            Some(part) if !splits => part.push(c),
            _ => parts.push(String::new()),
        }
    }
    parts
}

/// Puts the piece in progress among the pieces, when anything was said in
/// it.
fn push(pieces: &mut Vec<Piece>, current: &mut Piece, closed: bool) {
    let mut done = std::mem::take(current);
    if !done.said_verb.is_empty() || !done.words.is_empty() {
        done.closed = closed;
        pieces.push(done);
    }
}

fn pieces(text: &str) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut current = Piece::default();
    let mut verb_before: Option<Verb> = None;
    let segments = segments(text);
    let last = segments.len().saturating_sub(1);
    for (index, segment) in segments.iter().enumerate() {
        let words: Vec<String> = normalize(segment)
            .split(' ')
            .filter(|word| !word.is_empty())
            .map(String::from)
            .collect();
        let mut at = 0;
        while at < words.len() {
            // A verb right after a verb is part of a name: "open start menu".
            let named = !current.said_verb.is_empty() && current.words.is_empty();
            if let Some((verb, length)) = verb_at(&words, at).filter(|_| !named) {
                push(&mut pieces, &mut current, true);
                current.verb = Some(verb);
                current.said_verb = words[at..at + length].to_vec();
                verb_before = Some(verb);
                at += length;
                continue;
            }
            if JOINERS.contains(&words[at].as_str()) {
                push(&mut pieces, &mut current, true);
                // "open chrome and instagram": the verb goes on.
                current.verb = verb_before.filter(|_| !pieces.is_empty());
                at += 1;
                continue;
            }
            current.words.push(words[at].clone());
            at += 1;
        }
        // A comma closes what came before it; the end of the text does not.
        push(&mut pieces, &mut current, index < last);
        current.verb = verb_before.filter(|_| !pieces.is_empty());
    }
    pieces
}

/// The clauses of `text`. `whole` when it holds the utterance from its
/// beginning: otherwise the words before the first verb may be the cut end of
/// a clause, and are left out. `at_pause` when the user stopped speaking,
/// which closes the last clause too.
pub fn read(text: &str, known: &Known, whole: bool, at_pause: bool) -> Vec<Clause> {
    let mut clauses = Vec::new();
    for (at, piece) in pieces(text).into_iter().enumerate() {
        if at == 0 && piece.verb.is_none() && !whole {
            continue;
        }
        let said: Vec<String> = piece
            .said_verb
            .iter()
            .chain(piece.words.iter())
            .cloned()
            .collect();
        let text = said.join(" ");
        if text.is_empty() {
            continue;
        }
        let closed = piece.closed || at_pause;
        let (mut target, mut complete, mut unknown) = (None, false, None);
        if piece.verb == Some(Verb::Open) {
            let skip = piece
                .words
                .iter()
                .take_while(|word| BEFORE_NAME.contains(&word.as_str()))
                .count();
            let mut name: Vec<String> = piece.words[skip..].to_vec();
            let mut found = known.find(&name.join(" "));
            while found.is_none()
                && name
                    .last()
                    .is_some_and(|word| AFTER_NAME.contains(&word.as_str()))
            {
                name.pop();
                found = known.find(&name.join(" "));
            }
            match found {
                Some((key, to)) => {
                    complete = closed || !known.goes_on(key, to);
                    target = Some(to.clone());
                }
                // Only where the verb was said: "and write a post" is no
                // name to look for.
                None if closed && !name.is_empty() && !piece.said_verb.is_empty() => {
                    unknown = Some(name.join(" "));
                }
                None => {}
            }
        }
        clauses.push(Clause {
            text,
            target,
            complete,
            unknown,
        });
    }
    clauses
}

/// The looks that are being made out, and which of their answers count.
/// Several run at once; an answer for a look older than one already handled
/// comes too late and is dropped, as is one from an utterance that is over.
#[derive(Debug, Default)]
pub struct Looks {
    started: u64,
    running: usize,
    handled: u64,
    utterance: u64,
}

/// One look: its place among the looks, and the utterance it was of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    seq: u64,
    utterance: u64,
}

impl Looks {
    /// Another look may start now.
    pub fn may_start(&self) -> bool {
        self.running < LOOKS_AT_ONCE
    }

    pub fn start(&mut self) -> Look {
        self.running += 1;
        self.started += 1;
        Look {
            seq: self.started,
            utterance: self.utterance,
        }
    }

    /// The look is made out. Whether its answer is to be handled: it is the
    /// newest so far, of the utterance in progress.
    pub fn ended(&mut self, look: Look) -> bool {
        self.running = self.running.saturating_sub(1);
        if look.utterance != self.utterance || look.seq <= self.handled {
            return false;
        }
        self.handled = look.seq;
        true
    }

    /// A new utterance began: the answers of looks at the last one count no
    /// more.
    pub fn next_utterance(&mut self) {
        self.utterance += 1;
    }
}

/// What was carried out in this utterance, in order. A later look reads the
/// same words again, and sees fewer of them as its window moves on: each
/// clause is found again by what it opens and where it stands after the ones
/// before it, like `live::after_done`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Done {
    keys: Vec<String>,
    shown: Vec<String>,
}

impl Done {
    /// The clauses of a look that are to be carried out now, in order, and
    /// counted as done from now on.
    pub fn fresh(&mut self, clauses: &[Clause]) -> Vec<Clause> {
        let own: Vec<(&Clause, String)> = clauses
            .iter()
            .filter_map(|clause| Some((clause, clause.target.as_ref()?.key())))
            .collect();
        // The longest run of the last ones done that this look still holds,
        // in order: those before it slid out of the look's window.
        let mut start = 0;
        for kept in (1..=self.keys.len()).rev() {
            let mut at = 0;
            let mut found = true;
            for key in &self.keys[self.keys.len() - kept..] {
                match own[at..].iter().position(|(_, own)| own == key) {
                    Some(skipped) => at += skipped + 1,
                    None => {
                        found = false;
                        break;
                    }
                }
            }
            if found {
                start = at;
                break;
            }
        }
        let mut fresh = Vec::new();
        for (clause, key) in &own[start..] {
            if !clause.complete {
                // What follows waits for it: they act in order.
                break;
            }
            self.keys.push(key.clone());
            self.shown.push(format!(
                "opened {}",
                clause
                    .target
                    .as_ref()
                    .map(Target::shown)
                    .unwrap_or_default()
            ));
            fresh.push((*clause).clone());
        }
        fresh
    }

    /// The note that goes to the user's AI with the rest of the request.
    pub fn note(&self) -> Option<String> {
        (!self.shown.is_empty()).then(|| format!("Already done: {}.", self.shown.join(", ")))
    }
}

/// What of the clauses at the pause is left for the user's AI, once those
/// Gesit carries out itself are taken away. None when nothing that asks for
/// anything is left.
pub fn remainder(clauses: &[Clause]) -> Option<String> {
    let rest: Vec<&str> = clauses
        .iter()
        .filter(|clause| !clause.is_ready())
        .map(|clause| clause.text.as_str())
        .filter(|text| text.split(' ').any(|word| !FILLER.contains(&word)))
        .collect();
    (!rest.is_empty()).then(|| rest.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> Known {
        Known::new(&[
            "Google Chrome".to_string(),
            "Firefox".to_string(),
            "Files".to_string(),
        ])
    }

    fn shown(clauses: &[Clause]) -> Vec<(String, bool)> {
        clauses
            .iter()
            .map(|clause| {
                let what = match &clause.target {
                    Some(target) => target.shown(),
                    None => format!("- {}", clause.text),
                };
                (what, clause.complete)
            })
            .collect()
    }

    #[test]
    fn three_clauses_from_one_breath() {
        let clauses = read(
            "Open Google Chrome open Instagram and open X.",
            &known(),
            true,
            false,
        );
        assert_eq!(
            shown(&clauses),
            [
                ("Google Chrome".to_string(), true),
                ("instagram.com".to_string(), true),
                ("x.com".to_string(), true),
            ]
        );
        assert_eq!(clauses[0].text, "open google chrome");
        assert_eq!(
            clauses[2].target.as_ref().unwrap().action(),
            Action::Open {
                app: None,
                path: None,
                url: Some("https://x.com/".into())
            }
        );
        assert_eq!(
            clauses[0].target.as_ref().unwrap().action(),
            Action::Open {
                app: Some("Google Chrome".into()),
                path: None,
                url: None
            }
        );
    }

    #[test]
    fn a_name_half_said_waits() {
        let clauses = read("open google chrome open insta", &known(), true, false);
        assert_eq!(clauses.len(), 2);
        assert!(clauses[0].is_ready());
        assert!(!clauses[1].is_ready());
        assert_eq!(clauses[1].target, None);
        // Not closed yet: the embedder is not asked about it.
        assert_eq!(clauses[1].unknown, None);
    }

    #[test]
    fn a_short_site_name_is_complete_at_once() {
        let clauses = read("open x", &known(), true, false);
        assert_eq!(shown(&clauses), [("x.com".to_string(), true)]);
    }

    #[test]
    fn a_name_another_goes_on_from_waits_for_the_next_word() {
        // "google" may still become "google chrome".
        let clauses = read("open google", &known(), true, false);
        assert_eq!(shown(&clauses), [("google.com".to_string(), false)]);
        // The next word settles it either way.
        let clauses = read("open google chrome", &known(), true, false);
        assert_eq!(shown(&clauses), [("Google Chrome".to_string(), true)]);
        let clauses = read("open google and", &known(), true, false);
        assert_eq!(shown(&clauses), [("google.com".to_string(), true)]);
        // So does the pause.
        let clauses = read("open google", &known(), true, true);
        assert_eq!(shown(&clauses), [("google.com".to_string(), true)]);
        // "whatsapp" and "whatsapp web" are the same site: nothing to wait
        // for.
        let clauses = read("open whatsapp", &known(), true, false);
        assert_eq!(shown(&clauses), [("web.whatsapp.com".to_string(), true)]);
    }

    #[test]
    fn names_are_found_the_ways_people_say_them() {
        let known = known();
        let first = |text: &str| read(text, &known, true, true)[0].target.clone();
        let chrome = Some(Target::App("Google Chrome".into()));
        assert_eq!(first("open chrome"), chrome);
        assert_eq!(first("launch the chrome app please"), chrome);
        assert_eq!(first("start google crome"), chrome);
        assert_eq!(
            first("open up firefox"),
            Some(Target::App("Firefox".into()))
        );
        assert_eq!(
            first("go to youtube.com").map(|to| to.shown()),
            Some("youtube.com".into())
        );
        // Something else, not a name.
        assert_eq!(first("open the report from yesterday"), None);
        assert_eq!(
            read("open the report from yesterday", &known, true, true)[0].unknown,
            Some("report from yesterday".into())
        );
        // An application wins over a site of the same name.
        let own = Known::new(&["YouTube".to_string()]);
        assert_eq!(
            read("open youtube", &own, true, true)[0].target,
            Some(Target::App("YouTube".into()))
        );
    }

    #[test]
    fn what_gesit_cannot_do_is_a_clause_of_its_own() {
        let clauses = read(
            "please open chrome and write a post about cats, then close spotify",
            &known(),
            true,
            true,
        );
        assert_eq!(
            shown(&clauses),
            [
                ("- please".to_string(), false),
                ("Google Chrome".to_string(), true),
                ("- write a post about cats".to_string(), false),
                ("- close spotify".to_string(), false),
            ]
        );
        // "and" carries the verb to a bare name.
        let clauses = read("open chrome and instagram", &known(), true, true);
        assert_eq!(
            shown(&clauses),
            [
                ("Google Chrome".to_string(), true),
                ("instagram.com".to_string(), true)
            ]
        );
    }

    #[test]
    fn the_cut_start_of_a_look_is_left_out() {
        // The look's window began inside "open google chrome".
        let clauses = read("chrome open instagram", &known(), false, false);
        assert_eq!(shown(&clauses), [("instagram.com".to_string(), true)]);
        // From the beginning of the utterance it is a clause, though not one
        // Gesit does.
        let clauses = read("chrome open instagram", &known(), true, false);
        assert_eq!(clauses.len(), 2);
        assert!(!clauses[0].is_ready());
    }

    #[test]
    fn each_clause_acts_once_across_overlapping_looks() {
        let known = known();
        let mut done = Done::default();
        let acted = |done: &mut Done, text: &str, whole: bool| -> Vec<String> {
            done.fresh(&read(text, &known, whole, false))
                .iter()
                .map(|clause| clause.target.as_ref().unwrap().shown())
                .collect()
        };
        // The looks of "open google chrome open instagram and open x" as it
        // is said, each the newest 2.5 s.
        assert!(acted(&mut done, "open google", true).is_empty());
        assert_eq!(
            acted(&mut done, "open google chrome", true),
            ["Google Chrome"]
        );
        assert!(acted(&mut done, "open google chrome open", true).is_empty());
        assert!(acted(&mut done, "open google chrome open insta", true).is_empty());
        assert_eq!(
            acted(&mut done, "open google chrome open instagram", true),
            ["instagram.com"]
        );
        // The window moved on: chrome is cut, then gone.
        assert!(acted(&mut done, "chrome open instagram and", false).is_empty());
        assert!(acted(&mut done, "open instagram and open", false).is_empty());
        assert_eq!(acted(&mut done, "instagram and open x", false), ["x.com"]);
        assert!(acted(&mut done, "and open x", false).is_empty());
        // The whole of it at the pause: nothing again.
        assert!(
            done.fresh(&read(
                "Open Google Chrome, open Instagram and open X.",
                &known,
                true,
                true
            ))
            .is_empty()
        );
        assert_eq!(
            done.note().as_deref(),
            Some("Already done: opened Google Chrome, opened instagram.com, opened x.com.")
        );
    }

    #[test]
    fn a_look_that_skips_ahead_acts_on_everything_new_in_order() {
        let known = known();
        let mut done = Done::default();
        let fresh = done.fresh(&read(
            "open chrome open instagram open x",
            &known,
            true,
            false,
        ));
        assert_eq!(fresh.len(), 3);
        // A clause that is not complete holds up those after it.
        let mut done = Done::default();
        let fresh = done.fresh(&read("open google", &known, true, false));
        assert!(fresh.is_empty());
        assert_eq!(done.note(), None);
    }

    #[test]
    fn the_newest_look_wins() {
        let mut looks = Looks::default();
        let first = looks.start();
        let second = looks.start();
        let third = looks.start();
        assert!(!looks.may_start(), "three at once at most");
        // The second answers first: the first is too late after it.
        assert!(looks.ended(second));
        assert!(looks.may_start());
        assert!(!looks.ended(first));
        assert!(looks.ended(third));
        // A look of the last utterance counts no more.
        let old = looks.start();
        looks.next_utterance();
        let new = looks.start();
        assert!(!looks.ended(old));
        assert!(looks.ended(new));
        assert!(looks.may_start());
    }

    #[test]
    fn what_remains_goes_to_the_ai() {
        let known = known();
        let mut done = Done::default();
        let clauses = read(
            "open google chrome open instagram and write a post about cats",
            &known,
            true,
            true,
        );
        assert_eq!(done.fresh(&clauses).len(), 2);
        assert_eq!(
            remainder(&clauses).as_deref(),
            Some("write a post about cats")
        );
        assert_eq!(
            done.note().as_deref(),
            Some("Already done: opened Google Chrome, opened instagram.com.")
        );
        // Everything was done: nothing remains, filler aside.
        let clauses = read("okay open chrome and open x please", &known, true, true);
        assert_eq!(remainder(&clauses), None);
        // A name with more to it is the AI's, whole.
        let clauses = read(
            "open google chrome to the settings page",
            &known,
            true,
            true,
        );
        assert_eq!(
            remainder(&clauses).as_deref(),
            Some("open google chrome to the settings page")
        );
    }

    #[test]
    fn the_embedder_is_offered_the_nearest_names() {
        let known = known();
        let anchors = known.anchors("fire fox", 2);
        assert_eq!(anchors[0], "open firefox");
        assert_eq!(anchors.len(), 2);
        assert_eq!(
            known.by_anchor("open firefox"),
            Some(Target::App("Firefox".into()))
        );
        assert_eq!(known.by_anchor("close firefox"), None);
    }
}
