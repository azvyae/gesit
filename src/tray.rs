//! The system tray icon: shows what Gesit is doing and holds the few
//! controls worth having one click away.
//!
//! Linux only so far. On Windows and macOS there is no icon yet and
//! [`start`] gives nothing back; the settings window holds the same
//! controls, and the types stay so the rest of Gesit reads the same.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use tokio::sync::mpsc::UnboundedSender;

use crate::wishes::Mode;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrayCommand {
    ToggleListen,
    Stop,
    SetAutoApprove(bool),
    Approve(bool),
    /// Show what the computer plays as text, or stop.
    Captions(bool),
    /// What Gesit is there for: assistant, meeting or coding.
    Mode(Mode),
    /// Open the panel, or bring it to the front.
    Panel,
    /// Open the settings window.
    Settings,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Activity {
    Idle,
    Listening,
    Working,
    /// Waiting for the user to approve a risky action.
    Asking,
}

/// What the tray shows of Gesit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub activity: Activity,
    pub listening: bool,
    pub auto_approve: bool,
    pub screen_shared: bool,
    /// Captions are on the bar.
    pub captions: bool,
    pub mode: Mode,
}

/// How each mode is named in the menu: what it is for, in a few words.
fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::Assistant => "Assistant: do what I say",
        Mode::Meeting => "Meeting: help me answer, write it down",
        Mode::Coding => "Coding: show the code to write",
    }
}

impl Shown {
    fn headline(&self) -> String {
        match self.activity {
            Activity::Idle | Activity::Listening if self.mode == Mode::Meeting => {
                "Gesit: in a meeting, writing it down".into()
            }
            Activity::Idle | Activity::Listening if self.mode == Mode::Coding => {
                "Gesit: coding with you".into()
            }
            Activity::Idle if self.screen_shared => "Gesit: ready, not listening".into(),
            Activity::Idle => "Gesit: screen not shared".into(),
            Activity::Listening => "Gesit: listening".into(),
            Activity::Working => "Gesit: working".into(),
            Activity::Asking => "Gesit: waiting for your approval".into(),
        }
    }
}

/// The icon once it is up.
#[cfg(target_os = "linux")]
#[derive(Clone)]
pub struct Handle(ksni::Handle<Tray>);

/// There is no icon on this system, so there is never one of these.
#[cfg(not(target_os = "linux"))]
#[derive(Clone)]
pub enum Handle {}

/// Puts the icon in the tray. None where there is no tray to put it in.
#[cfg(target_os = "linux")]
pub async fn start(
    shown: Shown,
    provider: String,
    commands: UnboundedSender<TrayCommand>,
) -> Option<Handle> {
    use ksni::TrayMethods;
    let tray = Tray {
        shown,
        provider,
        commands,
    };
    // A tray host that is not there yet (a session still starting, a
    // locked screen) is waited for: the icon shows up when it does.
    match tray.assume_sni_available(true).spawn().await {
        Ok(handle) => Some(Handle(handle)),
        // No session bus: everything still works from the command line.
        Err(e) => {
            crate::log!("no system tray: {e}");
            None
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub async fn start(
    _shown: Shown,
    _provider: String,
    _commands: UnboundedSender<TrayCommand>,
) -> Option<Handle> {
    None
}

impl Handle {
    /// Makes the icon and its menu show the current state.
    #[cfg(target_os = "linux")]
    pub async fn show(&self, shown: Shown) {
        self.0.update(|tray: &mut Tray| tray.shown = shown).await;
    }

    #[cfg(not(target_os = "linux"))]
    pub async fn show(&self, _shown: Shown) {
        match *self {}
    }
}

#[cfg(target_os = "linux")]
pub struct Tray {
    shown: Shown,
    provider: String,
    commands: UnboundedSender<TrayCommand>,
}

#[cfg(target_os = "linux")]
impl Tray {
    fn send(&self, command: TrayCommand) {
        let _ = self.commands.send(command);
    }

    fn headline(&self) -> String {
        self.shown.headline()
    }
}

#[cfg(target_os = "linux")]
impl ksni::Tray for Tray {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "gesit".into()
    }

    fn title(&self) -> String {
        self.headline()
    }

    fn icon_name(&self) -> String {
        match self.shown.activity {
            Activity::Idle => "input-mouse-symbolic",
            Activity::Listening => "audio-input-microphone-symbolic",
            Activity::Working => "system-run-symbolic",
            Activity::Asking => "dialog-warning-symbolic",
        }
        .into()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: self.headline(),
            description: self.provider.clone(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::{CheckmarkItem, MenuItem, RadioGroup, RadioItem, StandardItem};

        let mut items = vec![
            StandardItem {
                label: self.headline(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: self.provider.clone(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
        ];
        if self.shown.activity == Activity::Asking {
            items.push(
                StandardItem {
                    label: "Allow the action".into(),
                    activate: Box::new(|tray: &mut Self| tray.send(TrayCommand::Approve(true))),
                    ..Default::default()
                }
                .into(),
            );
            items.push(
                StandardItem {
                    label: "Deny the action".into(),
                    activate: Box::new(|tray: &mut Self| tray.send(TrayCommand::Approve(false))),
                    ..Default::default()
                }
                .into(),
            );
            items.push(MenuItem::Separator);
        }
        items.push(
            CheckmarkItem {
                label: "Listen to my voice".into(),
                checked: self.shown.listening,
                activate: Box::new(|tray: &mut Self| tray.send(TrayCommand::ToggleListen)),
                ..Default::default()
            }
            .into(),
        );
        items.push(MenuItem::Separator);
        items.push(
            RadioGroup {
                selected: Mode::ALL
                    .iter()
                    .position(|mode| *mode == self.shown.mode)
                    .unwrap_or(0),
                select: Box::new(|tray: &mut Self, chosen| {
                    if let Some(mode) = Mode::ALL.get(chosen) {
                        tray.send(TrayCommand::Mode(*mode));
                    }
                }),
                options: Mode::ALL
                    .iter()
                    .map(|mode| RadioItem {
                        label: mode_label(*mode).into(),
                        ..Default::default()
                    })
                    .collect(),
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Open the panel".into(),
                activate: Box::new(|tray: &mut Self| tray.send(TrayCommand::Panel)),
                ..Default::default()
            }
            .into(),
        );
        items.push(MenuItem::Separator);
        items.push(
            CheckmarkItem {
                label: "Captions of what the computer plays".into(),
                checked: self.shown.captions,
                activate: Box::new(|tray: &mut Self| {
                    tray.send(TrayCommand::Captions(!tray.shown.captions))
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Stop".into(),
                enabled: matches!(self.shown.activity, Activity::Working | Activity::Asking),
                activate: Box::new(|tray: &mut Self| tray.send(TrayCommand::Stop)),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            CheckmarkItem {
                label: "Run risky actions without asking".into(),
                checked: self.shown.auto_approve,
                activate: Box::new(|tray: &mut Self| {
                    tray.send(TrayCommand::SetAutoApprove(!tray.shown.auto_approve))
                }),
                ..Default::default()
            }
            .into(),
        );
        items.push(MenuItem::Separator);
        items.push(
            StandardItem {
                label: "Settings…".into(),
                activate: Box::new(|tray: &mut Self| tray.send(TrayCommand::Settings)),
                ..Default::default()
            }
            .into(),
        );
        items.push(
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|tray: &mut Self| tray.send(TrayCommand::Quit)),
                ..Default::default()
            }
            .into(),
        );
        items
    }
}
