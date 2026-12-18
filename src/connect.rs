//! Connecting Gesit to what the user has: how `gesit mcp` is registered in an
//! AI app (printed by `gesit setup --mcp`; done by the Connect page's button,
//! with the app's own command), and the browser companion (its files are laid
//! out, and the browser told which program to start for it), from the
//! Connect page or `gesit setup --browser`; which browsers are here, and
//! the companion's files renewed when the daemon starts after an update.
//! Nothing is put into a browser: the user loads the companion there.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::json;

use crate::config;

/// What the browsers know the program by.
const HOST: &str = "io.github.azvyae.gesit";
/// The companion's id in Chrome and its relatives. It follows from the key in
/// its manifest; a test checks that the two agree.
pub const CHROME_ID: &str = "hlgjamhgfhpnmlapapehplgamajlicag";
/// Its id in Firefox, as its manifest gives it.
pub const GECKO_ID: &str = "companion@gesit.azvya.dev";

// --- AI apps ---------------------------------------------------------------

/// How one AI app is told about Gesit.
#[derive(Debug, Clone, PartialEq)]
pub struct App {
    /// What the user types after `gesit setup --mcp`.
    pub key: &'static str,
    pub name: &'static str,
    /// What to do, in one line.
    pub about: &'static str,
    /// What to copy.
    pub copy: String,
    /// The app's own command that registers Gesit, the program first, as
    /// its documentation gives it. None: it is set up inside the app.
    pub register: Option<Vec<String>>,
    /// How to tell whether Gesit is registered there.
    pub check: Option<Check>,
}

