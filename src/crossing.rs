//! Where the decision about a recording and the words made out of it meet. The
//! two are worked on at the same moment, the decision by Gesit Cloud and the
//! words by the speech engine here, and whichever is needed first is waited
//! for: a command needs no words, anything else does. Without a router that
//! hears, this only passes the words on.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::agent::AbortOnDrop;
use crate::route::Route;

/// How many things said are remembered: more are never under way.
const MOST_TAKES: usize = 8;

/// What is to be done about something said, now that one more thing is known.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// The other half is still on the way, or nothing is left to do.
    Wait,
    /// Nothing was decided from the recording: the words are what there is.
    Words(String),
    /// This command, whatever the words turn out to be.
    Do(String),
    /// Both are here.
    Go(Route, String),
}

#[derive(Debug, Clone, PartialEq)]
enum Stage {
    /// The recording was sent and the answer is on its way.
    Asked,
    /// Nothing comes from the recording.
    Nothing,
    Decided(Route),
    /// It was a command, and it was carried out.
    Done,
}

struct Take {
    stage: Stage,
    words: Option<String>,
    sound: Option<Arc<Vec<i16>>>,
    /// The question under way. It ends with this.
    _asking: Option<AbortOnDrop<()>>,
}

#[derive(Default)]
pub struct Crossing {
    takes: BTreeMap<u64, Take>,
}

impl Crossing {
    /// Something was said. `sound` is kept for a router that can use it, and
    /// `asking` is the question about it when that was sent already.
    pub fn heard(
        &mut self,
        take: u64,
        sound: Option<Arc<Vec<i16>>>,
        asking: Option<tokio::task::JoinHandle<()>>,
    ) {
        let stage = match asking {
            Some(_) => Stage::Asked,
            None => Stage::Nothing,
        };
        self.takes.insert(
            take,
            Take {
                stage,
                words: None,
                sound,
                _asking: asking.map(AbortOnDrop),
            },
        );
        while self.takes.len() > MOST_TAKES {
            self.takes.pop_first();
        }
    }

    /// The user went on speaking: what was asked about the part so far is of
    /// no use any more.
    pub fn forget(&mut self, take: u64) {
        self.takes.remove(&take);
    }

    pub fn sound(&self, take: u64) -> Option<Arc<Vec<i16>>> {
        self.takes.get(&take)?.sound.clone()
    }

    /// The router has answered. None when it decided nothing.
    pub fn decided(&mut self, take: u64, route: Option<Route>) -> Step {
        let Some(of) = self.takes.get_mut(&take) else {
            return Step::Wait;
        };
        of.stage = route.map_or(Stage::Nothing, Stage::Decided);
        of.next()
    }

    /// The words are made out.
    pub fn words(&mut self, take: u64, words: String) -> Step {
        let Some(of) = self.takes.get_mut(&take) else {
            return Step::Words(words);
        };
        of.words = Some(words);
        of.next()
    }

    /// The command for it is known, so the words only matter if it cannot be
    /// carried out.
    pub fn needs_no_words(&self, take: u64) -> bool {
        let stage = self.takes.get(&take).map(|of| &of.stage);
        matches!(stage, Some(Stage::Done | Stage::Decided(Route::Direct(_))))
    }

    /// The command was carried out: the words have nothing to add.
    pub fn done(&mut self, take: u64) {
        if let Some(of) = self.takes.get_mut(&take) {
            of.stage = Stage::Done;
        }
    }

    /// The command could not be carried out unasked: it is a request.
    pub fn not_done(&mut self, take: u64) -> Step {
        self.decided(take, Some(Route::Think))
    }
}

