//! What Gesit knows about the computer it is on before it looks at the
//! screen: which applications are installed, what the home folder holds,
//! what time it is, which skills are at hand. A person asked to "open
//! Discord" knows there is a Discord; this is how the model knows.
//!
//! It also does the three things that need no pointer: starting an
//! application, finding a file by name and reading one.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Context, Result, bail};

use crate::config;

/// An application in the user's menu.
#[derive(Debug, Clone, PartialEq)]
pub struct App {
    pub name: String,
    /// What starts it: a desktop entry, an `.app` folder, a shortcut.
    pub file: PathBuf,
}

/// Room in the note for application names, folders and skills.
const APPS_ROOM: usize = 2600;
const FOLDERS_ROOM: usize = 500;
const SKILLS_ROOM: usize = 1400;
/// The most of a file that is handed to the model.
const READ_ROOM: usize = 12_000;
const READ_LIMIT: u64 = 2_000_000;
/// How long and how deep a search for a file goes.
const FIND_TIME: Duration = Duration::from_millis(1500);
const FIND_DEPTH: usize = 7;
const FIND_MOST: usize = 20;
/// Folders nobody means when they ask for a file.
const SKIPPED: [&str; 8] = [
    "node_modules",
    "target",
    "vendor",
    "venv",
    "__pycache__",
    "snap",
    "dist",
    "build",
];

/// The applications in the user's menu: their own first, then the system's.
#[cfg(target_os = "linux")]
pub fn apps() -> Vec<App> {
    let mut dirs = vec![config::desktop_data_dir()];
    let system = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    dirs.extend(system.split(':').map(PathBuf::from));
    let mut apps: Vec<App> = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir.join("applications")) else {
            continue;
        };
        let mut found: Vec<App> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|file| file.extension().is_some_and(|x| x == "desktop"))
            .filter_map(|file| {
                let name = crate::stt::entry_name(&std::fs::read_to_string(&file).ok()?)?;
                Some(App { name, file })
            })
            .collect();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        for app in found {
            if !apps.iter().any(|known| known.name == app.name) {
                apps.push(app);
            }
        }
    }
    apps
}

/// The applications in the user's menu.
#[cfg(not(target_os = "linux"))]
pub fn apps() -> Vec<App> {
    let (dirs, ending): (Vec<PathBuf>, &str) = if cfg!(target_os = "macos") {
        (
            vec![
                config::home().join("Applications"),
                PathBuf::from("/Applications"),
                PathBuf::from("/System/Applications"),
            ],
            ".app",
        )
    } else {
        let menu = |var: &str| {
            PathBuf::from(std::env::var_os(var).unwrap_or_default())
                .join("Microsoft/Windows/Start Menu/Programs")
        };
        (vec![menu("APPDATA"), menu("ProgramData")], ".lnk")
    };
    let mut apps: Vec<App> = Vec::new();
    for dir in dirs {
        // A menu keeps some entries one folder down.
        let mut folders = vec![dir.clone()];
        if let Ok(entries) = std::fs::read_dir(&dir) {
            folders.extend(
                entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_dir() && path.extension().is_none()),
            );
        }
        let mut found: Vec<App> = folders
            .iter()
            .filter_map(|folder| std::fs::read_dir(folder).ok())
            .flat_map(|entries| entries.flatten())
            .filter_map(|entry| {
                let name = crate::stt::app_name(&entry.file_name().to_string_lossy(), ending)?;
                Some(App {
                    name,
                    file: entry.path(),
                })
            })
            .collect();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        for app in found {
            if !apps.iter().any(|known| known.name == app.name) {
                apps.push(app);
            }
        }
    }
    apps
}

/// The application the model means by `wanted`. Models and speech both
/// get names a little wrong, so the match loosens step by step: the same
/// name, one starting with it, one containing it, and last a name whose
/// every word is in what was asked for ("google chrome browser").
pub fn find_app<'a>(apps: &'a [App], wanted: &str) -> Option<&'a App> {
    let key = |text: &str| crate::agent::normalize(text);
    let wanted = key(wanted);
    if wanted.is_empty() {
        return None;
    }
    let squeezed = wanted.replace(' ', "");
    // The shortest name wins among equals: "Files" before "Files Sharing".
    let shortest = |hit: &dyn Fn(&str) -> bool| {
        apps.iter()
            .filter(|app| hit(&key(&app.name)))
            .min_by_key(|app| app.name.len())
    };
    shortest(&|name| name == wanted || name.replace(' ', "") == squeezed)
        .or_else(|| shortest(&|name| name.starts_with(&wanted)))
        .or_else(|| shortest(&|name| format!(" {name} ").contains(&format!(" {wanted} "))))
        .or_else(|| shortest(&|name| name.contains(&wanted)))
        .or_else(|| {
            let asked: Vec<&str> = wanted.split(' ').collect();
            apps.iter()
                .filter(|app| {
                    let name = key(&app.name);
                    !name.is_empty() && name.split(' ').all(|word| asked.contains(&word))
                })
                .max_by_key(|app| app.name.len())
        })
}

