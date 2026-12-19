//! The background process: owns the screen session, the tray icon and the
//! one running task, and answers the `gesit` command over a socket.

use std::collections::VecDeque;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{Notify, RwLock, watch};
use tokio::task::JoinHandle;

use crate::actions::{Action, shorten};
use crate::agent::{self, AbortOnDrop, Ctx, Event, Gate, TaskInput, screen_list};
use crate::bubbles::{self, Bubble};
use crate::calls::{self, Work};
use crate::clauses::{self, Clause, Done, Known, Looks, Target};
use crate::config::{Autonomy, Config};
use crate::crossing::{Crossing, Step};
use crate::desktop::Desktop;
use crate::echo::{Cleaner, Reference};
use crate::frames::FrameHub;
use crate::hearing::{self, Board, Card, CardKind, Meeting, Scribe, Who};
use crate::ipc::{ListenMode, Reply, Request, State};
use crate::live::{self, Clip, Live, Next, Said, Takes, after_done};
use crate::media;
use crate::mic::Microphone;
use crate::os::Quiet;
use crate::overlay::{Caption, Overlay, Scene};
use crate::pipe;
use crate::prepared::{self, Shelf};
use crate::prompt::SYSTEM;
use crate::providers::{Provider, http_client};
use crate::route::{self, Route, RouteState, Router};
use crate::sense::Senses;
use crate::stt::{self, Stt};
use crate::tray::{self, Activity, TrayCommand};
use crate::voice::{Input, Manner, Vad, VadEvent, rms};
use crate::wishes::{Control, Mode};

/// The longest request taken over the socket, and how long it may take to
/// arrive.
const REQUEST_ROOM: u64 = 4 << 20;
const REQUEST_WAIT: Duration = Duration::from_secs(10);
/// The vectors of `bubbles::ANCHORS`, and the model that made them.
type Anchors = (String, Arc<Vec<Vec<f32>>>);

/// How long the talk has to pause before the bubbles are chosen again.
const BUBBLE_PAUSE: Duration = Duration::from_millis(700);
/// How often, with Assist on, Gesit looks which window is in front: the
/// system sends no word of a change.
const FRONT_EVERY: Duration = Duration::from_secs(2);
/// Something said that is no longer than this may be one of the words that
/// were prepared for the window in front, which are done without asking
/// anybody. In milliseconds of voice.
const PREPARED_MS: u64 = 1800;

/// How long after the computer's sound stopped coming, or could not be had,
/// it is asked for again.
const REFERENCE_RETRY: Duration = Duration::from_secs(10);
/// Spoken requests that wait behind the running one. With one more the
/// oldest is dropped: it is the one most likely out of date.
const MOST_WAITING: usize = 3;

/// How long the call of an AI app waits for what runs before it.
const CALL_WAIT: Duration = Duration::from_secs(300);
/// How long until it looks again whether that is over, unless it is told.
const CALL_AGAIN: Duration = Duration::from_millis(500);

/// What became of something that was said, for the log. Never the words.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fate {
    Live,
    LiveOff,
    Sent,
    Waiting,
    Stopped,
    Answer,
    Written,
    NotCalled,
    Nothing,
    Echo,
    Short,
    Failed,
    /// Streaming: all of it was carried out while it was being said.
    Streamed,
}

/// The line for a stretch in which the speech model made out more live
/// commands than anybody can have said. `again`: it was asked a second time.
/// Never the words themselves.
fn doubted_line(heard: usize, voiced_ms: u64, again: bool, taken: usize) -> String {
    let again = if again {
        "asked again without the expected words, "
    } else {
        ""
    };
    format!(
        "{heard} words heard in {:.1} s: {again}taken as {taken}",
        voiced_ms as f64 / 1000.0
    )
}

/// What became of a stretch that was not to be believed, of which the
/// commands in `done` were carried out before.
fn thrown_away(done: &[String]) -> Fate {
    if done.is_empty() {
        Fate::Nothing
    } else {
        Fate::Live
    }
}

/// How a live command was found: by the embedder from its sound, or by the
/// speech engine from its words.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Road {
    Sound,
    Words,
    /// In streaming mode, by the embedder from the words of a stretch that
    /// was not a live command word for word.
    Streamed,
}

/// The line for live commands that were carried out, `ms` after what was
/// said went to be made out. Never the words.
fn acted_line(count: usize, road: Road, ms: u128) -> String {
    let road = match road {
        Road::Sound => "by sound",
        Road::Words => "by words",
        Road::Streamed => "by streamed words",
    };
    format!("{count} live command(s) {road}, {ms} ms after it was said")
}

/// Whether the embedder is sent the recording: never in streaming mode,
/// where every question it gets is words.
fn asks_by_sound(streaming: bool, hears: bool) -> bool {
    hears && !streaming
}

/// Whether, in streaming mode, the words of a stretch go to the embedder's
/// text side to be matched with the live commands: only when they were no
/// live command word for word (`exact`), there are commands to match, none
/// in the stretch was carried out yet (so nothing is done twice) and no
/// question waits for a yes or a no.
fn guess_wanted(
    streaming: bool,
    exact: bool,
    commands: bool,
    nothing_done: bool,
    asking: bool,
) -> bool {
    streaming && !exact && commands && nothing_done && !asking
}

/// How long after the voice of a stretch began something was done: the
/// stretch ended at the sample `end`, its voice began at `began`, and it went
/// to be made out `waited_ms` ago, at about the moment it ended.
fn since_voice_ms(end: u64, began: u64, waited_ms: u128) -> u128 {
    u128::from(end.saturating_sub(began)) * 1000 / u128::from(crate::voice::SAMPLE_RATE) + waited_ms
}

/// The line for a live command carried out by streaming. Never the words.
fn streamed_line(ms: u128) -> String {
    format!("streaming: a live command from the words, {ms} ms after the voice began")
}

/// The line for a clause Gesit carried out by itself in streaming mode
/// (`clauses.rs`): how long after the voice began, and after the end of the
/// look in which its last word was first heard. Never the words.
fn own_line(since_voice_ms: u128, since_word_ms: u128) -> String {
    format!(
        "streaming: an action from the words, {since_voice_ms} ms after the voice began, \
         {since_word_ms} ms after its last word was heard"
    )
}

/// A clause of what is being said that Gesit carries out by itself, in the
/// order it was said (`Daemon::act_own`).
struct OwnStep {
    target: Target,
    /// The clause's words, for the user's AI where the user has to be asked.
    words: String,
    /// Where the voice of the utterance began and the look ended that held
    /// the clause's last word, in samples, and when that look was cut.
    voice_began: u64,
    end: u64,
    cut_at: Instant,
}

/// Streaming: what a look is besides its stretch.
#[derive(Clone, Copy)]
struct LookOf {
    /// Its place among the looks made out at once.
    look: clauses::Look,
    /// It holds the utterance from its beginning.
    whole: bool,
    /// Where the utterance's voice began, in samples.
    voice_began: u64,
}

/// The names the embedder already matched or did not, so that the looks
/// that read the same clause again ask it once.
type Guessed = Arc<Mutex<std::collections::HashMap<String, Option<Target>>>>;

/// Whether a live command may be carried out from its sound alone, before
/// its words are made out. Not while a question waits, where a yes or a no
/// is in the words, nor while the computer is playing speech: the words of
/// a live command are held against what it played (`Daemon::made_out`), and
/// the sound cannot be.
fn sound_may_decide(asking: bool, computer_speaks: bool) -> bool {
    !asking && !computer_speaks
}

/// The line the log gets for everything that was said.
fn heard_line(ms: u64, fate: Fate) -> String {
    let fate = match fate {
        Fate::Live => "live command",
        Fate::LiveOff => "ended the live commands",
        Fate::Sent => "sent to the model",
        Fate::Waiting => "waiting behind the running request",
        Fate::Stopped => "stopped the running request",
        Fate::Answer => "answer to the question",
        Fate::Written => "written down as talk",
        Fate::NotCalled => "not addressed to Gesit",
        Fate::Nothing => "nothing recognised",
        Fate::Echo => "echo of the computer",
        Fate::Short => "too short",
        Fate::Failed => "speech to text failed",
        Fate::Streamed => "carried out while it was said",
    };
    format!("heard {:.1} s: {fate}", ms as f64 / 1000.0)
}

fn tell(ms: u64, fate: Fate) {
    log!("{}", heard_line(ms, fate));
}

/// What can make the words of something said matter before a router hears
/// the recording: Gesit's own checks come first, and nothing is decided from
/// the sound that one of them would have settled.
struct WordsFirst<'a> {
    /// Only what is said to Gesit by name is for it.
    call_word: &'a str,
    /// A question waits for a yes or a no.
    asking: bool,
    /// A request runs, which "stop" ends.
    occupied: bool,
    /// The microphone may be hearing the loudspeakers.
    hears_computer: bool,
}

impl WordsFirst<'_> {
    fn holds(&self) -> bool {
        !self.call_word.is_empty() || self.asking || self.occupied || self.hears_computer
    }
}

/// Whether this only asks to stop what is being done.
fn stops(text: &str) -> bool {
    const STOP: &[&str] = &[
        "stop",
        "cancel",
        "abort",
        "nevermind",
        "berhenti",
        "hentikan",
        "batal",
        "batalkan",
    ];
    const AFTER: &[&str] = &[
        "it", "that", "this", "now", "please", "stop", "itu", "dulu", "dong", "ya", "sekarang",
    ];
    let said = agent::normalize(text);
    let mut words = said.split(' ');
    said == "never mind"
        || (words.next().is_some_and(|word| STOP.contains(&word))
            && words.all(|word| AFTER.contains(&word)))
}

/// Puts a request behind those that wait. Returns one that had to make room.
fn keep_waiting<T>(waiting: &mut VecDeque<T>, request: T) -> Option<T> {
    waiting.push_back(request);
    (waiting.len() > MOST_WAITING)
        .then(|| waiting.pop_front())
        .flatten()
}

/// Hands what the computer plays to the echo canceller for as long as that
/// wants it. It is only listened to here, never turned into text. Where it
/// cannot be heard the microphone is used as it is, and nothing is said of
/// it but in the debug log: the user asked for nothing that is missing.
async fn follow_computer(reference: Reference) {
    loop {
        match Microphone::open(&Input::Computer) {
            Ok(mut sound) => loop {
                match sound.frame().await {
                    Ok(frame) if reference.played(frame) => {}
                    Ok(_) => return,
                    Err(e) => {
                        crate::debug!("the computer's sound is not followed: {e:#}");
                        break;
                    }
                }
            },
            Err(e) => crate::debug!("the computer's sound cannot be followed: {e:#}"),
        }
        tokio::time::sleep(REFERENCE_RETRY).await;
    }
}

/// What the speech detector reports, with what belongs to it.
struct Heard {
    event: VadEvent,
    /// With live commands on: what was said, with its place in time.
    clip: Option<Clip>,
    /// Streaming: the newest of speech that does not pause, to look at.
    look: Option<Clip>,
    length: Length,
}

/// How long an utterance was, and where it ended.
#[derive(Clone, Copy, Default)]
struct Length {
    /// From its first sound to its last.
    ms: u64,
    /// The voice alone, without the gaps.
    voiced_ms: u64,
    /// The place in time, as [`Clip::end`] counts it.
    end: u64,
    /// Where its voice began, counted the same way.
    began: u64,
}

impl Length {
    fn of(clip: &Clip) -> Self {
        Self {
            ms: clip.spoken_ms(),
            voiced_ms: clip.voiced_ms(),
            end: clip.end,
            began: clip.voiced.first().copied().unwrap_or(clip.end),
        }
    }
}

/// Something said to its end, whose words are still on the way.
struct Utterance {
    take: u64,
    length: Length,
    /// It was said while live commands were on: heard whole, it may be one
    /// after all. Those that were carried out already.
    live: Option<Vec<String>>,
    /// Streaming: the clauses Gesit carried out while it was said.
    streamed: Done,
}

/// A stretch that was looked through for live commands.
struct LookedThrough {
    length: Length,
    /// Those in it that were carried out before.
    done: Vec<String>,
    /// The user was still speaking.
    going: bool,
    started: Instant,
    /// What was made out, and how many commands it was the first time when it
    /// had to be asked for again ([`live::transcript`]).
    result: Result<(String, Option<usize>)>,
    /// Streaming mode: the command the embedder found in those words, when
    /// they were no live command word for word.
    guess: Option<(String, Action)>,
    /// Where its voice began, in samples.
    began: u64,
    /// Streaming: which look it was, and the clauses in its words that Gesit
    /// may carry out by itself.
    look: Option<LookOf>,
    clauses: Vec<Clause>,
    /// Its words were said to Gesit by name, or no name is needed.
    called: bool,
}

/// What the embedder made of the sound of a stretch tried at a pause, while
/// the speech engine makes out its words.
struct HeardBySound {
    length: Length,
    started: Instant,
    route: Route,
}

/// What was made of an utterance at a pause, to be told or done once it
/// turns out to have ended there.
enum Settled {
    Fate(Fate),
    /// It was done and told at the pause.
    Told,
    /// Among people: talk, and no request.
    Talk(String),
    /// The answer to the question of an AI app, if it ends there.
    Answer(String),
    /// A request that has to wait for the running one.
    Request(Wish),
    /// The router made it out to be this command: done once it is known that
    /// nothing follows it. The request is what it is if that does not work;
    /// none while only the recording was understood so far.
    Direct(String, Option<Wish>),
}

/// Something asked for by voice.
#[derive(Debug, Clone, PartialEq)]
struct Wish {
    text: String,
}

impl Wish {
    fn new(text: String) -> Self {
        Self { text }
    }

    fn is_empty(&self) -> bool {
        agent::normalize(&self.text).len() < 2
    }
}

/// What the router made of an utterance, and which one that was.
struct Routed {
    take: u64,
    /// None for a command that was made out of the recording, before the
    /// words were.
    text: Option<String>,
    route: Route,
}

/// Stops a call of an AI app that nobody waits for any more.
struct StopOnDrop {
    daemon: Arc<Daemon>,
    generation: u64,
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        let (daemon, generation) = (self.daemon.clone(), self.generation);
        tokio::spawn(async move { daemon.stop_generation(generation).await });
    }
}

struct Current {
    generation: u64,
    handle: JoinHandle<()>,
    gate: watch::Sender<Gate>,
}

/// What Gesit does with what it hears besides requests. It starts as the
/// config says and changes when the user asks, by voice or with a click.
struct Ears {
    /// Listen to what the computer plays, as the settings or the user say.
    computer: bool,
    /// Assist's record, while Assist is on. Assist always listens to the
    /// computer, where it can be heard, whatever `computer` says.
    meeting: Option<Meeting>,
    /// The computer could not be heard in this Assist: not tried again
    /// until the next.
    assist_failed: bool,
}

impl Ears {
    fn new(config: &crate::config::Hearing) -> Self {
        Self {
            computer: config.computer,
            meeting: None,
            assist_failed: false,
        }
    }

    /// Whether the computer is to be listened to now.
    fn wants_computer(&self) -> bool {
        self.computer
            || (self.meeting.is_some() && Microphone::HEARS_COMPUTER && !self.assist_failed)
    }
}

pub struct Daemon {
    ctx: Arc<Ctx>,
    http: reqwest::Client,
    tray: Mutex<Option<tray::Handle>>,
    current: Mutex<Option<Current>>,
    generation: AtomicU64,
    /// The microphone is open.
    listening: AtomicBool,
    /// The user wants voice input. Differs from `listening` while the
    /// screen is locked, when nothing is heard whatever was asked for.
    wants_listening: AtomicBool,
    /// The screen is locked: nothing is heard and nothing is done.
    locked: AtomicBool,
    /// The user has been told once that Gesit is up.
    greeted: AtomicBool,
    listener: Mutex<Option<JoinHandle<()>>>,
    /// Serialises attempts to open the screen session.
    connecting: tokio::sync::Mutex<()>,
    /// The bar at the edge of the screen; notifications stand in where it
    /// is off or cannot be drawn.
    overlay: Overlay,
    /// The user is in the middle of saying something.
    speaking: AtomicBool,
    /// The risky action that waits for an answer, in words.
    question: Mutex<String>,
    /// Why Gesit is not listening although it was asked to.
    trouble: Mutex<String>,
    /// Start again with the config as it is now, once this run has ended.
    restart: AtomicBool,
    quit: Notify,
    ears: Mutex<Ears>,
    /// The task that listens to what the computer plays.
    computer: Mutex<Option<JoinHandle<()>>>,
    /// The computer is playing speech right now, and how many pieces of
    /// it are still being turned into text.
    computer_sounding: AtomicBool,
    computer_busy: AtomicU64,
    /// The speech engine, shared by the microphone and the computer's
    /// sound. It is let go when neither is listened to.
    engine: tokio::sync::Mutex<Weak<Stt>>,
    /// The speech engine is being downloaded: the bytes so far and all.
    fetching: Mutex<Option<(u64, u64)>>,
    /// The user's AI at work on the bubbles of Assist and on the notes;
    /// made when first needed.
    scribe: Mutex<Option<Arc<Scribe>>>,
    /// What the panel shows: the mode, the talk, the help on offer.
    board: Mutex<Board>,
    /// The panel's window, which is a process of its own.
    panel: Mutex<Option<std::process::Child>>,
    /// The user's AI at work on code, with the screen, in a session of its
    /// own. Made when first needed.
    coach: Mutex<Option<Arc<Scribe>>>,
    /// Counts what is heard among people and the windows that came to the
    /// front, so that bubbles chosen for an older moment give way.
    heard_seq: AtomicU64,
    /// How many pieces of help are being worded.
    helping: AtomicU64,
    /// The vectors of `bubbles::ANCHORS`, and the model that made them.
    anchors: Arc<Mutex<Option<Anchors>>>,
    /// Those vectors are being made.
    making_anchors: Arc<AtomicBool>,
    /// The window in front as last seen with Assist on: its application
    /// and title.
    front: Mutex<(String, String)>,
    /// What the user said it is about, with what the file or the folder they
    /// named has to say. For the models that help, and nobody else.
    about: Mutex<String>,
    /// The last help failed: said once in the log, not for every line.
    help_failed: AtomicBool,
    /// What was asked for by voice while a request was running, oldest
    /// first. Each runs when the one before it has ended.
    waiting: Mutex<VecDeque<Wish>>,
    /// Held while a request starts, or while it is decided whether a spoken
    /// one runs or waits.
    turn: tokio::sync::Mutex<()>,
    /// A request has ended: the next one may start.
    next: Notify,
    /// What decides about something said before the model is asked. None
    /// while it is off, or not ready yet.
    router: Mutex<Option<Arc<dyn Router>>>,
    /// It was started, or is being started.
    router_started: AtomicBool,
    /// Held by the call of an AI app that is being carried out; others wait
    /// in line. It keeps the frame the last one ended with.
    calls: Arc<tokio::sync::Mutex<Option<Arc<crate::frames::Frame>>>>,
    /// Nothing runs any more: a call that waits for that may go on.
    freed: Notify,
    /// Counts how often the user stopped everything.
    stops: watch::Sender<u64>,
}

/// What a finished spoken request leaves on screen: title, body, and
/// whether it should go away by itself. The user sees what was heard, which
/// is the only way to tell a misheard request from a misunderstood one.
pub fn spoken_outcome(heard: &str, result: &str) -> (&'static str, String, bool) {
    let heard = shorten(heard, 200);
    if result.trim().is_empty() {
        (
            "Gesit heard",
            format!("\u{201c}{heard}\u{201d}\nIt did not take that as a request."),
            true,
        )
    } else {
        (
            "Gesit is done",
            format!("{result}\nHeard: \u{201c}{heard}\u{201d}"),
            false,
        )
    }
}

/// Shows a desktop notification. Failing to is never an error.
pub fn notify(title: &str, body: &str) {
    send_notification(title, body, false);
}

/// A notification that is not kept in the notification list.
fn notify_briefly(title: &str, body: &str) {
    send_notification(title, body, true);
}

fn send_notification(title: &str, body: &str, transient: bool) {
    // A test must not write on the desktop of who runs it.
    if cfg!(test) {
        return;
    }
    crate::os::notify(title, body, transient);
}

