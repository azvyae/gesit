//! Looking for newer versions: of Gesit, on its own release page, and of
//! the AI apps it can work through, where their makers publish them.
//!
//! This runs only when the user asks for it, with `gesit update` or the
//! button on the About page. Gesit never looks by itself, sends nothing
//! about the user or the computer, and downloads and installs nothing: it
//! says what is out and where to get it.

use std::cmp::Ordering;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::providers::catalog::{self, Seen};
use crate::providers::harness::Newest;

const LATEST: &str = "https://api.github.com/repos/azvyae/gesit/releases/latest";
/// Where every release page of Gesit is.
const PAGES: &str = "https://github.com/azvyae/gesit/releases";
const NPM: &str = "https://registry.npmjs.org";
const PATIENCE: Duration = Duration::from_secs(15);
/// This Gesit.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// A version number, for comparing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    numbers: [u64; 3],
    /// What stands behind the dash, as in `1.2.0-beta.3`.
    pre: Vec<Piece>,
}

/// Numbers come before words, as the rules for versions say.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Piece {
    Number(u64),
    Word(String),
}

impl Version {
    /// Reads `1.2.3`, `v1.2.3`, `1.2` and `1.2.3-beta.1+build`. None for
    /// anything else.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let text = text.split_once('+').map_or(text, |(version, _)| version);
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, pre),
            None => (text, ""),
        };
        let mut numbers = [0; 3];
        let mut parts = core.split('.');
        for (index, number) in numbers.iter_mut().enumerate() {
            match parts.next() {
                Some(part) if part.bytes().all(|b| b.is_ascii_digit()) => {
                    *number = part.parse().ok()?;
                }
                None if index > 0 => {}
                _ => return None,
            }
        }
        if parts.next().is_some() {
            return None;
        }
        let pre = pre
            .split('.')
            .filter(|piece| !piece.is_empty())
            .map(|piece| match piece.parse() {
                Ok(number) => Piece::Number(number),
                Err(_) => Piece::Word(piece.to_string()),
            })
            .collect();
        Some(Self { numbers, pre })
    }

    /// The first number, which is how makers tell generations apart.
    pub fn major(&self) -> u64 {
        self.numbers[0]
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        // A finished version comes after everything that led up to it.
        self.numbers
            .cmp(&other.numbers)
            .then_with(|| self.pre.is_empty().cmp(&other.pre.is_empty()))
            .then_with(|| self.pre.cmp(&other.pre))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Whether `offered` is a later version than `have`. False when either
/// cannot be read: nobody is sent to a download on a guess.
pub fn newer(offered: &str, have: &str) -> bool {
    match (Version::parse(offered), Version::parse(have)) {
        (Some(offered), Some(have)) => offered > have,
        _ => false,
    }
}

/// The version in what a program prints for `--version`, such as
/// `codex-cli 0.178.0` or `2.1.348 (Claude Code)`.
pub fn find_version(printed: &str) -> Option<String> {
    catalog::plain(printed)
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | ';' | '"' | '/' | '@'))
        .map(|word| word.trim_end_matches(['.', ':']))
        .map(|word| word.strip_prefix(['v', 'V']).unwrap_or(word))
        .find(|word| word.contains('.') && Version::parse(word).is_some())
        .map(str::to_string)
}

/// A release of Gesit, as GitHub tells about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub version: String,
    /// The page to download it from.
    pub page: String,
    /// The file on it that is for this computer, when there is one.
    pub file: Option<String>,
}

impl Release {
    pub fn is_newer(&self) -> bool {
        newer(&self.version, CURRENT)
    }
}

