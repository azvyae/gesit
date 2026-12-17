//! Seeing and controlling the desktop on Windows and macOS, where there is
//! no portal: the screen is read through the system's own capture
//! interface and the pointer and keyboard are driven through its input
//! interface. Both systems ask the user for permission themselves, macOS in
//! System Settings under Privacy & Security.
//!
//! The interface is the one `desktop.rs` gives on Linux, so nothing above
//! this file knows which system it runs on.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use enigo::{Axis, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use tokio::sync::{oneshot, watch};

use crate::actions::{
    Action, Area, Button, ScreenInfo, TURN_PAUSE, in_pointer_units, on_screen, press_time,
    screen_index, turn_steps, whole_steps,
};
use crate::config::Config;
use crate::frames::{FrameHub, fit, shrink_rgba};
use crate::keys::{self, Named, Typed, typed_pieces};

/// Between two looks at the screen while something is going on.
const BUSY_PAUSE: Duration = Duration::from_millis(70);
/// Between two looks at a screen nobody is touching.
const IDLE_PAUSE: Duration = Duration::from_millis(400);
/// The same while nobody needs to know what is on it either.
const REST_PAUSE: Duration = Duration::from_millis(1500);
/// How long the screen is watched closely after it changed or was acted on.
const BUSY_FOR: Duration = Duration::from_secs(3);
/// The longest another screen may take to give its first picture.
const SWITCH: Duration = Duration::from_secs(3);

pub struct Desktop {
    /// Where the screens lie, the main one first.
    areas: Vec<Area>,
    /// The screen that is to be read, counted from 0.
    wanted: Arc<AtomicUsize>,
    /// The one the newest frame is of: what the model sees and acts on.
    shown: watch::Receiver<Shown>,
    hands: Sender<Job>,
    /// Keys and buttons currently held, so a stopped task can let go of them.
    held: Mutex<Vec<Held>>,
    alive: Arc<AtomicBool>,
    /// The screen is watched closely until then.
    busy_until: Arc<Mutex<Instant>>,
}

/// The screen the frames are of.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Shown {
    /// Which one, counted from 0.
    screen: usize,
    /// Size of its frames.
    image: (u32, u32),
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Key(i32),
    Button(Button),
}

/// One thing for the input thread to do.
enum Input {
    /// To a point of a screen, as fractions of its width and height.
    Move(f64, f64, Place),
    /// By this much from where the pointer is, in the same fractions.
    Nudge(f64, f64, Place),
    Button(Button, bool),
    Scroll(Axis, i32),
    Key(i32, bool),
    Text(String),
}

/// The screen an input is meant for, and the main one to measure it by.
#[derive(Clone, Copy)]
struct Place {
    screen: Area,
    main: Area,
}

struct Job {
    input: Input,
    done: oneshot::Sender<Result<(), String>>,
}

impl Desktop {
    /// Starts reading the main screen into `hub`, or another one once asked
    /// to ([`Self::show`]), and opens the input interface. The first time, the system asks the user to allow both.
    pub async fn connect(config: &Config, hub: Arc<FrameHub>) -> Result<Arc<Self>> {
        let max_edge = config.screen.max_edge;
        tokio::task::spawn_blocking(move || Self::open(max_edge, hub))
            .await
            .context("opening the screen was interrupted")?
    }

