//! What belongs to one application or website in the memory: where a fact
//! was seen on the screen (`Place`), the note of a task done there (`Task`,
//! `step`), and which application is in front (`in_front`, `is_in_front`).
//!
//! A fact may have a place: where in the window it was seen, as fractions,
//! and how large the window was. It is a hint to look there first, never
//! something to click on unseen.

use serde::{Deserialize, Serialize};

use crate::actions::{Action, shorten};
use crate::front::{Front, View};

use super::{key, one_line};

const MAX_TASK_LETTERS: usize = 400;
/// How much of a request is kept, and how many of its steps.
const REQUEST_ROOM: usize = 160;
const MAX_STEPS: usize = 12;
/// A window whose sides differ by more than this is laid out differently.
const SAME_SIZE: f64 = 0.15;
/// How far from a place a click still is one on it.
const NEAR: f64 = 0.025;

/// Where something was seen: from the left and the top of the window, or of
/// the whole screen where the system does not say where windows are.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    /// The size of that window or screen then.
    pub size: (u32, u32),
    pub window: bool,
}

impl Place {
    /// The place of a point of the picture, given as fractions of it.
    pub fn at(view: &View, x: f64, y: f64) -> Self {
        let within = |part: f64| (0.0..=1.0).contains(&part);
        if let Some(area) = view.window {
            let (across, down) = ((x - area.left) / area.width, (y - area.top) / area.height);
            if within(across) && within(down) {
                return Self {
                    x: across,
                    y: down,
                    size: area.size,
                    window: true,
                };
            }
        }
        Self {
            x: x.clamp(0.0, 1.0),
            y: y.clamp(0.0, 1.0),
            size: view.screen,
            window: false,
        }
    }

    /// Whether what is in view now is as large as it was then.
    pub fn fits(&self, view: &View) -> bool {
        let now = match self.window {
            true => view.window.map(|area| area.size),
            false => Some(view.screen),
        };
        let alike = |now: u32, then: u32| {
            f64::from(now.abs_diff(then)) <= SAME_SIZE * f64::from(then.max(1))
        };
        now.is_some_and(|now| alike(now.0, self.size.0) && alike(now.1, self.size.1))
    }

    /// Whether a point of the picture is this place.
    pub fn is_at(&self, view: &View, x: f64, y: f64) -> bool {
        let whole = View {
            window: view.window.filter(|_| self.window),
            ..*view
        };
        let there = Self::at(&whole, x, y);
        self.fits(view)
            && there.window == self.window
            && (there.x - self.x).abs() <= NEAR
            && (there.y - self.y).abs() <= NEAR
    }

    /// As it is told to the model, behind the fact.
    pub fn text(&self) -> String {
        format!(
            "(at {:.3}, {:.3} of the {}x{} {})",
            self.x,
            self.y,
            self.size.0,
            self.size.1,
            if self.window { "window" } else { "screen" }
        )
    }

    /// A place that came from a file is only taken when it makes sense.
    pub fn is_sound(&self) -> bool {
        let part = |at: f64| (0.0..=1.0).contains(&at);
        part(self.x) && part(self.y) && self.size.0 > 0 && self.size.1 > 0
    }
}

/// A fact with its place, as the model is told: the place is left out where
/// what is in view has another size than it had then.
pub fn told(text: &str, place: Option<&Place>, view: Option<&View>) -> String {
    match place {
        Some(place) if view.is_none_or(|view| place.fits(view)) => {
            format!("{text} {}", place.text())
        }
        _ => text.to_string(),
    }
}

// --- Tasks ---------------------------------------------------------------------

/// A request that was carried out. How it ended is all that is kept of what
/// the model said: its words may be a page's.
#[derive(Debug, Clone, PartialEq)]
pub struct Task<'a> {
    /// Such as `2026-12-17`.
    pub day: &'a str,
    pub request: &'a str,
    pub steps: &'a [String],
    pub done: bool,
}

impl Task<'_> {
    pub fn line(&self) -> String {
        let request = shorten(&one_line(self.request, usize::MAX), REQUEST_ROOM);
        let request = request.replace('"', "'").replace("->", "to");
        let mut steps: Vec<(&str, usize)> = Vec::new();
        for step in self.steps {
            match steps.last_mut() {
                Some((last, times)) if last == step => *times += 1,
                _ => steps.push((step, 1)),
            }
        }
        let left_out = steps.len().saturating_sub(MAX_STEPS);
        let mut steps: Vec<String> = steps
            .into_iter()
            .take(MAX_STEPS)
            .map(|(step, times)| match times {
                1 => step.to_string(),
                _ => format!("{step} ({times} times)"),
            })
            .collect();
        if left_out > 0 {
            steps.push(format!("{left_out} more steps"));
        }
        let end = if self.done { "done" } else { "failed" };
        let line = format!(
            "{}: \"{request}\" -> {}; {end}",
            self.day,
            shorten(&steps.join(", "), MAX_TASK_LETTERS - REQUEST_ROOM - 40)
        );
        one_line(&line, MAX_TASK_LETTERS)
    }
}