/// How the installer for a system ends. `os_release` is the text of
/// `/etc/os-release`; `appimage`: this Gesit runs from an AppImage.
pub fn installer(os: &str, appimage: bool, os_release: &str) -> &'static str {
    match os {
        "windows" => return ".exe",
        "macos" => return ".dmg",
        _ if appimage => return ".AppImage",
        _ => {}
    }
    let mut families = os_release
        .lines()
        .filter_map(|line| {
            line.strip_prefix("ID=")
                .or_else(|| line.strip_prefix("ID_LIKE="))
        })
        .flat_map(|names| names.trim().trim_matches(['"', '\'']).split_whitespace());
    families
        .find_map(|name| match name {
            "debian" | "ubuntu" => Some(".deb"),
            "fedora" | "rhel" | "centos" | "suse" | "opensuse" => Some(".rpm"),
            _ => None,
        })
        .unwrap_or(".AppImage")
}

/// The file of a release that is for a kind of processor and ends as this
/// system's installers do.
pub fn file_for(files: &[&str], ending: &str, arch: &str) -> Option<String> {
    let arch = match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    files
        .iter()
        .find(|file| file.ends_with(ending) && file.contains(arch))
        .map(|file| (*file).to_string())
}

/// Reads GitHub's answer about the newest release.
pub fn read_release(about: &Value, ending: &str, arch: &str) -> Result<Release> {
    let tag = about["tag_name"].as_str().context("it named no version")?;
    if Version::parse(tag).is_none() {
        bail!(
            "it named an odd version: {}",
            crate::actions::shorten(tag, 40)
        );
    }
    let files: Vec<&str> = about["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|asset| asset["name"].as_str())
        .collect();
    // It is opened in the user's browser, so it has to be Gesit's own page.
    let page = about["html_url"]
        .as_str()
        .filter(|page| page.starts_with(&format!("{PAGES}/")))
        .map_or_else(|| format!("{PAGES}/latest"), str::to_string);
    Ok(Release {
        version: tag.trim().trim_start_matches(['v', 'V']).to_string(),
        page,
        file: file_for(&files, ending, arch),
    })
}

/// What the user is told about Gesit itself.
pub fn verdict(asked: &Result<Release, String>) -> String {
    match asked {
        Ok(release) if release.is_newer() => format!("Version {} is out.", release.version),
        Ok(_) => format!("This is the newest version ({CURRENT})."),
        Err(e) => format!("Could not ask GitHub: {e}"),
    }
}

/// What was found out about the newest version of an AI app.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    Version(String),
    /// Its maker publishes no place a program could ask.
    Nowhere,
    Failed(String),
}

/// An AI app on this computer, and the newest version there is of it.
#[derive(Debug, Clone, PartialEq)]
pub struct AppNews {
    pub name: &'static str,
    pub installed: Option<String>,
    pub newest: Found,
    /// What its maker says to run for an update. Gesit never runs it.
    pub update: &'static str,
}

impl AppNews {
    pub fn line(&self) -> String {
        let name = self.name;
        let have = match &self.installed {
            Some(version) => format!("{name} {version}"),
            None => format!("{name}, which does not tell its version"),
        };
        match &self.newest {
            Found::Version(newest) if self.installed.as_ref() == Some(newest) => {
                format!("{have}, the newest")
            }
            Found::Version(newest) => format!("{have}, newest {newest}"),
            Found::Nowhere => format!("{have}, cannot be checked here"),
            Found::Failed(e) => format!("{have}, newest unknown: {e}"),
        }
    }

    /// There is a later one than the one installed.
    pub fn behind(&self) -> bool {
        match (&self.newest, &self.installed) {
            (Found::Version(newest), Some(have)) => newer(newest, have),
            _ => false,
        }
    }
}

/// Everything one look for updates found.
#[derive(Debug, Clone, PartialEq)]
pub struct News {
    pub gesit: Result<Release, String>,
    pub apps: Vec<AppNews>,
}

async fn fetch(http: &reqwest::Client, url: &str) -> Result<Value> {
    let response = http
        .get(url)
        // Nothing but the name: not even which version asks.
        .header(reqwest::header::USER_AGENT, "gesit")
        .timeout(PATIENCE)
        .send()
        .await
        .context("it could not be reached")?;
    let status = response.status();
    if !status.is_success() {
        bail!("it answered {status}");
    }
    response.json().await.context("its answer was not readable")
}

