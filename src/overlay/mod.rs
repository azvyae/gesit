//! The bar: a small animated capsule at the edge of the screen that shows
//! Gesit hearing, what it heard, that it is working and how it ended. It
//! replaces a stream of desktop notifications with one quiet place to look.
//!
//! The bar runs on its own thread and is told what to show through a
//! channel. While nothing is shown the thread sleeps and the window is
//! unmapped, so the bar costs nothing between requests.

mod paint;
mod text;
#[cfg(target_os = "linux")]
pub mod x11;
#[cfg(not(target_os = "linux"))]
#[path = "no_window.rs"]
mod x11;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel, sync_channel};
use std::time::{Duration, Instant};

use anyhow::Result;

use crate::config::{Edge, Theme};
use crate::frames::FrameHub;
use paint::{
    BAR, Canvas, Look, MAX_HEIGHT, Palette, Rect, TEXT_INSET, TEXT_LEFT, TEXT_MAX, TEXT_RIGHT,
};
pub use text::{BOLD, Caption, MEDIUM};
use text::{Drawn, Typesetter};
pub use x11::Pointer;

/// What the bar is showing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scene {
    Hidden,
    /// The user is speaking. The orb moves with the voice.
    Listening,
    /// The speech is being turned into text.
    Transcribing,
    /// What was heard. After a moment the bar closes to `Working`.
    Heard,
    /// The request is being carried out.
    Working,
    /// Something Gesit tells the user while working.
    Say,
    /// A risky action waits for a yes or a no.
    Confirm,
    /// The result. Goes away by itself.
    Done,
    /// What was heard was not a request: it fades.
    Unheeded,
    Error,
    /// A quiet word from Gesit itself, such as how to talk to it.
    Hint,
    /// A line of what is being said, in a call or a video: a caption.
    Caption,
}

impl Scene {
    /// The bar is open, showing a caption.
    fn open(self) -> bool {
        matches!(
            self,
            Scene::Heard
                | Scene::Say
                | Scene::Confirm
                | Scene::Done
                | Scene::Unheeded
                | Scene::Error
                | Scene::Hint
                | Scene::Caption
        )
    }

    fn palette(self) -> Palette {
        match self {
            Scene::Confirm => Palette::WARM,
            Scene::Error => Palette::FAIL,
            Scene::Done => Palette::DONE,
            _ => Palette::CALM,
        }
    }

    /// Gesit is at work and there is nothing to read yet: the orb is a
    /// small core with a comet around it.
    fn busy(self) -> bool {
        self == Scene::Working
    }

    /// How fast the colours flow.
    fn pace(self) -> f32 {
        match self {
            Scene::Transcribing => 2.6,
            Scene::Heard | Scene::Working => 1.5,
            Scene::Listening => 1.0,
            Scene::Confirm | Scene::Say => 0.7,
            _ => 0.45,
        }
    }

    /// How long the scene stays before the bar moves on by itself, for a
    /// caption of `letters` letters: long enough to read it.
    fn stay(self, letters: usize) -> Option<f32> {
        let per_letter =
            |base: f32, each: f32, most: f32| Some((base + each * letters as f32).min(most));
        match self {
            Scene::Heard => per_letter(1.5, 0.03, 4.0),
            Scene::Say => per_letter(2.2, 0.05, 10.0),
            Scene::Done => per_letter(2.0, 0.05, 9.0),
            Scene::Error => per_letter(3.5, 0.05, 10.0),
            Scene::Hint => per_letter(2.6, 0.04, 7.0),
            // Until the next line comes, or the talk has stopped.
            Scene::Caption => per_letter(3.0, 0.07, 14.0),
            Scene::Unheeded => Some(0.6),
            // Safety nets, for a step that never reports back.
            Scene::Listening => Some(90.0),
            Scene::Transcribing => Some(20.0),
            Scene::Working => Some(900.0),
            Scene::Confirm | Scene::Hidden => None,
        }
    }

    /// What follows when the stay is over.
    fn then(self) -> Scene {
        match self {
            Scene::Heard | Scene::Say => Scene::Working,
            _ => Scene::Hidden,
        }
    }
}

/// How soon the bar needs drawing again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pace {
    /// Nothing is shown.
    Gone,
    /// Shown and not changing, for at most this long.
    Still(Option<f32>),
    /// Colours are flowing.
    Flowing,
    /// Something is moving into place.
    Moving,
}

/// Moves `value` toward `target`, most of the way in a few `rate`s. The
/// same rule serves every change, so one that is interrupted simply turns
/// toward its new target.
fn approach(value: f32, target: f32, dt: f32, rate: f32) -> f32 {
    value + (target - value) * (1.0 - (-dt / rate).exp())
}

/// The bar over time: which scene it is in and where every moving part is.
pub struct Timeline {
    scene: Scene,
    /// Seconds in the current scene.
    age: f32,
    letters: usize,
    /// The caption's size, in units.
    caption: (f32, f32),
    bottom: bool,
    /// The user asked their desktop for less motion: nothing slides or
    /// flows, changes fade.
    calm: bool,
    width: f32,
    height: f32,
    opacity: f32,
    shift: f32,
    phase: f32,
    level: f32,
    heard: f32,
    palette: Palette,
    text: f32,
    dim: f32,
    /// Seconds of the orb's own life.
    life: f32,
    check: f32,
    busy: f32,
    line: f32,
    ring: f32,
    flinch: f32,
    fade: f32,
    choices: f32,
    hover: Option<usize>,
    pressed: Option<usize>,
}

impl Timeline {
    pub fn new(bottom: bool, calm: bool) -> Self {
        Self {
            scene: Scene::Hidden,
            age: 0.0,
            letters: 0,
            caption: (0.0, 0.0),
            bottom,
            calm,
            width: BAR,
            height: BAR,
            opacity: 0.0,
            shift: Self::AWAY,
            phase: 0.0,
            level: 0.0,
            heard: 0.0,
            palette: Palette::CALM,
            text: 0.0,
            dim: 0.0,
            life: 0.0,
            check: 0.0,
            busy: 0.0,
            line: 0.0,
            ring: 1.0,
            flinch: 1.0,
            fade: 0.0,
            choices: 0.0,
            hover: None,
            pressed: None,
        }
    }

    /// How long the ring of a finished request spreads, and the flinch of
    /// an error lasts, in seconds.
    const RING: f32 = 0.45;
    const FLINCH: f32 = 0.35;

    /// How far toward the screen edge the bar starts and ends.
    const AWAY: f32 = 10.0;

