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
    Axis, DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions,
};
use ashpd::desktop::screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType};
use ashpd::desktop::{PersistMode, Session};
use tokio::io::AsyncReadExt;

use crate::actions::{Action, Button, to_desktop};
use crate::config::{Config, state_dir};
use crate::frames::{FrameHub, fit};
use crate::keys;

pub struct Desktop {
    portal: RemoteDesktop,
    session: Session<RemoteDesktop>,
    /// PipeWire node of the screen stream; pointer positions refer to it.
    node: u32,
    /// Size of the screen in the units pointer positions use.
    logical: (i32, i32),
    /// Size of the frames the model sees.
    pub image: (u32, u32),
    type_delay: Duration,
    /// Keys and buttons currently held, so a stopped task can let go of them.
    held: Mutex<Vec<Held>>,
    alive: Arc<AtomicBool>,
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Key(i32),
    Button(i32),
}

fn token_path() -> std::path::PathBuf {
    state_dir().join("portal-token")
}

impl Desktop {
    /// Opens the portal session and starts feeding frames into `hub`. The
    /// first time, the desktop shows a dialog asking the user to share the
    /// screen and allow control.
    pub async fn connect(config: &Config, hub: Arc<FrameHub>) -> Result<Arc<Self>> {
        let portal = RemoteDesktop::new()
            .await
            .context("the desktop portal is not available")?;
        let screencast = Screencast::new().await?;
        let session = portal.create_session(Default::default()).await?;

        let saved = std::fs::read_to_string(token_path()).ok();
        let saved = saved.as_deref().map(str::trim).filter(|t| !t.is_empty());
        portal
            .select_devices(
                &session,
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
                &session,
                SelectSourcesOptions::default()
                    .set_cursor_mode(CursorMode::EMBEDDED)
                    .set_sources(SourceType::MONITOR)
                    .set_multiple(false),
            )
            .await?
            .response()
            .context("the desktop refused screen sharing")?;
        let started = portal
            .start(&session, None, Default::default())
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
        let stream = started
            .streams()
            .first()
            .context("the desktop shared no screen")?;
        let node = stream.pipe_wire_node_id();
        let logical = stream.size().context("the shared screen has no size")?;
        let image = fit(
            logical.0.max(1) as u32,
            logical.1.max(1) as u32,
            config.screen.max_edge,
        );

        let fd = screencast
            .open_pipe_wire_remote(&session, Default::default())
            .await?;
        let alive = Arc::new(AtomicBool::new(true));
        spawn_capture(fd, node, image, hub, alive.clone())?;

        Ok(Arc::new(Self {
            portal,
            session,
            node,
            logical,
            image,
            type_delay: Duration::from_millis(config.agent.type_delay_ms),
            held: Mutex::new(Vec::new()),
            alive,
        }))
    }

    /// False once the screen stream has ended (the user stopped sharing).
    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    pub async fn close(&self) {
        self.release_all().await;
        let _ = self.session.close().await;
    }

    async fn pointer_to(&self, x: f64, y: f64) -> Result<()> {
        let (dx, dy) = to_desktop(x, y, self.image, self.logical);
        self.portal
            .notify_pointer_motion_absolute(&self.session, self.node, dx, dy, Default::default())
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

    fn track(&self, item: Held, down: bool) {
        let mut held = self.held.lock().unwrap();
        held.retain(|h| *h != item);
        if down {
            held.push(item);
        }
    }

    /// Lets go of every key and button still held. Called when a task is
    /// stopped half way through a shortcut or a drag.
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
            } => {
                let code = match button {
                    Some(Button::Right) => keys::BTN_RIGHT,
                    Some(Button::Middle) => keys::BTN_MIDDLE,
                    _ => keys::BTN_LEFT,
                };
                self.pointer_to(*x, *y).await?;
                for i in 0..count.unwrap_or(1).clamp(1, 3) {
                    if i > 0 {
                        tokio::time::sleep(Duration::from_millis(60)).await;
                    }
                    tokio::time::sleep(pause).await;
                    self.button(code, true).await?;
                    tokio::time::sleep(pause).await;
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
            Action::Key { keys: combo } => {
                let keysyms = keys::parse_combo(combo).map_err(anyhow::Error::msg)?;
                for keysym in &keysyms {
                    self.key(*keysym, true).await?;
                    if keys::is_modifier(*keysym) {
                        tokio::time::sleep(Duration::from_millis(8)).await;
                    }
                }
                tokio::time::sleep(pause).await;
                for keysym in keysyms.iter().rev() {
                    self.key(*keysym, false).await?;
                }
            }
            // Nothing for the pointer or the keyboard: the agent does these.
            _ => {}
        }
        Ok(())
    }
}

/// The GStreamer pipeline that turns the portal's PipeWire stream into raw
/// frames of exactly `width` x `height` on standard output.
///
/// There is no rate limit on purpose. The compositor sends a frame only when
/// the screen changes, so an idle screen costs nothing, and passing every
/// frame through means the newest one always shows the final state. A rate
/// limiter could drop exactly that last frame.
pub fn capture_args(node: u32, (width, height): (u32, u32)) -> Vec<String> {
    [
        "-q".to_string(),
        "pipewiresrc".into(),
        "fd=0".into(),
        format!("path={node}"),
        "!".into(),
        "videoconvert".into(),
        "!".into(),
        "videoscale".into(),
        "!".into(),
        format!("video/x-raw,format=RGB,width={width},height={height}"),
        "!".into(),
        "fdsink".into(),
        "fd=1".into(),
        "sync=false".into(),
    ]
    .to_vec()
}

fn spawn_capture(
    pipewire: OwnedFd,
    node: u32,
    image: (u32, u32),
    hub: Arc<FrameHub>,
    alive: Arc<AtomicBool>,
) -> Result<()> {
    // The PipeWire connection is handed over as the child's standard input,
    // which needs no unsafe code to pass a file descriptor.
    let mut child = tokio::process::Command::new("gst-launch-1.0")
        .args(capture_args(node, image))
        .stdin(Stdio::from(pipewire))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context(
            "could not start gst-launch-1.0 (install gstreamer1.0-tools and gstreamer1.0-pipewire)",
        )?;
    let mut stdout = child.stdout.take().context("no capture output")?;
    let mut stderr = child.stderr.take().context("no capture errors")?;

    tokio::spawn(async move {
        let (width, height) = image;
        let mut buf = vec![0u8; (width * height * 3) as usize];
        loop {
            if stdout.read_exact(&mut buf).await.is_err() {
                break;
            }
            hub.offer(width, height, &mut buf);
        }
        alive.store(false, Ordering::Relaxed);
        let mut errors = String::new();
        let _ = tokio::time::timeout(
            Duration::from_millis(300),
            stderr.read_to_string(&mut errors),
        )
        .await;
        let _ = child.kill().await;
        crate::log!(
            "screen capture ended: {}",
            crate::actions::shorten(errors.trim(), 300)
        );
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::capture_args;

    #[test]
    fn the_capture_pipeline_asks_for_exact_rgb_frames() {
        let line = capture_args(57, (1280, 720)).join(" ");
        assert!(
            line.starts_with("-q pipewiresrc fd=0 path=57 ! videoconvert"),
            "{line}"
        );
        assert!(line.contains("video/x-raw,format=RGB,width=1280,height=720"));
        assert!(line.ends_with("fdsink fd=1 sync=false"));
        assert!(!line.contains("videorate"), "every frame must get through");
    }
}
