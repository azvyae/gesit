//! From what a microphone delivers on Windows and macOS (usually 44.1 or
//! 48 kHz, often two channels) to what the speech models take: 20 ms frames
//! of 16 kHz mono. Linux has PipeWire do this.

use std::collections::VecDeque;

use tokio::sync::mpsc;

use crate::voice::{FRAME, SAMPLE_RATE};

/// Frames kept for a listener that fell behind: five seconds.
pub const BACKLOG: usize = 250;

/// Takes what the microphone delivers and hands on 20 ms frames of 16 kHz
/// mono.
pub struct Sink {
    channels: usize,
    resampler: Resampler,
    mono: Vec<f32>,
    ready: Vec<i16>,
    frames: mpsc::Sender<[i16; FRAME]>,
}

impl Sink {
    pub fn new(rate: u32, channels: u16, frames: mpsc::Sender<[i16; FRAME]>) -> Self {
        Self {
            channels: usize::from(channels.max(1)),
            resampler: Resampler::new(rate, SAMPLE_RATE),
            mono: Vec::new(),
            ready: Vec::new(),
            frames,
        }
    }

    /// `samples` holds one value per channel in turn.
    pub fn take(&mut self, samples: impl Iterator<Item = f32>) {
        self.mono.clear();
        let (mut sum, mut count) = (0.0, 0);
        for sample in samples {
            sum += sample;
            count += 1;
            if count == self.channels {
                self.mono.push(sum / count as f32);
                (sum, count) = (0.0, 0);
            }
        }
        self.resampler.feed(&self.mono, &mut self.ready);
        let whole = self.ready.len() / FRAME * FRAME;
        for frame in self.ready[..whole].as_chunks::<FRAME>().0 {
            // A listener that fell five seconds behind loses the newest
            // audio rather than making the audio thread wait.
            let _ = self.frames.try_send(*frame);
        }
        self.ready.drain(..whole);
    }
}

/// Changes the sample rate of a mono signal. Each new sample is a weighted
/// sum of the old ones around its place in time (a windowed sinc), which
/// keeps out the pitches the new rate cannot carry: they would otherwise
/// come back as noise in the range where speech is.
pub struct Resampler {
    /// Old samples per new sample.
    step: f64,
    /// The highest pitch kept, in cycles per old sample.
    cutoff: f64,
    /// Old samples weighed on each side of a new one.
    half: usize,
    /// Old samples still needed.
    history: VecDeque<f32>,
    /// Where the next new sample falls in `history`.
    position: f64,
}

impl Resampler {
    pub fn new(from_rate: u32, to_rate: u32) -> Self {
        let step = f64::from(from_rate.max(1)) / f64::from(to_rate.max(1));
        // Just under half the lower of the two rates.
        let cutoff = 0.46 / step.max(1.0);
        // Eight cycles of the cutoff on each side.
        let half = (8.0 * step.max(1.0)).ceil() as usize;
        Self {
            step,
            cutoff,
            half,
            history: VecDeque::new(),
            position: half as f64,
        }
    }

    /// Takes old samples in and adds the new samples they complete to `out`.
    pub fn feed(&mut self, samples: &[f32], out: &mut Vec<i16>) {
        self.history.extend(samples);
        let half = self.half as isize;
        while self.position + self.half as f64 + 1.0 < self.history.len() as f64 {
            let centre = self.position.floor() as isize;
            let (mut sum, mut weights) = (0.0f64, 0.0f64);
            for at in (centre - half + 1)..=(centre + half) {
                let Some(&sample) = usize::try_from(at).ok().and_then(|at| self.history.get(at))
                else {
                    continue;
                };
                let away = at as f64 - self.position;
                let weight = sinc(2.0 * self.cutoff * away)
                    * (0.5 + 0.5 * (std::f64::consts::PI * away / self.half as f64).cos());
                sum += f64::from(sample) * weight;
                weights += weight;
            }
            let value = if weights.abs() > 1e-9 {
                sum / weights
            } else {
                0.0
            };
            out.push((value * 32767.0).round().clamp(-32768.0, 32767.0) as i16);
            self.position += self.step;
        }
        // Forget what no later sample will need.
        let spent = (self.position.floor() as usize).saturating_sub(self.half);
        self.history.drain(..spent.min(self.history.len()));
        self.position -= spent as f64;
    }
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-9 {
        1.0
    } else {
        let at = std::f64::consts::PI * x;
        at.sin() / at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, pitch: f64, seconds: f64) -> Vec<f32> {
        (0..(f64::from(rate) * seconds) as usize)
            .map(|n| {
                (0.5 * (std::f64::consts::TAU * pitch * n as f64 / f64::from(rate)).sin()) as f32
            })
            .collect()
    }

    fn loudness(samples: &[i16]) -> f64 {
        let squares: f64 = samples
            .iter()
            .map(|&s| (f64::from(s) / 32768.0).powi(2))
            .sum();
        (squares / samples.len().max(1) as f64).sqrt()
    }

    /// Resamples in the uneven pieces an audio interface delivers.
    fn resample(from: u32, input: &[f32]) -> Vec<i16> {
        let mut resampler = Resampler::new(from, SAMPLE_RATE);
        let mut out = Vec::new();
        for piece in input.chunks(441) {
            resampler.feed(piece, &mut out);
        }
        out
    }

    #[test]
    fn a_second_in_is_a_second_out() {
        for rate in [8_000, 16_000, 44_100, 48_000, 96_000] {
            let out = resample(rate, &tone(rate, 440.0, 1.0));
            let missing = SAMPLE_RATE as usize - out.len();
            // Only the few samples the filter still waits for are held back.
            assert!(missing < 40, "{rate}: {} samples", out.len());
        }
    }

    #[test]
    fn a_voice_pitch_keeps_its_loudness_and_its_pitch() {
        for rate in [44_100, 48_000] {
            let out = resample(rate, &tone(rate, 1_000.0, 1.0));
            // A sine of half scale has a loudness of 0.5 / sqrt(2).
            let loud = loudness(&out[200..]);
            assert!((loud - 0.3536).abs() < 0.01, "{rate}: {loud}");
            // 1 kHz crosses zero upwards a thousand times a second.
            let crossings = out.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
            assert!((995..=1005).contains(&crossings), "{rate}: {crossings}");
        }
    }

    #[test]
    fn pitches_the_new_rate_cannot_carry_are_kept_out() {
        // 12 kHz would come back as a 4 kHz whistle in the middle of speech.
        let out = resample(48_000, &tone(48_000, 12_000.0, 1.0));
        let loud = loudness(&out[200..]);
        assert!(loud < 0.004, "{loud}");
    }

    #[test]
    fn two_channels_are_mixed_into_one() {
        let (frames_in, mut frames) = mpsc::channel(BACKLOG);
        let mut sink = Sink::new(SAMPLE_RATE, 2, frames_in);
        // Left at a quarter, right at three quarters: the middle is a half.
        let stereo = [0.25f32, 0.75].repeat(SAMPLE_RATE as usize / 2);
        for piece in stereo.chunks(960) {
            sink.take(piece.iter().copied());
        }
        let mut heard = Vec::new();
        while let Ok(frame) = frames.try_recv() {
            heard.extend(frame);
        }
        assert!(
            heard.len() >= SAMPLE_RATE as usize / 2 - 2 * FRAME,
            "{}",
            heard.len()
        );
        let settled = &heard[FRAME..];
        assert!(
            settled.iter().all(|&s| (16_300..=16_450).contains(&s)),
            "{:?}",
            &settled[..4]
        );
    }
}
