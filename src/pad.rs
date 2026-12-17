//! The game controller: a virtual Xbox 360 pad, for games that are made for
//! one or need a stick that can be moved half way. Linux makes it through
//! the kernel's uinput, Windows through the ViGEmBus driver, and macOS has
//! no way to add one.
//!
//! It appears with the first action that needs it and stays until Gesit
//! closes: a controller that comes and goes confuses games.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// How long a button is down when the model does not say: long enough for a
/// game that looks at the controller once per picture.
const TAP: Duration = Duration::from_millis(60);
/// After letting go of buttons, before the next action: without it two
/// presses of the same button can look like one.
const BETWEEN: Duration = Duration::from_millis(30);
/// The shortest and the longest one action lasts, in milliseconds.
const SHORTEST_MS: u64 = 12;
const LONGEST_MS: u64 = 10_000;
/// What the system and a running game need to notice a new controller.
const APPEARS: Duration = Duration::from_millis(500);

/// The buttons by name. The values are those XInput gives them, which is
/// what Windows is told.
const BUTTONS: [(&str, u16); 15] = [
    ("a", A),
    ("b", B),
    ("x", X),
    ("y", Y),
    ("lb", LB),
    ("rb", RB),
    ("back", BACK),
    ("start", START),
    ("guide", GUIDE),
    ("ls", LS),
    ("rs", RS),
    ("up", UP),
    ("down", DOWN),
    ("left", LEFT),
    ("right", RIGHT),
];
const UP: u16 = 0x0001;
const DOWN: u16 = 0x0002;
const LEFT: u16 = 0x0004;
const RIGHT: u16 = 0x0008;
const START: u16 = 0x0010;
const BACK: u16 = 0x0020;
const LS: u16 = 0x0040;
const RS: u16 = 0x0080;
const LB: u16 = 0x0100;
const RB: u16 = 0x0200;
const GUIDE: u16 = 0x0400;
const A: u16 = 0x1000;
const B: u16 = 0x2000;
const X: u16 = 0x4000;
const Y: u16 = 0x8000;

/// A `pad` action as the model writes it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Wish {
    /// Where the sticks go: to the right and down, each from -1 to 1.
    pub left: Option<[f64; 2]>,
    pub right: Option<[f64; 2]>,
    /// How far the triggers are pulled, from 0 to 1.
    pub lt: Option<f64>,
    pub rt: Option<f64>,
    /// Buttons, joined with a plus.
    pub press: Option<String>,
    /// Keep all of this for that long, then let go of it.
    pub ms: Option<u64>,
}

impl Wish {
    /// The action in words, also one that cannot be done.
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        for (name, stick) in [("left", self.left), ("right", self.right)] {
            if let Some([x, y]) = stick {
                parts.push(format!("{name} stick {x},{y}"));
            }
        }
        for (name, trigger) in [("left", self.lt), ("right", self.rt)] {
            if let Some(pulled) = trigger {
                parts.push(format!("{name} trigger {pulled}"));
            }
        }
        if let Some(press) = &self.press {
            parts.push(format!("press {}", crate::actions::shorten(press, 60)));
        }
        let lasts = self
            .ms
            .map_or_else(String::new, |ms| format!(" for {ms} ms"));
        format!("controller: {}{lasts}", parts.join(", "))
    }

    /// The action as something that can be done, or what is wrong with it.
    pub fn read(&self) -> Result<Change> {
        for (name, stick) in [("left", self.left), ("right", self.right)] {
            if let Some([x, y]) = stick
                && !(within(x, -1.0) && within(y, -1.0))
            {
                bail!("\"{name}\" takes two numbers from -1 to 1, not {x},{y}");
            }
        }
        for (name, trigger) in [("lt", self.lt), ("rt", self.rt)] {
            if let Some(pulled) = trigger
                && !within(pulled, 0.0)
            {
                bail!("\"{name}\" takes a number from 0 to 1, not {pulled}");
            }
        }
        let change = Change {
            left: self.left,
            right: self.right,
            lt: self.lt,
            rt: self.rt,
            buttons: buttons(self.press.as_deref().unwrap_or_default())?,
            ms: self
                .ms
                .map(|ms| Duration::from_millis(ms.clamp(SHORTEST_MS, LONGEST_MS))),
        };
        if change
            == (Change {
                ms: change.ms,
                ..Change::default()
            })
        {
            bail!("pad needs a stick, a trigger or a button");
        }
        Ok(change)
    }
}

