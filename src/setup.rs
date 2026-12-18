//! `gesit setup` writes a starting configuration, puts Gesit in the
//! application menu and fetches the speech model. `gesit doctor` checks what
//! Gesit depends on; the settings window shows the same checks.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::config::{self, Config, Engine, ProviderConfig};
use crate::edit::{self, Change};
use crate::stt::{self, Download};
use crate::{embed, route, system_stt};

/// The application icon, written out by `gesit setup`. Linux only: the
/// other systems want their own picture formats, which Gesit has none of
/// yet.
#[cfg(target_os = "linux")]
const ICON: &str = include_str!("../assets/gesit.svg");

#[cfg(target_os = "linux")]
pub fn icon_path() -> PathBuf {
    config::data_dir().join("gesit.svg")
}

/// What `gesit setup` puts into the system's menu: a desktop entry on
/// Linux, an application in `~/Applications` on macOS, a Start menu
/// shortcut on Windows.
pub fn menu_entry_path() -> PathBuf {
    if cfg!(target_os = "macos") {
        config::home().join("Applications/Gesit.app")
    } else if cfg!(windows) {
        config::config_home().join("Microsoft/Windows/Start Menu/Programs/Gesit.lnk")
    } else {
        config::desktop_data_dir().join("applications/gesit.desktop")
    }
}

/// What makes Gesit start at login, where that is a file: an autostart
/// entry on Linux, a launch agent on macOS. Windows keeps it in the
/// registry.
#[cfg(not(windows))]
pub fn autostart_path() -> PathBuf {
    if cfg!(target_os = "macos") {
        config::home().join(format!("Library/LaunchAgents/{APP_ID}.plist"))
    } else {
        config::config_home().join("autostart/gesit.desktop")
    }
}

/// Gesit's name where a system wants one written backwards.
#[cfg(any(not(windows), test))]
const APP_ID: &str = "io.github.azvyae.gesit";

/// The endings a program's file may have: none, or on Windows what the
/// system itself tries.
fn program_endings() -> &'static [&'static str] {
    if cfg!(windows) {
        &[".exe", ".cmd", ".bat", ""]
    } else {
        &[""]
    }
}

/// Finds a program on PATH.
pub fn which(program: &str) -> Option<PathBuf> {
    let named = |base: PathBuf| {
        program_endings().iter().find_map(|ending| {
            let mut name = base.clone().into_os_string();
            name.push(ending);
            let path = PathBuf::from(name);
            path.is_file().then_some(path)
        })
    };
    if program.contains(['/', '\\']) {
        return named(PathBuf::from(program));
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|dir| named(dir.join(program)))
}

/// Finds a program as `which` does, then in the folders where command line
/// tools are put and which only a terminal has in its search path.
pub fn find_program(program: &str) -> Option<PathBuf> {
    if let Some(found) = which(program) {
        return Some(found);
    }
    if program.contains(['/', '\\']) {
        return None;
    }
    tool_folders()
        .into_iter()
        .find_map(|dir| which(&dir.join(program).to_string_lossy()))
}

fn tool_folders() -> Vec<PathBuf> {
    let mut folders = Vec::new();
    if let Some(data) = std::env::var_os("APPDATA").map(PathBuf::from) {
        folders.push(data.join("npm"));
    }
    if let Some(data) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        folders.push(data.join("agy").join("bin"));
    }
    if let Some(home) = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
    {
        folders.extend(
            [
                ".local/bin",
                ".opencode/bin",
                ".bun/bin",
                ".npm-global/bin",
                ".volta/bin",
                ".local/share/pnpm",
                ".cargo/bin",
                "bin",
            ]
            .map(|dir| home.join(dir)),
        );
        // Node version managers keep one folder for each version.
        for (versions, bin) in [
            (".nvm/versions/node", "bin"),
            (".local/share/fnm/node-versions", "installation/bin"),
        ] {
            let mut found: Vec<PathBuf> = std::fs::read_dir(home.join(versions))
                .into_iter()
                .flatten()
                .flatten()
                .map(|entry| entry.path().join(bin))
                .collect();
            found.sort();
            folders.extend(found.into_iter().rev());
        }
    }
    folders.extend(["/usr/local/bin", "/opt/homebrew/bin", "/snap/bin"].map(PathBuf::from));
    folders
}

fn env_set(name: &str) -> bool {
    config::env_var(name).is_some()
}

/// The provider a new config starts with: whatever already works here.
/// `agent` is another agent found on this computer.
pub fn pick_provider(
    has_api_key: bool,
    has_ant: bool,
    has_claude_code: bool,
    agent: Option<&'static str>,
) -> &'static str {
    if has_api_key || has_ant {
        "claude"
    } else if has_claude_code {
        "claude-code"
    } else {
        agent.unwrap_or("claude")
    }
}

/// The provider that works here already, found the same way for every config.
pub fn found_provider() -> &'static str {
    pick_provider(
        env_set("ANTHROPIC_API_KEY"),
        which("ant").is_some(),
        find_program("claude").is_some(),
        crate::providers::harness::KNOWN
            .iter()
            .find(|known| find_program(known.bin).is_some())
            .map(|known| known.id),
    )
}

/// What the user is told, once, when the settings were written for Gesit
/// Cloud, which has ended.
pub const CLOUD_ENDED: &str = "Gesit Cloud has ended. Gesit goes on with your own AI.";

/// Writes down what [`Config::parse`] made of a file that used Gesit Cloud,
/// so that it is said once: its router off, and the user's own provider
/// where Gesit Cloud was the AI. Its other keys are left; `gesit doctor`
/// says they can go. None when nothing had to change; otherwise what to tell
/// the user.
pub fn settle_ended(config: &Config) -> Result<Option<String>> {
    settle_ended_in(&config::config_path(), config)
}

fn settle_ended_in(path: &Path, config: &Config) -> Result<Option<String>> {
    let ended = &config.ended;
    if !ended.changed() {
        return Ok(None);
    }
    let mut changes: Vec<(Vec<&str>, Change)> = Vec::new();
    let example: toml::Table = config::EXAMPLE.parse()?;
    if let Some(name) = ended.added {
        let rows = example["providers"][name].as_table();
        for (key, value) in rows.into_iter().flatten() {
            if let Some(value) = value.as_str() {
                let path = vec!["providers", name, key.as_str()];
                changes.push((path, Change::Text(value.to_string())));
            }
        }
    }
    if let Some(provider) = &ended.provider {
        changes.push((vec!["provider"], Change::Text(provider.clone())));
    }
    if ended.quick {
        changes.push((vec!["quick_provider"], Change::Remove));
    }
    if ended.router {
        changes.push((vec!["router", "kind"], Change::Remove));
    }
    let changes: Vec<(&[&str], Change)> = changes
        .iter()
        .map(|(path, change)| (path.as_slice(), change.clone()))
        .collect();
    edit::save_to(path, &changes)?;
    Ok(Some(match &ended.provider {
        Some(provider) => format!(
            "{CLOUD_ENDED} It is \u{201c}{provider}\u{201d} now, on the Model page of the settings."
        ),
        None => CLOUD_ENDED.to_string(),
    }))
}

