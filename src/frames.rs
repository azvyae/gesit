//! The always-on view of the screen: the newest frame is kept in memory so a
//! request never waits for a capture, and frame differences tell the agent
//! when the screen has stopped changing instead of sleeping a fixed time.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::watch;

/// A fraction of sampled pixels above this counts as a real change. A
/// blinking caret or a clock tick stays below it.
pub const SIGNIFICANT_CHANGE: f32 = 0.0004;

pub struct Frame {
    pub seq: u64,
    pub width: u32,
    pub height: u32,
    /// Packed RGB, `width * height * 3` bytes.
    pub rgb: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
pub struct HubState {
    /// Sequence of the newest stored frame; 0 before the first one.
    pub seq: u64,
    /// When the screen last changed significantly.
    pub last_change: Instant,
}

/// A part of the screen, as fractions of its width and height: left, top,
/// right, bottom.
pub type Zone = [f32; 4];

pub struct FrameHub {
    latest: Mutex<Option<Arc<Frame>>>,
    state: watch::Sender<HubState>,
    /// Where Gesit's own bar is drawn while it shows. Its animation is not
    /// the screen changing, and must not keep the screen from settling.
    ignored: Mutex<Option<Zone>>,
}

impl FrameHub {
    pub fn new() -> Arc<Self> {
        let now = Instant::now();
        let (state, _) = watch::channel(HubState {
            seq: 0,
            last_change: now,
        });
        Arc::new(Self {
            latest: Mutex::new(None),
            state,
            ignored: Mutex::new(None),
        })
    }

    /// Names the part of the screen whose changes do not count, or none.
    pub fn ignore(&self, zone: Option<Zone>) {
        *self.ignored.lock().unwrap() = zone;
    }

    pub fn latest(&self) -> Option<Arc<Frame>> {
        self.latest.lock().unwrap().clone()
    }

    pub fn state(&self) -> HubState {
        *self.state.borrow()
    }

    /// Takes a freshly captured frame. `rgb` is swapped with a buffer of the
    /// same size when the frame is kept: the one of the frame it replaces,
    /// unless somebody still looks at that. Its content is left as it was.
    pub fn offer(&self, width: u32, height: u32, rgb: &mut Vec<u8>) {
        let now = Instant::now();
        let previous = self.latest();
        let fraction = match &previous {
            Some(prev) if prev.width == width && prev.height == height => {
                let ignored = *self.ignored.lock().unwrap();
                changed_fraction(&prev.rgb, rgb, width, height, ignored)
            }
            _ => 1.0,
        };
        let mut state = self.state();
        if fraction > 0.0 {
            state.seq += 1;
            let size = rgb.len();
            let kept = std::mem::take(rgb);
            let frame = Frame {
                seq: state.seq,
                width,
                height,
                rgb: kept,
            };
            drop(previous);
            let old = self.latest.lock().unwrap().replace(Arc::new(frame));
            *rgb = old
                .and_then(Arc::into_inner)
                .map(|old| old.rgb)
                .filter(|buffer| buffer.len() == size)
                .unwrap_or_else(|| vec![0; size]);
        }
        if fraction > SIGNIFICANT_CHANGE {
            state.last_change = now;
        }
        self.state.send_replace(state);
    }

    /// Waits for the first frame after startup.
    pub async fn wait_first(&self, max: Duration) -> Option<Arc<Frame>> {
        let mut rx = self.state.subscribe();
        let deadline = tokio::time::Instant::now() + max;
        while self.latest().is_none() {
            if tokio::time::timeout_at(deadline, rx.changed())
                .await
                .is_err()
            {
                break;
            }
        }
        self.latest()
    }