    fn open(max_edge: u32, hub: Arc<FrameHub>) -> Result<Arc<Self>> {
        let alive = Arc::new(AtomicBool::new(true));
        let busy_until = Arc::new(Mutex::new(Instant::now() + BUSY_FOR));

        let wanted = Arc::new(AtomicUsize::new(0));
        let (show, shown) = watch::channel(Shown::default());
        let (sized, size) = sync_channel(1);
        {
            let (alive, busy_until) = (alive.clone(), busy_until.clone());
            let wanted = wanted.clone();
            std::thread::Builder::new()
                .name("gesit-screen".into())
                .spawn(move || {
                    let eyes = Eyes {
                        max_edge,
                        hub: &hub,
                        alive: &alive,
                        busy_until: &busy_until,
                        wanted: &wanted,
                        show: &show,
                    };
                    let ended = eyes.watch(&sized);
                    alive.store(false, Ordering::Relaxed);
                    if let Err(e) = ended {
                        // Covers the case where nobody waits for the size any more.
                        crate::log!("screen capture ended: {e:#}");
                        let _ = sized.try_send(Err(format!("{e:#}")));
                    }
                })
                .context("could not start the screen thread")?;
        }
        let areas = size
            .recv_timeout(Duration::from_secs(15))
            .map_err(|_| "the screen gave no picture".to_string())
            .and_then(|size| size);
        let areas = match areas {
            Ok(areas) => areas,
            Err(e) => {
                alive.store(false, Ordering::Relaxed);
                bail!("{e}. {}", screen_hint());
            }
        };

        let (hands, jobs) = channel();
        let (opened, is_open) = sync_channel(1);
        {
            let alive = alive.clone();
            std::thread::Builder::new()
                .name("gesit-input".into())
                .spawn(move || drive(jobs, &alive, &opened))
                .context("could not start the input thread")?;
        }
        let opened = is_open
            .recv_timeout(Duration::from_secs(15))
            .map_err(|_| anyhow!("the system did not open pointer and keyboard control"));
        if let Err(e) = opened.and_then(|r| r.map_err(|e| anyhow!("{e}. {}", input_hint()))) {
            alive.store(false, Ordering::Relaxed);
            return Err(e);
        }

        Ok(Arc::new(Self {
            areas,
            wanted,
            shown,
            hands,
            held: Mutex::new(Vec::new()),
            alive,
            busy_until,
        }))
    }

    /// False once the screen can no longer be read.
    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    /// There is nothing to forget here: the system asks for all screens at
    /// once, and connecting again lists them anew.
    pub fn forget_screens() -> Result<()> {
        Ok(())
    }

    /// Size of the frames the model sees.
    pub fn image(&self) -> (u32, u32) {
        self.shown.borrow().image
    }

    /// The screens there are.
    pub fn screens(&self) -> Vec<ScreenInfo> {
        let shown = self.shown.borrow().screen;
        self.areas
            .iter()
            .enumerate()
            .map(|(number, area)| ScreenInfo {
                n: number + 1,
                width: area.width,
                height: area.height,
                at: (area.x, area.y),
                active: number == shown,
            })
            .collect()
    }

    /// Looks at another screen and acts on it from now on, counted from 1.
    pub async fn show(&self, n: usize) -> Result<()> {
        let number = screen_index(n, self.areas.len()).map_err(anyhow::Error::msg)?;
        let before = self.wanted.swap(number, Ordering::Relaxed);
        *self.busy_until.lock().unwrap() = Instant::now() + BUSY_FOR;
        let mut shown = self.shown.clone();
        let arrived = shown.wait_for(|shown| shown.screen == number);
        if !matches!(tokio::time::timeout(SWITCH, arrived).await, Ok(Ok(_))) {
            self.wanted.store(before, Ordering::Relaxed);
            bail!("screen {n} gives no picture");
        }
        Ok(())
    }

    /// The screen the model sees, for the input thread.
    fn place(&self) -> Place {
        let screen = self.shown.borrow().screen;
        Place {
            screen: self.areas[screen],
            main: self.areas[0],
        }
    }

    pub async fn close(&self) {
        self.release_all().await;
        // Both threads stop when they see this.
        self.alive.store(false, Ordering::Relaxed);
    }

    async fn send(&self, input: Input) -> Result<()> {
        *self.busy_until.lock().unwrap() = Instant::now() + BUSY_FOR;
        let (done, answer) = oneshot::channel();
        self.hands
            .send(Job { input, done })
            .map_err(|_| anyhow!("pointer and keyboard control has stopped"))?;
        answer
            .await
            .map_err(|_| anyhow!("pointer and keyboard control has stopped"))?
            .map_err(anyhow::Error::msg)
    }

    async fn pointer_to(&self, x: f64, y: f64) -> Result<()> {
        // The input thread knows how the pointer's units relate to these.
        let image = self.image();
        let (w, h) = (image.0.max(1) as f64, image.1.max(1) as f64);
        self.send(Input::Move(x / w, y / h, self.place())).await
    }

