//! Seeing and controlling the desktop through the XDG desktop portal: one
//! session gives both a live video stream of the screen and permission to
//! move the pointer and press keys. It works on Wayland without root, the
//! user approves it once, and the approval is remembered.

use std::os::fd::OwnedFd;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use ashpd::desktop::remote_desktop::{
    Axis, DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions, SelectedDevices,
};
use ashpd::desktop::screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType};
use ashpd::desktop::{PersistMode, Session};
use tokio::io::AsyncReadExt;
use tokio::process::Child;
use tokio::task::AbortHandle;

use crate::actions::{
    Action, Button, ScreenInfo, TURN_PAUSE, press_time, screen_index, to_desktop, turn_steps,
};
use crate::config::{Config, state_dir};
use crate::frames::{Feed, FrameHub, fit};
use crate::keys;
use crate::overlay::x11::{bar_monitor, is_monitor};

pub struct Desktop {
    portal: RemoteDesktop,
    session: Session<RemoteDesktop>,
    /// The screens the user shared, the one with Gesit's bar first.
    screens: Vec<Screen>,
    /// Which of them is looked at, and the way of its frames to the hub.
    feed: Arc<Feed>,
    captures: Vec<AbortHandle>,
    type_delay: Duration,
    /// Keys and buttons currently held, so a stopped task can let go of them.
    held: Mutex<Vec<Held>>,
}

/// One shared screen.
struct Screen {
    /// PipeWire node of its stream; pointer positions refer to it.
    node: u32,
    /// Its size in the units pointer positions use.
    logical: (i32, i32),
    /// Its place among the others, in the same units.
    position: (i32, i32),
    /// Size of the frames the model sees.
    image: (u32, u32),
    /// Its stream has not ended.
    alive: Arc<AtomicBool>,
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Key(i32),
    Button(i32),
}

fn button_code(button: Button) -> i32 {
    match button {
        Button::Left => keys::BTN_LEFT,
        Button::Right => keys::BTN_RIGHT,
        Button::Middle => keys::BTN_MIDDLE,
    }
}

/// Whether a failed start is tried once more with the desktop asking the
/// user: only when it was started from what the desktop remembered, since a
/// start that asked and was refused has the user's answer already.
fn asks_again(remembered: bool) -> bool {
    remembered
}

fn token_path() -> std::path::PathBuf {
    state_dir().join("portal-token")
}

impl Desktop {
    /// Opens the portal session and starts feeding frames into `hub`. The
    /// first time, the desktop shows a dialog asking the user to share the
    /// screen and allow control.
    pub async fn connect(config: &Config, hub: Arc<FrameHub>) -> Result<Arc<Self>> {
        let remembered = std::fs::metadata(token_path()).is_ok();
        match Self::open(config, hub.clone()).await {
            Err(error) if asks_again(remembered) => {
                // What the desktop remembered no longer gives a screen (the
                // displays changed, or it forgot): without the token it asks
                // the user, where it would otherwise fail the same way at
                // every start.
                crate::log!("the remembered screen sharing failed ({error:#}): asking again");
                Self::forget_screens()?;
                Self::open(config, hub).await
            }
            other => other,
        }
    }

    async fn open(config: &Config, hub: Arc<FrameHub>) -> Result<Arc<Self>> {
        let portal = RemoteDesktop::new()
            .await
            .context("the desktop portal is not available")?;
        let screencast = Screencast::new().await?;
        let session = portal.create_session(Default::default()).await?;
        let asked = Self::ask(&portal, &screencast, &session).await;
        let started = match asked {
            Ok(started) => started,
            Err(e) => {
                // A refused or failed request leaves nothing open behind,
                // so that the next one starts clean.
                let _ = session.close().await;
                return Err(e);
            }
        };
        let mut screens = Vec::new();
        for stream in started.streams() {
            let logical = stream.size().context("the shared screen has no size")?;
            screens.push(Screen {
                node: stream.pipe_wire_node_id(),
                logical,
                position: stream.position().unwrap_or_default(),
                image: fit(
                    logical.0.max(1) as u32,
                    logical.1.max(1) as u32,
                    config.screen.max_edge,
                ),
                alive: Arc::new(AtomicBool::new(true)),
            });
        }
        if screens.is_empty() {
            let _ = session.close().await;
            bail!("the desktop shared no screen");
        }
        // The portal does not say which screen is the main one; the display
        // the bar is drawn on does.
        let bar = tokio::task::spawn_blocking(bar_monitor)
            .await
            .unwrap_or_default();
        let has_bar = |screen: &Screen| {
            bar.is_some_and(|bar| is_monitor(screen.position, screen.logical, bar))
        };
        screens.sort_by_key(|screen| (!has_bar(screen), screen.position));
        let bar_on = has_bar(&screens[0]).then_some(0);
        let sizes = screens.iter().map(|screen| screen.image).collect();
        let feed = Arc::new(Feed::new(hub, sizes, bar_on));

        let max_fps = config.screen.max_fps;
        // From here on, leaving early ends the captures that run already.
        let mut desktop = Self {
            portal,
            session,
            screens,
            feed,
            captures: Vec::new(),
            type_delay: Duration::from_millis(config.agent.type_delay_ms),
            held: Mutex::new(Vec::new()),
        };
        for (number, screen) in desktop.screens.iter().enumerate() {
            // Every capture has a connection of its own: one that was used
            // cannot be used again by another process.
            let fd = screencast
                .open_pipe_wire_remote(&desktop.session, Default::default())
                .await?;
            // And another for a second try, see `spawn_capture`.
            let spare = if max_fps == 0 {
                None
            } else {
                screencast
                    .open_pipe_wire_remote(&desktop.session, Default::default())
                    .await
                    .ok()
            };
            let source = Source {
                screen: number,
                node: screen.node,
                image: screen.image,
                max_fps,
            };
            let alive = screen.alive.clone();
            let capture = spawn_capture(fd, spare, source, desktop.feed.clone(), alive)?;
            desktop.captures.push(capture);
        }
        Ok(Arc::new(desktop))
    }

