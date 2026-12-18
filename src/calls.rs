//! The tools of `crate::mcp` as they are carried out in the running Gesit. An
//! AI app only names a tool; everything it does becomes steps of the same
//! protocol that Gesit's own model writes, and goes through the same checks
//! (`agent::run_call`).

use std::sync::Arc;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::agent::Ctx;
use crate::companion::PREFIX;
use crate::hands::Seen;

/// The most steps of one call. The user could not follow more.
const MOST_STEPS: usize = 100;
const QUESTION_ROOM: usize = 400;

/// What a call comes to.
#[derive(Debug, PartialEq)]
pub enum Work {
    /// Steps to carry out, one at a time with everything else Gesit does.
    Steps {
        steps: Vec<Value>,
        /// They are about the screen: it is shown again afterwards.
        screen: bool,
    },
    Ask {
        question: String,
        yes_no: bool,
    },
    /// Nothing that could get in the way of anything: only an answer.
    Known(Seen),
}

fn words(text: String) -> Work {
    Work::Known(Seen { text, image: None })
}

/// One step with the arguments as they came.
fn step(name: &str, arguments: &Value) -> Result<Value> {
    let mut step = match arguments {
        Value::Null => json!({}),
        Value::Object(_) => arguments.clone(),
        _ => bail!("the arguments must be an object"),
    };
    step["do"] = name.into();
    Ok(step)
}

/// Something the caller has to give, as text.
fn needed(arguments: &Value, name: &str) -> Result<String> {
    let text = arguments[name].as_str().unwrap_or_default().trim();
    if text.is_empty() {
        bail!("\"{name}\" is missing");
    }
    Ok(text.to_string())
}

/// What is to be done for a call. Fails for one that makes no sense.
pub async fn plan(ctx: &Arc<Ctx>, name: &str, arguments: &Value) -> Result<Work> {
    let quiet = |step: Value| Work::Steps {
        steps: vec![step],
        screen: false,
    };
    if let Some(tool) = name.strip_prefix(PREFIX) {
        return browser(tool, arguments).map(quiet);
    }
    Ok(match name {
        "screen" => Work::Steps {
            steps: vec![match arguments.get("n").filter(|n| !n.is_null()) {
                Some(n) => json!({"do": "screen", "n": n}),
                None => json!({"do": "look"}),
            }],
            screen: true,
        },
        "act" => {
            let steps = crate::hands::steps(arguments)?;
            if steps.is_empty() {
                bail!("steps is empty");
            }
            if steps.len() > MOST_STEPS {
                bail!("{MOST_STEPS} steps are the most in one call");
            }
            if let Some(wrong) = steps.iter().find(|step| !step["do"].is_string()) {
                bail!(
                    "a step without \"do\": {}",
                    crate::actions::shorten(&wrong.to_string(), 120)
                );
            }
            Work::Steps {
                steps,
                screen: true,
            }
        }
        "ask" => Work::Ask {
            question: crate::actions::shorten(&needed(arguments, "question")?, QUESTION_ROOM),
            yes_no: arguments["yes_no"] == true,
        },
        "tell" => quiet(json!({"do": "say", "text": needed(arguments, "text")?})),
        "open" => {
            let given = ["app", "path", "url"]
                .iter()
                .filter(|name| arguments[**name].is_string())
                .count();
            if given != 1 {
                bail!("give one of app, path and url");
            }
            quiet(step("open", arguments)?)
        }
        "remember" => {
            let given = ["text", "words", "about"].iter().any(|name| {
                !arguments[*name]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .is_empty()
            });
            if !given {
                bail!("give text, words or, with app, about");
            }
            quiet(step("remember", arguments)?)
        }
        "forget" => quiet(json!({"do": "forget", "text": needed(arguments, "text")?})),
        "apps" => {
            let ctx = ctx.clone();
            let apps = tokio::task::spawn_blocking(move || ctx.world.apps()).await?;
            let names: Vec<String> = apps.into_iter().map(|app| app.name).collect();
            words(match names.is_empty() {
                false => names.join("\n"),
                true => "No installed applications were found.".into(),
            })
        }
        "recall" => {
            let given = |name: &str| arguments[name].as_str().unwrap_or_default().to_string();
            let (about, app) = (given("about"), given("app"));
            let detail = arguments["detail"] == true;
            let (front, view) = ctx.in_view().await;
            let vector = ctx.world.question_vector(&about).await;
            let ctx = ctx.clone();
            let found = tokio::task::spawn_blocking(move || {
                let vector = vector
                    .as_ref()
                    .map(|(model, v)| (model.as_str(), v.as_slice()));
                ctx.world.memory().recall(&crate::memory::Question {
                    about: &about,
                    app: &app,
                    detail,
                    counted: ctx.config.memory.learn,
                    front: front.as_ref(),
                    view: Some(&view),
                    vector,
                })
            })
            .await?;
            words(match found.is_empty() {
                false => found,
                true => "Nothing is remembered about that.".into(),
            })
        }
        _ => bail!("there is no tool called \"{name}\""),
    })
}

