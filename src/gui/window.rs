//! Moving and resizing Gesit's windows by hand. They draw their own frame,
//! so the strips that move them and the edges that resize them are theirs.
//!
//! A move or a resize is asked for on the press itself: Wayland lets a
//! window be moved only during the press that started it, and egui would
//! otherwise wait for the pointer to travel a few pixels first.

use eframe::egui::{self, CursorIcon, Pos2, Rect, Vec2, ViewportCommand, vec2};
use egui::viewport::ResizeDirection;
use serde::{Deserialize, Serialize};

/// Whether the primary button was pressed this frame on a zone that moves
/// the window, on nothing there that takes the press itself (a button, a
/// field, a scroll bar, text). Sends the move when it was.
pub fn grab(ctx: &egui::Context, zones: &[Rect]) -> bool {
    let at = ctx.input(|input| {
        let pointer = &input.pointer;
        pointer
            .primary_pressed()
            .then(|| pointer.press_origin())
            .flatten()
    });
    let free =
        ctx.viewport(|viewport| viewport.hits.click.is_none() && viewport.hits.drag.is_none());
    let grabbed = at.is_some_and(|at| moves_window(at, zones, free));
    if grabbed {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    grabbed
}

/// A press moves the window when it falls in one of its zones on nothing
/// that takes the press.
pub fn moves_window(at: Pos2, zones: &[Rect], free: bool) -> bool {
    free && zones.iter().any(|zone| zone.contains(at))
}

/// How deep the edges that resize a window are.
pub const EDGE: f32 = 6.0;
/// How far along an edge from a corner the corner reaches.
pub const CORNER: f32 = 16.0;

/// The edge or corner of `rect` the point is on, if any.
pub fn edge(at: Pos2, rect: Rect) -> Option<ResizeDirection> {
    if !rect.contains(at) {
        return None;
    }
    let (left, right) = (at.x - rect.left(), rect.right() - at.x);
    let (top, bottom) = (at.y - rect.top(), rect.bottom() - at.y);
    let on_side = left < EDGE || right < EDGE;
    let on_end = top < EDGE || bottom < EDGE;
    let west = left < EDGE || (left < CORNER && on_end);
    let east = !west && (right < EDGE || (right < CORNER && on_end));
    let north = top < EDGE || (top < CORNER && on_side);
    let south = !north && (bottom < EDGE || (bottom < CORNER && on_side));
    use ResizeDirection::*;
    match (north, south, west, east) {
        (true, _, true, _) => Some(NorthWest),
        (true, _, _, true) => Some(NorthEast),
        (_, true, true, _) => Some(SouthWest),
        (_, true, _, true) => Some(SouthEast),
        (true, ..) => Some(North),
        (_, true, ..) => Some(South),
        (.., true, _) => Some(West),
        (.., true) => Some(East),
        _ => None,
    }
}

pub fn cursor(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
    }
}

/// The edges of `rect` resize the window: the cursor says so over them, and
/// a press there starts the resize. Returns whether one started. Call it
/// after what is drawn, so that its cursor wins over theirs.
pub fn resize_edges(ctx: &egui::Context, rect: Rect) -> bool {
    let (hover, pressed) = ctx.input(|input| {
        let pointer = &input.pointer;
        let pressed = pointer
            .primary_pressed()
            .then(|| pointer.press_origin())
            .flatten();
        (pointer.hover_pos(), pressed)
    });
    if let Some(direction) = hover.and_then(|at| edge(at, rect)) {
        ctx.set_cursor_icon(cursor(direction));
    }
    match pressed.and_then(|at| edge(at, rect)) {
        Some(direction) => {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
            true
        }
        None => false,
    }
}

/// How every scrolled area here scrolls: with the wheel, the touchpad and
/// the scroll bar. Dragging the content never scrolls it, so a press and a
/// drag stays a press and a drag (a slider, a selection, a window moved).
pub const SCROLL: egui::scroll_area::ScrollSource = egui::scroll_area::ScrollSource {
    scroll_bar: true,
    drag: false,
    mouse_wheel: true,
};

// --- The panel's size --------------------------------------------------------

/// The smallest the user can make the open panel.
pub const PANEL_MIN: Vec2 = vec2(320.0, 240.0);
/// The largest size taken from the file: anything above is a broken file.
const PANEL_MAX: Vec2 = vec2(4000.0, 3000.0);

#[derive(Serialize, Deserialize, Default)]
struct Remembered {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    width: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    height: Option<f32>,
    /// How opaque the open panel is, 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opacity: Option<f32>,
}

/// The opacities the panel's button steps through, most opaque first.
pub const OPACITIES: [f32; 4] = [1.0, 0.85, 0.7, 0.55];

/// An opacity the panel may be given: from the faintest step to fully
/// opaque, so its text always stands on something.
pub fn panel_opacity(opacity: f32) -> Option<f32> {
    opacity
        .is_finite()
        .then(|| opacity.clamp(OPACITIES[OPACITIES.len() - 1], 1.0))
}

/// The step after `now`, back to opaque after the faintest.
pub fn next_opacity(now: f32) -> f32 {
    OPACITIES
        .iter()
        .copied()
        .find(|step| *step < now - 0.01)
        .unwrap_or(OPACITIES[0])
}

/// A size the panel may be given: within the smallest and largest.
pub fn panel_size(size: Vec2) -> Option<Vec2> {
    if !size.x.is_finite() || !size.y.is_finite() || size.x <= 0.0 || size.y <= 0.0 {
        return None;
    }
    Some(size.clamp(PANEL_MIN, PANEL_MAX).round())
}

/// The size in the panel's file, if it holds one.
pub fn read_panel_size(text: &str) -> Option<Vec2> {
    let remembered: Remembered = serde_json::from_str(text).ok()?;
    panel_size(vec2(remembered.width?, remembered.height?))
}