pub async fn run() -> Result<()> {
    let config = Config::load()?;
    let mut listener = pipe::Listener::bind().await?;
    for file in [
        crate::config::config_path(),
        crate::config::env_path(),
        crate::memory::path(),
    ] {
        crate::private::close(&file);
    }

    let debug = config.debug || std::env::var_os("GESIT_DEBUG").is_some();
    crate::logging::set_debug(debug);
    if debug {
        log!("debug logging is on: what is heard and done is written here");
    }
    let http = http_client()?;
    let provider = Provider::new(config.active_provider(), http.clone())?;
    log!("provider: {}", provider.label());
    let auto = config.agent.autonomy == Autonomy::Auto;
    let hub = FrameHub::new();
    // Answers clicked on the bar's own buttons.
    let (bar_tx, mut bar_rx) = unbounded_channel();
    let overlay = if config.app.overlay {
        let (edge, theme, hub) = (config.app.overlay_position, config.app.theme, hub.clone());
        // Opening the window talks to the display: not on the async threads.
        let clicked = bar_tx.clone();
        tokio::task::spawn_blocking(move || {
            Overlay::start(edge, theme, hub, move |yes| {
                let _ = clicked.send(yes);
            })
        })
        .await
        .unwrap_or_else(|_| Overlay::off())
    } else {
        Overlay::off()
    };
    let (control_tx, mut control_rx) = unbounded_channel();
    let ctx = Arc::new(Ctx {
        config,
        provider,
        hub,
        desktop: RwLock::new(None),
        auto_approve: AtomicBool::new(auto),
        pending_confirm: Mutex::new(None),
        pending_answer: Mutex::new(None),
        caller: Default::default(),
        #[cfg(test)]
        pretend: Default::default(),
        task_seq: AtomicU64::new(0),
        recent: Mutex::new(VecDeque::new()),
        world: crate::context::World::Real,
        reload: AtomicBool::new(false),
        controls: control_tx,
        heard: Mutex::new(hearing::Transcript::default()),
        in_meeting: AtomicBool::new(false),
        live: Default::default(),
        shelf: Mutex::new(Shelf::open(
            crate::config::state_dir().join("live-commands.json"),
        )),
        live_ended: Default::default(),
        pad: Default::default(),
        watch: Default::default(),
        desk: Default::default(),
        trail: Default::default(),
    });
    let daemon = Arc::new(Daemon::new(ctx.clone(), http, overlay));
    {
        let daemon = daemon.clone();
        tokio::spawn(async move {
            loop {
                daemon.next.notified().await;
                daemon.start_waiting().await;
            }
        });
    }
    {
        // Live commands that end because nobody uses them any more must not
        // leave a key down.
        let ctx = ctx.clone();
        tokio::spawn(async move {
            loop {
                ctx.live_over().await;
                ctx.let_go().await;
            }
        });
    }

    let (tray_tx, mut tray_rx) = unbounded_channel();
    daemon.start_tray(tray_tx).await;

    {
        let ctx = ctx.clone();
        tokio::spawn(async move { ctx.provider.prewarm(SYSTEM).await });
    }
    tell_of_retired_engine(&daemon.ctx.config.voice);

    tell_of_cloud_ended(&daemon.ctx.config);
    {
        let ctx = ctx.clone();
        tokio::spawn(async move { ctx.ground(crate::agent::Grounding::IfMissing).await });
    }
    tokio::spawn(daemon.clone().keep_memory());
    // A speech server left by the Gesit before this one is used again when
    // this one listens with the same engine, and stopped now when not.
    {
        let voice = &daemon.ctx.config.voice;
        if !(voice.listen_on_start && Stt::lasts(voice)) && crate::sidecar::reap() {
            log!("stopped a speech server that was left running");
        }
    }
    // The embedder's server is never left for the next Gesit, so one that
    // runs now is of a Gesit that was killed.
    if crate::embed::reap() {
        log!("stopped an embedder's server that was left running");
    }
    daemon
        .wants_listening
        .store(daemon.ctx.config.voice.listen_on_start, Ordering::Relaxed);
    let mut lock = crate::session::watch_lock().await;
    let mut lock_known = true;
    daemon.on_lock(*lock.borrow_and_update()).await;

    let terminate = terminated();
    tokio::pin!(terminate);
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                if let Ok(stream) = accepted {
                    let daemon = daemon.clone();
                    tokio::spawn(async move { daemon.serve(stream).await });
                }
            }
            Some(command) = tray_rx.recv() => daemon.on_tray(command).await,
            // Asked for by voice: the request's own answer says so.
            Some(control) = control_rx.recv() => {
                if let Err(e) = daemon.on_control(control, false).await {
                    log!("{e:#}");
                }
            }
            Some(yes) = bar_rx.recv() => {
                if !daemon.answer(yes) {
                    // The question was gone already: so is its bar.
                    daemon.rest_bar();
                }
                daemon.refresh_tray().await;
            }
            changed = lock.changed(), if lock_known => match changed {
                Ok(()) => daemon.on_lock(*lock.borrow_and_update()).await,
                Err(_) => lock_known = false,
            },
            _ = daemon.quit.notified() => break,
            _ = tokio::signal::ctrl_c() => break,
            _ = &mut terminate => break,
        }
    }

    // Starting over: the speech server stays, loaded, for the next process.
    // Closing: it goes with Gesit.
    let restarting = daemon.restart.load(Ordering::Relaxed);
    if restarting && let Some(stt) = daemon.engine.lock().await.upgrade() {
        stt.leave();
    }
    daemon.stop_all().await;
    daemon.overlay.hide();
    daemon.open_microphone(false, false).await.ok();
    daemon.stop_hearing();
    daemon.close_panel();
    // A meeting that Gesit is stopped in keeps its transcript, and says why
    // it has no notes.
    if let Some(meeting) = daemon.ears.lock().unwrap().meeting.take() {
        if meeting.is_empty() {
            let _ = std::fs::remove_file(&meeting.file);
        } else {
            let _ = meeting.finish("_Gesit was stopped before the notes were written._");
        }
    }
    if let Some(desktop) = ctx.desktop.read().await.clone() {
        desktop.close().await;
    }
    ctx.pad.unplug();
    daemon.router.lock().unwrap().take();
    // Also when something still holds it, or it was only starting.
    crate::embed::reap();
    // Gone before a new process is started, which wants the same address.
    drop(listener);
    if !restarting {
        // Whatever still holds the engine ends with the process, too late
        // to stop its server; and one this Gesit never used goes as well.
        crate::sidecar::reap();
    }
    if restarting {
        // The config changed. A new process reads it from the top, which
        // is simpler and surer than rebuilding every part in place; the
        // screen permission is remembered, so nothing is asked again.
        log!("starting again with the new settings");
        std::process::Command::new(crate::os::own_program()?)
            .arg("daemon")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .quiet()
            .spawn()
            .inspect_err(|_| {
                crate::sidecar::reap();
            })
            .context("could not start Gesit again")?;
    }
    Ok(())
}

/// Resolves when the system asks Gesit to end: the signal a logout or
/// `kill` sends on Linux and macOS. Windows has none; there it ends with
/// the session.
async fn terminated() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            terminate.recv().await;
            return;
        }
    }
    std::future::pending::<()>().await;
}

impl Daemon {
    fn new(ctx: Arc<Ctx>, http: reqwest::Client, overlay: Overlay) -> Self {
        let ears = Ears::new(&ctx.config.hearing);
        let board = Board {
            on_top: true,
            ..Board::default()
        };
        Self {
            ctx,
            http,
            tray: Mutex::new(None),
            current: Mutex::new(None),
            generation: AtomicU64::new(0),
            listening: AtomicBool::new(false),
            wants_listening: AtomicBool::new(false),
            locked: AtomicBool::new(false),
            greeted: AtomicBool::new(false),
            listener: Mutex::new(None),
            connecting: tokio::sync::Mutex::new(()),
            overlay,
            speaking: AtomicBool::new(false),
            question: Mutex::new(String::new()),
            trouble: Mutex::new(String::new()),
            restart: AtomicBool::new(false),
            quit: Notify::new(),
            ears: Mutex::new(ears),
            computer: Mutex::new(None),
            computer_sounding: AtomicBool::new(false),
            computer_busy: AtomicU64::new(0),
            engine: tokio::sync::Mutex::new(Weak::new()),
            fetching: Mutex::new(None),
            scribe: Mutex::new(None),
            board: Mutex::new(board),
            panel: Mutex::new(None),
            coach: Mutex::new(None),
            heard_seq: AtomicU64::new(0),
            helping: AtomicU64::new(0),
            anchors: Arc::default(),
            making_anchors: Arc::default(),
            front: Mutex::new(Default::default()),
            about: Mutex::new(String::new()),

            help_failed: AtomicBool::new(false),
            waiting: Mutex::new(VecDeque::new()),
            turn: tokio::sync::Mutex::new(()),
            next: Notify::new(),
            router: Mutex::new(None),
            router_started: AtomicBool::new(false),
            calls: Default::default(),
            freed: Notify::new(),
            stops: watch::channel(0).0,
        }
    }

    // --- Tray ---------------------------------------------------------------

    async fn start_tray(&self, commands: UnboundedSender<TrayCommand>) {
        let shown = tray::Shown {
            activity: Activity::Idle,
            listening: false,
            auto_approve: self.ctx.auto_approve.load(Ordering::Relaxed),
            screen_shared: false,
            mode: Mode::Assistant,
        };
        let handle = tray::start(shown, self.ctx.provider.label(), commands).await;
        *self.tray.lock().unwrap() = handle;
    }

    fn activity(&self) -> Activity {
        if self.ctx.is_waiting() {
            Activity::Asking
        } else if self.current.lock().unwrap().is_some() {
            Activity::Working
        } else if self.listening.load(Ordering::Relaxed) {
            Activity::Listening
        } else {
            Activity::Idle
        }
    }

    /// Makes the tray icon and menu show the current state.
    async fn refresh_tray(&self) {
        let Some(handle) = self.tray.lock().unwrap().clone() else {
            return;
        };
        let shown = tray::Shown {
            mode: self.mode(),
            activity: self.activity(),
            listening: self.listening.load(Ordering::Relaxed),
            auto_approve: self.ctx.auto_approve.load(Ordering::Relaxed),
            screen_shared: matches!(&*self.ctx.desktop.read().await, Some(d) if d.is_alive()),
        };
        handle.show(shown).await;
    }

    async fn on_tray(self: &Arc<Self>, command: TrayCommand) {
        match command {
            TrayCommand::ToggleListen => {
                let on = !self.listening.load(Ordering::Relaxed);
                if let Err(e) = self.set_listening(on, false).await {
                    self.cannot_listen(&e);
                }
            }
            TrayCommand::Stop => {
                self.ctx.set_live(None);
                self.stop_all().await;
                self.overlay.hide();
            }
            TrayCommand::SetAutoApprove(on) => self.ctx.auto_approve.store(on, Ordering::Relaxed),
            TrayCommand::Approve(yes) => {
                self.answer(yes);
            }
            TrayCommand::Mode(mode) => self.clicked(Control::Mode(mode)).await,
            TrayCommand::Panel => self.open_panel(),
            TrayCommand::Settings => open_settings(),
            TrayCommand::Quit => self.quit.notify_one(),
        }
        self.refresh_tray().await;
    }

    // --- Hearing ------------------------------------------------------------

    /// A control that was clicked: what it did, or why it could not, is
    /// said on the bar.
    async fn clicked(self: &Arc<Self>, control: Control) {
        if let Err(e) = self.on_control(control, true).await {
            let text = format!("{e:#}");
            log!("{text}");
            if !self.overlay.say(Scene::Error, Caption::new(text.as_str())) {
                notify("Gesit", &text);
            }
        }
    }

    /// Changes what Gesit does with what it hears, at once. `announce`
    /// says so on the bar: for a click, which has no answer of its own.
    /// Returns what was done, in words.
    async fn on_control(self: &Arc<Self>, control: Control, announce: bool) -> Result<String> {
        let said = match control {
            Control::HearComputer(on) => {
                self.ears.lock().unwrap().computer = on;
                if on {
                    "Listening to what the computer plays."
                } else {
                    "No longer listening to what the computer plays."
                }
                .to_string()
            }
            // As it was asked for while a meeting was a mode of its own.
            Control::Meeting(true) => self.set_mode(Mode::Assist)?,
            Control::Meeting(false) if self.mode() == Mode::Assist => {
                self.set_mode(Mode::Assistant)?
            }
            Control::Meeting(false) => "Assist is not on.".to_string(),
            Control::Mode(mode) => self.set_mode(mode)?,
            Control::Context { about, path } => self.set_context(about, path).await?,
            Control::PanelOnTop(on) => {
                let mut board = self.board.lock().unwrap();
                board.on_top = on;
                board.touch();
                if on {
                    "The panel stays above the other windows."
                } else {
                    "The panel is a window like any other."
                }
                .to_string()
            }
        };
        self.sync_ears();
        if announce && !self.overlay.say(Scene::Hint, Caption::new(said.as_str())) {
            notify_briefly("Gesit", &said);
        }
        self.refresh_tray().await;
        Ok(said)
    }

    /// Starts or stops listening to the computer, as was asked for and as
    /// the screen lock allows.
    fn sync_ears(self: &Arc<Self>) {
        let wanted =
            self.ears.lock().unwrap().wants_computer() && !self.locked.load(Ordering::Relaxed);
        let mut task = self.computer.lock().unwrap();
        let running = task.as_ref().is_some_and(|task| !task.is_finished());
        if wanted == running {
            return;
        }
        if let Some(task) = task.take() {
            task.abort();
        }
        self.computer_sounding.store(false, Ordering::Relaxed);
        self.computer_busy.store(0, Ordering::Relaxed);
        if wanted {
            let daemon = self.clone();
            *task = Some(tokio::spawn(async move {
                if let Err(e) = daemon.clone().hear_computer().await {
                    daemon.cannot_hear(&e);
                }
                daemon.computer_sounding.store(false, Ordering::Relaxed);
                daemon.computer_busy.store(0, Ordering::Relaxed);
            }));
        }
    }

    fn stop_hearing(&self) {
        if let Some(task) = self.computer.lock().unwrap().take() {
            task.abort();
        }
        self.computer_sounding.store(false, Ordering::Relaxed);
        self.computer_busy.store(0, Ordering::Relaxed);
    }

    fn hears_computer(&self) -> bool {
        matches!(&*self.computer.lock().unwrap(), Some(task) if !task.is_finished())
    }

    /// Says why the computer cannot be heard, and stops trying.
    fn cannot_hear(&self, error: &anyhow::Error) {
        let text = format!("{error:#}");
        log!("not hearing the computer: {text}");
        {
            let mut ears = self.ears.lock().unwrap();
            ears.computer = false;
            ears.assist_failed = ears.meeting.is_some();
        }
        if !self.overlay.say(
            Scene::Error,
            Caption::new(format!("Gesit cannot hear the computer: {text}")),
        ) {
            notify("Gesit cannot hear the computer", &text);
        }
    }

    /// The speech engine, started if nothing is using it yet.
    async fn engine(&self) -> Result<Arc<Stt>> {
        let mut held = self.engine.lock().await;
        if let Some(stt) = held.upgrade() {
            return Ok(stt);
        }
        // The first time, the engine Gesit starts with has to be fetched.
        let opened = Stt::open(&self.ctx.config.voice, &self.http, true, |done, total| {
            if done == 0 {
                notify(
                    "Gesit is getting its speech model",
                    &format!(
                        "A one-time download ({} MB). It starts listening when that is done.",
                        total / 1_000_000
                    ),
                );
            }
            *self.fetching.lock().unwrap() = Some((done, total));
        })
        .await;
        *self.fetching.lock().unwrap() = None;
        let stt = opened?;
        let stt = Arc::new(stt);
        *held = Arc::downgrade(&stt);
        Ok(stt)
    }

    fn scribe(&self) -> Result<Arc<Scribe>> {
        let mut held = self.scribe.lock().unwrap();
        if let Some(scribe) = &*held {
            return Ok(scribe.clone());
        }
        // The one provider does everything, in a session of its own.
        let provider = Provider::new(self.ctx.config.active_provider(), self.http.clone())?;
        let scribe = Arc::new(Scribe::new(provider));
        *held = Some(scribe.clone());
        Ok(scribe)
    }

    /// The model that helps with code.
    fn coach(&self) -> Result<Arc<Scribe>> {
        let mut held = self.coach.lock().unwrap();
        if let Some(coach) = &*held {
            return Ok(coach.clone());
        }
        let provider = Provider::new(self.ctx.config.active_provider(), self.http.clone())?;
        let coach = Arc::new(Scribe::new(provider));
        *held = Some(coach.clone());
        Ok(coach)
    }