    #[cfg(test)]
    pub fn scene(&self) -> Scene {
        self.scene
    }

    /// Changes the scene. `caption` is the size and length of a new caption;
    /// None keeps the one on show.
    pub fn show(&mut self, scene: Scene, caption: Option<((f32, f32), usize)>) {
        // Fading what was heard needs something on show to fade.
        let scene = match scene {
            Scene::Unheeded if !(self.scene.open() && self.opacity > 0.05) => Scene::Hidden,
            other => other,
        };
        if let Some((size, letters)) = caption {
            self.caption = size;
            self.letters = letters;
            // A new caption fades in rather than swapping under the eye.
            self.text = 0.0;
        }
        // A finished request sends one ring out of the orb, an error makes
        // it flinch once.
        if !self.calm {
            match scene {
                Scene::Done => self.ring = 0.0,
                Scene::Error => self.flinch = 0.0,
                _ => {}
            }
        }
        self.scene = scene;
        self.age = 0.0;
    }

    /// The same, and everything is where the scene has it in the very next
    /// frame: the bar open at its final size, the text all there, nothing
    /// sliding or fading in. For a word that goes with something happening
    /// on the screen at that moment.
    pub fn show_at_once(&mut self, scene: Scene, caption: Option<((f32, f32), usize)>) {
        self.show(scene, caption);
        let scene = self.scene;
        let shown = scene != Scene::Hidden;
        let is = |yes: bool| if yes { 1.0 } else { 0.0 };
        (self.width, self.height) = self.target();
        self.opacity = is(shown);
        self.shift = if shown || self.calm { 0.0 } else { Self::AWAY };
        self.text = is(scene.open() && shown);
        self.dim = is(matches!(scene, Scene::Unheeded | Scene::Hint));
        self.check = is(scene == Scene::Done);
        self.busy = is(scene.busy());
        self.line = is(scene == Scene::Transcribing);
        self.fade = is(scene == Scene::Unheeded);
        self.choices = is(scene == Scene::Confirm);
        self.palette = scene.palette();
    }

    /// Ends a question that is still on show: the task behind it goes on.
    pub fn unask(&mut self) {
        if self.scene == Scene::Confirm {
            self.show(Scene::Working, None);
        }
    }

    /// Goes back to showing nothing, except that a caption stays: the talk
    /// it belongs to is still going on.
    pub fn rest(&mut self) {
        if self.scene != Scene::Caption {
            self.show(Scene::Hidden, None);
        }
    }

    /// Which of a question's buttons the pointer is over, and which it is
    /// pressing.
    pub fn point(&mut self, hover: Option<usize>, pressed: Option<usize>) {
        (self.hover, self.pressed) = (hover, pressed);
    }

    /// A question is on show and its buttons have come to rest: they can be
    /// clicked.
    pub fn asking(&self) -> bool {
        let (width, height) = self.target();
        self.scene == Scene::Confirm
            && self.opacity > 0.9
            && (self.width - width).abs() < 1.0
            && (self.height - height).abs() < 1.0
            && self.shift.abs() < 1.0
    }

    /// The voice level, 0 to 1.
    pub fn hear(&mut self, level: f32) {
        self.heard = level.clamp(0.0, 1.0);
    }

    fn target(&self) -> (f32, f32) {
        if self.scene.open() && self.caption.0 > 0.0 {
            let width = TEXT_LEFT + self.caption.0 + TEXT_RIGHT;
            let height = if self.caption.1 > BAR - 2.0 * TEXT_INSET + 8.0 {
                (self.caption.1 + 2.0 * TEXT_INSET).min(MAX_HEIGHT)
            } else {
                BAR
            };
            (width.max(BAR), height)
        } else {
            (BAR, BAR)
        }
    }

    /// Moves time on by `dt` seconds.
    pub fn advance(&mut self, dt: f32) {
        self.age += dt;
        if let Some(stay) = self.scene.stay(self.letters)
            && self.age >= stay
        {
            self.scene = self.scene.then();
            self.age = 0.0;
        }
        let shown = self.scene != Scene::Hidden;
        let (width, height) = self.target();
        if self.calm || self.opacity < 0.02 {
            // Nothing slides when motion is unwanted, and a bar that is not
            // visible yet has nowhere to slide from.
            (self.width, self.height) = (width, height);
        } else if shown {
            self.width = approach(self.width, width, dt, 0.085);
            self.height = approach(self.height, height, dt, 0.085);
        }
        let away = if self.calm { 0.0 } else { Self::AWAY };
        if shown {
            self.opacity = approach(self.opacity, 1.0, dt, 0.07);
            self.shift = approach(self.shift, 0.0, dt, 0.09);
        } else {
            // Leaving is quicker than arriving.
            self.opacity = approach(self.opacity, 0.0, dt, 0.045);
            self.shift = approach(self.shift, away, dt, 0.06);
        }
        if self.calm {
            self.shift = 0.0;
            (self.ring, self.flinch) = (1.0, 1.0);
        } else {
            self.phase += dt * self.scene.pace();
            self.life += dt;
            self.ring = (self.ring + dt / Self::RING).min(1.0);
            self.flinch = (self.flinch + dt / Self::FLINCH).min(1.0);
        }
        let open = self.scene.open() && shown;
        self.text = approach(self.text, if open { 1.0 } else { 0.0 }, dt, 0.08);
        let quiet = matches!(self.scene, Scene::Unheeded | Scene::Hint);
        self.dim = approach(self.dim, if quiet { 1.0 } else { 0.0 }, dt, 0.09);
        let done = self.scene == Scene::Done;
        self.check = approach(self.check, if done { 1.0 } else { 0.0 }, dt, 0.08);
        let busy = self.scene.busy();
        self.busy = approach(self.busy, if busy { 1.0 } else { 0.0 }, dt, 0.1);
        let line = self.scene == Scene::Transcribing;
        self.line = approach(self.line, if line { 1.0 } else { 0.0 }, dt, 0.1);
        // Words that were no request take the orb down with them; it stays
        // down while the bar fades away.
        let fade = match self.scene {
            Scene::Unheeded => 1.0,
            Scene::Hidden => self.fade,
            _ => 0.0,
        };
        self.fade = approach(self.fade, fade, dt, 0.12);
        // A question's buttons come once the bar has nearly opened, so they
        // never stand over the words while it grows.
        let asks = self.scene == Scene::Confirm && (self.width - width).abs() < 24.0;
        self.choices = approach(self.choices, if asks { 1.0 } else { 0.0 }, dt, 0.07);
        self.palette = self
            .palette
            .toward(&self.scene.palette(), 1.0 - (-dt / 0.12).exp());
        // The voice rises fast and falls slowly, like a level meter, and
        // smoothly enough that the orb swells rather than flickers.
        let voice = if self.scene == Scene::Listening {
            self.heard
        } else {
            0.0
        };
        let rate = if voice > self.level { 0.06 } else { 0.2 };
        self.level = approach(self.level, voice, dt, rate);
    }