/// How an app says whether Gesit is registered in it, without a session.
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// This command of the app succeeds only when it is.
    Succeeds(Vec<String>),
    /// This command of the app lists its servers, one a line.
    Lists(Vec<String>),
    /// This settings file, in the home folder, has the servers under these
    /// keys, as the app documents it.
    Settings(&'static str, &'static [&'static str]),
}

/// Whether Gesit is registered in an app.
#[derive(Debug, Clone, PartialEq)]
pub enum Registered {
    /// The app's program is not on this computer.
    Missing,
    No,
    Yes,
    /// The app could not say: what it said.
    Unknown(String),
}

/// The name Gesit is registered by in every app.
pub const SERVER: &str = "gesit";

/// Whether a list of servers, as an app prints it, has `name` on a line of
/// its own: as the first word, after any mark such as a tick or a dot.
pub fn listed(printed: &str, name: &str) -> bool {
    printed.lines().any(|line| {
        line.split_whitespace()
            .map(|word| word.trim_matches(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')))
            .find(|word| !word.is_empty())
            == Some(name)
    })
}

/// Whether a settings file in JSON has `name` under `keys`. None when the
/// file is no JSON.
pub fn in_settings(text: &str, keys: &[&str], name: &str) -> Option<bool> {
    // Comments, which these files may have, are left out first.
    let plain: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let settings: serde_json::Value = serde_json::from_str(&plain).ok()?;
    let servers = keys
        .iter()
        .try_fold(&settings, |value, key| value.get(*key));
    Some(servers.is_some_and(|servers| servers.get(name).is_some()))
}

/// Where an app's command runs: a folder of Gesit's own, which no app takes
/// for a project.
fn neutral_folder() -> PathBuf {
    let folder = config::state_dir();
    let _ = std::fs::create_dir_all(&folder);
    folder
}

/// Runs one of an app's own commands, as a program with its arguments.
async fn run_app(argv: &[String]) -> Result<std::process::Output> {
    let (program, args) = argv.split_first().context("no command")?;
    let mut command = crate::os::program(program);
    command
        .args(args)
        .current_dir(neutral_folder())
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true);
    match tokio::time::timeout(APP_PATIENCE, command.output()).await {
        Ok(output) => Ok(output.with_context(|| format!("{program} could not be started"))?),
        Err(_) => bail!("{program} did not answer in {} s", APP_PATIENCE.as_secs()),
    }
}

/// How long an app's command may take: some check that their servers start.
const APP_PATIENCE: std::time::Duration = std::time::Duration::from_secs(30);

/// Whether Gesit is registered in an app, as the app says.
pub async fn registered(app: &App) -> Registered {
    let Some(program) = app.register.as_ref().and_then(|argv| argv.first()) else {
        return Registered::Unknown(String::new());
    };
    if crate::setup::find_program(program).is_none() {
        return Registered::Missing;
    }
    let told = |output: Result<std::process::Output>| match output {
        Ok(output) => Ok(output),
        Err(e) => Err(Registered::Unknown(format!("{e:#}"))),
    };
    match &app.check {
        None => Registered::Unknown(String::new()),
        Some(Check::Succeeds(argv)) => match told(run_app(argv).await) {
            Ok(output) if output.status.success() => Registered::Yes,
            Ok(_) => Registered::No,
            Err(unknown) => unknown,
        },
        Some(Check::Lists(argv)) => match told(run_app(argv).await) {
            Ok(output) if output.status.success() => {
                let printed = String::from_utf8_lossy(&output.stdout);
                if listed(&printed, SERVER) {
                    Registered::Yes
                } else {
                    Registered::No
                }
            }
            Ok(output) => Registered::Unknown(last_line(&output.stderr)),
            Err(unknown) => unknown,
        },
        Some(Check::Settings(file, keys)) => {
            match std::fs::read_to_string(config::home().join(file)) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Registered::No,
                Err(e) => Registered::Unknown(e.to_string()),
                Ok(text) => match in_settings(&text, keys, SERVER) {
                    Some(true) => Registered::Yes,
                    Some(false) => Registered::No,
                    None => Registered::Unknown(format!("~/{file} could not be read")),
                },
            }
        }
    }
}

fn last_line(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let line = text.lines().rev().find(|line| !line.trim().is_empty());
    crate::actions::shorten(line.unwrap_or_default().trim(), 200)
}

/// Registers Gesit in an app with the app's own command.
pub async fn register(app: &App) -> Result<()> {
    let Some(argv) = &app.register else {
        bail!("{} is set up inside it", app.name);
    };
    let output = run_app(argv).await?;
    if !output.status.success() {
        let said = [last_line(&output.stderr), last_line(&output.stdout)]
            .into_iter()
            .find(|said| !said.is_empty())
            .unwrap_or_else(|| "it gave no reason".into());
        bail!("{} said: {said}", app.name);
    }
    Ok(())
}

/// A program as one word of a command line.
fn word(program: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "/\\:._-+".contains(c);
    if program.chars().all(plain) {
        program.to_string()
    } else {
        format!("\"{program}\"")
    }
}

/// The apps whose way is known, each from its own documentation or `--help`
/// as of December 2026, and what works in most others.
pub fn apps(program: &str) -> Vec<App> {
    let run = word(program);
    let block = serde_json::to_string_pretty(&json!({
        "mcpServers": {"gesit": {"command": program, "args": ["mcp"]}}
    }))
    .unwrap_or_default();
    let app = |key, name, about, copy: String| App {
        key,
        name,
        about,
        copy,
        register: None,
        check: None,
    };
    // The app's own command, as a program and its arguments: what is
    // copied is the same, written as one line.
    let own = |key, name, about, argv: &[&str], check: Check| {
        let argv: Vec<String> = argv
            .iter()
            .map(|word| match *word {
                "GESIT" => program.to_string(),
                word => word.to_string(),
            })
            .collect();
        let copy = argv
            .iter()
            .map(|word| match word.as_str() {
                word if word == program => run.clone(),
                word => word.to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ");
        App {
            key,
            name,
            about,
            copy,
            register: Some(argv),
            check: Some(check),
        }
    };
    let words = |line: &str| line.split(' ').map(str::to_string).collect::<Vec<_>>();
    vec![
        // code.claude.com/docs/en/mcp; `claude mcp get` fails for a name it
        // does not have.
        own(
            "claude",
            "Claude Code",
            "Run this once, for all your projects:",
            &[
                "claude", "mcp", "add", "--scope", "user", SERVER, "--", "GESIT", "mcp",
            ],
            Check::Succeeds(words("claude mcp get gesit")),
        ),
        // learn.chatgpt.com/docs/extend/mcp
        own(
            "codex",
            "Codex",
            "Run this once. Codex gives a tool 60 seconds; set tool_timeout_sec for it in ~/.codex/config.toml if you want longer to answer a question:",
            &["codex", "mcp", "add", SERVER, "--", "GESIT", "mcp"],
            Check::Lists(words("codex mcp list")),
        ),
        // opencode.ai/docs/mcp-servers
        own(
            "opencode",
            "OpenCode",
            "Run this once, for all your projects:",
            &[
                "opencode", "mcp", "add", SERVER, "--global", "--", "GESIT", "mcp",
            ],
            Check::Lists(words("opencode mcp list")),
        ),
        // `agy mcp add --help`: flags before the name.
        own(
            "antigravity",
            "Antigravity CLI",
            "Run this once:",
            &["agy", "mcp", "add", SERVER, "GESIT", "mcp"],
            Check::Lists(words("agy mcp list")),
        ),
        // T3 Code documents no command and no file for its servers.
        app(
            "t3code",
            "T3 Code",
            "T3 Code is set up inside it: add a server named gesit in Settings, Tools, with this command. Every agent in T3 Code gets it when its next session starts:",
            format!("{run} mcp"),
        ),
        // ampcode.com/docs/customize/mcp: no list command for local servers
        // is documented, the settings file is.
        own(
            "amp",
            "Amp",
            "Run this once:",
            &["amp", "mcp", "add", SERVER, "--", "GESIT", "mcp"],
            Check::Settings(".config/amp/settings.json", &["amp.mcpServers"]),
        ),
        app(
            "herdr",
            "herdr",
            "herdr runs other agents and its documentation names no list of servers of its own: register Gesit in the agent you run in it. For one that is not named here, this is what most of them read:",
            block.clone(),
        ),
        app(
            "other",
            "Any other app",
            "Put this into its list of MCP servers. Most apps read this form; its documentation says where:",
            block,
        ),
    ]
}

/// The program as another one has to call it.
fn program() -> Result<String> {
    let program = crate::os::own_program().context("could not tell where Gesit is")?;
    Ok(program.to_string_lossy().into_owned())
}

/// For the settings window, where a Gesit that cannot be found is called by
/// its name.
pub fn known_apps() -> Vec<App> {
    apps(&program().unwrap_or_else(|_| "gesit".into()))
}

/// What `gesit setup --mcp [name]` prints.
pub fn mcp_steps(wanted: Option<&str>) -> Result<String> {
    steps_of(&known_apps(), wanted)
}

fn steps_of(apps: &[App], wanted: Option<&str>) -> Result<String> {
    let squeezed = |text: &str| {
        text.to_lowercase()
            .replace(|c: char| !c.is_alphanumeric(), "")
    };
    let mut text = String::new();
    let chosen: Vec<&App> = match wanted.map(squeezed) {
        None => apps.iter().collect(),
        Some(wanted) => {
            let found = apps
                .iter()
                .find(|app| [app.key, app.name].iter().any(|n| squeezed(n) == wanted));
            match found {
                Some(app) => vec![app],
                None => {
                    text.push_str(&format!(
                        "Gesit does not know how {} is told about a server. Known are: {}.\n\n",
                        wanted,
                        apps.iter()
                            .map(|app| app.key)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                    apps.last().into_iter().collect()
                }
            }
        }
    };
    for app in chosen {
        text.push_str(&format!("{}\n  {}\n\n", app.name, app.about));
        for line in app.copy.lines() {
            text.push_str(&format!("    {line}\n"));
        }
        text.push('\n');
    }
    text.push_str(
        "Nothing was changed: this only says how. Gesit has to be open when the app uses it.\nGesit always asks you before something risky such an app wants done, whatever your settings say.",
    );
    Ok(text)
}

// --- The browser companion -------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Browser {
    Chrome,
    Chromium,
    Edge,
    Brave,
    Firefox,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum System {
    Linux,
    Mac,
    Windows,
}

impl System {
    fn here() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Linux
        }
    }
}

impl Browser {
    const ALL: [(&'static str, Browser); 5] = [
        ("chrome", Browser::Chrome),
        ("chromium", Browser::Chromium),
        ("edge", Browser::Edge),
        ("brave", Browser::Brave),
        ("firefox", Browser::Firefox),
    ];

    pub fn named(name: &str) -> Result<Self> {
        let found = Self::ALL
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name));
        match found {
            Some((_, browser)) => Ok(*browser),
            None => bail!("setup --browser takes chrome, chromium, edge, brave or firefox"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Browser::Chrome => "Chrome",
            Browser::Chromium => "Chromium",
            Browser::Edge => "Edge",
            Browser::Brave => "Brave",
            Browser::Firefox => "Firefox",
        }
    }

    /// The folder this browser looks in for programs an extension may start.
    /// On Windows any folder does: the registry says where the file is.
    fn hosts(self, system: System, home: &Path, config: &Path, data: &Path) -> PathBuf {
        match system {
            System::Linux => match self {
                Browser::Chrome => config.join("google-chrome/NativeMessagingHosts"),
                Browser::Chromium => config.join("chromium/NativeMessagingHosts"),
                Browser::Edge => config.join("microsoft-edge/NativeMessagingHosts"),
                Browser::Brave => config.join("BraveSoftware/Brave-Browser/NativeMessagingHosts"),
                Browser::Firefox => home.join(".mozilla/native-messaging-hosts"),
            },
            System::Mac => {
                let support = home.join("Library/Application Support");
                support.join(match self {
                    Browser::Chrome => "Google/Chrome/NativeMessagingHosts",
                    Browser::Chromium => "Chromium/NativeMessagingHosts",
                    Browser::Edge => "Microsoft Edge/NativeMessagingHosts",
                    Browser::Brave => "BraveSoftware/Brave-Browser/NativeMessagingHosts",
                    Browser::Firefox => "Mozilla/NativeMessagingHosts",
                })
            }
            System::Windows => data.join("companion/hosts").join(self.flavour()),
        }
    }

    /// The registry key on Windows. Brave reads Chrome's.
    fn key(self) -> String {
        let maker = match self {
            Browser::Chrome | Browser::Brave => r"Google\Chrome",
            Browser::Chromium => "Chromium",
            Browser::Edge => r"Microsoft\Edge",
            Browser::Firefox => "Mozilla",
        };
        format!(r"HKCU\Software\{maker}\NativeMessagingHosts\{HOST}")
    }

    /// Which of the companion's two forms this browser takes.
    fn flavour(self) -> &'static str {
        match self {
            Browser::Firefox => "firefox",
            _ => "chrome",
        }
    }
}

/// What the browser reads about the program: where it is, and who may have it
/// started.
fn host_manifest(browser: Browser, program: &str) -> String {
    let mut manifest = json!({
        "name": HOST,
        "description": "Connects the browser companion to Gesit",
        "path": program,
        "type": "stdio",
    });
    if browser == Browser::Firefox {
        manifest["allowed_extensions"] = json!([GECKO_ID]);
    } else {
        manifest["allowed_origins"] = json!([format!("chrome-extension://{CHROME_ID}/")]);
    }
    format!("{manifest:#}\n")
}

const CHROME_MANIFEST: &[u8] = include_bytes!("../companion/browser/manifest.json");
const FIREFOX_MANIFEST: &[u8] = include_bytes!("../companion/browser/manifest.firefox.json");

/// The companion's files beside its manifest. They are in the program, so
/// that the two are always of the same version.
const FILES: &[(&str, &[u8])] = &[
    (
        "background.js",
        include_bytes!("../companion/browser/background.js"),
    ),
    ("page.js", include_bytes!("../companion/browser/page.js")),
    ("rules.js", include_bytes!("../companion/browser/rules.js")),
    (
        "popup.html",
        include_bytes!("../companion/browser/popup.html"),
    ),
    ("popup.js", include_bytes!("../companion/browser/popup.js")),
    (
        "icons/16.png",
        include_bytes!("../companion/browser/icons/16.png"),
    ),
    (
        "icons/32.png",
        include_bytes!("../companion/browser/icons/32.png"),
    ),
    (
        "icons/48.png",
        include_bytes!("../companion/browser/icons/48.png"),
    ),
    (
        "icons/128.png",
        include_bytes!("../companion/browser/icons/128.png"),
    ),
];

/// Writes the companion as this browser loads it, into `data`.
fn lay_out(browser: Browser, data: &Path) -> Result<PathBuf> {
    let dir = data.join("companion").join(browser.flavour());
    let manifest = match browser {
        Browser::Firefox => FIREFOX_MANIFEST,
        _ => CHROME_MANIFEST,
    };
    for (name, content) in FILES.iter().chain([&("manifest.json", manifest)]) {
        write(&dir.join(name), content)?;
    }
    Ok(dir)
}

fn write(path: &Path, content: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("could not create {}", dir.display()))?;
    }
    std::fs::write(path, content).with_context(|| format!("could not write {}", path.display()))
}