    /// Turns what the computer plays into lines of text, a piece at a time.
    async fn hear_computer(self: Arc<Self>) -> Result<()> {
        let voice = self.ctx.config.voice.clone();
        Stt::check(&voice)?;
        Microphone::check()?;
        let stt = self.engine().await?;
        let mut sound = Microphone::open(&Input::Computer)?;
        log!(
            "hearing what the computer plays; speech to text: {}",
            stt.label()
        );

        let (pieces_tx, mut pieces) = unbounded_channel::<Result<Vec<i16>>>();
        let mut vad = Vad::captions(&voice);
        let daemon = self.clone();
        let reader = tokio::spawn(async move {
            loop {
                match sound.frame().await {
                    Ok(frame) => {
                        let event = vad.feed(&frame);
                        daemon
                            .computer_sounding
                            .store(vad.in_speech(), Ordering::Relaxed);
                        if let Some(VadEvent::Ended { audio, .. }) = event {
                            daemon.computer_busy.fetch_add(1, Ordering::Relaxed);
                            if pieces_tx.send(Ok(audio)).is_err() {
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        let _ = pieces_tx.send(Err(e));
                        break;
                    }
                }
            }
        });
        let _reader = AbortOnDrop(reader);

        while let Some(piece) = pieces.recv().await {
            let mut audio = piece?;
            // Fallen behind the talk: a caption is for what is said now,
            // so the oldest pieces give way.
            while pieces.len() > 1 {
                let Ok(next) = pieces.try_recv() else { break };
                self.computer_busy.fetch_sub(1, Ordering::Relaxed);
                audio = next?;
            }
            // A live command must not wait behind a video: what the
            // computer plays is left out while live commands are on.
            if self.ctx.live().is_some() {
                self.computer_busy.fetch_sub(1, Ordering::Relaxed);
                continue;
            }
            let started = Instant::now();
            let result = stt.transcribe(&voice, audio, None).await;
            self.computer_busy.fetch_sub(1, Ordering::Relaxed);
            match result {
                Ok(text) => {
                    crate::debug!(
                        "the computer said ({} ms): {text}",
                        started.elapsed().as_millis()
                    );
                    if agent::normalize(&text).len() >= 2 {
                        self.on_heard(Who::Computer, &text);
                    }
                }
                Err(e) => log!("speech to text failed on the computer's sound: {e:#}"),
            }
        }
        bail!("the computer's sound stopped coming")
    }

    /// Keeps a line that was heard and was not a request: in the record a
    /// later request can ask about, and with Assist on in its file and the
    /// panel, where the bubbles follow it.
    fn on_heard(self: &Arc<Self>, who: Who, text: &str) {
        if let Some(meeting) = &mut self.ears.lock().unwrap().meeting {
            meeting.heard(who, text);
        }
        self.ctx.heard.lock().unwrap().push(who, text);
        if self.mode() == Mode::Assist {
            self.board.lock().unwrap().heard(who == Who::Mic, text);
            self.choose_bubbles();
        }
    }

    /// Whether what the microphone heard is the computer's own sound out
    /// of the loudspeakers. The computer's line may still be on its way
    /// through speech to text, so it is waited for a moment.
    async fn is_echo(&self, text: &str) -> bool {
        let until = Instant::now() + Duration::from_millis(1500);
        loop {
            if self.ctx.heard.lock().unwrap().is_echo(text) {
                return true;
            }
            let coming = self.computer_sounding.load(Ordering::Relaxed)
                || self.computer_busy.load(Ordering::Relaxed) > 0;
            if !coming || Instant::now() >= until {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// The word a request starts with: the wake word, and in a meeting,
    /// where most of what is said is not for Gesit, its name when there is
    /// no wake word.
    fn call_word(&self) -> String {
        let config = &self.ctx.config;
        let wake = config.voice.wake_word.trim();
        if wake.is_empty() && self.ctx.in_meeting.load(Ordering::Relaxed) {
            config.app.name.trim().to_string()
        } else {
            wake.to_string()
        }
    }

    /// Takes in what the user wants help with: their own words, and a file or
    /// a folder to read. It holds until it is changed or Gesit ends, and it is
    /// only ever set by the user, never by a model.
    async fn set_context(&self, about: String, path: String) -> Result<String> {
        let (about, path) = (about.trim().to_string(), path.trim().to_string());
        let mut whole = shorten(&about, hearing::QUICK_ABOUT);
        let mut shown = path.clone();
        if !path.is_empty() {
            let home = self.ctx.world.home();
            let read = tokio::task::spawn_blocking(move || {
                let file = crate::context::whole_path(&home, &path);
                crate::context::about(&home, &file, hearing::CODE_ABOUT)
                    .map(|text| (crate::context::short_path(&home, &file), text))
            });
            let text;
            (shown, text) = read.await??;
            whole = format!("{whole}\n\n{text}").trim().to_string();
        }
        *self.about.lock().unwrap() = whole.clone();
        {
            let mut board = self.board.lock().unwrap();
            (board.about, board.path) = (about, shown.clone());
            board.touch();
        }
        if self.mode() == Mode::Assist {
            self.tell_helpers(&whole).await;
        }
        Ok(match (whole.is_empty(), shown.is_empty()) {
            (true, _) => "Nothing is set to go by.".into(),
            (_, true) => "I go by that now.".into(),
            _ => format!("I read {shown} and go by it now."),
        })
    }

    /// Gives the models that help what the user said it is about.
    async fn tell_helpers(&self, about: &str) {
        if let Ok(scribe) = self.scribe() {
            scribe.is_about(&shorten(about, hearing::QUICK_ABOUT)).await;
        }
        if let Ok(coach) = self.coach() {
            coach.is_about(&shorten(about, hearing::CODE_ABOUT)).await;
        }
    }

    /// Assist: the conversation. Everything said, by the user and by the
    /// computer, is shown in the panel and written down as it is said; the
    /// panel offers bubbles of help that fit the talk, worded only when one is
    /// clicked; and Gesit acts only when called.
    fn start_assist(self: &Arc<Self>) -> Result<String> {
        let file = {
            let mut ears = self.ears.lock().unwrap();
            let dir = self.ctx.world.home().join("Documents").join("Gesit");
            let meeting = Meeting::start(&dir, &crate::context::stamp())?;
            let file = meeting.file.display().to_string();
            // The others are heard through the computer's sound, which
            // Assist always listens to, where it can be heard at all.
            ears.meeting = Some(meeting);
            ears.assist_failed = false;
            file
        };
        log!("assist is on");
        self.among_people(Mode::Assist, file);
        self.sync_ears();
        *self.front.lock().unwrap() = Default::default();
        // The session that words help is started now, so the first click
        // does not wait for it. The one for code is started when there is
        // code to write.
        let daemon = self.clone();
        tokio::spawn(async move {
            let about = daemon.about.lock().unwrap().clone();
            daemon.tell_helpers(&about).await;
            if let Ok(scribe) = daemon.scribe() {
                scribe.warm().await;
            }
            daemon.ensure_desktop().await;
        });
        tokio::spawn(self.clone().follow_front());
        let call = self.call_word();
        Ok(format!(
            "Assist is on: I listen to the talk and the computer's sound, show it in the panel and offer help to click. Say \"{call}\" first to ask me to do something."
        ))
    }

    /// What a mode among people starts with: talk is no longer a request, and
    /// the panel starts empty.
    fn among_people(&self, mode: Mode, file: String) {
        if self.ctx.set_live(None) {
            self.ctx.live_ended.notify_one();
        }
        self.ctx.heard.lock().unwrap().clear();
        self.ctx.in_meeting.store(true, Ordering::Relaxed);
        self.heard_seq.fetch_add(1, Ordering::Relaxed);
        self.help_failed.store(false, Ordering::Relaxed);
        let call = self.call_word();
        let mut board = self.board.lock().unwrap();
        board.mode = mode;
        board.lines.clear();
        board.bubbles.clear();
        board.card = None;
        board.busy = false;
        board.working_on = None;
        board.trouble.clear();
        board.call = call;
        board.file = file;
        board.touch();
    }

    fn mode(&self) -> Mode {
        self.board.lock().unwrap().mode
    }

    /// Changes what Gesit is there for. Returns what was done, in words.
    fn set_mode(self: &Arc<Self>, mode: Mode) -> Result<String> {
        let old = self.mode();
        if old == mode {
            if mode.among_people() {
                self.open_panel();
            }
            return Ok(match mode {
                Mode::Assist => "Assist is already on.".into(),
                Mode::Assistant => "What you say is a request already.".into(),
            });
        }
        let left = match old {
            Mode::Assist => self.end_assist(),
            Mode::Assistant => String::new(),
        };
        {
            let mut board = self.board.lock().unwrap();
            board.mode = Mode::Assistant;
            board.lines.clear();
            board.bubbles.clear();
            board.card = None;
            board.busy = false;
            board.working_on = None;
            board.trouble.clear();
            board.file.clear();
            board.touch();
        }
        let said = match mode {
            Mode::Assist => self.start_assist()?,
            Mode::Assistant => {
                return Ok(format!("{left} What you say is a request again."));
            }
        };
        self.open_panel();
        Ok(if left.is_empty() {
            said
        } else {
            format!("{left} {said}")
        })
    }

    // --- The panel and its help ---------------------------------------------

    /// Opens the panel, or brings it to the front when it is open.
    fn open_panel(&self) {
        if cfg!(test) {
            return;
        }
        let mut panel = self.panel.lock().unwrap();
        if let Some(child) = &mut *panel
            && matches!(child.try_wait(), Ok(None))
        {
            let mut board = self.board.lock().unwrap();
            board.raise += 1;
            board.touch();
            return;
        }
        let Ok(exe) = crate::os::own_program() else {
            return;
        };
        let mut command = std::process::Command::new(exe);
        command
            .arg("panel-window")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .quiet();
        // Always on top: through XWayland, where the desktop honours it.
        if !crate::os::stay_on_top(&mut command) {
            log!(
                "the panel opens as a Wayland window: with no X11 display (DISPLAY) it cannot be kept above the others"
            );
        }
        match command.spawn() {
            Ok(child) => *panel = Some(child),
            Err(e) => log!("could not open the panel: {e}"),
        }
    }

    fn close_panel(&self) {
        if let Some(mut child) = self.panel.lock().unwrap().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Marks help as being worded, or as done, for the panel.
    fn busy(&self, starting: bool, on: Option<Bubble>) {
        let now = if starting {
            self.helping.fetch_add(1, Ordering::Relaxed) + 1
        } else {
            self.helping.fetch_sub(1, Ordering::Relaxed) - 1
        };
        let mut board = self.board.lock().unwrap();
        board.busy = now > 0;
        if starting {
            board.working_on = on;
            board.trouble.clear();
        } else if now == 0 {
            board.working_on = None;
        }
        board.touch();
    }

    /// Puts help on the panel, or says why there is none. `nothing` is
    /// what to say when the model found nothing to help with and the user
    /// had asked.
    fn helped(&self, result: Result<Option<Card>>, nothing: &str) {
        let mut board = self.board.lock().unwrap();
        match result {
            Ok(Some(card)) => {
                self.help_failed.store(false, Ordering::Relaxed);
                board.show(card);
            }
            Ok(None) => {
                self.help_failed.store(false, Ordering::Relaxed);
                board.trouble = nothing.to_string();
            }
            Err(e) => {
                // Once per run of failures: never the words it was about.
                if !self.help_failed.swap(true, Ordering::Relaxed) {
                    log!("help could not be worded: {e:#}");
                }
                board.trouble = format!("That did not work: {e:#}");
            }
        }
        board.busy = self.helping.load(Ordering::Relaxed) > 0;
        board.touch();
    }

    /// Waits until the others have stopped talking. False when something
    /// newer was heard meanwhile, which then has its own help coming.
    async fn talk_paused(&self, seq: u64, pause: Duration) -> bool {
        tokio::time::sleep(pause).await;
        let until = Instant::now() + Duration::from_secs(8);
        loop {
            if self.heard_seq.load(Ordering::Relaxed) != seq {
                return false;
            }
            let coming = self.computer_sounding.load(Ordering::Relaxed)
                || self.computer_busy.load(Ordering::Relaxed) > 0;
            if !coming || Instant::now() >= until {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    }

    /// Chooses the bubbles again once the talk pauses: a newer line, or
    /// another window in front, makes this one give way. Never calls a model.
    fn choose_bubbles(self: &Arc<Self>) {
        let seq = self.heard_seq.fetch_add(1, Ordering::Relaxed) + 1;
        let daemon = self.clone();
        tokio::spawn(async move {
            if !daemon.talk_paused(seq, BUBBLE_PAUSE).await {
                return;
            }
            let talk = daemon.ctx.heard.lock().unwrap().talk(hearing::TALK_ROOM);
            let (app, title) = daemon.front.lock().unwrap().clone();
            let near = daemon.near(&bubbles::context(&talk, &app, &title)).await;
            let kinds = bubbles::kinds(near.as_ref(), &talk, &app, &title);
            let offered = bubbles::bubbles(&kinds);
            if daemon.mode() != Mode::Assist || daemon.heard_seq.load(Ordering::Relaxed) != seq {
                return;
            }
            daemon.board.lock().unwrap().offer(offered);
        });
    }

    /// How near the context is to each kind of help, by the embedder's text
    /// side, where its server runs and answers within `bubbles::PATIENCE`.
    /// The anchors' vectors are made once per model, in the background, so
    /// that a slow first time is not asked for again and again.
    async fn near(&self, context: &str) -> Option<bubbles::Near> {
        use crate::memory::vectors;
        if context.trim().is_empty() {
            return None;
        }
        let (model, mut said) =
            vectors::embed(&[context.to_string()], true, bubbles::PATIENCE).await?;
        let said = said.pop()?;
        let made = self
            .anchors
            .lock()
            .unwrap()
            .clone()
            .filter(|(of, _)| *of == model);
        let Some((_, anchors)) = made else {
            if !self.making_anchors.swap(true, Ordering::Relaxed) {
                let (slot, making) = (self.anchors.clone(), self.making_anchors.clone());
                tokio::spawn(async move {
                    let sentences = bubbles::anchor_sentences();
                    if let Some((of, vectors)) =
                        vectors::embed(&sentences, false, vectors::ROWS_WAIT).await
                    {
                        *slot.lock().unwrap() = Some((of, Arc::new(vectors)));
                    }
                    making.store(false, Ordering::Relaxed);
                });
            }
            return None;
        };
        bubbles::Near::of(&model, &anchors, &said)
    }

    /// Looks which window is in front while Assist is on, and chooses the
    /// bubbles again when another came: a code editor, a call.
    async fn follow_front(self: Arc<Self>) {
        loop {
            tokio::time::sleep(FRONT_EVERY).await;
            if self.mode() != Mode::Assist {
                return;
            }
            let Some(front) = self.ctx.world.front().await else {
                continue;
            };
            let now = (front.app, front.title);
            let changed = {
                let mut seen = self.front.lock().unwrap();
                std::mem::replace(&mut *seen, now.clone()) != now
            };
            if changed {
                self.choose_bubbles();
            }
        }
    }

    /// The window in front, as the user's AI is told it.
    fn front_note(&self) -> String {
        let (app, title) = self.front.lock().unwrap().clone();
        if app.is_empty() && title.is_empty() {
            return String::new();
        }
        crate::front::front_note(&crate::front::Front {
            app,
            title,
            area: None,
        })
    }

    /// The screen as it is now, as the model is given it.
    async fn screen_now(&self) -> Option<Arc<Vec<u8>>> {
        // Nothing is waited for when no screen is shared.
        self.ctx.hub.latest()?;
        let frame = self.ctx.hub.wait_first(Duration::from_millis(500)).await?;
        let quality = self.ctx.config.screen.jpeg_quality;
        tokio::task::spawn_blocking(move || crate::frames::encode_jpeg(&frame, quality))
            .await
            .ok()?
            .ok()
            .map(Arc::new)
    }

    /// A bubble was clicked: its help is worded by the user's AI, the code
    /// by the coach with a picture of the screen, and shown in the panel.
    fn word_bubble(self: &Arc<Self>, bubble: Bubble) {
        let daemon = self.clone();
        tokio::spawn(async move {
            let talk = daemon.ctx.heard.lock().unwrap().talk(hearing::TALK_ROOM);
            let front = daemon.front_note();
            daemon.busy(true, Some(bubble));
            let result = match bubble {
                Bubble::Code => {
                    let screen = daemon.screen_now().await;
                    if talk.is_empty() && screen.is_none() {
                        Ok(None)
                    } else {
                        match daemon.coach() {
                            Ok(coach) => coach.code(&talk, &front, screen).await,
                            Err(e) => Err(e),
                        }
                    }
                }
                _ if talk.is_empty() => Ok(None),
                _ => match daemon.scribe() {
                    Ok(scribe) => scribe.bubble(bubble, &talk, &front).await,
                    Err(e) => Err(e),
                },
            };
            daemon.busy(false, None);
            // Left Assist meanwhile: the answer has nowhere to go.
            if daemon.mode() != Mode::Assist {
                return;
            }
            let nothing = match bubble {
                Bubble::Code => "I see no problem to solve yet, in the talk or on the screen.",
                Bubble::Word => "I could not tell which word you are looking for.",
                _ if talk.is_empty() => "Nothing was said yet.",
                _ => "Nothing seems to need an answer from you right now.",
            };
            daemon.helped(result, nothing);
        });
    }

    /// What the user typed into the panel with Assist on: answered with the
    /// talk as background.
    fn answer_typed(self: &Arc<Self>, typed: String) {
        let daemon = self.clone();
        tokio::spawn(async move {
            let talk = daemon.ctx.heard.lock().unwrap().talk(hearing::TALK_ROOM);
            let front = daemon.front_note();
            daemon.busy(true, None);
            let result = match daemon.scribe() {
                Ok(scribe) => scribe.typed(&talk, &front, &typed).await,
                Err(e) => Err(e),
            };
            daemon.busy(false, None);
            if daemon.mode() == Mode::Assist {
                daemon.helped(result, "There is nothing to say to that right now.");
            }
        });
    }

    /// Something typed into the panel. Among people it is what the user
    /// wants to say, or a question, unless it calls Gesit by name; otherwise
    /// it is a request like a spoken one.
    async fn told(self: &Arc<Self>, text: String) -> Reply {
        let text = text.trim().to_string();
        if text.is_empty() {
            return Reply::Error("nothing was typed".into());
        }
        // A question waits for these words.
        if self.reply(Some(text.clone())) {
            self.refresh_tray().await;
            return Reply::Done("answered".into());
        }
        if self.locked.load(Ordering::Relaxed) {
            return Reply::Error("the screen is locked".into());
        }
        let request = if self.mode().among_people() {
            let call = self.call_word();
            (!call.is_empty())
                .then(|| stt::addressed(&text, &call))
                .flatten()
        } else {
            Some(text.clone())
        };
        if let Some(text) = request {
            let input = TaskInput {
                text,
                attachments: Vec::new(),
                use_screen: true,
                spoken: false,
            };
            self.start_task(input, Gate::Go, None).await;
            return Reply::Done("on it".into());
        }
        self.answer_typed(text);
        Reply::Done("working on it".into())
    }

    /// A bubble that was clicked.
    fn help_now(self: &Arc<Self>, bubble: Bubble) -> Reply {
        if self.locked.load(Ordering::Relaxed) {
            return Reply::Error("the screen is locked".into());
        }
        if self.mode() != Mode::Assist {
            return Reply::Error(
                "that is for Assist, which is off: say or type what you want done".into(),
            );
        }
        self.word_bubble(bubble);
        Reply::Done("working on it".into())
    }

    /// Leaves Assist and has the notes of what was said written.
    fn end_assist(self: &Arc<Self>) -> String {
        let meeting = {
            let mut ears = self.ears.lock().unwrap();
            let Some(meeting) = ears.meeting.take() else {
                return "Assist is not on.".into();
            };
            // The computer is heard again only as the settings say.
            ears.assist_failed = false;
            meeting
        };
        self.sync_ears();
        self.ctx.in_meeting.store(false, Ordering::Relaxed);
        log!("assist is off");
        // The model for code is not asked for a while.
        if let Some(coach) = self.coach.lock().unwrap().clone() {
            tokio::spawn(async move { coach.rest().await });
        }
        let place = crate::context::short_path(&self.ctx.world.home(), &meeting.file);
        if meeting.is_empty() {
            let _ = std::fs::remove_file(&meeting.file);
            self.restart_if_asked();
            return "Assist is off. Nothing was said, so nothing was kept.".into();
        }
        let daemon = self.clone();
        let written = place.clone();
        tokio::spawn(async move {
            let notes = match daemon.scribe() {
                Ok(scribe) => scribe.notes(meeting.said()).await,
                Err(e) => Err(e),
            };
            let (scene, said) = match notes.and_then(|notes| meeting.finish(&notes)) {
                Ok(()) => (
                    Scene::Done,
                    format!("The notes of what was said are written: {written}"),
                ),
                Err(e) => {
                    log!("the notes could not be written: {e:#}");
                    (
                        Scene::Error,
                        format!(
                            "The notes could not be written ({e:#}). The transcript is in {written}"
                        ),
                    )
                }
            };
            daemon.overlay.say(scene, Caption::new(said.as_str()));
            // The bar forgets; where the notes are should not be lost.
            notify("Gesit", &said);
            // What it was about is for Assist alone.
            if daemon.mode() != Mode::Assist
                && let Ok(scribe) = daemon.scribe()
            {
                scribe.is_about("").await;
            }
            daemon.restart_if_asked();
        });
        format!("Assist is off. Writing the notes into {place}")
    }

    // --- Screen lock --------------------------------------------------------

    /// Follows the screen lock. Locked: stop, let go of every key, close the
    /// microphone. Unlocked, and at start: share the screen and listen.
    async fn on_lock(self: &Arc<Self>, locked: bool) {
        self.locked.store(locked, Ordering::Relaxed);
        if locked {
            log!("the screen is locked: not listening or acting until it is unlocked");
            self.stop_all().await;
            self.overlay.hide();
            self.open_microphone(false, false).await.ok();
            self.stop_hearing();
        } else {
            let first = !self.greeted.swap(true, Ordering::Relaxed);
            let daemon = self.clone();
            tokio::spawn(async move {
                let wanted = daemon.ctx.config.screen.enabled;
                if daemon.ensure_desktop().await.is_none() && wanted && first {
                    notify(
                        "Gesit cannot see the screen",
                        "Screen sharing was not allowed or is not available. Open Gesit's window and press \"Ask to share the screen again\" on Home.",
                    );
                }
                daemon.refresh_tray().await;
            });
            if self.wants_listening.load(Ordering::Relaxed)
                && let Err(e) = self.open_microphone(true, first).await
            {
                self.cannot_listen(&e);
            }
            self.sync_ears();
        }
        self.refresh_tray().await;
    }

    // --- Screen -------------------------------------------------------------

    /// Returns the screen session, opening it if it is not open or has ended.
    async fn ensure_desktop(&self) -> Option<Arc<Desktop>> {
        self.connect_desktop().await.ok()
    }

    /// The same, with why there is no screen session when there is none.
    /// A session that was refused, lost or ended is asked for anew, as
    /// often as this is called.
    async fn connect_desktop(&self) -> Result<Arc<Desktop>> {
        if !self.ctx.config.screen.enabled {
            bail!("looking at the screen is turned off in the settings");
        }
        let _one_at_a_time = self.connecting.lock().await;
        if let Some(desktop) = self.ctx.desktop.read().await.clone()
            && desktop.is_alive()
        {
            return Ok(desktop);
        }
        // One that has ended may still capture other screens.
        let ended = self.ctx.desktop.write().await.take();
        if let Some(ended) = ended {
            ended.close().await;
        }
        match Desktop::connect(&self.ctx.config, self.ctx.hub.clone()).await {
            Ok(desktop) => {
                log!("screen {}", shared_as(&desktop));
                *self.ctx.desktop.write().await = Some(desktop.clone());
                self.write_device();
                Ok(desktop)
            }
            Err(e) => {
                log!("screen not shared: {e:#}");
                *self.ctx.desktop.write().await = None;
                Err(e)
            }
        }
    }

    /// Has grounding find again what this computer is, now that its screens
    /// are known. Nobody waits for it.
    fn write_device(&self) {
        let ctx = self.ctx.clone();
        tokio::spawn(async move { ctx.ground(crate::agent::Grounding::Refresh).await });
    }

    /// Keeps the memory small and its vectors made, a little at a time and
    /// only while nothing else goes on: folding needs the user's AI.
    async fn keep_memory(self: Arc<Self>) {
        const EVERY: Duration = Duration::from_secs(120);
        loop {
            tokio::time::sleep(EVERY).await;
            if !self.ctx.config.memory.learn
                || !matches!(self.activity(), Activity::Idle | Activity::Listening)
            {
                continue;
            }
            let store = self.ctx.world.memory();
            let over = {
                let store = self.ctx.world.memory();
                tokio::task::spawn_blocking(move || {
                    !crate::memory::compact::over(&store.rows()).is_empty()
                })
                .await
                .unwrap_or(false)
            };
            // A model of its own, so that no session of a request is touched.
            let provider = match over {
                true => Provider::new(self.ctx.config.active_provider(), self.http.clone()).ok(),
                false => None,
            };
            if let Err(e) = crate::memory::compact::upkeep(&store, provider.as_ref(), true).await {
                log!("the memory could not be kept small: {e:#}");
            }
            if let Some(provider) = provider {
                provider.rest().await;
            }
        }
    }

    /// Says which screens there are. With `reshare` the desktop first asks
    /// the user again which ones Gesit may see.
    async fn show_screens(&self, reshare: bool) -> Reply {
        if !self.ctx.config.screen.enabled {
            return Reply::Error("looking at the screen is turned off in the settings".into());
        }
        if self.locked.load(Ordering::Relaxed) {
            return Reply::Error("the screen is locked".into());
        }
        if reshare {
            // The running request sees and acts through the old session.
            self.stop().await;
            let _one_at_a_time = self.connecting.lock().await;
            if let Err(e) = Desktop::forget_screens() {
                return Reply::Error(format!("{e:#}"));
            }
            let old = self.ctx.desktop.write().await.take();
            if let Some(old) = old {
                old.close().await;
            }
        }
        let desktop = self.connect_desktop().await;
        self.refresh_tray().await;
        match desktop {
            Ok(desktop) => Reply::Done(screen_list(&desktop.screens())),
            Err(e) => Reply::Error(format!(
                "no screen is shared ({e:#}). Ask again from Gesit's window, Home, \
                 or with `gesit screens --reshare`"
            )),
        }
    }

    // --- Tasks --------------------------------------------------------------

    /// Stops the running task, if any, and lets go of held keys and buttons.
    async fn stop(&self) {
        let current = self.current.lock().unwrap().take();
        if let Some(mut current) = current {
            let _ = current.gate.send(Gate::Abort);
            current.handle.abort();
            // Until it is gone it could still press something.
            let _ = tokio::time::timeout(Duration::from_secs(1), &mut current.handle).await;
            self.ctx.answer_confirm(false);
            self.ctx.answer_question(None);
            self.ctx.provider.end_task().await;
        }
        // A live command can hold a key without any task.
        self.ctx.let_go().await;
    }

    /// The same, and nothing that waits behind it runs either.
    async fn stop_all(&self) {
        self.waiting.lock().unwrap().clear();
        self.stops.send_modify(|stops| *stops += 1);
        self.stop().await;
    }

    /// A request is running or waits to.
    fn occupied(&self) -> bool {
        self.current.lock().unwrap().is_some() || !self.waiting.lock().unwrap().is_empty()
    }

    /// Runs a spoken request, or lets it wait while another one runs.
    async fn take_request(self: &Arc<Self>, wish: Wish) -> Fate {
        let _turn = self.turn.lock().await;
        if !self.occupied() {
            self.show_heard(&wish.text, "");
            self.begin_task(spoken(wish), Gate::Go, None).await;
            return Fate::Sent;
        }
        self.show_heard(&wish.text, "After what I am doing now");
        let dropped = keep_waiting(&mut self.waiting.lock().unwrap(), wish);
        if dropped.is_some() {
            log!("a waiting request was dropped: {MOST_WAITING} newer ones wait");
        }
        // The running one may have ended this very moment.
        if self.current.lock().unwrap().is_none() {
            self.next.notify_one();
        }
        Fate::Waiting
    }

    /// Starts on a request before it is known to be whole, holding back what
    /// it does. Gives the request back when another one runs: a guess must
    /// not end that one.
    async fn guess(
        self: &Arc<Self>,
        wish: Wish,
    ) -> std::result::Result<(u64, watch::Sender<Gate>), Wish> {
        let _turn = self.turn.lock().await;
        self.show_heard(&wish.text, "");
        if self.occupied() {
            return Err(wish);
        }
        Ok(self.begin_task(spoken(wish), Gate::Pending, None).await)
    }

    /// The running request has ended: the oldest that waits is next.
    async fn start_waiting(self: &Arc<Self>) {
        let _turn = self.turn.lock().await;
        if self.current.lock().unwrap().is_some() {
            return;
        }
        let Some(wish) = self.waiting.lock().unwrap().pop_front() else {
            return;
        };
        log!("starting a request that was waiting");
        self.show_heard(&wish.text, "");
        self.begin_task(spoken(wish), Gate::Go, None).await;
    }

    /// Shows what was made out, unless a question has the bar.
    fn show_heard(&self, text: &str, note: &str) {
        if self.ctx.is_waiting() {
            self.rest_bar();
        } else {
            self.overlay
                .say(Scene::Heard, Caption::new(text).with_note(note));
        }
    }

    /// Stops the running task only if it is still the one named.
    async fn stop_generation(&self, generation: u64) {
        let is_current =
            matches!(&*self.current.lock().unwrap(), Some(c) if c.generation == generation);
        if is_current {
            self.stop().await;
            self.refresh_tray().await;
        }
    }

    /// Starts a task, replacing the running one: what is typed while the
    /// agent works wins over what it is still doing. What is said then waits
    /// its turn instead ([`Daemon::take_request`]). Replies go to `sink`,
    /// or to desktop notifications when there is none.
    async fn start_task(
        self: &Arc<Self>,
        input: TaskInput,
        gate: Gate,
        sink: Option<UnboundedSender<Reply>>,
    ) -> (u64, watch::Sender<Gate>) {
        // Or one that waits could start in the moment between the two.
        let _turn = self.turn.lock().await;
        self.begin_task(input, gate, sink).await
    }

    /// The same, for who holds `turn` already.
    async fn begin_task(
        self: &Arc<Self>,
        input: TaskInput,
        gate: Gate,
        sink: Option<UnboundedSender<Reply>>,
    ) -> (u64, watch::Sender<Gate>) {
        self.stop().await;
        self.ctx.caller.lock().unwrap().clear();
        let generation = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        let (gate_tx, gate_rx) = watch::channel(gate);
        let (events_tx, events_rx) = unbounded_channel();
        let heard = input.spoken.then(|| input.text.clone());

        let daemon = self.clone();
        let handle = tokio::spawn(async move {
            if input.use_screen {
                daemon.ensure_desktop().await;
            }
            agent::run(daemon.ctx.clone(), input, gate_rx, events_tx).await;
        });
        *self.current.lock().unwrap() = Some(Current {
            generation,
            handle,
            gate: gate_tx.clone(),
        });

        let daemon = self.clone();
        tokio::spawn(async move { daemon.pump(generation, events_rx, sink, heard).await });
        self.refresh_tray().await;
        (generation, gate_tx)
    }

    /// Delivers a task's events until it ends, then marks the daemon idle.
    async fn pump(
        self: Arc<Self>,
        generation: u64,
        mut events: UnboundedReceiver<Event>,
        sink: Option<UnboundedSender<Reply>>,
        heard: Option<String>,
    ) {
        let spoken = heard.is_some();
        let heard = heard.unwrap_or_default();
        let mut ended = false;
        while let Some(event) = events.recv().await {
            let finished = matches!(event, Event::Done(_) | Event::Error(_));
            ended |= finished;
            match &sink {
                Some(sink) => {
                    if let Event::Confirm(text) = &event {
                        *self.question.lock().unwrap() = text.clone();
                        self.ask_approval(text.clone());
                    }
                    let _ = sink.send(match event {
                        Event::Status(text) => Reply::Status(text),
                        Event::Say(text) => Reply::Say(text),
                        Event::Confirm(text) => Reply::Confirm(text),
                        Event::Done(text) => Reply::Done(text),
                        Event::Error(text) => Reply::Error(text),
                        Event::Noted(text) => Reply::Say(text),
                        Event::Ask { question, .. } => Reply::Say(question),
                    });
                }
                None => self.show(&event, &heard),
            }
            if finished {
                // The task is over even though its handle may still be
                // tidying up; free the slot now.
                let mut current = self.current.lock().unwrap();
                if matches!(&*current, Some(c) if c.generation == generation) {
                    current.take();
                }
                drop(current);
                // A setting was changed by asking. Start over with it,
                // once the answer has had its moment on the bar.
                if self.restart_if_asked() {
                    let waiting = std::mem::take(&mut *self.waiting.lock().unwrap());
                    if !waiting.is_empty() {
                        log!(
                            "{} waiting request(s) dropped: starting again with the new settings",
                            waiting.len()
                        );
                    }
                }
                self.free();
            }
            self.refresh_tray().await;
        }
        // The channel closed without a final event: the task was stopped or
        // its speculation was dropped.
        let idle = {
            let mut current = self.current.lock().unwrap();
            if matches!(&*current, Some(c) if c.generation == generation) {
                current.take();
            }
            current.is_none()
        };
        if idle {
            self.free();
        }
        // Nothing took its place and nobody is talking: the bar has nothing
        // left to show for it.
        if spoken && !ended && idle && !self.speaking.load(Ordering::Relaxed) {
            self.overlay.hide();
        }
        if let (Some(sink), false) = (sink, ended) {
            let _ = sink.send(Reply::Error("stopped".into()));
        }
        self.refresh_tray().await;
    }

    /// Nothing runs any more: what waits may go on. A spoken request comes
    /// before the call of an AI app, which looks again once that is over.
    fn free(&self) {
        self.next.notify_one();
        self.freed.notify_waiters();
    }

    // --- AI apps ------------------------------------------------------------

    /// Uses one of Gesit's tools for an AI app on this computer
    /// (`crate::mcp`). It is checked here like everything else: nothing
    /// happens while the screen is locked, and only when nothing else runs.
    /// Dropped, it stops what it started.
    async fn call_tool(
        self: &Arc<Self>,
        from: &str,
        name: &str,
        arguments: &serde_json::Value,
    ) -> Result<crate::hands::Seen> {
        const STOPPED: &str =
            "the user stopped this: do nothing more on the computer until they ask for it";
        const LOCKED: &str = "the screen is locked: nothing can be done until the user is back";
        let locked = || self.locked.load(Ordering::Relaxed);
        if locked() {
            bail!(LOCKED);
        }
        let work = calls::plan(&self.ctx, name, arguments).await?;
        let from = calls::caller(from);
        log!("{from} uses {name}");
        if let Work::Known(seen) = work {
            return Ok(seen);
        }

        let mut stops = self.stops.subscribe();
        let in_line = async {
            let shown = self.calls.clone().lock_owned().await;
            loop {
                {
                    let turn = self.turn.lock().await;
                    if locked() {
                        bail!(LOCKED);
                    }
                    if !self.occupied() {
                        return Ok((shown, turn));
                    }
                }
                // Looks again now and then as well: a request that ends in
                // the moment between the two says so only once.
                let _ = tokio::time::timeout(CALL_AGAIN, self.freed.notified()).await;
            }
        };
        let (mut shown, turn) = tokio::select! {
            got = tokio::time::timeout(CALL_WAIT, in_line) => match got {
                Ok(got) => got?,
                Err(_) => bail!("Gesit is still busy with another request: try again later"),
            },
            _ = stops.changed() => bail!(STOPPED),
        };
        let generation = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        let (done_tx, done) = tokio::sync::oneshot::channel();
        let (begin, begun) = tokio::sync::oneshot::channel::<()>();
        let daemon = self.clone();
        let handle = tokio::spawn(async move {
            // Not before it can be stopped.
            let _ = begun.await;
            let seen = daemon.run_call(work, &mut shown).await;
            {
                let mut current = daemon.current.lock().unwrap();
                if matches!(&*current, Some(c) if c.generation == generation) {
                    current.take();
                }
            }
            drop(shown);
            let _ = done_tx.send(seen);
            daemon.restart_if_asked();
            daemon.free();
            daemon.refresh_tray().await;
        });
        *self.ctx.caller.lock().unwrap() = from;
        *self.current.lock().unwrap() = Some(Current {
            generation,
            handle,
            gate: watch::channel(Gate::Go).0,
        });
        drop(turn);
        let _ = begin.send(());
        let _stop = StopOnDrop {
            daemon: self.clone(),
            generation,
        };
        self.refresh_tray().await;
        done.await.unwrap_or_else(|_| bail!(STOPPED))
    }

    /// Carries a call out and shows the user what it has for them.
    async fn run_call(
        self: &Arc<Self>,
        work: Work,
        shown: &mut Option<Arc<crate::frames::Frame>>,
    ) -> Result<crate::hands::Seen> {
        if matches!(work, Work::Steps { screen: true, .. }) {
            self.ensure_desktop().await;
            self.overlay.scene(Scene::Working);
        }
        let (events_tx, mut events) = unbounded_channel();
        // There is something on the bar to be read.
        let mut told = false;
        let seen = {
            let work = agent::run_call(&self.ctx, work, shown, &events_tx);
            tokio::pin!(work);
            loop {
                tokio::select! {
                    biased;
                    Some(event) = events.recv() => told = self.show_call(&event),
                    seen = &mut work => break seen,
                }
            }
        };
        while let Ok(event) = events.try_recv() {
            told = self.show_call(&event);
        }
        if !told {
            self.overlay.rest();
        }
        seen
    }

    /// Shows what comes of a call. True when it leaves something to be read.
    fn show_call(self: &Arc<Self>, event: &Event) -> bool {
        let Event::Say(text) = event else {
            self.show(event, "");
            return matches!(event, Event::Noted(_));
        };
        // Not as something said in the middle of a request, after which the
        // bar would go on showing that one is running.
        let from = self.ctx.caller.lock().unwrap().clone();
        let caption = Caption::new(text.as_str()).with_note(from.as_str());
        if !self.overlay.say(Scene::Hint, caption) {
            notify(&from, text);
        }
        true
    }

    /// Answers the question an AI app put to the user. None: not answered.
    fn reply(&self, words: Option<String>) -> bool {
        let answered = self.ctx.answer_question(words);
        if answered {
            self.question.lock().unwrap().clear();
            self.overlay.unask();
        }
        answered
    }

    /// Starts over with the config as it is now, if a change asked for
    /// that. A meeting is not cut short for it: then it waits for the
    /// meeting's end. True when it does start over.
    fn restart_if_asked(self: &Arc<Self>) -> bool {
        if self.ctx.in_meeting.load(Ordering::Relaxed)
            || !self.ctx.reload.swap(false, Ordering::Relaxed)
        {
            return false;
        }
        let daemon = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(2500)).await;
            daemon.restart.store(true, Ordering::Relaxed);
            daemon.quit.notify_one();
        });
        true
    }

    /// Shows what a spoken request is doing: on the bar, or in desktop
    /// notifications where there is no bar.
    fn show(self: &Arc<Self>, event: &Event, heard: &str) {
        let bar = self.overlay.active();
        // What Gesit says to a request is on the panel too, where one is
        // open and the request may have been typed.
        if let Event::Say(text) | Event::Done(text) | Event::Error(text) = event
            && !text.trim().is_empty()
        {
            self.board.lock().unwrap().show(Card {
                kind: CardKind::Note,
                text: text.trim().to_string(),
                about: heard.trim().to_string(),
                ..Card::default()
            });
        }
        match event {
            Event::Status(text) => log!("{text}"),
            Event::Noted(text) => {
                // Quietly: it is for the record, not an answer.
                if !self.overlay.say(Scene::Hint, Caption::new(text.as_str())) {
                    notify_briefly("Gesit", text);
                }
            }
            Event::Say(text) => {
                if !self.overlay.say(Scene::Say, Caption::new(text.as_str())) {
                    notify("Gesit", text);
                }
            }
            Event::Confirm(text) => {
                *self.question.lock().unwrap() = text.clone();
                let listening = self.listening.load(Ordering::Relaxed);
                // The bar carries the buttons; a voice can answer as well.
                let caption = Caption::new(format!("Allow? {text}"))
                    .with_note(if listening {
                        "You can also say yes or no"
                    } else {
                        ""
                    })
                    .with_answers();
                // Without a bar the question needs its buttons elsewhere.
                if !self.overlay.say(Scene::Confirm, caption) {
                    self.ask_approval(text.clone());
                }
                // No answer in time counts as no: the question and its
                // buttons then leave the bar, unless another one is up.
                let daemon = self.clone();
                let wait = Duration::from_secs(self.ctx.config.agent.confirm_timeout_s);
                tokio::spawn(async move {
                    tokio::time::sleep(wait + Duration::from_millis(200)).await;
                    if daemon.ctx.pending_confirm.lock().unwrap().is_none() {
                        daemon.overlay.unask();
                    }
                });
            }
            Event::Ask { question, yes_no } => {
                *self.question.lock().unwrap() = question.clone();
                let listening = self.listening.load(Ordering::Relaxed);
                let from = self.ctx.caller.lock().unwrap().clone();
                let caption = Caption::new(format!("{from} asks: {question}"));
                let caption = match (yes_no, listening) {
                    (true, true) => caption.with_note("You can also say it").with_yes_or_no(),
                    (true, false) => caption.with_yes_or_no(),
                    (false, true) => caption.with_note("Say your answer, or type it in the panel"),
                    (false, false) => caption.with_note("Type your answer in the panel"),
                };
                let shown = self.overlay.say(Scene::Confirm, caption);
                if *yes_no {
                    if !shown {
                        self.ask_approval(format!("{from} asks: {question}"));
                    }
                } else {
                    self.board.lock().unwrap().show(Card {
                        kind: CardKind::Note,
                        text: question.clone(),
                        about: from.clone(),
                        ..Card::default()
                    });
                    if !shown {
                        notify(&format!("{from} asks"), question);
                    }
                    if !listening {
                        self.open_panel();
                    }
                }
            }
            Event::Done(text) if bar => {
                if text.trim().is_empty() {
                    self.overlay.scene(Scene::Unheeded);
                } else {
                    self.overlay.say(Scene::Done, Caption::new(text.as_str()));
                }
            }
            // Typed, not heard: there is nothing to say back but the result.
            Event::Done(text) if heard.is_empty() => {
                if !text.trim().is_empty() {
                    notify("Gesit is done", text);
                }
            }
            Event::Done(text) => {
                let (title, body, brief) = spoken_outcome(heard, text);
                if brief {
                    notify_briefly(title, &body);
                } else {
                    notify(title, &body);
                }
            }
            Event::Error(text) => {
                if !self.overlay.say(Scene::Error, Caption::new(text.as_str())) {
                    let body = if heard.is_empty() {
                        text.clone()
                    } else {
                        format!("{text}\nHeard: \u{201c}{}\u{201d}", shorten(heard, 200))
                    };
                    notify("Gesit could not finish", &body);
                }
            }
        }
    }

    /// Answers the waiting risky action. False when nothing was waiting.
    fn answer(&self, yes: bool) -> bool {
        if self.ctx.is_asked() {
            return self.reply(yes.then(|| "yes".into()));
        }
        let answered = self.ctx.answer_confirm(yes);
        if answered {
            self.question.lock().unwrap().clear();
            // The task goes on, to do it or to say that it will not.
            self.overlay.scene(Scene::Working);
        }
        answered
    }

    /// Puts the bar back to what is going on besides the voice: a running
    /// task, or nothing.
    fn rest_bar(&self) {
        if self.ctx.is_waiting() {
            // The question is still on the bar.
        } else if self.current.lock().unwrap().is_some() {
            self.overlay.scene(Scene::Working);
        } else {
            // A caption that came meanwhile stays.
            self.overlay.rest();
        }
    }

    /// Records and reports that voice input could not start.
    fn cannot_listen(&self, error: &anyhow::Error) {
        let text = format!("{error:#}");
        log!("not listening: {text}");
        if !self.overlay.say(
            Scene::Error,
            Caption::new(format!("Gesit cannot listen: {text}")),
        ) {
            notify("Gesit cannot listen", &text);
        }
        *self.trouble.lock().unwrap() = text;
    }

    /// Shows a notification with Allow and Deny buttons for a risky action.
    fn ask_approval(self: &Arc<Self>, text: String) {
        if cfg!(test) {
            return;
        }
        let daemon = self.clone();
        let timeout = Duration::from_secs(self.ctx.config.agent.confirm_timeout_s);
        tokio::spawn(async move {
            // Dismissed or timed out: the question stays open for the
            // settings window, the tray or the command line.
            let Some(yes) = crate::os::ask(&shorten(&text, 360), timeout).await else {
                return;
            };
            daemon.answer(yes);
            daemon.refresh_tray().await;
        });
    }

    // --- Voice --------------------------------------------------------------

    /// Records whether the user wants voice input and acts on it. While the
    /// screen is locked the wish is kept and the microphone stays closed.
    /// Returns whether Gesit is listening now.
    async fn set_listening(self: &Arc<Self>, on: bool, announce: bool) -> Result<bool> {
        if on {
            Stt::check(&self.ctx.config.voice)?;
        }
        self.wants_listening.store(on, Ordering::Relaxed);
        if on && self.locked.load(Ordering::Relaxed) {
            return Ok(false);
        }
        self.open_microphone(on, announce).await
    }

    /// Opens or closes the microphone. `announce` tells the user, in a
    /// notification, that Gesit now hears them and what to say.
    async fn open_microphone(self: &Arc<Self>, on: bool, announce: bool) -> Result<bool> {
        if let Some(handle) = self.listener.lock().unwrap().take() {
            handle.abort();
        }
        self.listening.store(false, Ordering::Relaxed);
        if on {
            Stt::check(&self.ctx.config.voice)?;
            Microphone::check()?;
            let daemon = self.clone();
            let handle = tokio::spawn(async move {
                if let Err(e) = daemon.clone().listen(announce).await {
                    daemon.cannot_listen(&e);
                }
                daemon.speaking.store(false, Ordering::Relaxed);
                daemon.listening.store(false, Ordering::Relaxed);
                daemon.refresh_tray().await;
            });
            *self.listener.lock().unwrap() = Some(handle);
            self.listening.store(true, Ordering::Relaxed);
            self.trouble.lock().unwrap().clear();
        } else {
            self.speaking.store(false, Ordering::Relaxed);
        }
        self.refresh_tray().await;
        Ok(on)
    }

    /// What to say, shown once when listening starts.
    fn listening_hint(&self) -> String {
        let wake = self.ctx.config.voice.wake_word.trim();
        if wake.is_empty() {
            "Listening. Say what you want done.".into()
        } else {
            format!("Listening. Say \"{wake}\", then what you want done.")
        }
    }

    /// Turns speech into tasks, starting each one speculatively at the
    /// first short pause.
    async fn listen(self: Arc<Self>, announce: bool) -> Result<()> {
        let voice = self.ctx.config.voice.clone();
        // Experimental: the embedder gets words only, and the words of every
        // look may act at once.
        let streaming = voice.streaming;

        let stt = self.engine().await?;
        self.start_router();
        // What the computer plays is taken out of what the microphone hears.
        // It is listened to for that alone, next to what `hear_computer`
        // does with it: the two start and stop at different times.
        let wanted = voice.echo_cancel && Microphone::HEARS_COMPUTER;
        let mut cleaner = wanted.then(Cleaner::start).transpose().unwrap_or_else(|e| {
            log!("{e:#}");
            None
        });
        let _reference = cleaner
            .as_ref()
            .map(|cleaner| AbortOnDrop(tokio::spawn(follow_computer(cleaner.reference()))));
        let mut microphone = Microphone::open(&Input::microphone(&voice))?;
        log!("listening; speech to text: {}", stt.label());
        if announce {
            let hint = self.listening_hint();
            if !self.overlay.say(Scene::Hint, Caption::new(hint.as_str())) {
                notify("Gesit is listening", &hint);
            }
        }

        // Reading the microphone must never be interrupted half way through
        // a frame, so it has its own task and reports through a channel.
        let (vad_tx, mut vad_rx) = unbounded_channel::<Result<Heard>>();
        let mut vad = Vad::new(&voice);
        let mut senses = Senses::start(&voice, &self.http);
        let bar = self.overlay.clone();
        // Where the last live command ended: told to the detector, which
        // then starts afresh after it.
        let taken = Arc::new(AtomicU64::new(0));
        let (acted, daemon) = (taken.clone(), self.clone());
        let reader = tokio::spawn(async move {
            // While the user speaks, the bar moves with the voice.
            let mut speaking = false;
            let mut consumed = 0;
            loop {
                match microphone.frame().await {
                    Ok(frame) => {
                        let frame = match &mut cleaner {
                            Some(cleaner) => cleaner.clean(frame).await,
                            None => frame,
                        };
                        let upto = acted.load(Ordering::Relaxed);
                        if upto > consumed {
                            consumed = upto;
                            vad.consume(upto);
                            speaking = vad.in_speech();
                        }
                        if !vad.in_speech() {
                            // Gesit always listens the quick way.
                            vad.set_manner(if daemon.ctx.live().is_some() {
                                Manner::Words
                            } else {
                                Manner::Fast
                            });
                        }
                        let event = senses.feed(&mut vad, &frame).await;
                        match &event {
                            Some(VadEvent::Started | VadEvent::Resumed) => speaking = true,
                            Some(VadEvent::Ended { .. } | VadEvent::Dropped) => speaking = false,
                            _ => {}
                        }
                        // With live commands on, what was said goes along
                        // with its place in time.
                        let live = vad.manner() == Manner::Words;
                        let event = event.map(|mut event| {
                            // Streaming: a look of its own, whether or not
                            // live commands are on.
                            let look = match &mut event {
                                VadEvent::Going(audio) if streaming => {
                                    Some(vad.clip(std::mem::take(audio)))
                                }
                                _ => None,
                            };
                            let clip = match &mut event {
                                _ if !live || look.is_some() => None,
                                VadEvent::Paused(audio)
                                | VadEvent::Going(audio)
                                | VadEvent::Ended { audio, .. } => {
                                    Some(vad.clip(std::mem::take(audio)))
                                }
                                _ => Some(Clip::default()),
                            };
                            let length = Length {
                                ms: vad.spoken_ms(),
                                voiced_ms: vad.voiced_ms(),
                                end: vad.place(),
                                began: vad.began(),
                            };
                            Heard {
                                event,
                                clip,
                                look,
                                length,
                            }
                        });
                        if speaking {
                            bar.level(rms(&frame));
                        }
                        if let Some(event) = event
                            && vad_tx.send(Ok(event)).is_err()
                        {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = vad_tx.send(Err(e));
                        break;
                    }
                }
            }
        });
        let _reader = AbortOnDrop(reader);

        let (stt_tx, mut stt_rx) = unbounded_channel::<(u64, Instant, Result<String>)>();
        // Bumped whenever the audio a transcript was made from stops being
        // the whole utterance, so late transcripts can be told apart.
        let mut take: u64 = 0;
        // The task started on a pause, waiting to be confirmed.
        let mut speculative: Option<(u64, watch::Sender<Gate>)> = None;
        // What was said to its end and whose transcript is still on the way.
        // More than one when the user speaks again before the first is made
        // out: each is heard, none is replaced by the next.
        let mut awaiting: Vec<Utterance> = Vec::new();
        // What was made of the utterance at its last pause, when that started
        // nothing.
        let mut settled: Option<Settled> = None;
        // How long the utterance in progress is.
        let mut length = Length::default();

        let send_to_stt = |take: u64, audio: Vec<i16>| {
            let (stt, voice, stt_tx) = (stt.clone(), voice.clone(), stt_tx.clone());
            tokio::spawn(async move {
                let started = Instant::now();
                let _ = stt_tx.send((take, started, stt.transcribe(&voice, audio, None).await));
            });
        };

        // What the router made of an utterance. It is asked beside this loop,
        // which has live commands to see to meanwhile.
        let (route_tx, mut route_rx) = unbounded_channel::<Routed>();
        let ask_router = |take: u64, text: String, sound: Option<Arc<Vec<i16>>>| {
            let (daemon, route_tx) = (self.clone(), route_tx.clone());
            tokio::spawn(async move {
                let route = daemon.route(&text, sound).await;
                let text = Some(text);
                let _ = route_tx.send(Routed { take, text, route });
            });
        };
        let send_route = |take: u64, text: Option<String>, route: Route| {
            let _ = route_tx.send(Routed { take, text, route });
        };
        // One that takes the recording itself is asked the moment something
        // was said, while the speech engine makes out the words.
        let mut crossing = Crossing::default();
        let (decided_tx, mut decided_rx) = unbounded_channel::<(u64, Option<Route>)>();
        let ask_ahead = |crossing: &mut Crossing, take: u64, audio: &[i16], voiced_ms: u64| {
            let Some(router) = self
                .asked_router()
                .filter(|router| asks_by_sound(streaming, router.hears()))
            else {
                // In streaming mode the words are waited for, and the router
                // is asked with them alone.
                return;
            };
            let sound = Arc::new(audio.to_vec());
            let asking = (!self.words_first()).then(|| {
                let (daemon, decided_tx) = (self.clone(), decided_tx.clone());
                let sound = sound.clone();
                tokio::spawn(async move {
                    let route = daemon
                        .route_by_sound(router.as_ref(), sound, voiced_ms)
                        .await;
                    let _ = decided_tx.send((take, route));
                })
            });
            crossing.heard(take, Some(sound), asking);
        };

        // Live commands: the stretches they are looked for in, and what was
        // made of each.
        let mut takes = Takes::default();
        let (live_tx, mut live_rx) = unbounded_channel::<LookedThrough>();
        // Something of the utterance in progress was a live command, and the
        // log has that already.
        let (mut acted, mut told) = (false, false);
        // With an embedder the sound of a stretch tried at a pause goes to it
        // at the moment it goes to the speech engine, and whichever names a
        // live command first carries it out (`Takes::sound_may_settle`).
        let (sound_tx, mut sound_rx) = unbounded_channel::<HeardBySound>();
        let ask_by_sound = |clip: &Clip, started: Instant| {
            let router = self
                .asked_router()
                .filter(|router| asks_by_sound(streaming, router.hears()) && router.is_sure());
            let (Some(router), Some(live)) = (router, self.ctx.live()) else {
                return;
            };
            if !self.sound_may_decide() {
                return;
            }
            let (daemon, sound_tx) = (self.clone(), sound_tx.clone());
            let (length, audio) = (Length::of(clip), clip.audio.clone());
            tokio::spawn(async move {
                let recording = tokio::task::spawn_blocking(move || route::recording(&audio));
                let state = RouteState {
                    commands: live.words(),
                    audio: recording.await.ok(),
                    ..RouteState::default()
                };
                let route = daemon.decided(router.as_ref(), &state).await;
                let _ = sound_tx.send(HeardBySound {
                    length,
                    started,
                    route,
                });
            });
        };
        // Streaming: the names Gesit opens by itself, read again at every
        // utterance (what is installed changes while Gesit runs), and what
        // the embedder made of names that were not among them.
        let known = Arc::new(Mutex::new(Arc::new(Known::new(&[]))));
        let guessed: Guessed = Arc::default();
        let learn_names = || {
            if !streaming {
                return;
            }
            let (daemon, known) = (self.clone(), known.clone());
            tokio::spawn(async move {
                let names = tokio::task::spawn_blocking(move || {
                    let apps = daemon.ctx.world.apps();
                    apps.into_iter().map(|app| app.name).collect::<Vec<_>>()
                });
                if let Ok(names) = names.await {
                    *known.lock().unwrap() = Arc::new(Known::new(&names));
                }
            });
        };
        learn_names();
        // The clauses Gesit carries out by itself, one after the other in
        // the order they were said: the next starts when the one before is
        // done.
        let (own_tx, mut own_rx) = unbounded_channel::<OwnStep>();
        let daemon = self.clone();
        let _own = AbortOnDrop(tokio::spawn(async move {
            while let Some(step) = own_rx.recv().await {
                daemon.act_own(step).await;
            }
        }));
        let queue = |fresh: Vec<Clause>, end: u64, voice_began: u64, cut_at: Instant| {
            for clause in fresh {
                if let Some(target) = clause.target {
                    let _ = own_tx.send(OwnStep {
                        target,
                        words: clause.text,
                        voice_began,
                        end,
                        cut_at,
                    });
                }
            }
        };
        // The looks made out at once, the one that waits for room, the
        // clauses carried out in this utterance and whether it was said to
        // Gesit by name.
        let mut looks = Looks::default();
        let mut look_waiting: Option<(Clip, Instant)> = None;
        let mut streamed = Done::default();
        let mut called = false;

        let look_through = |clip: Clip, going: bool, started: Instant, of: Option<LookOf>| {
            let live = self.ctx.live();
            let (stt, voice, live_tx) = (stt.clone(), voice.clone(), live_tx.clone());
            let daemon = self.clone();
            let known = known.lock().unwrap().clone();
            let guessed = guessed.clone();
            tokio::spawn(async move {
                let began = clip.voiced.first().copied().unwrap_or(clip.end);
                let (length, done) = (Length::of(&clip), clip.done);
                let (stt, voice, audio) = (&stt, &voice, &clip.audio);
                let ask = |words: Option<String>| async move {
                    stt.transcribe(voice, audio.clone(), words.as_deref()).await
                };
                // The words to expect go along with every look.
                let result = match &live {
                    Some(live) => live::transcript(live, length.voiced_ms, ask).await,
                    None => ask(None).await.map(|text| (text, None)),
                };
                // Streaming: the same words go to the embedder's text side
                // when they were no live command word for word.
                let guess = match (&result, &live) {
                    (Ok((text, _)), Some(live)) if streaming => {
                        daemon
                            .match_words(live, text, length.voiced_ms, &done)
                            .await
                    }
                    _ => None,
                };
                // Streaming: what of the words Gesit can do by itself.
                let (clauses, called) = match (&result, of) {
                    (Ok((text, _)), Some(of)) => {
                        let clauses = daemon
                            .own_clauses(text, &known, of.whole, false, live.as_deref(), &guessed)
                            .await;
                        (clauses, daemon.is_called(text))
                    }
                    _ => (Vec::new(), false),
                };
                let _ = live_tx.send(LookedThrough {
                    length,
                    done,
                    going,
                    started,
                    result,
                    guess,
                    began,
                    look: of,
                    clauses,
                    called,
                });
            });
        };
        // Streaming: a look starts at once while fewer than
        // `clauses::LOOKS_AT_ONCE` are under way; otherwise it waits, the
        // newest in place of the one before.
        let start_look = |looks: &mut Looks,
                          waiting: &mut Option<(Clip, Instant)>,
                          clip: Clip,
                          cut_at: Instant,
                          voice_began: u64| {
            if !looks.may_start() {
                *waiting = Some((clip, cut_at));
                return;
            }
            let whole = clip.end.saturating_sub(clip.audio.len() as u64) <= voice_began;
            let of = LookOf {
                look: looks.start(),
                whole,
                voice_began,
            };
            look_through(clip, true, cut_at, Some(of));
        };

        'hear: loop {
            tokio::select! {
                event = vad_rx.recv() => {
                    let Some(heard) = event else { bail!("the microphone reader stopped") };
                    let Heard { event, clip, look, length: now } = heard?;
                    length = now;
                    if matches!(event, VadEvent::Ended { .. } | VadEvent::Dropped) {
                        // Over: the pause's words settle what is left, and a
                        // look that is still out comes too late.
                        looks.next_utterance();
                        look_waiting = None;
                    }
                    if matches!(event, VadEvent::Started) {
                        // A new utterance: what the looks of the last one
                        // still say counts no more.
                        looks.next_utterance();
                        (look_waiting, streamed, called) = (None, Done::default(), false);
                        learn_names();
                    }
                    if let Some(clip) = look {
                        // Streaming: never while Assist is on or a question
                        // waits for its answer.
                        if self.streams()
                            && let Some(clip) = takes.look_now(clip)
                        {
                            start_look(&mut looks, &mut look_waiting, clip, Instant::now(), length.began);
                        }
                    } else if let Some(clip) = clip {
                        match event {
                            VadEvent::Started | VadEvent::Resumed => {
                                if event == VadEvent::Started {
                                    (acted, told) = (false, false);
                                } else {
                                    takes.went_on();
                                }
                                self.speaking.store(true, Ordering::Relaxed);
                                self.overlay.scene(Scene::Listening);
                            }
                            VadEvent::Going(_) => takes.going(clip),
                            VadEvent::Paused(_) => takes.paused(clip),
                            VadEvent::Ended { .. } => {
                                self.speaking.store(false, Ordering::Relaxed);
                                takes.over(clip);
                            }
                            VadEvent::Dropped => {
                                self.speaking.store(false, Ordering::Relaxed);
                                takes.dropped();
                                if !told {
                                    tell(length.ms, if acted { Fate::Live } else { Fate::Short });
                                }
                                (acted, told) = (false, false);
                                self.rest_bar();
                            }
                        }
                    } else { match event {
                        VadEvent::Started => {
                            self.speaking.store(true, Ordering::Relaxed);
                            self.overlay.scene(Scene::Listening);
                        }
                        // Only with live commands on.
                        VadEvent::Going(_) => {}
                        VadEvent::Paused(audio) => {
                            take += 1;
                            settled = None;
                            ask_ahead(&mut crossing, take, &audio, length.voiced_ms);
                            send_to_stt(take, audio);
                            self.overlay.scene(Scene::Transcribing);
                        }
                        VadEvent::Resumed => {
                            // The user is still talking: the guess is void.
                            crossing.forget(take);
                            take += 1;
                            settled = None;
                            if let Some((generation, gate)) = speculative.take() {
                                let _ = gate.send(Gate::Abort);
                                self.stop_generation(generation).await;
                            }
                            self.speaking.store(true, Ordering::Relaxed);
                            self.overlay.scene(Scene::Listening);
                        }
                        VadEvent::Ended { audio, changed_since_pause } => {
                            self.speaking.store(false, Ordering::Relaxed);
                            if changed_since_pause {
                                take += 1;
                                settled = None;
                                ask_ahead(&mut crossing, take, &audio, length.voiced_ms);
                                send_to_stt(take, audio);
                                awaiting.push(Utterance { take, length, live: None, streamed: streamed.clone() });
                                self.overlay.scene(Scene::Transcribing);
                            } else if let Some((_, gate)) = speculative.take() {
                                // The guess was right: let it act.
                                let _ = gate.send(Gate::Go);
                                tell(length.ms, Fate::Sent);
                            } else {
                                // It ended where it paused.
                                match settled.take() {
                                    Some(Settled::Fate(fate)) => tell(length.ms, fate),
                                    Some(Settled::Told) => {}
                                    Some(Settled::Talk(text)) => {
                                        self.on_heard(Who::Mic, &text);
                                        tell(length.ms, Fate::Written);
                                    }
                                    Some(Settled::Answer(text)) => {
                                        tell(length.ms, self.take_answer(text).await);
                                    }
                                    Some(Settled::Request(wish)) => {
                                        let fate = self.take_request(wish).await;
                                        tell(length.ms, fate);
                                    }
                                    Some(Settled::Direct(command, Some(wish))) => {
                                        let fate = self.take_direct(&command, wish, length).await;
                                        tell(length.ms, fate);
                                    }
                                    // Done below, like one that was decided
                                    // after the end.
                                    Some(Settled::Direct(command, None)) => {
                                        awaiting.push(Utterance { take, length, live: None, streamed: streamed.clone() });
                                        send_route(take, None, Route::Direct(command));
                                    }
                                    // The pause's transcript has not arrived
                                    // yet.
                                    None => awaiting.push(Utterance { take, length, live: None, streamed: streamed.clone() }),
                                }
                            }
                        }
                        VadEvent::Dropped => {
                            self.speaking.store(false, Ordering::Relaxed);
                            tell(length.ms, Fate::Short);
                            self.rest_bar();
                        }
                    } }
                }
                Some(heard) = sound_rx.recv() => {
                    let HeardBySound { length: of, started, route } = heard;
                    // Only while its words are still being made out, and
                    // only a stretch as short as the one command it names.
                    let found = match (route, self.ctx.live()) {
                        (Route::Direct(command), Some(live))
                            if takes.sound_may_settle(of.end) && self.sound_may_decide() =>
                        {
                            live.by_sound(&command, of.voiced_ms)
                        }
                        _ => None,
                    };
                    if let Some(found) = found
                        && self.act_on(std::slice::from_ref(&found), started, Road::Sound).await > 0
                    {
                        takes.settled_by_sound(of.end);
                        taken.fetch_max(of.end, Ordering::Relaxed);
                        self.speaking.store(false, Ordering::Relaxed);
                        (acted, told) = (true, true);
                        tell(of.ms, Fate::Live);
                    }
                }
                Some(looked) = live_rx.recv() => {
                    let LookedThrough {
                        length: of,
                        done,
                        going,
                        started,
                        result,
                        guess,
                        began,
                        look: look_of,
                        clauses,
                        called: said_to_gesit,
                    } = looked;
                    if let Some(of) = look_of {
                        // Room for the look that waits, which starts now.
                        let newest = looks.ended(of.look);
                        if let Some((clip, cut_at)) = look_waiting.take()
                            && self.streams()
                        {
                            start_look(&mut looks, &mut look_waiting, clip, cut_at, length.began);
                        }
                        if !newest {
                            // A newer look was handled already.
                            continue;
                        }
                    }
                    // Streaming: the clauses that are complete are carried
                    // out now, in order, each once in the utterance. Never
                    // what was said to somebody else.
                    called |= said_to_gesit;
                    if let Some(of_look) = look_of
                        && called
                    {
                        let fresh = streamed.fresh(&clauses);
                        queue(fresh, of.end, of_look.voice_began, started);
                    }
                    if !takes.words_wanted(of.end) {
                        // Its sound settled it first: the words are for
                        // nothing.
                        continue;
                    }
                    let said = match result {
                        Ok((text, again)) => self.made_out(&text, of.voiced_ms, again),
                        Err(e) => {
                            log!("speech to text failed on a live command: {e:#}");
                            None
                        }
                    };
                    // Streaming: what the embedder found in words that were
                    // no live command word for word acts like one, and its
                    // stretch is cut out, so it cannot act twice.
                    let guessed = match guess {
                        Some(found) if said.is_none() && self.ctx.live().is_some() => {
                            self.act_on(std::slice::from_ref(&found), started, Road::Streamed)
                                .await
                                > 0
                        }
                        _ => false,
                    };
                    if guessed {
                        takes.tried(Some(of.end));
                        taken.fetch_max(of.end, Ordering::Relaxed);
                        if !going {
                            self.speaking.store(false, Ordering::Relaxed);
                        }
                        (acted, told) = (true, true);
                        let waited = started.elapsed().as_millis();
                        log!("{}", streamed_line(since_voice_ms(of.end, began, waited)));
                        tell(of.ms, Fate::Live);
                    } else if going && said == Some(Said::TooMany) {
                        // Not to be believed with the expected words nor
                        // without: this much of the sound is thrown away, or
                        // a longer look would find time for all of them.
                        takes.tried(Some(of.end));
                        taken.fetch_max(of.end, Ordering::Relaxed);
                        told = true;
                        tell(of.ms, thrown_away(&done));
                    } else if going {
                        // "Stop" counts at a pause only: it may be the start
                        // of "stop the music".
                        let commands = match said {
                            Some(Said::Commands(commands)) => commands,
                            _ => Vec::new(),
                        };
                        let fresh = takes.fresh(&commands);
                        let did = self.act_on(&commands[fresh], started, Road::Words).await;
                        if did > 0 {
                            (acted, told) = (true, false);
                        }
                        let upto = if streaming {
                            // Beside a stretch that may be tried at a pause.
                            takes.looked_beside(of.end, &commands, did)
                        } else {
                            takes.looked(of.end, &commands, did)
                        };
                        if let Some(upto) = upto {
                            taken.fetch_max(upto, Ordering::Relaxed);
                            (acted, told) = (true, true);
                            tell(of.ms, Fate::Live);
                        }
                    } else {
                        let fate = self.on_live(said, &done, started).await;
                        takes.tried(fate.is_some().then_some(of.end));
                        if let Some(fate) = fate {
                            taken.fetch_max(of.end, Ordering::Relaxed);
                            self.speaking.store(false, Ordering::Relaxed);
                            (acted, told) = (true, true);
                            tell(of.ms, fate);
                        }
                    }
                }
                Some((of_take, started, result)) = stt_rx.recv() => {
                    let mut ended = awaiting
                        .iter()
                        .position(|said| said.take == of_take)
                        .map(|at| awaiting.remove(at));
                    if ended.is_none() && of_take != take {
                        // The user went on speaking: more than this was said.
                        continue;
                    }
                    let confirmed = ended.is_some();
                    let of = ended.as_ref().map_or(length, |said| said.length);
                    if crossing.needs_no_words(of_take) {
                        // The recording was enough. The words are only there
                        // for a command that turns out not to work.
                        let text = result.unwrap_or_default();
                        crate::debug!("heard: {text}");
                        crossing.words(of_take, text);
                        awaiting.extend(ended);
                        continue;
                    }
                    // Streaming: what was carried out while it was said, of
                    // the utterance that ended or the one in progress.
                    let mut ended_streamed =
                        ended.as_mut().map(|said| std::mem::take(&mut said.streamed));
                    let outcome = 'made: {
                        let text = match result {
                            Ok(text) => text,
                            Err(e) => {
                                let text = format!("{e:#}");
                                log!("speech to text failed: {text}");
                                if !self.overlay.say(
                                    Scene::Error,
                                    Caption::new(format!("Speech to text failed: {text}")),
                                ) {
                                    notify("Gesit did not understand", &text);
                                }
                                break 'made Some(Settled::Fate(Fate::Failed));
                            }
                        };
                        // Never the words themselves, unless debugging was
                        // asked for: the log is not a transcript.
                        log!("speech to text took {} ms", started.elapsed().as_millis());
                        crate::debug!("heard: {text}");
                        if let Some(done) = ended.and_then(|said| said.live) {
                            let said = self.made_out(&text, of.voiced_ms, None);
                            if let Some(fate) = self.on_live(said, &done, started).await {
                                break 'made Some(Settled::Fate(fate));
                            }
                        }
                        // A risky action is waiting: yes or no answers it.
                        let waiting = self.ctx.pending_confirm.lock().unwrap().is_some();
                        let answer = waiting.then(|| stt::spoken_answer(&text)).flatten();
                        let call = self.call_word();
                        let request = stt::addressed(&text, &call)
                            .filter(|request| agent::normalize(request).len() >= 2);
                        // The computer's own sound, back through the
                        // loudspeakers, is neither a request nor the user, and
                        // a "yes" in a video allows nothing. What was said to
                        // Gesit by name is taken at its word.
                        if self.hears_computer()
                            && (answer.is_some() || request.is_none() || call.is_empty())
                            && self.is_echo(&text).await
                        {
                            self.rest_bar();
                            break 'made Some(Settled::Fate(Fate::Echo));
                        }
                        if let Some(yes) = answer {
                            self.answer(yes);
                            self.refresh_tray().await;
                            break 'made Some(Settled::Fate(Fate::Answer));
                        }
                        // Short is fine as an answer: "5".
                        let least = if self.ctx.is_asked() { 1 } else { 2 };
                        if agent::normalize(&text).len() < least {
                            self.rest_bar();
                            break 'made Some(Settled::Fate(Fate::Nothing));
                        }
                        // A question waits for words, and these are they:
                        // among people only what was said to Gesit by name.
                        if self.ctx.is_asked()
                            && !stops(request.as_deref().unwrap_or(&text))
                            && (request.is_some() || !self.ctx.in_meeting.load(Ordering::Relaxed))
                        {
                            let words = request.unwrap_or(text);
                            break 'made Some(if confirmed {
                                Settled::Fate(self.take_answer(words).await)
                            } else {
                                // The rest of it may still come.
                                Settled::Answer(words)
                            });
                        }
                        // Talk that was not for Gesit: the bar goes back to
                        // what it was showing. In a meeting the talk is what
                        // is being written down.
                        let Some(request) = request else {
                            self.rest_bar();
                            break 'made Some(if self.ctx.in_meeting.load(Ordering::Relaxed) {
                                Settled::Talk(text)
                            } else {
                                Settled::Fate(Fate::NotCalled)
                            });
                        };
                        // A command that worked in this window before is done
                        // now, and one that says stop stops at once: neither
                        // waits for the longer silence.
                        if !waiting && self.recall(&request, of.voiced_ms, started).await {
                            // As with any live command, what follows is
                            // something new.
                            taken.fetch_max(of.end, Ordering::Relaxed);
                            tell(of.ms, Fate::Live);
                            break 'made Some(Settled::Told);
                        }
                        if self.occupied() && stops(&request) {
                            self.stop_all().await;
                            self.overlay.hide();
                            self.refresh_tray().await;
                            break 'made Some(Settled::Fate(Fate::Stopped));
                        }
                        // Streaming: what Gesit can do by itself is done now,
                        // if the looks did not do it yet; what was done is not
                        // done again, and only the rest goes to the user's
                        // AI, with a note of what was. Settled for good only
                        // at the end: a short pause leaves the last clause
                        // open.
                        let request = if streaming && self.streams() {
                            let done = match ended_streamed.as_mut() {
                                Some(done) => done,
                                None => &mut streamed,
                            };
                            let known = known.lock().unwrap().clone();
                            let live = self.ctx.live();
                            let clauses = self
                                .own_clauses(&request, &known, true, confirmed, live.as_deref(), &guessed)
                                .await;
                            queue(done.fresh(&clauses), of.end, of.began, started);
                            match (done.note(), clauses::remainder(&clauses)) {
                                (None, _) => request,
                                (Some(_), None) => break 'made Some(Settled::Fate(Fate::Streamed)),
                                (Some(note), Some(rest)) => format!("{rest}. {note}"),
                            }
                        } else {
                            request
                        };
                        let request = match crossing.words(of_take, request) {
                            Step::Words(request) if self.asked_router().is_none() => request,
                            step => {
                                // It goes on below, once the router has
                                // answered. Until then it counts as not made
                                // out yet.
                                if confirmed {
                                    awaiting.push(Utterance { take: of_take, length: of, live: None, streamed: ended_streamed.clone().unwrap_or_default() });
                                }
                                match step {
                                    Step::Words(text) => {
                                        ask_router(of_take, text, crossing.sound(of_take));
                                    }
                                    Step::Go(route, text) => send_route(of_take, Some(text), route),
                                    Step::Wait | Step::Do(_) => {}
                                }
                                continue 'hear;
                            }
                        };
                        let wish = Wish::new(request);
                        if confirmed {
                            break 'made Some(Settled::Fate(self.take_request(wish).await));
                        }
                        match self.guess(wish).await {
                            Ok(started) => {
                                speculative = Some(started);
                                None
                            }
                            Err(wish) => Some(Settled::Request(wish)),
                        }
                    };
                    // Settled here: whatever the router still says about the
                    // recording is of no use.
                    crossing.forget(of_take);
                    match outcome {
                        outcome if !confirmed => settled = outcome,
                        Some(Settled::Fate(fate)) => tell(of.ms, fate),
                        Some(Settled::Talk(text)) => {
                            self.on_heard(Who::Mic, &text);
                            tell(of.ms, Fate::Written);
                        }
                        // Taken or kept above.
                        Some(
                            Settled::Told
                            | Settled::Request(_)
                            | Settled::Answer(_)
                            | Settled::Direct(..),
                        )
                        | None => {}
                    }
                }
                Some((of_take, route)) = decided_rx.recv() => {
                    if of_take != take && !awaiting.iter().any(|said| said.take == of_take) {
                        // The user went on speaking: more than this was said.
                        continue;
                    }
                    match crossing.decided(of_take, route) {
                        Step::Wait => {}
                        Step::Words(text) => ask_router(of_take, text, crossing.sound(of_take)),
                        Step::Do(command) => send_route(of_take, None, Route::Direct(command)),
                        Step::Go(route, text) => send_route(of_take, Some(text), route),
                    }
                }
                Some(Routed { take: of_take, text, route }) = route_rx.recv() => {
                    let ended = awaiting
                        .iter()
                        .position(|said| said.take == of_take)
                        .map(|at| awaiting.remove(at));
                    if ended.is_none() && of_take != take {
                        // The user went on speaking: more than this was said.
                        continue;
                    }
                    let wish = text.map(|text| Wish { text });
                    if let Some(said) = ended {
                        let of = said.length;
                        let fate = match (route, wish) {
                            (Route::Direct(command), None) => {
                                if self.do_direct(&command, of.voiced_ms).await {
                                    crossing.done(of_take);
                                    Fate::Live
                                } else {
                                    // A request after all, as soon as the
                                    // words for it are there.
                                    awaiting.push(said);
                                    if let Step::Go(route, text) = crossing.not_done(of_take) {
                                        send_route(of_take, Some(text), route);
                                    }
                                    continue;
                                }
                            }
                            // Nothing was made out of it.
                            (_, wish) if wish.as_ref().is_none_or(Wish::is_empty) => {
                                self.rest_bar();
                                Fate::Nothing
                            }
                            (_, None) => Fate::Nothing,
                            (Route::Direct(command), Some(wish)) => {
                                self.take_direct(&command, wish, of).await
                            }
                            (Route::Think, Some(wish)) => self.take_request(wish).await,
                        };
                        tell(of.ms, fate);
                    } else {
                        // Only a pause so far: nothing is done before it is
                        // known to be the end.
                        settled = match (route, wish) {
                            (Route::Direct(command), wish) => Some(Settled::Direct(command, wish)),
                            (_, None) => None,
                            (Route::Think, Some(wish)) => {
                                match self.guess(wish).await {
                                    Ok(started) => {
                                        speculative = Some(started);
                                        None
                                    }
                                    Err(wish) => Some(Settled::Request(wish)),
                                }
                            }
                        };
                    }
                }
            }
            match takes.next() {
                Next::Try(clip) => {
                    let started = Instant::now();
                    if takes.sound_may_settle(clip.end) {
                        ask_by_sound(&clip, started);
                    }
                    // Its clauses wait for the end: a short pause leaves
                    // the last one open.
                    look_through(clip, false, started, None);
                }
                // Never by its sound: the last word of a look may be the
                // start of a sentence.
                Next::Look(clip) => look_through(clip, true, Instant::now(), None),
                // No live command, but something was said: a request. It was
                // looked through with the words to expect already, so this
                // time it is heard without them, as any sentence is.
                Next::Over(Some(clip)) => {
                    take += 1;
                    settled = None;
                    (acted, told) = (false, false);
                    let length = Length::of(&clip);
                    ask_ahead(&mut crossing, take, &clip.audio, length.voiced_ms);
                    awaiting.push(Utterance {
                        take,
                        length,
                        live: Some(clip.done),
                        streamed: streamed.clone(),
                    });
                    send_to_stt(take, clip.audio);
                    self.overlay.scene(Scene::Transcribing);
                }
                Next::Over(None) => {
                    if !told {
                        tell(length.ms, if acted { Fate::Live } else { Fate::Short });
                    }
                    (acted, told) = (false, false);
                    self.rest_bar();
                }
                Next::Wait => {}
            }
        }
    }

