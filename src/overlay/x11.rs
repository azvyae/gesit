//! The bar's window. It is an X11 override-redirect window with an alpha
//! channel: the one kind of window that may choose its own place, sits above
//! everything, never takes the keyboard, and, with an empty input shape,
//! lets every click through to what is under it. On Wayland it reaches the
//! screen through XWayland, which GNOME, KDE and the wlroots desktops all
//! run for exactly such clients.

use anyhow::{Context, Result};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::Event;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{
    AtomEnum, ChangeWindowAttributesAux, ClipOrdering, ColormapAlloc, ConfigureWindowAux,
    ConnectionExt as _, CreateGCAux, CreateWindowAux, EventMask, ImageFormat, PropMode, Rectangle,
    VisualClass, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

use super::paint::{Area, CANVAS_HEIGHT, CANVAS_WIDTH, Canvas, PAD, Rect};
use crate::config::Edge;
use crate::frames::Zone;

/// From the screen edge to the resting bar, in units: clear of a panel at
/// the bottom, and below one at the top.
const BOTTOM_GAP: f32 = 40.0;
const TOP_GAP: f32 = 56.0;
/// The bytes of a PutImage request that are not pixels.
const REQUEST_HEADER: usize = 32;

/// A monitor, in X11's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Monitor {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// The primary monitor, or the first one where none is. None when none is
/// reported.
fn primary(conn: &RustConnection, root: u32) -> Option<Monitor> {
    let monitors = conn
        .randr_get_monitors(root, true)
        .ok()?
        .reply()
        .ok()?
        .monitors;
    monitors
        .iter()
        .find(|m| m.primary)
        .or_else(|| monitors.first())
        .map(|m| Monitor {
            x: m.x as i32,
            y: m.y as i32,
            width: m.width as i32,
            height: m.height as i32,
        })
}

/// The monitor the bar is drawn on, asked of the display now. None without
/// an X11 display, where there is no bar either.
pub fn bar_monitor() -> Option<Monitor> {
    let (conn, screen) = x11rb::connect(None).ok()?;
    primary(&conn, conn.setup().roots.get(screen)?.root)
}

/// Whether a screen with this place and size, in the desktop's own units, is
/// that monitor. X11 may count in finer units, the same for every monitor.
pub fn is_monitor((x, y): (i32, i32), (width, height): (i32, i32), monitor: Monitor) -> bool {
    if width <= 0 || monitor.width <= 0 {
        return false;
    }
    let scale = f64::from(monitor.width) / f64::from(width);
    [(x, monitor.x), (y, monitor.y), (height, monitor.height)]
        .iter()
        .all(|&(ours, theirs)| (f64::from(ours) * scale - f64::from(theirs)).abs() <= 8.0)
}

/// Where the window goes on a monitor: its top left corner, and the part of
/// the monitor it covers.
pub fn place(
    monitor: Monitor,
    (width, height): (i32, i32),
    scale: f32,
    edge: Edge,
) -> (i32, i32, Zone) {
    let x = monitor.x + (monitor.width - width) / 2;
    let y = match edge {
        Edge::Bottom => {
            monitor.y + monitor.height - height - ((BOTTOM_GAP - PAD) * scale).round() as i32
        }
        Edge::Top => monitor.y + ((TOP_GAP - PAD) * scale).round() as i32,
    };
    let across = monitor.width.max(1) as f32;
    let down = monitor.height.max(1) as f32;
    let zone = [
        ((x - monitor.x) as f32 / across).clamp(0.0, 1.0),
        ((y - monitor.y) as f32 / down).clamp(0.0, 1.0),
        ((x + width - monitor.x) as f32 / across).clamp(0.0, 1.0),
        ((y + height - monitor.y) as f32 / down).clamp(0.0, 1.0),
    ];
    (x, y, zone)
}

/// The scale X11 clients are expected to draw at, from the `Xft.dpi`
/// resource every desktop sets. 96 dots per inch is a scale of one.
pub fn scale_from_dpi(dpi: Option<f32>) -> f32 {
    match dpi {
        Some(dpi) if dpi.is_finite() => (dpi / 96.0).clamp(1.0, 4.0),
        _ => 1.0,
    }
}

/// The scale to change to, when the desktop now names one that differs
/// from the one in use. A desktop that names none keeps what was assumed.
pub fn new_scale(in_use: f32, dpi: Option<f32>) -> Option<f32> {
    let scale = scale_from_dpi(Some(dpi?));
    ((scale - in_use).abs() > 0.01).then_some(scale)
}

/// The size of the bar's window at a scale, in pixels.
fn window_size(scale: f32) -> (i32, i32) {
    (
        (CANVAS_WIDTH * scale).ceil() as i32,
        (CANVAS_HEIGHT * scale).ceil() as i32,
    )
}

/// The `Xft.dpi` the desktop has set, read anew. None when it has set none,
/// as in the first moments of a session.
fn dpi(conn: &RustConnection) -> Option<f32> {
    x11rb::resource_manager::new_from_default(conn)
        .ok()
        .and_then(|resources| resources.get_value::<f32>("Xft.dpi", "").ok().flatten())
}

/// What the pointer did on the buttons of a question, with its place in the
/// window in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pointer {
    Moved(i16, i16),
    /// It went off the buttons.
    Left,
    /// The main button went down, and came up.
    Pressed(i16, i16),
    Released(i16, i16),
}