    pub fn look(&self) -> Look {
        Look {
            width: self.width,
            height: self.height,
            opacity: self.opacity,
            shift: self.shift,
            phase: self.phase,
            level: self.level,
            palette: self.palette,
            text: self.text,
            dim: self.dim,
            life: self.life,
            check: self.check,
            busy: self.busy,
            line: self.line,
            ring: self.ring,
            flinch: self.flinch,
            fade: self.fade,
            choices: self.choices,
            hover: self.hover,
            pressed: self.pressed,
            bottom: self.bottom,
        }
    }

    pub fn pace(&self) -> Pace {
        let shown = self.scene != Scene::Hidden;
        if !shown && self.opacity < 0.004 {
            return Pace::Gone;
        }
        let (width, height) = self.target();
        let open = self.scene.open();
        let settled = shown
            && (self.width - width).abs() < 0.3
            && (self.height - height).abs() < 0.3
            && self.opacity > 0.996
            && self.shift.abs() < 0.2
            && (self.text - if open { 1.0 } else { 0.0 }).abs() < 0.01
            && self.palette.distance(&self.scene.palette()) < 0.01
            && (self.check - if self.scene == Scene::Done { 1.0 } else { 0.0 }).abs() < 0.01
            && (self.busy - if self.scene.busy() { 1.0 } else { 0.0 }).abs() < 0.01
            && (self.line
                - if self.scene == Scene::Transcribing {
                    1.0
                } else {
                    0.0
                })
            .abs()
                < 0.01
            && self.ring >= 1.0
            && self.flinch >= 1.0
            && (self.choices
                - if self.scene == Scene::Confirm {
                    1.0
                } else {
                    0.0
                })
            .abs()
                < 0.01;
        if !settled {
            return Pace::Moving;
        }
        if self.calm && self.level < 0.01 && self.scene != Scene::Listening {
            let left = self
                .scene
                .stay(self.letters)
                .map(|stay| (stay - self.age).max(0.0));
            return Pace::Still(left);
        }
        Pace::Flowing
    }
}

enum Message {
    Show(Scene, Option<Caption>),
    /// The same with nothing easing in ([`Timeline::show_at_once`]).
    AtOnce(Scene, Caption),
    Level(f32),
    /// The question on show, if there still is one, is no longer open.
    Unask,
    /// Nothing more to show for a request; a caption stays.
    Rest,
}

/// The handle the rest of Gesit holds. Cheap to clone; does nothing when
/// the bar is off or could not be opened.
#[derive(Clone)]
pub struct Overlay {
    messages: Option<Sender<Message>>,
    alive: Arc<AtomicBool>,
}

impl Overlay {
    pub fn off() -> Self {
        Self {
            messages: None,
            alive: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Opens the bar's window and starts its thread. Where there is no X11
    /// display to draw on, the result is the same as [`Overlay::off`].
    /// `answer` is told when a question's button is clicked: true for the
    /// one that goes ahead.
    pub fn start(
        edge: Edge,
        theme: Theme,
        hub: Arc<FrameHub>,
        answer: impl Fn(bool) + Send + 'static,
    ) -> Self {
        let (messages, inbox) = channel();
        let (ready, is_ready) = sync_channel(1);
        let alive = Arc::new(AtomicBool::new(false));
        let flag = alive.clone();
        let spawned = std::thread::Builder::new()
            .name("gesit-bar".into())
            .spawn(move || {
                let bar = match x11::Bar::open(edge) {
                    Ok(bar) => bar,
                    Err(e) => {
                        crate::log!("no on-screen bar, notifications instead: {e:#}");
                        let _ = ready.send(false);
                        return;
                    }
                };
                flag.store(true, Ordering::Relaxed);
                let _ = ready.send(true);
                if let Err(e) = run(bar, edge, theme, inbox, &hub, &answer) {
                    crate::log!("the on-screen bar stopped: {e:#}");
                }
                hub.ignore(None);
                flag.store(false, Ordering::Relaxed);
            });
        let opened = spawned.is_ok()
            && is_ready
                .recv_timeout(Duration::from_secs(3))
                .unwrap_or(false);
        if !opened {
            return Self::off();
        }
        Self {
            messages: Some(messages),
            alive,
        }
    }

    /// True while the bar can show things. When false, the caller falls
    /// back to notifications.
    pub fn active(&self) -> bool {
        self.messages.is_some() && self.alive.load(Ordering::Relaxed)
    }

    fn send(&self, message: Message) -> bool {
        match &self.messages {
            Some(messages) if self.alive.load(Ordering::Relaxed) => messages.send(message).is_ok(),
            _ => false,
        }
    }

    /// Shows a scene that has nothing to say, or keeps what is on show.
    pub fn scene(&self, scene: Scene) -> bool {
        self.send(Message::Show(scene, None))
    }

    /// Shows a scene with its caption.
    pub fn say(&self, scene: Scene, caption: Caption) -> bool {
        self.send(Message::Show(scene, Some(caption)))
    }

    /// Shows a scene with its caption fully there in the next frame, the bar
    /// already open at its size: for the word of a live command, which is on
    /// the bar at the moment its action happens.
    pub fn say_at_once(&self, scene: Scene, caption: Caption) -> bool {
        self.send(Message::AtOnce(scene, caption))
    }

    pub fn hide(&self) -> bool {
        self.scene(Scene::Hidden)
    }

    /// Takes a question that can no longer be answered off the bar, with
    /// its buttons. Whatever else is on show stays.
    pub fn unask(&self) -> bool {
        self.send(Message::Unask)
    }

    /// Clears the bar of a request's last scene, and leaves a caption be.
    pub fn rest(&self) -> bool {
        self.send(Message::Rest)
    }

    /// The microphone level of the frame just heard, as its RMS.
    pub fn level(&self, rms: f32) {
        // Speech sits low in the range: lift it so a normal voice moves the
        // orb through most of its travel.
        self.send(Message::Level((rms * 8.0).sqrt().min(1.0)));
    }
}

/// Whether the user asked the desktop for less motion.
#[cfg(target_os = "linux")]
pub fn wants_calm() -> bool {
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).trim() == "false")
}