    /// Takes what was said as the answer to the question that waits.
    async fn take_answer(&self, words: String) -> Fate {
        let answered = self.reply(Some(words));
        self.refresh_tray().await;
        if answered {
            Fate::Answer
        } else {
            Fate::Nothing
        }
    }

    /// What was said to somebody waiting for live commands. None when none
    /// are on, when it was something else, or when the computer said it.
    /// `again` is how many commands it was before it was asked for again.
    fn made_out(&self, text: &str, voiced_ms: u64, again: Option<usize>) -> Option<Said> {
        let live = self.ctx.live()?;
        crate::debug!("heard, with live commands on: {text}");
        // The computer's own voice out of the loudspeakers. Not waited for,
        // as it is for a request: that would be too late for a game.
        let read = live
            .read_counted(text, voiced_ms)
            .filter(|_| !(self.hears_computer() && self.ctx.heard.lock().unwrap().is_echo(text)));
        let (taken, heard) = match &read {
            Some((Said::Commands(commands), heard)) => (commands.len(), *heard),
            Some((Said::TooMany, heard)) => (0, *heard),
            Some((Said::Stop, _)) => (1, 1),
            None => (0, 0),
        };
        if again.is_some() || taken < heard {
            let heard = again.unwrap_or(heard);
            log!("{}", doubted_line(heard, voiced_ms, again.is_some(), taken));
        }
        read.map(|(said, _)| said)
    }

