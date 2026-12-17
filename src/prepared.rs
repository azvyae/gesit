//! Live commands kept for the next time. The model works out once which
//! words belong to a game, a player or a slide show and what they press
//! there; after that the first "right" in the same game needs no model.
//!
//! Only presses are kept ([`Action::only_presses`]): a place on the screen
//! is somewhere else the next time. What is kept goes through the same
//! checks as any live command when it is used (`agent::act_live`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::actions::Action;
use crate::agent::normalize;
use crate::front::Front;
use crate::live::{Does, Live, Said};

/// The sets kept. The oldest make room.
const MOST_SETS: usize = 30;
/// A request of more words than this is no single command.
pub const MOST_WORDS: usize = 3;
/// A longer name is a description, not something found in a title.
const LONGEST_NAME: usize = 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Set {
    /// What they are for, as the model named it: "2048".
    #[serde(rename = "for")]
    app: String,
    words: BTreeMap<String, Does>,
}

/// The sets, newest first, and the file they are kept in.
#[derive(Default)]
pub struct Shelf {
    /// None keeps them in memory only.
    file: Option<PathBuf>,
    sets: Vec<Set>,
}

/// Whether a window is the application or game a set is for: its name stands
/// in the title or the application's name, as whole words.
fn is_for(app: &str, front: &Front) -> bool {
    let app = normalize(app);
    !app.is_empty()
        && [&front.title, &front.app]
            .iter()
            .any(|text| format!(" {} ", normalize(text)).contains(&format!(" {app} ")))
}

/// Whether a set still fits the next time.
fn can_be_kept(words: &BTreeMap<String, Does>) -> bool {
    !words.is_empty()
        && words.values().all(|does| match does {
            Does::Keys(_) => true,
            Does::Act(action) => action.only_presses(),
        })
}

/// What a short request does in a set.
fn commands(set: &Set, text: &str, voiced_ms: u64) -> Option<(Live, Vec<(String, Action)>)> {
    let live = Live::new(&set.words).ok()?.prepared(true);
    match live.read(text, voiced_ms)? {
        Said::Commands(commands) => Some((live, commands)),
        Said::Stop | Said::TooMany => None,
    }
}

impl Shelf {
    /// What was kept in `file`. One that cannot be read is an empty one: it
    /// fills again by itself.
    pub fn open(file: PathBuf) -> Self {
        let sets = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            file: Some(file),
            sets,
        }
    }

    /// Keeps a set for the next time `app` is in front, in place of the one
    /// before. Does nothing with a set that would not fit then.
    pub fn keep(&mut self, app: &str, words: &BTreeMap<String, Does>) -> Result<()> {
        let name = normalize(app);
        if name.is_empty() || name.chars().count() > LONGEST_NAME || !can_be_kept(words) {
            return Ok(());
        }
        self.sets.retain(|set| normalize(&set.app) != name);
        self.sets.insert(
            0,
            Set {
                app: app.trim().to_string(),
                words: words.clone(),
            },
        );
        self.sets.truncate(MOST_SETS);
        match &self.file {
            Some(file) => save(file, &self.sets),
            None => Ok(()),
        }
    }

    /// Whether any set has a command for this. Asked first, because finding
    /// out which window is in front takes a moment.
    pub fn knows(&self, text: &str, voiced_ms: u64) -> bool {
        normalize(text).split(' ').count() <= MOST_WORDS
            && self
                .sets
                .iter()
                .any(|set| commands(set, text, voiced_ms).is_some())
    }

    /// The commands kept for the window in front, one way to say each.
    pub fn words(&self, front: &Front) -> Vec<String> {
        self.sets
            .iter()
            .filter(|set| is_for(&set.app, front))
            .filter_map(|set| Live::new(&set.words).ok())
            .flat_map(|live| live.words())
            .collect()
    }

    /// The set for the window in front, and what was asked of it.
    pub fn find(
        &self,
        text: &str,
        voiced_ms: u64,
        front: &Front,
    ) -> Option<(Live, Vec<(String, Action)>)> {
        if normalize(text).split(' ').count() > MOST_WORDS {
            return None;
        }
        self.sets
            .iter()
            .filter(|set| is_for(&set.app, front))
            .find_map(|set| commands(set, text, voiced_ms))
    }
}