/// The example config with its provider line pointing at `provider`.
pub fn starting_config(provider: &str) -> String {
    config::EXAMPLE.replacen(
        "provider = \"claude\"",
        &format!("provider = \"{provider}\""),
        1,
    )
}

/// A program path the way the Exec key of a desktop entry wants it.
#[cfg(any(target_os = "linux", test))]
fn exec_arg(exe: &Path) -> String {
    let mut out = String::from("\"");
    for c in exe.to_string_lossy().chars() {
        match c {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '%' => out.push_str("%%"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The application menu entry. Opening it starts Gesit in the tray,
/// listening, and shows its settings window; its right-click actions reach
/// the controls without the tray. `StartupWMClass` is the window's
/// application ID, so the desktop knows the window belongs to this entry.
#[cfg(any(target_os = "linux", test))]
pub fn menu_entry(exe: &Path, icon: &Path) -> String {
    let exe = exec_arg(exe);
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Gesit\n\
         GenericName=Desktop Agent\n\
         Comment=Say what you want; it sees the screen and does it\n\
         Exec={exe} launch\n\
         Icon={icon}\n\
         Terminal=false\n\
         Categories=Utility;Accessibility;\n\
         Keywords=agent;assistant;voice;ai;automation;\n\
         StartupNotify=true\n\
         StartupWMClass=gesit\n\
         Actions=listen;stop;quit;\n\
         \n\
         [Desktop Action listen]\n\
         Name=Turn Listening On or Off\n\
         Exec={exe} listen\n\
         \n\
         [Desktop Action stop]\n\
         Name=Stop What It Is Doing\n\
         Exec={exe} stop\n\
         \n\
         [Desktop Action quit]\n\
         Name=Quit Gesit\n\
         Exec={exe} quit\n",
        icon = icon.display()
    )
}

/// The entry that starts Gesit when the user logs in: in the tray only,
/// without the settings window.
#[cfg(any(target_os = "linux", test))]
pub fn autostart_entry(exe: &Path, icon: &Path) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Gesit\n\
         Comment=Desktop agent\n\
         Exec={} launch --background\n\
         Icon={}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        exec_arg(exe),
        icon.display()
    )
}

#[cfg(not(windows))]
fn write(path: &Path, content: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("could not create {}", dir.display()))?;
    }
    std::fs::write(path, content).with_context(|| format!("could not write {}", path.display()))
}

/// Whether an autostart entry with this text starts anything: desktops turn
/// an entry off by marking it rather than by removing it.
#[cfg(any(target_os = "linux", test))]
pub fn entry_enabled(text: &str) -> bool {
    !text.lines().any(|line| {
        let line: String = line.split_whitespace().collect();
        line.eq_ignore_ascii_case("hidden=true")
            || line.eq_ignore_ascii_case("x-gnome-autostart-enabled=false")
    })
}

/// Text as it may stand inside an XML file.
#[cfg(any(target_os = "macos", test))]
fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// What macOS reads about the application: its name, the program inside
/// it, and why it wants the microphone, which macOS shows when it asks.
#[cfg(any(target_os = "macos", test))]
pub fn mac_info(version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Gesit</string>
    <key>CFBundleDisplayName</key><string>Gesit</string>
    <key>CFBundleIdentifier</key><string>{APP_ID}</string>
    <key>CFBundleExecutable</key><string>gesit</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>{version}</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSMicrophoneUsageDescription</key><string>Gesit listens for what you ask it to do.</string>
    <key>NSSpeechRecognitionUsageDescription</key><string>Gesit turns what you say into text.</string>
</dict>
</plist>
"#,
        version = xml(version)
    )
}

/// The launch agent that starts Gesit when the user logs in to a Mac, in
/// the background only.
#[cfg(any(target_os = "macos", test))]
pub fn mac_launch_agent(program: &Path) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>{APP_ID}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{program}</string>
        <string>launch</string>
        <string>--background</string>
    </array>
    <key>RunAtLoad</key><true/>
    <key>ProcessType</key><string>Interactive</string>
</dict>
</plist>
"#,
        program = xml(&program.to_string_lossy())
    )
}

/// The program inside the application `gesit setup` makes on a Mac.
#[cfg(target_os = "macos")]
fn mac_program() -> PathBuf {
    menu_entry_path().join("Contents/MacOS/gesit")
}

/// What Windows runs to open Gesit. Gesit is a console program, so that
/// the `gesit` command works in a terminal; started through the console
/// host without a window, it shows only its own.
#[cfg(any(windows, test))]
pub fn windows_launch(exe: &Path, background: bool) -> (String, String) {
    let mut arguments = format!("--headless \"{}\" launch", exe.display());
    if background {
        arguments.push_str(" --background");
    }
    ("conhost.exe".into(), arguments)
}

/// Makes a Start menu shortcut. What it points to arrives in the
/// environment, never as part of the script.
#[cfg(any(windows, test))]
const WINDOWS_SHORTCUT: &str = r#"
$link = (New-Object -ComObject WScript.Shell).CreateShortcut($env:GESIT_LINK)
$link.TargetPath = $env:GESIT_TARGET
$link.Arguments = $env:GESIT_ARGUMENTS
$link.IconLocation = "$env:GESIT_EXE,0"
$link.Description = 'Say what you want; it sees the screen and does it'
$link.WindowStyle = 7
$link.Save()
"#;

#[cfg(windows)]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
fn registry(args: &[&str]) -> bool {
    use crate::os::Quiet;
    std::process::Command::new("reg.exe")
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .quiet()
        .status()
        .is_ok_and(|status| status.success())
}

/// The menu entry of the .deb and the .rpm.
#[cfg(target_os = "linux")]
const PACKAGED_ENTRY: &str = "/usr/share/applications/gesit.desktop";

/// Whether `exe` is the one a package installed, whose menu entry is there.
#[cfg(target_os = "linux")]
fn from_package(exe: &Path, entry: bool) -> bool {
    entry && exe == Path::new("/usr/bin/gesit")
}

/// Puts Gesit into the system's menu, pointing at the program `exe`.
#[cfg(target_os = "linux")]
fn install_menu_entry(exe: &Path) -> Result<()> {
    let icon = icon_path();
    write(&icon, ICON)?;
    if from_package(exe, Path::new(PACKAGED_ENTRY).is_file()) {
        // The package brought an entry for everybody. One of the user's own
        // would hide it, and still be there when the package is gone.
        return remove(&menu_entry_path());
    }
    write(&menu_entry_path(), &menu_entry(exe, &icon))
}

