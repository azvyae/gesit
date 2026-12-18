//! Grounding: what this computer is and how it is used, found without any
//! model and without the network, and kept as rows of kind `ground` about
//! the device. It runs on the first start, after the memory is cleared, and
//! when asked; each time it replaces what it found before.
//!
//! It reads names only: of the system, the screens, the language setting,
//! the installed applications (those used lately first), the default browser
//! and terminal, the shell, and the folders at the top of the home folder.
//! Never what is in a file, and never a hidden folder.

use std::path::Path;

use crate::actions::ScreenInfo;
use crate::context::App;

use super::key;

/// The most applications named.
const MOST_APPS: usize = 60;
/// The most folders named.
const MOST_FOLDERS: usize = 30;
/// How the row about the screens begins, which grounding without them keeps.
const SCREENS: &str = "This computer's screens:";
const ONE_SCREEN: &str = "This computer has one screen";

/// Terminals by the name their menu entry has, for where the system does
/// not say which is the default.
const TERMINALS: [&str; 16] = [
    "Ptyxis",
    "Console",
    "Terminal",
    "GNOME Terminal",
    "Konsole",
    "kitty",
    "Alacritty",
    "WezTerm",
    "Ghostty",
    "foot",
    "Tilix",
    "Terminator",
    "XTerm",
    "iTerm",
    "iTerm2",
    "Windows Terminal",
];

/// What was found. What is empty was not found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    pub system: String,
    pub desktop: String,
    pub screens: Vec<ScreenInfo>,
    pub locale: String,
    pub keyboard: String,
    /// Used lately first.
    pub apps: Vec<String>,
    pub browser: String,
    pub terminal: String,
    pub shell: String,
    pub folders: Vec<String>,
}

/// Whether a row is the one about the screens.
pub fn is_screens(text: &str) -> bool {
    text.starts_with(SCREENS) || text.starts_with(ONE_SCREEN)
}

/// The rows, each a sentence that stands on its own.
pub fn lines(seen: &Seen) -> Vec<String> {
    let mut lines = Vec::new();
    let mut say = |text: String| {
        if !text.trim().is_empty() {
            lines.push(text);
        }
    };
    let has = |text: &str| !text.trim().is_empty();
    if has(&seen.system) {
        say(format!("This computer runs {}.", seen.system.trim()));
    }
    if has(&seen.desktop) {
        say(format!("The desktop is {}.", seen.desktop.trim()));
    }
    say(arrangement(&seen.screens));
    match (has(&seen.locale), has(&seen.keyboard)) {
        (true, true) => say(format!(
            "The language setting is {}; the keyboard layout is {}.",
            seen.locale.trim(),
            seen.keyboard.trim()
        )),
        (true, false) => say(format!("The language setting is {}.", seen.locale.trim())),
        (false, true) => say(format!("The keyboard layout is {}.", seen.keyboard.trim())),
        (false, false) => {}
    }
    if has(&seen.browser) {
        say(format!(
            "The default web browser is {}.",
            seen.browser.trim()
        ));
    }
    if has(&seen.terminal) {
        say(format!("The terminal is {}.", seen.terminal.trim()));
    }
    if has(&seen.shell) {
        say(format!("The shell is {}.", seen.shell.trim()));
    }
    if !seen.apps.is_empty() {
        let apps: Vec<&str> = seen
            .apps
            .iter()
            .take(MOST_APPS)
            .map(String::as_str)
            .collect();
        say(format!(
            "Installed applications, those used lately first: {}.",
            apps.join(", ")
        ));
    }
    if !seen.folders.is_empty() {
        let folders: Vec<&str> = seen
            .folders
            .iter()
            .take(MOST_FOLDERS)
            .map(String::as_str)
            .collect();
        say(format!(
            "The folders at the top of the home folder: {}.",
            folders.join(", ")
        ));
    }
    lines
}