fn save(file: &Path, sets: &[Set]) -> Result<()> {
    if let Some(dir) = file.parent() {
        crate::private::folder(dir)?;
    }
    let text = serde_json::to_string_pretty(sets).context("could not write live commands")?;
    crate::private::write(file, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(json: &str) -> BTreeMap<String, Does> {
        serde_json::from_str(json).unwrap()
    }

    fn front(title: &str, app: &str) -> Front {
        Front {
            app: app.into(),
            title: title.into(),
            area: None,
        }
    }

    const ARROWS: &str = r#"{"up, atas":"up","down":"down","left":"left","right":"right"}"#;

    fn pressed(found: Option<(Live, Vec<(String, Action)>)>) -> Vec<String> {
        found.map_or(Vec::new(), |(live, commands)| {
            assert!(live.is_prepared());
            commands
                .iter()
                .map(|(_, action)| action.describe())
                .collect()
        })
    }

    #[test]
    fn a_set_is_found_by_the_window_in_front() {
        let mut shelf = Shelf::default();
        shelf.keep("2048", &words(ARROWS)).unwrap();
        shelf.keep("Spotify", &words(r#"{"next":"n"}"#)).unwrap();
        let game = front("Play 2048 online - Google Chrome", "google-chrome");
        assert_eq!(pressed(shelf.find("Right.", 300, &game)), ["press right"]);
        assert_eq!(
            pressed(shelf.find("geser kanan", 500, &game)),
            ["press right"]
        );
        // Another window, a word it does not have, a sentence, the end.
        let editor = front("notes 20480.txt", "gedit");
        assert!(shelf.find("right", 300, &editor).is_none());
        assert!(shelf.find("next", 300, &game).is_none());
        assert!(shelf.find("go to the right", 900, &game).is_none());
        assert!(shelf.find("stop", 300, &game).is_none());
        // The application's name counts too, in any case.
        let player = front("Some song", "spotify");
        assert_eq!(pressed(shelf.find("next", 300, &player)), ["press n"]);
        assert!(shelf.knows("atas", 300) && shelf.knows("lanjut", 300));
        assert!(!shelf.knows("open Chrome", 900) && !shelf.knows("stop", 300));
    }

    #[test]
    fn only_presses_are_kept() {
        let mut shelf = Shelf::default();
        let held = r#"{"go":{"do":"hold","keys":"w"},"halt":{"do":"release"},"look":{"do":"turn","dx":90},"gas":{"do":"pad","rt":1}}"#;
        shelf.keep("Minecraft", &words(held)).unwrap();
        assert_eq!(shelf.sets.len(), 1);
        let place = r#"{"fire":{"do":"click","x":3,"y":4},"up":"up"}"#;
        shelf.keep("Shooter", &words(place)).unwrap();
        shelf.keep(" ", &words(ARROWS)).unwrap();
        shelf.keep("Empty", &BTreeMap::new()).unwrap();
        shelf.keep(&"long ".repeat(30), &words(ARROWS)).unwrap();
        assert_eq!(shelf.sets.len(), 1);
    }

    #[test]
    fn the_newest_are_kept_and_found_again() {
        let dir = std::env::temp_dir().join(format!("gesit-prepared-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("live-commands.json");
        let mut shelf = Shelf::open(file.clone());
        assert!(shelf.sets.is_empty());
        let walk = words(r#"{"go":{"do":"hold","keys":"w"},"gas":{"do":"pad","rt":0.5}}"#);
        for n in 0..MOST_SETS + 5 {
            shelf.keep(&format!("Game {n}"), &walk).unwrap();
        }
        shelf.keep("GAME 20", &words(ARROWS)).unwrap();
        let again = Shelf::open(file.clone());
        assert_eq!(again.sets.len(), MOST_SETS);
        assert_eq!(again.sets[0].app, "GAME 20");
        assert_eq!(again.sets[0].words, words(ARROWS));
        assert_eq!(again.sets[1].words, walk);
        assert_eq!(again.sets[1].app, format!("Game {}", MOST_SETS + 4));
        // A file that was broken by hand is started over.
        std::fs::write(&file, "not json").unwrap();
        assert!(Shelf::open(file).sets.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