/// On a Mac the menu entry is an application: a directory with the program
/// in it and a note about it. The program is copied in, so the permissions
/// macOS grants belong to Gesit and not to the terminal it was built in.
#[cfg(target_os = "macos")]
fn install_menu_entry(exe: &Path) -> Result<()> {
    // Opened from the disk image's application, wherever that was put.
    if exe
        .ancestors()
        .any(|dir| dir.extension().is_some_and(|ending| ending == "app"))
    {
        return Ok(());
    }
    let app = menu_entry_path();
    write(
        &app.join("Contents/Info.plist"),
        &mac_info(env!("CARGO_PKG_VERSION")),
    )?;
    let program = mac_program();
    if exe != program {
        if let Some(dir) = program.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("could not create {}", dir.display()))?;
        }
        std::fs::copy(exe, &program)
            .with_context(|| format!("could not copy Gesit into {}", app.display()))?;
    }
    Ok(())
}

#[cfg(windows)]
fn install_menu_entry(exe: &Path) -> Result<()> {
    use crate::os::Quiet;
    let link = menu_entry_path();
    if let Some(dir) = link.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("could not create {}", dir.display()))?;
    }
    let (target, arguments) = windows_launch(exe, false);
    let made = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            WINDOWS_SHORTCUT,
        ])
        .env("GESIT_LINK", &link)
        .env("GESIT_TARGET", target)
        .env("GESIT_ARGUMENTS", arguments)
        .env("GESIT_EXE", exe)
        .stdin(std::process::Stdio::null())
        .quiet()
        .status()
        .context("could not run PowerShell to make the Start menu shortcut")?;
    if !made.success() || !link.is_file() {
        anyhow::bail!("the Start menu shortcut could not be made");
    }
    Ok(())
}

/// Whether Gesit starts when the user logs in.
#[cfg(target_os = "linux")]
pub fn autostart_on() -> bool {
    std::fs::read_to_string(autostart_path()).is_ok_and(|text| entry_enabled(&text))
}

#[cfg(target_os = "macos")]
pub fn autostart_on() -> bool {
    autostart_path().is_file()
}

#[cfg(windows)]
pub fn autostart_on() -> bool {
    registry(&["query", RUN_KEY, "/v", "Gesit"])
}

#[cfg(not(windows))]
fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("could not remove {}", path.display())),
    }
}

/// Turns starting at login on or off.
#[cfg(target_os = "linux")]
pub fn set_autostart(on: bool) -> Result<()> {
    let login = autostart_path();
    if !on {
        return remove(&login);
    }
    let exe = crate::os::own_program().context("could not find the gesit binary")?;
    let icon = icon_path();
    if !icon.is_file() {
        write(&icon, ICON)?;
    }
    write(&login, &autostart_entry(&exe, &icon))
}

#[cfg(target_os = "macos")]
pub fn set_autostart(on: bool) -> Result<()> {
    let login = autostart_path();
    if !on {
        return remove(&login);
    }
    // The program inside the application, once `gesit setup` made one:
    // that is the one macOS has given its permissions to.
    let mut program = mac_program();
    if !program.is_file() {
        program = crate::os::own_program().context("could not find the gesit binary")?;
    }
    write(&login, &mac_launch_agent(&program))
}

#[cfg(windows)]
pub fn set_autostart(on: bool) -> Result<()> {
    if !on {
        // Nothing to delete is as good as deleted.
        registry(&["delete", RUN_KEY, "/v", "Gesit", "/f"]);
        return Ok(());
    }
    let exe = crate::os::own_program().context("could not find the gesit binary")?;
    let (target, arguments) = windows_launch(&exe, true);
    let command = format!("{target} {arguments}");
    if !registry(&[
        "add", RUN_KEY, "/v", "Gesit", "/t", "REG_SZ", "/d", &command, "/f",
    ]) {
        anyhow::bail!("Windows did not take the start-at-login entry");
    }
    Ok(())
}

/// Writes a starting config when there is none. Returns the provider it
/// starts with, or None when a config was already there.
pub fn ensure_config() -> Result<Option<&'static str>> {
    let path = config::config_path();
    if path.exists() {
        return Ok(None);
    }
    let provider = found_provider();
    if let Some(dir) = path.parent() {
        crate::private::folder(dir)?;
    }
    crate::private::write(&path, starting_config(provider))?;
    Ok(Some(provider))
}

/// Downloads an engine and the server that runs it, saying how much that is
/// first and how far it has come. With `gpu` the server is the build for the
/// graphics card.
fn download(wanted: Download, gpu: bool) -> Result<()> {
    println!(
        "Downloading {} ({} MB), once...",
        wanted.title(),
        wanted.missing_bytes(gpu) / 1_000_000
    );
    let http = crate::providers::http_client()?;
    let mut last = 0;
    let report = |done: u64, total: u64| {
        let tenth = (done * 10).checked_div(total).unwrap_or(0);
        if tenth > last {
            last = tenth;
            println!("  {}%", tenth * 10);
        }
    };
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(wanted.install(&http, gpu, report))
}

/// Refuses a larger model this computer cannot run, with the reason.
pub fn may_fetch(wanted: Download) -> Result<()> {
    match wanted.fits(crate::hardware::Machine::here()) {
        crate::hardware::Fit::Yes => Ok(()),
        crate::hardware::Fit::No(why) => {
            bail!("{why} Gesit offers it only on a computer that can run it.")
        }
    }
}

/// Downloads an engine where it is not here yet, and makes it the speech
/// engine.
pub fn fetch_engine(wanted: Download) -> Result<()> {
    may_fetch(wanted)?;
    let gpu = Config::load()?.voice.gpu;
    let name = wanted.title();
    if let Download::Large(model) = wanted {
        println!("{name}, {}:", crate::large::licence(model));
        println!("  {}", crate::large::licence_url(model));
        println!("  {}", crate::large::note(model));
    }
    if wanted.ready(gpu) {
        println!("{name} is already here.");
    } else {
        download(wanted, gpu)?;
    }
    let config = edit::save(&wanted.choice())?;
    println!("Speech to text: {name}, on this computer. Quit Gesit and open it again to use it.");
    if let Some(gap) = wanted.gap(&config.voice.languages()) {
        println!("{gap}");
    }
    if let Download::Large(_) = wanted
        && !config.voice.gpu
    {
        println!(
            "It is meant for the graphics card: turn that on in the settings, under Voice, or write gpu = true under [voice]."
        );
    }
    Ok(())
}

