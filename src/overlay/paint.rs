//! Draws the bar: a capsule with a living orb and the caption. The orb is a
//! few lobes melted into one soft shape that drifts and breathes, swells
//! with the voice, lines up while speech becomes text and draws in to a
//! core with a comet around it while Gesit works. How it looks is the
//! theme's: plain and dark, plain and light, or with a rim and a glow that
//! flow through the palette of the moment. Everything is computed per pixel
//! on the CPU into a small canvas, which is all an X11 window needs and
//! costs nothing while the bar is hidden; a frame in which only the orb
//! moved draws the orb's square alone.
//!
//! Lengths are in units, one unit being one pixel on a 96 dpi screen; the
//! canvas multiplies by its scale.

use super::text::Drawn;
use crate::config::Theme;

/// The height of a one-line bar, and the diameter of the bar when it has
/// nothing to say.
pub const BAR: f32 = 52.0;
/// The widest and tallest the bar gets.
pub const MAX_WIDTH: f32 = 680.0;
pub const MAX_HEIGHT: f32 = 116.0;
/// Room around the bar for its glow and its shadow.
pub const PAD: f32 = 28.0;
pub const CANVAS_WIDTH: f32 = MAX_WIDTH + 2.0 * PAD;
pub const CANVAS_HEIGHT: f32 = MAX_HEIGHT + 2.0 * PAD;
/// From the bar's left edge to where the caption starts, and from where it
/// ends to the right edge.
pub const TEXT_LEFT: f32 = 50.0;
pub const TEXT_RIGHT: f32 = 22.0;
/// The widest a caption may be drawn.
pub const TEXT_MAX: f32 = MAX_WIDTH - TEXT_LEFT - TEXT_RIGHT;
/// Space above and below the caption in a bar taller than one line.
pub const TEXT_INSET: f32 = 15.0;

/// A question's buttons: how tall they are, the room beside a label inside
/// its button, between two buttons, from the caption to the first, and from
/// the last to the end of the bar. In a one-line bar the last sits in the
/// bar's round end like the orb at its start; a taller bar has a wider
/// corner and gives it more room.
pub const CHOICE_HEIGHT: f32 = 30.0;
const CHOICE_PAD: f32 = 15.0;
const CHOICE_GAP: f32 = 8.0;
const CHOICES_LEFT: f32 = 16.0;
const CHOICES_RIGHT: f32 = (BAR - CHOICE_HEIGHT) / 2.0;
const CHOICES_RIGHT_TALL: f32 = 17.0;

/// How much wider than its caption a bar is for buttons whose labels are
/// this wide, in units.
pub fn choices_room(labels: &[f32]) -> f32 {
    if labels.is_empty() {
        return 0.0;
    }
    let buttons: f32 = labels.iter().map(|label| label + 2.0 * CHOICE_PAD).sum();
    let gaps = CHOICE_GAP * (labels.len() - 1) as f32;
    CHOICES_LEFT + buttons + gaps + CHOICES_RIGHT_TALL - TEXT_RIGHT
}

/// A rectangle on the canvas, in units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn holds(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

/// Where the bar is on its canvas: its left, top, width and height.
fn frame(look: &Look) -> (f32, f32, f32, f32) {
    let width = look.width.clamp(BAR, MAX_WIDTH);
    let height = look.height.clamp(BAR, MAX_HEIGHT);
    let top = if look.bottom {
        CANVAS_HEIGHT - PAD - height + look.shift
    } else {
        PAD - look.shift
    };
    ((CANVAS_WIDTH - width) / 2.0, top, width, height)
}

/// Where a question's buttons are, in the order of their labels: in a row
/// at the end of the bar, the last one nearest its edge.
pub fn choices(look: &Look, caption: &Drawn, scale: f32) -> Vec<Rect> {
    let (left, top, width, height) = frame(look);
    // The bar grows taller smoothly, and the buttons move with it.
    let tall = ((height - BAR) / 16.0).clamp(0.0, 1.0);
    let mut right = left + width - CHOICES_RIGHT - (CHOICES_RIGHT_TALL - CHOICES_RIGHT) * tall;
    let y = top + (height - CHOICE_HEIGHT) / 2.0;
    let mut spots: Vec<Rect> = caption
        .choices
        .iter()
        .rev()
        .map(|label| {
            let width = label.width as f32 / scale + 2.0 * CHOICE_PAD;
            right -= width;
            let spot = Rect {
                x: right,
                y,
                width,
                height: CHOICE_HEIGHT,
            };
            right -= CHOICE_GAP;
            spot
        })
        .collect();
    spots.reverse();
    spots
}

/// The orb: how large its lobes are and how far they drift from its centre
/// at rest, how far apart two still melt into one, and the slow periods of
/// their drift, in seconds.
const LOBE: f32 = 5.6;
const SPREAD: f32 = 3.2;
const MELT: f32 = 3.6;
const DRIFT: [f32; 4] = [3.7, 4.6, 5.3, 6.0];
/// The lobes while the speech is turned into text: how large, how far
/// apart, and how long one stretch and one travel of the shimmer take.
const BEAD: f32 = 3.5;
const BEADS_APART: f32 = 5.2;
const STRETCH: f32 = 1.6;
const SHIMMER: f32 = 1.1;
/// The core while Gesit works, and the comet that circles it: its radius,
/// how long one turn takes and how much of the circle its tail covers.
const CORE: f32 = 4.2;
const RING: f32 = 10.5;
const TURN: f32 = 1.25;
const TAIL: f32 = 4.2;
/// The disc that carries the check mark.
const ORB: f32 = 9.8;
/// How far the ring of a finished request spreads from the orb.
const BURST: f32 = 23.0;
/// One slow breath of a question waiting on its answer, in seconds.
const PULSE: f32 = 2.4;
const BODY: [f32; 3] = [0.055, 0.071, 0.094];
const TEXT: [f32; 3] = [0.953, 0.965, 0.973];
const QUIET: [f32; 3] = [0.64, 0.68, 0.73];

/// The colours and effects of a theme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub body: [f32; 3],
    body_alpha: f32,
    pub text: [f32; 3],
    /// Notes, hints and what fades.
    pub quiet: [f32; 3],
    /// Colour flows along a glowing rim and through the orb. Without it the
    /// bar is flat: a hairline, and a dot in the colour of the moment.
    flowing: bool,
    /// The hairline around a flat bar.
    line: [f32; 3],
    line_alpha: f32,
    shadow: f32,
    /// How far the colour of the moment is taken toward black, so that it
    /// still reads on a light bar.
    deepen: f32,
}