    async fn button(&self, button: Button, down: bool) -> Result<()> {
        self.track(Held::Button(button), down);
        self.send(Input::Button(button, down)).await
    }

    async fn key(&self, keysym: i32, down: bool) -> Result<()> {
        self.track(Held::Key(keysym), down);
        self.send(Input::Key(keysym, down)).await
    }

    /// Presses keys in order, giving an application time to see that a
    /// modifier is down before the key it changes.
    async fn press(&self, keysyms: &[i32]) -> Result<()> {
        for keysym in keysyms {
            self.key(*keysym, true).await?;
            if keys::is_modifier(*keysym) {
                tokio::time::sleep(Duration::from_millis(8)).await;
            }
        }
        Ok(())
    }

    fn holds(&self, item: Held) -> bool {
        self.held.lock().unwrap().contains(&item)
    }

    fn track(&self, item: Held, down: bool) {
        let mut held = self.held.lock().unwrap();
        held.retain(|h| *h != item);
        if down {
            held.push(item);
        }
    }

    /// Lets go of every key and button still held. Called when a task ends,
    /// also one that is stopped half way through a shortcut or a drag.
    pub async fn release_all(&self) {
        let held: Vec<Held> = std::mem::take(&mut *self.held.lock().unwrap());
        for item in held.into_iter().rev() {
            let _ = match item {
                Held::Key(keysym) => self.key(keysym, false).await,
                Held::Button(button) => self.button(button, false).await,
            };
        }
    }

    /// Carries out one desktop action. Coordinates are in screenshot pixels.
    pub async fn perform(&self, action: &Action) -> Result<()> {
        let pause = Duration::from_millis(12);
        match action {
            Action::Click {
                x,
                y,
                button,
                count,
                ms,
            } => {
                let button = button.unwrap_or(Button::Left);
                self.pointer_to(*x, *y).await?;
                for i in 0..count.unwrap_or(1).clamp(1, 3) {
                    if i > 0 {
                        tokio::time::sleep(Duration::from_millis(60)).await;
                    }
                    tokio::time::sleep(pause).await;
                    self.button(button, true).await?;
                    tokio::time::sleep(press_time(*ms)).await;
                    self.button(button, false).await?;
                }
            }
            Action::Move { x, y } => self.pointer_to(*x, *y).await?,
            Action::Drag { x, y, to_x, to_y } => {
                self.pointer_to(*x, *y).await?;
                tokio::time::sleep(pause).await;
                self.button(Button::Left, true).await?;
                // Applications only start a drag after seeing the pointer move.
                for step in 1..=8 {
                    let t = step as f64 / 8.0;
                    tokio::time::sleep(pause).await;
                    self.pointer_to(x + (to_x - x) * t, y + (to_y - y) * t)
                        .await?;
                }
                tokio::time::sleep(pause).await;
                self.button(Button::Left, false).await?;
            }
            Action::Scroll { x, y, dx, dy } => {
                self.pointer_to(*x, *y).await?;
                tokio::time::sleep(pause).await;
                for (axis, steps) in [(Axis::Vertical, *dy), (Axis::Horizontal, *dx)] {
                    if steps != 0 {
                        self.send(Input::Scroll(axis, steps.clamp(-50, 50))).await?;
                    }
                }
            }
            Action::Type { text } => {
                for piece in typed_pieces(text) {
                    match piece {
                        Typed::Text(text) => self.send(Input::Text(text)).await?,
                        Typed::Key(keysym) => {
                            self.key(keysym, true).await?;
                            self.key(keysym, false).await?;
                        }
                    }
                }
            }
            Action::Key { keys: combo, ms } => {
                let keysyms = keys::parse_combo(combo).map_err(anyhow::Error::msg)?;
                self.press(&keysyms).await?;
                tokio::time::sleep(press_time(*ms)).await;
                for keysym in keysyms.iter().rev() {
                    self.key(*keysym, false).await?;
                }
            }
            Action::Hold {
                keys: None,
                button: None,
            } => {
                bail!("hold needs keys or a button")
            }
            Action::Hold {
                keys: combo,
                button,
            } => {
                if let Some(combo) = combo {
                    let mut keysyms = keys::parse_combo(combo).map_err(anyhow::Error::msg)?;
                    keysyms.retain(|keysym| !self.holds(Held::Key(*keysym)));
                    self.press(&keysyms).await?;
                }
                if let Some(button) = *button
                    && !self.holds(Held::Button(button))
                {
                    self.button(button, true).await?;
                }
            }
            Action::Release {
                keys: None,
                button: None,
            } => self.release_all().await,
            Action::Release {
                keys: combo,
                button,
            } => {
                if let Some(button) = *button
                    && self.holds(Held::Button(button))
                {
                    self.button(button, false).await?;
                }
                if let Some(combo) = combo {
                    let keysyms = keys::parse_combo(combo).map_err(anyhow::Error::msg)?;
                    for keysym in keysyms.into_iter().rev() {
                        if self.holds(Held::Key(keysym)) {
                            self.key(keysym, false).await?;
                        }
                    }
                }
            }
            Action::Turn { dx, dy } => {
                // As fractions, like a place.
                let image = self.image();
                let (w, h) = (image.0.max(1) as f64, image.1.max(1) as f64);
                self.send(Input::Nudge(dx / w, dy / h, self.place()))
                    .await?;
            }
            // Nothing for the pointer or the keyboard: the agent does these.
            _ => {}
        }
        Ok(())
    }
}

