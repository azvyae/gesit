//! The small things every operating system does its own way: showing a
//! notification, asking a yes or no question, opening a file, telling light
//! from dark and a locked screen from an open one. On Linux they go through
//! the tools a desktop already has; on macOS and Windows through the tools
//! those systems ship, so nothing here needs a library.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

/// Windows opens a console window for every console program a windowless
/// program starts. This keeps it shut; elsewhere it does nothing.
pub trait Quiet {
    fn quiet(&mut self) -> &mut Self;
}

#[cfg(windows)]
const NO_WINDOW: u32 = 0x0800_0000;

impl Quiet for std::process::Command {
    fn quiet(&mut self) -> &mut Self {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            self.creation_flags(NO_WINDOW);
        }
        self
    }
}

impl Quiet for tokio::process::Command {
    fn quiet(&mut self) -> &mut Self {
        #[cfg(windows)]
        self.creation_flags(NO_WINDOW);
        self
    }
}

/// Prepares the command of a window that is to stay above the others. On
/// Linux such a window has to be an X11 one: Wayland gives a program no
/// way to ask for that, while the desktops honour X11's own request for
/// windows that come in through XWayland. Elsewhere the window asks itself.
pub fn stay_on_top(command: &mut std::process::Command) {
    #[cfg(target_os = "linux")]
    if std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty()) {
        command.env_remove("WAYLAND_DISPLAY");
        command.env_remove("WAYLAND_SOCKET");
    }
    #[cfg(not(target_os = "linux"))]
    let _ = command;
}

/// A command for a program the settings name, such as `claude`. It is looked
/// up first: Windows only finds `.exe` files by itself, where many command
/// line tools are `.cmd` files, and a Gesit started from a menu does not
/// know the folders a terminal does.
pub fn program(name: &str) -> tokio::process::Command {
    let found = crate::setup::find_program(name);
    let mut command = match &found {
        Some(path) => tokio::process::Command::new(path),
        None => tokio::process::Command::new(name),
    };
    // Many of these are scripts for a Node that stands beside them.
    if let Some(beside) = found.as_deref().and_then(std::path::Path::parent) {
        let known = std::env::var_os("PATH").unwrap_or_default();
        let all = std::env::split_paths(&known).chain([beside.to_path_buf()]);
        if let Ok(path) = std::env::join_paths(all) {
            command.env("PATH", path);
        }
    }
    command.quiet();
    command
}

/// A command with nothing coming in and nothing shown.
fn silent(program: &str) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .quiet();
    command
}

/// What a command prints, or nothing when it cannot be run.
#[cfg(not(target_os = "linux"))]
fn output_of(program: &str, args: &[&str]) -> String {
    std::process::Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .quiet()
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

// --- Notifications --------------------------------------------------------

/// The script that shows a notification on macOS. The words arrive as
/// arguments, never as part of the script.
#[cfg(any(target_os = "macos", test))]
const MAC_NOTIFY: [&str; 3] = [
    "on run argv",
    "display notification (item 2 of argv) with title (item 1 of argv)",
    "end run",
];

/// The script that shows a notification on Windows. The words arrive in the
/// environment, never as part of the script. It is shown in PowerShell's
/// name: Windows only shows notifications from programs it has in its
/// Start menu.
#[cfg(any(windows, test))]
const WINDOWS_NOTIFY: &str = r#"
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
$xml = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02)
$text = $xml.GetElementsByTagName('text')
$text.Item(0).AppendChild($xml.CreateTextNode($env:GESIT_TITLE)) | Out-Null
$text.Item(1).AppendChild($xml.CreateTextNode($env:GESIT_BODY)) | Out-Null
$app = '{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe'
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($app).Show([Windows.UI.Notifications.ToastNotification]::new($xml))
"#;

/// Shows a desktop notification. Failing to is never an error. A
/// `transient` one is not kept in the notification list, where the desktop
/// can tell the two apart.
#[cfg(target_os = "linux")]
pub fn notify(title: &str, body: &str, transient: bool) {
    let own = crate::setup::icon_path();
    let icon = if own.is_file() {
        own.to_string_lossy().into_owned()
    } else {
        "input-mouse".into()
    };
    let mut command = silent("notify-send");
    command.args(["-a", "Gesit", "-i", &icon]);
    if transient {
        command.args(["-h", "int:transient:1"]);
    }
    let _ = command.args([title, body]).spawn();
}

#[cfg(target_os = "macos")]
pub fn notify(title: &str, body: &str, _transient: bool) {
    let mut command = silent("osascript");
    for line in MAC_NOTIFY {
        command.args(["-e", line]);
    }
    let _ = command.args([title, body]).spawn();
}