impl Style {
    pub fn of(theme: Theme) -> Self {
        match theme {
            Theme::Quiet => Style {
                body: [0.071, 0.078, 0.094],
                body_alpha: 0.97,
                text: TEXT,
                quiet: QUIET,
                flowing: false,
                line: [1.0; 3],
                line_alpha: 0.11,
                shadow: 0.24,
                deepen: 0.0,
            },
            Theme::Paper => Style {
                body: [0.976, 0.969, 0.953],
                body_alpha: 0.98,
                text: [0.106, 0.118, 0.141],
                quiet: [0.365, 0.384, 0.424],
                flowing: false,
                line: [0.0; 3],
                line_alpha: 0.14,
                shadow: 0.18,
                deepen: 0.3,
            },
            Theme::Aurora => Style {
                body: BODY,
                body_alpha: 0.95,
                text: TEXT,
                quiet: QUIET,
                flowing: true,
                line: [1.0; 3],
                line_alpha: 0.0,
                shadow: 0.34,
                deepen: 0.0,
            },
        }
    }
}

/// Three colours the orb, rim and glow move through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette(pub [[f32; 3]; 3]);

const fn rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
    ]
}

impl Palette {
    /// Listening and working: Gesit's own mint, through aqua to azure.
    pub const CALM: Palette = Palette([rgb(0x3ddc97), rgb(0x2ec4e6), rgb(0x4d8dff)]);
    /// Waiting for an answer.
    pub const WARM: Palette = Palette([rgb(0xffb648), rgb(0xff8a4c), rgb(0xffd76a)]);
    /// Something went wrong.
    pub const FAIL: Palette = Palette([rgb(0xff6b6b), rgb(0xff8fa3), rgb(0xffa45c)]);
    /// Finished.
    pub const DONE: Palette = Palette([rgb(0x3ddc97), rgb(0x7ef0c0), rgb(0x3ddc97)]);

    pub fn toward(&self, other: &Palette, amount: f32) -> Palette {
        let mut out = self.0;
        for (mine, theirs) in out.iter_mut().zip(other.0) {
            *mine = mix(*mine, theirs, amount);
        }
        Palette(out)
    }

    pub fn distance(&self, other: &Palette) -> f32 {
        let mut most = 0.0f32;
        for (mine, theirs) in self.0.iter().zip(other.0) {
            for (a, b) in mine.iter().zip(theirs) {
                most = most.max((a - b).abs());
            }
        }
        most
    }
}

/// Everything that decides how one frame looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub width: f32,
    pub height: f32,
    /// 0 is invisible, 1 fully there.
    pub opacity: f32,
    /// How far the bar sits from its resting place, toward the screen edge.
    pub shift: f32,
    /// Where the flow of colour is in its cycle; grows with time.
    pub phase: f32,
    /// How loud the voice is, 0 to 1.
    pub level: f32,
    pub palette: Palette,
    /// How visible the caption is.
    pub text: f32,
    /// 0 writes the caption in the main colour, 1 in the quiet one.
    pub dim: f32,
    /// Seconds of the orb's own life: its drift, breath and turns. Stands
    /// still when the desktop asks for less motion.
    pub life: f32,
    /// How far the orb has become a check mark.
    pub check: f32,
    /// How much Gesit is at work: 1 while it acts.
    pub busy: f32,
    /// How far the lobes have lined up into the shimmer of transcribing.
    pub line: f32,
    /// How far the one ring of a finished request has spread, 0 to 1; at 1
    /// it is gone.
    pub ring: f32,
    /// How far the orb is through its flinch at an error, 0 to 1; at 1 it
    /// is at rest.
    pub flinch: f32,
    /// How far the orb has dimmed and sunk with words that were no request.
    pub fade: f32,
    /// How visible a question's buttons are.
    pub choices: f32,
    /// The button under the pointer, and the one being pressed.
    pub hover: Option<usize>,
    pub pressed: Option<usize>,
    /// The bar rests against the bottom of its canvas; false: the top.
    pub bottom: bool,
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Distance from a point to the edge of a rounded rectangle centred on the
/// origin; negative inside.
fn rounded(x: f32, y: f32, half_width: f32, half_height: f32, radius: f32) -> f32 {
    let qx = x.abs() - (half_width - radius);
    let qy = y.abs() - (half_height - radius);
    let (ox, oy) = (qx.max(0.0), qy.max(0.0));
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - radius
}

/// Distance from a point to a line segment.
fn segment(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let (cx, cy) = (a.0 + t * dx - px, a.1 + t * dy - py);
    (cx * cx + cy * cy).sqrt()
}

/// The smaller of two distances, with the corner between them rounded over
/// `melt`: two shapes that come near flow into one.
fn smooth_min(a: f32, b: f32, melt: f32) -> f32 {
    let h = (melt - (a - b).abs()).max(0.0) / melt;
    a.min(b) - h * h * melt * 0.25
}

impl Look {
    /// Everything but the orb is as in `other`: the capsule, its caption
    /// and its buttons look the same, so only the orb needs drawing again.
    fn same_frame(&self, other: &Look) -> bool {
        self.width == other.width
            && self.height == other.height
            && self.opacity == other.opacity
            && self.shift == other.shift
            && self.text == other.text
            && self.dim == other.dim
            && self.choices == other.choices
            && self.hover == other.hover
            && self.pressed == other.pressed
            && self.bottom == other.bottom
    }
}

/// The orb of one frame: three or four lobes that drift around its centre
/// and melt into one soft shape, never a still circle.
struct Orb {
    /// Each lobe's centre and radius, from the orb's centre, in units.
    lobes: [(f32, f32, f32); 4],
    melt: f32,
    /// Where the light inside it is brightest, and how wide it spreads.
    light: (f32, f32),
    glow: f32,
    /// How far from the centre anything of the orb can be.
    reach: f32,
}