/// Downloads a decision model for the local router, the one in the settings
/// where none is named, and the server that runs it. Turns nothing on: that
/// is a line in the config. A larger one this computer cannot run is refused.
pub fn fetch_router(wanted: Option<route::Decider>) -> Result<()> {
    let config = Config::load()?;
    let decider = match wanted {
        Some(decider) => decider,
        None => {
            if let Some(why) = &config.unfit.router {
                bail!("{why} Gesit offers it only on a computer that can run it.");
            }
            match route::Decider::named(&config.router.model) {
                Some(decider) => decider,
                None => bail!(
                    "router.model is a file of your own ({}): there is nothing to download",
                    config.router.model
                ),
            }
        }
    };
    if let crate::hardware::Fit::No(why) = decider.fits(crate::hardware::Machine::here()) {
        bail!("{why} Gesit offers it only on a computer that can run it.");
    }
    let gpu = config.router.gpu;
    let title = decider.title();
    println!("{title}, under the {}:", route::LICENCE);
    println!("  {}", decider.licence_url());
    println!("  {}", route::LICENCE_LIMIT);
    if decider.is_large() {
        println!("  {}", decider.note());
    }
    let bytes = route::missing_bytes(decider, gpu);
    if bytes == 0 {
        println!("{title} is already here.");
    } else {
        println!("Downloading {title} ({} MB), once...", bytes / 1_000_000);
        let http = crate::providers::http_client()?;
        let mut last = 0;
        let report = |done: u64, total: u64| {
            let tenth = (done * 10).checked_div(total).unwrap_or(0);
            if tenth > last {
                last = tenth;
                println!("  {}%", tenth * 10);
            }
        };
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(route::install(&http, decider, gpu, report))?;
    }
    let name = decider.name();
    let also = if config.router.model.trim().eq_ignore_ascii_case(name) {
        String::new()
    } else {
        format!(" and model = \"{name}\"")
    };
    println!(
        "Try it with `gesit route \"go left\" --commands left,right`. To use it, choose it under Decision model on the Model page of the settings, or write kind = \"local\"{also} under [router] in {} and open Gesit again.",
        config::config_path().display()
    );
    Ok(())
}

/// `gesit setup --embedder`: downloads an embedder, the one in the
/// settings where none is named, and what runs it. Turns nothing on.
pub fn fetch_embedder(wanted: Option<embed::Embedder>) -> Result<()> {
    let router = Config::load()?.router;
    let embedder = match wanted {
        Some(embedder) => embedder,
        None => embed::Embedder::named(&router.embedder)?,
    };
    let gpu = router.gpu;
    let title = embedder.title();
    println!("{title}, {}:", embedder.licence());
    println!("  {}", embedder.licence_url());
    let runner = if embedder.is_clap() {
        embed::RUNNER_TITLE
    } else {
        "llama.cpp's server, the one Qwen3-ASR uses"
    };
    println!("  run by {runner}");
    let bytes = embed::missing_bytes(embedder, gpu);
    if bytes == 0 {
        println!("{title} is already here.");
    } else {
        println!("Downloading {title} ({} MB), once...", bytes / 1_000_000);
        let http = crate::providers::http_client()?;
        let mut last = 0;
        let report = |done: u64, total: u64| {
            let tenth = (done * 10).checked_div(total).unwrap_or(0);
            if tenth > last {
                last = tenth;
                println!("  {}%", tenth * 10);
            }
        };
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(embed::install(&http, embedder, gpu, report))?;
    }
    let name = embedder.name();
    let also = if router.embedder.trim().eq_ignore_ascii_case(name) {
        String::new()
    } else {
        format!(" and embedder = \"{name}\"")
    };
    println!(
        "Try it with `gesit route --sound <file.wav> --commands \"new tab,close tab\"`. To use it, choose \"By sound, on this computer\" under Decision model on the Model page of the settings, or write kind = \"embed\"{also} under [router] in {} and open Gesit again.",
        config::config_path().display()
    );
    Ok(())
}

/// Fetches the speech engine Gesit starts with now, so the first launch
/// starts listening at once. Not fatal: Gesit fetches it itself the first
/// time it listens. Another engine in the config is larger and waits for the
/// user to ask for it.
fn fetch_speech_model(config: &Config) {
    let voice = &config.voice;
    if let Some(was) = voice.retired() {
        println!("{}", stt::retired_note(voice, was));
    }
    let label = stt::engine_label(voice);
    let Some(wanted) = Download::of(voice) else {
        println!("Speech to text: {label}");
        return;
    };
    let name = wanted.title();
    if wanted.ready(false) {
        println!("Speech to text: {label}");
    } else if !wanted.available(false) {
        println!(
            "Speech to text: {name} has no ready-made program for this computer; choose another speech engine in the settings window"
        );
    } else if wanted != Download::Parakeet {
        println!(
            "Speech to text: {name} is not downloaded yet. Run `gesit setup {}`, or use the settings window.",
            wanted.flag()
        );
    } else if let Err(e) = download(wanted, voice.gpu) {
        println!("{name} not fetched ({e:#}). Gesit fetches it the first time it listens.");
    } else {
        println!("Speech to text: {}", stt::engine_label(voice));
    }
}

/// What to do once setup is done, in the words of this system.
const FIRST_STEPS: &str = if cfg!(target_os = "macos") {
    "Open Gesit from your Applications folder or with Spotlight. Its settings window opens, and\n\
     Gesit itself runs in the background and listens: say what you want done. The first time,\n\
     macOS asks you to allow the microphone, screen recording and accessibility for Gesit\n\
     (System Settings, Privacy & Security); open Gesit again after allowing them."
} else if cfg!(windows) {
    "Open Gesit from the Start menu. Its settings window opens, and Gesit itself runs in the\n\
     background and listens: say what you want done."
} else {
    "Open Gesit from your application menu. Its settings window opens, and Gesit\n\
     itself sits in the system tray and listens: say what you want done. The first\n\
     time, your desktop asks once to share the screen and allow control."
};

/// `autostart`: Some(true) starts Gesit at login, Some(false) stops that,
/// None leaves it as it is.
pub fn setup(autostart: Option<bool>) -> Result<()> {
    let path = config::config_path();
    match ensure_config()? {
        None => println!("Config kept: {}", path.display()),
        Some(provider) => println!("Config written: {} (provider: {provider})", path.display()),
    }

    let exe = crate::os::own_program().context("could not find the gesit binary")?;
    install_menu_entry(&exe)?;
    println!("In the application menu: {}", menu_entry_path().display());

    match autostart {
        Some(on) => set_autostart(on)?,
        // An entry from an older version may open the settings window at
        // every login, run the daemon directly, or point at a program
        // that has moved: it is written again.
        None if autostart_on() => set_autostart(true)?,
        None => {}
    }
    if autostart_on() {
        println!("Starts when you log in: yes (the settings window turns that off)");
    } else {
        println!("Starts when you log in: no (the settings window turns that on)");
    }

    match Config::load() {
        Ok(config) => fetch_speech_model(&config),
        Err(e) => println!("The config has a problem: {e:#}"),
    }

    println!("\n{}", FIRST_STEPS);
    println!("\nAlso:");
    println!("  gesit doctor            check that everything Gesit needs is here");
    println!("  gesit ask \"open the calculator and add 2 and 2\"");
    Ok(())
}