/// Windows and macOS keep that setting where only a library can read it;
/// the mark in the settings window moves as it does by default.
#[cfg(not(target_os = "linux"))]
pub fn wants_calm() -> bool {
    false
}

/// The room a drawn caption takes on the bar, in units: its text and, for a
/// question, its buttons.
fn room_for(caption: &Drawn, scale: f32) -> (f32, f32) {
    let labels: Vec<f32> = caption
        .choices
        .iter()
        .map(|label| label.width as f32 / scale)
        .collect();
    (
        caption.width as f32 / scale + paint::choices_room(&labels),
        caption.height as f32 / scale,
    )
}

/// The button at a place in the window, in device pixels.
fn button_at(spots: &[Rect], scale: f32, x: i16, y: i16) -> Option<usize> {
    let (x, y) = ((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
    spots.iter().position(|spot| spot.holds(x, y))
}

/// Follows the pointer over a question's buttons. Returns the button that
/// was clicked: pressed and let go on the same one, as buttons everywhere
/// work, so a press can still be taken back by moving away.
fn follow(
    events: &[Pointer],
    spots: &[Rect],
    scale: f32,
    hover: &mut Option<usize>,
    pressed: &mut Option<usize>,
) -> Option<usize> {
    let mut clicked = None;
    for event in events {
        match *event {
            Pointer::Moved(x, y) => *hover = button_at(spots, scale, x, y),
            Pointer::Left => *hover = None,
            Pointer::Pressed(x, y) => {
                *hover = button_at(spots, scale, x, y);
                *pressed = *hover;
            }
            Pointer::Released(x, y) => {
                *hover = button_at(spots, scale, x, y);
                if pressed.is_some() && *pressed == *hover {
                    clicked = *pressed;
                }
                *pressed = None;
            }
        }
    }
    clicked
}

fn run(
    mut bar: x11::Bar,
    edge: Edge,
    theme: Theme,
    inbox: Receiver<Message>,
    hub: &FrameHub,
    answer: &dyn Fn(bool),
) -> Result<()> {
    const FRAME: Duration = Duration::from_millis(16);
    const FLOW_FRAME: Duration = Duration::from_millis(33);
    // How long after its start the bar still expects the desktop to name
    // its scale, and how long the first thing to show waits for that.
    const SCALE_GRACE: Duration = Duration::from_secs(30);
    const SCALE_WAIT: Duration = Duration::from_millis(2500);

    let mut type_ = Typesetter::new();
    let mut canvas = Canvas::themed(bar.scale, theme);
    let mut timeline = Timeline::new(edge == Edge::Bottom, wants_calm());
    let mut caption = Drawn::default();
    // The words on show, to be set again when the display's scale changes.
    let mut words = Caption::default();
    let born = Instant::now();
    let mut waited_for_scale = false;
    let mut last = Instant::now();
    // The buttons that take the pointer now, and what it is doing to them.
    let mut spots: Vec<Rect> = Vec::new();
    let (mut hover, mut pressed) = (None, None);
    // What is on the window, so that a frame like the last is not sent.
    let mut on_show: Option<Look> = None;

    loop {
        let wait = match timeline.pace() {
            Pace::Gone => None,
            Pace::Still(left) => left.map(Duration::from_secs_f32),
            Pace::Flowing => Some(FLOW_FRAME),
            Pace::Moving => Some(FRAME),
        };
        // Buttons are looked at often enough to feel instant, also while
        // nothing on the bar moves.
        let wait = match wait {
            wait if spots.is_empty() => wait,
            Some(wait) => Some(wait.min(FLOW_FRAME)),
            None => Some(FLOW_FRAME),
        };
        let first = match wait {
            None if timeline.pace() == Pace::Gone => {
                // Nothing on screen: let the window go and sleep.
                bar.hide()?;
                hub.ignore(None);
                on_show = None;
                match inbox.recv() {
                    Ok(message) => Some(message),
                    Err(_) => return Ok(()),
                }
            }
            None => match inbox.recv() {
                Ok(message) => Some(message),
                Err(_) => return Ok(()),
            },
            Some(wait) => match inbox.recv_timeout(wait.saturating_sub(last.elapsed())) {
                Ok(message) => Some(message),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            },
        };
        // Everything that is waiting is applied before the next frame, so a
        // burst of level readings costs one frame, not one each.
        let was_gone = timeline.pace() == Pace::Gone;
        let messages: Vec<Message> = first.into_iter().chain(inbox.try_iter()).collect();
        // Before something new is shown, the desktop is asked for its scale
        // again. A Gesit started at login is up before the desktop has
        // named one, and would draw the bar at half its size on a dense
        // display; so the first time, the answer is waited for a moment.
        if messages
            .iter()
            .any(|message| matches!(message, Message::Show(..) | Message::AtOnce(..)))
        {
            if !bar.scale_known() && !waited_for_scale && born.elapsed() < SCALE_GRACE {
                waited_for_scale = true;
                let until = Instant::now() + SCALE_WAIT;
                while !bar.scale_known() && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(50));
                    bar.rescale()?;
                }
            }
            if bar.rescale()? || (canvas.scale - bar.scale).abs() > 0.01 {
                canvas = Canvas::themed(bar.scale, theme);
                caption = type_.draw(&words, TEXT_MAX, bar.scale);
                hub.ignore(None);
                on_show = None;
                spots.clear();
            }
        }
        for message in messages {
            let (scene, said, at_once) = match message {
                Message::Level(level) => {
                    timeline.hear(level);
                    continue;
                }
                Message::Unask => {
                    timeline.unask();
                    continue;
                }
                Message::Rest => {
                    timeline.rest();
                    continue;
                }
                Message::Show(scene, None) => {
                    timeline.show(scene, None);
                    continue;
                }
                Message::Show(scene, Some(said)) => (scene, said, false),
                Message::AtOnce(scene, said) => (scene, said, true),
            };
            let letters = said.main.chars().count() + said.note.chars().count();
            caption = type_.draw(&said, TEXT_MAX, bar.scale);
            let room = Some((room_for(&caption, bar.scale), letters));
            if at_once {
                timeline.show_at_once(scene, room);
            } else {
                timeline.show(scene, room);
            }
            words = said;
            on_show = None;
        }
        // The pointer, which only ever reaches the buttons of a question.
        let events = bar.pointer()?;
        if !spots.is_empty() && timeline.asking() {
            let clicked = follow(&events, &spots, bar.scale, &mut hover, &mut pressed);
            timeline.point(hover, pressed);
            if let Some(button) = clicked {
                // The last button is the one that goes ahead. The bar moves
                // on at once; what follows is the daemon's to show.
                answer(button + 1 == spots.len());
                timeline.show(Scene::Working, None);
            }
        }
        let now = Instant::now();
        // After a sleep the clock starts over: the bar does not jump ahead.
        let dt = if was_gone {
            0.016
        } else {
            now.duration_since(last).as_secs_f32().min(0.1)
        };
        last = now;
        timeline.advance(dt);
        let look = timeline.look();
        // Only the buttons of a question that has come to rest take the
        // pointer; at every other moment clicks go through the bar.
        let live = if timeline.asking() {
            paint::choices(&look, &caption, bar.scale)
        } else {
            Vec::new()
        };
        if live != spots {
            bar.take_pointer(&live)?;
            spots = live;
            if spots.is_empty() {
                (hover, pressed) = (None, None);
                timeline.point(None, None);
            }
        }
        if timeline.pace() == Pace::Gone {
            continue;
        }
        if !bar.is_shown() {
            let zone = bar.show()?;
            hub.ignore(Some(zone));
            on_show = None;
        }
        if on_show != Some(look) {
            let changed = canvas.draw(&look, &caption);
            bar.put(&canvas, changed)?;
            on_show = Some(look);
        }
    }
}