fn within(value: f64, least: f64) -> bool {
    (least..=1.0).contains(&value)
}

/// The buttons named in "a+rb".
fn buttons(press: &str) -> Result<u16> {
    let mut pressed = 0;
    for name in press.split('+').map(str::trim) {
        if name.is_empty() && press.trim().is_empty() {
            break;
        }
        let known = BUTTONS
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name));
        let Some((_, button)) = known else {
            let names: Vec<&str> = BUTTONS.iter().map(|(name, _)| *name).collect();
            bail!(
                "the controller has no button \"{name}\": there are {}",
                names.join(", ")
            );
        };
        pressed |= button;
    }
    Ok(pressed)
}

/// What a `pad` action changes about the controller, checked.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Change {
    left: Option<[f64; 2]>,
    right: Option<[f64; 2]>,
    lt: Option<f64>,
    rt: Option<f64>,
    buttons: u16,
    ms: Option<Duration>,
}

impl Change {
    /// The controller once the action has begun.
    fn begin(&self, now: &PadState) -> PadState {
        PadState {
            left: self.left.unwrap_or(now.left),
            right: self.right.unwrap_or(now.right),
            lt: self.lt.unwrap_or(now.lt),
            rt: self.rt.unwrap_or(now.rt),
            buttons: now.buttons | self.buttons,
        }
    }

    /// The controller once it is over. With a time, everything the action
    /// named goes back to rest. Without one only the buttons do: sticks and
    /// triggers stay until something else moves them.
    fn end(&self, now: &PadState) -> PadState {
        let rests = self.ms.is_some();
        let stick = |named: Option<[f64; 2]>, now: [f64; 2]| {
            if rests && named.is_some() {
                [0.0; 2]
            } else {
                now
            }
        };
        let trigger = |named: Option<f64>, now: f64| {
            if rests && named.is_some() { 0.0 } else { now }
        };
        PadState {
            left: stick(self.left, now.left),
            right: stick(self.right, now.right),
            lt: trigger(self.lt, now.lt),
            rt: trigger(self.rt, now.rt),
            buttons: now.buttons & !self.buttons,
        }
    }

    /// How long it lasts. None when nothing of it has to be undone.
    fn lasts(&self) -> Option<Duration> {
        self.ms.or((self.buttons != 0).then_some(TAP))
    }
}

/// Where everything on the controller is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PadState {
    pub left: [f64; 2],
    pub right: [f64; 2],
    pub lt: f64,
    pub rt: f64,
    /// The buttons that are down.
    pub buttons: u16,
}

/// A stick's direction in the steps a controller reports.
#[cfg(any(target_os = "linux", windows, test))]
fn stick_steps(value: f64) -> i16 {
    (value.clamp(-1.0, 1.0) * f64::from(i16::MAX)).round() as i16
}

/// A trigger in the steps a controller reports.
#[cfg(any(target_os = "linux", windows, test))]
fn trigger_steps(value: f64) -> u8 {
    (value.clamp(0.0, 1.0) * f64::from(u8::MAX)).round() as u8
}

/// The controller over the life of Gesit: made when it is first needed, and
/// kept from then on.
#[derive(Default)]
pub struct Controller(Mutex<Plugged>);

#[derive(Default)]
struct Plugged {
    pad: Option<Pad>,
    state: PadState,
}

impl Controller {
    /// Carries out a `pad` action.
    pub async fn perform(self: &Arc<Self>, wish: &Wish) -> Result<()> {
        let change = wish.read()?;
        if self.0.lock().unwrap().pad.is_none() {
            let controller = self.clone();
            tokio::task::spawn_blocking(move || controller.plug_in())
                .await
                .context("adding the controller was interrupted")??;
            tokio::time::sleep(APPEARS).await;
        }
        self.set(|now| change.begin(now))?;
        if let Some(lasts) = change.lasts() {
            tokio::time::sleep(lasts).await;
            self.set(|now| change.end(now))?;
            if change.buttons != 0 {
                tokio::time::sleep(BETWEEN).await;
            }
        }
        Ok(())
    }

    fn plug_in(&self) -> Result<()> {
        let mut plugged = self.0.lock().unwrap();
        if plugged.pad.is_none() {
            plugged.pad = Some(Pad::open()?);
            plugged.state = PadState::default();
            crate::log!("the game controller is plugged in");
        }
        Ok(())
    }

