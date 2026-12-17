//! What this computer is, in a file of its own that Gesit fills by itself from
//! what the system says. No model writes in it. The user may add lines, which
//! stay.

use crate::actions::ScreenInfo;

use super::one_line;

const TITLE: &str = "# This computer";
const INTRO: &str =
    "Gesit keeps the lines with a name before the colon up to date by itself.\nLines you add stay.";
const MAX_LINES: usize = 20;
const MAX_LETTERS: usize = 200;

const SYSTEM: &str = "System";
const DESKTOP: &str = "Desktop";
const SCREENS: &str = "Screens";
const MICROPHONE: &str = "Microphone";
const BROWSERS: &str = "Browsers with the companion";

/// What Gesit knows of the computer at the moment. What is empty is not known
/// now, and what was written of it before stays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    pub system: String,
    pub desktop: String,
    pub screens: Vec<ScreenInfo>,
    pub microphone: String,
    pub browser: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Device {
    pub lines: Vec<String>,
}

impl Device {
    pub fn parse(text: &str) -> Self {
        let lines = text
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                line.strip_prefix("- ").or_else(|| line.strip_prefix("* "))
            })
            .map(|line| one_line(line, MAX_LETTERS))
            .filter(|line| !line.is_empty())
            .take(MAX_LINES)
            .collect();
        Self { lines }
    }

    pub fn render(&self) -> String {
        let mut text = format!("{TITLE}\n\n{INTRO}\n\n");
        for line in &self.lines {
            text.push_str(&format!("- {line}\n"));
        }
        text
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.lines
            .iter()
            .find_map(|line| Some(line.strip_prefix(name)?.strip_prefix(':')?.trim()))
            .filter(|value| !value.is_empty())
    }

    fn set(&mut self, name: &str, value: &str) {
        let value = one_line(value, MAX_LETTERS - name.len() - 2);
        if value.is_empty() {
            return;
        }
        let line = format!("{name}: {value}");
        let known = |line: &String| {
            line.strip_prefix(name)
                .is_some_and(|rest| rest.starts_with(':'))
        };
        match self.lines.iter_mut().find(|line| known(line)) {
            Some(known) => *known = line,
            None => self.lines.push(line),
        }
    }

    pub fn refresh(&mut self, seen: &Seen) {
        self.set(SYSTEM, &seen.system);
        self.set(DESKTOP, &seen.desktop);
        self.set(SCREENS, &arrangement(&seen.screens));
        self.set(MICROPHONE, &seen.microphone);
        if let Some(browser) = &seen.browser {
            let known = self.get(BROWSERS).unwrap_or_default();
            let mut browsers: Vec<&str> =
                known.split(", ").filter(|name| !name.is_empty()).collect();
            let browser = one_line(browser, 40);
            if !browsers.contains(&browser.as_str()) {
                browsers.push(&browser);
            }
            let browsers = browsers.join(", ");
            self.set(BROWSERS, &browsers);
        }
    }

    /// All of it on one line. Empty when nothing is known.
    pub fn line(&self) -> String {
        self.lines.join("; ")
    }

    /// The computer in a few words, for who has to decide quickly.
    pub fn short(&self) -> String {
        [SYSTEM, DESKTOP, SCREENS]
            .iter()
            .filter_map(|name| self.get(name))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The screens with their sizes, and where each stands beside the first.
fn arrangement(screens: &[ScreenInfo]) -> String {
    let Some(first) = screens.first() else {
        return String::new();
    };
    let size = |screen: &ScreenInfo| format!("{}x{}", screen.width, screen.height);
    if screens.len() == 1 {
        return format!("one screen, {}", size(first));
    }
    let end = |at: i32, length: u32| at.saturating_add_unsigned(length);
    screens
        .iter()
        .map(|screen| {
            let ((x, y), (left, top)) = (screen.at, first.at);
            let side = if screen.n == first.n {
                ""
            } else if x >= end(left, first.width) {
                " to the right"
            } else if end(x, screen.width) <= left {
                " to the left"
            } else if y >= end(top, first.height) {
                " below"
            } else if end(y, screen.height) <= top {
                " above"
            } else {
                ""
            };
            format!("screen {} is {}{side}", screen.n, size(screen))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(n: usize, at: (i32, i32), (width, height): (u32, u32)) -> ScreenInfo {
        ScreenInfo {
            n,
            width,
            height,
            at,
            active: n == 1,
        }
    }

    #[test]
    fn the_computer_is_written_down_and_the_users_lines_stay() {
        let mut device = Device::default();
        device.refresh(&Seen {
            system: "Ubuntu 24.04".into(),
            desktop: "GNOME on Wayland".into(),
            screens: vec![screen(1, (0, 0), (1920, 1080))],
            microphone: "Desk Microphone".into(),
            browser: Some("Chrome".into()),
        });
        assert_eq!(Device::parse(&device.render()), device);
        let edited = format!("{}- The left hinge is loose\n", device.render());
        let mut device = Device::parse(&edited);
        device.refresh(&Seen {
            screens: vec![
                screen(1, (0, 0), (1920, 1080)),
                screen(2, (-1280, 100), (1280, 1024)),
                screen(3, (100, 1080), (1280, 1024)),
            ],
            browser: Some("Firefox".into()),
            ..Seen::default()
        });
        assert_eq!(
            device.lines,
            [
                "System: Ubuntu 24.04",
                "Desktop: GNOME on Wayland",
                "Screens: screen 1 is 1920x1080, screen 2 is 1280x1024 to the left, screen 3 is 1280x1024 below",
                "Microphone: Desk Microphone",
                "Browsers with the companion: Chrome, Firefox",
                "The left hinge is loose",
            ]
        );
        assert!(
            device
                .short()
                .starts_with("Ubuntu 24.04, GNOME on Wayland, screen 1")
        );
        assert!(!device.short().contains("Microphone"));
        assert_eq!(Device::default().short(), "");
    }
}