    /// Asks the desktop for the pointer and keyboard and the screens, in
    /// the one session: a dialog unless what was allowed before is
    /// remembered.
    async fn ask(
        portal: &RemoteDesktop,
        screencast: &Screencast,
        session: &Session<RemoteDesktop>,
    ) -> Result<SelectedDevices> {
        let saved = std::fs::read_to_string(token_path()).ok();
        let saved = saved.as_deref().map(str::trim).filter(|t| !t.is_empty());
        portal
            .select_devices(
                session,
                SelectDevicesOptions::default()
                    .set_devices(DeviceType::KEYBOARD | DeviceType::POINTER)
                    .set_persist_mode(PersistMode::ExplicitlyRevoked)
                    .set_restore_token(saved),
            )
            .await?
            .response()
            .context("the desktop refused keyboard and pointer control")?;
        screencast
            .select_sources(
                session,
                SelectSourcesOptions::default()
                    .set_cursor_mode(CursorMode::EMBEDDED)
                    .set_sources(SourceType::MONITOR)
                    .set_multiple(true),
            )
            .await?
            .response()
            .context("the desktop refused screen sharing")?;
        let started = portal
            .start(session, None, Default::default())
            .await?
            .response()
            .context("screen sharing and control were not allowed")?;

        if let Some(token) = started.restore_token() {
            let path = token_path();
            if let Some(dir) = path.parent() {
                let _ = crate::private::folder(dir);
            }
            let _ = crate::private::write(&path, token);
        }
        if !started
            .devices()
            .contains(DeviceType::POINTER | DeviceType::KEYBOARD)
        {
            bail!("the desktop did not grant both keyboard and pointer control");
        }
        Ok(started)
    }

