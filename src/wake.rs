//! Starting the user's browser when it is closed, so that a web page asked for
//! still opens through the companion, in the group "Agent".
//!
//! `gesit browser-host` is started by the browser itself, so it knows which
//! program that is and with what settings it runs. It writes that down
//! (`remember`), with the browser's profile that has the companion. When
//! Gesit is asked for a web page or for that browser while no browser is
//! connected, the daemon starts it the same way (`start`) and waits for the
//! companion to connect.

#[cfg(any(target_os = "linux", target_os = "macos", test))]
use std::path::Path;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// How the browser with the companion is started.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Launch {
    /// Its name as the companion gives it: Chrome, Chromium, Edge, Brave,
    /// Firefox.
    pub browser: String,
    pub program: PathBuf,
    /// The user's own settings it was started with, and the profile.
    pub args: Vec<String>,
}

fn path() -> PathBuf {
    crate::config::state_dir().join("browser.json")
}

/// What was written down, if that program is still there. Tests never see
/// it: they must not start the browser of the computer they run on.
#[cfg(test)]
pub fn recalled() -> Option<Launch> {
    None
}

/// What was written down, if that program is still there.
#[cfg(not(test))]
pub fn recalled() -> Option<Launch> {
    let text = std::fs::read_to_string(path()).ok()?;
    let launch: Launch = serde_json::from_str(&text).ok()?;
    launch.program.is_file().then_some(launch)
}

/// Starts the browser and leaves it running. Nothing the model wrote is
/// passed to it: the page is opened through the companion afterwards.
pub fn start(launch: &Launch) -> Result<()> {
    let mut command = std::process::Command::new(&launch.program);
    command
        .args(&launch.args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Its own session: it outlives Gesit.
        command.process_group(0);
    }
    let child = command
        .spawn()
        .with_context(|| format!("could not start {}", launch.program.display()))?;
    // Reaped in the background so that it leaves no zombie behind.
    std::thread::spawn(move || {
        let mut child = child;
        let _ = child.wait();
    });
    Ok(())
}

