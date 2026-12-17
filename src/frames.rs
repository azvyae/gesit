//! The always-on view of the screen: the newest frame is kept in memory so a
//! request never waits for a capture, and frame differences tell the agent
//! when the screen has stopped changing instead of sleeping a fixed time.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::watch;

/// A fraction of sampled pixels above this counts as a real change. A
/// blinking caret or a clock tick stays below it.
pub const SIGNIFICANT_CHANGE: f32 = 0.0004;
/// The same for one part of the screen that is watched for an event: more
/// than a hover or a caret there, less than a piece moved on a board.
pub const WATCH_CHANGE: f32 = 0.01;

/// Changes that follow each other within this time are one movement.
const MOVING_GAP: Duration = Duration::from_millis(250);
/// A screen that has been moving for this long does not come to rest by
/// itself: a game, a video.
const MOVING_FOR: Duration = Duration::from_millis(800);
/// How often frames are compared while nobody needs to know.
const UNATTENDED_GAP: Duration = Duration::from_millis(250);
/// A look at the screen older than this may miss what is on it now, where
/// the screen is looked at every so often (see [`FrameHub::looked`]).
const OLD_LOOK: Duration = Duration::from_millis(450);

pub struct Frame {
    pub seq: u64,
    pub width: u32,
    pub height: u32,
    /// Packed RGB, `width * height * 3` bytes.
    pub rgb: Vec<u8>,
    /// Where Gesit's own bar was on it, if it was.
    pub bar: Option<Zone>,
}

#[derive(Clone, Copy, Debug)]
pub struct HubState {
    /// Sequence of the newest stored frame; 0 before the first one.
    pub seq: u64,
    /// When the screen last changed significantly.
    pub last_change: Instant,
    /// When the changes began that have followed each other closely up to
    /// `last_change`.
    pub moving_since: Option<Instant>,
}

/// A part of the screen, as fractions of its width and height: left, top,
/// right, bottom.
pub type Zone = [f32; 4];

/// The newest frame that came while nobody needed to know what changed,
/// kept as it came. Its buffer stays and is used for the next one.
#[derive(Default)]
struct Pending {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
    /// When it came. None when there is nothing to compare.
    at: Option<Instant>,
    /// When a frame was last compared.
    compared: Option<Instant>,
}

pub struct FrameHub {
    latest: Mutex<Option<Arc<Frame>>>,
    /// Also keeps two threads from comparing at the same time.
    pending: Mutex<Pending>,
    /// Somebody needs to know about every change until then.
    attention: Mutex<Instant>,
    /// When the screen was last looked at, where that happens every so
    /// often. None where every change arrives by itself.
    looked: Mutex<Option<Instant>>,
    state: watch::Sender<HubState>,
    /// Where Gesit's own bar is drawn while it shows. Its animation is not
    /// the screen changing, and must not keep the screen from settling.
    ignored: Mutex<Option<Zone>>,
    /// False while the frames come from a screen the bar is not on.
    bar_here: AtomicBool,
}

impl FrameHub {
    pub fn new() -> Arc<Self> {
        let now = Instant::now();
        let (state, _) = watch::channel(HubState {
            seq: 0,
            last_change: now,
            moving_since: None,
        });
        Arc::new(Self {
            latest: Mutex::new(None),
            pending: Mutex::default(),
            attention: Mutex::new(now),
            looked: Mutex::new(None),
            state,
            ignored: Mutex::new(None),
            bar_here: AtomicBool::new(true),
        })
    }

    /// Names the part of the screen whose changes do not count, or none.
    pub fn ignore(&self, zone: Option<Zone>) {
        *self.ignored.lock().unwrap() = zone;
    }

    /// Says whether the bar is on the screen the frames come from. It is on
    /// one monitor only; on any other one its place is like the rest.
    #[cfg(any(target_os = "linux", test))]
    pub fn bar_is_here(&self, here: bool) {
        self.bar_here.store(here, Ordering::Relaxed);
    }

    /// The part of this screen whose changes do not count.
    fn bar(&self) -> Option<Zone> {
        let here = self.bar_here.load(Ordering::Relaxed);
        self.ignored.lock().unwrap().filter(|_| here)
    }

    /// The newest frame there is.
    pub fn latest(&self) -> Option<Arc<Frame>> {
        self.fold();
        self.stored()
    }

    fn stored(&self) -> Option<Arc<Frame>> {
        self.latest.lock().unwrap().clone()
    }

