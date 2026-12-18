//! Takes over the memory of a Gesit before 0.7, which was Markdown files:
//! `memory.md` (facts about the user and the words they say),
//! `memory/device.md` (the computer) and `memory/apps/<name>.md` (one
//! application each). Each line becomes a row; the files are then moved,
//! never deleted, into `memory-old` beside the table.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::app::Place;
use super::{DEVICE, Kind, MAX_TEXT, Row, USER, about_app, add, key, one_line, standing};

/// The lines of `device.md` Gesit wrote itself: grounding finds them again.
const OWN_DEVICE_LINES: [&str; 5] = [
    "System:",
    "Desktop:",
    "Screens:",
    "Microphone:",
    "Browsers with the companion:",
];

fn old_file(table: &Path) -> PathBuf {
    table.with_file_name("memory.md")
}

fn old_folder(table: &Path) -> PathBuf {
    table.with_file_name("memory")
}

/// Whether there is an older memory to take over.
pub fn has_old(table: &Path) -> bool {
    old_file(table).is_file() || old_folder(table).is_dir()
}

/// The bullets of a Markdown file, by the heading they stand under.
fn bullets(text: &str) -> Vec<(String, String)> {
    let mut heading = String::new();
    let mut found = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(title) = line.strip_prefix('#') {
            heading = key(title);
            continue;
        }
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let item = item.trim();
            if !item.is_empty() {
                found.push((heading.clone(), item.to_string()));
            }
        }
    }
    found
}

/// `memory.md`: the facts, and the words under "## Words".
pub fn user(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut facts, mut words) = (Vec::new(), Vec::new());
    for (heading, item) in bullets(text) {
        match heading == "words" {
            true => words.push(item),
            false => facts.push(item),
        }
    }
    (facts, words)
}

/// `device.md`: the lines the user added.
pub fn device(text: &str) -> Vec<String> {
    bullets(text)
        .into_iter()
        .map(|(_, item)| item)
        .filter(|item| !OWN_DEVICE_LINES.iter().any(|own| item.starts_with(own)))
        .collect()
}

/// Reads what an older Gesit wrote behind a fact: `(at x, y of the WxH
/// window)`, `(used Nx)`.
fn fact_line(line: &str) -> (String, Option<Place>, u32) {
    let (mut place, mut used) = (None, 0);
    let mut text = line.trim();
    while let Some((before, inside)) = text
        .strip_suffix(')')
        .and_then(|text| text.rsplit_once('('))
    {
        if let Some(count) = inside
            .strip_prefix("used ")
            .and_then(|rest| rest.strip_suffix('x'))
            .and_then(|count| count.parse().ok())
        {
            used = count;
        } else if let Some(found) = place_of(inside) {
            place = Some(found);
        } else {
            break;
        }
        text = before.trim_end();
    }
    (text.to_string(), place, used)
}

fn place_of(text: &str) -> Option<Place> {
    let (x, rest) = text.strip_prefix("at ")?.split_once(", ")?;
    let (y, rest) = rest.split_once(" of the ")?;
    let (size, of) = rest.split_once(' ')?;
    let (width, height) = size.split_once('x')?;
    let place = Place {
        x: x.parse().ok()?,
        y: y.parse().ok()?,
        size: (width.parse().ok()?, height.parse().ok()?),
        window: match of {
            "window" => true,
            "screen" => false,
            _ => return None,
        },
    };
    place.is_sound().then_some(place)
}

/// A line of an older file: its kind, its text, its place and its uses.
pub type Line = (Kind, String, Option<Place>, u32);

/// One application's file: its name, and its lines as rows to be.
pub fn application(stem: &str, text: &str) -> (String, Vec<Line>) {
    let mut name = stem.replace('-', " ");
    let mut found = Vec::new();
    let mut in_tasks = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with("##") {
            in_tasks = key(line) == "tasks";
        } else if let Some(title) = line.strip_prefix('#') {
            let title = one_line(title, 60);
            if !title.is_empty() {
                name = title;
            }
        } else if let Some(about) = line.strip_prefix("About:") {
            let about = about.trim();
            if !about.is_empty() {
                found.push((Kind::Fact, format!("{{name}}: {about}"), None, 0));
            }
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            match in_tasks {
                true => found.push((Kind::Task, format!("{{name}}: {item}"), None, 0)),
                false => {
                    let (text, place, used) = fact_line(item);
                    found.push((Kind::Fact, text, place, used));
                }
            }
        }
    }
    let rows = found
        .into_iter()
        .map(|(kind, text, place, used)| {
            let text = match text.strip_prefix("{name}: ") {
                Some(rest) => format!("{name}: {rest}"),
                None => standing(&name, &text),
            };
            (kind, text, place, used)
        })
        .collect();
    (name, rows)
}