#[cfg(windows)]
pub fn notify(title: &str, body: &str, _transient: bool) {
    let _ = silent("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", WINDOWS_NOTIFY])
        .env("GESIT_TITLE", title)
        .env("GESIT_BODY", body)
        .spawn();
}

// --- Asking ---------------------------------------------------------------

#[cfg(any(target_os = "macos", test))]
fn mac_ask_script(seconds: u64) -> [String; 4] {
    [
        "on run argv".into(),
        format!(
            "set answer to display dialog (item 1 of argv) with title \"Gesit asks before it acts\" buttons {{\"Deny\", \"Allow\"}} default button \"Deny\" with icon caution giving up after {seconds}"
        ),
        "return button returned of answer".into(),
        "end run".into(),
    ]
}

#[cfg(any(windows, test))]
fn windows_ask_script(seconds: u64) -> String {
    // 4: yes and no buttons. 48: a warning sign. 256: no is the default.
    // 4096: above other windows.
    format!(
        "(New-Object -ComObject WScript.Shell).Popup($env:GESIT_BODY, {seconds}, 'Gesit asks before it acts', 4 + 48 + 256 + 4096)"
    )
}

/// What the user answered, from what the asking program printed. Anything
/// but a clear yes or no means the question is still open.
pub fn answer(printed: &str) -> Option<bool> {
    match printed.trim() {
        // notify-send's action, the dialog button on macOS, and the
        // number of the Yes button on Windows.
        "allow" | "Allow" | "6" => Some(true),
        "deny" | "Deny" | "7" => Some(false),
        _ => None,
    }
}

/// Asks the user to allow or deny `text`, with buttons. None when the
/// question was dismissed, timed out or could not be shown: it then stays
/// open for the settings window, the tray or the command line.
pub async fn ask(text: &str, timeout: Duration) -> Option<bool> {
    let mut command;
    #[cfg(target_os = "linux")]
    {
        command = tokio::process::Command::new("notify-send");
        command
            .args(["-a", "Gesit", "-u", "critical", "-i", "dialog-warning"])
            .args(["-t", &timeout.as_millis().to_string()])
            .args(["-A", "allow=Allow", "-A", "deny=Deny"])
            .args(["Gesit asks before it acts", text]);
    }
    #[cfg(target_os = "macos")]
    {
        command = tokio::process::Command::new("osascript");
        for line in mac_ask_script(timeout.as_secs().max(1)) {
            command.args(["-e", &line]);
        }
        command.arg(text);
    }
    #[cfg(windows)]
    {
        command = tokio::process::Command::new("powershell.exe");
        command
            .args(["-NoProfile", "-NonInteractive", "-Command"])
            .arg(windows_ask_script(timeout.as_secs().max(1)))
            .env("GESIT_BODY", text);
    }
    let output = command
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .quiet()
        .output()
        .await
        .ok()?;
    answer(&String::from_utf8_lossy(&output.stdout))
}

// --- This computer --------------------------------------------------------

/// What this computer is called. Empty where the system does not say.
#[cfg(unix)]
pub fn computer_name() -> String {
    rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned()
}

#[cfg(not(unix))]
pub fn computer_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_default()
}

/// The system and its version in a few words, such as "Ubuntu 24.04 LTS".
pub fn system_name() -> String {
    let read = |file: &str| std::fs::read_to_string(file).unwrap_or_default();
    let (named, otherwise) = match std::env::consts::OS {
        "macos" => (
            mac_version(&read("/System/Library/CoreServices/SystemVersion.plist")),
            "macOS",
        ),
        "windows" => (None, "Windows"),
        _ => (release_name(&read("/etc/os-release")), "Linux"),
    };
    named.unwrap_or_else(|| otherwise.into())
}

/// The name out of `/etc/os-release`.
fn release_name(text: &str) -> Option<String> {
    let name = text
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))?
        .trim()
        .trim_matches(['"', '\'']);
    (!name.is_empty()).then(|| name.to_string())
}

/// The version out of the file every Mac keeps it in.
fn mac_version(text: &str) -> Option<String> {
    let (_, rest) = text.split_once("<key>ProductVersion</key>")?;
    let (_, rest) = rest.split_once("<string>")?;
    let (version, _) = rest.split_once("</string>")?;
    Some(format!("macOS {}", version.trim()))
}

/// The desktop and how it draws. Empty where a system has only one.
pub fn desktop_name() -> String {
    if !cfg!(target_os = "linux") {
        return String::new();
    }
    let told = |name: &str| std::env::var(name).unwrap_or_default().trim().to_string();
    let desktop = told("XDG_CURRENT_DESKTOP").replace(':', " ");
    match (desktop.as_str(), told("XDG_SESSION_TYPE").as_str()) {
        ("", _) => String::new(),
        (_, "wayland") => format!("{desktop} on Wayland"),
        (_, "x11") => format!("{desktop} on X11"),
        _ => desktop,
    }
}