/// An action in a few words, for the note of a task. Never what was typed,
/// nor a letter that was pressed: it may be a password's. None for what is
/// not worth a word. `picture` is the size its coordinates refer to.
pub fn step(action: &Action, picture: (u32, u32)) -> Option<String> {
    let at = |x: f64, y: f64| {
        let part = |at: f64, whole: u32| (at / f64::from(whole.max(1))).clamp(0.0, 1.0);
        format!("{:.2}, {:.2}", part(x, picture.0), part(y, picture.1))
    };
    Some(match action {
        Action::Click {
            x,
            y,
            button,
            count,
            ..
        } => {
            let how = match button {
                Some(crate::actions::Button::Right) => "right-clicked",
                _ if count.unwrap_or(1) > 1 => "double-clicked",
                _ => "clicked",
            };
            format!("{how} at {} of the screen", at(*x, *y))
        }
        Action::Drag { .. } => "dragged".into(),
        Action::Scroll { .. } => "scrolled".into(),
        Action::Type { .. } => "typed text".into(),
        Action::Key { keys, .. }
        | Action::Hold {
            keys: Some(keys), ..
        } => match is_a_command(keys) {
            true => format!("pressed {}", keys.trim().to_lowercase()),
            false => "pressed a key".into(),
        },
        Action::Pad(_) => "used the game controller".into(),
        Action::Open { app: Some(app), .. } => format!("opened {}", shorten(app.trim(), 60)),
        Action::Open { url: Some(url), .. } => format!("opened {}", site(url)?),
        Action::Open { .. } => "opened a file".into(),
        Action::Browser { tool, args } => match tool.as_str() {
            "tab_open" | "navigate" => format!("opened {}", site(args["url"].as_str()?)?),
            "click" => "clicked in the page".into(),
            "type" => "typed text in the page".into(),
            "press_key" => "pressed a key in the page".into(),
            _ => return None,
        },
        _ => return None,
    })
}

/// Whether keys are a shortcut or a key with a name, not a letter of a text.
fn is_a_command(keys: &str) -> bool {
    let keys = keys.to_lowercase();
    let parts: Vec<&str> = keys.split('+').map(str::trim).collect();
    let with = [
        "ctrl", "control", "alt", "option", "super", "meta", "cmd", "command", "win",
    ];
    let (last, before) = parts
        .split_last()
        .map_or(("", &[][..]), |(last, rest)| (*last, rest));
    last.chars().count() > 1 || before.iter().any(|part| with.contains(part))
}