/// The screens with their sizes, and where each stands beside the first.
pub fn arrangement(screens: &[ScreenInfo]) -> String {
    let Some(first) = screens.first() else {
        return String::new();
    };
    let size = |screen: &ScreenInfo| format!("{}x{}", screen.width, screen.height);
    if screens.len() == 1 {
        return format!("{ONE_SCREEN}, {}.", size(first));
    }
    let end = |at: i32, length: u32| at.saturating_add_unsigned(length);
    let each: Vec<String> = screens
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
        .collect();
    format!("{SCREENS} {}.", each.join(", "))
}

/// The applications of `recently-used.xbel` with when each was last used,
/// the latest first. Nothing of the files is kept.
pub fn recent_apps(xbel: &str) -> Vec<String> {
    let mut found: Vec<(String, String)> = Vec::new();
    for part in xbel.split("<bookmark:application ").skip(1) {
        let Some(tag) = part.split("/>").next() else {
            continue;
        };
        let attribute = |name: &str| {
            let (_, rest) = tag.split_once(&format!("{name}=\""))?;
            rest.split_once('"').map(|(value, _)| value.to_string())
        };
        let (Some(name), Some(when)) = (attribute("name"), attribute("modified")) else {
            continue;
        };
        match found.iter_mut().find(|(known, _)| *known == name) {
            Some((_, latest)) if *latest < when => *latest = when,
            Some(_) => {}
            None => found.push((name, when)),
        }
    }
    found.sort_by(|a, b| b.1.cmp(&a.1));
    found.into_iter().map(|(name, _)| name).collect()
}

/// The keys an application may go by: its name, the name of its entry, and
/// the last part of a name such as `org.gnome.Nautilus`.
fn keys_of(app: &App) -> Vec<String> {
    let mut keys = vec![key(&app.name)];
    if let Some(stem) = app.file.file_stem() {
        let stem = stem.to_string_lossy();
        keys.push(key(&stem));
        if let Some(last) = stem.rsplit('.').next() {
            keys.push(key(last));
        }
    }
    keys.retain(|key| !key.is_empty());
    keys
}

/// The installed applications, those used lately first, then the others as
/// the menu has them.
pub fn ranked_apps(installed: &[App], recent: &[String]) -> Vec<String> {
    let mut ranked: Vec<String> = Vec::new();
    for name in recent {
        let wanted = key(name);
        if let Some(app) = installed.iter().find(|app| keys_of(app).contains(&wanted))
            && !ranked.contains(&app.name)
        {
            ranked.push(app.name.clone());
        }
    }
    for app in installed {
        if !ranked.contains(&app.name) {
            ranked.push(app.name.clone());
        }
    }
    ranked.truncate(MOST_APPS);
    ranked
}

/// The entry `mimeapps.list` names for web addresses, such as
/// `google-chrome.desktop`.
pub fn default_browser(mimeapps: &str) -> Option<String> {
    let mut in_defaults = false;
    for line in mimeapps.lines().map(str::trim) {
        if line.starts_with('[') {
            in_defaults = line == "[Default Applications]";
            continue;
        }
        if !in_defaults {
            continue;
        }
        for wanted in [
            "x-scheme-handler/https=",
            "x-scheme-handler/http=",
            "text/html=",
        ] {
            if let Some(entries) = line.strip_prefix(wanted) {
                let entry = entries.split(';').next().unwrap_or_default().trim();
                if !entry.is_empty() {
                    return Some(entry.to_string());
                }
            }
        }
    }
    None
}

/// The name an installed application has whose entry is this one, or the
/// entry's name made readable.
fn entry_name(installed: &[App], entry: &str) -> String {
    let stem = entry.trim_end_matches(".desktop");
    installed
        .iter()
        .find(|app| {
            app.file
                .file_stem()
                .is_some_and(|own| own.to_string_lossy() == stem)
        })
        .map_or_else(|| stem.replace(['-', '_'], " "), |app| app.name.clone())
}

/// The layout `/etc/default/keyboard` or `/etc/vconsole.conf` names.
pub fn keyboard_file(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let line = line.trim();
        let value = line
            .strip_prefix("XKBLAYOUT=")
            .or_else(|| line.strip_prefix("KEYMAP="))?;
        let value = value.trim().trim_matches(['"', '\'']);
        (!value.is_empty()).then(|| value.to_string())
    })
}

