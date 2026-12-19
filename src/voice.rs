//! Voice input: the microphone (`mic.rs`, or `mic_native.rs` on Windows and
//! macOS) is read as raw audio, a small detector finds
//! where speech starts, pauses and ends, and speech to text (`stt.rs`) turns
//! each utterance into a request.
//!
//! The head start: a short pause (`speculate_ms`) already sends the audio to
//! be transcribed and the request to the model, long before the longer
//! silence (`silence_ms`) proves the user has finished. If they speak again
//! the guess is thrown away; if they do not, the answer is already on its way.

use anyhow::{Context, Result, bail};

use crate::config::Voice;
use crate::live::Clip;

pub const SAMPLE_RATE: u32 = 16_000;
/// Samples per detector frame: 20 ms.
pub const FRAME: usize = 320;
pub const FRAME_MS: u64 = 20;
/// Audio kept from before speech was detected, so the first sound is not
/// cut: half a second, because a word's soft beginning can sit under the
/// room's noise well before the detector hears the word.
const PRE_ROLL_FRAMES: usize = 25;
/// Voiced frames needed to call it speech.
const START_FRAMES: u32 = 3;
/// Speech shorter than this is a click or a cough. "Yes", "stop" and "up"
/// are not: of 60 recordings of one short word by as many people, 300 ms
/// here lost half.
const MIN_SPEECH_MS: u64 = 160;
/// The same while live commands are on, where a short word is expected.
pub const MIN_WORD_MS: u64 = 80;
/// The silence after which a live command is looked for. The stop inside a
/// word is shorter, and where it is not the word is looked at again whole.
const WORD_PAUSE_MS: u64 = 100;
/// While live commands are on, speech that does not pause is looked at this
/// often, and only the newest stretch of it: a show playing in the room can
/// keep the pause away for as long as it likes.
const LOOK_EVERY_MS: u64 = 350;
/// The same in streaming mode (`voice.streaming`), with or without live
/// commands, where the words of each look may act at once: every frame, no
/// timer. Up to `clauses::LOOKS_AT_ONCE` looks are made out at once; one that
/// comes while that many are under way waits, the newest in place of the
/// one before, and starts the moment one ends.
const STREAMING_LOOK_EVERY_MS: u64 = FRAME_MS;
const LOOK_BACK_MS: u64 = 2_500;

/// How often speech that does not pause is looked at.
pub fn look_every_ms(streaming: bool) -> u64 {
    if streaming {
        STREAMING_LOOK_EVERY_MS
    } else {
        LOOK_EVERY_MS
    }
}
/// The silences of quick listening.
const FAST_SPECULATE_MS: u64 = 120;
const FAST_SILENCE_MS: u64 = 400;
const MAX_UTTERANCE_MS: u64 = 30_000;
/// The longest silence waited through for somebody who has not finished.
const MAX_PATIENCE_MS: u64 = 3_000;
/// Captions: a shorter silence ends a piece, a piece that has run this long
/// ends at the next breath, and none runs longer than the last number.
const CAPTION_SILENCE_MS: u64 = 400;
const CAPTION_BREATH_AFTER_MS: u64 = 5_000;
const CAPTION_BREATH_MS: u64 = 140;
const CAPTION_MAX_MS: u64 = 10_000;
/// Speech has to be this many times the room's own noise. On a microphone
/// with a steady hiss three times the fixed threshold, no frame of 15
/// seconds of hiss came above 2.2 times its floor.
const ABOVE_NOISE: f32 = 3.0;
/// Once somebody is speaking, their quieter syllables count too: a little
/// less above the noise is enough to keep the utterance going. Still above
/// every frame of that hiss.
const STILL_ABOVE_NOISE: f32 = 2.5;
/// Frames averaged before the quietest moment is looked for: 40 ms. Short
/// enough to fit in the gaps inside words, so that speech without a breath
/// in it does not pass for the room, and long enough that one lucky quiet
/// frame does not either.
const FLOOR_SMOOTH_FRAMES: usize = 2;
/// The noise floor remembers the quietest moment of each half second...
const FLOOR_BLOCK_FRAMES: usize = 25;
/// ...for this many of them: 5 seconds.
const FLOOR_BLOCKS: usize = 10;

/// A place sound can be listened to.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    /// What the system calls it, and what the config holds.
    pub name: String,
    /// What a person calls it.
    pub label: String,
}

/// What to listen to.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// The microphone the system has as its default, whichever that is.
    Default,
    /// One microphone, by its system name.
    Named(String),
    /// What the computer itself is playing.
    Computer,
}