/// Lets the user who sits at the computer use uinput, through which the
/// kernel takes a virtual game controller.
#[cfg(any(target_os = "linux", test))]
const PAD_RULE: &str =
    r#"KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput""#;

/// What the user has to do for the game controller, in words. Gesit never
/// asks for the administrator password, so it does not do this itself.
#[cfg(target_os = "linux")]
pub fn pad_steps() -> String {
    linux_pad_steps()
}

#[cfg(any(target_os = "linux", test))]
fn linux_pad_steps() -> String {
    format!(
        "Gesit adds a game controller through /dev/uinput, which only the administrator may use\n\
         at first. Run these two commands once; they ask for your password, Gesit never does:\n\n  \
         echo '{PAD_RULE}' | sudo tee /etc/udev/rules.d/70-gesit-pad.rules\n  \
         sudo modprobe uinput && sudo udevadm control --reload && sudo udevadm trigger --sysname-match=uinput\n\n\
         Every program you run can then add input devices, not only Gesit. To undo it, delete\n\
         that file and restart the computer. `gesit doctor` says whether it worked."
    )
}

#[cfg(windows)]
pub fn pad_steps() -> String {
    "Gesit adds a game controller through the ViGEmBus driver. Install it from\n\
     https://github.com/nefarius/ViGEmBus/releases; `gesit doctor` says whether it worked."
        .into()
}

#[cfg(not(any(target_os = "linux", windows)))]
pub fn pad_steps() -> String {
    "A game controller cannot be added on macOS; Gesit plays with keys and the pointer.".into()
}

/// Whether a virtual game controller can be added.
fn pad_check() -> Check {
    let reach = crate::pad::within_reach();
    let hint = reach
        .as_ref()
        .err()
        .map_or_else(String::new, |e| format!("{e:#}"));
    check(
        reach.is_ok(),
        false,
        "game controller, for games made for one",
        &hint,
    )
}

/// One thing Gesit needs, and whether it is here.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub ok: bool,
    /// A missing optional part is reported but does not fail the check.
    pub required: bool,
    pub what: String,
    /// What to do about it when it is missing.
    pub hint: String,
}

fn check(ok: bool, required: bool, what: &str, hint: &str) -> Check {
    Check {
        ok,
        required,
        what: what.into(),
        hint: hint.into(),
    }
}

