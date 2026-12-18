//! The decision step between hearing something and starting on it: the
//! embedder (`embed.rs`), which hears the recording on this computer and
//! names a command whose sound is close to what was said. Everything else,
//! and everything it is unsure of, too slow for or fails at, goes to the
//! user's own AI. It is asked while the speech engine still makes out the
//! words; `crossing.rs` is where both results meet.
//!
//! A router can only pick. It cannot act: a command it names must be one
//! that is at hand already and goes through `agent::act_live` with the same
//! checks as ever.

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use futures_util::future::BoxFuture;

use crate::agent::normalize;
use crate::config::Routing;

/// The most commands a router is offered.
const MOST_COMMANDS: usize = 32;
/// How sure a router that does not hold its answers against limits of its
/// own has to be, 0 to 1.
const THRESHOLD: f32 = 0.8;

/// The most of a recording that a router is given: a command is short, and
/// the embedder's server gets the whole file at once.
const SOUND_SECONDS: usize = 30;
const SOUND_BYTES: usize = 1_500_000;

/// A recording that goes along. Printed as its size, never as what is in it.
#[derive(Clone, PartialEq)]
pub struct Attached(Arc<Vec<u8>>);

impl Attached {
    pub fn new(data: Vec<u8>) -> Self {
        Self(Arc::new(data))
    }

    /// What it holds, as base64 text for a request.
    pub(crate) fn base64(&self) -> String {
        use base64::Engine as _;
        base64::engine::general_purpose::STANDARD.encode(self.0.as_slice())
    }
}

impl std::fmt::Debug for Attached {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} bytes", self.0.len())
    }
}

/// What was said as a recording: the end of it where it is too long.
pub fn recording(samples: &[i16]) -> Attached {
    let header = crate::voice::wav(&[]).len();
    let most = (SOUND_SECONDS * crate::voice::SAMPLE_RATE as usize).min((SOUND_BYTES - header) / 2);
    Attached::new(crate::voice::wav(
        &samples[samples.len().saturating_sub(most)..],
    ))
}

/// What is known when something was said.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RouteState {
    /// Empty while the words are not made out yet.
    pub transcript: String,
    /// The title of the window in front, where the system says.
    pub app: Option<String>,
    /// The last request and what came of it.
    pub last_action: Option<String>,
    /// The words that can be acted on right now, one way to say each.
    pub commands: Vec<String>,
    /// The recording. For [`Router::hears`].
    pub audio: Option<Attached>,
}

/// What is to become of something that was said.
#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    /// It is this command, and nothing else.
    Direct(String),
    /// Anything else the model is to do.
    Think,
}