    fn set(&self, next: impl Fn(&PadState) -> PadState) -> Result<()> {
        let mut plugged = self.0.lock().unwrap();
        let state = next(&plugged.state);
        let pad = plugged.pad.as_mut().context("the controller is gone")?;
        if let Err(e) = pad.set(&state) {
            // The next action makes a new one.
            *plugged = Plugged::default();
            return Err(e);
        }
        plugged.state = state;
        Ok(())
    }

    /// Centres the sticks and lets go of the triggers and buttons.
    pub fn let_go(&self) {
        let moved = {
            let plugged = self.0.lock().unwrap();
            plugged.pad.is_some() && plugged.state != PadState::default()
        };
        if moved && let Err(e) = self.set(|_| PadState::default()) {
            crate::log!("the game controller could not be released: {e:#}");
        }
    }

    /// Takes the controller away, when Gesit closes.
    pub fn unplug(&self) {
        *self.0.lock().unwrap() = Plugged::default();
    }
}

/// Whether a controller could be added here, found out without adding one.
pub fn within_reach() -> Result<()> {
    system::within_reach()
}

pub use system::Pad;

#[cfg(target_os = "linux")]
mod system {
    use anyhow::{Context, Result};
    use evdev::uinput::VirtualDevice;
    use evdev::{
        AbsInfo, AbsoluteAxisCode, AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode,
        UinputAbsSetup,
    };

    use super::*;

    const NEEDS: &str =
        "The game controller needs access to /dev/uinput: run `gesit setup --pad` once";

    /// The buttons that are keys to Linux; the directions are an axis. X and
    /// Y are called north and west there, as the driver of the real pad
    /// does, although X is on the left.
    const KEYS: [(u16, KeyCode); 11] = [
        (A, KeyCode::BTN_SOUTH),
        (B, KeyCode::BTN_EAST),
        (X, KeyCode::BTN_NORTH),
        (Y, KeyCode::BTN_WEST),
        (LB, KeyCode::BTN_TL),
        (RB, KeyCode::BTN_TR),
        (BACK, KeyCode::BTN_SELECT),
        (START, KeyCode::BTN_START),
        (GUIDE, KeyCode::BTN_MODE),
        (LS, KeyCode::BTN_THUMBL),
        (RS, KeyCode::BTN_THUMBR),
    ];

    pub struct Pad(VirtualDevice);

    impl Pad {
        pub fn open() -> Result<Pad> {
            let builder = VirtualDevice::builder().context(NEEDS)?;
            let keys: AttributeSet<KeyCode> = KEYS.iter().map(|(_, key)| *key).collect();
            let mut builder = builder
                .name("Microsoft X-Box 360 pad")
                .input_id(InputId::new(BusType::BUS_USB, 0x045e, 0x028e, 0x0110))
                .with_keys(&keys)?;
            let stick = AbsInfo::new(0, -32768, 32767, 16, 128, 0);
            let trigger = AbsInfo::new(0, 0, 255, 0, 0, 0);
            let direction = AbsInfo::new(0, -1, 1, 0, 0, 0);
            for (axis, range) in [
                (AbsoluteAxisCode::ABS_X, stick),
                (AbsoluteAxisCode::ABS_Y, stick),
                (AbsoluteAxisCode::ABS_RX, stick),
                (AbsoluteAxisCode::ABS_RY, stick),
                (AbsoluteAxisCode::ABS_Z, trigger),
                (AbsoluteAxisCode::ABS_RZ, trigger),
                (AbsoluteAxisCode::ABS_HAT0X, direction),
                (AbsoluteAxisCode::ABS_HAT0Y, direction),
            ] {
                builder = builder.with_absolute_axis(&UinputAbsSetup::new(axis, range))?;
            }
            let device = builder
                .build()
                .context("the system did not add the game controller")?;
            Ok(Pad(device))
        }

        pub fn set(&mut self, state: &PadState) -> Result<()> {
            self.0
                .emit(&events(state))
                .context("the game controller no longer answers")
        }
    }