/// The layouts GNOME names: `[('xkb', 'us'), ('xkb', 'de')]` is "us, de".
pub fn gnome_sources(text: &str) -> Option<String> {
    let layouts: Vec<&str> = text
        .split("('")
        .skip(1)
        .filter_map(|part| {
            let (_, rest) = part.split_once("', '")?;
            rest.split_once('\'').map(|(layout, _)| layout)
        })
        .filter(|layout| !layout.is_empty())
        .collect();
    (!layouts.is_empty()).then(|| layouts.join(", "))
}

/// The language setting, as the environment says.
pub fn locale(lc_all: &str, lang: &str) -> String {
    [lc_all, lang]
        .into_iter()
        .map(str::trim)
        .find(|value| !value.is_empty() && *value != "C" && *value != "POSIX")
        .unwrap_or_default()
        .to_string()
}

/// The last part of a path: `/usr/bin/zsh` is zsh.
fn program(path: &str) -> String {
    Path::new(path.trim())
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The terminal: the one the environment or the system names, else the
/// first of the known ones that is installed.
fn terminal(installed: &[App]) -> String {
    let named = std::env::var("TERMINAL").unwrap_or_default();
    if !named.trim().is_empty() {
        return program(&named);
    }
    if let Ok(target) = std::fs::read_link("/etc/alternatives/x-terminal-emulator") {
        let name = program(&target.to_string_lossy());
        if !name.is_empty() && name != "x-terminal-emulator" {
            return name;
        }
    }
    TERMINALS
        .iter()
        .find(|wanted| installed.iter().any(|app| app.name == **wanted))
        .map(|name| name.to_string())
        .unwrap_or_default()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// The keyboard layout, where the system says it without asking anyone.
fn keyboard(desktop: &str) -> String {
    if !cfg!(target_os = "linux") {
        return String::new();
    }
    if desktop.to_lowercase().contains("gnome") {
        let asked = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.input-sources", "sources"])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output();
        if let Ok(output) = asked
            && let Some(found) = gnome_sources(&String::from_utf8_lossy(&output.stdout))
        {
            return found;
        }
    }
    ["/etc/default/keyboard", "/etc/vconsole.conf"]
        .iter()
        .find_map(|file| keyboard_file(&read(Path::new(file))))
        .unwrap_or_default()
}

/// Looks at this computer. `system` is its name and its desktop.
pub fn look(
    home: &Path,
    installed: &[App],
    (system, desktop): (String, String),
    screens: Vec<ScreenInfo>,
) -> Seen {
    let env = |name: &str| std::env::var(name).unwrap_or_default();
    let recent = recent_apps(&read(
        &crate::config::desktop_data_dir().join("recently-used.xbel"),
    ));
    let browser = match cfg!(target_os = "linux") {
        true => default_browser(&read(&crate::config::config_home().join("mimeapps.list")))
            .map(|entry| entry_name(installed, &entry))
            .unwrap_or_default(),
        false => String::new(),
    };
    let shell = match cfg!(windows) {
        true => "PowerShell".to_string(),
        false => program(&env("SHELL")),
    };
    let keyboard = keyboard(&desktop);
    Seen {
        system,
        desktop,
        screens,
        locale: locale(&env("LC_ALL"), &env("LANG")),
        keyboard,
        apps: ranked_apps(installed, &recent),
        browser,
        terminal: terminal(installed),
        shell,
        folders: crate::context::home_folders(home),
    }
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

    fn app(name: &str, file: &str) -> App {
        App {
            name: name.into(),
            file: file.into(),
        }
    }

    #[test]
    fn what_was_found_is_said_in_sentences_that_stand_alone() {
        let seen = Seen {
            system: "Ubuntu 24.04".into(),
            desktop: "GNOME on Wayland".into(),
            screens: vec![
                screen(1, (0, 0), (1920, 1080)),
                screen(2, (-1280, 100), (1280, 1024)),
                screen(3, (100, 1080), (1280, 1024)),
            ],
            locale: "en_US.UTF-8".into(),
            keyboard: "us".into(),
            apps: vec!["Zed".into(), "GIMP".into()],
            browser: "Google Chrome".into(),
            terminal: "Ptyxis".into(),
            shell: "bash".into(),
            folders: vec!["Documents".into(), "projects".into()],
        };
        assert_eq!(
            lines(&seen),
            [
                "This computer runs Ubuntu 24.04.",
                "The desktop is GNOME on Wayland.",
                "This computer's screens: screen 1 is 1920x1080, screen 2 is 1280x1024 to the left, screen 3 is 1280x1024 below.",
                "The language setting is en_US.UTF-8; the keyboard layout is us.",
                "The default web browser is Google Chrome.",
                "The terminal is Ptyxis.",
                "The shell is bash.",
                "Installed applications, those used lately first: Zed, GIMP.",
                "The folders at the top of the home folder: Documents, projects.",
            ]
        );
        assert!(is_screens(&lines(&seen)[2]));
        let one = Seen {
            screens: vec![screen(1, (0, 0), (1920, 1080))],
            ..Seen::default()
        };
        assert_eq!(lines(&one), ["This computer has one screen, 1920x1080."]);
        assert!(lines(&Seen::default()).is_empty());
    }

    #[test]
    fn the_applications_used_lately_come_first() {
        let xbel = r#"<bookmark href="file:///home/u/secret.pdf"><bookmark:application name="org.gnome.Nautilus" exec="x" modified="2026-12-01T10:00:00Z" count="1"/>
<bookmark:application name="Firefox" exec="x" modified="2026-12-17T10:00:00Z" count="3"/></bookmark>
<bookmark href="file:///x"><bookmark:application name="org.gnome.Nautilus" exec="x" modified="2026-12-18T09:00:00Z" count="1"/>
<bookmark:application name="xdg-desktop-portal-gnome" exec="x" modified="2026-12-18T10:00:00Z" count="1"/></bookmark>"#;
        let recent = recent_apps(xbel);
        assert_eq!(
            recent,
            ["xdg-desktop-portal-gnome", "org.gnome.Nautilus", "Firefox"]
        );
        let installed = [
            app("Calculator", "/a/org.gnome.Calculator.desktop"),
            app("Files", "/a/org.gnome.Nautilus.desktop"),
            app("Firefox", "/a/firefox.desktop"),
        ];
        assert_eq!(
            ranked_apps(&installed, &recent),
            ["Files", "Firefox", "Calculator"]
        );
        assert!(!recent.iter().any(|name| name.contains("secret")));
    }

    #[test]
    fn the_defaults_are_read_from_the_systems_own_files() {
        let mimeapps = "[Added Associations]\nx-scheme-handler/https=firefox.desktop;\n\n[Default Applications]\ntext/html=google-chrome.desktop\nx-scheme-handler/https=google-chrome.desktop;firefox.desktop\n";
        assert_eq!(
            default_browser(mimeapps).as_deref(),
            Some("google-chrome.desktop")
        );
        assert_eq!(
            default_browser("[Added Associations]\ntext/html=x.desktop\n"),
            None
        );
        let installed = [app("Google Chrome", "/a/google-chrome.desktop")];
        assert_eq!(
            entry_name(&installed, "google-chrome.desktop"),
            "Google Chrome"
        );
        assert_eq!(
            entry_name(&installed, "brave-browser.desktop"),
            "brave browser"
        );
        assert_eq!(
            keyboard_file("XKBMODEL=\"pc105\"\nXKBLAYOUT=\"us,de\"\n").as_deref(),
            Some("us,de")
        );
        assert_eq!(keyboard_file("KEYMAP=us\n").as_deref(), Some("us"));
        assert_eq!(
            gnome_sources("[('xkb', 'us'), ('xkb', 'de+nodeadkeys')]\n").as_deref(),
            Some("us, de+nodeadkeys")
        );
        assert_eq!(gnome_sources("@a(ss) []\n"), None);
        assert_eq!(locale("", "en_US.UTF-8"), "en_US.UTF-8");
        assert_eq!(locale("C", ""), "");
        assert_eq!(program("/usr/bin/zsh"), "zsh");
    }
}