/// Where things go: other folders in tests.
struct Places {
    system: System,
    home: PathBuf,
    config: PathBuf,
    data: PathBuf,
    /// Where applications are installed: `/Applications` on macOS, the
    /// program folders on Windows; nothing on Linux, where PATH says.
    apps: Vec<PathBuf>,
    program: String,
}

impl Places {
    /// This computer's.
    fn here() -> Result<Self> {
        let system = System::here();
        let home = config::home();
        let apps = match system {
            System::Linux => Vec::new(),
            System::Mac => vec![PathBuf::from("/Applications"), home.join("Applications")],
            System::Windows => ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
                .iter()
                .filter_map(std::env::var_os)
                .map(PathBuf::from)
                .collect(),
        };
        Ok(Self {
            system,
            home,
            config: config::config_home(),
            data: config::data_dir(),
            apps,
            program: program()?,
        })
    }

    /// The file that tells this browser where Gesit is.
    fn host_file(&self, browser: Browser) -> PathBuf {
        browser
            .hosts(self.system, &self.home, &self.config, &self.data)
            .join(format!("{HOST}.json"))
    }

    /// The folder the companion is loaded from.
    fn folder(&self, browser: Browser) -> PathBuf {
        self.data.join("companion").join(browser.flavour())
    }
}