/// Starts an application the way its menu entry would. Nothing of the
/// name the model wrote reaches a command line: only the file found for it.
pub fn launch(app: &App) -> Result<()> {
    let mut command = if cfg!(target_os = "macos") {
        let mut command = std::process::Command::new("open");
        command.arg("-a").arg(&app.file);
        command
    } else if cfg!(windows) {
        let mut command = std::process::Command::new("explorer.exe");
        command.arg(&app.file);
        command
    } else if crate::setup::which("gio").is_some() {
        let mut command = std::process::Command::new("gio");
        command.arg("launch").arg(&app.file);
        command
    } else {
        let id = app.file.file_stem().unwrap_or_default();
        let mut command = std::process::Command::new("gtk-launch");
        command.arg(id);
        command
    };
    use crate::os::Quiet;
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .quiet()
        .spawn()
        .map(drop)
        .with_context(|| format!("could not start {}", app.name))
}

/// A path as the model wrote it, made whole: `~` is the home folder, and a
/// path that does not start at the root starts there too.
pub fn whole_path(home: &Path, written: &str) -> PathBuf {
    let written = written.trim();
    let home = home.to_path_buf();
    if written == "~" {
        return home;
    }
    if let Some(rest) = written
        .strip_prefix("~/")
        .or_else(|| written.strip_prefix("~\\"))
    {
        return home.join(rest);
    }
    let path = PathBuf::from(written);
    if path.is_absolute() {
        path
    } else {
        home.join(path)
    }
}

/// Whether a path has a hidden part: a folder or file whose name starts
/// with a dot. That is where keys, tokens and browser profiles live.
fn hidden(path: &Path) -> bool {
    path.components().any(|part| {
        part.as_os_str()
            .to_str()
            .is_some_and(|name| name.starts_with('.') && name != "." && name != "..")
    })
}

/// The file a path leads to, with no link in between. Windows writes that
/// as `\\?\C:\x`, which many of its programs cannot open.
pub fn real(path: &Path) -> std::io::Result<PathBuf> {
    let real = path.canonicalize()?;
    Ok(real
        .to_str()
        .and_then(plain_drive)
        .map_or_else(|| real.clone(), PathBuf::from))
}

/// `\\?\C:\x` as `C:\x`; nothing for any other path.
fn plain_drive(path: &str) -> Option<&str> {
    let plain = path.strip_prefix(r"\\?\")?;
    let letters = plain.as_bytes();
    (letters.len() > 2 && letters[0].is_ascii_alphabetic() && letters[1] == b':').then_some(plain)
}

/// Where a file may be read from: the user's home, outside anything
/// hidden, plus the folders named in `also`, which are the skills and
/// memories Gesit was told it may read.
pub fn readable(home: &Path, path: &Path, also: &[PathBuf]) -> Result<PathBuf> {
    let real = real(path).with_context(|| format!("there is no {}", path.display()))?;
    if also
        .iter()
        .filter_map(|dir| self::real(dir).ok())
        .any(|dir| real.starts_with(dir))
    {
        return Ok(real);
    }
    let home = self::real(home).unwrap_or_else(|_| home.to_path_buf());
    let Ok(inside) = real.strip_prefix(&home) else {
        bail!(
            "{} is outside the home folder, which is all you can read",
            path.display()
        );
    };
    if hidden(inside) {
        bail!(
            "{} is in a hidden folder, where settings and keys are kept: not for reading",
            path.display()
        );
    }
    Ok(real)
}

/// Whether a file's name says it holds keys or passwords. What is read goes
/// to the model, and no request needs these there.
fn holds_secrets(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let name = name.to_string_lossy().to_lowercase();
    let (stem, ending) = name.rsplit_once('.').unwrap_or((&name, ""));
    if matches!(
        ending,
        "pem" | "key" | "p8" | "p12" | "pfx" | "jks" | "keystore" | "kdb" | "kdbx" | "ppk" | "ovpn"
    ) {
        return true;
    }
    if ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].contains(&stem) {
        return ending != "pub";
    }
    let words: Vec<&str> = stem
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let has = |wanted: &[&str]| words.iter().any(|word| wanted.contains(word));
    has(&[
        "password",
        "passwords",
        "passwd",
        "credential",
        "credentials",
        "apikey",
        "apikeys",
    ]) || matches!(words.as_slice(), ["secret" | "secrets"])
        || (has(&["recovery", "backup", "seed"])
            && has(&["code", "codes", "phrase", "key", "keys"]))
        || (has(&["api", "private"]) && has(&["key", "keys", "token", "tokens"]))
}

/// What tells most about a project, read first and in this order.
const TELLING: [&str; 7] = [
    "README.md",
    "README",
    "README.txt",
    "AGENTS.md",
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
];
/// How deep a folder is looked through, and for how many files at most.
const FOLDER_DEPTH: usize = 3;
const FOLDER_FILES: usize = 2000;
/// The most of one file among several.
const PART_ROOM: usize = 3000;