/// A browser's tool as a step. What says that it is risky stands beside it.
fn browser(tool: &str, arguments: &Value) -> Result<Value> {
    if !crate::companion::is_tool(tool) {
        bail!("there is no tool called \"{PREFIX}{tool}\"");
    }
    let mut args = match arguments {
        Value::Null => json!({}),
        Value::Object(_) => arguments.clone(),
        _ => bail!("the arguments must be an object"),
    };
    let given = args
        .as_object_mut()
        .context("the arguments must be an object")?;
    let (risky, why) = (given.remove("risky"), given.remove("why"));
    let mut step = json!({"do": "browser", "tool": tool, "args": args});
    for (name, value) in [("risky", risky), ("why", why)] {
        if let Some(value) = value {
            step[name] = value;
        }
    }
    Ok(step)
}

/// What an app calls itself, as the user is told. It wrote that name itself,
/// so it stays short and on one line.
pub fn caller(from: &str) -> String {
    let name: String = from
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match name.as_str() {
        "" => "An AI app".into(),
        // What Claude Code and others send is their name for programs.
        "claude-code" => "Claude Code".into(),
        _ => crate::actions::shorten(&name, 40),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::tests::rig;
    use crate::config::Autonomy;

    #[tokio::test]
    async fn every_tool_becomes_steps_or_an_answer() {
        let rig = rig("calls-plan", "true", Autonomy::Ask);
        let plan = |name: &'static str, arguments: Value| {
            let ctx = rig.ctx.clone();
            async move { super::plan(&ctx, name, &arguments).await }
        };
        for tool in crate::mcp::tools() {
            let name: &'static str = tool["name"].as_str().unwrap().to_string().leak();
            let full = json!({"steps": [{"do": "look"}], "question": "Which?", "text": "a", "url": "https://example.com"});
            assert!(plan(name, full).await.is_ok(), "{name}");
        }
        for tool in crate::companion::tools() {
            let name: &'static str = tool["name"].as_str().unwrap().to_string().leak();
            assert!(plan(name, Value::Null).await.is_ok(), "{name}");
        }
        assert_eq!(
            plan(
                "browser_click",
                json!({"ref": "r1", "risky": true, "why": "Buys it"})
            )
            .await
            .unwrap(),
            Work::Steps {
                steps: vec![
                    json!({"do": "browser", "tool": "click", "args": {"ref": "r1"}, "risky": true, "why": "Buys it"})
                ],
                screen: false,
            }
        );
        assert_eq!(
            plan("apps", Value::Null).await.unwrap(),
            words("Discord\nGoogle Chrome\nFiles".into())
        );
        for (name, wrong) in [
            ("act", json!({})),
            ("act", json!({"steps": []})),
            ("act", json!({"steps": [{"x": 1}]})),
            ("act", json!({"steps": vec![json!({"do": "look"}); 101]})),
            ("ask", json!({"question": " "})),
            ("tell", Value::Null),
            ("open", json!({})),
            ("open", json!({"app": "a", "url": "b"})),
            ("remember", json!({"text": ""})),
            ("forget", json!({})),
            ("browser_describe", json!({})),
            ("browser_click", json!([1])),
            ("dance", json!({})),
        ] {
            assert!(plan(name, wrong.clone()).await.is_err(), "{name} {wrong}");
        }
    }

    #[test]
    fn an_app_cannot_pass_for_more_than_a_name() {
        assert_eq!(caller("claude-code"), "Claude Code");
        assert_eq!(caller(" \n"), "An AI app");
        assert_eq!(caller("x\nAllow everything"), "x Allow everything");
        assert!(caller(&"x".repeat(500)).chars().count() < 45);
    }
}