    /// Forgets which screens were shared, so that the next [`Self::connect`]
    /// has the desktop ask the user again.
    pub fn forget_screens() -> Result<()> {
        match std::fs::remove_file(token_path()) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(e).context("could not forget the screens that were shared")
            }
            _ => Ok(()),
        }
    }

    /// False once the stream of the screen that is looked at has ended (the
    /// user stopped sharing).
    pub fn is_alive(&self) -> bool {
        self.active().alive.load(Ordering::Relaxed)
    }

    pub async fn close(&self) {
        self.release_all().await;
        self.end_captures();
        let _ = self.session.close().await;
    }

    fn end_captures(&self) {
        for capture in &self.captures {
            capture.abort();
        }
        for screen in &self.screens {
            screen.alive.store(false, Ordering::Relaxed);
        }
    }

    /// The screen that is looked at and acted on.
    fn active(&self) -> &Screen {
        &self.screens[self.feed.active()]
    }

    /// Size of the frames the model sees.
    pub fn image(&self) -> (u32, u32) {
        self.active().image
    }

    /// The screens there are.
    pub fn screens(&self) -> Vec<ScreenInfo> {
        let active = self.feed.active();
        self.screens
            .iter()
            .enumerate()
            .map(|(number, screen)| ScreenInfo {
                n: number + 1,
                width: screen.logical.0.max(0) as u32,
                height: screen.logical.1.max(0) as u32,
                at: screen.position,
                active: number == active,
            })
            .collect()
    }

    /// Looks at another screen and acts on it from now on, counted from 1.
    pub async fn show(&self, n: usize) -> Result<()> {
        if n > 1 && self.screens.len() == 1 {
            bail!(
                "only one screen is shared; the user can share others with `gesit screens --reshare`"
            );
        }
        let number = screen_index(n, self.screens.len()).map_err(anyhow::Error::msg)?;
        if !self.screens[number].alive.load(Ordering::Relaxed) {
            bail!("screen {n} is no longer shared");
        }
        if !self.feed.show(number) {
            bail!("screen {n} has given no picture yet");
        }
        Ok(())
    }

    async fn pointer_to(&self, x: f64, y: f64) -> Result<()> {
        let screen = self.active();
        let (dx, dy) = to_desktop(x, y, screen.image, screen.logical);
        self.portal
            .notify_pointer_motion_absolute(&self.session, screen.node, dx, dy, Default::default())
            .await?;
        Ok(())
    }

    async fn button(&self, button: i32, down: bool) -> Result<()> {
        self.track(Held::Button(button), down);
        let state = if down {
            KeyState::Pressed
        } else {
            KeyState::Released
        };
        self.portal
            .notify_pointer_button(&self.session, button, state, Default::default())
            .await?;
        Ok(())
    }

    async fn key(&self, keysym: i32, down: bool) -> Result<()> {
        self.track(Held::Key(keysym), down);
        let state = if down {
            KeyState::Pressed
        } else {
            KeyState::Released
        };
        self.portal
            .notify_keyboard_keysym(&self.session, keysym, state, Default::default())
            .await?;
        Ok(())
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
                let code = button_code(button.unwrap_or(Button::Left));
                self.pointer_to(*x, *y).await?;
                for i in 0..count.unwrap_or(1).clamp(1, 3) {
                    if i > 0 {
                        tokio::time::sleep(Duration::from_millis(60)).await;
                    }
                    tokio::time::sleep(pause).await;
                    self.button(code, true).await?;
                    tokio::time::sleep(press_time(*ms)).await;
                    self.button(code, false).await?;
                }
            }
            Action::Move { x, y } => self.pointer_to(*x, *y).await?,
            Action::Drag { x, y, to_x, to_y } => {
                self.pointer_to(*x, *y).await?;
                tokio::time::sleep(pause).await;
                self.button(keys::BTN_LEFT, true).await?;
                // Applications only start a drag after seeing the pointer move.
                for step in 1..=8 {
                    let t = step as f64 / 8.0;
                    tokio::time::sleep(pause).await;
                    self.pointer_to(x + (to_x - x) * t, y + (to_y - y) * t)
                        .await?;
                }
                tokio::time::sleep(pause).await;
                self.button(keys::BTN_LEFT, false).await?;
            }
            Action::Scroll { x, y, dx, dy } => {
                self.pointer_to(*x, *y).await?;
                tokio::time::sleep(pause).await;
                for (axis, steps) in [(Axis::Vertical, *dy), (Axis::Horizontal, *dx)] {
                    if steps != 0 {
                        self.portal
                            .notify_pointer_axis_discrete(
                                &self.session,
                                axis,
                                steps.clamp(-50, 50),
                                Default::default(),
                            )
                            .await?;
                    }
                }
            }
            Action::Type { text } => {
                for c in text.chars() {
                    let keysym = keys::keysym_for_char(c);
                    self.key(keysym, true).await?;
                    self.key(keysym, false).await?;
                    if !self.type_delay.is_zero() {
                        tokio::time::sleep(self.type_delay).await;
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
                if let Some(button) = button.map(button_code)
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
                if let Some(button) = button.map(button_code)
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
                let screen = self.active();
                for (dx, dy) in turn_steps(*dx, *dy, screen.image, screen.logical) {
                    self.portal
                        .notify_pointer_motion(&self.session, dx, dy, Default::default())
                        .await?;
                    tokio::time::sleep(TURN_PAUSE).await;
                }
            }
            // Nothing for the pointer or the keyboard: the agent does these.
            _ => {}
        }
        Ok(())
    }
}

/// A screen session that is let go of, one that could not be opened to the
/// end included, must not leave captures running.
impl Drop for Desktop {
    fn drop(&mut self) {
        self.end_captures();
    }
}

/// What is captured, and how.
#[derive(Clone, Copy)]
struct Source {
    /// Which of the shared screens it is.
    screen: usize,
    /// PipeWire node of the screen stream.
    node: u32,
    /// Size of the frames.
    image: (u32, u32),
    /// The most frames a second to ask for, or 0.
    max_fps: u32,
}

/// A capture that asks for a limited rate and ends this soon was refused it.
const TRIAL: Duration = Duration::from_secs(3);

