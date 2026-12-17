//! What can be chosen on the Model page: the AI apps that are on this
//! computer, with their versions, and the models each provider offers, as
//! the provider itself lists them.
//!
//! Nothing here starts a session or spends anything: an app is asked for
//! its version and its list of models through its own commands for that,
//! and an API through its list of models.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use super::harness::{self, About, Lists};
use super::{Provider, harness::ask_program};
use crate::config::{Config, ProviderConfig};

/// How long an app may take to tell its version, and its models.
const VERSION_WAIT: Duration = Duration::from_secs(3);
const LIST_WAIT: Duration = Duration::from_secs(20);

/// An AI app somebody may already have on this computer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct App {
    pub name: &'static str,
    bin: &'static str,
    /// Its `[providers.<name>]` table, and what stands in it.
    pub table: &'static str,
    pub kind: &'static str,
    pub cli: Option<&'static str>,
    /// Where its maker says how to install it.
    pub get: &'static str,
    pub about: &'static About,
}

/// The apps Gesit can work with, here or not.
pub fn apps() -> Vec<App> {
    let claude = App {
        name: "Claude Code",
        bin: "claude",
        table: "claude-code",
        kind: "claude-code",
        cli: None,
        get: "https://code.claude.com/docs/en/setup",
        about: &harness::CLAUDE_CODE,
    };
    let others = harness::KNOWN.iter().map(|known| App {
        name: known.name,
        bin: known.bin,
        table: known.id,
        kind: "harness",
        cli: Some(known.id),
        get: known.get,
        about: &known.about,
    });
    std::iter::once(claude).chain(others).collect()
}

impl App {
    /// Whether a provider is this app. One started by a command of the
    /// user's own is not: what it runs is not known.
    pub fn is(&self, provider: &ProviderConfig) -> bool {
        match provider {
            ProviderConfig::ClaudeCode { .. } => self.cli.is_none(),
            ProviderConfig::Harness { cli, command, .. } => {
                command.is_empty() && self.cli == Some(cli.as_str())
            }
            _ => false,
        }
    }

    /// Whether it is on this computer.
    pub fn here(&self, config: Option<&Config>) -> bool {
        crate::setup::find_program(&self.program(config)).is_some()
    }

    /// The program to start for it: the one the settings name, or the one
    /// its maker ships.
    fn program(&self, config: Option<&Config>) -> String {
        config
            .into_iter()
            .flat_map(|config| config.providers.values())
            .filter(|provider| self.is(provider))
            .find_map(|provider| match provider {
                ProviderConfig::ClaudeCode { bin, .. } => Some(bin.clone()),
                ProviderConfig::Harness { bin, .. } => bin.clone(),
                _ => None,
            })
            .unwrap_or_else(|| self.bin.to_string())
    }
}

/// An app as it was found on this computer.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub app: App,
    pub installed: bool,
    /// What it says its version is. None when it does not say in time.
    pub version: Option<String>,
}

/// Looks which apps are here and asks each for its version, all at once.
pub async fn seen(config: Option<&Config>) -> Vec<Seen> {
    let look = |app: App| async move {
        let program = app.program(config);
        let installed = crate::setup::find_program(&program).is_some();
        let version = if installed {
            ask_program(&program, &["--version"], VERSION_WAIT)
                .await
                .ok()
                .and_then(|printed| crate::update::find_version(&printed))
        } else {
            None
        };
        Seen {
            app,
            installed,
            version,
        }
    };
    futures_util::future::join_all(apps().into_iter().map(look)).await
}

/// A model that can be chosen.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    /// What stands in the settings.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The levels of effort it has, where the list tells them.
    pub efforts: Vec<String>,
}

impl Model {
    fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            efforts: Vec::new(),
        }
    }
}