/// The site of an address. Nothing of what stands behind it is kept.
pub fn site(url: &str) -> Option<String> {
    let rest = url
        .trim()
        .split_once("://")
        .map_or(url.trim(), |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let host = host.split(':').next()?.to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    let plain = |c: char| c.is_alphanumeric() || matches!(c, '.' | '-');
    (host.contains('.') && host.chars().all(plain)).then_some(host)
}

// --- Which application is in front ----------------------------------------------

const BROWSERS: [&str; 12] = [
    "chrome",
    "chromium",
    "firefox",
    "brave",
    "edge",
    "opera",
    "vivaldi",
    "safari",
    "librewolf",
    "epiphany",
    "zen",
    "msedge",
];
/// The ends of addresses, which a page's title leaves out.
const ENDS: [&str; 10] = [
    "com", "org", "net", "io", "app", "dev", "id", "co", "ai", "gov",
];

fn is_browser(name: &str) -> bool {
    let name = key(name);
    name.split(' ').count() <= 3 && name.split(' ').any(|word| BROWSERS.contains(&word))
}

/// The parts of a title that are set apart by a dash or a line.
fn parts(title: &str) -> Vec<&str> {
    [
        " - ",
        " \u{2013} ",
        " \u{2014} ",
        " | ",
        " \u{b7} ",
        " \u{2022} ",
    ]
    .iter()
    .fold(vec![title], |parts, apart| {
        parts
            .into_iter()
            .flat_map(|part| part.split(apart))
            .collect()
    })
    .into_iter()
    .map(str::trim)
    .filter(|part| !part.is_empty())
    .collect()
}

/// A system's name for an application as a person would write it:
/// `org.kde.kdenlive` is Kdenlive.
fn plain_name(app: &str) -> String {
    let app = app.trim();
    let app = app.strip_suffix(".exe").unwrap_or(app);
    let app = match app.contains(' ') || app.matches('.').count() < 2 {
        true => app,
        false => app.rsplit('.').next().unwrap_or(app),
    };
    let app = app.replace(['-', '_'], " ");
    let mut letters = app.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// How well an application by this key is the one in front: 2 for a site in a
/// browser, 1 for the application, 0 for neither.
pub fn is_in_front(app: &str, front: &Front) -> u8 {
    let running = key(&plain_name(&front.app));
    let browser = is_browser(&running);
    let short = app
        .rsplit_once(' ')
        .filter(|(_, end)| ENDS.contains(end))
        .map_or(app, |(site, _)| site);
    let titled = parts(&front.title)
        .into_iter()
        .filter(|part| !is_browser(part))
        .map(key)
        .any(|part| part == app || part == short);
    if app.is_empty() {
        0
    } else if titled {
        if browser { 2 } else { 1 }
    } else {
        u8::from(format!(" {running} ").contains(&format!(" {app} ")))
    }
}

/// What the application in front is called: in a browser the site, where the
/// title ends with its name. None when the system does not say.
pub fn in_front(front: &Front) -> Option<String> {
    let name = plain_name(&front.app);
    if is_browser(&name) {
        let parts: Vec<&str> = parts(&front.title)
            .into_iter()
            .filter(|part| !is_browser(part))
            .collect();
        let site = parts.last().filter(|site| {
            parts.len() > 1
                && site.chars().count() <= 30
                && site.split(' ').count() <= 3
                && !site.contains('@')
        });
        if let Some(site) = site {
            return Some(site.to_string());
        }
    }
    (!key(&name).is_empty()).then_some(name)
}

/// Whether a fact is about what is on the screen, and so about the
/// application in front, when the model does not say which it is about.
pub fn is_about_the_screen(text: &str) -> bool {
    // Any of these, or two of the second kind.
    const NAMES: [&str; 22] = [
        "button",
        "buttons",
        "menu",
        "toolbar",
        "sidebar",
        "icon",
        "shortcut",
        "click",
        "tab",
        "dialog",
        "dropdown",
        "checkbox",
        "timeline",
        "tombol",
        "klik",
        "ikon",
        "pintasan",
        "ctrl",
        "alt",
        "popup",
        "scrollbar",
        "bilah",
    ];
    const PLACES: [&str; 20] = [
        "top", "bottom", "left", "right", "corner", "window", "field", "panel", "press", "page",
        "screen", "atas", "bawah", "kiri", "kanan", "pojok", "jendela", "kolom", "halaman",
        "tekan",
    ];
    const PEOPLE: [&str; 6] = ["user", "users", "heard", "means", "pengguna", "maksudnya"];
    let said = key(text);
    let count = |wanted: &[&str]| said.split(' ').filter(|word| wanted.contains(word)).count();
    count(&PEOPLE) == 0 && (text.contains(" > ") || count(&NAMES) > 0 || count(&PLACES) > 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::front::Area;

    fn front(app: &str, title: &str) -> Front {
        Front {
            app: app.into(),
            title: title.into(),
            area: None,
        }
    }

    /// A window over the right half of a screen.
    fn half() -> View {
        View {
            window: Some(Area {
                left: 0.5,
                top: 0.0,
                width: 0.5,
                height: 1.0,
                size: (960, 1080),
                screen: (1920, 1080),
            }),
            screen: (1920, 1080),
        }
    }

    #[test]
    fn a_place_holds_while_the_window_is_as_large() {
        let view = half();
        let place = Place::at(&view, 0.75, 0.5);
        assert_eq!((place.x, place.y, place.window), (0.5, 0.5, true));
        assert!(!Place::at(&view, 0.2, 0.5).window, "outside the window");
        let mut moved = view;
        let area = moved.window.as_mut().unwrap();
        (area.left, area.size) = (0.0, (1000, 1080));
        assert!(told("The Save button", Some(&place), Some(&moved)).contains("0.500"));
        // The window moved, and so did the place in the picture.
        assert!(!place.is_at(&moved, 0.75, 0.5));
        assert!(place.is_at(&moved, 0.25, 0.51));
        moved.window.as_mut().unwrap().size = (1900, 1080);
        assert_eq!(
            told("The Save button", Some(&place), Some(&moved)),
            "The Save button"
        );
        // Where the system names no window, the screen is measured.
        let bare = View {
            window: None,
            screen: (1920, 1080),
        };
        let screen = Place::at(&bare, 0.9, 0.1);
        assert!(told("x", Some(&screen), Some(&view)).ends_with("of the 1920x1080 screen)"));
        assert!(screen.is_at(&view, 0.9, 0.1));
        assert!(screen.is_sound());
    }

    #[test]
    fn a_task_is_one_line_without_what_was_typed() {
        let steps: Vec<String> = (0..30).map(|n| format!("pressed f{n}")).collect();
        let line = Task {
            day: "2026-12-17",
            request: &format!("task \"x\" {}", "long ".repeat(90)),
            steps: &steps,
            done: true,
        }
        .line();
        assert!(line.ends_with("18 more steps; done"), "{line}");
        assert!(line.chars().count() <= MAX_TASK_LETTERS);
        assert!(line.starts_with("2026-12-17: \"task 'x' long"), "{line}");
    }
    #[test]
    fn steps_never_hold_what_was_typed() {
        let words = |json: &str| {
            let action: Action = serde_json::from_str(json).unwrap();
            step(&action, (1000, 500))
        };
        assert_eq!(
            words(r#"{"do":"click","x":930,"y":25}"#).unwrap(),
            "clicked at 0.93, 0.05 of the screen"
        );
        assert_eq!(
            words(r#"{"do":"type","text":"hunter2"}"#).unwrap(),
            "typed text"
        );
        assert_eq!(
            words(r#"{"do":"key","keys":"h"}"#).unwrap(),
            "pressed a key"
        );
        assert_eq!(
            words(r#"{"do":"key","keys":"shift+H"}"#).unwrap(),
            "pressed a key"
        );
        assert_eq!(
            words(r#"{"do":"key","keys":"Ctrl+S"}"#).unwrap(),
            "pressed ctrl+s"
        );
        assert_eq!(words(r#"{"do":"key","keys":"f5"}"#).unwrap(), "pressed f5");
        assert_eq!(
            words(r#"{"do":"open","url":"https://me:pw@www.Example.com:8/x?token=1"}"#).unwrap(),
            "opened example.com"
        );
        assert_eq!(
            words(r#"{"do":"open","path":"~/Secret plan.pdf"}"#).unwrap(),
            "opened a file"
        );
        assert_eq!(
            words(r#"{"do":"browser","tool":"type","args":{"text":"hunter2"}}"#).unwrap(),
            "typed text in the page"
        );
        assert_eq!(words(r#"{"do":"say","text":"hello"}"#), None);
    }

    #[test]
    fn the_application_in_front_is_told_by_its_window() {
        let name = |app: &str, title: &str| in_front(&front(app, title));
        assert_eq!(name("org.kde.kdenlive", "x / HD").unwrap(), "Kdenlive");
        assert_eq!(
            name(
                "Google-chrome",
                "Inbox (3) - a@b.co - Gmail - Google Chrome"
            )
            .unwrap(),
            "Gmail"
        );
        assert_eq!(
            name("firefox", "Some page \u{2014} Mozilla Firefox").unwrap(),
            "Firefox"
        );
        assert_eq!(name("", "notes.md"), None);

        let video = front(
            "firefox",
            "How to use Kdenlive - YouTube \u{2014} Mozilla Firefox",
        );
        assert_eq!(is_in_front("youtube", &video), 2);
        assert_eq!(is_in_front("youtube com", &video), 2);
        assert_eq!(is_in_front("firefox", &video), 1);
        assert_eq!(is_in_front("kdenlive", &video), 0);
        assert_eq!(is_in_front("", &video), 0);
        let files = front("org.gnome.Nautilus", "Files");
        assert_eq!(is_in_front("files", &files), 1);
        assert_eq!(is_in_front("nautilus", &files), 1);
    }

    #[test]
    fn a_fact_about_the_screen_is_told_from_one_about_the_user() {
        for text in [
            "The Save button is at the top right of the editor",
            "Export is under File > Export > Render",
            "Tombol simpan ada di pojok kanan atas",
        ] {
            assert!(is_about_the_screen(text), "{text}");
        }
        for text in [
            "The user prefers the menu in English",
            "Works at night.",
            "The user is right handed",
            "Reports are in ~/Reports",
        ] {
            assert!(!is_about_the_screen(text), "{text}");
        }
    }
}