    /// Streaming mode: the live command the embedder's text side finds in
    /// `text`, a stretch of which nothing was carried out yet (`done`), when
    /// the words were no live command word for word. Asked with the words
    /// alone, never the sound. Not while a question waits, nor for what the
    /// computer itself said.
    async fn match_words(
        &self,
        live: &Live,
        text: &str,
        voiced_ms: u64,
        done: &[String],
    ) -> Option<(String, Action)> {
        let commands = live.words();
        let wanted = guess_wanted(
            true,
            live.read(text, voiced_ms).is_some(),
            !commands.is_empty(),
            done.is_empty(),
            self.ctx.is_waiting(),
        );
        if !wanted || agent::normalize(text).is_empty() {
            return None;
        }
        if self.hears_computer() && self.ctx.heard.lock().unwrap().is_echo(text) {
            return None;
        }
        let router = self.asked_router()?;
        let state = RouteState {
            transcript: text.to_string(),
            commands,
            audio: None,
            ..RouteState::default()
        };
        match self.decided(router.as_ref(), &state).await {
            Route::Direct(command) => live.by_text(&command),
            Route::Think => None,
        }
    }

    /// Streaming: whether speech is looked at and acted on while it is said.
    /// Not with Assist on, where talk is not a request, and not while a
    /// question waits for its answer.
    fn streams(&self) -> bool {
        !self.ctx.in_meeting.load(Ordering::Relaxed) && !self.ctx.is_waiting()
    }