/// Writes down the browser that started this host. Errors are left out:
/// the companion works without it.
pub fn remember(browser: &str) {
    let Some(launch) = this_browser(browser) else {
        return;
    };
    let path = path();
    if let Some(dir) = path.parent() {
        let _ = crate::private::folder(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(&launch) {
        let _ = crate::private::write(&path, text);
    }
}

#[cfg(target_os = "linux")]
fn this_browser(browser: &str) -> Option<Launch> {
    let parent = std::os::unix::process::parent_id();
    let program = std::fs::read_link(format!("/proc/{parent}/exe")).ok()?;
    let program = PathBuf::from(program.to_string_lossy().trim_end_matches(" (deleted)"));
    let line = std::fs::read(format!("/proc/{parent}/cmdline")).ok()?;
    let argv = command_line(&line);
    let dir = user_data(
        &argv,
        browser,
        &crate::config::home(),
        &crate::config::config_home(),
    )?;
    Some(launch_of(browser, program, &argv, &dir))
}

/// The words of a command line as `/proc` gives it. Chrome rewrites its
/// own into one line with spaces, so a flag is what starts with " --"; its
/// value ends at the next space, except a folder's, which may have spaces.
#[cfg(any(target_os = "linux", test))]
fn command_line(raw: &[u8]) -> Vec<String> {
    let parts: Vec<String> = raw
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect();
    let [line] = parts.as_slice() else {
        return parts;
    };
    let mut words = line.split(" --");
    let mut argv = vec![words.next().unwrap_or_default().to_string()];
    for word in words {
        let word = format!("--{word}");
        let kept = match word.starts_with("--user-data-dir=") {
            true => word.trim_end().to_string(),
            false => word.split(' ').next().unwrap_or_default().to_string(),
        };
        argv.push(kept);
    }
    argv
}

#[cfg(target_os = "macos")]
fn this_browser(browser: &str) -> Option<Launch> {
    let parent = std::os::unix::process::parent_id().to_string();
    let out = std::process::Command::new("ps")
        .args(["-ww", "-o", "comm=", "-p", &parent])
        .output()
        .ok()?;
    let program = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    if !program.is_absolute() {
        return None;
    }
    // The settings of a Mac's browser are not passed on its command line.
    let dir = user_data(
        &[],
        browser,
        &crate::config::home(),
        &crate::config::config_home(),
    )?;
    Some(launch_of(browser, program, &[], &dir))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn this_browser(_browser: &str) -> Option<Launch> {
    None
}

/// The browser's profile with the companion, and the user's own settings
/// it ran with. Firefox has no folder to look in: it is started plainly.
#[cfg(any(target_os = "linux", target_os = "macos", test))]
fn launch_of(browser: &str, program: PathBuf, argv: &[String], dir: &Path) -> Launch {
    let mut args = flags(argv);
    if browser != "Firefox"
        && let Some(profile) = profile_in(dir)
    {
        args.push(format!("--profile-directory={profile}"));
    }
    Launch {
        browser: browser.to_string(),
        program,
        args,
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
/// The settings a browser was started with that belong to the user, not to
/// that one start: flags, without the profile (which is chosen apart), a
/// window of one site, an extension loaded for a test or a process type.
fn flags(argv: &[String]) -> Vec<String> {
    const PER_START: [&str; 9] = [
        "--profile-directory",
        "--type",
        "--app",
        "--load-extension",
        "--remote-debugging-port",
        "--remote-debugging-pipe",
        "--enable-unsafe-extension-debugging",
        "--headless",
        "--ozone-platform",
    ];
    argv.iter()
        .skip(1)
        .filter(|arg| arg.starts_with("--"))
        .filter(|arg| {
            let name = arg.split('=').next().unwrap_or(arg);
            !PER_START.contains(&name)
        })
        .cloned()
        .collect()
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
/// The folder of the browser's profiles: the one it was told, or its own.
fn user_data(argv: &[String], browser: &str, home: &Path, config: &Path) -> Option<PathBuf> {
    if let Some(dir) = argv
        .iter()
        .find_map(|arg| arg.strip_prefix("--user-data-dir="))
    {
        return Some(PathBuf::from(dir));
    }
    let own = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
            .join(match browser {
                "Chrome" => "Google/Chrome",
                "Chromium" => "Chromium",
                "Edge" => "Microsoft Edge",
                "Brave" => "BraveSoftware/Brave-Browser",
                "Firefox" => return Some(home.join("Library/Application Support/Firefox")),
                _ => return None,
            })
    } else {
        config.join(match browser {
            "Chrome" => "google-chrome",
            "Chromium" => "chromium",
            "Edge" => "microsoft-edge",
            "Brave" => "BraveSoftware/Brave-Browser",
            "Firefox" => return Some(home.join(".mozilla/firefox")),
            _ => return None,
        })
    };
    Some(own)
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
/// The profile whose settings name the companion. Of several, the one the
/// browser used last.
fn profile_in(dir: &Path) -> Option<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let has = ["Preferences", "Secure Preferences"].iter().any(|file| {
            std::fs::read_to_string(entry.path().join(file))
                .is_ok_and(|text| text.contains(crate::connect::CHROME_ID))
        });
        if has {
            found.push(name);
        }
    }
    let last = std::fs::read_to_string(dir.join("Local State"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|state| state["profile"]["last_used"].as_str().map(str::to_string));
    pick(found, last.as_deref())
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
fn pick(mut found: Vec<String>, last: Option<&str>) -> Option<String> {
    if let Some(last) = last
        && found.iter().any(|name| name == last)
    {
        return Some(last.to_string());
    }
    found.sort();
    found.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(line: &str) -> Vec<String> {
        line.split(' ').map(str::to_string).collect()
    }

    #[test]
    fn the_users_own_settings_stay_and_those_of_one_start_go() {
        let kept = flags(&argv(
            "/opt/google/chrome/chrome --enable-wayland-ime --wayland-text-input-version=3 \
             --profile-directory=Profile\u{20}1 --type=renderer https://example.com --headless",
        ));
        assert_eq!(
            kept,
            ["--enable-wayland-ime", "--wayland-text-input-version=3"]
        );
    }

    #[test]
    fn a_command_line_is_read_also_when_the_browser_rewrote_it() {
        let apart = b"/opt/google/chrome/chrome\0--enable-wayland-ime\0about:blank\0";
        assert_eq!(
            command_line(apart),
            [
                "/opt/google/chrome/chrome",
                "--enable-wayland-ime",
                "about:blank"
            ]
        );
        let joined = b"/opt/google/chrome/chrome --enable-wayland-ime --user-data-dir=/home/u/My Chrome --window-size=1000,700 about:blank\0";
        assert_eq!(
            command_line(joined),
            [
                "/opt/google/chrome/chrome",
                "--enable-wayland-ime",
                "--user-data-dir=/home/u/My Chrome",
                "--window-size=1000,700"
            ]
        );
    }

    #[test]
    fn the_profiles_folder_is_the_one_it_was_told_or_its_own() {
        let (home, config) = (Path::new("/home/u"), Path::new("/home/u/.config"));
        let told = argv("/opt/chrome --user-data-dir=/data/chrome");
        assert_eq!(
            user_data(&told, "Chrome", home, config),
            Some(PathBuf::from("/data/chrome"))
        );
        if !cfg!(target_os = "macos") {
            assert_eq!(
                user_data(&[], "Chrome", home, config),
                Some(PathBuf::from("/home/u/.config/google-chrome"))
            );
            assert_eq!(
                user_data(&[], "Brave", home, config),
                Some(PathBuf::from("/home/u/.config/BraveSoftware/Brave-Browser"))
            );
        }
        assert_eq!(user_data(&[], "Netscape", home, config), None);
    }

    #[test]
    fn of_several_profiles_the_last_used_one_is_taken() {
        let found = || vec!["Profile 1".to_string(), "Default".to_string()];
        assert_eq!(
            pick(found(), Some("Profile 1")).as_deref(),
            Some("Profile 1")
        );
        assert_eq!(pick(found(), Some("Profile 9")).as_deref(), Some("Default"));
        assert_eq!(pick(found(), None).as_deref(), Some("Default"));
        assert_eq!(pick(Vec::new(), Some("Default")), None);
    }

    #[test]
    fn the_profile_with_the_companion_is_found_in_its_settings() {
        let dir = std::env::temp_dir().join(format!("gesit-wake-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (profile, file, text) in [
            ("Default", "Preferences", "{}".to_string()),
            (
                "Profile 2",
                "Secure Preferences",
                format!(
                    "{{\"extensions\":{{\"settings\":{{\"{}\":{{}}}}}}}}",
                    crate::connect::CHROME_ID
                ),
            ),
        ] {
            std::fs::create_dir_all(dir.join(profile)).unwrap();
            std::fs::write(dir.join(profile).join(file), text).unwrap();
        }
        let launch = launch_of(
            "Chrome",
            PathBuf::from("/opt/google/chrome/chrome"),
            &argv("/opt/google/chrome/chrome --enable-wayland-ime"),
            &dir,
        );
        assert_eq!(
            launch.args,
            ["--enable-wayland-ime", "--profile-directory=Profile 2"]
        );
        // Firefox is started plainly.
        let firefox = launch_of("Firefox", PathBuf::from("/usr/bin/firefox"), &[], &dir);
        assert!(firefox.args.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn what_was_written_down_reads_back() {
        let launch = Launch {
            browser: "Chrome".into(),
            program: PathBuf::from("/opt/google/chrome/chrome"),
            args: vec!["--profile-directory=Default".into()],
        };
        let text = serde_json::to_string(&launch).unwrap();
        assert_eq!(serde_json::from_str::<Launch>(&text).unwrap(), launch);
    }
}