/// What to tell the user when the screen cannot be read.
fn screen_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "Allow Gesit under System Settings, Privacy & Security, Screen & System Audio Recording, then open it again"
    } else {
        "Gesit found no screen it can read; check that one is connected"
    }
}

/// What to tell the user when the pointer and keyboard cannot be driven.
fn input_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "Allow Gesit under System Settings, Privacy & Security, Accessibility, then open it again"
    } else {
        "Gesit cannot press keys in windows that run as administrator unless it does too"
    }
}

/// All screens, the main one first, and where each of them lies.
fn all_screens() -> Result<(Vec<xcap::Monitor>, Vec<Area>)> {
    let mut screens =
        xcap::Monitor::all().map_err(|e| anyhow!("could not list the screens: {e}"))?;
    if screens.is_empty() {
        bail!("no screen found");
    }
    // Sorting keeps the order of the rest.
    screens.sort_by_key(|screen| !screen.is_primary().unwrap_or(false));
    // The main screen does without its place. Another one is left out if it
    // has none: a click meant for it would land on the main screen.
    let main = area(&screens[0]).unwrap_or_default();
    let others = screens
        .split_off(1)
        .into_iter()
        .filter_map(|screen| area(&screen).map(|area| (screen, area)));
    let mut areas = vec![main];
    for (screen, area) in others {
        screens.push(screen);
        areas.push(area);
    }
    Ok((screens, areas))
}

fn area(screen: &xcap::Monitor) -> Option<Area> {
    Some(Area {
        x: screen.x().ok()?,
        y: screen.y().ok()?,
        width: screen.width().ok()?,
        height: screen.height().ok()?,
    })
}

/// What the screen thread works with.
struct Eyes<'a> {
    max_edge: u32,
    hub: &'a FrameHub,
    alive: &'a AtomicBool,
    busy_until: &'a Mutex<Instant>,
    /// The screen to read, asked for anew before every look.
    wanted: &'a AtomicUsize,
    /// Told which screen the newest frame is of.
    show: &'a watch::Sender<Shown>,
}

