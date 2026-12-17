//! Takes what the computer plays out of what the microphone hears, so that a
//! video in the corner of the screen neither passes for speech nor keeps a
//! sentence from ending. This is WebRTC's echo canceller (AEC3), which is
//! given both sounds as they come and works out by itself how long one takes
//! to arrive in the other.
//!
//! The canceller may not leave the thread it was made on, so it lives on one
//! of its own ([`Cleaner`]). What the computer plays is never kept, written
//! down or turned into text here.

use std::sync::mpsc::{Sender, channel};

use aec3::nodes::audio::AudioFormat;
use aec3::pipelines::linear::{self, LinearPipeline};
use anyhow::{Context, Result};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::voice::{FRAME, SAMPLE_RATE};

/// The canceller takes 10 ms at a time, which is half a frame.
const PART: usize = FRAME / 2;
/// Nothing came from the computer for this many of the microphone's frames
/// (half a second): its sound is no longer followed, and the microphone is
/// left as it is.
const LOST_FRAMES: u32 = 25;

/// The echo canceller: 16 kHz, one channel, 20 ms at a time.
pub struct Echo {
    canceller: LinearPipeline,
    /// The microphone's frames since the last one of the computer. None
    /// until the computer was heard at all.
    alone: Option<u32>,
}

impl Echo {
    pub fn new() -> Result<Self> {
        let format = AudioFormat::ten_ms(SAMPLE_RATE, 1);
        // Only the echo is taken out. The rest of the chain evens out noise
        // and level for human ears, which no speech model asked for.
        let canceller = linear::builder(format, format)
            .enable_noise_suppression(false)
            .enable_gain_controller2(false)
            .enable_post_filter(false)
            .build()
            .context("the echo canceller could not be set up")?;
        Ok(Self {
            canceller,
            alone: None,
        })
    }

    /// What the computer plays. Handed over the moment it is there, never
    /// held back: it has to come before its echo.
    pub fn played(&mut self, frame: &[i16; FRAME]) {
        if self.lost() {
            // What was learned belongs to a sound that stopped coming.
            let _ = self.canceller.reset_aec3();
        }
        self.alone = Some(0);
        for part in to_float(frame).as_chunks::<PART>().0 {
            let _ = self.canceller.handle_render_frame(part);
        }
    }

    fn lost(&self) -> bool {
        self.alone.is_some_and(|frames| frames > LOST_FRAMES)
    }

    /// What the microphone heard, without what the computer played. Left as
    /// it is where the computer is not heard.
    pub fn clean(&mut self, frame: &[i16; FRAME]) -> [i16; FRAME] {
        let Some(alone) = &mut self.alone else {
            return *frame;
        };
        *alone = alone.saturating_add(1);
        if self.lost() {
            return *frame;
        }
        let mut cleaned = [0.0; FRAME];
        let parts = to_float(frame);
        for (heard, out) in parts
            .as_chunks::<PART>()
            .0
            .iter()
            .zip(cleaned.as_chunks_mut::<PART>().0)
        {
            let done = self.canceller.process_capture_frame(heard, out);
            if !matches!(done, Ok(true)) {
                return *frame;
            }
        }
        to_samples(&cleaned)
    }
}

fn to_float(frame: &[i16; FRAME]) -> [f32; FRAME] {
    frame.map(|sample| f32::from(sample) / 32768.0)
}

fn to_samples(frame: &[f32; FRAME]) -> [i16; FRAME] {
    // `as` keeps what is too loud within the range.
    frame.map(|sample| (sample * 32768.0).round() as i16)
}

enum Sound {
    Computer([i16; FRAME]),
    Microphone([i16; FRAME]),
}

/// The echo canceller on its own thread, which ends when this and every
/// [`Reference`] are gone.
pub struct Cleaner {
    sounds: Sender<Sound>,
    cleaned: UnboundedReceiver<[i16; FRAME]>,
}

/// Where what the computer plays is handed in.
pub struct Reference(Sender<Sound>);

impl Reference {
    /// False when nobody wants it any more.
    pub fn played(&self, frame: [i16; FRAME]) -> bool {
        self.0.send(Sound::Computer(frame)).is_ok()
    }
}