    pub fn state(&self) -> HubState {
        *self.state.borrow()
    }

    /// Asks for every change to be noticed for this long. Otherwise frames
    /// are compared a few times a second only, which is what keeps the
    /// processor free while the user merely watches a video.
    pub fn attend(&self, for_how_long: Duration) {
        let until = Instant::now() + for_how_long;
        {
            let mut attention = self.attention.lock().unwrap();
            *attention = until.max(*attention);
        }
        self.fold();
    }

    /// Whether somebody needs to know about every change: for the time
    /// asked for, and as long as anybody waits for one.
    pub fn attended(&self) -> bool {
        self.state.receiver_count() > 0 || *self.attention.lock().unwrap() > Instant::now()
    }

    /// Notes that the screen was looked at just now, for systems where that
    /// happens every so often instead of whenever something changes.
    #[cfg(any(not(target_os = "linux"), test))]
    pub fn looked(&self) {
        *self.looked.lock().unwrap() = Some(Instant::now());
    }

    /// Takes a freshly captured frame. `rgb` is swapped with a buffer of the
    /// same size when the frame is kept: the one of the frame it replaces,
    /// unless somebody still looks at that. What is in it then is of no use.
    pub fn offer(&self, width: u32, height: u32, rgb: &mut Vec<u8>) {
        let now = Instant::now();
        let mut pending = self.pending.lock().unwrap();
        let just_compared = pending
            .compared
            .is_some_and(|at| now.duration_since(at) < UNATTENDED_GAP);
        // Asked while the slot is held, so that whoever starts to wait finds
        // this frame there or makes the next one be compared.
        if just_compared && !self.attended() {
            pending.rgb.resize(rgb.len(), 0);
            std::mem::swap(&mut pending.rgb, rgb);
            (pending.width, pending.height) = (width, height);
            pending.at = Some(now);
            return;
        }
        pending.at = None;
        pending.compared = Some(now);
        self.keep(width, height, rgb, now);
    }

    /// Compares the frame that was put aside, if there is one.
    fn fold(&self) {
        let mut pending = self.pending.lock().unwrap();
        if let Some(at) = pending.at.take() {
            pending.compared = Some(at);
            let (width, height) = (pending.width, pending.height);
            self.keep(width, height, &mut pending.rgb, at);
        }
    }