/// How the mark in the settings window feels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    /// Gesit is not running, or not listening: the mark is at rest.
    Off,
    Calm,
    /// A question is waiting.
    Warm,
    Fail,
}

/// The bar at rest, as a small square picture. The settings window wears it
/// as its mark, so the window and the bar are visibly the same thing.
pub struct Badge {
    canvas: Canvas,
}

impl Badge {
    /// Room kept around the disc for its glow, in units.
    const MARGIN: f32 = 14.0;
    /// The side of the picture, in units.
    pub const SIDE: f32 = BAR + 2.0 * Self::MARGIN;
    /// How wide the disc in its middle is, in units.
    pub const DISC: f32 = BAR;

    pub fn new(scale: f32) -> Self {
        Self {
            canvas: Canvas::new(scale.clamp(0.25, 4.0)),
        }
    }

    /// Draws the mark and returns the side of the square in pixels and its
    /// pixels: red, green, blue, alpha, colour premultiplied.
    pub fn draw(&mut self, mood: Mood, phase: f32) -> (usize, Vec<u8>) {
        let palette = match mood {
            Mood::Off => Palette([[0.42, 0.46, 0.52], [0.5, 0.54, 0.6], [0.36, 0.4, 0.46]]),
            Mood::Calm => Palette::CALM,
            Mood::Warm => Palette::WARM,
            Mood::Fail => Palette::FAIL,
        };
        let look = Look {
            width: BAR,
            height: BAR,
            opacity: 1.0,
            shift: 0.0,
            phase,
            level: 0.0,
            palette,
            text: 0.0,
            dim: 0.0,
            // The settings window's clock runs the mark at 0.9 a second.
            life: phase / 0.9,
            check: 0.0,
            busy: 0.0,
            line: 0.0,
            ring: 1.0,
            flinch: 1.0,
            fade: 0.0,
            choices: 0.0,
            hover: None,
            pressed: None,
            bottom: true,
        };
        self.canvas.draw(&look, &Drawn::default());
        let scale = self.canvas.scale;
        let side = (Self::SIDE * scale).round() as usize;
        let centre_x = paint::CANVAS_WIDTH / 2.0;
        let centre_y = paint::CANVAS_HEIGHT - paint::PAD - BAR / 2.0;
        let left = ((centre_x - Self::SIDE / 2.0) * scale).round().max(0.0) as usize;
        let top = ((centre_y - Self::SIDE / 2.0) * scale).round().max(0.0) as usize;
        let mut pixels = Vec::with_capacity(side * side * 4);
        for row in top..top + side {
            for column in left..left + side {
                let inside = row < self.canvas.height && column < self.canvas.width;
                let at = (row * self.canvas.width + column) * 4;
                if inside {
                    let bgra = &self.canvas.bytes[at..at + 4];
                    pixels.extend_from_slice(&[bgra[2], bgra[1], bgra[0], bgra[3]]);
                } else {
                    pixels.extend_from_slice(&[0; 4]);
                }
            }
        }
        (side, pixels)
    }
}

/// Renders the bar's main moments to JPEG files, on a light and a dark
/// backdrop, so its look can be checked without a desktop.
pub fn preview(dir: &std::path::Path) -> Result<()> {
    let moments: [(&str, Scene, Caption, f32); 12] = [
        ("listening", Scene::Listening, Caption::default(), 0.7),
        ("transcribing", Scene::Transcribing, Caption::default(), 0.0),
        (
            "heard",
            Scene::Heard,
            Caption::new("Open the terminal and run apt update"),
            0.0,
        ),
        ("working", Scene::Working, Caption::default(), 0.0),
        (
            "confirm",
            Scene::Confirm,
            Caption::new("Allow? Run a shell command: sudo apt update")
                .with_note("You can also say yes or no")
                .with_answers(),
            0.0,
        ),
        (
            "confirm-short",
            Scene::Confirm,
            Caption::new("Allow? press enter").with_answers(),
            0.0,
        ),
        (
            "confirm-long",
            Scene::Confirm,
            Caption::new(
                "Allow? type \"Baik, saya akan datang besok pagi jam sembilan bersama keluarga, mohon disiapkan ruangannya\" and send it to the whole group, which cannot be taken back once it is sent",
            )
            .with_note("You can also say yes or no")
            .with_answers(),
            0.0,
        ),
        ("done", Scene::Done, Caption::new("Chrome is closed."), 0.0),
        (
            "long",
            Scene::Done,
            Caption::new(
                "The window was minimized, so I brought it back from the overview. It shows your inbox with three unread messages, the newest from the build server about last night's run.",
            ),
            0.0,
        ),
        (
            "error",
            Scene::Error,
            Caption::new("The model did not answer: check your connection."),
            0.0,
        ),
        (
            "caption",
            Scene::Caption,
            Caption::new("So the first thing we need to agree on is the release date."),
            0.0,
        ),
        (
            "caption-translated",
            Scene::Caption,
            Caption::new("Jadi hal pertama yang perlu kita sepakati adalah tanggal rilisnya.")
                .with_note("So the first thing we need to agree on is the release date."),
            0.0,
        ),
    ];
    std::fs::create_dir_all(dir)?;
    let mut type_ = Typesetter::new();
    for (theme, scale) in Theme::ALL
        .into_iter()
        .flat_map(|theme| [(theme, 1.0f32), (theme, 2.0)])
    {
        for (name, scene, words, level) in &moments {
            let caption = type_.draw(words, TEXT_MAX, scale);
            let size = room_for(&caption, scale);
            let mut timeline = Timeline::new(true, false);
            if *name == "confirm-short" {
                // The pointer on the button that goes ahead.
                timeline.point(Some(1), None);
            }
            let letters = words.main.chars().count();
            timeline.show(*scene, (!words.is_empty()).then_some((size, letters)));
            timeline.hear(*level);
            // Long enough to arrive, short enough to still be on show.
            for _ in 0..70 {
                timeline.advance(0.016);
            }
            let mut canvas = Canvas::themed(scale, theme);
            canvas.draw(&timeline.look(), &caption);
            for (ground, backdrop) in [("dark", [28u8, 32, 40]), ("light", [232, 236, 241])] {
                let frame = crate::frames::Frame {
                    seq: 0,
                    width: canvas.width as u32,
                    height: canvas.height as u32,
                    rgb: canvas.over(backdrop),
                    bar: None,
                };
                let file = dir.join(format!("bar-{}-{name}-{ground}-{scale}x.jpg", theme.key()));
                std::fs::write(&file, crate::frames::encode_jpeg(&frame, 95)?)?;
            }
        }
    }
    strips(dir, &mut type_)
}