/// What a file or a folder says about what the user is busy with, in at most
/// `room` letters. A folder gives the names of its files, and the text of
/// those that tell most about it; an agenda or notes that stand in it count
/// when there is no such file. The rules are those of [`read`].
pub fn about(home: &Path, path: &Path, room: usize) -> Result<String> {
    let real = readable(home, path, &[])?;
    if !real.is_dir() {
        return Ok(crate::actions::shorten(&read(home, &real, &[])?, room));
    }
    let mut files: Vec<PathBuf> = Vec::new();
    let mut level = vec![real.clone()];
    for _ in 0..FOLDER_DEPTH {
        let mut next = Vec::new();
        for folder in level {
            if files.len() > FOLDER_FILES {
                break;
            }
            let mut entries: Vec<_> = std::fs::read_dir(folder)
                .into_iter()
                .flatten()
                .flatten()
                .collect();
            entries.sort_by_key(std::fs::DirEntry::file_name);
            for entry in entries {
                let name = entry.file_name().to_string_lossy().into_owned();
                // A link could lead out of the folder: it is left alone.
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if name.starts_with('.') || holds_secrets(Path::new(&name)) {
                    continue;
                }
                if kind.is_dir() && !SKIPPED.contains(&name.as_str()) {
                    next.push(entry.path());
                } else if kind.is_file() {
                    files.push(entry.path());
                }
            }
        }
        level = next;
    }
    let mut telling: Vec<PathBuf> = TELLING
        .iter()
        .map(|name| real.join(name))
        .filter(|file| files.contains(file))
        .collect();
    if telling.is_empty() {
        let written = |file: &&PathBuf| {
            let ending = file.extension().and_then(|ending| ending.to_str());
            file.parent() == Some(&real) && matches!(ending, Some("md" | "txt"))
        };
        telling.extend(files.iter().filter(written).take(4).cloned());
    }
    let within = |file: &Path| {
        let name = file.strip_prefix(&real).unwrap_or(file);
        name.to_string_lossy().into_owned()
    };
    let names: Vec<String> = files.iter().map(|file| within(file)).collect();
    let mut text = format!(
        "The folder {}. Its files: {}\n",
        short_path(
            &self::real(home).unwrap_or_else(|_| home.to_path_buf()),
            &real
        ),
        listed(names.iter().map(String::as_str), room / 3)
    );
    for file in telling {
        let left = room.saturating_sub(text.chars().count()).min(PART_ROOM);
        if left < 200 {
            break;
        }
        if let Ok(read) = read(home, &file, &[]) {
            let lead = format!("\n{}:\n", within(&file));
            let read = crate::actions::shorten(&read, left - lead.chars().count() - 2);
            text.push_str(&format!("{lead}{read}\n"));
        }
    }
    Ok(text)
}

/// The text of a file, as much of it as the model is given.
pub fn read(home: &Path, path: &Path, also: &[PathBuf]) -> Result<String> {
    let real = readable(home, path, also)?;
    if [path, &real].iter().any(|path| holds_secrets(path)) {
        bail!(
            "{} looks like it holds keys or passwords: not for reading",
            path.display()
        );
    }
    let about = std::fs::metadata(&real)?;
    if about.is_dir() {
        // A folder reads as what is in it.
        let mut names: Vec<String> = std::fs::read_dir(&real)?
            .flatten()
            .map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                if entry.path().is_dir() {
                    format!("{name}/")
                } else {
                    name
                }
            })
            .filter(|name| !name.starts_with('.'))
            .collect();
        names.sort();
        let more = names.len().saturating_sub(200);
        names.truncate(200);
        let mut text = names.join("\n");
        if more > 0 {
            text.push_str(&format!("\n(and {more} more)"));
        }
        return Ok(text);
    }
    if about.len() > READ_LIMIT {
        bail!(
            "{} is too large to read here: open it on the screen instead",
            path.display()
        );
    }
    let bytes = std::fs::read(&real)?;
    if bytes.iter().take(4096).any(|&b| b == 0) {
        bail!(
            "{} is not a text file: open it on the screen instead",
            path.display()
        );
    }
    let text = String::from_utf8_lossy(&bytes);
    if text.contains("-----BEGIN ") && text.contains("PRIVATE KEY") {
        bail!("{} holds a private key: not for reading", path.display());
    }
    if text.len() <= READ_ROOM {
        return Ok(text.into_owned());
    }
    let mut end = READ_ROOM;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    Ok(format!(
        "{}\n(the first {} of {} bytes)",
        &text[..end],
        end,
        text.len()
    ))
}