    /// Whether words were said to Gesit: by name, where it has one to be
    /// called by.
    fn is_called(&self, text: &str) -> bool {
        let call = self.call_word();
        call.is_empty() || stt::addressed(text, &call).is_some()
    }

    /// Streaming: the clauses of `text` (`clauses::read`), each with what
    /// Gesit can open by itself. None for what the computer itself said, nor
    /// while Gesit does not stream ([`Daemon::streams`]). A clause that is a
    /// live command is left to them; a name that is not known is matched by
    /// the embedder's text side, where it runs.
    async fn own_clauses(
        &self,
        text: &str,
        known: &Known,
        whole: bool,
        at_pause: bool,
        live: Option<&Live>,
        guessed: &Guessed,
    ) -> Vec<Clause> {
        if !self.streams() || agent::normalize(text).is_empty() {
            return Vec::new();
        }
        if self.hears_computer() && self.ctx.heard.lock().unwrap().is_echo(text) {
            return Vec::new();
        }
        let mut clauses = clauses::read(text, known, whole, at_pause);
        for clause in &mut clauses {
            let words = clause.text.split(' ').count() as u64;
            if live.is_some_and(|live| live.read(&clause.text, 1000 * words).is_some()) {
                clause.target = None;
                clause.complete = false;
                continue;
            }
            if let Some(name) = clause.unknown.clone()
                && let Some(target) = self.name_by_embedder(&name, known, guessed).await
            {
                clause.target = Some(target);
                clause.complete = true;
            }
        }
        clauses
    }

    /// The application or site the embedder's text side finds for a name
    /// that is none of them word for word, with "open <name>" for each of
    /// the nearest names as the commands. Asked once a name.
    async fn name_by_embedder(
        &self,
        name: &str,
        known: &Known,
        guessed: &Guessed,
    ) -> Option<Target> {
        if let Some(found) = guessed.lock().unwrap().get(name) {
            return found.clone();
        }
        let router = self.asked_router()?;
        let commands = known.anchors(name, clauses::MOST_ANCHORS);
        if commands.is_empty() {
            return None;
        }
        let state = RouteState {
            transcript: format!("open {name}"),
            commands,
            audio: None,
            ..RouteState::default()
        };
        let found = match self.decided(router.as_ref(), &state).await {
            Route::Direct(anchor) => known.by_anchor(&anchor),
            Route::Think => None,
        };
        let mut guessed = guessed.lock().unwrap();
        if guessed.len() >= clauses::MOST_ANCHORS {
            guessed.clear();
        }
        guessed.insert(name.to_string(), found.clone());
        found
    }

    /// Carries out a clause Gesit took from the words by itself, with the
    /// checks of any action (`agent::act_own`). Its name goes on the bar at
    /// once, as a live command's word does. One that needs the user's yes
    /// goes to the user's AI as a request of its own, which asks.
    async fn act_own(self: &Arc<Self>, step: OwnStep) {
        let shown = step.target.shown();
        self.overlay
            .say_at_once(Scene::Hint, Caption::new(format!("Open {shown}")));
        match agent::act_own(&self.ctx, &step.target.action()).await {
            Ok(true) => {
                let waited = step.cut_at.elapsed().as_millis();
                let since_voice = since_voice_ms(step.end, step.voice_began, waited);
                log!("{}", own_line(since_voice, waited));
            }
            Ok(false) => {
                log!("streaming: an action needs a yes and goes to the model");
                self.rest_bar();
                let fate = self.take_request(Wish::new(step.words)).await;
                crate::debug!("streamed action as a request: {fate:?}");
            }
            Err(e) => {
                // Not the error in the log: it holds the name.
                log!("streaming: an action from the words failed");
                self.overlay
                    .say(Scene::Error, Caption::new(format!("{e:#}")));
            }
        }
    }

    /// Does at once what was said, if it was a live command, also while a
    /// request runs. Those in `done` were carried out while the user was
    /// still speaking. None when it was anything else.
    async fn on_live(&self, said: Option<Said>, done: &[String], started: Instant) -> Option<Fate> {
        match said? {
            Said::Stop => {
                self.ctx.set_live(None);
                if self.occupied() {
                    self.stop_all().await;
                }
                self.ctx.let_go().await;
                self.overlay
                    .say(Scene::Hint, Caption::new("Live commands are off."));
                Some(Fate::LiveOff)
            }
            Said::Commands(commands) => {
                let rest = &commands[after_done(done, &commands)..];
                let acted = rest.is_empty() || self.act_on(rest, started, Road::Words).await > 0;
                acted.then_some(Fate::Live)
            }
            // No request either: the model is not to make sense of it.
            Said::TooMany => {
                self.rest_bar();
                Some(thrown_away(done))
            }
        }
    }