/// What a list of models depends on, as a key to keep it under: the same
/// for two providers that differ only in the model they use.
pub fn source(provider: &ProviderConfig) -> String {
    let parts: Vec<&str> = match provider {
        ProviderConfig::Anthropic {
            base_url,
            api_key_env,
            ..
        } => vec!["anthropic", base_url.as_str(), api_key_env.as_str()],
        ProviderConfig::Openai {
            base_url,
            api_key_env,
            ..
        } => vec![
            "openai",
            base_url.as_str(),
            api_key_env.as_deref().unwrap_or_default(),
        ],
        ProviderConfig::GesitCloud { url } => vec!["gesit-cloud", url.as_str()],
        ProviderConfig::ClaudeCode { .. } => vec!["claude-code"],
        ProviderConfig::Harness {
            cli, bin, command, ..
        } => {
            let mut parts = vec!["harness", cli.as_str(), bin.as_deref().unwrap_or_default()];
            parts.extend(command.iter().map(String::as_str));
            parts
        }
        ProviderConfig::Command { .. } => vec!["command"],
    };
    parts.join("\n")
}

/// The models a provider offers, asked from the provider itself where it
/// can be.
pub async fn models(provider: &ProviderConfig, http: &reqwest::Client) -> Result<Vec<Model>> {
    if let ProviderConfig::Openai {
        base_url,
        api_key_env: None,
        ..
    } = provider
        && !super::is_near(base_url)
    {
        bail!("its key is not set");
    }
    let listed = match provider {
        ProviderConfig::Anthropic { .. } | ProviderConfig::Openai { .. } => {
            match Provider::new(provider, http.clone())? {
                // Newest first, as the API has them.
                Provider::Anthropic(api) => read_api(&api.models().await?),
                Provider::OpenAi(api) => {
                    let mut models = read_api(&api.models().await?);
                    models.sort_by(|a, b| a.id.cmp(&b.id));
                    models
                }
                _ => Vec::new(),
            }
        }
        ProviderConfig::ClaudeCode { .. } => kept(&harness::CLAUDE_CODE),
        ProviderConfig::Harness {
            cli, bin, command, ..
        } => {
            let known = harness::known(cli)
                .filter(|_| command.is_empty())
                .context("Gesit does not know how to ask this agent")?;
            let program = bin.as_deref().unwrap_or(known.bin);
            match ask_app(&known.about, program).await {
                Ok(models) => models,
                // An older version without that command, or one that could
                // not reach its maker.
                Err(_) if !known.about.models.is_empty() => kept(&known.about),
                Err(e) => return Err(e),
            }
        }
        ProviderConfig::GesitCloud { .. } => bail!("Gesit Cloud picks the model itself"),
        ProviderConfig::Command { .. } => bail!("a command has no list of models"),
    };
    if listed.is_empty() {
        bail!("it named no models");
    }
    Ok(listed)
}

/// The list Gesit itself keeps for an app.
fn kept(about: &About) -> Vec<Model> {
    about
        .models
        .iter()
        .map(|(id, name)| Model::new(id, name))
        .collect()
}

async fn ask_app(about: &About, program: &str) -> Result<Vec<Model>> {
    let (args, read): (_, fn(&str) -> Vec<Model>) = match about.lists {
        Lists::Nothing => return Ok(kept(about)),
        Lists::Codex(args) => (args, read_codex),
        Lists::Routes(args) => (args, read_routes),
        Lists::Lines(args) => (args, read_lines),
    };
    let models = read(&ask_program(program, args, LIST_WAIT).await?);
    if models.is_empty() {
        bail!("`{program} {}` named no models", args.join(" "));
    }
    Ok(models)
}

/// Text meant for a terminal, without its colours and cursor moves.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            if c == '\n' || c == '\t' || !c.is_control() {
                out.push(c);
            }
            continue;
        }
        // ESC [ ... letter, or ESC and one more.
        if chars.next() == Some('[') {
            for c in chars.by_ref() {
                if ('@'..='~').contains(&c) {
                    break;
                }
            }
        }
    }
    out
}