/// Files and folders under `root` whose name has every word of `wanted`,
/// the most recently changed first. Hidden folders and the ones that only
/// hold what programs made are not looked into.
pub fn find_in(root: &Path, wanted: &str) -> Vec<PathBuf> {
    let words: Vec<String> = wanted
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let started = Instant::now();
    let mut hits: Vec<(SystemTime, PathBuf)> = Vec::new();
    let mut level = vec![root.to_path_buf()];
    // Level by level, so that what is near the top is found before time
    // runs out in some deep tree.
    for _ in 0..FIND_DEPTH {
        let mut next = Vec::new();
        for dir in level {
            if started.elapsed() > FIND_TIME {
                break;
            }
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.starts_with('.') {
                    continue;
                }
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if words.iter().all(|word| name.contains(word)) {
                    let changed = entry
                        .metadata()
                        .and_then(|about| about.modified())
                        .unwrap_or(SystemTime::UNIX_EPOCH);
                    hits.push((changed, entry.path()));
                }
                if kind.is_dir() && !SKIPPED.contains(&name.as_str()) {
                    next.push(entry.path());
                }
            }
        }
        level = next;
        if level.is_empty() {
            break;
        }
    }
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.0));
    hits.truncate(FIND_MOST);
    hits.into_iter().map(|(_, path)| path).collect()
}

/// A path as the model should write it back: from the home folder.
pub fn short_path(home: &Path, path: &Path) -> String {
    match path.strip_prefix(home) {
        // One kind of slash, also where the system writes the other one.
        Ok(inside) if cfg!(windows) => {
            format!("~/{}", inside.display().to_string().replace('\\', "/"))
        }
        Ok(inside) => format!("~/{}", inside.display()),
        Err(_) => path.display().to_string(),
    }
}

/// A skill: a file of instructions for one kind of task, as Claude Code
/// and other assistants keep them.
#[derive(Debug, Clone, PartialEq)]
pub struct Skill {
    pub name: String,
    pub about: String,
    pub file: PathBuf,
}

/// The name and description from the top of a skill file.
pub fn skill_header(text: &str) -> Option<(String, String)> {
    let rest = text.trim_start().strip_prefix("---")?;
    let (header, _) = rest.split_once("\n---")?;
    let field = |name: &str| {
        header.lines().find_map(|line| {
            let value = line.strip_prefix(name)?.strip_prefix(':')?.trim();
            Some(value.trim_matches(['"', '\'']).to_string())
        })
    };
    let name = field("name").filter(|name| !name.is_empty())?;
    Some((name, field("description").unwrap_or_default()))
}

/// Where skills are looked for: Gesit's own folder and Claude Code's.
pub fn skill_dirs() -> Vec<PathBuf> {
    vec![
        config::config_home().join("gesit").join("skills"),
        config::home().join(".claude").join("skills"),
    ]
}

pub fn skills(dirs: &[PathBuf]) -> Vec<Skill> {
    let mut skills: Vec<Skill> = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut found: Vec<Skill> = entries
            .flatten()
            .map(|entry| entry.path().join("SKILL.md"))
            .filter_map(|file| {
                let (name, about) = skill_header(&std::fs::read_to_string(&file).ok()?)?;
                Some(Skill { name, about, file })
            })
            .collect();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        for skill in found {
            if !skills.iter().any(|known| known.name == skill.name) {
                skills.push(skill);
            }
        }
    }
    skills
}

/// The date and time as the user's clock shows them.
fn now() -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    let output = std::process::Command::new("date")
        .arg("+%A %-d %B %Y, %H:%M")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// The day, as `2026-12-16`.
fn today() -> String {
    // By the user's clock where there is a command for it.
    let stamp = stamp();
    match stamp.split_once(' ') {
        Some((day, _)) => day.to_string(),
        None => day_of(stamp.parse().unwrap_or_default()),
    }
}

/// The day in Greenwich at so many seconds after 1970 began.
fn day_of(seconds: u64) -> String {
    // Counted from the first of March of the year 0, so that the day a leap
    // year has more is a year's last.
    let days = seconds / 86_400 + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = era * 400 + year + u64::from(month < 3);
    format!("{year}-{month:02}-{day:02}")
}

/// The date and time as a file is named by them, such as
/// `2026-12-16 11.40`.
pub fn stamp() -> String {
    let asked = std::process::Command::new("date")
        .arg("+%Y-%m-%d %H.%M")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|text| !text.is_empty());
    // Windows has no such command: the seconds since 1970 still tell two
    // meetings apart.
    asked.unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or_else(|_| "0".into(), |since| since.as_secs().to_string())
    })
}

/// Names joined by commas, as many as fit in `room`.
fn listed<'a>(names: impl Iterator<Item = &'a str>, room: usize) -> String {
    let mut list = String::new();
    let mut left_out = 0;
    for name in names {
        if list.len() + name.len() + 2 > room {
            left_out += 1;
            continue;
        }
        if !list.is_empty() {
            list.push_str(", ");
        }
        list.push_str(name);
    }
    if left_out > 0 {
        list.push_str(&format!(" (and {left_out} more)"));
    }
    list
}