impl Take {
    fn next(&self) -> Step {
        match (&self.stage, &self.words) {
            (Stage::Decided(Route::Direct(command)), _) => Step::Do(command.clone()),
            (Stage::Asked | Stage::Done, _) | (_, None) => Step::Wait,
            (Stage::Nothing, Some(words)) => Step::Words(words.clone()),
            (Stage::Decided(route), Some(words)) => Step::Go(route.clone(), words.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Routing;
    use crate::providers::cloud::tests::{body, no, picked, remote};
    use crate::providers::fake;
    use crate::route::{RouteState, Router, decide, recording};

    fn asking() -> Option<tokio::task::JoinHandle<()>> {
        Some(tokio::spawn(std::future::pending()))
    }

    const WORDS: &str = "tulis surat";

    #[tokio::test]
    async fn only_a_command_goes_ahead_of_the_words() {
        let left = || Route::Direct("left".into());
        let mut both = Crossing::default();
        both.heard(1, None, asking());
        assert_eq!(both.decided(1, Some(left())), Step::Do("left".into()));
        assert!(both.needs_no_words(1));
        both.done(1);
        assert_eq!(
            both.words(1, WORDS.into()),
            Step::Wait,
            "nothing is done twice"
        );

        for route in [Route::Write, Route::Think, Route::Ignore] {
            let go = Step::Go(route.clone(), WORDS.into());
            both.heard(2, None, asking());
            assert_eq!(both.decided(2, Some(route.clone())), Step::Wait);
            assert!(!both.needs_no_words(2));
            assert_eq!(both.words(2, WORDS.into()), go);
            // The other way round it is the decision that is waited for.
            both.heard(3, None, asking());
            assert_eq!(both.words(3, WORDS.into()), Step::Wait);
            assert_eq!(both.decided(3, Some(route)), go);
        }
    }

    #[tokio::test]
    async fn a_command_that_cannot_be_done_becomes_a_request() {
        let mut both = Crossing::default();
        both.heard(1, None, asking());
        both.decided(1, Some(Route::Direct("run".into())));
        assert_eq!(both.not_done(1), Step::Wait, "the words are not here yet");
        let go = Step::Go(Route::Think, "run".into());
        assert_eq!(both.words(1, "run".into()), go);
        both.heard(2, None, asking());
        both.words(2, "run".into());
        both.decided(2, Some(Route::Direct("run".into())));
        assert_eq!(both.not_done(2), go);
    }

    #[tokio::test]
    async fn without_a_decision_the_words_are_all_there_is() {
        let mut both = Crossing::default();
        let words = || Step::Words(WORDS.into());
        assert_eq!(both.words(9, WORDS.into()), words());
        both.heard(1, None, None);
        assert_eq!(both.words(1, WORDS.into()), words());
        both.heard(2, None, asking());
        assert_eq!(both.words(2, WORDS.into()), Step::Wait);
        assert_eq!(both.decided(2, None), words());
        // The user went on speaking: an answer that comes late is for nothing.
        both.heard(3, None, asking());
        both.forget(3);
        assert_eq!(both.decided(3, Some(Route::Write)), Step::Wait);
        for take in 10..40 {
            both.heard(take, None, None);
        }
        assert_eq!(both.takes.len(), MOST_TAKES);
    }

    /// Asks the server about a recording the way the daemon does, with nothing
    /// known of the words.
    async fn by_sound(answer: (u16, String), name: &str, ms: u64) -> (Option<Route>, String) {
        let (base, mut seen) = fake::server(vec![answer]).await;
        let remote = remote(&base, name);
        let state = RouteState {
            commands: vec!["left".into()],
            audio: Some(recording(&[500; 1600])),
            ..RouteState::default()
        };
        let config = Routing {
            cloud_timeout_ms: ms,
            ..Routing::default()
        };
        let route = decide(&remote, &state, &config).await.route;
        let request = seen.recv().await.unwrap();
        (remote.hears().then_some(route), request)
    }

    #[tokio::test]
    async fn what_the_cloud_decides_meets_the_words_whenever_they_come() {
        // A command is done with no words at all.
        let mut both = Crossing::default();
        both.heard(1, None, asking());
        let (route, request) = by_sound(picked("direct", "left"), "cross-do", 10_000).await;
        assert!(body(&request)["state"].get("transcript").is_none());
        assert!(body(&request)["audio"]["data"].is_string());
        assert_eq!(both.decided(1, route), Step::Do("left".into()));
        // Writing and thinking are the user's own AI's, with the words.
        for (name, wanted) in [("write", Route::Write), ("think", Route::Think)] {
            both.heard(2, None, asking());
            let answer = picked(name, "");
            let (route, _) = by_sound(answer, &format!("cross-{name}"), 10_000).await;
            assert_eq!(both.decided(2, route), Step::Wait);
            assert_eq!(both.words(2, WORDS.into()), Step::Go(wanted, WORDS.into()));
        }
        // A refusal is as good as no router.
        both.heard(3, None, asking());
        let (route, _) = by_sound(no(402, "no_credits"), "cross-no", 10_000).await;
        assert_eq!(both.decided(3, route), Step::Wait);
        let request = Step::Go(Route::Think, WORDS.into());
        assert_eq!(both.words(3, WORDS.into()), request);
        // An older server gets the words, once they are there.
        both.heard(4, None, asking());
        let (route, _) = by_sound((404, "{}".into()), "cross-old", 10_000).await;
        assert_eq!(both.decided(4, route), Step::Wait);
        assert_eq!(both.words(4, WORDS.into()), Step::Words(WORDS.into()));
    }
}
