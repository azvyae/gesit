//! Changes to the config file made from the settings window. The file is the
//! user's: a change touches one key and leaves every comment, blank line and
//! other key as it was.

use anyhow::{Context, Result, bail};
use toml_edit::{DocumentMut, Item, Table, Value};

use crate::config::{self, Config};

/// What to do with one key.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Text(String),
    Flag(bool),
    Number(f64),
    Remove,
}

impl Change {
    fn value(&self) -> Option<Value> {
        match self {
            Change::Text(text) => Some(Value::from(text.as_str())),
            Change::Flag(flag) => Some(Value::from(*flag)),
            // Whole numbers stay whole: `max_steps = 30`, not `30.0`.
            Change::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => Some(Value::from(*n as i64)),
            Change::Number(n) => Some(Value::from(*n)),
            Change::Remove => None,
        }
    }
}

/// Applies one change to the text of a config. `path` names the key, table
/// by table: `["voice", "model"]`, `["providers", "claude", "model"]`.
pub fn apply(text: &str, path: &[&str], change: &Change) -> Result<String> {
    let mut doc: DocumentMut = text.parse().context("the config is not valid TOML")?;
    let Some((key, tables)) = path.split_last() else {
        bail!("no key was named");
    };
    let mut table: &mut Table = doc.as_table_mut();
    for name in tables {
        if table.get(name).is_none() {
            if *change == Change::Remove {
                return Ok(text.to_string());
            }
            table.insert(name, Item::Table(Table::new()));
        }
        table = table
            .get_mut(name)
            .and_then(Item::as_table_mut)
            .with_context(|| format!("{name} is not a table in the config"))?;
    }
    match change.value() {
        None => {
            table.remove(key);
        }
        Some(mut value) => match table.get_mut(key) {
            // Changed in place, so the key keeps the comments around it.
            Some(item) => {
                if let Some(old) = item.as_value() {
                    *value.decor_mut() = old.decor().clone();
                }
                *item = Item::Value(value);
            }
            None => {
                table.insert(key, Item::Value(value));
            }
        },
    }
    Ok(doc.to_string())
}

/// Applies changes to the config file. Nothing is written unless the result
/// is a config Gesit accepts, and the file is replaced in one step.
pub fn save(changes: &[(&[&str], Change)]) -> Result<Config> {
    save_to(&config::config_path(), changes)
}

/// The same for a config file somewhere else.
pub fn save_to(path: &std::path::Path, changes: &[(&[&str], Change)]) -> Result<Config> {
    let mut text = std::fs::read_to_string(path)
        .with_context(|| format!("could not read {}", path.display()))?;
    for (key, change) in changes {
        text = apply(&text, key, change)?;
    }
    let config = Config::parse(&text)?;
    let partial = path.with_extension("toml.part");
    crate::private::write(&partial, &text)?;
    std::fs::rename(&partial, path)
        .with_context(|| format!("could not replace {}", path.display()))?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"# My config.
provider = "claude-code"

[providers.claude-code]
kind = "claude-code"
model = "claude-sonnet-5-5"   # the quick one
effort = "low"

[voice]
# stt_base_url = "https://api.openai.com/v1"
language = ""          # empty detects it
threshold = 0.015
"#;

    #[test]
    fn a_change_touches_one_value_and_keeps_the_comments() {
        let text = apply(
            CONFIG,
            &["providers", "claude-code", "model"],
            &Change::Text("claude-opus-5-5".into()),
        )
        .unwrap();
        assert_eq!(
            text,
            CONFIG.replace("claude-sonnet-5-5", "claude-opus-5-5"),
            "only the value changes"
        );
        let text = apply(CONFIG, &["voice", "language"], &Change::Text("id".into())).unwrap();
        assert!(
            text.contains("language = \"id\"          # empty detects it"),
            "{text}"
        );
        assert!(text.contains("# stt_base_url"), "{text}");
    }

    #[test]
    fn the_embedder_is_written_like_any_router_key() {
        let text = apply(CONFIG, &["router", "kind"], &Change::Text("embed".into())).unwrap();
        let text = apply(
            &text,
            &["router", "embedder"],
            &Change::Text("clap2-small".into()),
        )
        .unwrap();
        let config = Config::parse(&text).unwrap();
        assert_eq!(config.router.kind, crate::config::RouterKind::Embed);
        assert_eq!(config.router.embedder, "clap2-small");
        let wrong = apply(
            CONFIG,
            &["router", "embedder"],
            &Change::Text("clap3".into()),
        )
        .unwrap();
        assert!(Config::parse(&wrong).is_err());
    }

    #[test]
    fn a_new_key_lands_in_its_table_and_a_new_table_is_created() {
        let text = apply(CONFIG, &["voice", "engine"], &Change::Text("qwen".into())).unwrap();
        let config = Config::parse(&text).unwrap();
        assert_eq!(config.voice.engine(), crate::config::Engine::Qwen);
        assert!(text.starts_with("# My config.\n"), "{text}");

        let text = apply(CONFIG, &["app", "close_to_tray"], &Change::Flag(false)).unwrap();
        assert!(text.contains("[app]\nclose_to_tray = false"), "{text}");
        assert!(!Config::parse(&text).unwrap().app.close_to_tray);
    }

    #[test]
    fn numbers_are_written_the_way_people_write_them() {
        let text = apply(CONFIG, &["voice", "threshold"], &Change::Number(0.02)).unwrap();
        assert!(text.contains("threshold = 0.02\n"), "{text}");
        let text = apply(CONFIG, &["agent", "max_steps"], &Change::Number(40.0)).unwrap();
        assert!(text.contains("max_steps = 40\n"), "{text}");
    }

    #[test]
    fn removing_a_key_removes_only_that_key() {
        let text = apply(
            CONFIG,
            &["providers", "claude-code", "effort"],
            &Change::Remove,
        )
        .unwrap();
        assert!(!text.contains("effort"), "{text}");
        assert!(
            text.contains("model = \"claude-sonnet-5-5\"   # the quick one"),
            "{text}"
        );
        // Removing what is not there changes nothing.
        assert_eq!(
            apply(CONFIG, &["app", "overlay"], &Change::Remove).unwrap(),
            CONFIG
        );
    }

    #[test]
    fn a_value_where_a_table_is_expected_is_an_error() {
        let error = apply(CONFIG, &["provider", "x"], &Change::Flag(true)).unwrap_err();
        assert!(format!("{error:#}").contains("not a table"), "{error:#}");
    }
}