#[cfg(target_os = "linux")]
fn gst_has(element: &str) -> bool {
    // Without `--exists`, which older GStreamers answer with no for a plugin
    // whose own version is lower than theirs, such as PipeWire's.
    std::process::Command::new("gst-inspect-1.0")
        .arg(element)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Whether the provider in use has what it needs to answer.
pub fn provider_check(config: &Config) -> Check {
    let name = &config.provider;
    match config.active_provider() {
        ProviderConfig::Anthropic { api_key_env, .. } => check(
            env_set(api_key_env) || which("ant").is_some(),
            true,
            &format!("provider \"{name}\": Claude API credentials"),
            &format!("run `ant auth login`, or export {api_key_env}"),
        ),
        ProviderConfig::Openai {
            api_key_env: Some(key),
            ..
        } => check(
            env_set(key),
            true,
            &format!("provider \"{name}\": {key} is set"),
            &format!("export {key}"),
        ),
        ProviderConfig::Openai { base_url, .. } => check(
            true,
            true,
            &format!("provider \"{name}\": {base_url} (no key needed)"),
            "",
        ),
        ProviderConfig::ClaudeCode { bin, .. } => check(
            find_program(bin).is_some(),
            true,
            &format!("provider \"{name}\": {bin} is installed"),
            "install Claude Code and sign in",
        ),
        ProviderConfig::Harness {
            cli, bin, command, ..
        } => {
            let known = crate::providers::harness::known(cli);
            let program = command
                .first()
                .or(bin.as_ref())
                .map(String::as_str)
                .or(known.map(|known| known.bin))
                .unwrap_or(cli);
            let hint = match known {
                Some(known) => format!(
                    "install {} ({}) and sign in with `{}`",
                    known.name, known.get, known.sign_in
                ),
                None => format!("install it or fix providers.{name}.command"),
            };
            check(
                find_program(program).is_some(),
                true,
                &format!("provider \"{name}\": {program} is installed"),
                &hint,
            )
        }
        ProviderConfig::Command { command } => check(
            find_program(&command[0]).is_some(),
            true,
            &format!("provider \"{name}\": {} is installed", command[0]),
            "install it or fix providers.<name>.command",
        ),
    }
}

/// Says so when the graphics card is asked for and the engine in use has
/// no way to it. Nothing stops working: the processor does the work.
fn gpu_check(config: &Config) -> Option<Check> {
    let voice = &config.voice;
    (voice.gpu && Download::of(voice).is_some()).then(|| {
        check(
            stt::gpu_in_reach(voice),
            false,
            "voice: speech to text on the graphics card",
            "download its build for the graphics card in the settings window, under Voice",
        )
    })
}

/// Says so when the engine in use does not understand a language the user
/// speaks.
fn language_check(config: &Config) -> Option<Check> {
    let voice = &config.voice;
    let wanted = Download::of(voice)?;
    let gap = wanted.gap(&voice.languages())?;
    Some(check(
        false,
        false,
        &format!("voice: {} knows the languages you speak", wanted.title()),
        &format!("{gap} Choose another speech engine in the settings window, under Voice"),
    ))
}

fn voice_check(config: &Config) -> Check {
    let voice = &config.voice;
    let Some(wanted) = Download::of(voice) else {
        return match voice.engine() {
            Engine::System => check(
                system_stt::OFFERED,
                false,
                &format!("voice: {}", system_stt::TITLE),
                "there is none on this system: choose another speech engine in the settings window, under Voice",
            ),
            _ => check(true, false, "voice: a speech server is set", ""),
        };
    };
    let title = format!("voice: {}", wanted.title());
    if !wanted.ready(false) && !wanted.available(false) {
        return check(
            false,
            false,
            &title,
            "it has no ready-made program for this computer: choose another speech engine in the settings window, under Voice",
        );
    }
    let later = if wanted == Download::Parakeet {
        " (Gesit also fetches it the first time it listens)"
    } else {
        ""
    };
    check(
        wanted.ready(false),
        false,
        &title,
        &format!(
            "download it in the settings window, under Voice, or run `gesit setup {}`{later}",
            wanted.flag()
        ),
    )
}

/// Says where the Whisper models of an earlier Gesit are, if any.
fn old_models_note() -> Option<Check> {
    let (dir, bytes) = stt::old_models()?;
    Some(check(
        true,
        false,
        &format!(
            "Whisper models in {} ({} MB) are no longer used: you can delete them",
            dir.display(),
            bytes / 1_000_000
        ),
        "",
    ))
}

/// Says which keys of the settings were Gesit Cloud's, which has ended: they
/// are ignored and can be deleted.
fn ended_note(config: &Config) -> Option<Check> {
    let ended = &config.ended;
    let mut keys = ended.leftovers.clone();
    if ended.router {
        keys.insert(0, "router.kind = \"remote\"".into());
    }
    (!keys.is_empty()).then(|| {
        check(
            true,
            false,
            &format!(
                "Gesit Cloud has ended: {} in {} no longer mean anything, you can delete them",
                keys.join(", "),
                config::config_path().display()
            ),
            "",
        )
    })
}

/// What this computer is, and which larger models it is offered. None of
/// them has been tried by Gesit.
fn machine_note(machine: &crate::hardware::Machine) -> Check {
    let speech = crate::large::fitting(machine)
        .into_iter()
        .map(crate::large::title);
    let deciders = route::Decider::ALL
        .into_iter()
        .filter(|one| one.is_large() && one.fits(machine).yes())
        .map(route::Decider::title);
    let larger: Vec<&str> = speech.chain(deciders).collect();
    let what = if larger.is_empty() {
        format!(
            "this computer: {}; no larger models for it (they need an NVIDIA graphics card with 4 GB of memory or more, or a Mac with an M3 chip or newer)",
            machine.summary()
        )
    } else {
        format!(
            "this computer: {}; larger models it can run: {} (not tried by Gesit yet)",
            machine.summary(),
            larger.join(", ")
        )
    };
    check(true, false, &what, "")
}

/// A larger model the settings name that this computer cannot run: the
/// default of its kind is used instead.
fn unfit_notes(config: &Config) -> Vec<Check> {
    let unfit = &config.unfit;
    let voice = unfit.voice.as_ref().map(|why| {
        check(
            false,
            false,
            "voice: the speech model in the settings runs on this computer",
            &format!("{why} Parakeet listens instead; choose another engine in the settings window, under Voice"),
        )
    });
    let router = unfit
        .router
        .as_ref()
        .filter(|_| config.router.kind == config::RouterKind::Local)
        .map(|why| {
            check(
                false,
                false,
                "local router: the decision model in the settings runs on this computer",
                &format!("{why} d1-omni-600M decides instead"),
            )
        });
    voice.into_iter().chain(router).collect()
}

/// Whether what decides before the model can run, where it is asked for.
fn router_check(config: &Config) -> Option<Check> {
    let router = &config.router;
    if router.kind == config::RouterKind::Embed {
        let Ok(embedder) = embed::Embedder::named(&router.embedder) else {
            return None;
        };
        let (model, runner) = (embed::has_model(embedder), embed::has_runner(embedder));
        let here = |yes: bool| if yes { "here" } else { "not here" };
        let what = format!(
            "decision by sound (experimental): {}, model {}, runner {}",
            embedder.title(),
            here(model),
            here(runner)
        );
        return Some(check(
            model && runner,
            false,
            &what,
            "download it on the Model page of the settings or with `gesit setup --embedder`",
        ));
    }
    (router.kind == config::RouterKind::Local).then(|| {
        check(
            route::ready(router),
            false,
            "local router (experimental)",
            "download its model on the Model page of the settings or with `gesit setup --router`, or write the path of a .gguf file as router.model",
        )
    })
}

/// The tools a Linux desktop has to have for Gesit to see, hear and act.
#[cfg(target_os = "linux")]
fn system_checks(checks: &mut Vec<Check>) {
    checks.push(check(
        env_set("XDG_RUNTIME_DIR") && env_set("DBUS_SESSION_BUS_ADDRESS"),
        true,
        "running inside a desktop session",
        "start gesit from your graphical session, not over plain ssh",
    ));
    checks.push(check(
        which("gst-launch-1.0").is_some(),
        true,
        "GStreamer tools (screen and camera capture)",
        "install gstreamer1.0-tools",
    ));
    checks.push(check(
        gst_has("pipewiresrc"),
        true,
        "GStreamer PipeWire plugin (screen capture)",
        "install gstreamer1.0-pipewire",
    ));
    for element in ["videoconvert", "videoscale"] {
        checks.push(check(
            gst_has(element),
            true,
            &format!("GStreamer element {element}"),
            "install gstreamer1.0-plugins-base",
        ));
    }
    checks.push(check(
        gst_has("v4l2src") && gst_has("jpegenc"),
        false,
        "camera capture (v4l2src, jpegenc)",
        "install gstreamer1.0-plugins-good to use --camera",
    ));
    checks.push(check(
        which("pw-record").is_some(),
        false,
        "microphone capture (pw-record)",
        "install pipewire-bin to use voice",
    ));
}

/// Windows and macOS bring what Gesit sees, hears and acts through. What
/// can be missing there is the user's permission, which only shows when
/// Gesit tries.
#[cfg(not(target_os = "linux"))]
fn system_checks(checks: &mut Vec<Check>) {
    let hint = if cfg!(target_os = "macos") {
        "macOS asks for the microphone, screen recording and accessibility the first time; allow Gesit under System Settings, Privacy & Security, then open it again"
    } else {
        "windows that run as administrator cannot be controlled unless Gesit runs as administrator too"
    };
    checks.push(check(
        true,
        false,
        "screen, pointer, keyboard and microphone come with this system",
        hint,
    ));
}

/// How Gesit shows what it hears and does.
#[cfg(target_os = "linux")]
fn display_checks(checks: &mut Vec<Check>) {
    checks.push(check(
        std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty()),
        false,
        "on-screen bar (an X11 or XWayland display)",
        "without one, Gesit shows what it hears and does in notifications instead",
    ));
    checks.push(check(
        which("notify-send").is_some(),
        false,
        "notifications (notify-send)",
        "install libnotify-bin: approval prompts and results use it when the on-screen bar cannot",
    ));
}

#[cfg(not(target_os = "linux"))]
fn display_checks(checks: &mut Vec<Check>) {
    checks.push(check(
        false,
        false,
        "on-screen bar and tray icon",
        "not on this system yet: Gesit shows what it hears and does in notifications, and the settings window holds its controls",
    ));
}

/// Whether the system's menu has Gesit: from `gesit setup`, or from the
/// package or disk image it came in.
fn in_menu() -> bool {
    #[cfg(target_os = "linux")]
    let packaged = Path::new(PACKAGED_ENTRY).is_file();
    #[cfg(target_os = "macos")]
    let packaged = Path::new("/Applications/Gesit.app").is_dir();
    #[cfg(windows)]
    let packaged = false;
    packaged || menu_entry_path().exists()
}