    /// The whole state as events. The kernel passes on what has changed.
    fn events(state: &PadState) -> Vec<InputEvent> {
        let down = |button: u16| i32::from(state.buttons & button != 0);
        // Down is the larger number here, as it is on the screen.
        let axes: [(AbsoluteAxisCode, i32); 8] = [
            (AbsoluteAxisCode::ABS_X, stick_steps(state.left[0]).into()),
            (AbsoluteAxisCode::ABS_Y, stick_steps(state.left[1]).into()),
            (AbsoluteAxisCode::ABS_RX, stick_steps(state.right[0]).into()),
            (AbsoluteAxisCode::ABS_RY, stick_steps(state.right[1]).into()),
            (AbsoluteAxisCode::ABS_Z, trigger_steps(state.lt).into()),
            (AbsoluteAxisCode::ABS_RZ, trigger_steps(state.rt).into()),
            (AbsoluteAxisCode::ABS_HAT0X, down(RIGHT) - down(LEFT)),
            (AbsoluteAxisCode::ABS_HAT0Y, down(DOWN) - down(UP)),
        ];
        let axes = axes
            .iter()
            .map(|(axis, value)| InputEvent::new(EventType::ABSOLUTE.0, axis.0, *value));
        let keys = KEYS
            .iter()
            .map(|(button, key)| InputEvent::new(EventType::KEY.0, key.0, down(*button)));
        axes.chain(keys).collect()
    }

    pub fn within_reach() -> Result<()> {
        // Opening it adds no device; that takes more than this.
        std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/uinput")
            .map(drop)
            .map_err(|_| anyhow::anyhow!(NEEDS))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_whole_controller_is_told_to_the_kernel() {
            let events = events(&PadState {
                left: [1.0, -1.0],
                rt: 1.0,
                buttons: X | UP | RIGHT,
                ..PadState::default()
            });
            assert_eq!(events.len(), 8 + KEYS.len());
            let value = |kind: EventType, code: u16| {
                events
                    .iter()
                    .find(|event| event.event_type() == kind && event.code() == code)
                    .unwrap()
                    .value()
            };
            let axis = |axis: AbsoluteAxisCode| value(EventType::ABSOLUTE, axis.0);
            assert_eq!(axis(AbsoluteAxisCode::ABS_X), 32767);
            assert_eq!(axis(AbsoluteAxisCode::ABS_Y), -32767, "up is negative");
            assert_eq!(axis(AbsoluteAxisCode::ABS_RZ), 255);
            assert_eq!(axis(AbsoluteAxisCode::ABS_Z), 0);
            assert_eq!(axis(AbsoluteAxisCode::ABS_HAT0X), 1);
            assert_eq!(axis(AbsoluteAxisCode::ABS_HAT0Y), -1);
            assert_eq!(value(EventType::KEY, KeyCode::BTN_NORTH.0), 1);
            assert_eq!(value(EventType::KEY, KeyCode::BTN_SOUTH.0), 0);
        }
    }
}

#[cfg(windows)]
mod system {
    use anyhow::{Context, Result, anyhow};
    use vigem_client::{Client, Error, TargetId, XButtons, XGamepad, Xbox360Wired};

    use super::*;

    pub struct Pad(Xbox360Wired<Client>);

    fn connect() -> Result<Client> {
        Client::connect().map_err(|e| match e {
            Error::BusNotFound => {
                anyhow!("The game controller needs the ViGEmBus driver, which is not installed")
            }
            e => anyhow!("the ViGEmBus driver does not answer: {e}"),
        })
    }

    impl Pad {
        pub fn open() -> Result<Pad> {
            let mut target = Xbox360Wired::new(connect()?, TargetId::XBOX360_WIRED);
            target
                .plugin()
                .and_then(|()| target.wait_ready())
                .context("the system did not add the game controller")?;
            Ok(Pad(target))
        }

        pub fn set(&mut self, state: &PadState) -> Result<()> {
            // Up is the larger number here, unlike on the screen.
            let gamepad = XGamepad {
                buttons: XButtons { raw: state.buttons },
                left_trigger: trigger_steps(state.lt),
                right_trigger: trigger_steps(state.rt),
                thumb_lx: stick_steps(state.left[0]),
                thumb_ly: stick_steps(-state.left[1]),
                thumb_rx: stick_steps(state.right[0]),
                thumb_ry: stick_steps(-state.right[1]),
            };
            self.0
                .update(&gamepad)
                .context("the game controller no longer answers")
        }
    }

