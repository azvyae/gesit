//! Any command line agent: the prompt goes in, the reply is read from
//! standard output. One process per turn, so this is the slowest provider.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::{Context, Result, bail};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc::UnboundedSender;

use super::{Part, Role, Turn, snippet};

pub struct Command {
    pub command: Vec<String>,
    /// Where the screenshot file is written and the command is run.
    pub dir: PathBuf,
}

/// The whole conversation as one text prompt. Only the newest image can be
/// passed to a command, so older ones are mentioned and left out.
pub fn flatten(system: &str, turns: &[Turn], image: Option<&Path>) -> String {
    let newest = turns
        .iter()
        .flat_map(|t| &t.parts)
        .filter(|p| p.image().is_some())
        .count();
    let mut seen = 0;
    let mut out = format!("{system}\n");
    for turn in turns {
        out.push_str(if turn.role == Role::User {
            "\n--- USER ---\n"
        } else {
            "\n--- YOUR EARLIER OUTPUT ---\n"
        });
        for part in &turn.parts {
            match part {
                Part::Text(text) => out.push_str(text),
                _ => {
                    seen += 1;
                    match image {
                        Some(path) if seen == newest => {
                            out.push_str(&format!("[image file: {}]", path.display()))
                        }
                        _ => out.push_str("[earlier image left out]"),
                    }
                }
            }
            out.push('\n');
        }
    }
    out.push_str("\n--- YOUR OUTPUT (JSON lines only) ---\n");
    out
}

/// Fills `{prompt}` and `{image}`. Without an image, an argument naming it is
/// dropped together with the flag in front of it. Returns the arguments and
/// whether the prompt still has to go to standard input.
pub fn fill(template: &[String], prompt: &str, image: Option<&Path>) -> (Vec<String>, bool) {
    let mut args: Vec<String> = Vec::new();
    let mut prompt_in_args = false;
    for arg in template {
        if arg.contains("{image}") {
            match image {
                Some(path) => args.push(arg.replace("{image}", &path.to_string_lossy())),
                None => {
                    if args.len() > 1 && args.last().is_some_and(|a| a.starts_with('-')) {
                        args.pop();
                    }
                }
            }
            continue;
        }
        if arg.contains("{prompt}") {
            prompt_in_args = true;
            args.push(arg.replace("{prompt}", prompt));
            continue;
        }
        args.push(arg.clone());
    }
    (args, !prompt_in_args)
}

fn newest_image(turns: &[Turn]) -> Option<(&'static str, &[u8])> {
    turns
        .iter()
        .rev()
        .flat_map(|t| t.parts.iter().rev())
        .find_map(|p| p.image())
        .map(|(media_type, data)| (media_type, data.as_slice()))
}

fn extension(media_type: &str) -> &'static str {
    match media_type {
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "jpg",
    }
}

impl Command {
    pub async fn stream(
        &self,
        system: &str,
        turns: &[Turn],
        out: &UnboundedSender<String>,
    ) -> Result<()> {
        let dir = &self.dir;
        tokio::fs::create_dir_all(dir).await?;
        let image: Option<PathBuf> = match newest_image(turns) {
            Some((media_type, data)) => {
                let path = dir.join(format!("frame.{}", extension(media_type)));
                tokio::fs::write(&path, data).await?;
                Some(path)
            }
            None => None,
        };
        let prompt = flatten(system, turns, image.as_deref());
        let (args, prompt_on_stdin) = fill(&self.command, &prompt, image.as_deref());

        let mut child = crate::os::program(&args[0])
            .args(&args[1..])
            .current_dir(dir)
            .stdin(if prompt_on_stdin {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .with_context(|| format!("could not start {}", args[0]))?;

        if prompt_on_stdin {
            let mut stdin = child.stdin.take().context("no stdin")?;
            // A command that exits without reading its input is judged by
            // its exit status below, not by this write.
            let _ = stdin.write_all(prompt.as_bytes()).await;
            drop(stdin);
        }

        let mut stdout = child.stdout.take().context("no stdout")?;
        let mut stderr = child.stderr.take().context("no stderr")?;
        let errors = tokio::spawn(async move {
            let mut text = String::new();
            let _ = stderr.read_to_string(&mut text).await;
            text
        });

        let mut buf = vec![0u8; 8192];
        let mut pending: Vec<u8> = Vec::new();
        loop {
            let n = stdout.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            pending.extend_from_slice(&buf[..n]);
            // Only pass on complete UTF-8; keep a split character for later.
            let valid = match std::str::from_utf8(&pending) {
                Ok(_) => pending.len(),
                Err(e) => e.valid_up_to(),
            };
            if valid > 0 {
                let text = String::from_utf8_lossy(&pending[..valid]).into_owned();
                pending.drain(..valid);
                if out.send(text).is_err() {
                    return Ok(());
                }
            }
        }

        let status = child.wait().await?;
        if !status.success() {
            let errors = errors.await.unwrap_or_default();
            bail!("{} exited with {status}: {}", args[0], snippet(&errors));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn placeholders_are_filled() {
        let template = strings(&["agent", "run", "-i", "{image}", "{prompt}"]);
        let (args, stdin) = fill(&template, "do it", Some(Path::new("/run/frame.jpg")));
        assert_eq!(
            args,
            strings(&["agent", "run", "-i", "/run/frame.jpg", "do it"])
        );
        assert!(!stdin);
    }

    #[test]
    fn a_missing_image_drops_the_argument_and_its_flag() {
        let template = strings(&["agent", "run", "-i", "{image}", "{prompt}"]);
        let (args, _) = fill(&template, "do it", None);
        assert_eq!(args, strings(&["agent", "run", "do it"]));
    }

    #[test]
    fn without_a_prompt_placeholder_the_prompt_goes_to_stdin() {
        let (args, stdin) = fill(&strings(&["agent", "-"]), "do it", None);
        assert_eq!(args, strings(&["agent", "-"]));
        assert!(stdin);
    }

    #[test]
    fn flatten_names_only_the_newest_image() {
        let turns = vec![
            Turn::user(vec![
                Part::Text("open settings".into()),
                Part::Frame(Arc::new(vec![1])),
            ]),
            Turn::assistant("{\"do\":\"look\"}".into()),
            Turn::user(vec![
                Part::Text("screen now".into()),
                Part::Frame(Arc::new(vec![2])),
            ]),
        ];
        let text = flatten("SYSTEM", &turns, Some(Path::new("/run/frame.jpg")));
        assert!(text.starts_with("SYSTEM\n"));
        assert_eq!(text.matches("[earlier image left out]").count(), 1);
        assert_eq!(text.matches("[image file: /run/frame.jpg]").count(), 1);
        let earlier = text.find("[earlier image left out]").unwrap();
        let newest = text.find("[image file:").unwrap();
        assert!(earlier < newest);
        assert!(text.contains("--- YOUR EARLIER OUTPUT ---\n{\"do\":\"look\"}"));
    }

    #[test]
    fn newest_image_is_the_last_one() {
        let turns = vec![
            Turn::user(vec![Part::Frame(Arc::new(vec![1]))]),
            Turn::user(vec![Part::Image {
                media_type: "image/png",
                data: Arc::new(vec![2]),
            }]),
        ];
        assert_eq!(newest_image(&turns), Some(("image/png", &[2u8][..])));
        assert_eq!(extension("image/png"), "png");
        assert_eq!(extension("image/jpeg"), "jpg");
    }
}