/// Reads an API's list: `{"data": [{"id": ...}]}`. Servers of people's own
/// also send a bare list, or one called `models`.
pub fn read_api(answer: &Value) -> Vec<Model> {
    const LEVELS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
    let list = answer["data"]
        .as_array()
        .or_else(|| answer["models"].as_array())
        .or_else(|| answer.as_array());
    let mut models: Vec<Model> = Vec::new();
    for entry in list.into_iter().flatten() {
        let Some(id) = entry["id"].as_str().or_else(|| entry["name"].as_str()) else {
            continue;
        };
        if id.is_empty() || models.iter().any(|model| model.id == id) {
            continue;
        }
        let name = entry["display_name"].as_str().unwrap_or(id);
        let effort = &entry["capabilities"]["effort"];
        models.push(Model {
            efforts: LEVELS
                .iter()
                .filter(|level| effort[**level]["supported"] == true)
                .map(|level| (*level).to_string())
                .collect(),
            ..Model::new(id, name)
        });
    }
    models
}

/// Reads `codex debug models`: its catalogue as JSON, in which some models
/// are marked as not for choosing.
pub fn read_codex(printed: &str) -> Vec<Model> {
    let Ok(catalogue) = serde_json::from_str::<Value>(printed.trim()) else {
        return Vec::new();
    };
    let mut entries: Vec<&Value> = catalogue["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["visibility"].as_str().is_none_or(|v| v == "list"))
        .collect();
    entries.sort_by_key(|entry| entry["priority"].as_i64().unwrap_or(i64::MAX));
    entries
        .into_iter()
        .filter_map(|entry| {
            let id = entry["slug"].as_str().filter(|id| !id.is_empty())?;
            let name = entry["display_name"].as_str().unwrap_or(id);
            Some(Model {
                efforts: entry["supported_reasoning_levels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|level| level["effort"].as_str().map(str::to_string))
                    .collect(),
                ..Model::new(id, name)
            })
        })
        .collect()
}

/// Reads `opencode models`: one `provider/model` on each line.
pub fn read_routes(printed: &str) -> Vec<Model> {
    plain(printed)
        .lines()
        .map(str::trim)
        .filter(|line| line.contains('/') && !line.contains(char::is_whitespace))
        .map(|line| Model::new(line, line))
        .collect()
}

/// Reads a list written for people: one model on each line, with a mark
/// before it or a description in a second column, and maybe a heading.
pub fn read_lines(printed: &str) -> Vec<Model> {
    let mut models: Vec<Model> = Vec::new();
    for line in plain(printed).lines() {
        let line = line.trim();
        let line = line
            .strip_prefix(['-', '*', '\u{2022}', '>'])
            .unwrap_or(line)
            .trim();
        if line.is_empty()
            || line.ends_with([':', '.'])
            || line.to_lowercase().starts_with("available ")
        {
            continue;
        }
        // Columns stand apart by a tab or by two spaces or more.
        let column = line.find('\t').into_iter().chain(line.find("  ")).min();
        let (id, about) = match column {
            Some(at) => (line[..at].trim(), line[at..].trim()),
            None => (line, ""),
        };
        if models.iter().any(|model| model.id == id) {
            continue;
        }
        let name = if about.is_empty() {
            id.to_string()
        } else {
            format!("{id} ({about})")
        };
        models.push(Model::new(id, &name));
    }
    models
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn ids(models: &[Model]) -> Vec<&str> {
        models.iter().map(|model| model.id.as_str()).collect()
    }

    #[test]
    fn an_api_lists_its_models_and_their_levels() {
        let models = read_api(&json!({"data": [
            {"id": "claude-a", "display_name": "Claude A", "capabilities": {"effort": {
                "supported": true, "low": {"supported": true}, "max": {"supported": false},
                "high": {"supported": true},
            }}},
            {"id": "claude-b", "capabilities": null},
            {"id": "claude-b"},
            {"object": "nothing"},
        ]}));
        assert_eq!(ids(&models), ["claude-a", "claude-b"]);
        assert_eq!(models[0].name, "Claude A");
        assert_eq!(models[0].efforts, ["low", "high"]);
        assert_eq!(models[1].name, "claude-b");
        assert!(models[1].efforts.is_empty());
        assert_eq!(ids(&read_api(&json!([{"id": "x"}]))), ["x"]);
        assert_eq!(ids(&read_api(&json!({"models": [{"name": "y"}]}))), ["y"]);
        assert!(read_api(&json!({"error": "no"})).is_empty());
    }

    #[test]
    fn codex_lists_what_may_be_chosen_best_first() {
        let printed = json!({"models": [
            {"slug": "second", "visibility": "list", "priority": 2,
             "supported_reasoning_levels": [{"effort": "low"}, {"effort": "ultra"}]},
            {"slug": "inner", "visibility": "hide", "priority": 0},
            {"slug": "first", "display_name": "First", "visibility": "list", "priority": 1},
        ]})
        .to_string();
        let models = read_codex(&printed);
        assert_eq!(ids(&models), ["first", "second"]);
        assert_eq!(models[0].name, "First");
        assert_eq!(models[1].efforts, ["low", "ultra"]);
        assert!(read_codex("error: unrecognized subcommand").is_empty());
    }

    #[test]
    fn opencode_lists_one_route_on_a_line() {
        let printed = "opencode/free-model\nanthropic/claude-a\n\nStarting up, see a/b\n";
        assert_eq!(
            ids(&read_routes(printed)),
            ["opencode/free-model", "anthropic/claude-a"]
        );
    }

    #[test]
    fn a_list_for_people_is_read_whatever_its_form() {
        let printed = "Available models:\n\n* model-a\n- model-b   The quick one\nmodel-c\tOther\nOrchestrator (Carbon)\nmodel-a\n";
        let models = read_lines(printed);
        assert_eq!(
            ids(&models),
            ["model-a", "model-b", "model-c", "Orchestrator (Carbon)"]
        );
        assert_eq!(models[1].name, "model-b (The quick one)");
        assert!(read_lines("\nPlease sign in first.\n").is_empty());
    }

    #[test]
    fn terminal_colours_are_taken_out() {
        assert_eq!(plain("\u{1b}[1;32mgreen\u{1b}[0m\r\n"), "green\n");
        assert_eq!(plain("plain \u{e9}\ttext"), "plain \u{e9}\ttext");
        assert_eq!(plain("\u{1b}"), "");
    }

    fn provider(table: &str) -> ProviderConfig {
        let text = format!("provider = \"p\"\n[providers.p]\n{table}");
        Config::parse(&text).unwrap().active_provider().clone()
    }

    #[test]
    fn an_app_is_told_from_the_settings() {
        let apps = apps();
        let claude = provider("kind = \"claude-code\"\nmodel = \"opus\"");
        let codex = provider("kind = \"harness\"\ncli = \"codex\"");
        let own = provider("kind = \"harness\"\ncli = \"codex\"\ncommand = [\"mine\"]");
        let named = |provider: &ProviderConfig| {
            apps.iter().find(|app| app.is(provider)).map(|app| app.name)
        };
        assert_eq!(named(&claude), Some("Claude Code"));
        assert_eq!(named(&codex), Some("Codex"));
        assert_eq!(named(&own), None);
        for app in &apps {
            assert!(app.get.starts_with("https://"), "{}", app.name);
            assert!(app.about.update.starts_with(app.bin), "{}", app.name);
        }
    }

    #[test]
    fn the_program_in_the_settings_is_the_one_asked() {
        let text = "provider = \"p\"\n[providers.p]\nkind = \"claude-code\"\nbin = \"/opt/claude\"";
        let config = Config::parse(text).unwrap();
        let apps = apps();
        assert_eq!(apps[0].program(Some(&config)), "/opt/claude");
        assert_eq!(apps[0].program(None), "claude");
        assert_eq!(apps[1].program(Some(&config)), "codex");
    }

    #[test]
    fn a_list_is_kept_for_the_place_it_came_from() {
        let one = provider("kind = \"claude-code\"\nmodel = \"opus\"");
        let two = provider("kind = \"claude-code\"");
        assert_eq!(source(&one), source(&two));
        let here = "kind = \"openai\"\nbase_url = \"http://127.0.0.1:1/v1\"\nmodel = \"m\"";
        let there = "kind = \"openai\"\nbase_url = \"http://127.0.0.1:2/v1\"\nmodel = \"m\"";
        assert_ne!(source(&provider(here)), source(&provider(there)));
    }
}