    pub fn within_reach() -> Result<()> {
        connect().map(drop)
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod system {
    use anyhow::{Result, bail};

    use super::*;

    /// There never is one.
    pub struct Pad(std::convert::Infallible);

    impl Pad {
        pub fn open() -> Result<Pad> {
            within_reach()?;
            bail!("no game controller here")
        }

        pub fn set(&mut self, _state: &PadState) -> Result<()> {
            match self.0 {}
        }
    }

    pub fn within_reach() -> Result<()> {
        bail!("A game controller cannot be added on macOS; use keys and the pointer")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(json: &str) -> Wish {
        serde_json::from_str(json).unwrap()
    }

    fn problem(json: &str) -> String {
        wish(json).read().unwrap_err().to_string()
    }

    #[test]
    fn buttons_are_named_and_joined() {
        assert_eq!(buttons("a+rb").unwrap(), A | RB);
        assert_eq!(buttons(" A + Start ").unwrap(), A | START);
        assert_eq!(buttons("").unwrap(), 0);
        for (name, button) in BUTTONS {
            assert_eq!(buttons(name).unwrap(), button);
        }
        let mut all: Vec<u16> = BUTTONS.iter().map(|(_, button)| *button).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), BUTTONS.len(), "every button is another one");
        let error = buttons("a+turbo").unwrap_err().to_string();
        assert!(
            error.contains("\"turbo\"") && error.contains("rb"),
            "{error}"
        );
        assert!(buttons("a+").is_err());
    }

    #[test]
    fn what_a_controller_cannot_do_is_said() {
        assert!(problem(r#"{"left":[1.5,0]}"#).contains("from -1 to 1"));
        assert!(problem(r#"{"right":[0,-2]}"#).contains("\"right\""));
        assert!(problem(r#"{"lt":-0.1}"#).contains("from 0 to 1"));
        assert!(problem(r#"{"rt":100}"#).contains("\"rt\""));
        assert!(problem(r#"{"press":"select"}"#).contains("no button"));
        assert!(problem("{}").contains("needs a stick"));
        assert!(problem(r#"{"ms":500}"#).contains("needs a stick"));
        // Back to the middle is something to do.
        assert!(wish(r#"{"left":[0,0]}"#).read().is_ok());
    }

    #[test]
    fn with_a_time_everything_named_goes_back_to_rest() {
        let driving = PadState {
            rt: 1.0,
            ..PadState::default()
        };
        let steer = wish(r#"{"left":[-0.5,0],"press":"a","ms":400}"#)
            .read()
            .unwrap();
        assert_eq!(steer.lasts(), Some(Duration::from_millis(400)));
        let during = steer.begin(&driving);
        assert_eq!(
            (during.left, during.rt, during.buttons),
            ([-0.5, 0.0], 1.0, A)
        );
        // The trigger was set before and by another action: it stays.
        assert_eq!(steer.end(&during), driving);
        let long = wish(r#"{"rt":1,"ms":999999}"#).read().unwrap();
        assert_eq!(long.lasts(), Some(Duration::from_secs(10)));
        assert_eq!(long.end(&driving), PadState::default());
    }

    #[test]
    fn without_a_time_sticks_stay_and_buttons_are_tapped() {
        let run = wish(r#"{"left":[0,-1],"rt":0.5}"#).read().unwrap();
        assert_eq!(run.lasts(), None);
        let running = run.begin(&PadState::default());
        assert_eq!((running.left, running.rt), ([0.0, -1.0], 0.5));
        let jump = wish(r#"{"press":"a"}"#).read().unwrap();
        assert_eq!(jump.lasts(), Some(TAP));
        let jumping = jump.begin(&running);
        assert_eq!((jumping.left, jumping.buttons), ([0.0, -1.0], A));
        assert_eq!(jump.end(&jumping), running);
    }

    #[test]
    fn sticks_and_triggers_reach_their_ends() {
        assert_eq!([-1.0, 0.0, 1.0].map(stick_steps), [-32767, 0, 32767]);
        assert_eq!(stick_steps(0.5), 16384);
        assert_eq!([0.0, 1.0].map(trigger_steps), [0, 255]);
    }

    #[test]
    fn a_controller_action_is_put_in_words() {
        assert_eq!(
            wish(r#"{"left":[0.7,-1],"rt":1,"press":"a+rb","ms":400}"#).describe(),
            "controller: left stick 0.7,-1, right trigger 1, press a+rb for 400 ms"
        );
        assert_eq!(
            wish(r#"{"press":"start"}"#).describe(),
            "controller: press start"
        );
    }

    #[tokio::test]
    async fn a_wrong_action_never_plugs_a_controller_in() {
        let controller = Arc::new(Controller::default());
        assert!(controller.perform(&Wish::default()).await.is_err());
        assert!(controller.0.lock().unwrap().pad.is_none());
        // Nothing to let go of, and nothing to take away.
        controller.let_go();
        controller.unplug();
    }
}