/// The opacity in the panel's file; opaque when it holds none.
pub fn read_panel_opacity(text: &str) -> f32 {
    serde_json::from_str::<Remembered>(text)
        .ok()
        .and_then(|remembered| remembered.opacity)
        .and_then(panel_opacity)
        .unwrap_or(1.0)
}

fn panel_file() -> std::path::PathBuf {
    crate::config::state_dir().join("panel.json")
}

/// The size the user last gave the panel. Never in tests.
pub fn remembered_panel_size() -> Option<Vec2> {
    if cfg!(test) {
        return None;
    }
    read_panel_size(&std::fs::read_to_string(panel_file()).ok()?)
}

/// The opacity the user last gave the panel. Never in tests.
pub fn remembered_panel_opacity() -> f32 {
    if cfg!(test) {
        return 1.0;
    }
    std::fs::read_to_string(panel_file()).map_or(1.0, |text| read_panel_opacity(&text))
}

/// Changes what the panel's file holds and keeps the rest.
fn change_panel_file(change: impl FnOnce(&mut Remembered)) {
    if cfg!(test) {
        return;
    }
    let path = panel_file();
    let mut remembered: Remembered = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    change(&mut remembered);
    if let (Some(dir), Ok(text)) = (path.parent(), serde_json::to_string(&remembered)) {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(&path, text);
    }
}

/// Keeps the size the user gave the panel for the next time it opens.
pub fn remember_panel_size(size: Vec2) {
    let Some(size) = panel_size(size) else {
        return;
    };
    change_panel_file(|remembered| {
        remembered.width = Some(size.x);
        remembered.height = Some(size.y);
    });
}

/// Keeps the opacity the user gave the panel for the next time it opens.
pub fn remember_panel_opacity(opacity: f32) {
    let Some(opacity) = panel_opacity(opacity) else {
        return;
    };
    change_panel_file(|remembered| remembered.opacity = Some(opacity));
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn a_press_moves_the_window_only_in_a_zone_on_nothing_else() {
        let strip = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 48.0));
        let rail = Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 600.0));
        assert!(moves_window(pos2(400.0, 20.0), &[strip, rail], true));
        assert!(moves_window(pos2(100.0, 400.0), &[strip, rail], true));
        // A button or text there takes the press.
        assert!(!moves_window(pos2(400.0, 20.0), &[strip, rail], false));
        // The page under the strip does not move the window.
        assert!(!moves_window(pos2(400.0, 300.0), &[strip, rail], true));
    }

    #[test]
    fn the_edges_and_corners_resize() {
        use ResizeDirection::*;
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 300.0));
        assert_eq!(edge(pos2(200.0, 150.0), rect), None);
        assert_eq!(edge(pos2(200.0, 2.0), rect), Some(North));
        assert_eq!(edge(pos2(200.0, 298.0), rect), Some(South));
        assert_eq!(edge(pos2(1.0, 150.0), rect), Some(West));
        assert_eq!(edge(pos2(399.0, 150.0), rect), Some(East));
        assert_eq!(edge(pos2(2.0, 2.0), rect), Some(NorthWest));
        assert_eq!(edge(pos2(398.0, 2.0), rect), Some(NorthEast));
        assert_eq!(edge(pos2(2.0, 298.0), rect), Some(SouthWest));
        assert_eq!(edge(pos2(398.0, 298.0), rect), Some(SouthEast));
        // A corner reaches a little along each edge.
        assert_eq!(edge(pos2(12.0, 2.0), rect), Some(NorthWest));
        assert_eq!(edge(pos2(398.0, 12.0), rect), Some(NorthEast));
        // Just inside the edge is the window's own.
        assert_eq!(edge(pos2(200.0, 8.0), rect), None);
        assert_eq!(edge(pos2(12.0, 12.0), rect), None);
        assert_eq!(edge(pos2(500.0, 150.0), rect), None);
    }

    #[test]
    fn the_remembered_size_is_read_and_kept_in_bounds() {
        assert_eq!(
            read_panel_size(r#"{"width":500,"height":420.4}"#),
            Some(vec2(500.0, 420.0))
        );
        assert_eq!(
            read_panel_size(r#"{"width":10,"height":99999}"#),
            Some(vec2(PANEL_MIN.x, PANEL_MAX.y))
        );
        assert_eq!(read_panel_size(r#"{"width":-5,"height":400}"#), None);
        assert_eq!(read_panel_size("not json"), None);
        assert_eq!(read_panel_size(r#"{"width":500}"#), None);
        assert_eq!(panel_size(vec2(f32::NAN, 400.0)), None);
    }

    #[test]
    fn the_panel_file_keeps_its_size_and_opacity_apart() {
        assert_eq!(
            read_panel_size(r#"{"width":500,"height":400}"#),
            Some(vec2(500.0, 400.0))
        );
        assert_eq!(read_panel_opacity(r#"{"width":500,"height":400}"#), 1.0);
        assert_eq!(read_panel_size(r#"{"opacity":0.7}"#), None);
        assert_eq!(read_panel_opacity(r#"{"opacity":0.7}"#), 0.7);
        // Too faint to read is the faintest step.
        assert_eq!(read_panel_opacity(r#"{"opacity":0.1}"#), 0.55);
        assert_eq!(read_panel_opacity("broken"), 1.0);
    }

    #[test]
    fn the_opacity_button_steps_round() {
        assert_eq!(next_opacity(1.0), 0.85);
        assert_eq!(next_opacity(0.85), 0.7);
        assert_eq!(next_opacity(0.55), 1.0);
        assert_eq!(next_opacity(0.9), 0.85);
    }
}
