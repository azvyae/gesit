//! Connecting Gesit to what the user has: how `gesit mcp` is registered in an
//! AI app (said, never done), and the browser companion (its files are laid
//! out, and the browser told which program to start for it).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::json;

use crate::config;

/// What the browsers know the program by.
const HOST: &str = "io.github.azvyae.gesit";
/// The companion's id in Chrome and its relatives. It follows from the key in
/// its manifest; a test checks that the two agree.
const CHROME_ID: &str = "hlgjamhgfhpnmlapapehplgamajlicag";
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
    };
    vec![
        app(
            "claude",
            "Claude Code",
            "Run this once, for all your projects:",
            format!("claude mcp add --scope user gesit -- {run} mcp"),
        ),
        app(
            "codex",
            "Codex",
            "Run this once. Codex gives a tool 60 seconds; set tool_timeout_sec for it in ~/.codex/config.toml if you want longer to answer a question:",
            format!("codex mcp add gesit -- {run} mcp"),
        ),
        app(
            "opencode",
            "OpenCode",
            "Run this once, for all your projects:",
            format!("opencode mcp add gesit --global -- {run} mcp"),
        ),
        app(
            "antigravity",
            "Antigravity CLI",
            "Run this once:",
            format!("agy mcp add gesit {run} mcp"),
        ),
        app(
            "t3code",
            "T3 Code",
            "Add a server named gesit in Settings, Tools, with this command. Every agent in T3 Code gets it when its next session starts:",
            format!("{run} mcp"),
        ),
        app(
            "amp",
            "Amp",
            "Run this once:",
            format!("amp mcp add gesit -- {run} mcp"),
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

    fn name(self) -> &'static str {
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
    program: String,
}

/// What `gesit setup --browser` does and then says.
pub fn set_up_browser(browser: Browser) -> Result<String> {
    set_up_in(
        browser,
        &Places {
            system: System::here(),
            home: config::home(),
            config: config::config_home(),
            data: config::data_dir(),
            program: program()?,
        },
    )
}

fn set_up_in(browser: Browser, places: &Places) -> Result<String> {
    let dir = lay_out(browser, &places.data)?;
    let file = browser
        .hosts(places.system, &places.home, &places.config, &places.data)
        .join(format!("{HOST}.json"));
    write(&file, host_manifest(browser, &places.program).as_bytes())?;

    let (name, dir, shown) = (browser.name(), dir.display(), file.display());
    let mut text = format!("{name} may now start Gesit for the companion: {shown}\n");
    if places.system == System::Windows {
        text.push_str(&format!(
            "\nWindows looks that up in the registry. Run this once yourself:\n\n  reg add \"{}\" /ve /t REG_SZ /d \"{shown}\" /f\n",
            browser.key()
        ));
    }
    text.push_str(&match browser {
        Browser::Firefox => format!(
            "\nLoad the companion:\n\
             1. Open about:debugging#/runtime/this-firefox\n\
             2. Press \"Load Temporary Add-on\" and pick {dir}/manifest.json\n\
             3. Open the companion from the toolbar and allow it to use pages.\n\n\
             Firefox keeps an add-on that is loaded this way until it is closed."
        ),
        _ => format!(
            "\nLoad the companion:\n\
             1. Open {}://extensions and turn on \"Developer mode\"\n\
             2. Press \"Load unpacked\" and pick {dir}",
            match browser {
                Browser::Edge => "edge",
                Browser::Brave => "brave",
                _ => "chrome",
            }
        ),
    });
    text.push_str(
        "\n\nIts popup says whether it is connected. Run this again after Gesit was updated or moved, and reload the companion.",
    );
    Ok(text)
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

    fn places(name: &str, system: System) -> Places {
        let root =
            std::env::temp_dir().join(format!("gesit-connect-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        Places {
            system,
            config: root.join("config"),
            data: root.join("data"),
            home: root,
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
            let said = set_up_in(browser, &places).unwrap();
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
            assert!(said.contains(&dir.display().to_string()), "{said}");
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
}