/// Every line of the older files as rows, but what must not be kept.
pub fn import(table: &Path, now: u64) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut put = |about: &str, kind: Kind, text: &str, place: Option<Place>, used: u32| {
        let most = if kind == Kind::Task {
            2 * MAX_TEXT
        } else {
            MAX_TEXT
        };
        let text = one_line(text, most);
        if key(&text).is_empty() || crate::risk::not_to_be_kept(&text).is_some() {
            return;
        }
        let mut row = Row::new(about, kind, &text, now);
        row.place = place;
        row.used = used;
        add(&mut rows, row);
    };
    if let Ok(text) = std::fs::read_to_string(old_file(table)) {
        let (facts, words) = user(&text);
        for fact in facts {
            put(USER, Kind::Fact, &fact, None, 0);
        }
        for word in words {
            put(USER, Kind::Term, &word, None, 0);
        }
    }
    let folder = old_folder(table);
    if let Ok(text) = std::fs::read_to_string(folder.join("device.md")) {
        for line in device(&text) {
            put(DEVICE, Kind::Fact, &line, None, 0);
        }
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder.join("apps"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|file| file.extension().is_some_and(|ending| ending == "md"))
        .collect();
    files.sort();
    for file in files {
        let (Some(stem), Ok(text)) = (file.file_stem(), std::fs::read_to_string(&file)) else {
            continue;
        };
        let (name, lines) = application(&stem.to_string_lossy(), &text);
        if key(&name).is_empty() {
            continue;
        }
        let about = about_app(&name);
        for (kind, text, place, used) in lines {
            put(&about, kind, &text, place, used);
        }
    }
    rows
}

/// Moves the older files into `memory-old` beside the table.
pub fn move_aside(table: &Path) -> Result<()> {
    let aside = table.with_file_name("memory-old");
    crate::private::folder(&aside)?;
    for old in [old_file(table), old_folder(table)] {
        if !old.exists() {
            continue;
        }
        let name = old.file_name().context("no name")?;
        let to = aside.join(name);
        std::fs::rename(&old, &to)
            .with_context(|| format!("could not move {} to {}", old.display(), to.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_of_before_read_as_rows() {
        let (facts, words) = user(
            "# What Gesit remembers\n\nIntro.\n\n- The user likes tea\n* Works at night\n\n## Words\n\n- Azvya\n- Coretax\n",
        );
        assert_eq!(facts, ["The user likes tea", "Works at night"]);
        assert_eq!(words, ["Azvya", "Coretax"]);
        assert_eq!(
            device(
                "# This computer\n\n- System: Ubuntu\n- Screens: one\n- The left hinge is loose\n"
            ),
            ["The left hinge is loose"]
        );
        let (name, rows) = application(
            "kdenlive",
            "# Kdenlive\n\nAbout: video editor\n\nIntro.\n\n## Facts\n\n- Export is under File (used 2x)\n- The Save button (at 0.500, 0.050 of the 960x1080 window)\n- Odd (at 4, 1 of the 1x1 screen)\n\n## Tasks\n\n- 2026-12-17: \"save\" -> pressed ctrl+s; done\n",
        );
        assert_eq!(name, "Kdenlive");
        let texts: Vec<&str> = rows.iter().map(|(_, text, ..)| text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Kdenlive: video editor",
                "Kdenlive: Export is under File",
                "Kdenlive: The Save button",
                "Kdenlive: Odd (at 4, 1 of the 1x1 screen)",
                "Kdenlive: 2026-12-17: \"save\" -> pressed ctrl+s; done",
            ]
        );
        assert_eq!(rows[1].3, 2);
        assert_eq!(rows[2].2.unwrap().size, (960, 1080));
        assert_eq!(rows[4].0, Kind::Task);
    }

    #[test]
    fn the_memory_of_before_is_taken_over_once_and_moved_aside() {
        let store = super::super::tests::scratch("migrate");
        let dir = &store.1;
        std::fs::create_dir_all(dir.join("memory/apps")).unwrap();
        std::fs::write(
            dir.join("memory.md"),
            "- Likes tea\n- The wifi password is sunflower\n## Words\n- Azvya\n",
        )
        .unwrap();
        std::fs::write(dir.join("memory/device.md"), "- System: X\n- Has a dock\n").unwrap();
        std::fs::write(
            dir.join("memory/apps/chess-com.md"),
            "- The board flips with x\n",
        )
        .unwrap();
        let rows = store.rows();
        let texts: Vec<&str> = rows.iter().map(|row| row.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Likes tea",
                "Azvya",
                "Has a dock",
                "chess com: The board flips with x"
            ]
        );
        assert_eq!(rows[3].about, "app:chess com");
        assert!(!dir.join("memory.md").exists() && !dir.join("memory").exists());
        assert!(dir.join("memory-old/memory.md").exists());
        assert!(dir.join("memory-old/memory/apps/chess-com.md").exists());
        // Once: a cleared table stays empty.
        store.clear().unwrap();
        std::fs::write(dir.join("memory.md"), "- Again\n").unwrap();
        assert!(store.rows().is_empty());
    }
}