impl Input {
    /// The microphone the settings name.
    pub fn microphone(voice: &Voice) -> Self {
        match voice.microphone.trim() {
            "" => Input::Default,
            name => Input::Named(name.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum VadEvent {
    /// Speech began.
    Started,
    /// A short silence: the utterance so far, for a speculative start.
    Paused(Vec<i16>),
    /// Speech continued after a pause: the speculative start was wrong.
    Resumed,
    /// The utterance is over. `changed_since_pause` is false when nothing
    /// but silence followed the last pause, so its transcript still stands.
    Ended {
        audio: Vec<i16>,
        changed_since_pause: bool,
    },
    /// It was over before it was long enough to be speech.
    Dropped,
    /// Live commands or streaming are on and the voice goes on without a
    /// pause: the newest of it, to look at all the same.
    Going(Vec<i16>),
}

/// How long to wait before what was said counts as said.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Manner {
    /// As the settings say.
    #[default]
    Settings,
    /// Shorter silences: quicker, and a long pause for thought splits a
    /// request in two.
    Fast,
    /// Live commands: the shortest pause is enough to look for one, and the
    /// silence that ends everything else stays what it was.
    Words,
}

#[derive(Clone, PartialEq)]
enum Phase {
    Idle,
    Speaking,
    Paused,
}

/// The room's own noise: the quietest moment of the last few seconds.
/// Speech has short gaps between and inside its words, where the level
/// falls back to the room's; a fan, a hiss or a hum has no louder part to
/// fall back from. So this follows the noise whether or not somebody is
/// speaking, and a noise louder than the fixed threshold cannot pass for
/// speech that never ends.
#[derive(Clone)]
struct NoiseFloor {
    /// The last few frame levels, to average.
    recent: [f32; FLOOR_SMOOTH_FRAMES],
    seen: usize,
    /// The quietest average of the half second in progress.
    current: f32,
    current_frames: usize,
    /// The quietest average of each finished half second, oldest first.
    blocks: [f32; FLOOR_BLOCKS],
    blocks_kept: usize,
}

impl NoiseFloor {
    fn new() -> Self {
        Self {
            recent: [0.0; FLOOR_SMOOTH_FRAMES],
            seen: 0,
            current: f32::INFINITY,
            current_frames: 0,
            blocks: [f32::INFINITY; FLOOR_BLOCKS],
            blocks_kept: 0,
        }
    }

    /// Takes one frame's level and returns the floor, or nothing while too
    /// little has been heard to tell.
    fn feed(&mut self, level: f32) -> Option<f32> {
        self.recent[self.seen % FLOOR_SMOOTH_FRAMES] = level;
        self.seen += 1;
        if self.seen < FLOOR_SMOOTH_FRAMES {
            return None;
        }
        let average = self.recent.iter().sum::<f32>() / FLOOR_SMOOTH_FRAMES as f32;
        self.current = self.current.min(average);
        self.current_frames += 1;
        let floor = self.blocks[..self.blocks_kept]
            .iter()
            .fold(self.current, |quietest, &block| quietest.min(block));
        if self.current_frames == FLOOR_BLOCK_FRAMES {
            if self.blocks_kept == FLOOR_BLOCKS {
                self.blocks.rotate_left(1);
                self.blocks_kept -= 1;
            }
            self.blocks[self.blocks_kept] = self.current;
            self.blocks_kept += 1;
            self.current = f32::INFINITY;
            self.current_frames = 0;
        }
        Some(floor)
    }
}

/// Energy-based speech detection over 20 ms frames.
#[derive(Clone)]
pub struct Vad {
    threshold: f32,
    speculate_frames: u64,
    silence_frames: u64,
    /// What the settings say of the two, and of guessing at all.
    settings: (u64, u64),
    manner: Manner,
    /// Samples heard since the microphone opened.
    clock: u64,
    /// The longest one utterance may get before it is cut.
    max_ms: u64,
    /// For captions: once an utterance is this long (ms), a gap of this
    /// many frames ends it, so a speaker who never stops still gets
    /// captions a sentence at a time.
    breath: Option<(u64, u64)>,
    phase: Phase,
    noise: NoiseFloor,
    pre_roll: Vec<i16>,
    audio: Vec<i16>,
    voiced_run: u32,
    /// Where the voice was heard in this utterance: the end of each frame.
    voiced: Vec<u64>,
    silent_run: u64,
    paused_once: bool,
    voiced_since_pause: bool,
    /// For the pause in progress: the frames of silence to wait for instead
    /// of `silence_frames`, because the user has not finished.
    patience: Option<u64>,
    /// Where speech was last handed over without its end.
    looked: u64,
    /// How often that is done ([`look_every_ms`]).
    look_every: u64,
    /// Streaming mode: speech that does not pause is looked at whether or
    /// not live commands are on.
    streaming: bool,
}

/// How long something was said for: from the first place the voice was heard
/// to the last.
pub fn span_ms(voiced: &[u64]) -> u64 {
    match (voiced.first(), voiced.last()) {
        (Some(first), Some(last)) => (last - first) * 1000 / SAMPLE_RATE as u64 + FRAME_MS,
        _ => 0,
    }
}

/// This much time, in samples.
const fn samples(ms: u64) -> u64 {
    ms * SAMPLE_RATE as u64 / 1000
}

/// The silence waited for, in frames, when the user has not finished: twice
/// the usual one within reason, and never less than that.
fn patience(silence_frames: u64) -> u64 {
    (silence_frames * 2)
        .min(MAX_PATIENCE_MS / FRAME_MS)
        .max(silence_frames)
}

pub fn rms(frame: &[i16]) -> f32 {
    if frame.is_empty() {
        return 0.0;
    }
    let sum: f64 = frame.iter().map(|&s| (s as f64 / 32768.0).powi(2)).sum();
    (sum / frame.len() as f64).sqrt() as f32
}

impl Vad {
    pub fn new(config: &Voice) -> Self {
        let speculate_frames = if config.speculate {
            config.speculate_ms / FRAME_MS
        } else {
            u64::MAX
        };
        let silence_frames = (config.silence_ms / FRAME_MS).max(1);
        Self {
            threshold: config.threshold,
            speculate_frames,
            silence_frames,
            settings: (speculate_frames, silence_frames),
            manner: Manner::Settings,
            clock: 0,
            max_ms: MAX_UTTERANCE_MS,
            breath: None,
            phase: Phase::Idle,
            noise: NoiseFloor::new(),
            pre_roll: Vec::new(),
            audio: Vec::new(),
            voiced_run: 0,
            voiced: Vec::new(),
            silent_run: 0,
            paused_once: false,
            voiced_since_pause: false,
            patience: None,
            looked: 0,
            look_every: samples(look_every_ms(config.streaming)),
            streaming: config.streaming,
        }
    }

    /// A detector for speech that is written down, not acted on: what the
    /// computer plays. Nothing is guessed at a pause, and the pieces are
    /// short, because a caption is of use only while it is being said.
    pub fn captions(config: &Voice) -> Self {
        Self {
            speculate_frames: u64::MAX,
            silence_frames: CAPTION_SILENCE_MS / FRAME_MS,
            max_ms: CAPTION_MAX_MS,
            breath: Some((CAPTION_BREATH_AFTER_MS, CAPTION_BREATH_MS / FRAME_MS)),
            // What the computer says is never acted on.
            streaming: false,
            ..Self::new(config)
        }
    }

    /// Speech has started and has not ended yet.
    pub fn in_speech(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// Changes how long silences are waited for. Between utterances only:
    /// one that has begun ends as it began.
    pub fn set_manner(&mut self, manner: Manner) {
        if self.manner == manner || self.in_speech() {
            return;
        }
        self.manner = manner;
        let (speculate, silence) = self.settings;
        (self.speculate_frames, self.silence_frames) = match manner {
            Manner::Settings => (speculate, silence),
            Manner::Fast if speculate == u64::MAX => {
                (speculate, silence.min(FAST_SILENCE_MS / FRAME_MS))
            }
            Manner::Fast => (
                speculate.min(FAST_SPECULATE_MS / FRAME_MS),
                silence.min(FAST_SILENCE_MS / FRAME_MS),
            ),
            Manner::Words => (WORD_PAUSE_MS / FRAME_MS, silence),
        };
    }

    pub fn manner(&self) -> Manner {
        self.manner
    }

    /// `audio`, which was just handed over, with its place in time.
    pub fn clip(&self, audio: Vec<i16>) -> Clip {
        let start = self.clock.saturating_sub(audio.len() as u64);
        Clip {
            audio,
            end: self.clock,
            voiced: self
                .voiced
                .iter()
                .copied()
                .filter(|&at| at > start)
                .collect(),
            done: Vec::new(),
        }
    }

    /// How long was spoken in the last utterance, from its first sound to
    /// its last. Known until the next one begins.
    pub fn spoken_ms(&self) -> u64 {
        span_ms(&self.voiced)
    }

    /// How long the voice was heard in the utterance so far.
    pub fn voiced_ms(&self) -> u64 {
        self.voiced.len() as u64 * FRAME_MS
    }

    /// Where the voice of the utterance in progress began, in samples since
    /// the microphone was opened.
    pub fn began(&self) -> u64 {
        self.voiced
            .first()
            .map_or(self.clock, |&end| end.saturating_sub(FRAME as u64))
    }

    /// Where the microphone is now, in samples since it was opened.
    pub fn place(&self) -> u64 {
        self.clock
    }

    /// Everything up to this place was a live command and has been acted
    /// on: what follows is a new utterance.
    pub fn consume(&mut self, upto: u64) {
        let keep = self.clock.saturating_sub(upto) as usize;
        let held = if self.in_speech() {
            &mut self.audio
        } else {
            &mut self.pre_roll
        };
        let cut = held.len().saturating_sub(keep);
        held.drain(..cut);
        if !self.in_speech() {
            return;
        }
        self.voiced.retain(|&at| at > upto);
        if self.voiced.is_empty() {
            self.pre_roll = std::mem::take(&mut self.audio);
            self.reset();
        }
    }

    /// Where the voice was heard stays until the next utterance, for
    /// [`Vad::clip`] to tell.
    fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.audio.clear();
        self.voiced_run = 0;
        self.silent_run = 0;
        self.paused_once = false;
        self.voiced_since_pause = false;
        self.patience = None;
    }

    /// The utterance is over. Too short to be a request, what was shown for
    /// it has to be taken back.
    fn end(&mut self) -> VadEvent {
        let spoke_enough = self.voiced_ms() >= MIN_SPEECH_MS;
        let changed_since_pause = !self.paused_once || self.voiced_since_pause;
        let audio = std::mem::take(&mut self.audio);
        self.reset();
        if !spoke_enough {
            return VadEvent::Dropped;
        }
        VadEvent::Ended {
            audio,
            changed_since_pause,
        }
    }

    /// Somebody who knows better than the silence says whether the user has
    /// finished, in the pause that was just reported. If so the utterance
    /// ends now; if not, a longer silence than usual is waited for. Ignored
    /// when that pause is over, and with live commands on.
    pub fn judged(&mut self, finished: bool) -> Option<VadEvent> {
        if self.phase != Phase::Paused || self.manner == Manner::Words {
            return None;
        }
        if finished {
            return Some(self.end());
        }
        self.patience = Some(patience(self.silence_frames));
        None
    }

    /// Feeds one 20 ms frame; returns what it meant, if anything.
    pub fn feed(&mut self, frame: &[i16]) -> Option<VadEvent> {
        self.hear(frame, None)
    }

    /// The same where something else can tell whether there is a voice in
    /// the frame. Without its word the level decides. The room's noise is
    /// followed either way, so that the level can take over at any time.
    pub fn hear(&mut self, frame: &[i16], voiced: Option<bool>) -> Option<VadEvent> {
        let level = rms(frame);
        // Speech must stand clearly above the room's own noise, and nothing
        // counts as speech in the first moment, before the room is known.
        let above = if self.phase == Phase::Idle {
            ABOVE_NOISE
        } else {
            STILL_ABOVE_NOISE
        };
        let loud = self
            .noise
            .feed(level)
            .is_some_and(|floor| level > self.threshold.max(floor * above));
        let voiced = voiced.unwrap_or(loud);
        self.clock += frame.len() as u64;

        match self.phase {
            Phase::Idle => {
                self.pre_roll.extend_from_slice(frame);
                let keep = PRE_ROLL_FRAMES * FRAME;
                if self.pre_roll.len() > keep {
                    let extra = self.pre_roll.len() - keep;
                    self.pre_roll.drain(..extra);
                }
                self.voiced_run = if voiced { self.voiced_run + 1 } else { 0 };
                if self.voiced_run >= START_FRAMES {
                    self.phase = Phase::Speaking;
                    self.audio = std::mem::take(&mut self.pre_roll);
                    self.voiced = (0..self.voiced_run as u64)
                        .rev()
                        .map(|back| self.clock - back * FRAME as u64)
                        .collect();
                    self.silent_run = 0;
                    self.looked = self.clock;
                    return Some(VadEvent::Started);
                }
                None
            }
            Phase::Speaking | Phase::Paused => {
                self.audio.extend_from_slice(frame);
                if voiced {
                    self.voiced.push(self.clock);
                    self.silent_run = 0;
                    self.patience = None;
                    self.voiced_since_pause = true;
                    if self.phase == Phase::Paused {
                        self.phase = Phase::Speaking;
                        self.looked = self.clock;
                        return Some(VadEvent::Resumed);
                    }
                } else {
                    self.silent_run += 1;
                }

                let least = if self.manner == Manner::Words {
                    MIN_WORD_MS
                } else {
                    MIN_SPEECH_MS
                };
                let length = self.audio.len() as u64 * 1000 / SAMPLE_RATE as u64;
                let too_long = length >= self.max_ms;
                let breath = self
                    .breath
                    .is_some_and(|(after, gap)| length >= after && self.silent_run >= gap);
                let silence = self.patience.unwrap_or(self.silence_frames);
                if self.silent_run >= silence || too_long || breath {
                    return Some(self.end());
                }
                if self.phase == Phase::Speaking
                    && self.silent_run == self.speculate_frames
                    && self.voiced_ms() >= least
                {
                    self.phase = Phase::Paused;
                    self.paused_once = true;
                    self.voiced_since_pause = false;
                    return Some(VadEvent::Paused(self.audio.clone()));
                }
                let due = self.clock - self.looked >= self.look_every;
                if (self.manner == Manner::Words || self.streaming)
                    && self.phase == Phase::Speaking
                    && due
                    && self.voiced_ms() >= MIN_WORD_MS
                {
                    self.looked = self.clock;
                    let newest = samples(LOOK_BACK_MS) as usize;
                    let from = self.audio.len().saturating_sub(newest);
                    return Some(VadEvent::Going(self.audio[from..].to_vec()));
                }
                None
            }
        }
    }
}

/// 16-bit mono PCM as a WAV file.
pub fn wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // bytes per second
    out.extend_from_slice(&2u16.to_le_bytes()); // bytes per sample
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

/// Reads a WAV file as the audio Gesit works with: 16 kHz, mono, 16 bit.
pub fn parse_wav(bytes: &[u8]) -> Result<Vec<i16>> {
    const HINT: &str = "convert it with: ffmpeg -i in.wav -ar 16000 -ac 1 -c:a pcm_s16le out.wav";
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        bail!("not a WAV file");
    }
    let (mut at, mut format_ok) = (12, false);
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32::from_le_bytes([bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]])
            as usize;
        let body = &bytes[at + 8..bytes.len().min(at + 8 + size)];
        match id {
            b"fmt " if body.len() >= 16 => {
                let field = |i: usize| u16::from_le_bytes([body[i], body[i + 1]]);
                let rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
                if (field(0), field(2), rate, field(14)) != (1, 1, SAMPLE_RATE, 16) {
                    bail!("the WAV must be 16 kHz, mono, 16 bit; {HINT}");
                }
                format_ok = true;
            }
            b"data" if format_ok => {
                return Ok(body
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&pair| i16::from_le_bytes(pair))
                    .collect());
            }
            _ => {}
        }
        // Chunks are padded to an even length.
        at += 8 + size + (size & 1);
    }
    bail!("the WAV has no audio; {HINT}")
}