    /// Waits until the screen has been quiet for `quiet` after `since`, or
    /// until `max` has passed, and returns the newest frame.
    ///
    /// The compositor sends a frame only when the screen changes, and every
    /// one of them reaches the hub, so "no change for `quiet`" needs no
    /// polling: the newest frame is the final state.
    pub async fn wait_settled(
        &self,
        since: Instant,
        quiet: Duration,
        max: Duration,
    ) -> Option<Arc<Frame>> {
        let mut rx = self.state.subscribe();
        let deadline = since + max;
        loop {
            let state = *rx.borrow_and_update();
            let ready = settled_at(&state, since, quiet).min(deadline);
            let now = Instant::now();
            if now >= ready {
                break;
            }
            // Wake at the earliest moment it could be settled, or sooner if
            // the screen changes again and pushes that moment back.
            match tokio::time::timeout(ready - now, rx.changed()).await {
                Ok(Ok(())) => {}
                _ => break,
            }
        }
        self.latest()
    }
}

/// The moment the screen counts as settled: `quiet` after the later of the
/// action (`since`) and the last significant change.
pub fn settled_at(state: &HubState, since: Instant, quiet: Duration) -> Instant {
    state.last_change.max(since) + quiet
}

/// The size to capture at: the long edge fits `max_edge`, the aspect ratio is
/// kept, nothing is upscaled, and the width is a multiple of 4 so packed RGB
/// rows carry no padding.
pub fn fit(width: u32, height: u32, max_edge: u32) -> (u32, u32) {
    let (width, height) = (width.max(4), height.max(4));
    let long = width.max(height);
    let scale = if long > max_edge {
        max_edge as f64 / long as f64
    } else {
        1.0
    };
    let w = ((width as f64 * scale).round() as u32 / 4 * 4).max(4);
    let h = ((height as f64 * w as f64 / width as f64).round() as u32).max(2);
    (w, h)
}

/// Shrinks an RGBA picture to packed RGB of `width` x `height`, each new
/// pixel the average of the ones it covers, so small text stays readable.
/// This is what the capture pipeline does on Linux; Windows and macOS hand
/// over whole screens.
#[cfg(any(not(target_os = "linux"), test))]
pub fn shrink_rgba(
    rgba: &[u8],
    (from_width, from_height): (u32, u32),
    (width, height): (u32, u32),
    rgb: &mut Vec<u8>,
) {
    let (fw, fh) = (from_width as usize, from_height as usize);
    let (w, h) = (width as usize, height as usize);
    rgb.clear();
    rgb.resize(w * h * 3, 0);
    if fw == 0 || fh == 0 || rgba.len() < fw * fh * 4 {
        return;
    }
    // The columns each new pixel covers are the same on every row.
    let spans: Vec<(usize, usize)> = (0..w)
        .map(|x| {
            let start = x * fw / w;
            (start, ((x + 1) * fw / w).clamp(start + 1, fw))
        })
        .collect();
    for (y, row) in rgb.chunks_exact_mut(w * 3).enumerate() {
        let top = y * fh / h;
        let bottom = ((y + 1) * fh / h).clamp(top + 1, fh);
        for (pixel, &(left, right)) in row.as_chunks_mut::<3>().0.iter_mut().zip(&spans) {
            let mut sum = [0u32; 3];
            for line in top..bottom {
                let at = (line * fw + left) * 4;
                for source in rgba[at..at + (right - left) * 4].as_chunks::<4>().0 {
                    sum[0] += u32::from(source[0]);
                    sum[1] += u32::from(source[1]);
                    sum[2] += u32::from(source[2]);
                }
            }
            let count = ((bottom - top) * (right - left)) as u32;
            *pixel = [
                (sum[0] / count) as u8,
                (sum[1] / count) as u8,
                (sum[2] / count) as u8,
            ];
        }
    }
}

/// The fraction of sampled pixels that differ noticeably between two frames
/// of the same size. Samples every fourth pixel of every fourth row, and
/// leaves out the `ignored` part of the screen.
pub fn changed_fraction(a: &[u8], b: &[u8], width: u32, height: u32, ignored: Option<Zone>) -> f32 {
    const STEP: usize = 4;
    const TOLERANCE: u8 = 12;
    let (w, h) = (width as usize, height as usize);
    if a.len() != b.len() || a.len() < w * h * 3 || w == 0 || h == 0 {
        return 1.0;
    }
    // The ignored zone in pixels, widened to whole pixels.
    let (left, top, right, bottom) =
        ignored.map_or((0, 0, 0, 0), |[left, top, right, bottom]: Zone| {
            (
                (left * w as f32).floor().max(0.0) as usize,
                (top * h as f32).floor().max(0.0) as usize,
                (right * w as f32).ceil().max(0.0) as usize,
                (bottom * h as f32).ceil().max(0.0) as usize,
            )
        });
    let mut changed = 0usize;
    let mut total = 0usize;
    for y in (0..h).step_by(STEP) {
        // What is looked at of this row: all of it, or what stands left and
        // right of the zone, the latter from the next sampled pixel on.
        let spans = if left < right && (top..bottom).contains(&y) {
            [0..left.min(w), right.next_multiple_of(STEP).min(w)..w]
        } else {
            [0..w, w..w]
        };
        for span in spans {
            let bytes = (y * w + span.start) * 3..(y * w + span.end) * 3;
            let (a, b) = (&a[bytes.clone()], &b[bytes]);
            total += span.len().div_ceil(STEP);
            // Most rows of most frames are the same, and that is the
            // quickest thing to find out.
            if a == b {
                continue;
            }
            changed += a
                .chunks(STEP * 3)
                .zip(b.chunks(STEP * 3))
                .filter(|(a, b)| {
                    (a[0].abs_diff(b[0]) > TOLERANCE)
                        | (a[1].abs_diff(b[1]) > TOLERANCE)
                        | (a[2].abs_diff(b[2]) > TOLERANCE)
                })
                .count();
        }
    }
    if total == 0 {
        return 0.0;
    }
    changed as f32 / total as f32
}

pub fn encode_jpeg(frame: &Frame, quality: u8) -> anyhow::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(256 * 1024);
    let encoder = jpeg_encoder::Encoder::new(&mut out, quality.clamp(1, 100));
    encoder.encode(
        &frame.rgb,
        frame.width as u16,
        frame.height as u16,
        jpeg_encoder::ColorType::Rgb,
    )?;
    Ok(out)
}