impl Orb {
    fn of(look: &Look) -> Orb {
        use std::f32::consts::{FRAC_PI_2, PI, TAU};
        let t = look.life;
        let level = look.level.clamp(0.0, 1.0);
        let line = look.line.clamp(0.0, 1.0);
        let busy = look.busy.clamp(0.0, 1.0);
        let check = look.check.clamp(0.0, 1.0);
        // The flinch of an error: a quick contraction that lets go slowly.
        let flinch = if look.flinch < 1.0 {
            let eased = 1.0 - (1.0 - look.flinch.max(0.0)).powi(2);
            0.2 * (PI * eased).sin()
        } else {
            0.0
        };
        let breath = 1.0 + 0.05 * (TAU * t / 4.2).sin();
        let stretch = 0.6 + 0.4 * (TAU * t / STRETCH).sin();
        let mut lobes = [(0.0, 0.0, 0.0); 4];
        for (i, lobe) in lobes.iter_mut().enumerate() {
            let n = i as f32;
            let turn = if i % 2 == 0 { 1.0 } else { -1.0 };
            // At rest the lobes drift slowly around the centre; a voice
            // pushes them out and makes them restless.
            let angle =
                n * FRAC_PI_2 + turn * TAU * t / DRIFT[i] + level * 0.7 * (t * 2.9 + n * 1.7).sin();
            let out = SPREAD * (0.75 + 0.25 * (TAU * t / (DRIFT[i] * 0.8) + n).sin())
                + level * 3.4 * (0.6 + 0.4 * (t * 3.7 + n * 2.1).sin());
            let (mut x, mut y) = (out * angle.cos(), out * angle.sin());
            let mut r = LOBE
                * (0.9 + 0.1 * (TAU * t / DRIFT[(i + 1) % 4] + n * 0.9).sin())
                * breath
                * (1.0 + 0.45 * level * (0.8 + 0.2 * (t * 4.3 + n).sin()));
            // Transcribing: in a row, stretching and gathering, with a
            // wave running along it.
            let row_x = (n - 1.5) * BEADS_APART * stretch;
            let row_y = 0.9 * (TAU * t / SHIMMER - n * 0.9).sin();
            x += (row_x - x) * line;
            y += (row_y - y) * line;
            r += (BEAD - r) * line;
            // At work: drawn in to a small core that still breathes.
            x *= 1.0 - 0.85 * busy;
            y *= 1.0 - 0.85 * busy;
            r += (CORE * (1.0 + 0.04 * (TAU * t / 3.2).sin()) - r) * busy;
            // Finished: gathered into the disc that carries the check.
            x *= 1.0 - 0.85 * check;
            y *= 1.0 - 0.85 * check;
            r += (ORB - r) * check;
            *lobe = (x * (1.0 - flinch), y * (1.0 - flinch), r * (1.0 - flinch));
        }
        let rest_light = (
            1.8 * (TAU * t / 5.1).sin(),
            -1.5 + 1.0 * (TAU * t / 4.4).cos(),
        );
        let row_light = (2.0 * BEADS_APART * stretch * (TAU * t / SHIMMER).sin(), 0.0);
        let light = (
            rest_light.0 + (row_light.0 - rest_light.0) * line,
            rest_light.1 + (row_light.1 - rest_light.1) * line,
        );
        let size = lobes.iter().map(|l| l.2).sum::<f32>() / 4.0;
        // In a row the beads stay a little apart.
        let melt = MELT * (1.0 + 0.3 * level) * (1.0 - 0.45 * line);
        let reach = lobes
            .iter()
            .map(|(x, y, r)| (x * x + y * y).sqrt() + r)
            .fold(0.0, f32::max)
            + melt * 0.25
            + 1.0;
        Orb {
            lobes,
            melt,
            light,
            glow: (size * (0.75 - 0.25 * line)).max(2.0),
            reach,
        }
    }

    /// Distance from a point to the orb's outline, negative inside, and
    /// how near each lobe is to it.
    fn distance(&self, x: f32, y: f32) -> (f32, [f32; 4]) {
        // Written out plainly: this runs for every pixel near the orb.
        let mut each = [0.0; 4];
        for (d, &(cx, cy, r)) in each.iter_mut().zip(&self.lobes) {
            let (dx, dy) = (x - cx, y - cy);
            *d = (dx * dx + dy * dy).sqrt() - r;
        }
        let mut field = each[0];
        for &d in &each[1..] {
            field = smooth_min(field, d, self.melt);
        }
        (field, each)
    }

    /// How bright the light inside is at a point, 0 to 1.
    fn lit(&self, x: f32, y: f32) -> f32 {
        let (dx, dy) = (x - self.light.0, y - self.light.1);
        (-(dx * dx + dy * dy) / (2.0 * self.glow * self.glow)).exp()
    }
}

/// One pixel being built up, colour premultiplied by alpha.
#[derive(Clone, Copy, Default)]
struct Pixel {
    rgb: [f32; 3],
    alpha: f32,
}

impl Pixel {
    fn over(&mut self, colour: [f32; 3], alpha: f32) {
        let alpha = alpha.clamp(0.0, 1.0);
        let under = 1.0 - alpha;
        for (mine, theirs) in self.rgb.iter_mut().zip(colour) {
            *mine = theirs * alpha + *mine * under;
        }
        self.alpha = alpha + self.alpha * under;
    }
}

/// A rectangle of device pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Area {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Area {
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn union(&self, other: &Area) -> Area {
        if self.is_empty() {
            return *other;
        }
        if other.is_empty() {
            return *self;
        }
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Area {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }
}

/// The picture of the bar: as many bytes as the window has pixels, in the
/// order X11 wants them (blue, green, red, alpha; colour premultiplied).
pub struct Canvas {
    pub scale: f32,
    pub width: usize,
    pub height: usize,
    pub bytes: Vec<u8>,
    style: Style,
    /// What the last frame covered, to be wiped by the next.
    last: Area,
    /// The look and the caption of the last frame, so that a frame in which
    /// only the orb moved draws the orb alone.
    drawn: Option<(Look, CaptionKey)>,
}

/// What tells one caption from another without reading its pixels.
type CaptionKey = (u64, usize, usize, usize);

fn caption_key(caption: &Drawn) -> Option<CaptionKey> {
    // A caption made by hand has no stamp: only an empty one is known.
    let known = caption.stamp != 0 || (caption.main.is_empty() && caption.choices.is_empty());
    known.then_some((
        caption.stamp,
        caption.width,
        caption.height,
        caption.choices.len(),
    ))
}

impl Canvas {
    /// A canvas in the look Gesit is known by, with its flowing colour: the
    /// mark of the settings window.
    pub fn new(scale: f32) -> Self {
        Self::themed(scale, Theme::Aurora)
    }

    pub fn themed(scale: f32, theme: Theme) -> Self {
        let width = (CANVAS_WIDTH * scale).ceil() as usize;
        let height = (CANVAS_HEIGHT * scale).ceil() as usize;
        Self {
            scale,
            width,
            height,
            bytes: vec![0; width * height * 4],
            style: Style::of(theme),
            last: Area::default(),
            drawn: None,
        }
    }