    /// Compares a frame that came at `now` with the newest one and keeps it
    /// if it differs. Called with the pending slot held.
    fn keep(&self, width: u32, height: u32, rgb: &mut Vec<u8>, now: Instant) {
        let previous = self.stored();
        let bar = self.bar();
        let fraction = match &previous {
            Some(prev) if prev.width == width && prev.height == height => {
                changed_fraction(&prev.rgb, rgb, width, height, bar)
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
                bar,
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
            state.moving_since = Some(movement_start(&state, now));
            state.last_change = now;
        }
        self.state.send_replace(state);
    }

    /// Waits for the first frame after startup. Later it returns at once,
    /// unless the last look at the screen is too old to answer with.
    pub async fn wait_first(&self, max: Duration) -> Option<Arc<Frame>> {
        let mut rx = self.state.subscribe();
        self.fold();
        let now = tokio::time::Instant::now();
        let deadline = now + max;
        while self.stored().is_none() {
            if tokio::time::timeout_at(deadline, rx.changed())
                .await
                .is_err()
            {
                break;
            }
        }
        let old = matches!(*self.looked.lock().unwrap(), Some(at) if at.elapsed() > OLD_LOOK);
        if old {
            rx.mark_unchanged();
            // Waiting is what makes the screen be looked at again.
            let _ = tokio::time::timeout_at(deadline.min(now + OLD_LOOK), rx.changed()).await;
        }
        self.latest()
    }

    /// Waits until the screen has been quiet for `quiet` after `since`, or
    /// until `max` has passed, and returns the newest frame.
    ///
    /// The compositor sends a frame only when the screen changes, and every
    /// one of them reaches the hub, so "no change for `quiet`" needs no
    /// polling: the newest frame is the final state.
    ///
    /// A screen that was already moving at `since` will not become quiet.
    /// With `moving` the wait is then just that long, and what comes back is
    /// a snapshot.
    pub async fn wait_settled(
        &self,
        since: Instant,
        quiet: Duration,
        max: Duration,
        moving: Option<Duration>,
    ) -> Option<Arc<Frame>> {
        let mut rx = self.state.subscribe();
        self.fold();
        if let Some(moving) = moving
            && is_moving(&self.state(), since)
        {
            tokio::time::sleep_until((since + moving).into()).await;
            return self.latest();
        }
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

    /// Waits until the screen differs from `from` inside `zone`, or anywhere
    /// when there is none. False when it did not within `max`. Gesit's own
    /// bar does not count.
    pub async fn wait_changed(&self, from: &Arc<Frame>, zone: Option<Zone>, max: Duration) -> bool {
        let mut rx = self.state.subscribe();
        self.fold();
        let deadline = tokio::time::Instant::now() + max;
        let enough = match zone {
            Some(_) => WATCH_CHANGE,
            None => SIGNIFICANT_CHANGE,
        };
        let mut seen = from.seq;
        let mut bar = from.bar;
        loop {
            rx.mark_unchanged();
            // Where the bar was still counts as its place once it is gone.
            bar = self.bar().or(bar);
            if let Some(frame) = self.stored().filter(|frame| frame.seq != seen) {
                seen = frame.seq;
                let same_size = (frame.width, frame.height) == (from.width, from.height);
                let (width, height) = (from.width, from.height);
                if !same_size
                    || changed_in(&from.rgb, &frame.rgb, width, height, zone, bar) > enough
                {
                    return true;
                }
            }
            if !matches!(
                tokio::time::timeout_at(deadline, rx.changed()).await,
                Ok(Ok(()))
            ) {
                return false;
            }
        }
    }
}

/// Several screens for one hub. Only the screen that is looked at gives it
/// frames, and only those are compared. Of every other one the newest
/// picture is put aside, so that switching to it needs no wait.
#[cfg(any(target_os = "linux", test))]
pub struct Feed {
    hub: Arc<FrameHub>,
    /// The size of each screen's frames.
    sizes: Vec<(u32, u32)>,
    /// Which screen the bar is on. None when that is not known: then it
    /// counts as being on all of them, for a bar that is taken for the
    /// screen moving costs more than a strip that is left out.
    bar_on: Option<usize>,
    slots: Mutex<Slots>,
}

#[cfg(any(target_os = "linux", test))]
struct Slots {
    /// The screen that is looked at, counted from 0.
    active: usize,
    /// The newest picture of every other one, once it has given any.
    newest: Vec<Option<Vec<u8>>>,
}

#[cfg(any(target_os = "linux", test))]
impl Feed {
    /// Starts with the first screen.
    pub fn new(hub: Arc<FrameHub>, sizes: Vec<(u32, u32)>, bar_on: Option<usize>) -> Self {
        let newest = vec![None; sizes.len()];
        let feed = Self {
            hub,
            sizes,
            bar_on,
            slots: Mutex::new(Slots { active: 0, newest }),
        };
        feed.place_bar(0);
        feed
    }

    fn place_bar(&self, active: usize) {
        self.hub
            .bar_is_here(self.bar_on.is_none_or(|bar| bar == active));
    }

    pub fn active(&self) -> usize {
        self.slots.lock().unwrap().active
    }

    /// Takes a frame of one screen. As with [`FrameHub::offer`], `rgb` may
    /// come back as another buffer of the same size.
    pub fn frame(&self, screen: usize, rgb: &mut Vec<u8>) {
        let mut slots = self.slots.lock().unwrap();
        if slots.active == screen {
            let (width, height) = self.sizes[screen];
            self.hub.offer(width, height, rgb);
            return;
        }
        match &mut slots.newest[screen] {
            Some(kept) => std::mem::swap(kept, rgb),
            none => {
                let empty = vec![0; rgb.len()];
                *none = Some(std::mem::replace(rgb, empty));
            }
        }
    }

    /// Looks at another screen from now on, and hands the hub its newest
    /// picture at once. False when there is none yet; then nothing changes.
    pub fn show(&self, screen: usize) -> bool {
        let mut slots = self.slots.lock().unwrap();
        let before = slots.active;
        if screen == before {
            return true;
        }
        let Some(mut rgb) = slots.newest.get_mut(screen).and_then(Option::take) else {
            return false;
        };
        // A screen that rests sends nothing, so what it showed last is kept
        // for coming back to it.
        let size = self.sizes[before];
        slots.newest[before] = self
            .hub
            .latest()
            .filter(|frame| (frame.width, frame.height) == size)
            .map(|frame| frame.rgb.clone());
        slots.active = screen;
        self.place_bar(screen);
        let (width, height) = self.sizes[screen];
        self.hub.offer(width, height, &mut rgb);
        true
    }
}

/// When the movement began that a significant change at `now` belongs to:
/// with the change before it when that was a moment ago, else with this one.
fn movement_start(state: &HubState, now: Instant) -> Instant {
    state
        .moving_since
        .filter(|_| now.saturating_duration_since(state.last_change) < MOVING_GAP)
        .unwrap_or(now)
}

/// Whether the screen was moving by itself at this moment: it had been for a
/// while, and had not stopped.
pub fn is_moving(state: &HubState, at: Instant) -> bool {
    state.moving_since.is_some_and(|start| {
        at.saturating_duration_since(start) >= MOVING_FOR
            && at.saturating_duration_since(state.last_change) < MOVING_GAP
    })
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
pub fn shrink_rgba(rgba: &[u8], from: (u32, u32), to: (u32, u32), rgb: &mut Vec<u8>) {
    shrink::<4>(rgba, from, to, rgb);
}

/// The same for pixels of `N` bytes, of which the first three are the colour.
fn shrink<const N: usize>(
    pixels: &[u8],
    (from_width, from_height): (u32, u32),
    (width, height): (u32, u32),
    rgb: &mut Vec<u8>,
) {
    let (fw, fh) = (from_width as usize, from_height as usize);
    let (w, h) = (width as usize, height as usize);
    rgb.clear();
    rgb.resize(w * h * 3, 0);
    if fw == 0 || fh == 0 || pixels.len() < fw * fh * N {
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
                let at = (line * fw + left) * N;
                for source in pixels[at..at + (right - left) * N].as_chunks::<N>().0 {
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
/// of the same size, leaving out the `ignored` part of the screen.
pub fn changed_fraction(a: &[u8], b: &[u8], width: u32, height: u32, ignored: Option<Zone>) -> f32 {
    changed_in(a, b, width, height, None, ignored)
}

/// A zone in pixels, widened to whole ones: left, top, right, bottom.
fn in_pixels([left, top, right, bottom]: Zone, w: usize, h: usize) -> [usize; 4] {
    [
        (left * w as f32).floor().max(0.0) as usize,
        (top * h as f32).floor().max(0.0) as usize,
        (right * w as f32).ceil().max(0.0) as usize,
        (bottom * h as f32).ceil().max(0.0) as usize,
    ]
}

/// The same for the pixels inside `zone` only, or all of them without one.
/// Samples every fourth pixel of every fourth row.
pub fn changed_in(
    a: &[u8],
    b: &[u8],
    width: u32,
    height: u32,
    zone: Option<Zone>,
    ignored: Option<Zone>,
) -> f32 {
    const STEP: usize = 4;
    const TOLERANCE: u8 = 12;
    let (w, h) = (width as usize, height as usize);
    if a.len() != b.len() || a.len() < w * h * 3 || w == 0 || h == 0 {
        return 1.0;
    }
    let [left, top, right, bottom] = ignored.map_or([0; 4], |zone| in_pixels(zone, w, h));
    let [from, first, to, last] = zone.map_or([0, 0, w, h], |zone| in_pixels(zone, w, h));
    // The first sampled pixel of a row, and where the row ends.
    let to = to.min(w);
    let from = from.next_multiple_of(STEP).min(to);
    let mut changed = 0usize;
    let mut total = 0usize;
    for y in (first.next_multiple_of(STEP)..last.min(h)).step_by(STEP) {
        // What is looked at of this row: all of it, or what stands left and
        // right of the ignored part, the latter from the next sampled pixel
        // on.
        let spans = if left < right && (top..bottom).contains(&y) {
            [
                from..left.clamp(from, to),
                right.next_multiple_of(STEP).clamp(from, to)..to,
            ]
        } else {
            [from..to, to..to]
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

/// A frame as a JPEG whose long edge is at most `max_edge` and which is at most
/// `most` bytes. None when it cannot be made that small.
pub fn small_jpeg(frame: &Frame, max_edge: u32, most: usize) -> Option<Vec<u8>> {
    let (width, height) = fit(frame.width, frame.height, max_edge);
    let mut small = Frame {
        width,
        height,
        rgb: Vec::new(),
        ..*frame
    };
    let from = (frame.width, frame.height);
    shrink::<3>(&frame.rgb, from, (width, height), &mut small.rgb);
    [70, 45, 25]
        .iter()
        .filter_map(|&quality| encode_jpeg(&small, quality).ok())
        .find(|jpeg| jpeg.len() <= most)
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
        hub.attend(Duration::from_secs(60));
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
        hub.attend(Duration::from_secs(60));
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
            moving_since: None,
        };
        assert_eq!(settled_at(&idle, t0, quiet), t0 + ms(150));

        // The screen changed 80 ms after the action: the wait restarts there.
        let reacting = HubState {
            seq: 4,
            last_change: t0 + ms(80),
            moving_since: None,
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
                hub.wait_settled(
                    since,
                    Duration::from_millis(80),
                    Duration::from_secs(2),
                    Some(Duration::from_millis(20)),
                )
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
            hub.wait_settled(
                since,
                Duration::from_millis(100),
                max,
                Some(Duration::from_millis(20))
            )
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
    fn a_screen_is_moving_once_its_changes_have_followed_closely_for_a_while() {
        let ms = Duration::from_millis;
        let t0 = Instant::now();
        let mut state = HubState {
            seq: 1,
            last_change: t0,
            moving_since: None,
        };
        let change = |state: &mut HubState, at: Instant| {
            state.moving_since = Some(movement_start(state, at));
            state.last_change = at;
        };
        for step in 1..=10 {
            change(&mut state, t0 + ms(step * 100));
        }
        assert_eq!(state.moving_since, Some(t0 + ms(100)));
        assert!(!is_moving(&state, t0 + ms(850)), "not for long enough");
        assert!(is_moving(&state, t0 + ms(1000)));
        assert!(is_moving(&state, t0 + ms(1200)));
        assert!(!is_moving(&state, t0 + ms(1250)), "it has stopped");
        // After a pause the next change is a new beginning.
        change(&mut state, t0 + ms(1300));
        assert_eq!(state.moving_since, Some(t0 + ms(1300)));
        assert!(!is_moving(&state, t0 + ms(1400)));
        // What started with the action is the answer to it, not a game.
        assert!(!is_moving(&state, t0 + ms(1200)));
    }

    /// A video playing: the screen changes every 20 ms.
    fn playing(hub: &Arc<FrameHub>) -> tokio::task::JoinHandle<()> {
        let hub = hub.clone();
        tokio::spawn(async move {
            for i in 0..500u32 {
                let value = if i % 2 == 0 { 255 } else { 0 };
                hub.offer(16, 8, &mut solid(16, 8, value));
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
    }

    #[tokio::test]
    async fn a_screen_that_was_moving_before_is_not_waited_for() {
        let hub = FrameHub::new();
        hub.attend(Duration::from_secs(60));
        let video = playing(&hub);
        tokio::time::sleep(Duration::from_millis(1000)).await;
        let since = Instant::now();
        let (quiet, max) = (Duration::from_millis(150), Duration::from_millis(700));
        let moving = Duration::from_millis(60);
        hub.wait_settled(since, quiet, max, Some(moving))
            .await
            .unwrap();
        let waited = since.elapsed();
        assert!(
            waited >= moving && waited < Duration::from_millis(400),
            "returned after {waited:?}"
        );
        // Unless the caller knows that its own actions are what moved it.
        let since = Instant::now();
        hub.wait_settled(since, quiet, max, None).await.unwrap();
        assert!(since.elapsed() >= max);
        video.abort();
    }

    #[test]
    fn unattended_frames_are_put_aside_and_the_newest_is_found_when_asked() {
        let hub = FrameHub::new();
        hub.offer(16, 8, &mut solid(16, 8, 10));
        assert!(!hub.attended());
        for value in [60, 110, 160] {
            let mut rgb = solid(16, 8, value);
            hub.offer(16, 8, &mut rgb);
            assert_eq!(rgb.len(), 16 * 8 * 3, "the caller gets a buffer back");
        }
        assert_eq!(hub.state().seq, 1, "none of them was compared");
        assert_eq!(hub.latest().unwrap().rgb, solid(16, 8, 160));
        assert_eq!(hub.state().seq, 2, "only the newest was");
        // Asking for attention looks at what was put aside as well.
        hub.offer(16, 8, &mut solid(16, 8, 210));
        assert_eq!(hub.state().seq, 2);
        hub.attend(Duration::from_secs(60));
        assert_eq!(hub.state().seq, 3);
        assert!(hub.attended());
        for (value, seq) in [(20, 4), (70, 5)] {
            hub.offer(16, 8, &mut solid(16, 8, value));
            assert_eq!(hub.state().seq, seq, "every frame counts now");
        }
        // A shorter wish does not end a longer one.
        hub.attend(Duration::ZERO);
        assert!(hub.attended());
    }

    #[tokio::test]
    async fn a_look_that_is_too_old_is_taken_again() {
        let hub = FrameHub::new();
        hub.offer(16, 8, &mut solid(16, 8, 10));
        hub.looked();
        tokio::time::sleep(OLD_LOOK + Duration::from_millis(50)).await;
        let eyes = {
            let hub = hub.clone();
            tokio::spawn(async move {
                while !hub.attended() {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                hub.looked();
                hub.offer(16, 8, &mut solid(16, 8, 200));
            })
        };
        let frame = hub.wait_first(Duration::from_secs(3)).await.unwrap();
        assert_eq!(frame.rgb[0], 200);
        eyes.await.unwrap();
    }

    #[test]
    fn only_the_watched_part_counts() {
        let a = solid(64, 32, 0);
        let mut b = a.clone();
        // The bottom right quarter changes.
        for y in 16..32 {
            for x in 32..64 {
                let i = (y * 64 + x) * 3;
                b[i..i + 3].fill(255);
            }
        }
        assert_eq!(changed_in(&a, &b, 64, 32, None, None), 0.25);
        assert_eq!(
            changed_in(&a, &b, 64, 32, Some([0.5, 0.5, 1.0, 1.0]), None),
            1.0
        );
        assert_eq!(
            changed_in(&a, &b, 64, 32, Some([0.0, 0.0, 0.5, 1.0]), None),
            0.0
        );
        assert_eq!(
            changed_in(&a, &b, 64, 32, Some([0.0, 0.5, 1.0, 1.0]), None),
            0.5
        );
        // Nothing in it, or beyond the edge: no change, and no panic.
        assert_eq!(
            changed_in(&a, &b, 64, 32, Some([0.5, 0.5, 0.5, 0.5]), None),
            0.0
        );
        assert_eq!(
            changed_in(&a, &b, 64, 32, Some([2.0, 2.0, 3.0, 3.0]), None),
            0.0
        );
        // The bar over part of it does not count.
        let half = Some([0.0, 0.5, 1.0, 1.0]);
        let bar = Some([0.5, 0.5, 1.0, 1.0]);
        assert_eq!(changed_in(&a, &b, 64, 32, half, bar), 0.0);
        assert_eq!(changed_in(&a, &b[..9], 64, 32, None, None), 1.0);
    }

    #[tokio::test]
    async fn watching_ends_with_a_change_in_the_right_place() {
        let hub = FrameHub::new();
        let start = solid(64, 32, 0);
        hub.offer(64, 32, &mut start.clone());
        let from = hub.latest().unwrap();
        let right = Some([0.5, 0.0, 1.0, 1.0]);
        let painted = |columns: std::ops::Range<usize>| {
            let mut rgb = start.clone();
            for y in 0..32 {
                for x in columns.clone() {
                    let i = (y * 64 + x) * 3;
                    rgb[i..i + 3].fill(255);
                }
            }
            rgb
        };
        let screen = {
            let (hub, left, all) = (hub.clone(), painted(0..16), painted(0..48));
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(40)).await;
                hub.offer(64, 32, &mut left.clone());
                tokio::time::sleep(Duration::from_millis(80)).await;
                hub.offer(64, 32, &mut all.clone());
            })
        };
        let began = Instant::now();
        assert!(hub.wait_changed(&from, right, Duration::from_secs(5)).await);
        let waited = began.elapsed();
        assert!(
            waited >= Duration::from_millis(110) && waited < Duration::from_secs(2),
            "returned after {waited:?}"
        );
        screen.await.unwrap();
        // It had changed before the watch began: that is an answer too.
        assert!(hub.wait_changed(&from, None, Duration::from_secs(5)).await);
        // A screen that rests is watched to the end.
        let now = hub.latest().unwrap();
        let began = Instant::now();
        assert!(
            !hub.wait_changed(&now, None, Duration::from_millis(60))
                .await
        );
        assert!(began.elapsed() >= Duration::from_millis(60));
        // Another size is another screen.
        hub.offer(32, 32, &mut solid(32, 32, 0));
        assert!(hub.wait_changed(&now, right, Duration::from_secs(5)).await);
    }

    #[tokio::test]
    async fn a_bar_that_has_gone_since_is_not_the_change_that_was_watched_for() {
        let hub = FrameHub::new();
        let lower = Some([0.0, 0.5, 1.0, 1.0]);
        hub.ignore(lower);
        hub.offer(16, 8, &mut solid(16, 8, 10));
        let shown = hub.latest().unwrap();
        assert_eq!(shown.bar, lower);
        // The bar goes, and what was under it shows again.
        hub.ignore(None);
        let mut without = solid(16, 8, 10);
        without[16 * 4 * 3..].fill(200);
        hub.offer(16, 8, &mut without);
        let moment = Duration::from_millis(30);
        assert!(!hub.wait_changed(&shown, None, moment).await);
        hub.offer(16, 8, &mut solid(16, 8, 90));
        assert!(hub.wait_changed(&shown, None, moment).await);
    }

    #[test]
    fn only_the_screen_that_is_looked_at_gives_frames() {
        let hub = FrameHub::new();
        hub.attend(Duration::from_secs(60));
        let feed = Feed::new(hub.clone(), vec![(16, 8), (8, 4)], Some(0));
        feed.frame(0, &mut solid(16, 8, 10));
        assert!(!feed.show(1), "it has given no picture yet");
        assert!(!feed.show(7), "there is no such screen");
        assert_eq!(feed.active(), 0);
        for value in [50, 100, 150] {
            let mut rgb = solid(8, 4, value);
            feed.frame(1, &mut rgb);
            assert_eq!(rgb.len(), 8 * 4 * 3, "the caller gets a buffer back");
        }
        assert_eq!(hub.state().seq, 1, "the other screen was not compared");

        assert!(feed.show(1));
        assert_eq!(feed.active(), 1);
        let frame = hub.latest().unwrap();
        assert_eq!((frame.width, frame.height), (8, 4));
        assert_eq!(frame.rgb, solid(8, 4, 150), "the newest of it");
        // Back to one that rested all the while.
        assert!(feed.show(0));
        assert_eq!(hub.latest().unwrap().rgb, solid(16, 8, 10));
        // Or that moved on in the meantime.
        assert!(feed.show(1));
        feed.frame(0, &mut solid(16, 8, 77));
        assert!(feed.show(0) && feed.show(0));
        assert_eq!(hub.latest().unwrap().rgb, solid(16, 8, 77));
    }

    #[test]
    fn the_bar_counts_only_on_the_screen_it_is_on() {
        let half = Some([0.0, 0.0, 0.5, 1.0]);
        let on = |bar_on| {
            let hub = FrameHub::new();
            hub.ignore(half);
            let feed = Feed::new(hub.clone(), vec![(16, 8), (16, 8)], bar_on);
            feed.frame(0, &mut solid(16, 8, 10));
            feed.frame(1, &mut solid(16, 8, 20));
            let first = hub.bar();
            assert!(feed.show(1));
            (first, hub.bar())
        };
        assert_eq!(on(Some(0)), (half, None));
        assert_eq!(on(Some(1)), (None, half));
        assert_eq!(on(None), (half, half));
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
    fn a_small_picture_keeps_to_its_edge_and_its_size() {
        let mut state = 7u32;
        let mut noise = || {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (state >> 16) as u8
        };
        let frame = Frame {
            seq: 1,
            width: 1600,
            height: 900,
            rgb: (0..1600 * 900 * 3).map(|_| noise()).collect(),
            bar: None,
        };
        let jpeg = small_jpeg(&frame, 1024, 1_000_000).unwrap();
        assert!(jpeg.len() <= 1_000_000);
        // The size stands in the frame header: height, then width.
        let at = jpeg.windows(2).position(|two| two == [0xff, 0xc0]).unwrap();
        let edge = |at: usize| u16::from_be_bytes([jpeg[at], jpeg[at + 1]]);
        assert_eq!((edge(at + 7), edge(at + 5)), (1024, 576));
        assert!(small_jpeg(&frame, 1024, 1000).is_none());
    }

    #[test]
    fn jpeg_encoding_produces_a_jpeg() {
        let frame = Frame {
            seq: 1,
            width: 16,
            height: 8,
            rgb: solid(16, 8, 128),
            bar: None,
        };
        let jpeg = encode_jpeg(&frame, 70).unwrap();
        assert_eq!(&jpeg[..3], &[0xff, 0xd8, 0xff]);
    }
}