/// What the model is told about the computer before a request: only what is
/// the same from one request to the next. The time is told apart from it.
pub fn note(home: &Path, apps: &[App], folders: &[String], skills: &[Skill]) -> String {
    let mut note = String::new();
    if !apps.is_empty() {
        // Long names are descriptions; the short ones are what people say.
        let mut names: Vec<&str> = apps.iter().map(|app| app.name.as_str()).collect();
        names.sort_by_key(|name| name.len() > 28);
        note.push_str(&format!(
            "Installed applications (start one with the open action): {}.\n",
            listed(names.into_iter(), APPS_ROOM)
        ));
    }
    if !folders.is_empty() {
        note.push_str(&format!(
            "Folders in the home folder: {}.\n",
            listed(folders.iter().map(String::as_str), FOLDERS_ROOM)
        ));
    }
    if !skills.is_empty() {
        note.push_str(
            "Skills, each a file of instructions to read before doing that kind of task:\n",
        );
        let mut used = 0;
        for skill in skills {
            let about = crate::actions::shorten(&skill.about, 160);
            let line = format!(
                "- {}: {about} ({})\n",
                skill.name,
                short_path(home, &skill.file)
            );
            if used + line.len() > SKILLS_ROOM {
                break;
            }
            used += line.len();
            note.push_str(&line);
        }
    }
    note
}

