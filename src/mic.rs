//! The microphone on Linux: PipeWire's own recorder, which every desktop
//! with PipeWire has, delivering 16 kHz mono as Gesit wants it.

use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::io::AsyncReadExt;

use crate::voice::{FRAME, Input, SAMPLE_RATE, Source};

/// The microphones in what `pw-dump` prints: every node that is a source
/// of sound, by its system name and its description.
pub fn parse_sources(dump: &str) -> Vec<Source> {
    let Ok(serde_json::Value::Array(objects)) = serde_json::from_str(dump) else {
        return Vec::new();
    };
    let mut sources: Vec<Source> = objects
        .iter()
        .filter(|object| object["type"] == "PipeWire:Interface:Node")
        .map(|object| &object["info"]["props"])
        .filter(|props| {
            matches!(
                props["media.class"].as_str(),
                Some("Audio/Source" | "Audio/Source/Virtual" | "Audio/Duplex")
            )
        })
        .filter_map(|props| {
            let name = props["node.name"].as_str()?.to_string();
            let label = props["node.description"]
                .as_str()
                .or(props["node.nick"].as_str())
                .unwrap_or(&name)
                .to_string();
            Some(Source { name, label })
        })
        .collect();
    sources.sort_by(|a, b| a.label.cmp(&b.label));
    sources.dedup_by(|a, b| a.name == b.name);
    sources
}

/// The microphones the system has now.
pub fn sources() -> Vec<Source> {
    std::process::Command::new("pw-dump")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|output| parse_sources(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or_default()
}

/// What `pw-record` is told for an input, besides the format.
pub fn target_args(input: &Input) -> Vec<String> {
    match input {
        // Left to PipeWire, which follows the default when it changes.
        Input::Default => Vec::new(),
        Input::Named(name) => vec!["--target".into(), name.clone()],
        // The monitor of whatever the computer plays through.
        Input::Computer => vec!["-P".into(), "{ stream.capture.sink = true }".into()],
    }
}

pub struct Microphone {
    child: tokio::process::Child,
    stdout: tokio::process::ChildStdout,
}

impl Microphone {
    /// What the computer plays can be heard on this system.
    pub const HEARS_COMPUTER: bool = true;

    /// Says what is missing before anything is opened.
    pub fn check() -> Result<()> {
        if crate::setup::which("pw-record").is_none() {
            bail!("the microphone is read with pw-record, which is missing: install pipewire-bin");
        }
        Ok(())
    }

    pub fn open(input: &Input) -> Result<Self> {
        // A program that listens to the computer is no call: it must not
        // make the desktop turn the music down.
        let role = match input {
            Input::Computer => "Music",
            _ => "Communication",
        };
        let mut child = tokio::process::Command::new("pw-record")
            .args(["--raw", "--format", "s16", "--channels", "1"])
            .args(["--rate", &SAMPLE_RATE.to_string()])
            .args(target_args(input))
            .args(["--latency", "20ms", "--media-role", role, "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .context("could not start pw-record (install pipewire-bin)")?;
        let stdout = child.stdout.take().context("no microphone output")?;
        Ok(Self { child, stdout })
    }

    /// The next frame, or an error when the recorder stopped.
    pub async fn frame(&mut self) -> Result<[i16; FRAME]> {
        let mut bytes = [0u8; FRAME * 2];
        let read = self.stdout.read_exact(&mut bytes);
        match tokio::time::timeout(Duration::from_secs(5), read).await {
            Ok(Ok(_)) => {}
            Ok(Err(_)) => {
                let status = self.child.try_wait().ok().flatten();
                bail!("the microphone recorder stopped ({status:?})");
            }
            Err(_) => bail!("the microphone delivers no audio"),
        }
        let mut frame = [0i16; FRAME];
        for (sample, &pair) in frame.iter_mut().zip(bytes.as_chunks::<2>().0) {
            *sample = i16::from_le_bytes(pair);
        }
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microphones_are_the_sources_among_the_nodes() {
        let dump = r#"[
          {"id": 1, "type": "PipeWire:Interface:Core"},
          {"id": 66, "type": "PipeWire:Interface:Node", "info": {"props": {
            "media.class": "Audio/Sink", "node.name": "alsa_output.speaker", "node.description": "Speaker"}}},
          {"id": 68, "type": "PipeWire:Interface:Node", "info": {"props": {
            "media.class": "Audio/Source", "node.name": "alsa_input.mic1", "node.description": "Digital Microphone"}}},
          {"id": 102, "type": "PipeWire:Interface:Node", "info": {"props": {
            "media.class": "Audio/Source", "node.name": "bluez_input.44", "node.nick": "Buds"}}},
          {"id": 104, "type": "PipeWire:Interface:Node", "info": {"props": {
            "media.class": "Audio/Source", "node.name": "alsa_input.usb"}}},
          {"id": 105, "type": "PipeWire:Interface:Node", "info": {"props": {
            "media.class": "Stream/Input/Audio", "node.name": "pw-record"}}}
        ]"#;
        let found = parse_sources(dump);
        let labels: Vec<&str> = found.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["Buds", "Digital Microphone", "alsa_input.usb"]);
        assert_eq!(found[1].name, "alsa_input.mic1");
        assert!(parse_sources("not json").is_empty());
        assert!(parse_sources("{}").is_empty());
    }

    #[test]
    fn each_input_is_asked_for_in_its_own_way() {
        assert!(target_args(&Input::Default).is_empty());
        assert_eq!(
            target_args(&Input::Named("alsa_input.mic1".into())),
            ["--target", "alsa_input.mic1"]
        );
        assert_eq!(
            target_args(&Input::Computer),
            ["-P", "{ stream.capture.sink = true }"]
        );
    }
}