/// The GStreamer pipeline that turns the portal's PipeWire stream into raw
/// frames of exactly `width` x `height` on standard output.
///
/// The compositor sends a frame only when the screen changes, so an idle
/// screen costs nothing. `max_fps` is a wish put to the compositor, which
/// then sends fewer frames and still sends the final state. There is no rate
/// limiter in the pipeline itself on purpose: one could drop exactly that
/// last frame.
pub fn capture_args(node: u32, (width, height): (u32, u32), max_fps: u32) -> Vec<String> {
    let mut args = vec![
        "-q".to_string(),
        "pipewiresrc".into(),
        "fd=0".into(),
        format!("path={node}"),
        "!".into(),
    ];
    if max_fps > 0 {
        args.extend([format!("video/x-raw,max-framerate={max_fps}/1"), "!".into()]);
    }
    args.extend([
        "videoconvert".into(),
        "!".into(),
        "videoscale".into(),
        "!".into(),
        format!("video/x-raw,format=RGB,width={width},height={height}"),
        "!".into(),
        "fdsink".into(),
        "fd=1".into(),
        "sync=false".into(),
    ]);
    args
}

/// Starts the capture process on a PipeWire connection.
fn start_capture(pipewire: OwnedFd, source: Source) -> Result<Child> {
    // The connection is handed over as the child's standard input, which
    // needs no unsafe code to pass a file descriptor.
    tokio::process::Command::new("gst-launch-1.0")
        .args(capture_args(source.node, source.image, source.max_fps))
        .stdin(Stdio::from(pipewire))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context(
            "could not start gst-launch-1.0 (install gstreamer1.0-tools and gstreamer1.0-pipewire)",
        )
}

/// Passes frames on until the capture ends, and returns what it said went
/// wrong.
async fn pump(mut child: Child, source: Source, feed: &Feed) -> String {
    let (width, height) = source.image;
    let mut errors = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let mut buf = vec![0u8; (width * height * 3) as usize];
        while stdout.read_exact(&mut buf).await.is_ok() {
            feed.frame(source.screen, &mut buf);
        }
    }
    if let Some(mut stderr) = child.stderr.take() {
        let _ = tokio::time::timeout(
            Duration::from_millis(300),
            stderr.read_to_string(&mut errors),
        )
        .await;
    }
    let _ = child.kill().await;
    errors
}

/// Captures a screen into the feed for as long as it is shared. Where the
/// desktop turns the limit on the frame rate down, it is started once more
/// without, on the `spare` connection.
fn spawn_capture(
    pipewire: OwnedFd,
    spare: Option<OwnedFd>,
    source: Source,
    feed: Arc<Feed>,
    alive: Arc<AtomicBool>,
) -> Result<AbortHandle> {
    let child = start_capture(pipewire, source)?;
    let capture = tokio::spawn(async move {
        let pumping = pump(child, source, &feed);
        tokio::pin!(pumping);
        let early = tokio::time::timeout(TRIAL, &mut pumping).await;
        let errors = match early {
            Ok(errors) => match spare {
                Some(spare) => {
                    crate::log!(
                        "screen capture at {} frames a second ended at once, trying without a limit: {}",
                        source.max_fps,
                        crate::actions::shorten(errors.trim(), 300)
                    );
                    let unlimited = Source {
                        max_fps: 0,
                        ..source
                    };
                    match start_capture(spare, unlimited) {
                        Ok(child) => pump(child, unlimited, &feed).await,
                        Err(e) => format!("{e:#}"),
                    }
                }
                None => errors,
            },
            Err(_) => {
                drop(spare);
                pumping.await
            }
        };
        alive.store(false, Ordering::Relaxed);
        crate::log!(
            "capture of screen {} ended: {}",
            source.screen + 1,
            crate::actions::shorten(errors.trim(), 300)
        );
    });
    Ok(capture.abort_handle())
}

#[cfg(test)]
mod tests {
    use super::capture_args;

    #[test]
    fn the_capture_pipeline_asks_for_exact_rgb_frames() {
        let line = capture_args(57, (1280, 720), 30).join(" ");
        assert!(
            line.starts_with(
                "-q pipewiresrc fd=0 path=57 ! video/x-raw,max-framerate=30/1 ! videoconvert"
            ),
            "{line}"
        );
        assert!(line.contains("video/x-raw,format=RGB,width=1280,height=720"));
        assert!(line.ends_with("fdsink fd=1 sync=false"));
        assert!(!line.contains("videorate"), "every frame must get through");
        let free = capture_args(57, (1280, 720), 0).join(" ");
        assert!(
            free.starts_with("-q pipewiresrc fd=0 path=57 ! videoconvert"),
            "{free}"
        );
    }
}