/// A moment of motion: its name, the scenes that lead to it with how long
/// each lasts, the scene itself with its words, and when after it began
/// each of its six frames is taken.
type Motion = (&'static str, Vec<(Scene, f32)>, Scene, Caption, [f32; 6]);

/// A still cannot show motion: for the main moments, six frames spread
/// over the animation, side by side (the small bar) or one above the other
/// (the open bar), in one JPEG per theme.
fn strips(dir: &std::path::Path, type_: &mut Typesetter) -> Result<()> {
    const SCALE: f32 = 2.0;
    const BACKDROP: [u8; 3] = [28, 32, 40];
    // A voice, roughly: syllables rising and falling.
    let syllables =
        |t: f32| (0.1 + 0.9 * (t * 7.0).sin().abs() * (0.5 + 0.5 * (t * 1.3).sin().abs())).min(1.0);
    let question = Caption::new("Allow? Run a shell command: sudo apt update")
        .with_note("You can also say yes or no")
        .with_answers();
    // Each moment: the scenes that lead to it with how long each lasts,
    // the scene itself, and when after it began each frame is taken.
    let moments: Vec<Motion> = vec![
        (
            "listening-quiet",
            vec![],
            Scene::Listening,
            Caption::default(),
            [0.8, 1.6, 2.4, 3.2, 4.0, 4.8],
        ),
        (
            "listening-loud",
            vec![],
            Scene::Listening,
            Caption::default(),
            [1.0, 1.12, 1.24, 1.36, 1.48, 1.6],
        ),
        (
            "transcribing",
            vec![(Scene::Listening, 1.0)],
            Scene::Transcribing,
            Caption::default(),
            [0.1, 0.35, 0.6, 0.85, 1.1, 1.35],
        ),
        (
            "working",
            vec![(Scene::Listening, 1.0), (Scene::Transcribing, 0.6)],
            Scene::Working,
            Caption::default(),
            [0.05, 0.15, 0.35, 0.6, 0.85, 1.1],
        ),
        (
            "done",
            vec![(Scene::Working, 1.0)],
            Scene::Done,
            Caption::new("Chrome is closed."),
            [0.04, 0.1, 0.18, 0.28, 0.4, 0.9],
        ),
        (
            "confirm",
            vec![(Scene::Working, 1.0)],
            Scene::Confirm,
            question,
            [0.04, 0.12, 0.3, 0.9, 1.5, 2.1],
        ),
        (
            "error",
            vec![(Scene::Listening, 1.0)],
            Scene::Error,
            Caption::new("The model did not answer: check your connection."),
            [0.04, 0.1, 0.18, 0.26, 0.4, 0.9],
        ),
    ];
    for theme in Theme::ALL {
        for (name, before, scene, words, times) in &moments {
            let loud = *name == "listening-loud";
            let voice = |t: f32| if loud { syllables(t) } else { 0.04 };
            let mut timeline = Timeline::new(true, false);
            let mut clock = 0.0f32;
            let run = |timeline: &mut Timeline, clock: &mut f32, seconds: f32| {
                let mut left = seconds;
                while left > 0.0 {
                    let step = left.min(0.016);
                    timeline.hear(voice(*clock));
                    timeline.advance(step);
                    *clock += step;
                    left -= step;
                }
            };
            for (lead, seconds) in before {
                timeline.show(*lead, None);
                run(&mut timeline, &mut clock, *seconds);
            }
            let caption = type_.draw(words, TEXT_MAX, SCALE);
            let size = room_for(&caption, SCALE);
            let letters = words.main.chars().count();
            timeline.show(*scene, (!words.is_empty()).then_some((size, letters)));
            let mut canvas = Canvas::themed(SCALE, theme);
            let mut shots = Vec::new();
            let mut at = 0.0;
            for time in times {
                run(&mut timeline, &mut clock, time - at);
                at = *time;
                canvas.draw(&timeline.look(), &caption);
                shots.push(canvas.over(BACKDROP));
            }
            // The small bar is cut out of its canvas; the open one is
            // shown whole.
            let small = words.is_empty();
            let (width, height) = (canvas.width, canvas.height);
            let (cut_x, cut_width, cut_y) = if small {
                let cut = (130.0 * SCALE) as usize;
                ((width - cut) / 2, cut, height - (130.0 * SCALE) as usize)
            } else {
                (0, width, 0)
            };
            let cut_height = height - cut_y;
            let gap = 4;
            let (out_width, out_height) = if small {
                (6 * cut_width + 5 * gap, cut_height)
            } else {
                (cut_width, 6 * cut_height + 5 * gap)
            };
            let mut rgb = vec![90u8; out_width * out_height * 3];
            for (index, shot) in shots.iter().enumerate() {
                let (left, top) = if small {
                    (index * (cut_width + gap), 0)
                } else {
                    (0, index * (cut_height + gap))
                };
                for row in 0..cut_height {
                    let from = ((cut_y + row) * width + cut_x) * 3;
                    let to = ((top + row) * out_width + left) * 3;
                    rgb[to..to + cut_width * 3].copy_from_slice(&shot[from..from + cut_width * 3]);
                }
            }
            let frame = crate::frames::Frame {
                seq: 0,
                width: out_width as u32,
                height: out_height as u32,
                rgb,
                bar: None,
            };
            let file = dir.join(format!("strip-{}-{name}-dark-2x.jpg", theme.key()));
            std::fs::write(&file, crate::frames::encode_jpeg(&frame, 92)?)?;
        }
    }
    Ok(())
}

/// Plays every scene once on the real screen.
pub fn demo(edge: Edge, theme: Theme) -> Result<()> {
    let (clicked, clicks) = channel();
    let overlay = Overlay::start(edge, theme, FrameHub::new(), move |yes| {
        let _ = clicked.send(yes);
    });
    if !overlay.active() {
        anyhow::bail!("the bar could not be opened here (it needs an X11 or XWayland display)");
    }
    let pause = |seconds: f32| std::thread::sleep(Duration::from_secs_f32(seconds));
    overlay.say(
        Scene::Hint,
        Caption::new("This is where Gesit shows what it hears and does."),
    );
    pause(3.6);
    overlay.scene(Scene::Listening);
    for step in 0..110 {
        // A voice, roughly: syllables rising and falling.
        let t = step as f32 * 0.02;
        overlay.level(0.01 + 0.1 * (t * 7.0).sin().abs() * (0.5 + 0.5 * (t * 1.3).sin().abs()));
        pause(0.02);
    }
    overlay.scene(Scene::Transcribing);
    pause(0.5);
    overlay.say(
        Scene::Heard,
        Caption::new("Open the terminal and run apt update"),
    );
    pause(4.2);
    overlay.say(
        Scene::Confirm,
        Caption::new("Allow? Run a shell command: sudo apt update")
            .with_note("Click an answer: this is only a demo")
            .with_answers(),
    );
    // The buttons are real: a click ends the wait and is reported.
    match clicks.recv_timeout(Duration::from_secs(20)) {
        Ok(true) => println!("Allow was clicked"),
        Ok(false) => println!("Deny was clicked"),
        Err(_) => println!("no button was clicked"),
    }
    overlay.scene(Scene::Working);
    pause(2.0);
    overlay.say(
        Scene::Done,
        Caption::new("apt update finished: 12 packages can be upgraded."),
    );
    pause(5.5);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_for(timeline: &mut Timeline, seconds: f32) {
        let mut left = seconds;
        while left > 0.0 {
            timeline.advance(0.016);
            left -= 0.016;
        }
    }

    const CAPTION: Option<((f32, f32), usize)> = Some(((200.0, 22.0), 20));

    #[test]
    fn a_question_takes_the_pointer_once_it_has_come_to_rest_and_no_longer() {
        let mut timeline = Timeline::new(true, false);
        timeline.show(Scene::Confirm, CAPTION);
        // Still opening: a click meant for what is under it goes through.
        timeline.advance(0.016);
        assert!(!timeline.asking());
        run_for(&mut timeline, 1.0);
        assert!(timeline.asking());
        assert!(timeline.look().choices > 0.99);
        // It waits for its answer however long that takes.
        run_for(&mut timeline, 120.0);
        assert!(timeline.asking());
        // Answered: the buttons are gone before the bar has finished closing.
        timeline.show(Scene::Working, None);
        assert!(!timeline.asking());
        run_for(&mut timeline, 1.0);
        assert!(timeline.look().choices < 0.01);
        // No other scene has buttons.
        timeline.show(Scene::Done, CAPTION);
        run_for(&mut timeline, 1.0);
        assert!(!timeline.asking());
        assert!(timeline.look().choices < 0.01);
        // A question nobody answered in time is taken down; anything else
        // on show is left alone.
        timeline.unask();
        assert_eq!(timeline.scene(), Scene::Done);
        timeline.show(Scene::Confirm, CAPTION);
        run_for(&mut timeline, 1.0);
        timeline.unask();
        assert_eq!(timeline.scene(), Scene::Working);
        assert!(!timeline.asking());
    }

    #[test]
    fn a_button_is_clicked_by_pressing_and_letting_go_on_it() {
        let spots = [
            Rect {
                x: 100.0,
                y: 40.0,
                width: 60.0,
                height: 30.0,
            },
            Rect {
                x: 168.0,
                y: 40.0,
                width: 66.0,
                height: 30.0,
            },
        ];
        // Pixels at twice the size: the second button starts at 336.
        let (mut hover, mut pressed) = (None, None);
        let mut after = |events: &[Pointer]| follow(events, &spots, 2.0, &mut hover, &mut pressed);
        assert_eq!(after(&[Pointer::Moved(340, 100)]), None);
        assert_eq!(after(&[Pointer::Pressed(340, 100)]), None);
        assert_eq!(after(&[Pointer::Released(342, 104)]), Some(1));
        // Down and up in one frame is a click too.
        assert_eq!(
            after(&[Pointer::Pressed(210, 100), Pointer::Released(210, 100)]),
            Some(0)
        );
        // Let go on the other button, or beside them: taken back.
        assert_eq!(
            after(&[Pointer::Pressed(210, 100), Pointer::Released(340, 100)]),
            None
        );
        assert_eq!(
            after(&[Pointer::Pressed(340, 100), Pointer::Released(340, 300)]),
            None
        );
        // Let go without a press, as after a press that began elsewhere.
        assert_eq!(after(&[Pointer::Released(340, 100)]), None);
        assert_eq!((hover, pressed), (Some(1), None));
        assert_eq!(
            follow(&[Pointer::Left], &spots, 2.0, &mut hover, &mut pressed),
            None
        );
        assert_eq!(hover, None);
    }

    #[test]
    fn the_bar_is_gone_until_something_is_shown() {
        let mut timeline = Timeline::new(true, false);
        assert_eq!(timeline.pace(), Pace::Gone);
        timeline.show(Scene::Listening, None);
        assert_eq!(timeline.pace(), Pace::Moving);
        run_for(&mut timeline, 0.8);
        assert_eq!(timeline.pace(), Pace::Flowing);
        let look = timeline.look();
        assert!(look.opacity > 0.99 && look.shift.abs() < 0.2);
        assert_eq!((look.width, look.height), (BAR, BAR));
    }

    #[test]
    fn a_word_shown_at_once_is_all_there_in_the_first_frame() {
        let full = TEXT_LEFT + 200.0 + TEXT_RIGHT;
        // From nothing on show, and from a bar that is listening.
        for before in [None, Some(Scene::Listening)] {
            let mut timeline = Timeline::new(true, false);
            if let Some(scene) = before {
                timeline.show(scene, None);
                run_for(&mut timeline, 0.5);
            }
            timeline.show_at_once(Scene::Hint, CAPTION);
            timeline.advance(0.016);
            let look = timeline.look();
            assert!((look.width - full).abs() < 0.01, "{}", look.width);
            assert!(look.opacity > 0.999 && look.text > 0.999 && look.shift.abs() < 0.001);
            assert_ne!(timeline.pace(), Pace::Moving, "nothing is left to ease in");
            // It goes away as any word does.
            run_for(&mut timeline, 4.0);
            assert_eq!(timeline.scene(), Scene::Hidden);
        }
        // The usual way still opens with its motion.
        let mut timeline = Timeline::new(true, false);
        timeline.show(Scene::Hint, CAPTION);
        timeline.advance(0.016);
        assert_eq!(timeline.pace(), Pace::Moving);
        assert!(timeline.look().text < 0.5);
    }

    #[test]
    fn what_was_heard_opens_the_bar_then_gives_way_to_working() {
        let mut timeline = Timeline::new(true, false);
        timeline.show(Scene::Listening, None);
        run_for(&mut timeline, 0.5);
        timeline.show(Scene::Heard, CAPTION);
        run_for(&mut timeline, 0.6);
        let look = timeline.look();
        assert!(
            (look.width - (TEXT_LEFT + 200.0 + TEXT_RIGHT)).abs() < 1.0,
            "{}",
            look.width
        );
        assert!(look.text > 0.98);
        // 1.5 s plus 20 letters at 30 ms: closed again after 2.1 s.
        run_for(&mut timeline, 2.2);
        assert_eq!(timeline.scene(), Scene::Working);
        run_for(&mut timeline, 0.6);
        let look = timeline.look();
        assert!((look.width - BAR).abs() < 1.0 && look.text < 0.02);
        assert!(look.opacity > 0.99, "working stays on show");
    }

    #[test]
    fn a_result_shows_its_check_and_then_leaves() {
        let mut timeline = Timeline::new(true, false);
        timeline.show(Scene::Done, CAPTION);
        run_for(&mut timeline, 1.0);
        assert!(timeline.look().check > 0.98);
        assert!(timeline.look().palette.distance(&Palette::DONE) < 0.01);
        // 2 s plus 20 letters at 50 ms, then the fade.
        run_for(&mut timeline, 2.6);
        assert_eq!(timeline.scene(), Scene::Hidden);
        run_for(&mut timeline, 0.5);
        assert_eq!(timeline.pace(), Pace::Gone);
    }

    #[test]
    fn a_question_stays_until_it_is_answered() {
        let mut timeline = Timeline::new(true, false);
        timeline.show(Scene::Confirm, CAPTION);
        run_for(&mut timeline, 60.0);
        assert_eq!(timeline.scene(), Scene::Confirm);
        assert!(timeline.look().palette.distance(&Palette::WARM) < 0.01);
    }

    #[test]
    fn speech_that_was_no_request_fades_only_what_is_on_show() {
        let mut timeline = Timeline::new(true, false);
        // Nothing on show: nothing to fade.
        timeline.show(Scene::Unheeded, None);
        assert_eq!(timeline.scene(), Scene::Hidden);

        timeline.show(Scene::Heard, CAPTION);
        run_for(&mut timeline, 0.5);
        timeline.show(Scene::Unheeded, None);
        assert_eq!(timeline.scene(), Scene::Unheeded);
        run_for(&mut timeline, 0.3);
        assert!(timeline.look().dim > 0.9);
        run_for(&mut timeline, 1.0);
        assert_eq!(timeline.pace(), Pace::Gone);
    }

    #[test]
    fn the_voice_moves_the_orb_only_while_listening() {
        let mut timeline = Timeline::new(true, false);
        timeline.show(Scene::Listening, None);
        timeline.hear(1.0);
        run_for(&mut timeline, 0.3);
        assert!(timeline.look().level > 0.9);
        timeline.show(Scene::Working, None);
        run_for(&mut timeline, 1.0);
        assert!(timeline.look().level < 0.02);
    }

    #[test]
    fn with_less_motion_nothing_slides_or_flows() {
        let mut timeline = Timeline::new(true, true);
        timeline.show(Scene::Confirm, CAPTION);
        timeline.advance(0.016);
        let look = timeline.look();
        assert_eq!(look.shift, 0.0);
        assert_eq!(look.width, TEXT_LEFT + 200.0 + TEXT_RIGHT);
        run_for(&mut timeline, 1.0);
        assert_eq!(timeline.look().phase, 0.0);
        assert_eq!(timeline.pace(), Pace::Still(None));
    }

    #[test]
    fn a_tall_caption_makes_a_tall_bar_within_limits() {
        let mut timeline = Timeline::new(true, false);
        timeline.show(Scene::Done, Some(((500.0, 66.0), 120)));
        run_for(&mut timeline, 1.0);
        assert!((timeline.look().height - (66.0 + 2.0 * TEXT_INSET)).abs() < 1.0);
        timeline.show(Scene::Done, Some(((500.0, 400.0), 120)));
        run_for(&mut timeline, 1.0);
        assert!(timeline.look().height <= MAX_HEIGHT);
    }

    #[test]
    fn the_badge_is_a_square_with_the_disc_in_its_middle() {
        let mut badge = Badge::new(1.0);
        let (side, pixels) = badge.draw(Mood::Calm, 0.4);
        assert_eq!(side, 80);
        assert_eq!(pixels.len(), side * side * 4);
        let alpha = |x: usize, y: usize| pixels[(y * side + x) * 4 + 3];
        assert_eq!(alpha(40, 40), 255);
        assert!(alpha(1, 1) < 40, "the corner holds glow at most");
    }

    #[test]
    fn an_overlay_that_is_off_swallows_everything() {
        let overlay = Overlay::off();
        assert!(!overlay.active());
        assert!(!overlay.say(Scene::Done, Caption::new("x")));
        assert!(!overlay.hide());
        overlay.level(0.5);
    }
}