    fn wipe(&mut self, area: Area) {
        for row in area.y..area.y + area.height {
            let start = (row * self.width + area.x) * 4;
            self.bytes[start..start + area.width * 4].fill(0);
        }
    }

    /// The rows of `area`, packed, as X11's PutImage takes them.
    #[cfg(target_os = "linux")]
    pub fn rows(&self, area: Area) -> Vec<u8> {
        let mut out = Vec::with_capacity(area.width * area.height * 4);
        for row in area.y..area.y + area.height {
            let start = (row * self.width + area.x) * 4;
            out.extend_from_slice(&self.bytes[start..start + area.width * 4]);
        }
        out
    }

    /// Draws one frame and returns the part of the canvas that changed.
    pub fn draw(&mut self, look: &Look, caption: &Drawn) -> Area {
        use std::f32::consts::TAU;
        let previous = self.last;
        let before = self.drawn.take();
        if look.opacity <= 0.002 {
            self.wipe(previous);
            self.last = Area::default();
            return previous;
        }
        let scale = self.scale;
        let style = self.style;
        let (left, top, width, height) = frame(look);
        let radius = (height / 2.0).min(BAR / 2.0);
        let centre_x = CANVAS_WIDTH / 2.0;
        let centre_y = top + height / 2.0;
        let (half_width, half_height) = (width / 2.0, height / 2.0);
        let level = look.level.clamp(0.0, 1.0);

        // The pixels between two corners, in units, within the canvas.
        let (canvas_width, canvas_height) = (self.width, self.height);
        let span = |x0: f32, y0: f32, x1: f32, y1: f32| {
            let x = (x0 * scale).floor().max(0.0) as usize;
            let y = (y0 * scale).floor().max(0.0) as usize;
            let right = ((x1 * scale).ceil().max(0.0) as usize).min(canvas_width);
            let bottom = ((y1 * scale).ceil().max(0.0) as usize).min(canvas_height);
            Area {
                x: x.min(right),
                y: y.min(bottom),
                width: right.saturating_sub(x),
                height: bottom.saturating_sub(y),
            }
        };
        // The part of the canvas this frame can touch.
        let area = span(
            left - PAD,
            top - PAD,
            left + width + PAD,
            top + height + PAD,
        );

        // The orb sits in the bar's round start; words that were no request
        // let it sink a little as they fade.
        let orb_x = left + BAR / 2.0;
        let orb_y = top + BAR / 2.0 + 2.5 * look.fade;
        let orb = Orb::of(look);
        let orb_alpha = 1.0 - 0.55 * look.fade.clamp(0.0, 1.0);

        // When only the orb moved, only its square is drawn again: a plain
        // bar at rest sends a small patch, not the whole capsule. A flowing
        // bar's rim moves everywhere, and a question's edge breathes.
        let key = caption_key(caption);
        let only_orb = !style.flowing
            && look.choices <= 0.004
            && previous == area
            && key.is_some()
            && before.is_some_and(|(was, was_key)| was.same_frame(look) && Some(was_key) == key);
        let region = if only_orb {
            let square = span(
                orb_x - BAR / 2.0,
                orb_y - BAR / 2.0,
                orb_x + BAR / 2.0,
                orb_y + BAR / 2.0,
            );
            // Kept within what the frame covers.
            let x = square.x.max(area.x);
            let y = square.y.max(area.y);
            let right = (square.x + square.width).min(area.x + area.width);
            let bottom = (square.y + square.height).min(area.y + area.height);
            Area {
                x,
                y,
                width: right.saturating_sub(x),
                height: bottom.saturating_sub(y),
            }
        } else {
            area
        };
        self.wipe(if only_orb { region } else { previous });

        // The flow of colour runs along the bar. It is worked out once per
        // column, for the top and the bottom of the bar, and blended between.
        let [first, second, third] = look.palette.0;
        // The colour of the moment, as a flat bar wears it.
        let accent = mix(first, [0.0; 3], style.deepen);
        let flow = |x: f32, lead: f32| {
            let along = (x - centre_x) / 120.0;
            let one = 0.5 + 0.5 * (along * 2.2 - look.phase * 1.7 + lead).sin();
            let two = 0.5 + 0.5 * (along * 1.3 + look.phase * 1.1 + 2.0 + lead).sin();
            mix(mix(first, second, one), third, two * 0.65)
        };
        let columns: Vec<([f32; 3], [f32; 3])> = (region.x..region.x + region.width)
            .map(|px| {
                if !style.flowing {
                    return (accent, accent);
                }
                let x = (px as f32 + 0.5) / scale;
                (flow(x, 0.0), flow(x, 0.9))
            })
            .collect();

        // A question waiting on its answer: its edge breathes, slowly, in
        // the colour of the moment.
        let breath = 0.5 - 0.5 * (TAU * look.life / PULSE).cos();
        let attention = look.choices.clamp(0.0, 1.0) * (0.12 + 0.4 * breath);
        let halo = 3.0 + 9.0 * level;
        let glow_reach = if style.flowing {
            (13.0 + 11.0 * level).min(PAD - 2.0)
        } else {
            // Nothing glows: only the edge's own softness is outside.
            1.0
        };
        let glow_strength = (0.36 + 0.4 * level) * (1.0 + 0.6 * attention);
        // The lobes' colours in the flowing theme: the palette around it.
        let lobe_colours = [first, second, third, mix(first, third, 0.5)];
        // The comet that circles the core while Gesit works.
        let head = TAU * look.life / TURN;
        // The one ring of a finished request, spreading with an ease-out
        // and fading as it goes.
        let burst = (look.ring < 1.0).then(|| {
            let p = look.ring.clamp(0.0, 1.0);
            let spread = 1.0 - (-8.0 * p).exp2();
            let reach = ORB + (BURST - ORB) * spread;
            (reach, 0.8 + 0.7 * p, 0.5 * (1.0 - p) * (1.0 - p))
        });
        let mut orb_reach = orb.reach + if style.flowing { halo * 3.0 } else { 0.0 };
        if look.busy > 0.01 {
            orb_reach = orb_reach.max(RING + 2.0);
        }
        if let Some((reach, thick, _)) = burst {
            orb_reach = orb_reach.max(reach + thick + 1.0);
        }

        // Where the caption sits, in pixels. It slides the last few units
        // into place as it fades in.
        let slide = (1.0 - look.text.clamp(0.0, 1.0)) * 6.0;
        let text_x = ((left + TEXT_LEFT + slide) * scale).round() as i64;
        let text_top = if height > BAR + 0.5 {
            top + TEXT_INSET
        } else {
            top + (BAR - caption.height as f32 / scale) / 2.0
        };
        let text_y = (text_top * scale).round() as i64;
        // The caption fades out toward the bar's right edge while the bar is
        // still opening, and is whole once it is open.
        let text_end = left + width - 8.0;

        // A question's buttons, and where each label starts, in pixels.
        let spots = if look.choices > 0.004 {
            choices(look, caption, scale)
        } else {
            Vec::new()
        };
        let labels: Vec<(i64, i64)> = spots
            .iter()
            .zip(&caption.choices)
            .map(|(spot, label)| {
                let x = spot.x + (spot.width - label.width as f32 / scale) / 2.0;
                let y = spot.y + (spot.height - label.height as f32 / scale) / 2.0;
                ((x * scale).round() as i64, (y * scale).round() as i64)
            })
            .collect();
        let buttons_from = spots.first().map_or(f32::MAX, |spot| spot.x - 1.0);

        for py in region.y..region.y + region.height {
            let y = (py as f32 + 0.5) / scale;
            let down = ((y - top) / height).clamp(0.0, 1.0);
            for px in region.x..region.x + region.width {
                let x = (px as f32 + 0.5) / scale;
                let edge = rounded(x - centre_x, y - centre_y, half_width, half_height, radius);
                let cast = rounded(
                    x - centre_x,
                    y - centre_y - 7.0,
                    half_width,
                    half_height,
                    radius,
                );
                if edge > glow_reach && cast > 20.0 {
                    continue;
                }
                let (above, below) = columns[px - region.x];
                let colour = mix(above, below, down);
                let mut pixel = Pixel::default();

                // The shadow: the bar's own shape, lower and soft.
                if cast < 20.0 && edge > -1.0 {
                    let fall = 1.0 - (cast / 20.0).clamp(0.0, 1.0);
                    pixel.over([0.0; 3], style.shadow * fall * fall);
                }
                // The glow, in the colour of the moment, wider with the voice.
                if style.flowing && edge > -1.0 && edge < glow_reach {
                    let fall = 1.0 - (edge.max(0.0) / glow_reach);
                    pixel.over(colour, glow_strength * fall * fall * fall);
                }
                // The body.
                let inside = (0.5 - edge * scale).clamp(0.0, 1.0);
                if inside > 0.0 && style.flowing {
                    pixel.over(mix(BODY, colour, 0.05), style.body_alpha * inside);
                    // The rim, just inside the edge.
                    let rim = ((0.9 - (edge + 0.9).abs()) * scale + 0.5).clamp(0.0, 1.0);
                    if rim > 0.0 {
                        pixel.over(mix(colour, [1.0; 3], 0.12), 0.85 * rim * inside);
                    }
                } else if inside > 0.0 {
                    pixel.over(style.body, style.body_alpha * inside);
                    // A hairline, so the bar keeps its shape on any desktop.
                    let line = ((0.5 - (edge + 0.5).abs()) * scale + 0.5).clamp(0.0, 1.0);
                    pixel.over(style.line, style.line_alpha * line * inside);
                    if attention > 0.0 {
                        let band = ((1.1 - (edge + 1.1).abs()) * scale + 0.5).clamp(0.0, 1.0);
                        pixel.over(accent, attention * band * inside);
                    }
                }

                // The orb, and what moves around it.
                let (dx, dy) = (x - orb_x, y - orb_y);
                let near = dx * dx + dy * dy;
                if inside > 0.0 && near < orb_reach * orb_reach {
                    let from_orb = near.sqrt();
                    let (field, each) = orb.distance(dx, dy);
                    // In the flowing theme each lobe carries its own colour
                    // of the palette, and they blend where they melt.
                    let tint = if style.flowing {
                        let mut sum = [0.0; 3];
                        let mut weight = 0.0;
                        for (d, colour) in each.iter().zip(&lobe_colours) {
                            // Nearer lobes weigh more, without an exp per lobe.
                            let apart = 1.0 + 0.4 * (d - field);
                            let w = 1.0 / (apart * apart);
                            weight += w;
                            sum[0] += colour[0] * w;
                            sum[1] += colour[1] * w;
                            sum[2] += colour[2] * w;
                        }
                        [sum[0] / weight, sum[1] / weight, sum[2] / weight]
                    } else {
                        accent
                    };
                    // A soft light around it, only where things glow.
                    if style.flowing && field > 0.0 {
                        let fall = (-field / halo).exp();
                        pixel.over(tint, (0.2 + 0.45 * level) * fall * inside * orb_alpha);
                    }
                    // The ring of a finished request.
                    if let Some((reach, thick, strength)) = burst {
                        let ring =
                            (0.5 - ((from_orb - reach).abs() - thick) * scale).clamp(0.0, 1.0);
                        if ring > 0.0 {
                            let shade = if style.flowing { first } else { accent };
                            pixel.over(shade, strength * ring * inside);
                        }
                    }
                    // At work: a comet circles the core, its tail fading
                    // and thinning behind it.
                    if look.busy > 0.01 && (from_orb - RING).abs() < 2.0 {
                        let behind = (head - dy.atan2(dx)).rem_euclid(TAU);
                        let tail = (1.0 - behind / TAIL).max(0.0);
                        if tail > 0.0 {
                            let thick = 0.45 + 0.55 * tail;
                            let ring =
                                (0.5 - ((from_orb - RING).abs() - thick) * scale).clamp(0.0, 1.0);
                            let shade = if style.flowing {
                                mix(second, first, tail)
                            } else {
                                accent
                            };
                            pixel.over(
                                shade,
                                0.95 * look.busy * ring * tail.powf(1.4) * inside * orb_alpha,
                            );
                        }
                    }
                    let cover = (0.5 - field * scale).clamp(0.0, 1.0);
                    if cover > 0.0 {
                        // One light, brighter toward a core that wanders.
                        let light = orb.lit(dx, dy);
                        let body = if style.flowing {
                            mix(mix(tint, [1.0; 3], 0.5 * light), first, 0.6 * look.check)
                        } else {
                            mix(accent, [1.0; 3], 0.3 * light * (1.0 - look.check))
                        };
                        pixel.over(body, cover * inside * orb_alpha);
                        if look.check > 0.01 {
                            let stroke = segment(dx, dy, (-4.4, 0.4), (-1.4, 3.3)).min(segment(
                                dx,
                                dy,
                                (-1.4, 3.3),
                                (4.6, -3.3),
                            ));
                            let mark = (0.5 - (stroke - 1.05) * scale).clamp(0.0, 1.0);
                            let ink = if style.flowing { BODY } else { style.body };
                            pixel.over(ink, mark * look.check * cover * inside);
                        }
                    }
                }

                // The caption, revealed as the bar opens over it.
                if look.text > 0.004 && inside > 0.0 && !caption.main.is_empty() {
                    let (cx, cy) = (px as i64 - text_x, py as i64 - text_y);
                    if cx >= 0
                        && cy >= 0
                        && (cx as usize) < caption.width
                        && (cy as usize) < caption.height
                    {
                        let at = cy as usize * caption.width + cx as usize;
                        let reveal = ((text_end - x) / 12.0).clamp(0.0, 1.0);
                        let show = look.text * reveal * inside;
                        let main = caption.main[at] as f32 / 255.0;
                        if main > 0.0 {
                            pixel.over(mix(style.text, style.quiet, look.dim), main * show);
                        }
                        let note = caption.note[at] as f32 / 255.0;
                        if note > 0.0 {
                            pixel.over(style.quiet, note * show);
                        }
                    }
                }

                // The buttons: the answer that goes ahead is filled with
                // the colour of the moment, the other is a quiet shape.
                if inside > 0.0 && x >= buttons_from {
                    for (index, (spot, label)) in spots.iter().zip(&caption.choices).enumerate() {
                        let edge = rounded(
                            x - spot.x - spot.width / 2.0,
                            y - spot.y - spot.height / 2.0,
                            spot.width / 2.0,
                            spot.height / 2.0,
                            spot.height / 2.0,
                        );
                        let cover = (0.5 - edge * scale).clamp(0.0, 1.0) * look.choices * inside;
                        if cover <= 0.0 {
                            continue;
                        }
                        let main = index + 1 == spots.len();
                        let pressed = look.pressed == Some(index);
                        let hover = look.hover == Some(index) && !pressed;
                        let ink = if main {
                            let fill = match (pressed, hover) {
                                (true, _) => mix(first, BODY, 0.2),
                                (_, true) => mix(first, [1.0; 3], 0.22),
                                _ => first,
                            };
                            pixel.over(fill, cover);
                            BODY
                        } else {
                            let strength = match (pressed, hover) {
                                (true, _) => 0.07,
                                (_, true) => 0.22,
                                _ => 0.12,
                            };
                            pixel.over(style.text, strength * cover);
                            style.text
                        };
                        let (cx, cy) = (px as i64 - labels[index].0, py as i64 - labels[index].1);
                        if cx >= 0
                            && cy >= 0
                            && (cx as usize) < label.width
                            && (cy as usize) < label.height
                        {
                            let letter = label.mask[cy as usize * label.width + cx as usize];
                            pixel.over(ink, letter as f32 / 255.0 * cover);
                        }
                    }
                }

                if pixel.alpha <= 0.0 {
                    continue;
                }
                let to_byte = |v: f32| (v * look.opacity * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
                let at = (py * self.width + px) * 4;
                self.bytes[at] = to_byte(pixel.rgb[2]);
                self.bytes[at + 1] = to_byte(pixel.rgb[1]);
                self.bytes[at + 2] = to_byte(pixel.rgb[0]);
                self.bytes[at + 3] = to_byte(pixel.alpha);
            }
        }
        self.last = area;
        self.drawn = key.map(|key| (*look, key));
        if only_orb {
            region
        } else {
            previous.union(&area)
        }
    }

    /// The canvas over a plain backdrop, as packed RGB: what the bar looks
    /// like on a desktop of that colour.
    pub fn over(&self, backdrop: [u8; 3]) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.width * self.height * 3);
        for pixel in self.bytes.as_chunks::<4>().0 {
            let under = 255 - pixel[3] as u32;
            for channel in [2, 1, 0] {
                let value = pixel[channel] as u32 + backdrop[2 - channel] as u32 * under / 255;
                out.push(value.min(255) as u8);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> Look {
        Look {
            width: BAR,
            height: BAR,
            opacity: 1.0,
            shift: 0.0,
            phase: 0.3,
            level: 0.0,
            palette: Palette::CALM,
            text: 0.0,
            dim: 0.0,
            life: 0.3,
            check: 0.0,
            busy: 0.0,
            line: 0.0,
            ring: 1.0,
            flinch: 1.0,
            fade: 0.0,
            choices: 0.0,
            hover: None,
            pressed: None,
            bottom: true,
        }
    }

    fn alpha_at(canvas: &Canvas, x: f32, y: f32) -> u8 {
        let (px, py) = ((x * canvas.scale) as usize, (y * canvas.scale) as usize);
        canvas.bytes[(py * canvas.width + px) * 4 + 3]
    }

    #[test]
    fn the_resting_bar_is_a_disc_at_the_bottom_centre() {
        let mut canvas = Canvas::new(2.0);
        let area = canvas.draw(&look(), &Drawn::default());
        assert!(!area.is_empty());
        let (cx, cy) = (CANVAS_WIDTH / 2.0, CANVAS_HEIGHT - PAD - BAR / 2.0);
        // Solid in the middle, nothing far to the side or at the top.
        assert!(alpha_at(&canvas, cx, cy) > 235);
        assert_eq!(alpha_at(&canvas, cx - 200.0, cy), 0);
        assert_eq!(alpha_at(&canvas, cx, 4.0), 0);
        // The corner of its square is outside the disc: glow at most.
        assert!(alpha_at(&canvas, cx - 24.0, cy - 24.0) < 150);
    }

    /// A caption whose two buttons have labels this wide, in pixels.
    fn question(scale: f32) -> Drawn {
        let label = |units: f32| {
            let (width, height) = ((units * scale) as usize, (18.0 * scale) as usize);
            super::super::text::Label {
                width,
                height,
                mask: vec![0; width * height],
            }
        };
        Drawn {
            choices: vec![label(30.0), label(36.0)],
            ..Drawn::default()
        }
    }

    #[test]
    fn the_buttons_of_a_question_sit_in_a_row_at_the_end_of_the_bar() {
        let caption = question(2.0);
        let room = choices_room(&[30.0, 36.0]);
        let mut asking = look();
        // A caption 200 wide and its buttons.
        asking.width = TEXT_LEFT + 200.0 + room + TEXT_RIGHT;
        let spots = choices(&asking, &caption, 2.0);
        assert_eq!(spots.len(), 2);
        let (left, top, width, height) = frame(&asking);
        // The first starts clear of the caption, the last ends as far from
        // the bar's end as from its top and bottom.
        let gap = CHOICES_LEFT + CHOICES_RIGHT_TALL - CHOICES_RIGHT;
        assert!((spots[0].x - (left + TEXT_LEFT + 200.0 + gap)).abs() < 0.01);
        let end = spots[1].x + spots[1].width;
        assert!((left + width - end - (spots[1].y - top)).abs() < 0.01);
        assert!((spots[1].y + spots[1].height / 2.0 - (top + height / 2.0)).abs() < 0.01);
        assert!((spots[1].x - (spots[0].x + spots[0].width) - CHOICE_GAP).abs() < 0.01);
        assert!(spots[0].holds(spots[0].x + 1.0, spots[0].y + 1.0));
        assert!(!spots[0].holds(spots[1].x + 1.0, spots[1].y + 1.0));
        // In a taller bar they keep clear of its corner and of the caption.
        asking.height = MAX_HEIGHT;
        let tall = choices(&asking, &caption, 2.0);
        let (left, _, width, _) = frame(&asking);
        let end = tall[1].x + tall[1].width;
        assert!((left + width - end - CHOICES_RIGHT_TALL).abs() < 0.01);
        assert!((tall[0].x - (left + TEXT_LEFT + 200.0 + CHOICES_LEFT)).abs() < 0.01);
        // No buttons, no room.
        assert_eq!(choices_room(&[]), 0.0);
        assert!(choices(&asking, &Drawn::default(), 2.0).is_empty());
    }

    #[test]
    fn the_answer_that_goes_ahead_is_filled_and_lights_up_under_the_pointer() {
        let caption = question(2.0);
        let mut asking = look();
        asking.width = 420.0;
        asking.palette = Palette::WARM;
        let spots = choices(&asking, &caption, 2.0);
        // A place inside each button, clear of its label.
        let inside = |spot: &Rect| (spot.x + 7.0, spot.y + spot.height / 2.0);
        let colour_at = |canvas: &Canvas, (x, y): (f32, f32)| {
            let (px, py) = ((x * canvas.scale) as usize, (y * canvas.scale) as usize);
            let at = (py * canvas.width + px) * 4;
            canvas.bytes[at..at + 3]
                .iter()
                .map(|&b| b as u32)
                .sum::<u32>()
        };
        let mut canvas = Canvas::new(2.0);
        canvas.draw(&asking, &caption);
        let (bare_no, bare_yes) = (
            colour_at(&canvas, inside(&spots[0])),
            colour_at(&canvas, inside(&spots[1])),
        );
        asking.choices = 1.0;
        canvas.draw(&asking, &caption);
        let (no, yes) = (
            colour_at(&canvas, inside(&spots[0])),
            colour_at(&canvas, inside(&spots[1])),
        );
        // Both stand out from the bar, the one that goes ahead by far more.
        assert!(no > bare_no + 40, "{no} {bare_no}");
        assert!(yes > bare_yes + 300, "{yes} {bare_yes}");
        asking.hover = Some(0);
        canvas.draw(&asking, &caption);
        assert!(colour_at(&canvas, inside(&spots[0])) > no + 30);
        assert_eq!(colour_at(&canvas, inside(&spots[1])), yes);
        asking.pressed = Some(0);
        canvas.draw(&asking, &caption);
        assert!(colour_at(&canvas, inside(&spots[0])) < no);
    }

    /// How far apart two colours are in lightness, as WCAG counts it.
    fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
        let light = |colour: [f32; 3]| {
            let linear = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(colour[0]) + 0.7152 * linear(colour[1]) + 0.0722 * linear(colour[2])
        };
        let (a, b) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_theme_can_be_read() {
        for theme in Theme::ALL {
            let style = Style::of(theme);
            assert!(contrast(style.text, style.body) >= 7.0, "{theme:?}");
            assert!(contrast(style.quiet, style.body) >= 4.5, "{theme:?}");
            // The colours of the moment stand out from the bar as marks do.
            for palette in [Palette::CALM, Palette::WARM, Palette::FAIL, Palette::DONE] {
                let accent = mix(palette.0[0], [0.0; 3], style.deepen);
                assert!(contrast(accent, style.body) >= 3.0, "{theme:?} {palette:?}");
                // The answer that goes ahead is written on the colour itself.
                assert!(contrast(palette.0[0], BODY) >= 4.5, "{palette:?}");
            }
        }
    }

    #[test]
    fn a_plain_theme_has_no_glow_and_one_light() {
        let colour_at = |canvas: &Canvas, x: f32, y: f32| {
            let (px, py) = ((x * canvas.scale) as usize, (y * canvas.scale) as usize);
            let at = (py * canvas.width + px) * 4;
            [canvas.bytes[at + 2], canvas.bytes[at + 1], canvas.bytes[at]]
        };
        let (cx, cy) = (CANVAS_WIDTH / 2.0, CANVAS_HEIGHT - PAD - BAR / 2.0);
        let mut wide = look();
        wide.width = 300.0;
        wide.level = 1.0;
        for theme in [Theme::Quiet, Theme::Paper] {
            let mut canvas = Canvas::themed(2.0, theme);
            canvas.draw(&wide, &Drawn::default());
            // Above the bar there is its shadow and no colour, however
            // loud the voice.
            assert_eq!(
                colour_at(&canvas, cx, cy - BAR / 2.0 - 5.0),
                [0; 3],
                "{theme:?}"
            );
            // The body is one colour from end to end, not a flow.
            let (near, far) = (
                colour_at(&canvas, cx - 40.0, cy),
                colour_at(&canvas, cx + 120.0, cy),
            );
            assert_eq!(near, far, "{theme:?}");
            // The dot is where the orb was, in the colour of the moment.
            let dot = colour_at(&canvas, cx - 150.0 + BAR / 2.0, cy);
            assert_ne!(dot, near, "{theme:?}");
        }
        // The flowing theme does glow there.
        let mut canvas = Canvas::themed(2.0, Theme::Aurora);
        canvas.draw(&wide, &Drawn::default());
        assert_ne!(colour_at(&canvas, cx, cy - BAR / 2.0 - 5.0), [0; 3]);
    }

    #[test]
    fn a_ring_turns_around_the_dot_while_gesit_works() {
        // The lit pixels around the orb, beyond the reach of its core.
        let (cx, cy) = (CANVAS_WIDTH / 2.0, CANVAS_HEIGHT - PAD - BAR / 2.0);
        let lit = |canvas: &Canvas| -> Vec<usize> {
            canvas
                .bytes
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
                .filter(|(at, p)| {
                    let x = (at % canvas.width) as f32 / canvas.scale - cx;
                    let y = (at / canvas.width) as f32 / canvas.scale - cy;
                    let from = (x * x + y * y).sqrt();
                    p[1] > 150 && (RING - 1.5..RING + 1.5).contains(&from)
                })
                .map(|(at, _)| at)
                .collect()
        };
        let mut canvas = Canvas::themed(2.0, Theme::Quiet);
        canvas.draw(&look(), &Drawn::default());
        let resting = lit(&canvas).len();
        let mut working = look();
        working.busy = 1.0;
        canvas.draw(&working, &Drawn::default());
        let now = lit(&canvas);
        assert!(now.len() > resting + 40, "{} {resting}", now.len());
        // A moment later it has moved on around the core.
        working.life += TURN / 3.0;
        canvas.draw(&working, &Drawn::default());
        let later = lit(&canvas);
        let shared = later.iter().filter(|at| now.contains(at)).count();
        assert!(shared * 2 < now.len(), "{shared} of {}", now.len());
    }

    #[test]
    fn only_the_orb_is_drawn_again_while_nothing_else_moves() {
        let mut type_ = super::super::text::Typesetter::new();
        let caption = type_.draw(
            &super::super::text::Caption::new("Close Chrome"),
            TEXT_MAX,
            2.0,
        );
        let mut open = look();
        open.width = TEXT_LEFT + caption.width as f32 / 2.0 + TEXT_RIGHT;
        open.text = 1.0;
        for theme in [Theme::Quiet, Theme::Paper] {
            let mut canvas = Canvas::themed(2.0, theme);
            let whole = canvas.draw(&open, &caption);
            let mut later = open;
            later.life += 0.5;
            let patch = canvas.draw(&later, &caption);
            assert!(patch.width * 3 < whole.width, "{theme:?} {patch:?}");
            // The patch is what a whole frame would have drawn there.
            let mut fresh = Canvas::themed(2.0, theme);
            fresh.draw(&later, &caption);
            assert!(canvas.bytes == fresh.bytes, "{theme:?}");
            // Anything else that changes draws the whole bar again.
            later.text = 0.5;
            assert_eq!(canvas.draw(&later, &caption), whole, "{theme:?}");
        }
    }

    #[test]
    fn colour_never_exceeds_alpha() {
        let mut canvas = Canvas::new(1.0);
        let mut loud = look();
        loud.level = 1.0;
        loud.width = 400.0;
        canvas.draw(&loud, &Drawn::default());
        for pixel in canvas.bytes.as_chunks::<4>().0 {
            assert!(pixel[0] <= pixel[3] && pixel[1] <= pixel[3] && pixel[2] <= pixel[3]);
        }
    }

    #[test]
    fn an_invisible_bar_draws_nothing_and_wipes_the_last_frame() {
        let mut canvas = Canvas::new(1.0);
        let shown = canvas.draw(&look(), &Drawn::default());
        let mut gone = look();
        gone.opacity = 0.0;
        let wiped = canvas.draw(&gone, &Drawn::default());
        assert_eq!(wiped, shown);
        assert!(canvas.bytes.iter().all(|&b| b == 0));
        assert!(canvas.draw(&gone, &Drawn::default()).is_empty());
    }

    #[test]
    fn a_wider_bar_changes_a_wider_area_and_the_top_edge_mirrors_the_bottom() {
        let mut canvas = Canvas::new(1.0);
        let narrow = canvas.draw(&look(), &Drawn::default());
        let mut wide = look();
        wide.width = 400.0;
        let area = canvas.draw(&wide, &Drawn::default());
        assert!(area.width > narrow.width + 300);

        let mut top = look();
        top.bottom = false;
        let mut canvas = Canvas::new(1.0);
        canvas.draw(&top, &Drawn::default());
        assert!(alpha_at(&canvas, CANVAS_WIDTH / 2.0, PAD + BAR / 2.0) > 235);
    }

    #[test]
    fn the_caption_is_written_inside_an_open_bar() {
        let mut type_ = super::super::text::Typesetter::new();
        let caption = type_.draw(
            &super::super::text::Caption::new("Close Chrome"),
            TEXT_MAX,
            2.0,
        );
        let mut open = look();
        open.width = TEXT_LEFT + caption.width as f32 / 2.0 + TEXT_RIGHT;
        open.text = 1.0;
        let mut canvas = Canvas::new(2.0);
        canvas.draw(&open, &caption);
        // Somewhere in the text area a pixel is nearly white.
        let bright = canvas
            .bytes
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] > 215 && p[1] > 215 && p[2] > 215)
            .count();
        assert!(bright > 50, "{bright}");
    }