// --- Opening --------------------------------------------------------------

/// Opens a file or directory in whatever the desktop uses for it.
pub fn open(path: &Path) -> std::io::Result<()> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer.exe"
    } else {
        "xdg-open"
    };
    silent(program).arg(path).spawn().map(drop)
}

// --- Light or dark --------------------------------------------------------

/// Whether the desktop is set to light. None where it cannot say.
#[cfg(target_os = "linux")]
pub fn prefers_light() -> Option<bool> {
    let scheme = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    scheme_is_light(&String::from_utf8_lossy(&scheme.stdout))
}

/// GNOME's colour scheme setting, read as light or dark.
#[cfg(any(target_os = "linux", test))]
pub fn scheme_is_light(scheme: &str) -> Option<bool> {
    match scheme.trim().trim_matches('\'') {
        "default" | "prefer-light" => Some(true),
        "prefer-dark" => Some(false),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
pub fn prefers_light() -> Option<bool> {
    // The setting only exists while the Mac is set to dark.
    Some(!output_of("defaults", &["read", "-g", "AppleInterfaceStyle"]).contains("Dark"))
}

#[cfg(windows)]
pub fn prefers_light() -> Option<bool> {
    let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    registry_flag(&output_of(
        "reg.exe",
        &["query", key, "/v", "AppsUseLightTheme"],
    ))
}

/// The value of a yes or no setting in what `reg query` prints.
#[cfg(any(windows, test))]
pub fn registry_flag(printed: &str) -> Option<bool> {
    let value = printed.split_whitespace().last()?;
    match value.strip_prefix("0x")? {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

// --- The screen lock ------------------------------------------------------

/// Whether macOS says the screen is locked, from what `ioreg -n Root -d1`
/// prints: the session's entry carries a flag while it is.
#[cfg(any(target_os = "macos", test))]
pub fn mac_locked(printed: &str) -> bool {
    printed
        .split_once("CGSSessionScreenIsLocked")
        .is_some_and(|(_, rest)| {
            let value: String = rest.chars().take(12).collect();
            value.contains("Yes") || value.contains("true")
        })
}

/// Whether Windows shows its lock or sign-in screen, from what `tasklist`
/// prints: the program that draws that screen only runs while it shows.
#[cfg(any(windows, test))]
pub fn windows_locked(printed: &str) -> bool {
    printed.to_ascii_lowercase().contains("logonui.exe")
}

/// Whether the screen is locked now. Asked every few seconds, since
/// neither system announces it to a program without a window.
#[cfg(target_os = "macos")]
pub fn screen_locked() -> bool {
    mac_locked(&output_of("ioreg", &["-n", "Root", "-d1"]))
}

#[cfg(windows)]
pub fn screen_locked() -> bool {
    windows_locked(&output_of(
        "tasklist.exe",
        &["/NH", "/FI", "IMAGENAME eq LogonUI.exe"],
    ))
}

// --- Fonts ----------------------------------------------------------------

/// A font of the system's to stand behind Gesit's own for writing that one
/// does not cover: `mono` for code, otherwise for text.
#[cfg(target_os = "linux")]
pub fn system_font(mono: bool) -> Option<Vec<u8>> {
    let pattern = if mono { "monospace" } else { "sans-serif" };
    let output = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", pattern])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let file = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if file.is_empty() {
        return None;
    }
    std::fs::read(file).ok()
}

#[cfg(target_os = "macos")]
pub fn system_font(mono: bool) -> Option<Vec<u8>> {
    let files: &[&str] = if mono {
        &[
            "/System/Library/Fonts/Menlo.ttc",
            "/System/Library/Fonts/Monaco.ttf",
        ]
    } else {
        &[
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            "/Library/Fonts/Arial Unicode.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
        ]
    };
    files.iter().find_map(|file| std::fs::read(file).ok())
}

#[cfg(windows)]
pub fn system_font(mono: bool) -> Option<Vec<u8>> {
    let fonts = Path::new(&std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into()))
        .join("Fonts");
    let files: &[&str] = if mono {
        &["consola.ttf", "cour.ttf"]
    } else {
        &["segoeui.ttf", "arial.ttf"]
    };
    files
        .iter()
        .find_map(|file| std::fs::read(fonts.join(file)).ok())
}

/// The program to start for another Gesit, and to name in a menu entry. An
/// AppImage runs from a folder that is gone when it ends, so there it is
/// the AppImage itself.
pub fn own_program() -> std::io::Result<std::path::PathBuf> {
    let running = std::env::current_exe()?;
    let var = |name| std::env::var_os(name).map(std::path::PathBuf::from);
    Ok(lasting_program(running, var("APPDIR"), var("APPIMAGE")))
}

/// `mounted` and `image` are what an AppImage tells the programs it starts.
/// They reach everything started from there, so they count only for a
/// program that is inside.
fn lasting_program(
    running: std::path::PathBuf,
    mounted: Option<std::path::PathBuf>,
    image: Option<std::path::PathBuf>,
) -> std::path::PathBuf {
    match (mounted, image) {
        (Some(mounted), Some(image)) if running.starts_with(&mounted) => image,
        _ => running,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_is_named_by_its_own_files() {
        let linux = "NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 24.04.3 LTS\"\n";
        assert_eq!(release_name(linux).unwrap(), "Ubuntu 24.04.3 LTS");
        assert_eq!(release_name("ID=arch"), None);
        let mac = "<dict><key>ProductVersion</key>\n<string>15.7</string></dict>";
        assert_eq!(mac_version(mac).unwrap(), "macOS 15.7");
        assert_eq!(mac_version(""), None);
        assert!(!system_name().is_empty());
    }

    #[test]
    fn an_appimage_is_started_again_as_itself() {
        let path = std::path::PathBuf::from;
        let inside = path("/tmp/.mount_Gesit1/usr/bin/gesit");
        let (dir, image) = (path("/tmp/.mount_Gesit1"), path("/home/a/Gesit.AppImage"));
        assert_eq!(
            lasting_program(inside.clone(), Some(dir.clone()), Some(image.clone())),
            image
        );
        // Started from a terminal that is an AppImage itself.
        let installed = path("/usr/bin/gesit");
        assert_eq!(
            lasting_program(installed.clone(), Some(dir), Some(image)),
            installed
        );
        assert_eq!(lasting_program(inside.clone(), None, None), inside);
    }

    #[test]
    fn only_a_clear_answer_counts() {
        assert_eq!(answer("allow\n"), Some(true));
        assert_eq!(answer("Allow"), Some(true));
        assert_eq!(answer("6\r\n"), Some(true));
        assert_eq!(answer("deny"), Some(false));
        assert_eq!(answer("Deny\n"), Some(false));
        assert_eq!(answer("7"), Some(false));
        // Dismissed, timed out (Windows prints -1), or nothing at all.
        for open in ["", "-1", "1", "2", "yes", "allow deny"] {
            assert_eq!(answer(open), None, "{open:?}");
        }
    }

    #[test]
    fn the_scripts_never_carry_the_words_they_show() {
        // What Gesit is asked to do comes from a model that read the
        // screen: it must reach these scripts as data, not as script.
        assert!(MAC_NOTIFY.join("\n").contains("item 2 of argv"));
        let ask = mac_ask_script(60).join("\n");
        assert!(ask.contains("display dialog (item 1 of argv)"));
        assert!(ask.contains("giving up after 60"));
        assert!(ask.contains("default button \"Deny\""));
        assert!(WINDOWS_NOTIFY.contains("$env:GESIT_TITLE"));
        assert!(WINDOWS_NOTIFY.contains("$env:GESIT_BODY"));
        let popup = windows_ask_script(45);
        assert!(popup.contains("Popup($env:GESIT_BODY, 45,"));
    }

    #[test]
    fn the_colour_scheme_is_read_as_light_or_dark() {
        assert_eq!(scheme_is_light("'default'\n"), Some(true));
        assert_eq!(scheme_is_light("'prefer-light'"), Some(true));
        assert_eq!(scheme_is_light("'prefer-dark'"), Some(false));
        assert_eq!(scheme_is_light(""), None);

        let light = "\r\nHKEY_CURRENT_USER\\Software\\...\\Personalize\r\n    AppsUseLightTheme    REG_DWORD    0x1\r\n\r\n";
        assert_eq!(registry_flag(light), Some(true));
        assert_eq!(registry_flag(&light.replace("0x1", "0x0")), Some(false));
        assert_eq!(
            registry_flag("ERROR: The system was unable to find the key."),
            None
        );
        assert_eq!(registry_flag(""), None);
    }

    #[test]
    fn a_locked_screen_is_told_from_an_open_one() {
        let locked = r#"| "IOConsoleUsers" = ({"kCGSSessionOnConsoleKey"=Yes,"CGSSessionScreenIsLocked"=Yes,"kCGSSessionUserNameKey"="u"})"#;
        assert!(mac_locked(locked));
        assert!(!mac_locked(
            &locked.replace(",\"CGSSessionScreenIsLocked\"=Yes", "")
        ));
        assert!(!mac_locked(
            &locked.replace("IsLocked\"=Yes", "IsLocked\"=No")
        ));
        assert!(!mac_locked(""));

        assert!(windows_locked("LogonUI.exe   9120 Console   1   58,304 K"));
        assert!(!windows_locked(
            "INFO: No tasks are running which match the specified criteria."
        ));
        assert!(!windows_locked(""));
    }
}