/// Everything Gesit needs on this machine, checked now.
pub fn checks() -> Vec<Check> {
    let mut checks = Vec::new();
    let config = Config::load();
    match &config {
        Ok(config) => {
            checks.push(check(true, true, "config is valid", ""));
            checks.push(provider_check(config));
            checks.push(voice_check(config));
            checks.extend(language_check(config));
            checks.extend(gpu_check(config));
            checks.extend(old_models_note());
            checks.extend(router_check(config));
            checks.extend(ended_note(config));
            checks.extend(unfit_notes(config));
        }
        Err(e) => checks.push(check(false, true, "config is valid", &format!("{e:#}"))),
    }
    checks.push(machine_note(crate::hardware::Machine::here()));
    system_checks(&mut checks);
    checks.push(check(
        in_menu(),
        false,
        "application menu entry",
        "run `gesit setup` to add Gesit to the application menu",
    ));
    display_checks(&mut checks);
    checks.push(pad_check());
    checks
}

/// Prints every check and returns whether all required ones passed.
pub fn doctor() -> bool {
    let mut all_required = true;
    for c in &checks() {
        let mark = match (c.ok, c.required) {
            (true, _) => "ok     ",
            (false, true) => "MISSING",
            (false, false) => "skipped",
        };
        println!("{mark}  {}", c.what);
        if !c.ok && !c.hint.is_empty() {
            println!("         -> {}", c.hint);
        }
        all_required &= c.ok || !c.required;
    }
    all_required
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doctor_warns_about_a_language_the_engine_lacks() {
        let with = |voice: &str| {
            let text = format!(
                "provider = \"p\"\n[providers.p]\nkind = \"claude-code\"\n[voice]\n{voice}"
            );
            language_check(&Config::parse(&text).unwrap())
        };
        let lacking = with("engine = \"parakeet\"\nlanguage = \"en,id\"").unwrap();
        // A warning: the engine still runs.
        assert!(!lacking.ok && !lacking.required);
        assert!(lacking.hint.contains("Indonesian"), "{}", lacking.hint);
        assert_eq!(with("engine = \"parakeet\"\nlanguage = \"en\""), None);
        assert_eq!(with("engine = \"fun-asr\"\nlanguage = \"en,id\""), None);
        assert_eq!(with("engine = \"system\"\nlanguage = \"id\""), None);
    }

    #[test]
    fn a_file_written_for_gesit_cloud_is_put_in_order_once() {
        let file = std::env::temp_dir().join(format!("gesit-settle-{}.toml", std::process::id()));
        let was = "# mine\nprovider = \"gesit-cloud\" # hosted\n[cloud]\nbefore = \"own\"\n[providers.gesit-cloud]\nkind = \"gesit-cloud\"\n[providers.own]\nkind = \"claude-code\"\nmodel = \"opus\"\n[voice]\nthreshold = 0.7 # quiet room\n[router]\nkind = \"remote\"\nthreshold = 0.9\ncloud_timeout_ms = 1500\n";
        std::fs::write(&file, was).unwrap();
        let before = Config::parse(was).unwrap();
        let told = settle_ended_in(&file, &before).unwrap().unwrap();
        assert!(
            told.starts_with(CLOUD_ENDED) && told.contains("own"),
            "{told}"
        );
        let now = std::fs::read_to_string(&file).unwrap();
        let after = Config::parse(&now).unwrap();
        assert_eq!(after.provider, "own");
        assert_eq!(after.router.kind, crate::config::RouterKind::Off);
        assert!(!after.ended.changed(), "it is not told again");
        assert_eq!(settle_ended_in(&file, &after).unwrap(), None);
        // What is left only gets a line in `gesit doctor`.
        let note = ended_note(&after).unwrap();
        assert!(note.what.contains("[cloud]") && note.what.contains("router.cloud_timeout_ms"));
        assert!(note.ok && !note.required);
        // Nothing else has changed.
        for kept in [
            "# mine",
            "threshold = 0.7 # quiet room",
            "threshold = 0.9",
            "model = \"opus\"",
        ] {
            assert!(now.contains(kept), "{kept} is gone from:\n{now}");
        }
        std::fs::remove_file(file).unwrap();
        // Only the router: the one sentence.
        let own = "provider = \"c\"\n[providers.c]\nkind = \"claude-code\"\n[router]\nkind = \"remote\"\n";
        let file = std::env::temp_dir().join(format!("gesit-settle-r-{}.toml", std::process::id()));
        std::fs::write(&file, own).unwrap();
        let told = settle_ended_in(&file, &Config::parse(own).unwrap());
        assert_eq!(told.unwrap().as_deref(), Some(CLOUD_ENDED));
        std::fs::remove_file(file).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_packages_agree_with_gesit_setup() {
        let packaged = include_str!("../packaging/gesit.desktop");
        assert_eq!(
            packaged,
            menu_entry(Path::new("gesit"), Path::new("gesit")),
            "packaging/gesit.desktop is the entry `gesit setup` writes"
        );
        assert!(from_package(Path::new("/usr/bin/gesit"), true));
        assert!(!from_package(Path::new("/usr/bin/gesit"), false));
        assert!(!from_package(Path::new("/home/a/.local/bin/gesit"), true));
    }

    #[test]
    fn the_controller_needs_one_rule_and_says_how_to_install_it() {
        let steps = linux_pad_steps();
        assert!(steps.contains(&format!(
            "echo '{PAD_RULE}' | sudo tee /etc/udev/rules.d/70-gesit-pad.rules\n"
        )));
        assert!(!PAD_RULE.contains('\''), "it stands between single quotes");
        assert!(PAD_RULE.contains(r#"TAG+="uaccess""#));
        assert_eq!(steps.matches("sudo tee").count(), 1);
        assert_eq!(
            steps.lines().filter(|line| line.starts_with("  ")).count(),
            2,
            "two commands: {steps}"
        );
    }

    #[test]
    fn setup_prefers_what_already_works() {
        let agent = Some("codex");
        assert_eq!(pick_provider(true, false, true, agent), "claude");
        assert_eq!(pick_provider(false, true, true, agent), "claude");
        assert_eq!(pick_provider(false, false, true, agent), "claude-code");
        assert_eq!(pick_provider(false, false, false, agent), "codex");
        assert_eq!(pick_provider(false, false, false, None), "claude");
    }

    #[test]
    fn every_starting_config_is_valid() {
        for provider in ["claude", "claude-code", "codex", "opencode", "agy"] {
            let config = Config::parse(&starting_config(provider)).unwrap();
            assert_eq!(config.provider, provider);
        }
    }

    const EXE: &str = "/home/u/.local/bin/gesit";
    const ICON_FILE: &str = "/home/u/.local/share/gesit/gesit.svg";

    /// The keys of one group of a desktop entry.
    fn group<'a>(entry: &'a str, name: &str) -> Vec<(&'a str, &'a str)> {
        entry
            .split("\n[")
            .find(|part| {
                part.trim_start_matches('[')
                    .starts_with(&format!("{name}]"))
            })
            .unwrap_or_else(|| panic!("no group {name}"))
            .lines()
            .filter_map(|line| line.split_once('='))
            .collect()
    }

    #[test]
    fn the_menu_entry_launches_gesit() {
        let entry = menu_entry(Path::new(EXE), Path::new(ICON_FILE));
        assert!(entry.starts_with("[Desktop Entry]\n"));
        let main = group(&entry, "Desktop Entry");
        assert!(main.contains(&("Exec", "\"/home/u/.local/bin/gesit\" launch")));
        assert!(main.contains(&("Icon", ICON_FILE)));
        assert!(main.contains(&("Terminal", "false")));
        assert!(main.contains(&("Type", "Application")));
    }

    #[test]
    fn every_menu_action_is_defined_and_runs_a_real_command() {
        let entry = menu_entry(Path::new(EXE), Path::new(ICON_FILE));
        let main = group(&entry, "Desktop Entry");
        let actions = main.iter().find(|(key, _)| *key == "Actions").unwrap().1;
        let names: Vec<&str> = actions.split(';').filter(|n| !n.is_empty()).collect();
        assert_eq!(names, ["listen", "stop", "quit"]);
        for name in names {
            let keys = group(&entry, &format!("Desktop Action {name}"));
            assert!(keys.iter().any(|(key, _)| *key == "Name"), "{name}");
            assert!(
                keys.contains(&("Exec", &*format!("\"{EXE}\" {name}"))),
                "{name}: {keys:?}"
            );
        }
    }

    #[test]
    fn no_line_of_an_entry_is_indented_or_empty_keyed() {
        // The line continuations in the templates must not leak spaces.
        for entry in [
            menu_entry(Path::new(EXE), Path::new(ICON_FILE)),
            autostart_entry(Path::new(EXE), Path::new(ICON_FILE)),
        ] {
            for line in entry.lines() {
                assert_eq!(line, line.trim(), "{line:?}");
                assert!(line.is_empty() || line.starts_with('[') || line.contains('='));
            }
        }
    }

    #[test]
    fn autostart_launches_the_installed_binary_without_its_window() {
        let entry = autostart_entry(Path::new(EXE), Path::new(ICON_FILE));
        assert!(entry.contains("Exec=\"/home/u/.local/bin/gesit\" launch --background\n"));
        assert!(entry.starts_with("[Desktop Entry]\n"));
        assert!(entry_enabled(&entry));
    }

    #[test]
    fn an_autostart_entry_the_desktop_turned_off_counts_as_off() {
        let entry = autostart_entry(Path::new(EXE), Path::new(ICON_FILE));
        assert!(!entry_enabled(&format!("{entry}Hidden=true\n")));
        assert!(!entry_enabled(&entry.replace(
            "X-GNOME-Autostart-enabled=true",
            "X-GNOME-Autostart-enabled = false"
        )));
        assert!(entry_enabled("[Desktop Entry]\nHidden=false\n"));
    }

    #[test]
    fn the_window_is_tied_to_the_menu_entry() {
        let entry = menu_entry(Path::new(EXE), Path::new(ICON_FILE));
        let main = group(&entry, "Desktop Entry");
        // The settings window's application ID; see `gui::run`.
        assert!(main.contains(&("StartupWMClass", "gesit")));
    }

    #[test]
    fn odd_characters_in_the_program_path_are_escaped() {
        assert_eq!(
            exec_arg(Path::new("/opt/my apps/100%/ge$it")),
            "\"/opt/my apps/100%%/ge\\$it\""
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_icon_is_an_svg() {
        assert!(ICON.trim_start().starts_with("<svg"));
        assert!(ICON.trim_end().ends_with("</svg>"));
    }

    #[cfg(unix)]
    #[test]
    fn which_finds_programs_and_rejects_missing_ones() {
        assert!(which("sh").is_some());
        assert!(which("definitely-not-a-real-program-xyz").is_none());
        assert!(which("/bin/sh").is_some());
    }

    #[test]
    fn a_mac_application_names_its_program_and_why_it_listens() {
        let info = mac_info("0.1.0");
        assert!(info.starts_with("<?xml"));
        assert!(info.contains("<key>CFBundleExecutable</key><string>gesit</string>"));
        assert!(
            info.contains("<key>CFBundleIdentifier</key><string>io.github.azvyae.gesit</string>")
        );
        assert!(info.contains("<key>CFBundleShortVersionString</key><string>0.1.0</string>"));
        // Without this macOS ends a program that opens the microphone.
        assert!(info.contains("NSMicrophoneUsageDescription"));
        // macOS ends a program that asks to recognise speech without it.
        let key = "NSSpeechRecognitionUsageDescription";
        assert!(info.contains(key));
        assert!(include_str!("../packaging/Info.plist").contains(key));
    }

    #[test]
    fn a_mac_starts_gesit_in_the_background_at_login() {
        let program = Path::new("/Users/a&b/Applications/Gesit.app/Contents/MacOS/gesit");
        let agent = mac_launch_agent(program);
        assert!(agent.contains(
            "<string>/Users/a&amp;b/Applications/Gesit.app/Contents/MacOS/gesit</string>"
        ));
        assert!(agent.contains("<string>launch</string>\n        <string>--background</string>"));
        assert!(agent.contains("<key>RunAtLoad</key><true/>"));
        assert!(agent.contains("<key>Label</key><string>io.github.azvyae.gesit</string>"));
    }

    #[test]
    fn windows_opens_gesit_without_a_console_window() {
        let exe = Path::new(r"C:\Users\u\Program Files\gesit.exe");
        let (target, arguments) = windows_launch(exe, false);
        assert_eq!(target, "conhost.exe");
        assert_eq!(
            arguments,
            r#"--headless "C:\Users\u\Program Files\gesit.exe" launch"#
        );
        let (_, at_login) = windows_launch(exe, true);
        assert!(at_login.ends_with("launch --background"));
        // The shortcut's target is data to the script, not part of it.
        for name in ["GESIT_LINK", "GESIT_TARGET", "GESIT_ARGUMENTS", "GESIT_EXE"] {
            assert!(WINDOWS_SHORTCUT.contains(&format!("$env:{name}")), "{name}");
        }
    }

    #[test]
    fn a_program_is_found_by_name_or_by_path() {
        let dir = std::env::temp_dir().join(format!("gesit-which-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let name = format!("tool{}", std::env::consts::EXE_SUFFIX);
        std::fs::write(dir.join(&name), b"x").unwrap();
        let by_path = dir.join("tool").to_string_lossy().into_owned();
        if cfg!(windows) {
            assert_eq!(which(&by_path), Some(dir.join(&name)));
        }
        assert_eq!(
            which(&dir.join(&name).to_string_lossy()),
            Some(dir.join(&name))
        );
        assert_eq!(which(&dir.join("missing").to_string_lossy()), None);
        assert_eq!(which("gesit-no-such-program-anywhere"), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
