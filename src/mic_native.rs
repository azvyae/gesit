//! The microphone on Windows and macOS, through each system's own audio
//! interface. A microphone there delivers what it likes, usually 44.1 or
//! 48 kHz and often two channels, so what it gives is mixed down to one
//! channel and resampled to the 16 kHz the speech models take.

use std::sync::mpsc::{Sender, channel, sync_channel};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use tokio::sync::mpsc;

use crate::resample::{BACKLOG, Sink};
use crate::voice::{FRAME, Input, Source};

/// The microphones the system has now. Here a microphone's name is all
/// there is to know it by.
pub fn sources() -> Vec<Source> {
    let Ok(devices) = cpal::default_host().input_devices() else {
        return Vec::new();
    };
    let mut sources: Vec<Source> = devices
        .filter_map(|device| device.description().ok())
        .map(|about| Source {
            name: about.name().to_string(),
            label: about.name().to_string(),
        })
        .collect();
    sources.sort_by(|a, b| a.label.cmp(&b.label));
    sources.dedup();
    sources
}

pub struct Microphone {
    frames: mpsc::Receiver<[i16; FRAME]>,
    /// Dropping this ends the thread that holds the audio stream.
    _hold: Sender<()>,
}

impl Microphone {
    /// What the computer plays cannot be heard on this system yet.
    pub const HEARS_COMPUTER: bool = false;

    /// Says what is missing before anything is opened. Nothing can be
    /// missing here: the audio interface is part of the system.
    pub fn check() -> Result<()> {
        Ok(())
    }

    pub fn open(input: &Input) -> Result<Self> {
        let input = input.clone();
        let (frames_in, frames) = mpsc::channel(BACKLOG);
        let (hold, held) = channel::<()>();
        let (opened, is_open) = sync_channel(1);
        // The stream may not leave the thread it was made on, so it lives
        // on one of its own until the microphone is dropped.
        std::thread::Builder::new()
            .name("gesit-microphone".into())
            .spawn(move || match stream(&input, frames_in) {
                Ok(stream) => {
                    let _ = opened.send(Ok(()));
                    let _ = held.recv();
                    drop(stream);
                }
                Err(e) => {
                    let _ = opened.send(Err(format!("{e:#}")));
                }
            })
            .context("could not start the microphone thread")?;
        is_open
            .recv_timeout(Duration::from_secs(10))
            .map_err(|_| anyhow!("the microphone did not open"))?
            .map_err(|e| anyhow!("{e}. {}", hint()))?;
        Ok(Self {
            frames,
            _hold: hold,
        })
    }

    /// The next frame, or an error when the microphone stopped.
    pub async fn frame(&mut self) -> Result<[i16; FRAME]> {
        match tokio::time::timeout(Duration::from_secs(5), self.frames.recv()).await {
            Ok(Some(frame)) => Ok(frame),
            Ok(None) => bail!("the microphone stopped"),
            Err(_) => bail!("the microphone delivers no audio. {}", hint()),
        }
    }
}

fn hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "Allow Gesit under System Settings, Privacy & Security, Microphone"
    } else {
        "Check that a microphone is connected and that Windows lets desktop apps use it (Settings, Privacy & security, Microphone)"
    }
}

/// Opens the microphone asked for and starts it.
fn stream(input: &Input, frames: mpsc::Sender<[i16; FRAME]>) -> Result<cpal::Stream> {
    let host = cpal::default_host();
    let device = match input {
        Input::Default => host.default_input_device().context("no microphone found")?,
        Input::Named(name) => host
            .input_devices()
            .map_err(|e| anyhow!("the microphones cannot be listed: {e}"))?
            .find(|device| {
                device
                    .description()
                    .is_ok_and(|about| about.name() == name.as_str())
            })
            .with_context(|| format!("there is no microphone called \"{name}\" now"))?,
        Input::Computer => {
            bail!("hearing what the computer plays is not on this system yet: it works on Linux")
        }
    };
    let supported = device
        .default_input_config()
        .map_err(|e| anyhow!("the microphone names no format: {e}"))?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let sink = Sink::new(config.sample_rate, config.channels, frames);
    let stream = match format {
        SampleFormat::F32 => listen::<f32>(&device, config, sink),
        SampleFormat::I16 => listen::<i16>(&device, config, sink),
        SampleFormat::U16 => listen::<u16>(&device, config, sink),
        SampleFormat::I32 => listen::<i32>(&device, config, sink),
        SampleFormat::I8 => listen::<i8>(&device, config, sink),
        SampleFormat::U8 => listen::<u8>(&device, config, sink),
        other => bail!("the microphone delivers {other} samples, which Gesit cannot read"),
    }
    .map_err(|e| anyhow!("could not open the microphone: {e}"))?;
    stream
        .play()
        .map_err(|e| anyhow!("could not start the microphone: {e}"))?;
    Ok(stream)
}

fn listen<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut sink: Sink,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    device.build_input_stream(
        config,
        move |samples: &[T], _: &cpal::InputCallbackInfo| {
            sink.take(samples.iter().map(|&sample| f32::from_sample(sample)));
        },
        |error| crate::log!("microphone: {error}"),
        None,
    )
}