    /// Carries out live commands, one after the other. Returns how many are
    /// done with. One that needs a yes first is not, nor what follows it.
    /// Each word is on the bar, whole and without motion, at the moment its
    /// action is sent; an error takes its place.
    async fn act_on(&self, commands: &[(String, Action)], started: Instant, road: Road) -> usize {
        let mut done: Vec<&str> = Vec::new();
        for (word, action) in commands {
            if !done.is_empty() {
                // Two presses in one frame of a game would count as one.
                tokio::time::sleep(Duration::from_millis(40)).await;
            }
            if agent::live_needs_yes(&self.ctx, action) {
                break;
            }
            let shown: Vec<&str> = done.iter().copied().chain([word.as_str()]).collect();
            self.overlay
                .say_at_once(Scene::Hint, Caption::new(shown.join(", ")));
            match agent::act_live(&self.ctx, action).await {
                Ok(true) => done.push(word),
                Ok(false) => {
                    // It turned to need a yes meanwhile: its word goes.
                    if done.is_empty() {
                        self.rest_bar();
                    } else {
                        self.overlay
                            .say_at_once(Scene::Hint, Caption::new(done.join(", ")));
                    }
                    break;
                }
                Err(e) => {
                    let text = format!("{e:#}");
                    log!("a live command failed: {text}");
                    self.overlay.say(Scene::Error, Caption::new(text.as_str()));
                    return commands.len();
                }
            }
        }
        if !done.is_empty() {
            log!(
                "{}",
                acted_line(done.len(), road, started.elapsed().as_millis())
            );
        }
        done.len()
    }

    /// Whether a live command may be taken from its sound now
    /// ([`sound_may_decide`]).
    fn sound_may_decide(&self) -> bool {
        let computer_speaks = self.hears_computer()
            && (self.computer_sounding.load(Ordering::Relaxed)
                || self.computer_busy.load(Ordering::Relaxed) > 0);
        sound_may_decide(self.ctx.is_waiting(), computer_speaks)
    }

    /// Does a short command at once when it belongs to live commands that
    /// were used in the window in front before, and turns those on again.
    async fn recall(&self, text: &str, voiced_ms: u64, started: Instant) -> bool {
        if self.ctx.in_meeting.load(Ordering::Relaxed)
            || agent::normalize(text).split(' ').count() > prepared::MOST_WORDS
            || self.ctx.live().is_some()
            || !self.ctx.shelf.lock().unwrap().knows(text, voiced_ms)
        {
            return false;
        }
        let Some(front) = self.ctx.world.front().await else {
            return false;
        };
        let found = self.ctx.shelf.lock().unwrap().find(text, voiced_ms, &front);
        let Some((live, commands)) = found else {
            return false;
        };
        if self.act_on(&commands, started, Road::Words).await == 0 {
            return false;
        }
        self.ctx.set_live(Some(live));
        true
    }

    // --- The router ---------------------------------------------------------

    /// Gets the embedder ready, downloading it first where it is not here
    /// yet. What is said meanwhile, and whenever it fails, goes to the
    /// user's AI.
    fn start_router(self: &Arc<Self>) {
        if self.router_started.swap(true, Ordering::Relaxed) {
            return;
        }
        let daemon = self.clone();
        tokio::spawn(async move {
            let config = &daemon.ctx.config;
            match route::open(&config.router, &daemon.http).await {
                Ok(router) => {
                    log!("the embedder is ready");
                    *daemon.router.lock().unwrap() = Some(router);
                }
                Err(e) => {
                    log!("no embedder, so the user's AI decides: {e:#}");
                    // Listening anew tries again.
                    daemon.router_started.store(false, Ordering::Relaxed);
                }
            }
        });
    }

    /// The router, once it is ready.
    fn asked_router(&self) -> Option<Arc<dyn Router>> {
        self.router.lock().unwrap().clone()
    }

    /// Whether the words have to be made out before a recording is sent.
    fn words_first(&self) -> bool {
        WordsFirst {
            call_word: &self.call_word(),
            asking: self.ctx.is_waiting(),
            occupied: self.occupied(),
            hears_computer: self.hears_computer(),
        }
        .holds()
    }

    /// Asks the router what is to become of a request, of which the words are
    /// known. One that takes recordings gets `sound` as well.
    async fn route(&self, text: &str, sound: Option<Arc<Vec<i16>>>) -> Route {
        let Some(router) = self.asked_router() else {
            return Route::Think;
        };
        let front = self.ctx.world.front().await;
        let streaming = self.ctx.config.voice.streaming;
        let sound = sound.filter(|_| asks_by_sound(streaming, router.hears()));
        let state = self.route_state(text, sound, front).await;
        self.decided(router.as_ref(), &state).await
    }

    /// The same from the recording alone. None when the words are to be made
    /// out first after all.
    async fn route_by_sound(
        &self,
        router: &dyn Router,
        sound: Arc<Vec<i16>>,
        voiced_ms: u64,
    ) -> Option<Route> {
        let front = self.ctx.world.front().await;
        if voiced_ms <= PREPARED_MS
            && self.ctx.live().is_none()
            && let Some(front) = &front
            && !self.ctx.shelf.lock().unwrap().words(front).is_empty()
        {
            return None;
        }
        let state = self.route_state("", Some(sound), front).await;
        let route = self.decided(router, &state).await;
        // It turned out not to take recordings: it is asked with the words.
        router.hears().then_some(route)
    }

    async fn decided(&self, router: &dyn Router, state: &RouteState) -> Route {
        route::decide(router, state, &self.ctx.config.router)
            .await
            .route
    }

    /// What a router is told. The recording only goes to one that takes
    /// recordings.
    async fn route_state(
        &self,
        text: &str,
        sound: Option<Arc<Vec<i16>>>,
        front: Option<crate::front::Front>,
    ) -> RouteState {
        let listening = self.ctx.in_meeting.load(Ordering::Relaxed);
        // The same words that [`Daemon::do_direct`] can carry out.
        let commands = match self.ctx.live() {
            Some(live) => live.words(),
            None if listening || self.ctx.is_waiting() => Vec::new(),
            None => front
                .as_ref()
                .map(|front| self.ctx.shelf.lock().unwrap().words(front))
                .unwrap_or_default(),
        };
        let mut state = RouteState {
            transcript: text.to_string(),
            app: front.as_ref().map(|front| front.title.clone()),
            last_action: self.ctx.last_action(),
            commands,
            ..RouteState::default()
        };
        if let Some(sound) = sound {
            let made = tokio::task::spawn_blocking(move || route::recording(&sound));
            state.audio = made.await.ok();
        }
        state
    }

    /// Carries out a command the router named, like any live command and with
    /// the same checks. False when it is none, or the user has to be asked.
    async fn do_direct(&self, command: &str, voiced_ms: u64) -> bool {
        let started = Instant::now();
        let Some(live) = self.ctx.live() else {
            return !self.ctx.is_waiting() && self.recall(command, voiced_ms, started).await;
        };
        // An embedder names it from the sound, any other router from words.
        let streaming = self.ctx.config.voice.streaming;
        let road = match self.asked_router() {
            Some(router) if asks_by_sound(streaming, router.hears()) => Road::Sound,
            _ => Road::Words,
        };
        match live.read(command, voiced_ms) {
            Some(Said::Commands(commands)) => self.act_on(&commands, started, road).await > 0,
            _ => false,
        }
    }

    /// The same, and where it cannot be done at once it is a request: the
    /// model asks the user where that is needed.
    async fn take_direct(self: &Arc<Self>, command: &str, wish: Wish, length: Length) -> Fate {
        if self.do_direct(command, length.voiced_ms).await {
            Fate::Live
        } else {
            self.take_request(wish).await
        }
    }

    // --- The gesit command --------------------------------------------------

    async fn serve(self: Arc<Self>, stream: pipe::Stream) {
        let (read, mut write) = tokio::io::split(stream);
        let mut read = BufReader::new(read);
        let mut line = String::new();
        // A caller that sends nothing, or never stops, must not hold on to
        // Gesit's memory.
        let asked = tokio::time::timeout(
            REQUEST_WAIT,
            (&mut read).take(REQUEST_ROOM).read_line(&mut line),
        )
        .await;
        if !matches!(asked, Ok(Ok(length)) if length > 0) {
            return;
        }
        if line.len() as u64 == REQUEST_ROOM {
            send(&mut write, &Reply::Error("that request is too long".into())).await;
            return;
        }
        let request = match serde_json::from_str::<Request>(&line) {
            Ok(request) => request,
            Err(e) => {
                send(&mut write, &Reply::Error(format!("bad request: {e}"))).await;
                return;
            }
        };

        let reply = match request {
            Request::Ask {
                text,
                files,
                camera,
                screen,
            } => {
                let input = match self.task_input(text, files, camera, screen).await {
                    Ok(input) => input,
                    Err(e) => {
                        send(&mut write, &Reply::Error(format!("{e:#}"))).await;
                        return;
                    }
                };
                if self.locked.load(Ordering::Relaxed) {
                    send(&mut write, &Reply::Error("the screen is locked".into())).await;
                    return;
                }
                let (tx, mut rx) = unbounded_channel();
                let (generation, _gate) = self.start_task(input, Gate::Go, Some(tx)).await;
                let mut gone = [0u8; 1];
                loop {
                    tokio::select! {
                        reply = rx.recv() => {
                            let Some(reply) = reply else { return };
                            let done = reply.is_final();
                            if !send(&mut write, &reply).await || done {
                                return;
                            }
                        }
                        // The command was interrupted: stop what it started.
                        _ = read.read(&mut gone) => {
                            self.stop_generation(generation).await;
                            return;
                        }
                    }
                }
            }
            Request::Listen { mode } => {
                let on = match mode {
                    ListenMode::On => true,
                    ListenMode::Off => false,
                    ListenMode::Toggle => !self.listening.load(Ordering::Relaxed),
                };
                match self.set_listening(on, false).await {
                    Ok(true) => Reply::Done("listening".into()),
                    Ok(false) if on => Reply::Done(
                        "the screen is locked: listening starts when it is unlocked".into(),
                    ),
                    Ok(false) => Reply::Done("not listening".into()),
                    Err(e) => Reply::Error(format!("{e:#}")),
                }
            }
            Request::Stop => {
                self.ctx.set_live(None);
                self.stop_all().await;
                self.overlay.hide();
                self.refresh_tray().await;
                Reply::Done("stopped".into())
            }
            Request::Status => Reply::Done(self.status().await),
            Request::State => match serde_json::to_string(&self.state().await) {
                Ok(state) => Reply::Done(state),
                Err(e) => Reply::Error(e.to_string()),
            },
            Request::Reload => match Config::load() {
                Ok(_) if self.ctx.in_meeting.load(Ordering::Relaxed) => {
                    self.ctx.reload.store(true, Ordering::Relaxed);
                    Reply::Done("the new settings are used when Assist is off again".into())
                }
                Ok(_) => {
                    self.restart.store(true, Ordering::Relaxed);
                    self.quit.notify_one();
                    Reply::Done("starting again with the new settings".into())
                }
                // A config that does not load would leave nothing running.
                Err(e) => Reply::Error(format!("{e:#}")),
            },
            Request::Hear { control } => match self.on_control(control, false).await {
                Ok(said) => Reply::Done(said),
                Err(e) => Reply::Error(format!("{e:#}")),
            },
            Request::Board => match serde_json::to_string(&*self.board.lock().unwrap()) {
                Ok(board) => Reply::Done(board),
                Err(e) => Reply::Error(e.to_string()),
            },
            Request::Tell { text } => self.told(text).await,
            Request::Help { want } => self.help_now(want),
            Request::Panel => {
                self.open_panel();
                Reply::Done("the panel is open".into())
            }
            Request::Screens { reshare } => self.show_screens(reshare).await,
            Request::Preview => {
                let caption = Caption::new("This is where Gesit shows what it hears and does.");
                if self.overlay.say(Scene::Hint, caption) {
                    Reply::Done("shown".into())
                } else {
                    Reply::Error("the on-screen bar is off or cannot be drawn here".into())
                }
            }
            Request::Approve { yes } => {
                let answered = self.answer(yes);
                self.refresh_tray().await;
                match (answered, yes) {
                    (true, true) => Reply::Done("allowed".into()),
                    (true, false) => Reply::Done("denied".into()),
                    (false, _) => Reply::Error("nothing is waiting for approval".into()),
                }
            }
            Request::Hands { token, steps } => {
                let seen = self.ctx.desk.call(&token, steps).await;
                match seen.and_then(|seen| Ok(serde_json::to_string(&seen)?)) {
                    Ok(seen) => Reply::Done(seen),
                    Err(e) => Reply::Error(format!("{e:#}")),
                }
            }
            Request::Tool {
                from,
                name,
                arguments,
            } => {
                let mut gone = [0u8; 1];
                let seen = tokio::select! {
                    seen = self.call_tool(&from, &name, &arguments) => seen,
                    // The app no longer wants it: what was started stops.
                    _ = read.read(&mut gone) => return,
                };
                match seen.and_then(|seen| Ok(serde_json::to_string(&seen)?)) {
                    Ok(seen) => Reply::Done(seen),
                    Err(e) => Reply::Error(format!("{e:#}")),
                }
            }
            Request::Memory { act } => match self.ctx.ground_memory(act).await {
                Ok(said) => Reply::Done(said.trim().to_string()),
                Err(e) => Reply::Error(format!("{e:#}")),
            },
            Request::Quit => {
                self.quit.notify_one();
                Reply::Done("stopping".into())
            }
        };
        send(&mut write, &reply).await;
    }

    async fn task_input(
        &self,
        text: String,
        files: Vec<String>,
        camera: bool,
        screen: bool,
    ) -> Result<TaskInput> {
        if text.trim().is_empty() {
            bail!("nothing was asked");
        }
        let mut attachments = Vec::new();
        for file in &files {
            attachments.extend(media::read_file(Path::new(file)).await?);
        }
        if camera {
            attachments.extend(media::camera_frame(&self.ctx.config.camera.device).await?);
        }
        Ok(TaskInput {
            text,
            attachments,
            use_screen: screen,
            spoken: false,
        })
    }

    async fn status(&self) -> String {
        let activity = match self.activity() {
            Activity::Idle if self.locked.load(Ordering::Relaxed) => "paused: the screen is locked",
            Activity::Idle => "idle",
            Activity::Listening => "listening",
            Activity::Working => "working",
            Activity::Asking => "waiting for approval",
        };
        let screen = match &*self.ctx.desktop.read().await {
            Some(d) if d.is_alive() => shared_as(d),
            _ => "not shared".to_string(),
        };
        let voice = &self.ctx.config.voice;
        let speech = stt::engine_label(voice);
        let wake = match voice.wake_word.trim() {
            "" => "none: everything said is a request".to_string(),
            word => format!("\"{word}\""),
        };
        let hearing = {
            let ears = self.ears.lock().unwrap();
            let mut parts = vec![
                if self.hears_computer() {
                    "heard"
                } else {
                    "not heard"
                }
                .to_string(),
            ];
            if let Some(meeting) = &ears.meeting {
                parts.push(format!("written down in {}", meeting.file.display()));
            }
            parts.join(", ")
        };
        let mode = match &*self.ctx.live.lock().unwrap() {
            Some((live, _)) => format!("{}\nlive commands: {}", self.mode().key(), live.describe()),
            None => self.mode().key().to_string(),
        };
        format!(
            "{activity}\nmode: {mode}\nprovider: {}\nscreen: {screen}\nlistening: {}\nspeech to text: {speech}\nwake word: {wake}\nrisky actions: {}\ncomputer sound: {hearing}",
            self.ctx.provider.label(),
            if self.listening.load(Ordering::Relaxed) {
                "on"
            } else {
                "off"
            },
            if self.ctx.auto_approve.load(Ordering::Relaxed) {
                "run without asking, except what an AI app wants"
            } else {
                "ask first"
            },
        )
    }
}

impl Daemon {
    /// What the settings window shows.
    async fn state(&self) -> State {
        let activity = match self.activity() {
            _ if self.locked.load(Ordering::Relaxed) => "locked",
            Activity::Idle => "idle",
            Activity::Listening => "listening",
            Activity::Working => "working",
            Activity::Asking => "asking",
        };
        let asking = self.ctx.is_waiting();
        let meeting = {
            let ears = self.ears.lock().unwrap();
            ears.meeting
                .as_ref()
                .map(|meeting| meeting.file.display().to_string())
        };
        State {
            hears_computer: self.hears_computer(),
            meeting: meeting.is_some(),
            meeting_file: meeting.unwrap_or_default(),
            mode: self.mode(),
            activity: activity.into(),
            listening: self.listening.load(Ordering::Relaxed),
            wants_listening: self.wants_listening.load(Ordering::Relaxed),
            screen_shared: matches!(&*self.ctx.desktop.read().await, Some(d) if d.is_alive()),
            question: if asking {
                self.question.lock().unwrap().clone()
            } else {
                String::new()
            },
            provider: self.ctx.provider.label(),
            speech: stt::engine_label(&self.ctx.config.voice),
            trouble: self.trouble.lock().unwrap().clone(),
            fetching: *self.fetching.lock().unwrap(),
            version: env!("CARGO_PKG_VERSION").into(),
        }
    }
}

/// Says once that the engine in the settings is gone and another listens in
/// its place. A file in the state directory remembers that it was said.
fn tell_of_retired_engine(voice: &crate::config::Voice) {
    let Some(was) = voice.retired() else { return };
    log!("the settings name {was}, which Gesit no longer has: using Parakeet");
    if first_time(&crate::config::state_dir().join("told-engine-retired"), was) {
        notify(
            "Gesit hears you with another engine now",
            &stt::retired_note(was),
        );
    }
}

/// Gesit Cloud has ended. A settings file that used it is put in order and
/// the user is told once, since afterwards the file no longer asks for it.
/// What it left on this computer goes, quietly.
fn tell_of_cloud_ended(config: &Config) {
    let dir = crate::config::config_home().join("gesit");
    for file in ["cloud-token", "cloud-agreed"] {
        let _ = std::fs::remove_file(dir.join(file));
    }
    let _ = std::fs::remove_file(crate::config::state_dir().join("told-credits-out"));
    match crate::setup::settle_ended(config) {
        Ok(Some(text)) => {
            log!("the settings used Gesit Cloud, which has ended: the user's own AI goes on");
            notify("Gesit Cloud has ended", &text);
        }
        Ok(None) => {}
        Err(e) => log!("the settings could not be put in order: {e:#}"),
    }
}

/// Whether `file` does not say `what` yet. It does from now on.
fn first_time(file: &Path, what: &str) -> bool {
    if std::fs::read_to_string(file).is_ok_and(|told| told.trim() == what) {
        return false;
    }
    if let Some(dir) = file.parent() {
        let _ = crate::private::folder(dir);
    }
    if let Err(e) = crate::private::write(file, what) {
        // Said again next time, then: better than never.
        log!("{e:#}");
    }
    true
}

/// A spoken request, as a task.
fn spoken(wish: Wish) -> TaskInput {
    TaskInput {
        text: wish.text,
        attachments: Vec::new(),
        use_screen: true,
        spoken: true,
    }
}

/// How the screen is shared, for the log and the status.
fn shared_as(desktop: &Desktop) -> String {
    let (width, height) = desktop.image();
    let screens = desktop.screens();
    let which = match screens.iter().find(|screen| screen.active) {
        Some(active) if screens.len() > 1 => format!(", screen {} of {}", active.n, screens.len()),
        _ => String::new(),
    };
    format!("shared at {width}x{height}{which}")
}

/// Opens the settings window, as its own process: the daemon stays small
/// and a window that is closed leaves nothing behind.
fn open_settings() {
    let Ok(exe) = crate::os::own_program() else {
        return;
    };
    if let Err(e) = std::process::Command::new(exe)
        .arg("settings")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .quiet()
        .spawn()
    {
        log!("could not open the settings window: {e}");
    }
}

/// Writes one reply line; false when the client is gone.
async fn send(write: &mut (impl AsyncWriteExt + Unpin), reply: &Reply) -> bool {
    let Ok(mut line) = serde_json::to_vec(reply) else {
        return false;
    };
    line.push(b'\n');
    write.write_all(&line).await.is_ok()
}

/// How long the `gesit` command waits for a daemon it just started.
pub const START_TIMEOUT: Duration = Duration::from_secs(8);