/// What the browsers' native messaging asks for on Windows: a value in the
/// registry that names the manifest.
#[derive(Debug, Clone, PartialEq)]
pub struct Registry {
    pub key: String,
    pub value: String,
}

/// What setting a browser up wrote.
#[derive(Debug, Clone, PartialEq)]
struct SetUp {
    folder: PathBuf,
    manifest: PathBuf,
    registry: Option<Registry>,
}

fn set_up_in(browser: Browser, places: &Places) -> Result<SetUp> {
    let folder = lay_out(browser, &places.data)?;
    let manifest = places.host_file(browser);
    write(
        &manifest,
        host_manifest(browser, &places.program).as_bytes(),
    )?;
    let registry = (places.system == System::Windows).then(|| Registry {
        key: browser.key(),
        value: manifest.display().to_string(),
    });
    Ok(SetUp {
        folder,
        manifest,
        registry,
    })
}

/// Writes the registry value with `reg`, the path and the key as its
/// arguments. Under HKCU: no administrator is needed.
fn write_registry(registry: &Registry) -> Result<()> {
    use crate::os::Quiet as _;
    let done = std::process::Command::new("reg")
        .args([
            "add",
            &registry.key,
            "/ve",
            "/t",
            "REG_SZ",
            "/d",
            &registry.value,
            "/f",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .quiet()
        .status()
        .context("could not run reg")?;
    if !done.success() {
        bail!("reg could not write {}", registry.key);
    }
    Ok(())
}

/// What `gesit setup --browser` says after it set a browser up.
/// `registry` is what became of writing the registry value, on Windows.
fn steps(browser: Browser, done: &SetUp, registry: Option<&Result<()>>) -> String {
    let (name, dir, shown) = (
        browser.name(),
        done.folder.display(),
        done.manifest.display(),
    );
    let mut text = format!("{name} may now start Gesit for the companion: {shown}\n");
    match (&done.registry, registry) {
        (Some(_), Some(Ok(()))) => {
            text.push_str("Windows looks that up in the registry, and Gesit wrote it there.\n");
        }
        (Some(value), _) => text.push_str(&format!(
            "\nWindows looks that up in the registry, and Gesit could not write it there. Run this once yourself:\n\n  reg add \"{}\" /ve /t REG_SZ /d \"{}\" /f\n",
            value.key, value.value
        )),
        (None, _) => {}
    }
    text.push_str(&match browser {
        Browser::Firefox => format!(
            "\nLoad the companion:\n\
             1. Open {}\n\
             2. Press \"Load Temporary Add-on\" and pick {dir}/manifest.json\n\
             3. Open the companion from the toolbar and allow it to use pages.\n\n\
             Firefox keeps an add-on that is loaded this way until it is closed.",
            browser.extensions_page()
        ),
        _ => format!(
            "\nLoad the companion:\n\
             1. Open {} and turn on \"Developer mode\"\n\
             2. Press \"Load unpacked\" and pick {dir}",
            browser.extensions_page()
        ),
    });
    text.push_str(
        "\n\nIts popup says whether it is connected. The Connect page of Gesit's settings does the same and shows when it worked. After an update Gesit puts the new files there by itself; the browser takes them when it starts again.",
    );
    text
}

/// What `gesit setup --browser` does and then says.
pub fn set_up_browser(browser: Browser) -> Result<String> {
    let done = set_up_in(browser, &Places::here()?)?;
    let written = done.registry.as_ref().map(write_registry);
    Ok(steps(browser, &done, written.as_ref()))
}

/// What the Connect button does: the same as `gesit setup --browser`, and
/// on Windows the registry value as well. The folder to load is returned.
pub fn connect(browser: Browser) -> Result<PathBuf> {
    let done = set_up_in(browser, &Places::here()?)?;
    if let Some(registry) = &done.registry {
        write_registry(registry)?;
    }
    Ok(done.folder)
}

// --- Which browsers are here -----------------------------------------------

/// What tells that a browser is on this computer.
#[derive(Debug, Clone, PartialEq)]
enum Sign {
    /// A program of this name on PATH.
    Program(&'static str),
    /// A folder of the browser's own, such as its settings: it is here,
    /// though this does not say how to start it.
    Folder(PathBuf),
    /// The application itself: a bundle on macOS, a program on Windows.
    App(PathBuf),
    /// Where Windows keeps the path of a program, under App Paths.
    Registry(String),
}

impl Browser {
    /// Every browser Gesit can connect, in the order they are shown.
    pub const EVERY: [Browser; 5] = [
        Browser::Chrome,
        Browser::Edge,
        Browser::Brave,
        Browser::Chromium,
        Browser::Firefox,
    ];

    /// The address of the page where an extension is loaded by hand.
    pub fn extensions_page(self) -> &'static str {
        match self {
            Browser::Chrome | Browser::Chromium => "chrome://extensions",
            Browser::Edge => "edge://extensions",
            Browser::Brave => "brave://extensions",
            Browser::Firefox => "about:debugging#/runtime/this-firefox",
        }
    }

    /// Whether the browser opens that page when another program asks.
    /// Chrome does not: tried with a throwaway profile, it opened a new tab
    /// instead of chrome://extensions or chrome://version. Its relatives are
    /// taken to do the same.
    pub fn opens_its_page(self) -> bool {
        self == Browser::Firefox
    }

    /// The application's name on macOS, and that of its program inside.
    fn mac_app(self) -> (&'static str, &'static str) {
        match self {
            Browser::Chrome => ("Google Chrome.app", "Google Chrome"),
            Browser::Chromium => ("Chromium.app", "Chromium"),
            Browser::Edge => ("Microsoft Edge.app", "Microsoft Edge"),
            Browser::Brave => ("Brave Browser.app", "Brave Browser"),
            Browser::Firefox => ("Firefox.app", "firefox"),
        }
    }

    /// Its program on Windows, and where in a program folder it is.
    fn windows_app(self) -> (&'static str, &'static str) {
        match self {
            Browser::Chrome => ("chrome.exe", r"Google\Chrome\Application"),
            Browser::Chromium => ("chrome.exe", r"Chromium\Application"),
            Browser::Edge => ("msedge.exe", r"Microsoft\Edge\Application"),
            Browser::Brave => ("brave.exe", r"BraveSoftware\Brave-Browser\Application"),
            Browser::Firefox => ("firefox.exe", "Mozilla Firefox"),
        }
    }

    /// The signs of this browser on a system, the ones that say how to
    /// start it first.
    fn signs(self, places: &Places) -> Vec<Sign> {
        let mut signs = Vec::new();
        match places.system {
            System::Linux => {
                let (programs, folder): (&[&'static str], PathBuf) = match self {
                    Browser::Chrome => (
                        &["google-chrome", "google-chrome-stable"],
                        places.config.join("google-chrome"),
                    ),
                    Browser::Chromium => (
                        &["chromium", "chromium-browser"],
                        places.config.join("chromium"),
                    ),
                    Browser::Edge => (
                        &["microsoft-edge", "microsoft-edge-stable"],
                        places.config.join("microsoft-edge"),
                    ),
                    Browser::Brave => (
                        &["brave-browser", "brave"],
                        places.config.join("BraveSoftware/Brave-Browser"),
                    ),
                    Browser::Firefox => (&["firefox"], places.home.join(".mozilla/firefox")),
                };
                signs.extend(programs.iter().map(|name| Sign::Program(name)));
                signs.push(Sign::Folder(folder));
            }
            System::Mac => {
                let (bundle, _) = self.mac_app();
                signs.extend(places.apps.iter().map(|root| Sign::App(root.join(bundle))));
            }
            System::Windows => {
                let (exe, inside) = self.windows_app();
                // Chromium's program has Chrome's name: App Paths cannot
                // tell the two apart.
                if self != Browser::Chromium {
                    for root in ["HKCU", "HKLM"] {
                        signs.push(Sign::Registry(format!(
                            r"{root}\Software\Microsoft\Windows\CurrentVersion\App Paths\{exe}"
                        )));
                    }
                }
                signs.extend(
                    places
                        .apps
                        .iter()
                        .map(|root| Sign::App(root.join(inside).join(exe))),
                );
            }
        }
        signs
    }
}

/// A browser that is on this computer, as the Connect page shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Here {
    pub browser: Browser,
    /// The program that starts it, where that is known.
    pub program: Option<PathBuf>,
    /// Gesit wrote its native messaging manifest.
    pub set_up: bool,
    /// The folder the companion is loaded from.
    pub folder: PathBuf,
}

/// Which browsers are here. `look` says where a sign was found, if it was.
fn find(places: &Places, look: &dyn Fn(&Sign) -> Option<PathBuf>) -> Vec<Here> {
    let mut found = Vec::new();
    for browser in Browser::EVERY {
        let (mut here, mut program) = (false, None);
        for sign in browser.signs(places) {
            let Some(at) = look(&sign) else { continue };
            here = true;
            if program.is_some() {
                continue;
            }
            program = match (&sign, places.system) {
                (Sign::Folder(_), _) => None,
                (Sign::App(_), System::Mac) => {
                    Some(at.join("Contents/MacOS").join(browser.mac_app().1))
                }
                _ => Some(at),
            };
        }
        if here {
            found.push(Here {
                browser,
                program,
                set_up: written_by_gesit(&places.host_file(browser)).is_some(),
                folder: places.folder(browser),
            });
        }
    }
    found
}

/// The default value of a key, in what `reg query <key> /ve` prints. The
/// name of that value is in the system's language; its type is not.
fn registry_default(printed: &str) -> Option<String> {
    printed.lines().find_map(|line| {
        let (_, value) = line
            .split_once("REG_SZ")
            .or_else(|| line.split_once("REG_EXPAND_SZ"))?;
        let value = value.trim().trim_matches('"');
        (!value.is_empty()).then(|| value.to_string())
    })
}

/// Where a sign is on this computer.
fn look_here(sign: &Sign) -> Option<PathBuf> {
    match sign {
        Sign::Program(name) => crate::setup::which(name),
        Sign::Folder(path) | Sign::App(path) => path.exists().then(|| path.clone()),
        Sign::Registry(key) => {
            use crate::os::Quiet as _;
            let out = std::process::Command::new("reg")
                .args(["query", key, "/ve"])
                .stdin(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .quiet()
                .output()
                .ok()?;
            registry_default(&String::from_utf8_lossy(&out.stdout)).map(PathBuf::from)
        }
    }
}

/// The browsers on this computer, for the Connect page.
pub fn browsers_here() -> Vec<Here> {
    match Places::here() {
        Ok(places) => find(&places, &look_here),
        Err(_) => Vec::new(),
    }
}

/// Starts the browser with its extensions page, where it takes that from
/// another program.
pub fn open_extensions(here: &Here) -> Result<()> {
    use crate::os::Quiet as _;
    let Some(program) = &here.program else {
        bail!(
            "Gesit could not tell how {} is started. Open it yourself and paste the address",
            here.browser.name()
        );
    };
    std::process::Command::new(program)
        .arg(here.browser.extensions_page())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .quiet()
        .spawn()
        .with_context(|| format!("could not start {}", here.browser.name()))?;
    Ok(())
}

/// How far a browser is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Link {
    Off,
    /// Set up here; the companion has not come yet.
    Waiting,
    Connected,
}

impl Link {
    pub fn words(self) -> &'static str {
        match self {
            Link::Off => "Not connected",
            Link::Waiting => "Waiting for the companion",
            Link::Connected => "Connected",
        }
    }
}

/// How far `browser` is. `connected` are the names the running Gesit gave,
/// which the companion takes from the browser.
pub fn link(browser: Browser, set_up: bool, connected: &[String]) -> Link {
    if connected.iter().any(|name| name == browser.name()) {
        Link::Connected
    } else if set_up {
        Link::Waiting
    } else {
        Link::Off
    }
}

// --- Fresh files after an update -------------------------------------------

/// A manifest at this place that Gesit wrote.
fn written_by_gesit(file: &Path) -> Option<serde_json::Value> {
    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    (manifest["name"] == HOST).then_some(manifest)
}

/// What is to be written again for a browser that was set up before.
#[derive(Debug, Default, PartialEq)]
struct Renew {
    files: bool,
    manifest: bool,
}

/// `host` is the manifest that was written, `laid` the companion's own
/// manifest in its folder, if it is there.
fn renew(host: &serde_json::Value, program: &str, laid: Option<&serde_json::Value>) -> Renew {
    let version = laid.and_then(|laid| laid["version"].as_str());
    Renew {
        files: version != Some(env!("CARGO_PKG_VERSION")),
        manifest: host["path"].as_str() != Some(program),
    }
}

fn refresh_in(places: &Places) -> Vec<String> {
    let mut said = Vec::new();
    for browser in Browser::EVERY {
        let Some(host) = written_by_gesit(&places.host_file(browser)) else {
            continue;
        };
        let laid = std::fs::read(places.folder(browser).join("manifest.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let wanted = renew(&host, &places.program, laid.as_ref());
        let mut done = Vec::new();
        if wanted.files {
            done.push(lay_out(browser, &places.data).map(drop));
        }
        if wanted.manifest {
            let text = host_manifest(browser, &places.program);
            done.push(write(&places.host_file(browser), text.as_bytes()));
        }
        if done.is_empty() {
            continue;
        }
        let name = browser.name();
        match done.into_iter().collect::<Result<Vec<()>>>() {
            Ok(_) => said.push(format!("the companion's files for {name} are renewed")),
            Err(e) => said.push(format!("could not renew the companion for {name}: {e:#}")),
        }
    }
    said
}

/// Run when the daemon starts: a browser that was set up before gets the
/// companion of this version, and is told where this program is. Says what
/// it did, for the log.
pub fn refresh() -> Vec<String> {
    match Places::here() {
        Ok(places) => refresh_in(&places),
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn every_app_is_told_to_start_this_gesit() {
        let apps = apps("/opt/gesit");
        for app in &apps {
            assert!(
                app.copy.contains("/opt/gesit") && app.copy.contains("mcp"),
                "{app:?}"
            );
        }
        assert_eq!(
            apps[0].copy,
            "claude mcp add --scope user gesit -- /opt/gesit mcp"
        );
        let block: Value = serde_json::from_str(&apps.last().unwrap().copy).unwrap();
        assert_eq!(block["mcpServers"]["gesit"]["args"][0], "mcp");
        // A path with spaces stays one word, and JSON escapes its own way.
        let odd = super::apps(r"C:\Program Files\gesit.exe");
        assert!(
            odd[1]
                .copy
                .ends_with(r#"-- "C:\Program Files\gesit.exe" mcp"#)
        );
        assert!(serde_json::from_str::<Value>(&odd.last().unwrap().copy).is_ok());
    }

    #[test]
    fn an_app_with_a_command_is_registered_by_it_as_a_program_and_its_arguments() {
        let apps = apps("/opt/my apps/gesit");
        let argv = |key: &str| {
            apps.iter()
                .find(|app| app.key == key)
                .unwrap()
                .register
                .clone()
        };
        let words = |line: &str| Some(line.split(' ').map(str::to_string).collect::<Vec<_>>());
        let gesit = "/opt/my apps/gesit".to_string();
        let with = |line: &str| {
            words(line).map(|argv| {
                argv.into_iter()
                    .map(|word| if word == "G" { gesit.clone() } else { word })
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(
            argv("claude"),
            with("claude mcp add --scope user gesit -- G mcp")
        );
        assert_eq!(argv("codex"), with("codex mcp add gesit -- G mcp"));
        assert_eq!(
            argv("opencode"),
            with("opencode mcp add gesit --global -- G mcp")
        );
        assert_eq!(argv("antigravity"), with("agy mcp add gesit G mcp"));
        assert_eq!(argv("amp"), with("amp mcp add gesit -- G mcp"));
        // Set up inside the app, or no app at all: the steps alone.
        for key in ["t3code", "herdr", "other"] {
            assert_eq!(argv(key), None, "{key}");
        }
        // The line to copy is the same command, the path one word.
        let claude = &apps[0];
        assert_eq!(
            claude.copy,
            r#"claude mcp add --scope user gesit -- "/opt/my apps/gesit" mcp"#
        );
        for app in apps.iter().filter(|app| app.register.is_some()) {
            assert!(app.check.is_some(), "{}", app.key);
            // Nothing that skips the app's own questions.
            let argv = app.register.as_ref().unwrap();
            assert!(!argv.iter().any(|word| word.contains("skip")
                || word.contains("yes")
                || word.contains("dangerous")));
        }
    }

    #[test]
    fn a_list_of_servers_says_whether_gesit_is_in_it() {
        let agy = "NAME   TYPE   STATUS   COMMAND/URL\ngesit  stdio  enabled  /usr/bin/gesit mcp\n";
        assert!(listed(agy, "gesit"));
        assert!(listed("\u{2713} gesit connected\n\u{25cf} other", "gesit"));
        assert!(listed(
            "  gesit: /usr/bin/gesit mcp - \u{2713} Connected",
            "gesit"
        ));
        assert!(!listed("No MCP servers configured.", "gesit"));
        assert!(!listed(
            "gesit-old  stdio  enabled  x\nmine  stdio  enabled  gesit mcp",
            "gesit"
        ));
        assert!(!listed("", "gesit"));
    }

    #[test]
    fn a_settings_file_says_whether_gesit_is_in_it() {
        let keys = &["amp.mcpServers"];
        let with = r#"{
  // mine
  "amp.mcpServers": {"gesit": {"command": "/usr/bin/gesit", "args": ["mcp"]}},
  "amp.notifications.enabled": true
}"#;
        assert_eq!(in_settings(with, keys, "gesit"), Some(true));
        assert_eq!(
            in_settings(r#"{"amp.mcpServers": {"other": {}}}"#, keys, "gesit"),
            Some(false)
        );
        assert_eq!(in_settings("{}", keys, "gesit"), Some(false));
        assert_eq!(in_settings("not json", keys, "gesit"), None);
    }

    #[test]
    fn one_app_or_all_of_them_are_explained() {
        let apps = apps("gesit");
        let all = steps_of(&apps, None).unwrap();
        for app in &apps {
            assert!(all.contains(app.name));
        }
        let one = steps_of(&apps, Some("T3 Code")).unwrap();
        assert!(one.contains("Settings, Tools") && !one.contains("Codex\n"));
        let unknown = steps_of(&apps, Some("somebody")).unwrap();
        assert!(unknown.contains("does not know") && unknown.contains("mcpServers"));
    }

    fn manifest(bytes: &[u8]) -> Value {
        serde_json::from_slice(bytes).unwrap()
    }

    #[test]
    fn the_companion_has_the_ids_its_host_lets_in() {
        use base64::Engine as _;
        let chrome = manifest(CHROME_MANIFEST);
        let key = base64::engine::general_purpose::STANDARD
            .decode(chrome["key"].as_str().unwrap())
            .unwrap();
        let hash = ring::digest::digest(&ring::digest::SHA256, &key);
        let id: String = hash.as_ref()[..16]
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 15])
            .map(|half| char::from(b'a' + half))
            .collect();
        assert_eq!(id, CHROME_ID);
        let firefox = manifest(FIREFOX_MANIFEST);
        assert_eq!(
            firefox["browser_specific_settings"]["gecko"]["id"],
            GECKO_ID
        );
        for manifest in [chrome, firefox] {
            assert_eq!(manifest["manifest_version"], 3);
            assert_eq!(manifest["version"], env!("CARGO_PKG_VERSION"));
            assert!(manifest.get("side_panel").is_none());
        }
        assert!(
            std::str::from_utf8(FILES[0].1)
                .unwrap()
                .contains(&format!("\"{HOST}\""))
        );
    }

    impl Places {
        fn clone_for(&self, system: System) -> Places {
            Places {
                system,
                home: self.home.clone(),
                config: self.config.clone(),
                data: self.data.clone(),
                apps: self.apps.clone(),
                program: self.program.clone(),
            }
        }
    }

    fn places(name: &str, system: System) -> Places {
        let root =
            std::env::temp_dir().join(format!("gesit-connect-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        Places {
            system,
            config: root.join("config"),
            data: root.join("data"),
            home: root,
            apps: Vec::new(),
            program: "/opt/gesit".into(),
        }
    }

    #[test]
    fn a_browser_is_told_where_gesit_is() {
        for (system, browser, file) in [
            (
                System::Linux,
                Browser::Chrome,
                "config/google-chrome/NativeMessagingHosts",
            ),
            (
                System::Linux,
                Browser::Firefox,
                ".mozilla/native-messaging-hosts",
            ),
            (
                System::Mac,
                Browser::Brave,
                "Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts",
            ),
            (
                System::Windows,
                Browser::Edge,
                "data/companion/hosts/chrome",
            ),
        ] {
            let places = places(&format!("{system:?}"), system);
            let done = set_up_in(browser, &places).unwrap();
            let said = steps(browser, &done, None);
            let file = places.home.join(file).join(format!("{HOST}.json"));
            let host = manifest(&std::fs::read(&file).unwrap());
            assert_eq!(
                (&host["name"], &host["path"]),
                (&json!(HOST), &json!("/opt/gesit"))
            );
            let firefox = browser == Browser::Firefox;
            assert_eq!(host.get("allowed_extensions").is_some(), firefox);
            assert_eq!(host.get("allowed_origins").is_some(), !firefox);
            let dir = places.data.join("companion").join(browser.flavour());
            let loaded = manifest(&std::fs::read(dir.join("manifest.json")).unwrap());
            assert_eq!(loaded.get("key").is_some(), !firefox);
            assert!(dir.join("icons/16.png").is_file() && dir.join("page.js").is_file());
            assert_eq!(said.contains("reg add"), system == System::Windows);
            assert_eq!(done.registry.is_some(), system == System::Windows);
            assert!(said.contains(&dir.display().to_string()), "{said}");
            assert!(!said.contains("Run this again"), "{said}");
            if let Some(registry) = &done.registry {
                assert!(registry.key.starts_with(r"HKCU\Software\"));
                // Compared as paths: Windows writes both kinds of separator.
                assert_eq!(Path::new(&registry.value), file.as_path());
                let written = steps(browser, &done, Some(&Ok(())));
                assert!(!written.contains("reg add") && written.contains("Gesit wrote it"));
            }
            std::fs::remove_dir_all(&places.home).unwrap();
        }
    }

    #[test]
    fn the_folder_holds_what_the_program_carries() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("companion/browser");
        let mut found: Vec<String> = Vec::new();
        for dir in ["", "icons"] {
            for entry in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let kept = ["js", "html", "png"]
                    .iter()
                    .any(|e| name.ends_with(&format!(".{e}")))
                    && !name.ends_with(".test.js");
                if kept {
                    found.push(if dir.is_empty() {
                        name
                    } else {
                        format!("{dir}/{name}")
                    });
                }
            }
        }
        found.sort();
        let mut carried: Vec<String> = FILES.iter().map(|(name, _)| name.to_string()).collect();
        carried.sort();
        assert_eq!(found, carried);
    }

    #[test]
    fn a_browser_is_chosen_by_name() {
        assert_eq!(Browser::named("Firefox").unwrap(), Browser::Firefox);
        assert!(Browser::named("lynx").is_err());
        assert!(Browser::Brave.key().contains(r"Google\Chrome"));
    }

    #[test]
    fn only_the_browsers_that_are_here_are_found() {
        let mut places = places("find", System::Linux);
        places.home = PathBuf::from("/home/u");
        places.config = PathBuf::from("/home/u/.config");
        // Chrome by its program, Firefox only by its settings folder.
        let look = |sign: &Sign| match sign {
            Sign::Program("google-chrome-stable") => {
                Some(PathBuf::from("/usr/bin/google-chrome-stable"))
            }
            Sign::Folder(path) if path.ends_with(".mozilla/firefox") => Some(path.clone()),
            _ => None,
        };
        let found = find(&places, &look);
        let names: Vec<Browser> = found.iter().map(|here| here.browser).collect();
        assert_eq!(names, [Browser::Chrome, Browser::Firefox]);
        assert_eq!(
            found[0].program.as_deref(),
            Some(Path::new("/usr/bin/google-chrome-stable"))
        );
        assert_eq!(found[1].program, None);
        assert!(!found[0].set_up);
        assert!(find(&places, &|_: &Sign| None).is_empty());

        let mut mac = places.clone_for(System::Mac);
        mac.apps = vec![PathBuf::from("/Applications")];
        let look = |sign: &Sign| match sign {
            Sign::App(path) if path.ends_with("Brave Browser.app") => Some(path.clone()),
            _ => None,
        };
        let found = find(&mac, &look);
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].program.as_deref(),
            Some(Path::new(
                "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser"
            ))
        );

        let mut windows = places.clone_for(System::Windows);
        windows.apps = vec![PathBuf::from(r"C:\Program Files")];
        let edge = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
        let look = |sign: &Sign| match sign {
            Sign::Registry(key) if key.starts_with("HKLM") && key.ends_with("msedge.exe") => {
                Some(PathBuf::from(edge))
            }
            Sign::App(path) if path.ends_with("firefox.exe") => Some(path.clone()),
            _ => None,
        };
        let found = find(&windows, &look);
        let names: Vec<Browser> = found.iter().map(|here| here.browser).collect();
        assert_eq!(names, [Browser::Edge, Browser::Firefox]);
        assert_eq!(found[0].program.as_deref(), Some(Path::new(edge)));
        // Chromium is never looked up by Chrome's name in the registry.
        let chromium = Browser::Chromium.signs(&windows);
        assert!(
            !chromium
                .iter()
                .any(|sign| matches!(sign, Sign::Registry(_)))
        );
    }

    #[test]
    fn a_browser_that_was_set_up_shows_it() {
        let places = places("shown", System::Linux);
        let look = |sign: &Sign| match sign {
            Sign::Program("firefox") => Some(PathBuf::from("/usr/bin/firefox")),
            _ => None,
        };
        assert!(!find(&places, &look)[0].set_up);
        set_up_in(Browser::Firefox, &places).unwrap();
        let found = find(&places, &look);
        assert!(found[0].set_up);
        assert_eq!(found[0].folder, places.data.join("companion/firefox"));
        std::fs::remove_dir_all(&places.home).unwrap();
    }

    #[test]
    fn the_registry_says_where_a_program_is() {
        let printed = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\chrome.exe\r\n    (Standard)    REG_SZ    C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe\r\n\r\n";
        assert_eq!(
            registry_default(printed).as_deref(),
            Some(r"C:\Program Files\Google\Chrome\Application\chrome.exe")
        );
        let quoted = "    (Default)    REG_EXPAND_SZ    \"C:\\x\\firefox.exe\"";
        assert_eq!(
            registry_default(quoted).as_deref(),
            Some(r"C:\x\firefox.exe")
        );
        assert_eq!(registry_default("ERROR: not found"), None);
        assert_eq!(registry_default("    (Default)    REG_SZ    "), None);
    }

    #[test]
    fn a_row_says_how_far_its_browser_is() {
        let names = |list: &[&str]| -> Vec<String> { list.iter().map(|n| n.to_string()).collect() };
        assert_eq!(link(Browser::Chrome, false, &[]), Link::Off);
        assert_eq!(link(Browser::Chrome, true, &[]), Link::Waiting);
        assert_eq!(
            link(Browser::Chrome, true, &names(&["Firefox", "Chrome"])),
            Link::Connected
        );
        assert_eq!(
            link(Browser::Edge, true, &names(&["Chrome"])),
            Link::Waiting
        );
        // Connected counts even where the manifest was written another way.
        assert_eq!(
            link(Browser::Brave, false, &names(&["Brave"])),
            Link::Connected
        );
        assert_eq!(Link::Waiting.words(), "Waiting for the companion");
        for browser in Browser::EVERY {
            let page = browser.extensions_page();
            assert!(page.ends_with("extensions") || page.contains("this-firefox"));
            assert_eq!(Browser::named(browser.name()).unwrap(), browser);
        }
        assert!(!Browser::Chrome.opens_its_page());
    }

    #[test]
    fn what_is_renewed_after_an_update() {
        let host = json!({"name": HOST, "path": "/opt/gesit"});
        let this = json!({"version": env!("CARGO_PKG_VERSION")});
        let old = json!({"version": "0.0.1"});
        assert_eq!(renew(&host, "/opt/gesit", Some(&this)), Renew::default());
        assert_eq!(
            renew(&host, "/opt/gesit", Some(&old)),
            Renew {
                files: true,
                manifest: false
            }
        );
        assert_eq!(
            renew(&host, "/usr/bin/gesit", None),
            Renew {
                files: true,
                manifest: true
            }
        );
    }

    #[test]
    fn a_browser_set_up_before_gets_the_files_of_this_version() {
        let mut places = places("refresh", System::Linux);
        // Nothing was set up: nothing is written.
        assert!(refresh_in(&places).is_empty());
        assert!(!places.data.exists());
        set_up_in(Browser::Chrome, &places).unwrap();
        assert!(refresh_in(&places).is_empty());
        // An older companion, and Gesit moved.
        let laid = places.folder(Browser::Chrome).join("manifest.json");
        std::fs::write(&laid, r#"{"version":"0.0.1"}"#).unwrap();
        places.program = "/usr/bin/gesit".into();
        let said = refresh_in(&places);
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(
            manifest(&std::fs::read(&laid).unwrap())["version"],
            env!("CARGO_PKG_VERSION")
        );
        let host = manifest(&std::fs::read(places.host_file(Browser::Chrome)).unwrap());
        assert_eq!(host["path"], "/usr/bin/gesit");
        // A manifest of somebody else's is left alone.
        let firefox = places.host_file(Browser::Firefox);
        write(&firefox, br#"{"name":"other"}"#).unwrap();
        assert!(refresh_in(&places).is_empty());
        assert_eq!(std::fs::read(&firefox).unwrap(), br#"{"name":"other"}"#);
        std::fs::remove_dir_all(&places.home).unwrap();
    }
}