async fn latest(http: &reqwest::Client) -> Result<Release> {
    let about = fetch(http, LATEST).await?;
    let os_release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let ending = installer(
        std::env::consts::OS,
        std::env::var_os("APPIMAGE").is_some(),
        &os_release,
    );
    read_release(&about, ending, std::env::consts::ARCH)
}

/// The address that tells an app's newest version. None where there is
/// none. `installed` matters for makers who publish two generations.
pub fn newest_url(
    newest: &Newest,
    installed: Option<&str>,
    os: &str,
    arch: &str,
) -> Option<String> {
    match newest {
        Newest::Npm(packages) => {
            let major = installed
                .and_then(Version::parse)
                .map_or(u64::MAX, |version| version.major());
            let (_, package) = packages.iter().find(|(from, _)| major >= *from)?;
            Some(format!("{NPM}/{}/latest", package.replace('/', "%2f")))
        }
        Newest::Manifest(base) => {
            let os = match os {
                "macos" => "darwin",
                other => other,
            };
            let arch = match arch {
                "x86_64" => "amd64",
                "aarch64" => "arm64",
                _ => return None,
            };
            Some(format!("{base}/{os}_{arch}.json"))
        }
    }
}

async fn app_news(http: &reqwest::Client, seen: &Seen) -> AppNews {
    let about = seen.app.about;
    let url = newest_url(
        &about.newest,
        seen.version.as_deref(),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    let newest = match url {
        None => Found::Nowhere,
        Some(url) => match fetch(http, &url).await {
            Ok(answer) => match answer["version"].as_str() {
                Some(version) if Version::parse(version).is_some() => {
                    Found::Version(version.to_string())
                }
                _ => Found::Failed("its maker's answer names no version".into()),
            },
            Err(e) => Found::Failed(format!("{e:#}")),
        },
    };
    AppNews {
        name: seen.app.name,
        installed: seen.version.clone(),
        newest,
        update: about.update,
    }
}

/// Looks for newer versions, everything at the same time.
pub async fn look(http: &reqwest::Client, config: Option<&crate::config::Config>) -> News {
    let gesit = async { latest(http).await.map_err(|e| format!("{e:#}")) };
    let apps = async {
        let seen = catalog::seen(config).await;
        let here = seen.iter().filter(|seen| seen.installed);
        futures_util::future::join_all(here.map(|seen| app_news(http, seen))).await
    };
    let (gesit, apps) = futures_util::future::join(gesit, apps).await;
    News { gesit, apps }
}

/// `gesit update`: what there is to say, line by line.
pub fn report(news: &News) -> String {
    let mut lines = vec![verdict(&news.gesit)];
    if let Ok(release) = &news.gesit
        && release.is_newer()
    {
        lines.push(match &release.file {
            Some(file) => format!("  Download {file} from {}", release.page),
            None => format!("  Download it from {}", release.page),
        });
    }
    if !news.apps.is_empty() {
        lines.push(String::new());
        lines.push("AI apps on this computer:".into());
    }
    for app in &news.apps {
        lines.push(format!("  {}", app.line()));
        if app.behind() {
            lines.push(format!("    to update it, run: {}", app.update));
        }
    }
    lines.join("\n")
}

/// Runs the look for updates from the command line.
pub fn command() -> Result<()> {
    let http = crate::providers::http_client()?;
    let config = crate::config::Config::load().ok();
    let news = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(look(&http, config.as_ref()));
    println!("{}", report(&news));
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn versions_compare_as_numbers_and_not_as_text() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("v0.3.0", "0.2.0"));
        assert!(newer("1.0", "0.9.12"));
        assert!(!newer("0.2.0", "v0.2.0"));
        assert!(!newer("0.1.9", "0.2.0"));
        // Built from one commit or another, it is the same version.
        assert!(!newer("1.0.0+b2", "1.0.0+a1"));
    }

    #[test]
    fn a_finished_version_comes_after_its_previews() {
        assert!(newer("1.0.0", "1.0.0-rc.1"));
        assert!(!newer("1.0.0-rc.1", "1.0.0"));
        assert!(newer("1.0.0-rc.10", "1.0.0-rc.9"));
        assert!(newer("1.0.0-rc.1", "1.0.0-beta.5"));
        assert!(newer("1.0.0-beta.1", "1.0.0-beta"));
    }

    #[test]
    fn what_is_no_version_is_never_newer() {
        for odd in ["", "v", "latest", "1.2.3.4", "1..2", ".1", "1.x", "-1"] {
            assert_eq!(Version::parse(odd), None, "{odd:?}");
            assert!(!newer(odd, "0.1.0"), "{odd:?}");
            assert!(!newer("9.9.9", odd), "{odd:?}");
        }
    }

    #[test]
    fn the_version_is_found_in_what_a_program_prints() {
        for (printed, version) in [
            ("2.1.348 (Claude Code)\n", "2.1.348"),
            ("codex-cli 0.178.0", "0.178.0"),
            ("1.19.6\n", "1.19.6"),
            ("opencode v2.5.1", "2.5.1"),
            ("tool/1.2.0-beta.3 linux-x64", "1.2.0-beta.3"),
            ("Version: 1.5.32.", "1.5.32"),
            ("\u{1b}[1mtool\u{1b}[0m \u{1b}[32m3.4.5\u{1b}[0m", "3.4.5"),
        ] {
            assert_eq!(
                find_version(printed).as_deref(),
                Some(version),
                "{printed:?}"
            );
        }
        for printed in ["", "command not found", "build 7"] {
            assert_eq!(find_version(printed), None, "{printed:?}");
        }
    }

    const FILES: [&str; 5] = [
        "gesit-linux-x64.AppImage",
        "gesit-linux-x64.deb",
        "gesit-linux-x64.rpm",
        "gesit-macos-arm64.dmg",
        "gesit-windows-x64.exe",
    ];

    #[test]
    fn each_system_is_pointed_to_its_own_file() {
        let ubuntu = "NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\n";
        let mint = "ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n";
        let fedora = "ID=fedora\n";
        let suse = "ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n";
        for (os, appimage, release, arch, file) in [
            (
                "linux",
                false,
                ubuntu,
                "x86_64",
                Some("gesit-linux-x64.deb"),
            ),
            ("linux", false, mint, "x86_64", Some("gesit-linux-x64.deb")),
            (
                "linux",
                false,
                fedora,
                "x86_64",
                Some("gesit-linux-x64.rpm"),
            ),
            ("linux", false, suse, "x86_64", Some("gesit-linux-x64.rpm")),
            (
                "linux",
                false,
                "ID=arch\n",
                "x86_64",
                Some("gesit-linux-x64.AppImage"),
            ),
            (
                "linux",
                true,
                ubuntu,
                "x86_64",
                Some("gesit-linux-x64.AppImage"),
            ),
            (
                "windows",
                false,
                "",
                "x86_64",
                Some("gesit-windows-x64.exe"),
            ),
            ("macos", false, "", "aarch64", Some("gesit-macos-arm64.dmg")),
            // Not built for these: no file is named rather than a wrong one.
            ("macos", false, "", "x86_64", None),
            ("linux", false, ubuntu, "aarch64", None),
        ] {
            let ending = installer(os, appimage, release);
            assert_eq!(
                file_for(&FILES, ending, arch).as_deref(),
                file,
                "{os} {arch}"
            );
        }
    }

    fn release(tag: &str, page: &str) -> Value {
        json!({
            "tag_name": tag,
            "html_url": page,
            "assets": FILES.iter().map(|name| json!({"name": name})).collect::<Vec<_>>(),
        })
    }

    #[test]
    fn a_release_is_read_from_githubs_answer() {
        let page = "https://github.com/azvyae/gesit/releases/tag/v9.3.0";
        let found = read_release(&release("v9.3.0", page), ".deb", "x86_64").unwrap();
        assert_eq!(found.version, "9.3.0");
        assert_eq!(found.page, page);
        assert_eq!(found.file.as_deref(), Some("gesit-linux-x64.deb"));
        // Another site is never opened in its name.
        let odd = read_release(
            &release("v9.3.0", "https://example.com/x"),
            ".deb",
            "x86_64",
        );
        assert_eq!(
            odd.unwrap().page,
            "https://github.com/azvyae/gesit/releases/latest"
        );
        assert!(read_release(&json!({}), ".deb", "x86_64").is_err());
        assert!(read_release(&release("nightly", page), ".deb", "x86_64").is_err());
    }

    #[test]
    fn the_user_is_told_one_of_three_things() {
        let of = |version: &str| {
            Ok(Release {
                version: version.into(),
                page: PAGES.into(),
                file: None,
            })
        };
        assert_eq!(
            verdict(&of(CURRENT)),
            format!("This is the newest version ({CURRENT}).")
        );
        // A build that is ahead of the last release is the newest there is.
        assert!(verdict(&of("0.0.1")).starts_with("This is the newest"));
        assert_eq!(verdict(&of("999.0.0")), "Version 999.0.0 is out.");
        assert_eq!(
            verdict(&Err("it answered 403".into())),
            "Could not ask GitHub: it answered 403"
        );
    }

    fn app(installed: Option<&str>, newest: Found) -> AppNews {
        AppNews {
            name: "Claude Code",
            installed: installed.map(str::to_string),
            newest,
            update: "claude update",
        }
    }

    #[test]
    fn an_app_shows_its_version_next_to_the_newest() {
        let behind = app(Some("2.1.0"), Found::Version("2.3.1".into()));
        assert_eq!(behind.line(), "Claude Code 2.1.0, newest 2.3.1");
        assert!(behind.behind());
        let same = app(Some("2.3.1"), Found::Version("2.3.1".into()));
        assert_eq!(same.line(), "Claude Code 2.3.1, the newest");
        assert!(!same.behind());
        let closed = app(Some("2.1.0"), Found::Nowhere);
        assert_eq!(closed.line(), "Claude Code 2.1.0, cannot be checked here");
        assert!(!closed.behind());
        assert!(!app(None, Found::Version("2.3.1".into())).behind());
    }

    #[test]
    fn the_command_line_says_what_to_run_and_only_when_it_helps() {
        let news = News {
            gesit: Ok(Release {
                version: "999.0.0".into(),
                page: format!("{PAGES}/tag/v999.0.0"),
                file: Some("gesit-linux-x64.deb".into()),
            }),
            apps: vec![
                app(Some("2.1.0"), Found::Version("2.3.1".into())),
                app(Some("2.3.1"), Found::Version("2.3.1".into())),
            ],
        };
        let said = report(&news);
        assert!(said.contains("gesit-linux-x64.deb"), "{said}");
        assert_eq!(said.matches("claude update").count(), 1, "{said}");
    }

    #[test]
    fn each_app_is_looked_up_where_its_maker_publishes_it() {
        let two = Newest::Npm(&[(2, "@new/cli"), (0, "old-cli")]);
        let url = |installed| newest_url(&two, installed, "linux", "x86_64").unwrap();
        assert_eq!(
            url(Some("2.5.1")),
            "https://registry.npmjs.org/@new%2fcli/latest"
        );
        assert_eq!(
            url(Some("1.19.6")),
            "https://registry.npmjs.org/old-cli/latest"
        );
        assert_eq!(url(None), "https://registry.npmjs.org/@new%2fcli/latest");
        let manifest = Newest::Manifest("https://maker.example/manifests");
        assert_eq!(
            newest_url(&manifest, None, "macos", "aarch64").as_deref(),
            Some("https://maker.example/manifests/darwin_arm64.json")
        );
        assert_eq!(newest_url(&manifest, None, "linux", "riscv64"), None);
    }
}