/// The last complete JPEG in a buffer of concatenated JPEGs.
#[cfg(any(target_os = "linux", test))]
pub fn last_jpeg(data: &[u8]) -> Option<&[u8]> {
    let start = data.windows(3).rposition(|w| w == [0xff, 0xd8, 0xff])?;
    let tail = &data[start..];
    let end = tail.windows(2).rposition(|w| w == [0xff, 0xd9])?;
    Some(&tail[..end + 2])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, value: u8) -> Vec<u8> {
        vec![value; (width * height * 3) as usize]
    }

    #[test]
    fn a_shrunk_picture_averages_what_each_pixel_covers() {
        // 4 x 2: the left half black, the right half white, opaque.
        let mut rgba = Vec::new();
        for _ in 0..2 {
            for x in 0..4 {
                let v = if x < 2 { 0 } else { 255 };
                rgba.extend([v, v, v, 255]);
            }
        }
        let mut rgb = vec![9; 100];
        shrink_rgba(&rgba, (4, 2), (2, 1), &mut rgb);
        assert_eq!(rgb, [0, 0, 0, 255, 255, 255]);
        shrink_rgba(&rgba, (4, 2), (1, 1), &mut rgb);
        assert_eq!(rgb, [127, 127, 127]);
        // The same size copies the colours and drops the alpha.
        shrink_rgba(&rgba, (4, 2), (4, 2), &mut rgb);
        assert_eq!(rgb.len(), 24);
        assert_eq!(&rgb[..12], [0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255]);
        // An odd ratio still fills every pixel.
        let wide = vec![200u8; 7 * 5 * 4];
        shrink_rgba(&wide, (7, 5), (4, 3), &mut rgb);
        assert_eq!(rgb, vec![200u8; 4 * 3 * 3]);
        // A picture shorter than it claims is refused, not read past.
        shrink_rgba(&wide[..40], (7, 5), (4, 3), &mut rgb);
        assert_eq!(rgb, vec![0u8; 4 * 3 * 3]);
    }

    #[test]
    fn fit_scales_the_long_edge_and_keeps_the_aspect() {
        assert_eq!(fit(1920, 1080, 1280), (1280, 720));
        assert_eq!(fit(2560, 1440, 1280), (1280, 720));
        assert_eq!(fit(3440, 1440, 1280), (1280, 536));
    }

    #[test]
    fn fit_never_upscales_and_keeps_width_a_multiple_of_four() {
        assert_eq!(fit(1280, 720, 1568), (1280, 720));
        let (w, h) = fit(1366, 768, 1568);
        assert_eq!(w % 4, 0);
        assert_eq!((w, h), (1364, 767));
    }

    #[test]
    fn fit_handles_portrait_screens() {
        let (w, h) = fit(1080, 1920, 1280);
        assert_eq!((w, h), (720, 1280));
    }

    #[test]
    fn identical_frames_do_not_differ() {
        let a = solid(64, 32, 100);
        assert_eq!(changed_fraction(&a, &a.clone(), 64, 32, None), 0.0);
    }

    #[test]
    fn small_brightness_noise_is_ignored() {
        let a = solid(64, 32, 100);
        let b = solid(64, 32, 108);
        assert_eq!(changed_fraction(&a, &b, 64, 32, None), 0.0);
    }

    #[test]
    fn a_changed_region_is_measured() {
        let a = solid(64, 32, 0);
        let mut b = a.clone();
        // Paint the top half white.
        for byte in b.iter_mut().take(64 * 16 * 3) {
            *byte = 255;
        }
        let fraction = changed_fraction(&a, &b, 64, 32, None);
        assert!((fraction - 0.5).abs() < 0.01, "{fraction}");
    }

    #[test]
    fn changes_inside_the_ignored_zone_do_not_count() {
        let a = solid(64, 32, 0);
        let mut b = solid(64, 32, 0);
        // Something moves in the bottom middle of the screen only.
        for y in 24..32 {
            for x in 16..48 {
                let i = (y * 64 + x) * 3;
                b[i..i + 3].fill(255);
            }
        }
        assert!(changed_fraction(&a, &b, 64, 32, None) > 0.1);
        let bar = Some([0.25, 0.75, 0.75, 1.0]);
        assert_eq!(changed_fraction(&a, &b, 64, 32, bar), 0.0);
        // A change anywhere else still counts.
        b[0..3].fill(255);
        assert!(changed_fraction(&a, &b, 64, 32, bar) > 0.0);
    }

    /// The comparison pixel by pixel, as it is meant.
    fn plainly(a: &[u8], b: &[u8], w: usize, h: usize, zone: Option<Zone>) -> f32 {
        let (mut changed, mut total) = (0, 0);
        for y in (0..h).step_by(4) {
            for x in (0..w).step_by(4) {
                if let Some([left, top, right, bottom]) = zone
                    && x >= (left * w as f32).floor() as usize
                    && x < (right * w as f32).ceil() as usize
                    && y >= (top * h as f32).floor() as usize
                    && y < (bottom * h as f32).ceil() as usize
                {
                    continue;
                }
                let i = (y * w + x) * 3;
                total += 1;
                changed += (0..3).any(|c| a[i + c].abs_diff(b[i + c]) > 12) as u32;
            }
        }
        if total == 0 {
            return 0.0;
        }
        changed as f32 / total as f32
    }

    #[test]
    fn comparing_row_by_row_finds_the_same_as_pixel_by_pixel() {
        // Numbers without a pattern, the same on every run.
        let mut seed = 7u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as usize
        };
        for (w, h) in [(64, 32), (61, 33), (4, 2), (3, 1), (130, 9)] {
            for round in 0..40 {
                let a: Vec<u8> = (0..w * h * 3).map(|_| next() as u8).collect();
                let mut b = a.clone();
                for _ in 0..round * 5 {
                    let at = next() % b.len();
                    b[at] = next() as u8;
                }
                let edge = |n: usize| (n % 101) as f32 / 100.0;
                let (l, r, t, d) = (edge(next()), edge(next()), edge(next()), edge(next()));
                for zone in [None, Some([l.min(r), t.min(d), l.max(r), t.max(d)])] {
                    assert_eq!(
                        changed_fraction(&a, &b, w as u32, h as u32, zone),
                        plainly(&a, &b, w, h, zone),
                        "{w}x{h} {zone:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_buffer_of_a_replaced_frame_is_used_again() {
        let hub = FrameHub::new();
        hub.offer(16, 8, &mut solid(16, 8, 10));
        let mut next = solid(16, 8, 100);
        hub.offer(16, 8, &mut next);
        assert_eq!(next, solid(16, 8, 10), "the old frame's own buffer");
        // A frame somebody holds on to is never taken from them.
        let held = hub.latest().unwrap();
        next.fill(200);
        hub.offer(16, 8, &mut next);
        assert_eq!(next.len(), 16 * 8 * 3);
        assert_eq!(held.rgb, solid(16, 8, 100));
        // Another size starts over.
        let mut larger = solid(32, 8, 1);
        hub.offer(32, 8, &mut larger);
        assert_eq!(larger.len(), 32 * 8 * 3);
    }

    #[test]
    fn mismatched_buffers_count_as_fully_changed() {
        assert_eq!(
            changed_fraction(&solid(8, 8, 0), &solid(8, 4, 0), 8, 8, None),
            1.0
        );
    }

    #[test]
    fn hub_keeps_changed_frames_and_drops_identical_ones() {
        let hub = FrameHub::new();
        let mut buf = solid(16, 8, 10);
        hub.offer(16, 8, &mut buf);
        assert_eq!(hub.state().seq, 1);
        assert_eq!(buf.len(), 16 * 8 * 3, "caller gets a reusable buffer back");

        let mut same = solid(16, 8, 10);
        hub.offer(16, 8, &mut same);
        assert_eq!(hub.state().seq, 1, "an identical frame is not stored");

        let mut different = solid(16, 8, 200);
        hub.offer(16, 8, &mut different);
        assert_eq!(hub.state().seq, 2);
        assert_eq!(hub.latest().unwrap().rgb[0], 200);
    }

    #[test]
    fn settled_is_quiet_time_after_the_action_or_the_last_change() {
        let t0 = Instant::now();
        let quiet = Duration::from_millis(150);
        let ms = Duration::from_millis;

        // Nothing changed since long before the action: wait `quiet` after
        // the action itself, so a slow application still gets a chance.
        let idle = HubState {
            seq: 3,
            last_change: t0 - ms(900),
        };
        assert_eq!(settled_at(&idle, t0, quiet), t0 + ms(150));

        // The screen changed 80 ms after the action: the wait restarts there.
        let reacting = HubState {
            seq: 4,
            last_change: t0 + ms(80),
        };
        assert_eq!(settled_at(&reacting, t0, quiet), t0 + ms(230));
    }

    #[tokio::test]
    async fn waiting_returns_the_frame_that_arrived_during_the_wait() {
        let hub = FrameHub::new();
        hub.offer(16, 8, &mut solid(16, 8, 10));
        let since = Instant::now();
        let waiter = {
            let hub = hub.clone();
            tokio::spawn(async move {
                hub.wait_settled(since, Duration::from_millis(80), Duration::from_secs(2))
                    .await
            })
        };
        // The desktop reacts 40 ms after the action.
        tokio::time::sleep(Duration::from_millis(40)).await;
        hub.offer(16, 8, &mut solid(16, 8, 200));
        let frame = waiter.await.unwrap().unwrap();
        assert_eq!(frame.rgb[0], 200, "the settled frame must show the change");
        let waited = since.elapsed();
        assert!(
            waited >= Duration::from_millis(115),
            "returned after {waited:?}"
        );
        assert!(
            waited < Duration::from_millis(600),
            "returned after {waited:?}"
        );
    }

    #[tokio::test]
    async fn a_screen_that_never_settles_stops_at_the_limit() {
        let hub = FrameHub::new();
        hub.offer(16, 8, &mut solid(16, 8, 0));
        let since = Instant::now();
        let busy = {
            let hub = hub.clone();
            tokio::spawn(async move {
                // A video playing: the screen changes every 20 ms.
                for i in 0..40u8 {
                    hub.offer(16, 8, &mut solid(16, 8, if i % 2 == 0 { 255 } else { 0 }));
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            })
        };
        let max = Duration::from_millis(300);
        assert!(
            hub.wait_settled(since, Duration::from_millis(100), max)
                .await
                .is_some()
        );
        let waited = since.elapsed();
        assert!(
            waited >= max && waited < Duration::from_millis(550),
            "returned after {waited:?}"
        );
        busy.abort();
    }

    #[test]
    fn last_jpeg_picks_the_final_image() {
        let first = [0xff, 0xd8, 0xff, 0xe0, 1, 2, 0xff, 0xd9];
        let second = [0xff, 0xd8, 0xff, 0xdb, 9, 9, 9, 0xff, 0xd9];
        let mut both = first.to_vec();
        both.extend_from_slice(&second);
        assert_eq!(last_jpeg(&both), Some(&second[..]));
        assert_eq!(last_jpeg(&[1, 2, 3]), None);
    }

    #[test]
    fn jpeg_encoding_produces_a_jpeg() {
        let frame = Frame {
            seq: 1,
            width: 16,
            height: 8,
            rgb: solid(16, 8, 128),
        };
        let jpeg = encode_jpeg(&frame, 70).unwrap();
        assert_eq!(&jpeg[..3], &[0xff, 0xd8, 0xff]);
    }
}