impl Eyes<'_> {
    /// Reads one screen into the hub until told to stop: often while it
    /// changes or is being acted on, seldom while it rests. Where the
    /// screens lie goes to `sized` once the first picture is in.
    fn watch(&self, sized: &std::sync::mpsc::SyncSender<Result<Vec<Area>, String>>) -> Result<()> {
        let (screens, areas) = all_screens()?;
        let mut rgb = Vec::new();
        let mut reading = 0;
        let mut image = None;
        // Whoever opened the screen has been told about the screens.
        let mut told = false;
        let mut misses = 0;
        while self.alive.load(Ordering::Relaxed) {
            let started = Instant::now();
            let wanted = self.wanted.load(Ordering::Relaxed).min(screens.len() - 1);
            if wanted != reading {
                (reading, image, misses) = (wanted, None, 0);
            }
            match screens[reading].capture_image() {
                Ok(picture) => {
                    misses = 0;
                    let from = (picture.width(), picture.height());
                    // The size is fixed by the first picture of a screen:
                    // the model's coordinates refer to it for as long as
                    // that one is looked at.
                    let size = *image.get_or_insert_with(|| fit(from.0, from.1, self.max_edge));
                    shrink_rgba(picture.as_raw(), from, size, &mut rgb);
                    self.hub.looked();
                    self.hub.offer(size.0, size.1, &mut rgb);
                    let shown = Shown {
                        screen: reading,
                        image: size,
                    };
                    self.show.send_if_modified(|before| {
                        let other = *before != shown;
                        *before = shown;
                        other
                    });
                    if !std::mem::replace(&mut told, true) {
                        let _ = sized.try_send(Ok(areas.clone()));
                    }
                }
                // A locked screen or a display that is switching gives
                // nothing for a moment; only a screen that stays away ends
                // the session.
                Err(e) => {
                    misses += 1;
                    if misses >= 25 {
                        if reading == 0 {
                            return Err(anyhow!("the screen can no longer be read: {e}"));
                        }
                        // Unplugged, most likely. The main one is left.
                        self.wanted.store(0, Ordering::Relaxed);
                    }
                }
            }
            self.rest(started, reading);
        }
        Ok(())
    }

    /// Waits until the next look, which an action, another screen that is
    /// asked for, or somebody who needs to know what is on the screen
    /// brings forward.
    fn rest(&self, started: Instant, reading: usize) {
        let now = Instant::now();
        let changed = now.duration_since(self.hub.state().last_change) < BUSY_FOR;
        let busy = changed || now < *self.busy_until.lock().unwrap();
        let attended = self.hub.attended();
        let pause = match (attended, busy) {
            (true, true) => BUSY_PAUSE,
            (true, false) | (false, true) => IDLE_PAUSE,
            (false, false) => REST_PAUSE,
        };
        let until = started + pause;
        while Instant::now() < until && self.alive.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(20));
            let acted = !busy && Instant::now() < *self.busy_until.lock().unwrap();
            let other = self.wanted.load(Ordering::Relaxed) != reading;
            if acted || other || (!attended && self.hub.attended()) {
                break;
            }
        }
    }
}

/// The input thread: owns the system's input interface, which must stay on
/// one thread, and does what it is sent, in order.
fn drive(
    jobs: Receiver<Job>,
    alive: &AtomicBool,
    opened: &std::sync::mpsc::SyncSender<Result<(), String>>,
) {
    let settings = Settings {
        // Gesit lets go of what it holds itself, and knows what that is.
        release_keys_when_dropped: true,
        // Real motion for a turn: by default it becomes a jump to a place on
        // the screen, which games that lock the pointer do not see.
        windows_subject_to_mouse_speed_and_acceleration_level: true,
        ..Settings::default()
    };
    let mut enigo = match Enigo::new(&settings) {
        Ok(enigo) => enigo,
        Err(e) => {
            let _ = opened.send(Err(format!(
                "pointer and keyboard control is not allowed: {e}"
            )));
            return;
        }
    };
    let _ = opened.send(Ok(()));
    while alive.load(Ordering::Relaxed) {
        let job = match jobs.recv_timeout(Duration::from_millis(250)) {
            Ok(job) => job,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        };
        let result = act(&mut enigo, job.input).map_err(|e| format!("{e:#}"));
        let _ = job.done.send(result);
    }
}

/// Where a screen lies in the units the pointer is moved in.
fn pointer_area(enigo: &Enigo, place: Place) -> Result<Area> {
    let main = enigo
        .main_display()
        .map_err(|e| anyhow!("the screen has no size: {e}"))?;
    Ok(in_pointer_units(place.screen, place.main, main))
}