impl Route {
    /// For the log, which never has what was said.
    pub fn name(&self) -> &'static str {
        match self {
            Route::Direct(_) => "direct",
            Route::Think => "think",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Decision {
    pub route: Route,
    /// 0 to 1.
    pub confidence: f32,
}

impl Decision {
    /// Leaves it to the model.
    fn think(confidence: f32) -> Self {
        Self {
            route: Route::Think,
            confidence,
        }
    }
}

/// Something that decides. [`decide`] is how it is asked.
pub trait Router: Send + Sync {
    /// Its own answer, not yet held against the settings.
    fn decide<'a>(&'a self, state: &'a RouteState) -> BoxFuture<'a, Result<Decision>>;

    /// It leaves what it is not sure of to the model by itself, so that
    /// [`THRESHOLD`] has no say.
    fn is_sure(&self) -> bool {
        false
    }

    /// It takes the recording itself and need not wait for the words.
    fn hears(&self) -> bool {
        false
    }
}

/// The embedder of the settings, ready to be asked. It is downloaded first
/// where it is not here yet.
pub async fn open(config: &Routing, http: &reqwest::Client) -> Result<Arc<dyn Router>> {
    let record = Some(crate::embed::record_path());
    let embed = crate::embed::Embed::open(config, http, record).await?;
    Ok(Arc::new(embed))
}

/// Asks a router and leaves one line about it in the log. Whatever goes wrong
/// comes out as [`Route::Think`].
pub async fn decide(router: &dyn Router, state: &RouteState, config: &Routing) -> Decision {
    let started = Instant::now();
    let threshold = if router.is_sure() { 0.0 } else { THRESHOLD };
    let limit = Duration::from_millis(config.timeout_ms);
    let (decision, why) = match tokio::time::timeout(limit, router.decide(state)).await {
        Ok(Ok(decision)) => settle(decision, threshold, &state.commands),
        Ok(Err(e)) => (Decision::think(0.0), Some(format!("it failed: {e:#}"))),
        Err(_) => (Decision::think(0.0), Some("it took too long".to_string())),
    };
    log!(
        "router: {}, confidence {:.2}, {} ms{}",
        decision.route.name(),
        decision.confidence,
        started.elapsed().as_millis(),
        why.map_or_else(String::new, |why| format!(" ({why})"))
    );
    decision
}

/// Holds an answer against the settings and what is possible. Returns why it
/// was not taken as it came.
pub(crate) fn settle(
    decision: Decision,
    threshold: f32,
    commands: &[String],
) -> (Decision, Option<String>) {
    let Decision { route, confidence } = decision;
    if !(0.0..=1.0).contains(&confidence) {
        return (Decision::think(0.0), Some("no usable confidence".into()));
    }
    if confidence < threshold {
        let why = format!("{} is not sure enough", route.name());
        return (Decision::think(confidence), Some(why));
    }
    if let Route::Direct(command) = &route {
        let wanted = normalize(command);
        let known = commands
            .iter()
            .find(|known| !wanted.is_empty() && normalize(known) == wanted);
        return match known {
            Some(known) => {
                let route = Route::Direct(known.clone());
                (Decision { route, confidence }, None)
            }
            None => {
                let why = "direct names no command at hand".to_string();
                (Decision::think(confidence), Some(why))
            }
        };
    }
    (Decision { route, confidence }, None)
}

/// The commands as they are offered: plain words, each once.
pub(crate) fn offered(state: &RouteState) -> Vec<String> {
    let mut commands: Vec<String> = Vec::new();
    for command in &state.commands {
        let command = normalize(command);
        if !command.is_empty() && !commands.contains(&command) {
            commands.push(command);
        }
    }
    commands.truncate(MOST_COMMANDS);
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sure(route: Route) -> Decision {
        Decision {
            route,
            confidence: 0.9,
        }
    }

    #[test]
    fn an_unsure_answer_is_left_to_the_model() {
        for route in [Route::Think, Route::Direct("left".into())] {
            let unsure = Decision {
                route: route.clone(),
                confidence: 0.79,
            };
            let commands = ["left".to_string()];
            let (taken, why) = settle(unsure, 0.8, &commands);
            assert_eq!(taken, Decision::think(0.79));
            assert!(why.is_some());
            let (taken, why) = settle(sure(route.clone()), 0.8, &commands);
            assert_eq!(taken, sure(route));
            assert_eq!(why, None);
        }
        for odd in [f32::NAN, -0.1, 95.0] {
            let odd = Decision {
                route: Route::Direct("left".into()),
                confidence: odd,
            };
            assert_eq!(settle(odd, 0.0, &[]).0.route, Route::Think);
        }
    }

    #[test]
    fn only_a_command_at_hand_can_be_named() {
        let commands = ["Left".to_string(), "next song".to_string()];
        let taken = |command: &str| {
            settle(sure(Route::Direct(command.into())), 0.8, &commands)
                .0
                .route
        };
        assert_eq!(taken("left"), Route::Direct("Left".into()));
        assert_eq!(taken("Next song."), Route::Direct("next song".into()));
        for other in ["delete everything", "", "lef"] {
            assert_eq!(taken(other), Route::Think, "{other}");
        }
    }

    #[test]
    fn the_end_of_a_long_recording_is_what_is_sent() {
        let header = crate::voice::wav(&[]).len();
        let second = crate::voice::SAMPLE_RATE as usize;
        let short = recording(&vec![1; second]);
        assert_eq!(short.0.len(), header + 2 * second);
        let mut samples = vec![1i16; 40 * second];
        samples[10 * second..].fill(2);
        let long = recording(&samples);
        assert_eq!(long.0.len(), header + 2 * SOUND_SECONDS * second);
        assert!(long.0.len() <= SOUND_BYTES);
        assert!(long.0[header..].chunks(2).all(|sample| sample == [2, 0]));
    }

    #[test]
    fn nothing_of_a_recording_can_be_printed() {
        let state = RouteState {
            audio: Some(Attached::new(b"RIFF-the-voice".to_vec())),
            ..RouteState::default()
        };
        let printed = format!("{state:?}");
        assert!(printed.contains("14 bytes"));
        assert!(!printed.contains("voice") && !printed.contains("82, 73"));
    }
}