pub struct Bar {
    conn: RustConnection,
    root: u32,
    window: u32,
    gc: u32,
    edge: Edge,
    size: (i32, i32),
    /// The whole X11 screen, for when no monitor is reported.
    screen: Monitor,
    mapped: bool,
    pub scale: f32,
    /// The desktop has said what scale to draw at. At login Gesit can be
    /// up before it has, and the scale is then a guess.
    scale_known: bool,
}

impl Bar {
    /// Connects and creates the window, not yet shown.
    pub fn open(edge: Edge) -> Result<Self> {
        let (conn, screen_number) = x11rb::connect(None).context("no X11 display to draw on")?;
        let screen = &conn.setup().roots[screen_number];
        let root = screen.root;
        let whole = Monitor {
            x: 0,
            y: 0,
            width: screen.width_in_pixels as i32,
            height: screen.height_in_pixels as i32,
        };
        let visual = screen
            .allowed_depths
            .iter()
            .filter(|depth| depth.depth == 32)
            .flat_map(|depth| depth.visuals.iter())
            .find(|visual| visual.class == VisualClass::TRUE_COLOR)
            .map(|visual| visual.visual_id)
            .context("the display has no window format with transparency")?;

        let dpi = dpi(&conn);
        let scale = scale_from_dpi(dpi);
        let size = window_size(scale);

        let colormap = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, colormap, root, visual)?;
        let window = conn.generate_id()?;
        conn.create_window(
            32,
            window,
            root,
            0,
            0,
            size.0 as u16,
            size.1 as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .override_redirect(1)
                .colormap(colormap)
                .event_mask(
                    EventMask::BUTTON_PRESS
                        | EventMask::BUTTON_RELEASE
                        | EventMask::POINTER_MOTION
                        | EventMask::ENTER_WINDOW
                        | EventMask::LEAVE_WINDOW,
                ),
        )?;
        // No part of the window takes the pointer, until a question puts
        // its buttons there.
        conn.shape_rectangles(
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            window,
            0,
            0,
            &[],
        )?;
        conn.change_property8(
            PropMode::REPLACE,
            window,
            AtomEnum::WM_NAME,
            AtomEnum::STRING,
            b"Gesit",
        )?;
        conn.change_property8(
            PropMode::REPLACE,
            window,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"gesit\0Gesit\0",
        )?;
        let kind = conn
            .intern_atom(false, b"_NET_WM_WINDOW_TYPE")?
            .reply()?
            .atom;
        let notification = conn
            .intern_atom(false, b"_NET_WM_WINDOW_TYPE_NOTIFICATION")?
            .reply()?
            .atom;
        conn.change_property32(
            PropMode::REPLACE,
            window,
            kind,
            AtomEnum::ATOM,
            &[notification],
        )?;
        let gc = conn.generate_id()?;
        conn.create_gc(gc, window, &CreateGCAux::new().graphics_exposures(0))?;
        // Over a button the pointer is a hand, where the desktop's theme
        // has one. Without it the buttons work all the same.
        let hand = x11rb::resource_manager::new_from_default(&conn)
            .ok()
            .and_then(|resources| {
                x11rb::cursor::Handle::new(&conn, screen_number, &resources)
                    .ok()?
                    .reply()
                    .ok()
            })
            .and_then(|cursors| cursors.load_cursor(&conn, "pointer").ok());
        if let Some(hand) = hand {
            conn.change_window_attributes(window, &ChangeWindowAttributesAux::new().cursor(hand))?;
        }
        conn.flush()?;