/// An OpenAI-compatible speech-to-text server: the one Gesit runs for
/// Parakeet.
pub struct Endpoint<'a> {
    /// The base URL, up to and including `/v1`.
    pub base: &'a str,
    pub model: &'a str,
    /// ISO 639-1 code; empty lets the server detect the language.
    pub language: &'a str,
    /// Names and terms to expect, as the OpenAI API's `prompt`. Empty
    /// sends none.
    pub prompt: &'a str,
    pub key: Option<&'a str>,
}

impl Endpoint<'_> {
    pub fn url(&self) -> String {
        format!("{}/audio/transcriptions", self.base.trim_end_matches('/'))
    }

    pub async fn transcribe(&self, http: &reqwest::Client, samples: &[i16]) -> Result<String> {
        let file = reqwest::multipart::Part::bytes(wav(samples))
            .file_name("speech.wav")
            .mime_str("audio/wav")?;
        let mut form = reqwest::multipart::Form::new()
            .text("model", self.model.to_string())
            .text("response_format", "json")
            .part("file", file);
        if !self.language.is_empty() {
            form = form.text("language", self.language.to_string());
        }
        if !self.prompt.is_empty() {
            form = form.text("prompt", self.prompt.to_string());
        }
        let mut request = http.post(self.url()).multipart(form);
        if let Some(key) = self.key {
            crate::providers::guard_key(self.base)?;
            request = request.bearer_auth(key);
        }
        let response = request
            .send()
            .await
            .context("could not reach the speech-to-text endpoint")?;
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        if !status.is_success() {
            bail!(
                "speech-to-text returned {status}: {}",
                crate::actions::shorten(body.trim(), 300)
            );
        }
        let value: serde_json::Value =
            serde_json::from_str(&body).context("speech-to-text sent no JSON")?;
        Ok(value["text"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Voice {
        Voice {
            silence_ms: 700,
            speculate_ms: 240,
            speculate: true,
            threshold: 0.015,
            ..Voice::default()
        }
    }

    fn loud() -> Vec<i16> {
        // A square wave well above the threshold.
        (0..FRAME)
            .map(|i| if i % 40 < 20 { 6000 } else { -6000 })
            .collect()
    }

    fn quiet() -> Vec<i16> {
        vec![30; FRAME]
    }

    /// Feeds `count` frames and returns every event they produced.
    fn feed(vad: &mut Vad, frame: &[i16], count: usize) -> Vec<VadEvent> {
        (0..count).filter_map(|_| vad.feed(frame)).collect()
    }

    fn kinds(events: &[VadEvent]) -> Vec<&'static str> {
        events
            .iter()
            .map(|e| match e {
                VadEvent::Started => "started",
                VadEvent::Paused(_) => "paused",
                VadEvent::Resumed => "resumed",
                VadEvent::Ended { .. } => "ended",
                VadEvent::Dropped => "dropped",
                VadEvent::Going(_) => "going",
            })
            .collect()
    }

    #[test]
    fn rms_of_silence_and_full_scale() {
        assert_eq!(rms(&[0; 320]), 0.0);
        assert!((rms(&[i16::MAX; 320]) - 1.0).abs() < 0.001);
    }

    #[test]
    fn an_utterance_pauses_early_and_ends_later() {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let mut events = feed(&mut vad, &loud(), 30); // 600 ms of speech
        events.extend(feed(&mut vad, &quiet(), 12)); // 240 ms: the pause
        assert_eq!(kinds(&events), vec!["started", "paused"]);
        events.extend(feed(&mut vad, &quiet(), 23)); // 700 ms in total: the end
        assert_eq!(kinds(&events), vec!["started", "paused", "ended"]);
        match events.last().unwrap() {
            VadEvent::Ended {
                audio,
                changed_since_pause,
            } => {
                assert!(!changed_since_pause, "only silence followed the pause");
                // Pre-roll plus speech plus trailing silence.
                assert!(audio.len() >= 30 * FRAME);
            }
            other => panic!("{other:?}"),
        }
    }

    /// Half a second of speech and the short pause after it.
    fn paused() -> Vad {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let mut events = feed(&mut vad, &loud(), 25);
        events.extend(feed(&mut vad, &quiet(), 12));
        assert_eq!(kinds(&events), vec!["started", "paused"]);
        vad
    }

    #[test]
    fn a_finished_request_ends_at_the_short_pause() {
        let mut vad = paused();
        match vad.judged(true) {
            // What was made of the pause still stands.
            Some(VadEvent::Ended {
                changed_since_pause,
                ..
            }) => assert!(!changed_since_pause),
            other => panic!("{other:?}"),
        }
        assert!(!vad.in_speech());
        assert_eq!(vad.judged(true), None);
        assert!(feed(&mut vad, &quiet(), 100).is_empty());
    }

    #[test]
    fn an_unfinished_request_is_waited_for_twice_as_long() {
        let mut vad = paused();
        assert_eq!(vad.judged(false), None);
        // 70 frames of silence are 1400 ms.
        assert!(feed(&mut vad, &quiet(), 57).is_empty());
        assert_eq!(kinds(&feed(&mut vad, &quiet(), 1)), vec!["ended"]);

        // Going on takes it back: the next pause is as long as any.
        let mut vad = paused();
        assert_eq!(vad.judged(false), None);
        assert_eq!(kinds(&feed(&mut vad, &loud(), 10)), vec!["resumed"]);
        // Too late, the pause it was about is over.
        assert_eq!(vad.judged(true), None);
        let events = feed(&mut vad, &quiet(), 35);
        assert_eq!(kinds(&events), vec!["paused", "ended"]);
    }

    #[test]
    fn patience_has_a_limit_and_is_never_less_than_the_settings() {
        assert_eq!(patience(35), 70);
        assert_eq!(patience(100), 150);
        assert_eq!(patience(200), 200);
    }

    #[test]
    fn live_commands_are_not_judged() {
        let mut vad = Vad::new(&config());
        vad.set_manner(Manner::Words);
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        feed(&mut vad, &loud(), 10);
        assert_eq!(kinds(&feed(&mut vad, &quiet(), 5)), vec!["paused"]);
        assert_eq!(vad.judged(true), None);
        assert!(vad.in_speech());
    }

    #[test]
    fn a_better_judge_of_voices_overrules_the_level() {
        let mut vad = Vad::new(&config());
        let hear = |vad: &mut Vad, frame: &[i16], voiced, count| -> Vec<VadEvent> {
            (0..count).filter_map(|_| vad.hear(frame, voiced)).collect()
        };
        assert!(hear(&mut vad, &quiet(), Some(false), 25).is_empty());
        // Loud, and no voice: nothing begins.
        assert!(hear(&mut vad, &loud(), Some(false), 50).is_empty());
        // A quiet voice does, and the noise after it does not keep it open.
        let mut events = hear(&mut vad, &quiet(), Some(true), 20);
        events.extend(hear(&mut vad, &loud(), Some(false), 35));
        assert_eq!(kinds(&events), vec!["started", "paused", "ended"]);
        // Without its word the level decides again.
        assert!(hear(&mut vad, &quiet(), None, 50).is_empty());
        assert_eq!(kinds(&hear(&mut vad, &loud(), None, 10)), vec!["started"]);
    }

    #[test]
    fn captions_come_in_short_pieces_without_guessing() {
        let mut vad = Vad::captions(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        // A sentence, then a silence shorter than a request would need.
        let mut events = feed(&mut vad, &loud(), 30);
        events.extend(feed(&mut vad, &quiet(), 20)); // 400 ms
        assert_eq!(kinds(&events), vec!["started", "ended"]);
        // Words 300 ms long with 60 ms between them, as in a sentence.
        let words = |vad: &mut Vad, count: usize| {
            let mut events = Vec::new();
            for _ in 0..count {
                events.extend(feed(vad, &loud(), 15));
                events.extend(feed(vad, &quiet(), 3));
            }
            events
        };
        // Six seconds without a real stop: the first breath after five
        // seconds ends the piece.
        let mut events = words(&mut vad, 16);
        assert_eq!(kinds(&events), vec!["started"]);
        events.extend(feed(&mut vad, &quiet(), 4)); // 140 ms with the gap
        assert_eq!(kinds(&events), vec!["started", "ended"]);
        // No breath at all: cut at ten seconds, and the next piece starts.
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let events = words(&mut vad, 33);
        assert_eq!(kinds(&events), vec!["started", "ended", "started"]);
        assert!(vad.in_speech());
    }

    #[test]
    fn speaking_again_after_a_pause_takes_the_guess_back() {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let mut events = feed(&mut vad, &loud(), 30);
        events.extend(feed(&mut vad, &quiet(), 12));
        events.extend(feed(&mut vad, &loud(), 20));
        events.extend(feed(&mut vad, &quiet(), 35));
        assert_eq!(
            kinds(&events),
            vec!["started", "paused", "resumed", "paused", "ended"]
        );
        match events.last().unwrap() {
            VadEvent::Ended {
                changed_since_pause,
                ..
            } => assert!(!changed_since_pause),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_short_noise_is_not_a_request() {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let mut events = feed(&mut vad, &loud(), 5); // 100 ms
        events.extend(feed(&mut vad, &quiet(), 40));
        assert_eq!(kinds(&events), vec!["started", "dropped"]);
        // And the detector is ready for the next utterance.
        let again = feed(&mut vad, &loud(), 30);
        assert_eq!(kinds(&again), vec!["started"]);
    }

    #[test]
    fn a_short_word_is_heard_and_a_quick_pause_is_enough_for_a_live_command() {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let mut events = feed(&mut vad, &loud(), 9); // 180 ms: "up"
        events.extend(feed(&mut vad, &quiet(), 35));
        assert_eq!(kinds(&events), vec!["started", "paused", "ended"]);

        vad.set_manner(Manner::Words);
        let mut events = feed(&mut vad, &loud(), 5);
        events.extend(feed(&mut vad, &quiet(), 5)); // 100 ms
        assert_eq!(kinds(&events), vec!["started", "paused"]);
        // Nothing changes in the middle of what is being said.
        vad.set_manner(Manner::Settings);
        assert_eq!(vad.manner(), Manner::Words);
        // It was a command: nothing of it is left to end, and the next one
        // starts afresh.
        vad.consume(vad.clock);
        assert!(!vad.in_speech());
        assert!(feed(&mut vad, &quiet(), 50).is_empty());
        assert_eq!(kinds(&feed(&mut vad, &loud(), 5)), vec!["started"]);
    }

    #[test]
    fn the_word_after_a_live_command_is_kept() {
        let mut vad = Vad::new(&config());
        vad.set_manner(Manner::Words);
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        feed(&mut vad, &loud(), 10);
        feed(&mut vad, &quiet(), 5);
        let first = vad.clock;
        // The next word has begun by the time the first is made out.
        assert_eq!(kinds(&feed(&mut vad, &loud(), 6)), vec!["resumed"]);
        vad.consume(first);
        assert!(vad.in_speech());
        match feed(&mut vad, &quiet(), 5).as_slice() {
            [VadEvent::Paused(audio)] => assert_eq!(audio.len(), 11 * FRAME),
            other => panic!("{:?}", kinds(other)),
        }
    }

    #[test]
    fn a_voice_that_does_not_pause_is_looked_at_while_it_goes_on() {
        let mut vad = Vad::new(&config());
        vad.set_manner(Manner::Words);
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        // Five seconds in one breath: no pause, and no waiting for one. The
        // gaps inside the words keep the noise floor down.
        let mut looks = Vec::new();
        for _ in 0..25 {
            looks.extend(feed(&mut vad, &loud(), 8));
            looks.extend(feed(&mut vad, &quiet(), 2));
        }
        let mut lengths = Vec::new();
        for event in &looks[1..] {
            match event {
                VadEvent::Going(audio) => lengths.push(audio.len() as u64),
                other => panic!("{other:?}"),
            }
        }
        assert!((12..=14).contains(&lengths.len()), "{}", lengths.len());
        assert!(lengths[0] <= samples(1_000));
        assert_eq!(lengths.last(), Some(&samples(LOOK_BACK_MS)));

        // What was acted on is gone from the next look.
        vad.consume(vad.clock - samples(100));
        let next = (0..30).find_map(|_| vad.feed(&loud()));
        match next {
            Some(VadEvent::Going(audio)) => assert!(audio.len() as u64 <= samples(600)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn streaming_looks_without_live_commands_too() {
        let mut vad = Vad::new(&Voice {
            streaming: true,
            ..config()
        });
        vad.set_manner(Manner::Fast);
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let events = feed(&mut vad, &loud(), 40);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, VadEvent::Going(_)))
        );
        // What the computer plays is never looked at.
        let mut captions = Vad::captions(&Voice {
            streaming: true,
            ..config()
        });
        assert!(feed(&mut captions, &quiet(), 25).is_empty());
        let events = feed(&mut captions, &loud(), 40);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, VadEvent::Going(_)))
        );
    }

    #[test]
    fn streaming_looks_more_often_at_the_tail_alone() {
        assert_eq!(look_every_ms(false), 350);
        assert_eq!(look_every_ms(true), FRAME_MS);
        let mut vad = Vad::new(&Voice {
            streaming: true,
            ..config()
        });
        vad.set_manner(Manner::Words);
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let mut looks = Vec::new();
        for _ in 0..25 {
            looks.extend(feed(&mut vad, &loud(), 8));
            looks.extend(feed(&mut vad, &quiet(), 2));
        }
        let lengths: Vec<u64> = looks[1..]
            .iter()
            .map(|event| match event {
                VadEvent::Going(audio) => audio.len() as u64,
                other => panic!("{other:?}"),
            })
            .collect();
        // Five seconds: a look every frame, never longer than the same
        // bound as ever.
        assert!((245..=250).contains(&lengths.len()), "{}", lengths.len());
        assert!(
            lengths
                .iter()
                .all(|&length| length <= samples(LOOK_BACK_MS))
        );
        assert_eq!(lengths.last(), Some(&samples(LOOK_BACK_MS)));
    }

    #[test]
    fn without_live_commands_nobody_looks_before_the_pause() {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        assert_eq!(kinds(&feed(&mut vad, &loud(), 100)), vec!["started"]);
    }

    #[test]
    fn a_clip_knows_the_voice_in_it_and_how_long_it_was() {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        feed(&mut vad, &loud(), 20);
        feed(&mut vad, &quiet(), 5);
        feed(&mut vad, &loud(), 5);
        // From the first sound to the last, the gap included.
        assert_eq!(vad.spoken_ms(), 600);
        assert_eq!(vad.voiced_ms(), 500);
        // A clip of the newest part has only the voice of that part.
        let clip = vad.clip(vec![0; 10 * FRAME]);
        assert_eq!(clip.voiced.len(), 5);
        assert_eq!(span_ms(&[]), 0);
    }

    #[test]
    fn quick_listening_waits_less_and_never_longer_than_the_settings() {
        let mut vad = Vad::new(&config());
        vad.set_manner(Manner::Fast);
        assert_eq!((vad.speculate_frames, vad.silence_frames), (6, 20));
        vad.set_manner(Manner::Settings);
        assert_eq!((vad.speculate_frames, vad.silence_frames), (12, 35));
        let mut brisk = Vad::new(&Voice {
            silence_ms: 300,
            speculate: false,
            ..config()
        });
        brisk.set_manner(Manner::Fast);
        assert_eq!(
            (brisk.speculate_frames, brisk.silence_frames),
            (u64::MAX, 15)
        );
    }

    #[test]
    fn without_speculation_there_is_no_pause_event() {
        let mut vad = Vad::new(&Voice {
            speculate: false,
            ..config()
        });
        assert!(feed(&mut vad, &quiet(), 25).is_empty());
        let mut events = feed(&mut vad, &loud(), 30);
        events.extend(feed(&mut vad, &quiet(), 35));
        assert_eq!(kinds(&events), vec!["started", "ended"]);
        match events.last().unwrap() {
            VadEvent::Ended {
                changed_since_pause,
                ..
            } => assert!(changed_since_pause),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn steady_background_noise_raises_the_bar() {
        let mut vad = Vad::new(&config());
        // A constant hum just above the fixed threshold: the first frames
        // may trigger, but the adapting noise floor must not keep firing.
        let hum: Vec<i16> = (0..FRAME)
            .map(|i| if i % 2 == 0 { 400 } else { -400 })
            .collect();
        assert!(rms(&hum) < config().threshold);
        assert!(feed(&mut vad, &hum, 200).is_empty());
        // Speech that is only slightly louder than the hum is ignored...
        let faint: Vec<i16> = (0..FRAME)
            .map(|i| if i % 2 == 0 { 600 } else { -600 })
            .collect();
        assert!(feed(&mut vad, &faint, 20).is_empty());
        // ...while clear speech still starts an utterance.
        assert_eq!(kinds(&feed(&mut vad, &loud(), 10)), vec!["started"]);
    }

    /// A microphone's hiss as one was measured: about 0.04 of full scale,
    /// nearly three times the fixed threshold, each frame between two
    /// thirds and one and a half times that. The same every run.
    struct Hiss(u32);

    impl Hiss {
        fn next(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 8) as f32 / (1 << 24) as f32
        }

        fn frame(&mut self) -> Vec<i16> {
            let gain = 0.7 + 0.75 * self.next();
            (0..FRAME)
                .map(|_| ((self.next() * 2.0 - 1.0) * 2270.0 * gain) as i16)
                .collect()
        }

        /// Speech over the hiss.
        fn spoken(&mut self) -> Vec<i16> {
            let (hiss, loud) = (self.frame(), loud());
            hiss.iter().zip(&loud).map(|(a, b)| a + b).collect()
        }
    }

    fn feed_hiss(vad: &mut Vad, hiss: &mut Hiss, frames: usize) -> Vec<VadEvent> {
        (0..frames)
            .filter_map(|_| vad.feed(&hiss.frame()))
            .collect()
    }

    #[test]
    fn a_hiss_above_the_threshold_is_not_speech_that_never_ends() {
        let mut hiss = Hiss(7);
        let levels: Vec<f32> = (0..500).map(|_| rms(&hiss.frame())).collect();
        let quietest = levels.iter().copied().fold(f32::INFINITY, f32::min);
        assert!(quietest > config().threshold, "{quietest}");

        let mut vad = Vad::new(&config());
        // A minute of it, from the first frame on: nobody spoke.
        assert_eq!(feed_hiss(&mut vad, &mut hiss, 3000), vec![]);

        // Somebody does: it is heard, and over 700 ms after they stop.
        let mut events: Vec<VadEvent> = (0..50).filter_map(|_| vad.feed(&hiss.spoken())).collect();
        assert_eq!(kinds(&events), vec!["started"]);
        events.extend(feed_hiss(&mut vad, &mut hiss, 35));
        assert_eq!(kinds(&events), vec!["started", "paused", "ended"]);
        assert_eq!(feed_hiss(&mut vad, &mut hiss, 1500), vec![]);
    }

    #[test]
    fn a_noise_that_begins_later_is_learned_in_seconds() {
        let mut vad = Vad::new(&config());
        assert!(feed(&mut vad, &quiet(), 100).is_empty());
        // A fan starts. It may be taken for a voice at first...
        let mut hiss = Hiss(11);
        let events = feed_hiss(&mut vad, &mut hiss, 400);
        // ...but for seconds, not until the longest utterance is cut off,
        // and then no more.
        let heard: usize = events
            .iter()
            .map(|event| match event {
                VadEvent::Ended { audio, .. } => audio.len(),
                _ => 0,
            })
            .sum();
        assert!(heard <= 7 * SAMPLE_RATE as usize, "{heard}");
        assert!(vad.phase == Phase::Idle);
        assert_eq!(feed_hiss(&mut vad, &mut hiss, 1500), vec![]);
    }

    #[test]
    fn a_long_sentence_with_only_short_gaps_stays_one_utterance() {
        let mut vad = Vad::new(&config());
        let mut hiss = Hiss(3);
        assert!(feed_hiss(&mut vad, &mut hiss, 100).is_empty());
        // Twelve seconds of words 300 ms long with 60 ms between them:
        // longer than the noise floor remembers.
        let mut events = Vec::new();
        for _ in 0..33 {
            events.extend((0..15).filter_map(|_| vad.feed(&hiss.spoken())));
            events.extend(feed_hiss(&mut vad, &mut hiss, 3));
        }
        assert_eq!(kinds(&events), vec!["started"]);
        events.extend(feed_hiss(&mut vad, &mut hiss, 35));
        assert_eq!(kinds(&events), vec!["started", "paused", "ended"]);
    }

    #[test]
    fn a_wav_reads_back_as_the_samples_it_was_made_from() {
        let samples = [0i16, 1, -1, i16::MAX, i16::MIN];
        assert_eq!(parse_wav(&wav(&samples)).unwrap(), samples);
    }

    #[test]
    fn chunks_before_the_audio_are_skipped() {
        let mut bytes = wav(&[7, 8]);
        // An odd-sized chunk between the header and "fmt ", padded to even.
        let mut extra = b"LIST".to_vec();
        extra.extend_from_slice(&3u32.to_le_bytes());
        extra.extend_from_slice(b"abc\0");
        bytes.splice(12..12, extra);
        assert_eq!(parse_wav(&bytes).unwrap(), [7, 8]);
    }

    #[test]
    fn other_audio_formats_are_refused_with_a_way_out() {
        assert!(parse_wav(b"ID3 not a wav at all").is_err());
        let mut stereo = wav(&[1, 2, 3, 4]);
        stereo[22] = 2; // channels
        let error = parse_wav(&stereo).unwrap_err().to_string();
        assert!(error.contains("ffmpeg"), "{error}");
        let mut slow = wav(&[1, 2]);
        slow[24..28].copy_from_slice(&8000u32.to_le_bytes());
        assert!(parse_wav(&slow).is_err());
        // A header with nothing after it.
        assert!(parse_wav(&wav(&[])[..36]).is_err());
    }

    #[test]
    fn wav_header_describes_the_audio() {
        let bytes = wav(&[1, -1, 2]);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        assert_eq!(
            u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
            SAMPLE_RATE
        );
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 6);
        assert_eq!(bytes.len(), 44 + 6);
        assert_eq!(&bytes[44..46], &1i16.to_le_bytes());
    }
}