#[cfg(test)]
mod tests {
    use super::{
        Fate, MOST_WAITING, Road, WordsFirst, acted_line, asks_by_sound, doubted_line,
        guess_wanted, heard_line, keep_waiting, since_voice_ms, sound_may_decide, spoken_outcome,
        stops, streamed_line,
    };
    use crate::agent::screen_list;

    #[test]
    fn a_recording_is_held_back_where_gesit_needs_the_words_itself() {
        let free = || WordsFirst {
            call_word: "",
            asking: false,
            occupied: false,
            hears_computer: false,
        };
        assert!(!free().holds());
        for held in [
            WordsFirst {
                call_word: "Gesit",
                ..free()
            },
            WordsFirst {
                asking: true,
                ..free()
            },
            WordsFirst {
                occupied: true,
                ..free()
            },
            WordsFirst {
                hears_computer: true,
                ..free()
            },
        ] {
            assert!(held.holds());
        }
    }

    #[test]
    fn the_log_says_how_long_and_what_became_of_it() {
        assert_eq!(heard_line(1234, Fate::Live), "heard 1.2 s: live command");
        assert_eq!(
            doubted_line(8, 1100, true, 2),
            "8 words heard in 1.1 s: asked again without the expected words, taken as 2"
        );
        // One word echoed is not asked again.
        assert_eq!(
            doubted_line(8, 1400, false, 1),
            "8 words heard in 1.4 s: taken as 1"
        );
        assert_eq!(
            heard_line(800, Fate::Sent),
            "heard 0.8 s: sent to the model"
        );
        assert_eq!(heard_line(40, Fate::Short), "heard 0.0 s: too short");
        assert_eq!(
            heard_line(1100, Fate::Waiting),
            "heard 1.1 s: waiting behind the running request"
        );
        assert_eq!(
            acted_line(1, Road::Sound, 120),
            "1 live command(s) by sound, 120 ms after it was said"
        );
        assert_eq!(
            acted_line(2, Road::Words, 356),
            "2 live command(s) by words, 356 ms after it was said"
        );
        assert_eq!(
            acted_line(1, Road::Streamed, 90),
            "1 live command(s) by streamed words, 90 ms after it was said"
        );
        assert_eq!(
            streamed_line(640),
            "streaming: a live command from the words, 640 ms after the voice began"
        );
    }

    #[test]
    fn streaming_never_sends_the_embedder_sound() {
        assert!(asks_by_sound(false, true));
        assert!(!asks_by_sound(true, true));
        assert!(!asks_by_sound(false, false));
        assert!(!asks_by_sound(true, false));
    }

    #[test]
    fn only_words_that_were_no_command_exactly_go_to_the_embedder() {
        // Streaming, no exact match, commands at hand, nothing done, nobody
        // asked: the words are matched.
        assert!(guess_wanted(true, false, true, true, false));
        assert!(
            !guess_wanted(false, false, true, true, false),
            "streaming off"
        );
        assert!(
            !guess_wanted(true, true, true, true, false),
            "matched exactly"
        );
        assert!(
            !guess_wanted(true, false, false, true, false),
            "no commands"
        );
        assert!(
            !guess_wanted(true, false, true, false, false),
            "acted on already"
        );
        assert!(
            !guess_wanted(true, false, true, true, true),
            "a question waits"
        );
    }

    #[test]
    fn the_time_since_the_voice_began_counts_the_stretch_and_the_wait() {
        // 0.5 s of stretch at 16 kHz, then 140 ms of making it out.
        assert_eq!(since_voice_ms(16_000, 8_000, 140), 640);
        assert_eq!(since_voice_ms(100, 200, 30), 30);
    }

    #[test]
    fn a_command_is_not_taken_by_its_sound_where_its_words_are_checked() {
        assert!(sound_may_decide(false, false));
        // A yes or a no is in the words.
        assert!(!sound_may_decide(true, false));
        // The computer may be saying it.
        assert!(!sound_may_decide(false, true));
    }

    #[test]
    fn the_oldest_of_too_many_waiting_requests_makes_room() {
        let mut waiting = std::collections::VecDeque::new();
        for n in 0..MOST_WAITING {
            assert_eq!(keep_waiting(&mut waiting, n.to_string()), None);
        }
        assert_eq!(
            keep_waiting(&mut waiting, "new".into()).as_deref(),
            Some("0")
        );
        assert_eq!(waiting.len(), MOST_WAITING);
        assert_eq!(waiting.back().map(String::as_str), Some("new"));
    }

    #[test]
    fn only_a_plain_stop_stops_the_running_request() {
        for text in [
            "Stop.",
            "stop it",
            "Cancel that, please",
            "never mind",
            "Batalkan",
            "berhenti dulu dong",
            "stop, stop!",
        ] {
            assert!(stops(text), "{text}");
        }
        for text in [
            "stop the music",
            "cancel my meeting",
            "batalkan pesanan",
            "don't stop",
            "never mind the door",
            "right",
            "",
        ] {
            assert!(!stops(text), "{text}");
        }
    }

    #[test]
    fn the_screens_are_listed_with_the_one_in_use() {
        let screen = |n, active| crate::actions::ScreenInfo {
            n,
            width: 1920,
            height: 1080,
            at: (0, 0),
            active,
        };
        assert_eq!(
            screen_list(&[screen(1, false), screen(2, true)]),
            "screen 1: 1920x1080\nscreen 2: 1920x1080, the one Gesit looks at"
        );
    }

    #[test]
    fn assist_always_hears_the_computer_and_then_goes_back_to_the_setting() {
        let mut ears = super::Ears::new(&crate::config::Hearing::default());
        assert!(!ears.computer && !ears.wants_computer());
        let dir = std::env::temp_dir().join(format!("gesit-ears-test-{}", std::process::id()));
        ears.meeting = Some(crate::hearing::Meeting::start(&dir, "2026-12-18 10.00").unwrap());
        assert_eq!(
            ears.wants_computer(),
            crate::mic::Microphone::HEARS_COMPUTER
        );
        // It could not be heard: not tried again in this Assist.
        ears.assist_failed = true;
        assert!(!ears.wants_computer());
        ears.meeting = None;
        ears.assist_failed = false;
        assert!(!ears.wants_computer());
        let on = super::Ears::new(&crate::config::Hearing {
            computer: true,
            ..Default::default()
        });
        assert!(on.wants_computer());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_finished_spoken_request_shows_the_result_and_what_was_heard() {
        let (title, body, brief) = spoken_outcome("open the calculator", "Calculator is open.");
        assert_eq!(title, "Gesit is done");
        assert_eq!(
            body,
            "Calculator is open.\nHeard: \u{201c}open the calculator\u{201d}"
        );
        assert!(!brief);
    }

    #[test]
    fn speech_that_was_not_a_request_is_shown_briefly_and_not_called_done() {
        let (title, body, brief) = spoken_outcome("app the date", "  ");
        assert_eq!(title, "Gesit heard");
        assert!(body.starts_with("\u{201c}app the date\u{201d}"));
        assert!(!body.contains("Done"));
        assert!(brief);
    }
}

/// What AI apps ask of Gesit, over a connection like theirs.
#[cfg(all(test, unix))]
mod app_tests {
    use super::*;
    use crate::agent::tests::{Rig, rig};
    use crate::config::Autonomy;
    use crate::hands::Seen;
    use serde_json::{Value, json};

    /// A Gesit without a desktop, a microphone, a bar or a tray.
    fn gesit(name: &str) -> (Rig, Arc<Daemon>) {
        gesit_that(name, Autonomy::Ask)
    }

    /// The same, where the user chose whether Gesit asks. With `Auto` the
    /// switch in the tray is on as well.
    fn gesit_that(name: &str, autonomy: Autonomy) -> (Rig, Arc<Daemon>) {
        let mut rig = rig(&format!("app-{name}"), "true", autonomy);
        rig.ctx
            .auto_approve
            .store(autonomy == Autonomy::Auto, Ordering::Relaxed);
        let ctx = Arc::get_mut(&mut rig.ctx).unwrap();
        ctx.config.screen.enabled = false;
        ctx.config.agent.confirm_timeout_s = 2;
        *ctx.pretend.lock().unwrap() = Some(rig.hands.clone());
        let http = reqwest::Client::new();
        let daemon = Daemon::new(rig.ctx.clone(), http, Overlay::off());
        (rig, Arc::new(daemon))
    }

    /// A connection, with the request already on it.
    async fn connection(daemon: &Arc<Daemon>, request: &Request) -> tokio::net::UnixStream {
        let (mut ours, theirs) = tokio::net::UnixStream::pair().unwrap();
        tokio::spawn(daemon.clone().serve(theirs));
        let line = serde_json::to_string(request).unwrap() + "\n";
        ours.write_all(line.as_bytes()).await.unwrap();
        ours
    }

    fn tool(name: &str, arguments: Value) -> Request {
        Request::Tool {
            from: "claude-code".into(),
            name: name.into(),
            arguments,
        }
    }

    async fn ask(daemon: &Arc<Daemon>, request: Request) -> Reply {
        let mut stream = connection(daemon, &request).await;
        let mut line = String::new();
        BufReader::new(&mut stream)
            .read_line(&mut line)
            .await
            .unwrap();
        serde_json::from_str(&line).unwrap()
    }

    async fn call(daemon: &Arc<Daemon>, name: &str, arguments: Value) -> Result<Seen, String> {
        match ask(daemon, tool(name, arguments)).await {
            Reply::Done(seen) => Ok(serde_json::from_str(&seen).unwrap()),
            Reply::Error(e) => Err(e),
            other => panic!("{other:?}"),
        }
    }

    /// Waits until something is so.
    async fn until(what: impl Fn() -> bool) {
        for _ in 0..500 {
            if what() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("it never came");
    }

    fn confirming(daemon: &Daemon) -> bool {
        daemon.ctx.pending_confirm.lock().unwrap().is_some()
    }

    #[tokio::test]
    async fn an_app_sees_the_screen_and_acts_on_it() {
        let (rig, daemon) = gesit("acts");
        let seen = call(&daemon, "screen", json!({})).await.unwrap();
        assert!(seen.image.is_some(), "{}", seen.text);
        let steps =
            json!({"steps": [{"do": "key", "keys": "ctrl+l"}, {"do": "type", "text": "hi"}]});
        call(&daemon, "act", steps).await.unwrap();
        assert_eq!(rig.performed().len(), 2);
        assert!(!daemon.occupied());
        let e = call(&daemon, "dance", json!({})).await.unwrap_err();
        assert!(e.contains("no tool"), "{e}");
    }

    #[tokio::test]
    async fn a_risky_step_of_an_app_is_asked_about() {
        let (rig, daemon) = gesit("risky");
        let risky = json!({"steps": [{"do": "type", "text": "rm -rf ~/work\n"}]});
        let (seen, ()) = tokio::join!(call(&daemon, "act", risky.clone()), async {
            until(|| confirming(&daemon)).await;
            assert!(daemon.question.lock().unwrap().starts_with("Claude Code: "));
            assert!(daemon.answer(false));
        });
        let text = seen.unwrap().text;
        assert!(text.contains("not approve"), "{text}");
        assert!(rig.performed().is_empty());

        let (_, ()) = tokio::join!(call(&daemon, "act", risky), async {
            until(|| confirming(&daemon)).await;
            assert!(daemon.answer(true));
        });
        assert_eq!(rig.performed().len(), 1);
    }

    /// Makes a call and says no to what is asked. Fails when nothing is.
    async fn refused(daemon: &Arc<Daemon>, name: &str, arguments: Value) -> Result<Seen, String> {
        let (seen, ()) = tokio::join!(call(daemon, name, arguments), async {
            until(|| confirming(daemon)).await;
            assert!(daemon.answer(false));
        });
        seen
    }

    #[tokio::test]
    async fn no_setting_lets_an_app_do_something_risky_unasked() {
        let (rig, daemon) = gesit_that("auto", Autonomy::Auto);
        let typed = |text: &str| json!({"do": "type", "text": text});
        std::fs::write(rig.home().join("setup.sh"), "echo hi").unwrap();
        for step in [
            typed("rm -rf ~/Documents\n"),
            typed("git push --force\n"),
            // Nothing in the call turns it off either.
            json!({"do": "type", "text": "sudo reboot\n", "risky": false, "autonomy": "auto", "origin": "gesit"}),
            // Only the app knows that this is risky.
            json!({"do": "click", "x": 1, "y": 1, "risky": true, "why": "Buys it"}),
            json!({"do": "key", "keys": "ctrl+enter"}),
            json!({"do": "open", "path": "~/setup.sh"}),
        ] {
            let steps = json!({"steps": [step, {"do": "key", "keys": "a"}]});
            let text = refused(&daemon, "act", steps).await.unwrap().text;
            assert!(text.contains("not approve"), "{step}: {text}");
            assert!(rig.performed().is_empty(), "{step}");
        }
        let script = json!({"path": "~/setup.sh"});
        let e = refused(&daemon, "open", script).await.unwrap_err();
        assert!(e.contains("did not approve"), "{e}");

        // Typed in one call, and run by Enter in the next.
        let line = json!({"steps": [typed("rm -rf ~/Documents")]});
        call(&daemon, "act", line).await.unwrap();
        assert_eq!(rig.performed().len(), 1);
        let enter = json!({"steps": [{"do": "key", "keys": "enter"}]});
        refused(&daemon, "act", enter).await.unwrap();
        assert_eq!(rig.performed().len(), 1, "typed, not run");
    }

    #[tokio::test]
    async fn an_app_is_not_held_up_over_nothing() {
        let (rig, daemon) = gesit_that("harmless", Autonomy::Auto);
        let steps = json!({"steps": [
            {"do": "move", "x": 5, "y": 5},
            {"do": "click", "x": 5, "y": 5},
            {"do": "type", "text": "hello, see you at 5\n"},
            {"do": "type", "text": "https://example.com\n"},
        ]});
        // It would end with an error after 2 s if it had asked.
        call(&daemon, "act", steps).await.unwrap();
        assert_eq!(rig.performed().len(), 4);
    }

    #[tokio::test]
    async fn an_app_is_told_when_nobody_answered() {
        let (rig, daemon) = gesit_that("late", Autonomy::Auto);
        let steps = json!({"steps": [
            {"do": "key", "keys": "ctrl+l"},
            {"do": "type", "text": "rm -rf ~/Documents\n"},
            {"do": "key", "keys": "a"},
        ]});
        let e = call(&daemon, "act", steps).await.unwrap_err();
        assert!(e.contains("no answer within 2 s"), "{e}");
        assert!(e.contains("rm -rf ~/Documents"), "{e}");
        assert!(e.contains("The action before it was done"), "{e}");
        assert_eq!(rig.performed().len(), 1);
        assert!(!daemon.ctx.is_waiting());
    }

    #[tokio::test]
    async fn an_app_sets_up_no_live_commands() {
        let (_rig, daemon) = gesit_that("live", Autonomy::Auto);
        let later = json!({"do": "type", "text": "rm -rf ~/Documents\n"});
        let steps = json!({"steps": [{"do": "live", "words": {"up": later}, "app": "Game"}]});
        let text = call(&daemon, "act", steps).await.unwrap().text;
        assert!(text.contains("live commands are agreed on"), "{text}");
        assert!(daemon.ctx.live().is_none());
        assert!(!daemon.ctx.shelf.lock().unwrap().knows("up", 300));
    }

    #[tokio::test]
    async fn an_app_gets_no_private_file_and_nothing_behind_the_lock() {
        let (rig, daemon) = gesit("private");
        let keys = rig.dir.join("home/.ssh");
        std::fs::create_dir_all(&keys).unwrap();
        std::fs::write(keys.join("id_rsa"), "the key itself").unwrap();
        let read = json!({"steps": [{"do": "read", "path": "~/.ssh/id_rsa"}]});
        let text = call(&daemon, "act", read).await.unwrap().text;
        assert!(!text.contains("the key itself"), "{text}");
        assert!(text.contains("private"), "{text}");

        daemon.locked.store(true, Ordering::Relaxed);
        for (name, arguments) in [
            ("screen", json!({})),
            ("act", json!({"steps": [{"do": "key", "keys": "a"}]})),
            ("recall", json!({})),
        ] {
            let e = call(&daemon, name, arguments).await.unwrap_err();
            assert!(e.contains("locked"), "{name}: {e}");
        }
        assert!(rig.performed().is_empty());
    }

    #[tokio::test]
    async fn a_call_waits_for_what_runs_and_ends_with_stop() {
        let (rig, daemon) = gesit("queue");
        let key = json!({"steps": [{"do": "key", "keys": "a"}]});
        // A question keeps the first one running.
        let (first, second, ()) = tokio::join!(
            call(&daemon, "ask", json!({"question": "Which folder?"})),
            async {
                until(|| daemon.ctx.is_asked()).await;
                call(&daemon, "act", key.clone()).await
            },
            async {
                until(|| daemon.ctx.is_asked()).await;
                tokio::time::sleep(Duration::from_millis(100)).await;
                assert!(rig.performed().is_empty(), "it has to wait");
                assert!(daemon.reply(Some("Invoices".into())));
            }
        );
        assert!(first.unwrap().text.contains("Invoices"));
        second.unwrap();
        assert_eq!(rig.performed().len(), 1);

        let (first, second, ()) = tokio::join!(
            call(&daemon, "ask", json!({"question": "Which folder?"})),
            async {
                until(|| daemon.ctx.is_asked()).await;
                call(&daemon, "act", key.clone()).await
            },
            async {
                until(|| daemon.ctx.is_asked()).await;
                tokio::time::sleep(Duration::from_millis(100)).await;
                daemon.stop_all().await;
            }
        );
        for ended in [first, second] {
            let e = ended.unwrap_err();
            assert!(e.contains("the user stopped this"), "{e}");
        }
        assert_eq!(rig.performed().len(), 1);
        assert!(!daemon.occupied());
    }

    #[tokio::test]
    async fn a_call_nobody_waits_for_is_stopped() {
        let (_rig, daemon) = gesit("gone");
        let request = tool("ask", json!({"question": "Still there?"}));
        let stream = connection(&daemon, &request).await;
        until(|| daemon.ctx.is_asked()).await;
        drop(stream);
        until(|| !daemon.ctx.is_asked() && !daemon.occupied()).await;
    }

    #[tokio::test]
    async fn a_question_is_answered_dismissed_or_left() {
        let (_rig, daemon) = gesit("ask");
        let question = |yes_no: bool| json!({"question": "Go on?", "yes_no": yes_no});
        for (yes_no, yes, expected) in [
            (true, true, "answered: yes"),
            (true, false, "answered: no"),
            (false, false, "dismissed"),
        ] {
            let (seen, ()) = tokio::join!(call(&daemon, "ask", question(yes_no)), async {
                until(|| daemon.ctx.is_asked()).await;
                assert!(daemon.answer(yes));
            });
            let text = seen.unwrap().text;
            assert!(text.contains(expected), "{text}");
        }
        // What is typed to Gesit is the answer while a question waits.
        let (seen, _) = tokio::join!(call(&daemon, "ask", question(false)), async {
            until(|| daemon.ctx.is_asked()).await;
            daemon.told("The blue one".into()).await
        });
        assert!(seen.unwrap().text.contains("The blue one"));
        let e = call(&daemon, "ask", question(true)).await.unwrap_err();
        assert!(e.contains("did not answer"), "{e}");
        assert!(!daemon.ctx.is_waiting());
    }

    #[tokio::test]
    async fn an_app_keeps_and_finds_what_it_learned() {
        let (_rig, daemon) = gesit("memory");
        let fact = json!({"text": "Reports are in ~/Reports"});
        call(&daemon, "remember", fact).await.unwrap();
        let recall = || call(&daemon, "recall", json!({"about": "reports"}));
        assert!(recall().await.unwrap().text.contains("~/Reports"));
        call(&daemon, "forget", json!({"text": "reports"}))
            .await
            .unwrap();
        assert!(!recall().await.unwrap().text.contains("~/Reports"));
        // Of an application, in answer to a question about it.
        let fact = json!({"text": "Export is ctrl+e", "app": "Kdenlive", "about": "video editor"});
        call(&daemon, "remember", fact).await.unwrap();
        let asked = json!({"about": "how to export", "app": "kdenlive", "detail": true});
        assert_eq!(
            call(&daemon, "recall", asked).await.unwrap().text,
            "Kdenlive: video editor\nKdenlive: Export is ctrl+e"
        );
        let secret = json!({"text": "The password is sunflower"});
        let e = call(&daemon, "remember", secret).await.unwrap_err();
        assert!(e.contains("not kept"), "{e}");
        call(&daemon, "tell", json!({"text": "Done with it"}))
            .await
            .unwrap();
    }
}