        Ok(Self {
            conn,
            root,
            window,
            gc,
            edge,
            size,
            screen: whole,
            mapped: false,
            scale,
            scale_known: dpi.is_some(),
        })
    }

    /// Whether the desktop has named its scale yet.
    pub fn scale_known(&self) -> bool {
        self.scale_known
    }

    /// Reads the desktop's scale again and takes it over when it changed:
    /// it is set a moment after login, and changes with the display
    /// settings. True when the bar has a new scale, and with it a window
    /// of another size that is not on screen until it is shown again.
    pub fn rescale(&mut self) -> Result<bool> {
        let dpi = dpi(&self.conn);
        self.scale_known |= dpi.is_some();
        let Some(scale) = new_scale(self.scale, dpi) else {
            return Ok(false);
        };
        self.hide()?;
        self.scale = scale;
        self.size = window_size(scale);
        self.conn.configure_window(
            self.window,
            &ConfigureWindowAux::new()
                .width(self.size.0 as u32)
                .height(self.size.1 as u32),
        )?;
        self.conn.flush()?;
        Ok(true)
    }

    /// The monitor the bar belongs on: the primary one.
    fn monitor(&self) -> Monitor {
        primary(&self.conn, self.root).unwrap_or(self.screen)
    }

    /// Puts the window on the screen, where the primary monitor is now.
    /// Returns the part of that monitor it covers.
    pub fn show(&mut self) -> Result<Zone> {
        let (x, y, zone) = place(self.monitor(), self.size, self.scale, self.edge);
        self.conn.configure_window(
            self.window,
            &ConfigureWindowAux::new()
                .x(x)
                .y(y)
                .stack_mode(x11rb::protocol::xproto::StackMode::ABOVE),
        )?;
        if !self.mapped {
            self.conn.map_window(self.window)?;
            self.mapped = true;
        }
        self.conn.flush()?;
        Ok(zone)
    }

    pub fn hide(&mut self) -> Result<()> {
        if self.mapped {
            self.conn.unmap_window(self.window)?;
            self.conn.flush()?;
            self.mapped = false;
        }
        Ok(())
    }

    pub fn is_shown(&self) -> bool {
        self.mapped
    }

    /// Makes these parts of the window, given in units, take the pointer,
    /// and no other: every click beside them goes through to what is under
    /// the bar. With no parts the whole window lets the pointer through.
    pub fn take_pointer(&self, spots: &[Rect]) -> Result<()> {
        let pixels: Vec<Rectangle> = spots
            .iter()
            .map(|spot| {
                let px = |units: f32| (units * self.scale).round();
                Rectangle {
                    x: px(spot.x) as i16,
                    y: px(spot.y) as i16,
                    width: (px(spot.x + spot.width) - px(spot.x)).max(1.0) as u16,
                    height: (px(spot.y + spot.height) - px(spot.y)).max(1.0) as u16,
                }
            })
            .collect();
        self.conn.shape_rectangles(
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            self.window,
            0,
            0,
            &pixels,
        )?;
        self.conn.flush()?;
        Ok(())
    }

    /// What the pointer did since the last call. Never waits.
    pub fn pointer(&self) -> Result<Vec<Pointer>> {
        let mut seen = Vec::new();
        while let Some(event) = self.conn.poll_for_event()? {
            match event {
                Event::MotionNotify(at) => seen.push(Pointer::Moved(at.event_x, at.event_y)),
                Event::EnterNotify(at) => seen.push(Pointer::Moved(at.event_x, at.event_y)),
                Event::LeaveNotify(_) => seen.push(Pointer::Left),
                Event::ButtonPress(at) if at.detail == 1 => {
                    seen.push(Pointer::Pressed(at.event_x, at.event_y));
                }
                Event::ButtonRelease(at) if at.detail == 1 => {
                    seen.push(Pointer::Released(at.event_x, at.event_y));
                }
                _ => {}
            }
        }
        Ok(seen)
    }

    /// Sends the changed part of the canvas to the window.
    pub fn put(&self, canvas: &Canvas, area: Area) -> Result<()> {
        if area.is_empty() || !self.mapped {
            return Ok(());
        }
        let row_bytes = area.width * 4;
        let room = self
            .conn
            .maximum_request_bytes()
            .saturating_sub(REQUEST_HEADER);
        let rows_per_request = (room / row_bytes).max(1);
        let mut row = 0;
        while row < area.height {
            let rows = rows_per_request.min(area.height - row);
            let strip = Area {
                x: area.x,
                y: area.y + row,
                width: area.width,
                height: rows,
            };
            self.conn.put_image(
                ImageFormat::Z_PIXMAP,
                self.window,
                self.gc,
                strip.width as u16,
                strip.height as u16,
                strip.x as i16,
                strip.y as i16,
                0,
                32,
                &canvas.rows(strip),
            )?;
            row += rows;
        }
        self.conn.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: Monitor = Monitor {
        x: 0,
        y: 0,
        width: 5120,
        height: 2880,
    };

    #[test]
    fn the_monitor_of_the_bar_is_found_among_the_shared_screens() {
        // A laptop at twice the size, left of a monitor of the same size.
        let monitor = Monitor {
            x: 2560,
            y: 0,
            width: 3840,
            height: 2160,
        };
        assert!(!is_monitor((0, 0), (1280, 800), monitor));
        assert!(is_monitor((1280, 0), (1920, 1080), monitor));
        // Counted in the same units as the desktop's.
        assert!(is_monitor((2560, 0), (3840, 2160), monitor));
        // The same size somewhere else, and nothing at all.
        assert!(!is_monitor((0, 0), (3840, 2160), monitor));
        assert!(!is_monitor((0, 0), (0, 0), monitor));
    }

    #[test]
    fn the_scale_comes_from_the_dpi_and_stays_sane() {
        assert_eq!(scale_from_dpi(Some(192.0)), 2.0);
        assert_eq!(scale_from_dpi(Some(96.0)), 1.0);
        assert_eq!(scale_from_dpi(Some(120.0)), 1.25);
        assert_eq!(scale_from_dpi(None), 1.0);
        assert_eq!(scale_from_dpi(Some(10.0)), 1.0);
        assert_eq!(scale_from_dpi(Some(f32::NAN)), 1.0);
    }

    #[test]
    fn a_scale_the_desktop_names_later_replaces_the_guess() {
        // At login nothing is named yet: the guess stays.
        assert_eq!(new_scale(1.0, None), None);
        // Then the desktop says 192 dots per inch: twice the size.
        assert_eq!(new_scale(1.0, Some(192.0)), Some(2.0));
        assert_eq!(new_scale(2.0, Some(192.0)), None);
        // And a change of the display settings is followed too.
        assert_eq!(new_scale(2.0, Some(96.0)), Some(1.0));
        assert_eq!(window_size(2.0).0, 2 * window_size(1.0).0);
    }

    #[test]
    fn the_window_is_centred_near_the_bottom_edge() {
        let size = (1472, 344);
        let (x, y, zone) = place(MONITOR, size, 2.0, Edge::Bottom);
        assert_eq!(x, (5120 - 1472) / 2);
        // The resting bar ends 40 units, 80 pixels, above the screen edge:
        // the canvas ends 24 pixels above it.
        assert_eq!(y + 344, 2880 - 24);
        assert!(zone[0] > 0.3 && zone[2] < 0.7, "{zone:?}");
        assert!(zone[1] > 0.85 && zone[3] <= 1.0, "{zone:?}");
    }

    #[test]
    fn the_top_edge_and_a_second_monitor_work_too() {
        let second = Monitor {
            x: 5120,
            y: 0,
            width: 3840,
            height: 2160,
        };
        let (x, y, zone) = place(second, (1472, 344), 2.0, Edge::Top);
        assert_eq!(x, 5120 + (3840 - 1472) / 2);
        assert_eq!(y, 56);
        assert!(zone[1] < 0.05 && zone[3] < 0.25, "{zone:?}");
    }
}
