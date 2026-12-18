//! The orb of the settings window: a soft mint to azure blob in the spirit
//! of the on-screen bar, that breathes while Gesit listens. It is the one
//! thing in the window that moves when nothing happened, and only then.

use std::f32::consts::TAU;

use eframe::egui::{Color32, Mesh, Painter, Pos2, Shape, vec2};

use super::theme::Theme;

/// What the orb shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Orb {
    /// Gesit is not running: grey and still.
    Off,
    /// Running, not listening: its colours, faded, and still.
    Resting,
    Listening,
    Working,
    /// A question waits for the user.
    Asking,
    Failed,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// The bar's own colours: mint through aqua to azure, the warm ones of a
/// question and those of a failure.
const CALM: [Color32; 3] = [rgb(0x3ddc97), rgb(0x2ec4e6), rgb(0x4d8dff)];
const WARM: [Color32; 3] = [rgb(0xffb648), rgb(0xff8a4c), rgb(0xffd76a)];
const FAIL: [Color32; 3] = [rgb(0xff6b6b), rgb(0xff8fa3), rgb(0xffa45c)];
const GREY: [Color32; 3] = [rgb(0x6b7585), rgb(0x808a99), rgb(0x5c6573)];

impl Orb {
    /// Whether it moves. Only these do, and only while the window is seen.
    pub fn moves(self) -> bool {
        matches!(self, Orb::Listening | Orb::Working | Orb::Asking)
    }

    fn colours(self, theme: &Theme) -> [Color32; 3] {
        match self {
            Orb::Off => GREY,
            Orb::Resting => CALM.map(|c| Theme::blend(c, theme.quiet, 0.55)),
            Orb::Listening | Orb::Working => CALM,
            Orb::Asking => WARM,
            Orb::Failed => FAIL,
        }
    }

    /// How fast its colours turn, and how much its edge moves.
    fn pace(self) -> (f32, f32) {
        match self {
            Orb::Working => (1.4, 1.0),
            Orb::Listening | Orb::Asking => (0.45, 0.7),
            _ => (0.0, 0.25),
        }
    }
}

/// The colour around the rim at a turn of `along`, 0 to 1.
fn around(colours: &[Color32; 3], along: f32) -> Color32 {
    let along = along.rem_euclid(1.0) * 3.0;
    let index = along.floor() as usize % 3;
    let next = (index + 1) % 3;
    Theme::blend(colours[index], colours[next], along.fract())
}

/// How far the rim is from the middle at an angle: a circle that swells and
/// gives a little, never a shape with corners.
pub fn reach(angle: f32, time: f32, wobble: f32) -> f32 {
    let edge = 0.055 * (3.0 * angle + 1.1 * time).sin() + 0.035 * (2.0 * angle - 0.7 * time).sin();
    let breath = 0.035 * (time * 1.5).sin();
    1.0 + wobble * (edge + breath)
}

/// Paints the orb with its middle at `centre`. `time` is in seconds; a
/// still orb is painted at a fixed one.
pub fn paint(painter: &Painter, theme: &Theme, centre: Pos2, radius: f32, orb: Orb, time: f32) {
    let colours = orb.colours(theme);
    let (turn, wobble) = orb.pace();
    let time = if orb.moves() { time } else { 0.6 };
    const POINTS: usize = 72;
    let spin = time * turn * 0.12;
    let rim: Vec<(Pos2, Color32)> = (0..POINTS)
        .map(|index| {
            let along = index as f32 / POINTS as f32;
            let angle = along * TAU;
            let r = radius * reach(angle, time, wobble);
            let at = centre + r * vec2(angle.cos(), angle.sin());
            (at, around(&colours, along + spin))
        })
        .collect();

    let mut mesh = Mesh::default();
    // The glow: from the rim outward to nothing. Softer on a light page.
    if orb != Orb::Off {
        let strength = if theme.dark { 0.42 } else { 0.3 };
        let base = mesh.vertices.len() as u32;
        for (at, colour) in &rim {
            mesh.colored_vertex(*at, colour.gamma_multiply(strength));
            let outward = centre + (*at - centre) * 1.55;
            mesh.colored_vertex(outward, Color32::TRANSPARENT);
        }
        for index in 0..POINTS as u32 {
            let next = (index + 1) % POINTS as u32;
            let (a, b) = (base + 2 * index, base + 2 * index + 1);
            let (c, d) = (base + 2 * next, base + 2 * next + 1);
            mesh.add_triangle(a, b, d);
            mesh.add_triangle(a, d, c);
        }
    }
    // The body: lighter in its middle, as if lit from within.
    let middle = Theme::blend(around(&colours, 0.5 + spin), Color32::WHITE, 0.2);
    let offset = vec2(-0.18, -0.22) * radius;
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(centre + offset, middle);
    for (at, colour) in &rim {
        mesh.colored_vertex(*at, *colour);
    }
    for index in 0..POINTS as u32 {
        let next = (index + 1) % POINTS as u32;
        mesh.add_triangle(base, base + 1 + index, base + 1 + next);
    }
    painter.add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_orb_stays_round_and_close_to_its_size() {
        for step in 0..400 {
            let time = step as f32 * 0.05;
            for index in 0..72 {
                let angle = index as f32 / 72.0 * TAU;
                let r = reach(angle, time, 1.0);
                assert!((0.85..=1.15).contains(&r), "{r}");
            }
        }
        // Still means still: no wobble, no breath.
        assert_eq!(reach(1.0, 0.0, 0.0), 1.0);
    }

    #[test]
    fn only_a_living_gesit_moves_the_orb() {
        assert!(Orb::Listening.moves() && Orb::Working.moves() && Orb::Asking.moves());
        assert!(!Orb::Off.moves() && !Orb::Resting.moves() && !Orb::Failed.moves());
        let theme = Theme::dark();
        assert_eq!(Orb::Listening.colours(&theme)[0], theme.accent);
        assert_eq!(around(&CALM, 0.0), CALM[0]);
        assert_eq!(around(&CALM, 1.0), CALM[0]);
    }
}