/// The folders at the top of the home folder, the hidden ones left out.
pub fn home_folders(home: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(home)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

/// The computer beyond the screen: its applications, its files, and the
/// files Gesit keeps. Real, or made up for a test, so that a test never
/// starts a program or writes to the user's own settings.
pub enum World {
    Real,
    #[cfg(test)]
    Made {
        home: PathBuf,
        apps: Vec<App>,
        /// What was started or opened, in order.
        opened: std::sync::Mutex<Vec<String>>,
        /// The window in front.
        front: Box<std::sync::Mutex<Option<crate::front::Front>>>,
    },
}

impl World {
    pub fn home(&self) -> PathBuf {
        match self {
            World::Real => config::home(),
            #[cfg(test)]
            World::Made { home, .. } => home.clone(),
        }
    }

    /// The config file, which settings the user asks for by voice go into.
    pub fn config_file(&self) -> PathBuf {
        match self {
            World::Real => config::config_path(),
            #[cfg(test)]
            World::Made { home, .. } => home.join("config.toml"),
        }
    }

    pub fn memory_file(&self) -> PathBuf {
        match self {
            World::Real => crate::memory::path(),
            #[cfg(test)]
            World::Made { home, .. } => home.join("memory.jsonl"),
        }
    }

    /// Everything that is remembered, whatever file it is in.
    pub fn memory(&self) -> crate::memory::Store {
        crate::memory::Store::at(self.memory_file())
    }

    /// An application's name as its menu entry has it, where there is one
    /// that is called the same.
    pub fn name_of(&self, name: &str) -> String {
        let wanted = crate::agent::normalize(name);
        self.apps()
            .into_iter()
            .find(|app| crate::agent::normalize(&app.name) == wanted)
            .map_or_else(|| name.trim().to_string(), |app| app.name)
    }

    /// The window in front, where the system says.
    pub async fn front(&self) -> Option<crate::front::Front> {
        match self {
            World::Real => crate::front::front().await,
            #[cfg(test)]
            World::Made { front, .. } => front.lock().unwrap().clone(),
        }
    }

    /// The system and the desktop.
    pub fn system(&self) -> (String, String) {
        match self {
            World::Real => (crate::os::system_name(), crate::os::desktop_name()),
            #[cfg(test)]
            World::Made { .. } => ("Test Linux 1".into(), "Test Desktop on Wayland".into()),
        }
    }

    /// Today, as `2026-12-16`.
    pub fn today(&self) -> String {
        match self {
            World::Real => today(),
            #[cfg(test)]
            World::Made { .. } => "2026-12-16".into(),
        }
    }

    pub fn apps(&self) -> Vec<App> {
        match self {
            World::Real => apps(),
            #[cfg(test)]
            World::Made { apps, .. } => apps.clone(),
        }
    }

    pub fn skill_dirs(&self) -> Vec<PathBuf> {
        match self {
            World::Real => skill_dirs(),
            #[cfg(test)]
            World::Made { home, .. } => vec![home.join("skills")],
        }
    }

    /// The memory files of the harness in use, when they are to be read.
    pub fn harness_files(&self, config: &config::Config) -> Vec<PathBuf> {
        crate::memory::harness::files(&crate::memory::harness::in_use(config), &self.home())
    }

    /// What of the harness's memory the `read` action may open.
    pub fn harness_readable(&self, config: &config::Config) -> Vec<PathBuf> {
        let home = self.home();
        crate::memory::harness::in_use(config)
            .into_iter()
            .flat_map(|harness| harness.readable(&home))
            .collect()
    }

    /// What grounding finds of this computer, with these screens.
    pub fn look(&self, screens: Vec<crate::actions::ScreenInfo>) -> crate::memory::ground::Seen {
        match self {
            World::Real => {
                crate::memory::ground::look(&self.home(), &self.apps(), self.system(), screens)
            }
            #[cfg(test)]
            World::Made { home, apps, .. } => {
                let (system, desktop) = self.system();
                crate::memory::ground::Seen {
                    system,
                    desktop,
                    screens,
                    apps: apps.iter().map(|app| app.name.clone()).collect(),
                    folders: home_folders(home),
                    ..Default::default()
                }
            }
        }
    }

    /// The vector of a question for the memory, where the embedder makes
    /// one in time. A made-up computer has no embedder.
    pub async fn question_vector(&self, text: &str) -> Option<(String, Vec<f32>)> {
        match self {
            World::Real => crate::memory::vectors::question(text).await,
            #[cfg(test)]
            World::Made { .. } => None,
        }
    }

    /// The microphones the system has.
    pub fn microphones(&self) -> Vec<crate::voice::Source> {
        match self {
            World::Real => crate::mic::sources(),
            #[cfg(test)]
            World::Made { .. } => vec![crate::voice::Source {
                name: "test.mic".into(),
                label: "Desk Microphone".into(),
            }],
        }
    }

    pub fn start(&self, app: &App) -> Result<()> {
        match self {
            World::Real => launch(app),
            #[cfg(test)]
            World::Made { opened, .. } => {
                opened.lock().unwrap().push(format!("app {}", app.name));
                Ok(())
            }
        }
    }

    /// Opens a file, a folder or a web address in what the desktop uses
    /// for it.
    pub fn show(&self, target: &str) -> Result<()> {
        match self {
            World::Real => crate::os::open(Path::new(target))
                .with_context(|| format!("could not open {target}")),
            #[cfg(test)]
            World::Made { opened, .. } => {
                opened.lock().unwrap().push(format!("open {target}"));
                Ok(())
            }
        }
    }

    /// Everything about this computer, read fresh: it is a few folder
    /// listings, and what is installed changes while Gesit runs.
    pub fn note(&self) -> String {
        let home = self.home();
        note(
            &home,
            &self.apps(),
            &home_folders(&home),
            &skills(&self.skill_dirs()),
        )
    }

    /// The time, as the model is told. Empty where the system does not say.
    pub fn time_note(&self) -> String {
        let now = match self {
            World::Real => now(),
            #[cfg(test)]
            World::Made { .. } => Some("Wednesday 16 December 2026, 11:40".to_string()),
        };
        now.map_or_else(String::new, |now| format!("Now: {now}.\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps_named(names: &[&str]) -> Vec<App> {
        names
            .iter()
            .map(|name| App {
                name: name.to_string(),
                file: PathBuf::from(format!("/apps/{name}.desktop")),
            })
            .collect()
    }

    #[test]
    fn an_application_is_found_by_what_people_call_it() {
        let apps = apps_named(&[
            "Discord",
            "Google Chrome",
            "Files",
            "Files Sharing",
            "Visual Studio Code",
            "LibreOffice Writer",
            "OBS Studio",
        ]);
        let found = |wanted: &str| find_app(&apps, wanted).map(|app| app.name.as_str());
        assert_eq!(found("discord"), Some("Discord"));
        assert_eq!(found("Discord."), Some("Discord"));
        assert_eq!(found("chrome"), Some("Google Chrome"));
        assert_eq!(found("google chrome browser"), Some("Google Chrome"));
        assert_eq!(found("files"), Some("Files"));
        assert_eq!(found("vs code"), None);
        assert_eq!(found("visual studio"), Some("Visual Studio Code"));
        assert_eq!(found("writer"), Some("LibreOffice Writer"));
        assert_eq!(found("obsstudio"), Some("OBS Studio"));
        assert_eq!(found("spotify"), None);
        assert_eq!(found("  "), None);
    }

    #[test]
    fn a_written_path_starts_at_home_unless_it_says_otherwise() {
        let home = PathBuf::from("/home/someone");
        let whole = |written: &str| whole_path(&home, written);
        assert_eq!(whole("~"), home);
        assert_eq!(whole("~/Documents/a.txt"), home.join("Documents/a.txt"));
        assert_eq!(whole(" Documents/a.txt "), home.join("Documents/a.txt"));
        assert_eq!(whole("/etc/hostname"), PathBuf::from("/etc/hostname"));
        assert_eq!(short_path(&home, &home.join("x/y.md")), "~/x/y.md");
        assert_eq!(
            short_path(&home, Path::new("/etc/hostname")),
            "/etc/hostname"
        );
    }

    #[test]
    fn a_day_is_counted_from_seconds() {
        assert_eq!(day_of(0), "1970-01-01");
        assert_eq!(day_of(951_782_400), "2000-02-29");
        assert_eq!(day_of(1_798_761_599), "2026-12-31");
        assert_eq!(day_of(1_798_761_600), "2027-01-01");
        assert_eq!(today().len(), 10);
    }

    #[test]
    fn a_windows_path_is_written_the_way_its_programs_take_it() {
        assert_eq!(
            plain_drive(r"\\?\C:\Users\a\x.txt"),
            Some(r"C:\Users\a\x.txt")
        );
        assert_eq!(plain_drive(r"\\?\UNC\server\x"), None);
        assert_eq!(plain_drive(r"C:\x"), None);
        assert_eq!(plain_drive("/home/a"), None);
    }

    #[test]
    fn hidden_places_are_told_apart() {
        assert!(hidden(Path::new(".ssh/id_ed25519")));
        assert!(hidden(Path::new("projects/app/.env")));
        assert!(hidden(Path::new(".config")));
        assert!(!hidden(Path::new("Documents/notes.md")));
        assert!(!hidden(Path::new("a.b/c.d")));
    }

    #[test]
    fn files_are_found_by_name_newest_first_and_hidden_ones_never() {
        let root = std::env::temp_dir().join(format!("gesit-find-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["Documents/Reports", ".secret", "code/node_modules/pkg"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("Documents/Reports/Annual Report 2025.pdf"), "a").unwrap();
        std::fs::write(root.join("Documents/report-draft.md"), "b").unwrap();
        std::fs::write(root.join(".secret/report.txt"), "c").unwrap();
        std::fs::write(root.join("code/node_modules/pkg/report.js"), "d").unwrap();
        let names = |wanted: &str| -> Vec<String> {
            find_in(&root, wanted)
                .iter()
                .map(|path| {
                    let path = path.strip_prefix(&root).unwrap();
                    path.display().to_string().replace('\\', "/")
                })
                .collect()
        };
        let mut reports = names("report");
        reports.sort();
        assert_eq!(
            reports,
            [
                "Documents/Reports",
                "Documents/Reports/Annual Report 2025.pdf",
                "Documents/report-draft.md"
            ]
        );
        assert_eq!(
            names("REPORT annual"),
            ["Documents/Reports/Annual Report 2025.pdf"]
        );
        assert!(names("invoice").is_empty());
        assert!(names("  ").is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_folder_says_what_it_is_about() {
        let home = std::env::temp_dir().join(format!("gesit-about-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let repo = home.join("work");
        for folder in ["src", "node_modules", ".git"] {
            std::fs::create_dir_all(repo.join(folder)).unwrap();
        }
        for (file, text) in [
            ("README.md", "# The move\nMoves the tables."),
            ("src/main.rs", "fn main() {}"),
            ("node_modules/x.js", "no"),
            (".git/config", "no"),
            ("passwords.txt", "hunter2"),
        ] {
            std::fs::write(repo.join(file), text).unwrap();
        }
        let told = about(&home, &repo, 4000).unwrap();
        assert!(told.starts_with("The folder ~/work."), "{told}");
        let name = Path::new("src").join("main.rs");
        assert!(told.contains(name.to_str().unwrap()), "{told}");
        assert!(told.contains("Moves the tables."), "{told}");
        for kept_out in ["x.js", "config", "password", "hunter2", "fn main"] {
            assert!(!told.contains(kept_out), "{told}");
        }
        assert!(about(&home, &repo, 600).unwrap().chars().count() <= 600);
        // A single file is its own text, and an agenda counts where there is
        // no file that says what the folder is.
        std::fs::remove_file(repo.join("README.md")).unwrap();
        std::fs::write(repo.join("agenda.md"), "1. The budget").unwrap();
        assert!(about(&home, &repo, 4000).unwrap().contains("1. The budget"));
        let agenda = repo.join("agenda.md");
        assert_eq!(about(&home, &agenda, 4000).unwrap(), "1. The budget");
        for refused in [
            repo.join(".git"),
            repo.join("passwords.txt"),
            home.join(".."),
        ] {
            assert!(
                about(&home, &refused, 4000).is_err(),
                "{}",
                refused.display()
            );
        }
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn only_text_in_the_open_is_read() {
        let root = std::env::temp_dir().join(format!("gesit-read-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        for dir in [
            "home/sub",
            "home/.ssh",
            "home/.claude/skills/pdf",
            "elsewhere",
        ] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(home.join("note.md"), "hello").unwrap();
        std::fs::write(home.join("sub/.hidden"), "x").unwrap();
        std::fs::write(home.join(".ssh/id_ed25519"), "a key").unwrap();
        std::fs::write(home.join(".claude/skills/pdf/SKILL.md"), "a skill").unwrap();
        std::fs::write(home.join("blob.bin"), [1u8, 0, 2]).unwrap();
        std::fs::write(home.join("long.txt"), "é".repeat(READ_ROOM)).unwrap();
        std::fs::write(root.join("elsewhere/other.txt"), "not yours").unwrap();
        let skills = [home.join(".claude/skills")];
        let reads = |path: &str| read(&home, &whole_path(&home, path), &skills);
        assert_eq!(reads("~/note.md").unwrap(), "hello");
        assert_eq!(reads("note.md").unwrap(), "hello");
        assert!(reads("~/blob.bin").is_err());
        assert!(reads("~/missing.md").is_err());
        let long = reads("~/long.txt").unwrap();
        assert!(
            long.len() < READ_ROOM + 80 && long.contains("(the first"),
            "{}",
            long.len()
        );
        // A folder reads as its listing, hidden names left out.
        assert_eq!(reads("~/sub").unwrap(), "");
        assert!(reads("~").unwrap().ends_with("sub/"));
        assert!(!reads("~").unwrap().contains(".ssh"));
        // Keys and settings are not for reading, however the path is put.
        for secret in [
            "~/.ssh/id_ed25519",
            "~/sub/.hidden",
            "~/sub/../.ssh/id_ed25519",
        ] {
            let refused = reads(secret).unwrap_err().to_string();
            assert!(refused.contains("hidden folder"), "{secret}: {refused}");
        }
        let outside = root.join("elsewhere/other.txt");
        let refused = read(&home, &outside, &skills).unwrap_err().to_string();
        assert!(refused.contains("outside the home folder"), "{refused}");
        // Skills are hidden too, and are the exception that was named.
        assert_eq!(reads("~/.claude/skills/pdf/SKILL.md").unwrap(), "a skill");
        assert!(read(&home, &home.join(".claude/skills/pdf/SKILL.md"), &[]).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn files_that_hold_keys_are_not_read() {
        for name in [
            "server.pem",
            "Vault.kdbx",
            "id_ed25519",
            "passwords.txt",
            "my-passwords 2025.csv",
            "aws_credentials.json",
            "secrets.yaml",
            "recovery-codes.txt",
            "seed phrase.txt",
            "api_key.txt",
        ] {
            assert!(holds_secrets(Path::new(name)), "{name}");
        }
        for name in [
            "id_ed25519.pub",
            "notes.md",
            "Secret Santa.txt",
            "keyboard.txt",
            "key results.md",
            "backup plan.md",
        ] {
            assert!(!holds_secrets(Path::new(name)), "{name}");
        }
        let home = std::env::temp_dir().join(format!("gesit-secret-test-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("tokens.csv"), "a").unwrap();
        std::fs::write(
            home.join("plain.txt"),
            "-----BEGIN OPENSSH PRIVATE KEY-----\nx",
        )
        .unwrap();
        assert!(read(&home, &home.join("tokens.csv"), &[]).is_ok());
        assert!(read(&home, &home.join("plain.txt"), &[]).is_err());
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn a_skill_is_known_by_the_top_of_its_file() {
        let text = "---\nname: pdf\ndescription: \"Work with PDF files\"\n---\n\n# PDF\n";
        assert_eq!(
            skill_header(text),
            Some(("pdf".into(), "Work with PDF files".into()))
        );
        assert_eq!(skill_header("---\ndescription: x\n---\n"), None);
        assert_eq!(skill_header("# No header"), None);

        let root = std::env::temp_dir().join(format!("gesit-skill-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("pdf")).unwrap();
        std::fs::create_dir_all(root.join("empty")).unwrap();
        std::fs::write(root.join("pdf/SKILL.md"), text).unwrap();
        let found = skills(&[root.clone(), root.join("missing")]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "pdf");
        assert_eq!(found[0].file, root.join("pdf/SKILL.md"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_note_names_what_is_there_and_nothing_else() {
        let home = PathBuf::from("/home/someone");
        assert_eq!(note(&home, &[], &[], &[]), "");
        let apps = apps_named(&[
            "Discord",
            "A very long descriptive name of some tool",
            "Zed",
        ]);
        let skills = [Skill {
            name: "pdf".into(),
            about: "Work with PDF files".into(),
            file: home.join(".claude/skills/pdf/SKILL.md"),
        }];
        let text = note(
            &home,
            &apps,
            &["Documents".into(), "Downloads".into()],
            &skills,
        );
        assert!(!text.contains("Now:"), "{text}");
        // Short names first, so they are the ones that fit.
        assert!(
            text.contains("open action): Discord, Zed, A very long"),
            "{text}"
        );
        assert!(text.contains("Folders in the home folder: Documents, Downloads.\n"));
        assert!(text.contains("- pdf: Work with PDF files (~/.claude/skills/pdf/SKILL.md)\n"));
        // More applications than fit are counted, not listed.
        let many: Vec<String> = (0..600).map(|n| format!("Application {n}")).collect();
        let many = apps_named(&many.iter().map(String::as_str).collect::<Vec<_>>());
        let text = note(&home, &many, &[], &[]);
        assert!(
            text.len() < APPS_ROOM + 200 && text.contains("more)"),
            "{}",
            text.len()
        );
    }
}