    /// What a frame costs at twice the size, as the bar moves on frame by
    /// frame. Run with `cargo test frame_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn frame_cost() {
        let mut type_ = super::super::text::Typesetter::new();
        let said = type_.draw(
            &super::super::text::Caption::new("Open the terminal and run apt update"),
            TEXT_MAX,
            2.0,
        );
        let empty = Drawn::default();
        let mut open = look();
        open.width = TEXT_LEFT + said.width as f32 / 2.0 + TEXT_RIGHT;
        open.text = 1.0;
        let mut working = look();
        working.busy = 1.0;
        let mut loud = look();
        loud.level = 0.8;
        let cases: [(&str, Look, &Drawn); 4] = [
            ("resting", look(), &empty),
            ("loud", loud, &empty),
            ("working", working, &empty),
            ("open", open, &said),
        ];
        for theme in Theme::ALL {
            for (name, base, caption) in &cases {
                let mut canvas = Canvas::themed(2.0, theme);
                let mut moving = *base;
                let frames = 60;
                let mut pixels = 0;
                let start = std::time::Instant::now();
                for frame in 0..frames {
                    moving.phase = base.phase + frame as f32 * 0.033;
                    moving.life = base.life + frame as f32 * 0.033;
                    let area = canvas.draw(&moving, caption);
                    pixels += area.width * area.height;
                }
                let each = start.elapsed().as_secs_f64() * 1e6 / frames as f64;
                println!(
                    "{theme:?} {name}: {each:.0} us a frame, {} pixels sent",
                    pixels / frames
                );
            }
        }
    }

    #[test]
    fn areas_join() {
        let a = Area {
            x: 10,
            y: 10,
            width: 10,
            height: 10,
        };
        let b = Area {
            x: 15,
            y: 0,
            width: 20,
            height: 12,
        };
        assert_eq!(
            a.union(&b),
            Area {
                x: 10,
                y: 0,
                width: 25,
                height: 20
            }
        );
        assert_eq!(a.union(&Area::default()), a);
    }
}