impl Cleaner {
    pub fn start() -> Result<Self> {
        let (sounds, heard) = channel();
        let (out, cleaned) = unbounded_channel();
        std::thread::Builder::new()
            .name("gesit-echo".into())
            .spawn(move || {
                let mut echo = match Echo::new() {
                    Ok(echo) => echo,
                    // The microphone is then used as it is.
                    Err(e) => return log!("echo cancellation is off: {e:#}"),
                };
                while let Ok(sound) = heard.recv() {
                    match sound {
                        Sound::Computer(frame) => echo.played(&frame),
                        Sound::Microphone(frame) => {
                            if out.send(echo.clean(&frame)).is_err() {
                                return;
                            }
                        }
                    }
                }
            })
            .context("could not start the echo canceller")?;
        Ok(Self { sounds, cleaned })
    }

    pub fn reference(&self) -> Reference {
        Reference(self.sounds.clone())
    }

    /// One frame of the microphone, cleaned; as it is when the canceller
    /// has stopped.
    pub async fn clean(&mut self, frame: [i16; FRAME]) -> [i16; FRAME] {
        if self.sounds.send(Sound::Microphone(frame)).is_err() {
            return frame;
        }
        self.cleaned.recv().await.unwrap_or(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::rms;

    /// Noise that is the same on every run, as loud as a video.
    fn noise(seed: &mut u32) -> [i16; FRAME] {
        std::array::from_fn(|_| {
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((*seed >> 16) as i32 - 32768) as i16 / 5
        })
    }

    #[test]
    fn what_the_computer_plays_is_taken_out() {
        let mut echo = Echo::new().unwrap();
        let mut seed = 7;
        // The loudspeaker reaches the microphone 60 ms later and at a third.
        let mut on_the_way = std::collections::VecDeque::from([[0i16; FRAME]; 3]);
        let (mut heard, mut left) = (0.0, 0.0);
        for at in 0..250 {
            let played = noise(&mut seed);
            echo.played(&played);
            on_the_way.push_back(played);
            let microphone = on_the_way.pop_front().unwrap().map(|sample| sample / 3);
            let cleaned = echo.clean(&microphone);
            // The last second, once it has learned the way.
            if at >= 200 {
                heard += rms(&microphone);
                left += rms(&cleaned);
            }
        }
        assert!(left < heard * 0.3, "{left} of {heard} is left");
    }

    #[test]
    fn a_voice_is_left_alone_where_the_computer_is_not_heard() {
        let mut echo = Echo::new().unwrap();
        let mut seed = 3;
        let voice = noise(&mut seed);
        assert_eq!(echo.clean(&voice), voice);
        // It was heard, and then its sound stopped coming.
        echo.played(&[0; FRAME]);
        for _ in 0..=LOST_FRAMES {
            echo.clean(&[0; FRAME]);
        }
        assert_eq!(echo.clean(&voice), voice);
    }

    #[test]
    fn a_voice_is_kept_while_the_computer_is_silent() {
        let mut echo = Echo::new().unwrap();
        let mut seed = 5;
        let (mut heard, mut left) = (0.0, 0.0);
        for at in 0..100 {
            echo.played(&[0; FRAME]);
            let voice = noise(&mut seed);
            let cleaned = echo.clean(&voice);
            if at >= 50 {
                heard += rms(&voice);
                left += rms(&cleaned);
            }
        }
        assert!(left > heard * 0.5, "{left} of {heard} is left");
    }

    #[test]
    fn samples_survive_the_way_there_and_back() {
        let mut frame = [0i16; FRAME];
        frame[..4].copy_from_slice(&[1, -1, i16::MAX, i16::MIN]);
        assert_eq!(to_samples(&to_float(&frame)), frame);
        assert_eq!(to_samples(&[2.0; FRAME])[0], i16::MAX);
    }

    #[tokio::test]
    async fn the_thread_gives_one_frame_for_each_it_gets() {
        let mut cleaner = Cleaner::start().unwrap();
        let reference = cleaner.reference();
        let voice = noise(&mut 9);
        assert_eq!(cleaner.clean(voice).await, voice);
        assert!(reference.played([0; FRAME]));
        for _ in 0..5 {
            cleaner.clean(voice).await;
        }
        assert!(cleaner.cleaned.try_recv().is_err());
    }
}