fn act(enigo: &mut Enigo, input: Input) -> Result<()> {
    let done = match input {
        Input::Move(x, y, place) => {
            let (x, y) = on_screen(x, y, pointer_area(enigo, place)?);
            enigo.move_mouse(x, y, Coordinate::Abs)
        }
        Input::Nudge(x, y, place) => {
            let screen = pointer_area(enigo, place)?;
            let size = (screen.width, screen.height);
            let steps = turn_steps(
                x * f64::from(size.0),
                y * f64::from(size.1),
                size,
                (size.0 as i32, size.1 as i32),
            );
            for (dx, dy) in whole_steps(&steps) {
                enigo
                    .move_mouse(dx, dy, Coordinate::Rel)
                    .map_err(|e| anyhow!("the system refused the input: {e}"))?;
                std::thread::sleep(TURN_PAUSE);
            }
            return Ok(());
        }
        Input::Button(button, down) => {
            let button = match button {
                Button::Left => enigo::Button::Left,
                Button::Right => enigo::Button::Right,
                Button::Middle => enigo::Button::Middle,
            };
            enigo.button(button, direction(down))
        }
        Input::Scroll(axis, steps) => enigo.scroll(steps, axis),
        Input::Key(keysym, down) => {
            let named = keys::named(keysym).context("this key has no name on this system")?;
            let key = system_key(named).context("this key does not exist on this system")?;
            enigo.key(key, direction(down))
        }
        Input::Text(text) => enigo.text(&text),
    };
    done.map_err(|e| anyhow!("the system refused the input: {e}"))
}

fn direction(down: bool) -> Direction {
    if down {
        Direction::Press
    } else {
        Direction::Release
    }
}

/// The system's own name for a key.
fn system_key(key: Named) -> Option<Key> {
    Some(match key {
        Named::Control => Key::Control,
        Named::Shift => Key::Shift,
        Named::Alt => Key::Alt,
        Named::Meta => Key::Meta,
        Named::Return => Key::Return,
        Named::Tab => Key::Tab,
        Named::Escape => Key::Escape,
        Named::Backspace => Key::Backspace,
        Named::Delete => Key::Delete,
        Named::Home => Key::Home,
        Named::End => Key::End,
        Named::PageUp => Key::PageUp,
        Named::PageDown => Key::PageDown,
        Named::Left => Key::LeftArrow,
        Named::Up => Key::UpArrow,
        Named::Right => Key::RightArrow,
        Named::Down => Key::DownArrow,
        Named::CapsLock => Key::CapsLock,
        Named::Function(number) => function_key(number)?,
        Named::Char(' ') => Key::Space,
        Named::Char(c) => Key::Unicode(c),
        Named::Insert | Named::Menu | Named::PrintScreen => only_here(key)?,
    })
}

fn function_key(number: u8) -> Option<Key> {
    Some(match number {
        1 => Key::F1,
        2 => Key::F2,
        3 => Key::F3,
        4 => Key::F4,
        5 => Key::F5,
        6 => Key::F6,
        7 => Key::F7,
        8 => Key::F8,
        9 => Key::F9,
        10 => Key::F10,
        11 => Key::F11,
        12 => Key::F12,
        _ => return None,
    })
}

/// Keys a Windows keyboard has and a Mac keyboard does not.
#[cfg(target_os = "windows")]
fn only_here(key: Named) -> Option<Key> {
    match key {
        Named::Insert => Some(Key::Insert),
        Named::Menu => Some(Key::Apps),
        Named::PrintScreen => Some(Key::PrintScr),
        _ => None,
    }
}

#[cfg(not(target_os = "windows"))]
fn only_here(_key: Named) -> Option<Key> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_of_a_shortcut_exist_here() {
        for name in [
            "ctrl+c",
            "cmd+space",
            "alt+f4",
            "shift+tab",
            "esc",
            "delete",
        ] {
            for keysym in keys::parse_combo(name).unwrap() {
                let named = keys::named(keysym).unwrap();
                assert!(system_key(named).is_some(), "{name}");
            }
        }
    }
}
