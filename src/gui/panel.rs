//! The panel: a small window that stays above the others while Assist is on.
//! It shows the conversation as it is said, the bubbles of help that fit it
//! (a reply, the code, a side in a debate, the word the user looks for), the
//! card a clicked bubble brings, and a field to ask anything about the talk.
//! It shrinks to a dot, which a click opens again.
//!
//! It is an ordinary window. Whoever sees the user's screen, in a shared
//! screen or a recording, sees the panel as well.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, Align, CornerRadius, FontFamily, FontId, Id, Key, Layout, PointerButton, Rect, RichText,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, ViewportCommand, WidgetInfo, WidgetType,
    WindowLevel, pos2, vec2,
};

use super::theme::{self, Theme};
use super::widgets::{self, Kind};
use super::window;
use crate::actions::shorten;
use crate::bubbles::Bubble;
use crate::hearing::{Board, Card, CardKind, Said};
use crate::ipc::{Reply, Request};
use crate::wishes::{Control, Mode};

const WIDTH: f32 = 440.0;
const HEIGHT: f32 = 680.0;
/// Code wants longer lines than talk does.
const CODE_WIDTH: f32 = 620.0;
const ASSISTANT_HEIGHT: f32 = 340.0;
/// The panel at rest: a dot.
const DOT: f32 = 60.0;
const HEADER: f32 = 54.0;
/// How far from the screen's corner the panel first appears.
const CORNER: Vec2 = vec2(28.0, 72.0);
/// How often the panel asks Gesit what there is to show.
const POLL: Duration = Duration::from_millis(250);
/// Gesit has been gone this long: the panel goes too.
const GONE_AFTER: Duration = Duration::from_secs(5);
/// How long "Copied" stays where the button was.
const COPIED: Duration = Duration::from_millis(1600);

/// How large the window is for what it shows.
fn size_for(board: &Board, small: bool) -> Vec2 {
    if small {
        return Vec2::splat(DOT);
    }
    let code = board
        .card
        .as_ref()
        .is_some_and(|card| !card.code.is_empty());
    match board.mode {
        Mode::Assistant => vec2(WIDTH, ASSISTANT_HEIGHT),
        Mode::Assist if code => vec2(CODE_WIDTH, HEIGHT),
        Mode::Assist => vec2(WIDTH, HEIGHT),
    }
}

/// How large the window is: the user's own size once they resized it, the
/// dot at rest whatever it is.
fn size_with(board: &Board, small: bool, user: Option<Vec2>) -> Vec2 {
    match user {
        Some(user) if !small => user,
        _ => size_for(board, small),
    }
}

/// After how long the panel asks again to stay above the other windows,
/// counted from when it was shown, shrunk, opened or resized: some window
/// managers drop the request, and one sent before the window is on the
/// screen is not heard at all.
const LIFTS: [Duration; 3] = [
    Duration::ZERO,
    Duration::from_millis(300),
    Duration::from_millis(1200),
];

/// What the panel knows of Gesit, kept by the thread that asks for it.
#[derive(Default)]
struct Shared {
    board: Option<Board>,
    /// Why the last thing asked for did not happen.
    notice: String,
    /// Gesit has stopped.
    gone: bool,
}

fn read_board() -> Option<Board> {
    match super::tell(&Request::Board).ok()? {
        Reply::Done(json) => serde_json::from_str(&json).ok(),
        _ => None,
    }
}

/// Talks to Gesit so that drawing never waits for it: sends what the panel
/// asks for and keeps the board fresh.
fn work(shared: Arc<Mutex<Shared>>, requests: Receiver<Request>, ctx: egui::Context) {
    let mut seen = Instant::now();
    loop {
        match requests.recv_timeout(POLL) {
            Ok(request) => {
                let notice = match super::tell(&request) {
                    Ok(Reply::Error(text)) => text,
                    Ok(_) => String::new(),
                    Err(e) => format!("Gesit did not answer: {e}"),
                };
                shared.lock().unwrap().notice = notice;
                ctx.request_repaint();
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        match read_board() {
            Some(board) => {
                seen = Instant::now();
                let mut shared = shared.lock().unwrap();
                if shared.board.as_ref() != Some(&board) {
                    shared.board = Some(board);
                    ctx.request_repaint();
                }
            }
            None if seen.elapsed() > GONE_AFTER => {
                shared.lock().unwrap().gone = true;
                ctx.request_repaint();
                return;
            }
            None => {}
        }
    }
}

/// One look of the panel, to be pictured.
struct Sample {
    name: &'static str,
    board: Board,
    small: bool,
    /// The user is saying what they are busy with.
    editing: bool,
}

/// Made-up boards, for pictures of the panel: how its design is looked at
/// without a meeting.
fn samples() -> Vec<Sample> {
    let line = |mine: bool, text: &str| Said {
        mine,
        text: text.into(),
    };
    let talk = Board {
        mode: Mode::Assist,
        on_top: true,
        about: "The weekly about moving the database. I own the last tables.".into(),
        path: "~/Documents/agenda.md".into(),
        call: "Gesit".into(),
        lines: vec![
            line(
                false,
                "Thanks for joining. Before we start, can you tell us where the migration stands?",
            ),
            line(true, "We are at ninety percent."),
            line(
                false,
                "Great. And when do you expect the last tables to be moved?",
            ),
        ],
        bubbles: vec![Bubble::Reply, Bubble::Ask],
        card: Some(Card {
            kind: CardKind::Say,
            text: "We expect to move the last tables by [date]. The remaining ten percent are the audit logs, which we are copying in the background.".into(),
            about: "Great. And when do you expect the last tables to be moved?".into(),
            bubble: Some(Bubble::Reply),
            ..Card::default()
        }),
        ..Board::default()
    };
    let debate = Board {
        lines: vec![
            line(false, "I think we should drop the old API this quarter."),
            line(false, "Half the clients still call it, so I disagree."),
        ],
        bubbles: vec![Bubble::Agree, Bubble::Disagree, Bubble::Ask, Bubble::Neutral],
        card: Some(Card {
            kind: CardKind::Say,
            text: "I see both sides. Could we keep the old API for one more quarter and tell the remaining clients the date now?".into(),
            about: "Half the clients still call it, so I disagree.".into(),
            bubble: Some(Bubble::Neutral),
            ..Card::default()
        }),
        ..talk.clone()
    };
    let word = Board {
        lines: vec![
            line(false, "How did the rollout go?"),
            line(
                true,
                "Well, we did it in, um, uh, small steps, what's the word",
            ),
        ],
        bubbles: vec![Bubble::Word, Bubble::Reply],
        card: Some(Card {
            kind: CardKind::Word,
            text: "incrementally".into(),
            gloss: "In small steps, one after another. Also: gradually, in stages, step by step."
                .into(),
            about: "Well, we did it in, um, uh, small steps, what's the word".into(),
            bubble: Some(Bubble::Word),
            ..Card::default()
        }),
        ..talk.clone()
    };
    let code = Board {
        mode: Mode::Assist,
        on_top: true,
        path: "~/projects/numbers".into(),
        call: "Gesit".into(),
        lines: vec![line(
            false,
            "Given a list of numbers and a target, return the indices of the two numbers that add up to the target.",
        )],
        bubbles: vec![Bubble::Code, Bubble::Reply],
        card: Some(Card {
            kind: CardKind::Code,
            text: "Walk the list once and remember each number's index. For every number, look up whether the one that completes the target was seen already.".into(),
            code: "def two_sum(nums: list[int], target: int) -> list[int]:\n    seen: dict[int, int] = {}\n    for i, n in enumerate(nums):\n        if target - n in seen:\n            return [seen[target - n], i]\n        seen[n] = i\n    return []".into(),
            code_language: "python".into(),
            gloss: "O(n) time, O(n) space.".into(),
            about: "Return the indices of the two numbers that add up to the target.".into(),
            bubble: Some(Bubble::Code),
        }),
        ..Board::default()
    };
    let assistant = Board {
        mode: Mode::Assistant,
        card: Some(Card {
            kind: CardKind::Note,
            text: "Discord is open.".into(),
            about: "open Discord".into(),
            ..Card::default()
        }),
        ..Board::default()
    };
    let waiting = Board {
        mode: Mode::Assist,
        on_top: true,
        call: "Gesit".into(),
        ..Board::default()
    };
    let working = Board {
        card: None,
        busy: true,
        working_on: Some(Bubble::Reply),
        ..talk.clone()
    };
    let typed = Board {
        card: Some(Card {
            kind: CardKind::Plain,
            text: "A schema migration changes the shape of the tables; a data migration moves the rows. Theirs is the second.".into(),
            about: "what is the difference between a schema and a data migration".into(),
            ..Card::default()
        }),
        ..talk.clone()
    };
    let look = |name, board: &Board| Sample {
        name,
        board: board.clone(),
        small: false,
        editing: false,
    };
    vec![
        look("assist", &talk),
        look("assist-debate", &debate),
        look("assist-word", &word),
        look("assist-code", &code),
        look("assist-typed", &typed),
        look("assist-working", &working),
        look("assist-empty", &waiting),
        Sample {
            editing: true,
            ..look("assist-context", &talk)
        },
        look("requests", &assistant),
        Sample {
            small: true,
            ..look("dot", &talk)
        },
    ]
}

/// A run that writes pictures of the panel and closes.
struct Pictures {
    dir: PathBuf,
    samples: Vec<Sample>,
    at: usize,
    frames: u32,
    asked: bool,
}

struct Panel {
    theme: Theme,
    shared: Arc<Mutex<Shared>>,
    requests: Sender<Request>,
    /// What is being typed.
    typed: String,
    /// What the user is busy with, being typed, while that is open.
    context: Option<(String, String)>,
    /// Shrunk to the dot.
    small: bool,
    /// The size the window was last asked to be.
    size: Option<Vec2>,
    /// The size the user gave the open panel, kept from one time to the next.
    user_size: Option<Vec2>,
    /// The user is resizing the window: the size it has is theirs.
    resizing: bool,
    /// When the user's size last changed and is not written down yet.
    unsaved: Option<Instant>,
    /// When the window was last asked to stay on top, and how often since.
    lift: Option<(Instant, usize)>,
    /// Frames drawn: the window is on the screen from the second on.
    frames: u64,
    placed: bool,
    seen_raise: u64,
    seen_card: Option<Card>,
    copied: Option<Instant>,
    /// Put the caret in the field on the next frame.
    focus: bool,
    /// How opaque its surfaces are, 0.55 to 1; the text stays opaque.
    opacity: f32,
    pictures: Option<Pictures>,
}

impl Panel {
    /// The theme with the panel's surfaces as opaque as the user set them.
    /// Text, the accent and the lines keep theirs, so what is written can be
    /// read on anything behind.
    fn look(&self) -> Theme {
        let mut theme = self.theme.clone();
        if self.opacity < 1.0 {
            for colour in [
                &mut theme.ground,
                &mut theme.rail,
                &mut theme.surface,
                &mut theme.raised,
            ] {
                *colour = colour.gamma_multiply(self.opacity);
            }
        }
        theme
    }

    fn new(cc: &eframe::CreationContext<'_>, pictures: Option<PathBuf>) -> Self {
        let theme = match std::env::var("GESIT_THEME").as_deref() {
            Ok("light") => Theme::light(),
            Ok("dark") => Theme::dark(),
            _ => Theme::system(),
        };
        theme::install(&cc.egui_ctx, &theme);
        let shared = Arc::new(Mutex::new(Shared::default()));
        let (requests, inbox) = channel();
        // A picture run shows made-up boards and asks Gesit nothing.
        if pictures.is_none() {
            shared.lock().unwrap().board = read_board();
            let (shared, ctx) = (shared.clone(), cc.egui_ctx.clone());
            std::thread::spawn(move || work(shared, inbox, ctx));
        }
        let seen_raise = shared
            .lock()
            .unwrap()
            .board
            .as_ref()
            .map_or(0, |board| board.raise);
        Self {
            theme,
            shared,
            requests,
            typed: String::new(),
            context: None,
            small: false,
            size: None,
            // Pictures show the panel's own sizes.
            user_size: pictures
                .is_none()
                .then(window::remembered_panel_size)
                .flatten(),
            resizing: false,
            unsaved: None,
            lift: Some((Instant::now(), 0)),
            frames: 0,
            placed: false,
            seen_raise,
            seen_card: None,
            copied: None,
            focus: true,
            // Pictures show the panel opaque.
            opacity: if pictures.is_none() {
                window::remembered_panel_opacity()
            } else {
                1.0
            },
            pictures: pictures.map(|dir| Pictures {
                dir,
                samples: samples(),
                at: 0,
                frames: 0,
                asked: false,
            }),
        }
    }

    fn send(&self, request: Request) {
        let _ = self.requests.send(request);
    }

    /// Opens, comes forward and resizes as what there is to show asks.
    fn follow(&mut self, ctx: &egui::Context, board: &Board) {
        if board.raise != self.seen_raise {
            self.seen_raise = board.raise;
            self.small = false;
            self.focus = true;
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        if board.card != self.seen_card {
            self.seen_card = board.card.clone();
            self.copied = None;
            // New help is there to be read at once. What Gesit says to a
            // request is on the bar already.
            let help = board
                .card
                .as_ref()
                .is_some_and(|card| card.kind != CardKind::Note);
            if help && self.pictures.is_none() {
                self.small = false;
            }
        }

        // A file or a folder dropped on the panel is something to read.
        let dropped = ctx.input(|input| {
            let mut files = input.raw.dropped_files.iter();
            files.find_map(|file| file.path.clone())
        });
        if let Some(path) = dropped
            && board.mode == Mode::Assist
        {
            let (about, _) = self
                .context
                .take()
                .unwrap_or_else(|| (board.about.clone(), String::new()));
            self.context = Some((about, path.to_string_lossy().into_owned()));
            self.small = false;
        }

        self.follow_user_size(ctx);
        let want = size_with(board, self.small, self.user_size);
        if self.size != Some(want) {
            // The right edge stays where it is: the dot sits where the
            // panel's corner was.
            if self.size.is_some()
                && let Some(outer) = ctx.input(|input| input.viewport().outer_rect)
            {
                let at = pos2(outer.right() - want.x, outer.top());
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(at));
            }
            // The smallest size first: the dot is smaller than an open
            // panel may be made.
            let least = if self.small {
                Vec2::splat(DOT)
            } else {
                window::PANEL_MIN.min(want)
            };
            ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(least));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(want));
            if self.size.is_some() {
                self.lift = Some((Instant::now(), 0));
            }
            // A size set here is not the user's.
            self.resizing = false;
            self.size = Some(want);
        }
        if !self.placed
            && let Some(monitor) = ctx.input(|input| input.viewport().monitor_size)
        {
            self.placed = true;
            let at = pos2((monitor.x - want.x - CORNER.x).max(0.0), CORNER.y);
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(at));
        }
    }

    /// While the user resizes the window, the size it has is theirs: it
    /// is no longer set for what is shown, and is kept for the next time
    /// once it has stopped changing.
    fn follow_user_size(&mut self, ctx: &egui::Context) {
        if self.small {
            self.resizing = false;
        }
        if self.resizing
            && let Some(inner) = ctx.input(|input| input.viewport().inner_rect)
            && let Some(size) = window::panel_size(inner.size())
            && Some(size) != self.size
        {
            self.user_size = Some(size);
            self.size = Some(size);
            self.unsaved = Some(Instant::now());
            self.lift = Some((Instant::now(), 0));
        }
        if let Some(at) = self.unsaved {
            if at.elapsed() >= Duration::from_millis(600) {
                self.unsaved = None;
                if let Some(size) = self.user_size
                    && self.pictures.is_none()
                {
                    window::remember_panel_size(size);
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(650));
            }
        }
    }

    /// Asks the window manager again to keep the panel above the others,
    /// at the times of `LIFTS`.
    fn stay_on_top(&mut self, ctx: &egui::Context) {
        let Some((from, sent)) = self.lift else {
            return;
        };
        // The first frame is drawn before the window is shown.
        if self.frames < 2 {
            ctx.request_repaint_after(Duration::from_millis(50));
            return;
        }
        let since = from.elapsed();
        if since >= LIFTS[sent] {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
            let sent = sent + 1;
            self.lift = (sent < LIFTS.len()).then_some((from, sent));
        }
        if let Some((_, sent)) = self.lift {
            ctx.request_repaint_after(LIFTS[sent].saturating_sub(since));
        }
    }

    // --- The dot -------------------------------------------------------------

    fn dot(&mut self, ui: &mut Ui, board: &Board) {
        let theme = self.look();
        let rect = ui.max_rect();
        let response = ui
            .interact(rect, Id::new("gesit-panel-dot"), Sense::click_and_drag())
            .on_hover_text("Gesit: click to open, drag to move");
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Open Gesit's panel"));
        if response.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if response.clicked() {
            self.small = false;
            self.focus = true;
        }
        let centre = rect.center();
        let radius = DOT / 2.0 - 2.0;
        let hot = response.hovered() || response.has_focus();
        let painter = ui.painter();
        painter.circle_filled(centre, radius, theme.ground);
        painter.circle_stroke(
            centre,
            radius - 0.75,
            Stroke::new(1.5_f32, if hot { theme.accent } else { theme.hairline }),
        );
        // The heart of it breathes while help is being worded.
        let heart = if board.busy {
            let time = ui.input(|input| input.time) as f32;
            ui.ctx().request_repaint_after(Duration::from_millis(40));
            9.0 + 2.5 * (time * 4.0).sin()
        } else {
            9.0
        };
        painter.circle_filled(centre, heart, theme.accent);
    }

    // --- The open panel ------------------------------------------------------

    fn draw(&mut self, ui: &mut Ui, board: &Board, notice: &str) {
        let theme = self.look();
        let full = ui.max_rect();
        let radius = theme::WINDOW_RADIUS;
        let header = Rect::from_min_max(full.min, pos2(full.right(), full.top() + HEADER));
        let painter = ui.painter().clone();
        painter.rect_filled(full, CornerRadius::same(radius), theme.ground);
        painter.rect_filled(
            header,
            CornerRadius {
                nw: radius,
                ne: radius,
                sw: 0,
                se: 0,
            },
            theme.rail,
        );
        let line = Stroke::new(1.0_f32, theme.hairline);
        painter.line_segment([header.left_bottom(), header.right_bottom()], line);
        painter.rect_stroke(full, CornerRadius::same(radius), line, StrokeKind::Inside);

        self.header(ui, header, board);
        let body = Rect::from_min_max(pos2(full.left(), header.bottom()), full.max)
            .shrink2(vec2(16.0, 14.0));
        ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            self.entry(ui, board, notice);
            match board.mode {
                Mode::Assist => self.assist(ui, board),
                Mode::Assistant => {
                    let room = ui.available_height();
                    self.card(ui, board, room);
                }
            }
        });
    }

    fn header(&mut self, ui: &mut Ui, rect: Rect, board: &Board) {
        let theme = self.look();
        // The whole strip moves the window, on the press itself; its
        // controls keep theirs, and its outer edge resizes.
        window::grab(ui.ctx(), &[rect.shrink(window::EDGE)]);
        let inside = rect.shrink2(vec2(12.0, 0.0));
        let layout = Layout::left_to_right(Align::Center);
        ui.scope_builder(UiBuilder::new().max_rect(inside).layout(layout), |ui| {
            let mut mode = board.mode;
            let modes = Mode::ALL.map(|mode| (mode, mode.label()));
            if widgets::segmented(ui, &theme, &mut mode, &modes) {
                self.send(Request::Hear {
                    control: Control::Mode(mode),
                });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if widgets::close(ui, &theme)
                    .on_hover_text("Close the panel. The mode stays as it is.")
                    .clicked()
                {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }
                if widgets::shrink(ui, &theme)
                    .on_hover_text("Shrink to a dot")
                    .clicked()
                {
                    self.small = true;
                }
                let percent = (self.opacity * 100.0).round();
                if widgets::see_through(ui, &theme, self.opacity)
                    .on_hover_text(format!(
                        "Opacity {percent}%: click to make the panel more see-through"
                    ))
                    .clicked()
                {
                    self.opacity = window::next_opacity(self.opacity);
                    window::remember_panel_opacity(self.opacity);
                }
            });
        });
    }

    /// The field at the bottom, where the user types, with the mode's own
    /// switches above it.
    fn entry(&mut self, ui: &mut Ui, board: &Board, notice: &str) {
        let theme = self.look();
        let (hint, action) = match board.mode {
            Mode::Assist => ("Ask anything about the talk", "Ask"),
            Mode::Assistant => ("Type what you want done", "Do it"),
        };
        egui::TopBottomPanel::bottom("gesit-panel-entry")
            .frame(egui::Frame::NONE)
            .show_separator_line(false)
            .show_inside(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.add_space(4.0);
                self.switches(ui, board);
                let trouble = if notice.is_empty() {
                    board.trouble.as_str()
                } else {
                    notice
                };
                if !trouble.is_empty() {
                    widgets::remark(ui, theme.warn, trouble);
                }
                // The button first, from the right: the field has the rest.
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clicked = widgets::button(ui, &theme, Kind::Primary, action).clicked();
                    // The field's own margins come on top of its width.
                    let width = (ui.available_width() - 20.0).max(80.0);
                    let field = widgets::field(ui, &mut self.typed, hint, width);
                    if std::mem::take(&mut self.focus) {
                        field.request_focus();
                    }
                    let entered =
                        field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
                    if (entered || clicked) && !self.typed.trim().is_empty() {
                        let text = std::mem::take(&mut self.typed);
                        self.send(Request::Tell { text });
                        self.focus = true;
                    }
                });
            });
    }

    fn switches(&mut self, ui: &mut Ui, board: &Board) {
        let theme = self.look();
        if board.mode == Mode::Assistant || board.call.is_empty() {
            return;
        }
        widgets::remark(
            ui,
            theme.quiet,
            &format!(
                "Say or type \u{201c}{}, \u{2026}\u{201d} to have Gesit do something.",
                board.call
            ),
        );
    }

    fn assist(&mut self, ui: &mut Ui, board: &Board) {
        self.context(ui, board);
        self.bubbles(ui, board);
        let room = ui.available_height();
        // The help comes first: the talk has what is left. Code gets more.
        let code = board
            .card
            .as_ref()
            .is_some_and(|card| !card.code.is_empty());
        let share = if code { 0.75 } else { 0.55 };
        self.card(ui, board, room * share);
        let theme = self.look();
        self.talk(ui, board, &theme);
    }

    /// The bubbles that fit the talk now. They change quietly as it goes,
    /// never take the focus, and word nothing until one is clicked.
    fn bubbles(&mut self, ui: &mut Ui, board: &Board) {
        let theme = self.look();
        if board.bubbles.is_empty() {
            widgets::remark_line(
                ui,
                theme.quiet,
                "Help to click shows here as the talk goes.",
            );
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            // While one is worded, the others wait.
            ui.add_enabled_ui(!board.busy, |ui| {
                for bubble in &board.bubbles {
                    let working = board.working_on == Some(*bubble);
                    if widgets::chip(ui, &theme, bubble.label(), working).clicked() {
                        self.send(Request::Help { want: *bubble });
                    }
                }
            });
        });
    }

    /// What the user is busy with: a line about it, or the fields for it.
    fn context(&mut self, ui: &mut Ui, board: &Board) {
        let theme = self.look();
        let Some((about, path)) = &mut self.context else {
            let mut open = false;
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let set = !(board.about.is_empty() && board.path.is_empty());
                    let label = if set { "Change" } else { "Tell it" };
                    open = widgets::button(ui, &theme, Kind::Plain, label).clicked();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        widgets::remark_line(ui, theme.quiet, &going_by(board));
                    });
                });
            });
            if open {
                self.context = Some((board.about.clone(), board.path.clone()));
            }
            return;
        };
        let mut done = None;
        egui::Frame::new()
            .fill(theme.surface)
            .stroke(Stroke::new(1.0_f32, theme.hairline))
            .corner_radius(CornerRadius::same(theme::GROUP_RADIUS))
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("What are you busy with?")
                        .font(FontId::new(12.5, theme::bold()))
                        .color(theme.accent),
                );
                widgets::lines(
                    ui,
                    about,
                    "The weekly about the new website. I show the numbers.",
                    3,
                );
                let width = ui.available_width() - 20.0;
                widgets::field(
                    ui,
                    path,
                    "A file or a folder to read, such as ~/agenda.md",
                    width,
                );
                widgets::remark(
                    ui,
                    theme.quiet,
                    "Or drop one on this panel. It goes to your own AI, with what is said.",
                );
                ui.horizontal(|ui| {
                    if widgets::button(ui, &theme, Kind::Primary, "Use this").clicked() {
                        done = Some(true);
                    }
                    if widgets::button(ui, &theme, Kind::Plain, "Cancel").clicked() {
                        done = Some(false);
                    }
                });
            });
        if done == Some(true) {
            let control = Control::Context {
                about: about.trim().to_string(),
                path: path.trim().to_string(),
            };
            self.send(Request::Hear { control });
        }
        if done.is_some() {
            self.context = None;
        }
    }

    /// The help on offer: what to say, the code to write, or what Gesit
    /// answered. `room` is the height it may take.
    fn card(&mut self, ui: &mut Ui, board: &Board, room: f32) {
        let theme = self.look();
        let card = board.card.as_ref();
        let title = card_title(board.mode, card);
        let edge = if card.is_some() {
            Theme::blend(theme.hairline, theme.accent, 0.55)
        } else {
            theme.hairline
        };
        egui::Frame::new()
            .fill(theme.surface)
            .stroke(Stroke::new(1.0_f32, edge))
            .corner_radius(CornerRadius::same(theme::GROUP_RADIUS))
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(title)
                            .font(FontId::new(12.5, theme::bold()))
                            .color(theme.accent),
                    );
                    if board.busy {
                        widgets::remark(ui, theme.quiet, "working on it\u{2026}");
                        ui.ctx().request_repaint_after(Duration::from_millis(200));
                    }
                });
                // The buttons keep their place under whatever fits above.
                let above = (room - 12.0 * 2.0 - 22.0 - widgets::CONTROL_HEIGHT - 24.0).max(60.0);
                egui::ScrollArea::vertical()
                    .id_salt("gesit-panel-card")
                    .scroll_source(window::SCROLL)
                    .max_height(above)
                    .auto_shrink([false, true])
                    .show(ui, |ui| match card {
                        Some(card) => self.card_body(ui, card, &theme),
                        None => {
                            ui.label(
                                RichText::new(waiting(board))
                                    .font(FontId::new(14.0, FontFamily::Proportional))
                                    .color(theme.quiet),
                            );
                        }
                    });
                self.card_buttons(ui, board, &theme);
            });
    }

    fn card_body(&self, ui: &mut Ui, card: &Card, theme: &Theme) {
        // Large enough to read aloud from at a glance.
        let size = match card.kind {
            CardKind::Word => 22.0,
            CardKind::Say => 19.0,
            CardKind::Plain => 16.0,
            CardKind::Code | CardKind::Note => 15.0,
        };
        if !card.text.is_empty() {
            ui.label(
                RichText::new(&card.text)
                    .font(FontId::new(size, FontFamily::Proportional))
                    .color(theme.text),
            );
        }
        if !card.code.is_empty() {
            egui::Frame::new()
                .fill(theme.rail)
                .stroke(Stroke::new(1.0_f32, theme.hairline))
                .corner_radius(CornerRadius::same(theme::CONTROL_RADIUS))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::horizontal()
                        .id_salt("gesit-panel-code")
                        .scroll_source(window::SCROLL)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&card.code)
                                        .font(FontId::new(13.5, FontFamily::Monospace))
                                        .color(theme.text),
                                )
                                .wrap_mode(egui::TextWrapMode::Extend),
                            );
                        });
                });
        }
        if !card.gloss.is_empty() {
            ui.label(
                RichText::new(&card.gloss)
                    .font(FontId::new(13.5, FontFamily::Proportional))
                    .color(theme.quiet),
            );
        }
        if !card.about.is_empty() {
            let lead = match card.kind {
                CardKind::Say | CardKind::Code | CardKind::Word => "For",
                CardKind::Plain | CardKind::Note => "You asked",
            };
            widgets::remark(
                ui,
                theme.quiet,
                &format!("{lead}: \u{201c}{}\u{201d}", shorten(&card.about, 140)),
            );
        }
    }

    fn card_buttons(&mut self, ui: &mut Ui, board: &Board, theme: &Theme) {
        let card = board.card.as_ref();
        ui.horizontal(|ui| {
            let copy = card.and_then(|card| match card.kind {
                CardKind::Code if !card.code.is_empty() => Some(("Copy the code", &card.code)),
                CardKind::Note => None,
                _ if !card.text.is_empty() => Some(("Copy", &card.text)),
                _ => None,
            });
            if let Some((label, text)) = copy {
                let fresh = self.copied.is_some_and(|at| at.elapsed() < COPIED);
                let label = if fresh { "Copied" } else { label };
                if widgets::button(ui, theme, Kind::Primary, label).clicked() {
                    ui.ctx().copy_text(text.clone());
                    self.copied = Some(Instant::now());
                }
                if fresh {
                    ui.ctx().request_repaint_after(Duration::from_millis(200));
                }
            }
        });
    }

    /// The conversation, newest at the bottom, which is where it stays.
    fn talk(&self, ui: &mut Ui, board: &Board, theme: &Theme) {
        egui::ScrollArea::vertical()
            .id_salt("gesit-panel-talk-lines")
            .scroll_source(window::SCROLL)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                if board.lines.is_empty() {
                    widgets::remark(
                        ui,
                        theme.quiet,
                        "What is said shows here as it is said: the others from the computer's sound, you from the microphone.",
                    );
                }
                let width = ui.available_width();
                for line in &board.lines {
                    ui.label(said(line, theme, width));
                }
            });
    }

    // --- Pictures ------------------------------------------------------------

    fn picture(&mut self, ctx: &egui::Context) {
        let Some(pictures) = &mut self.pictures else {
            return;
        };
        let taken = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = taken {
            let name = pictures.samples[pictures.at].name;
            let file = pictures.dir.join(format!(
                "panel-{name}-{}.jpg",
                if self.theme.dark { "dark" } else { "light" }
            ));
            let written = crate::frames::encode_jpeg(&super::flatten(&image), 92)
                .and_then(|jpeg| Ok(std::fs::write(&file, jpeg)?));
            match written {
                Ok(()) => println!("{}", file.display()),
                Err(e) => eprintln!("gesit: could not write {}: {e:#}", file.display()),
            }
            pictures.at += 1;
            pictures.frames = 0;
            pictures.asked = false;
            if pictures.at >= pictures.samples.len() {
                self.pictures = None;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            return;
        }
        // A few frames pass first: the window has to take its new size.
        pictures.frames += 1;
        if pictures.frames >= 14 && !pictures.asked {
            pictures.asked = true;
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
        }
        ctx.request_repaint_after(Duration::from_millis(30));
    }
}

/// The card's title: what kind of help it is.
fn card_title(mode: Mode, card: Option<&Card>) -> &'static str {
    match (mode, card.map(|card| (card.kind, card.bubble))) {
        (_, Some((CardKind::Note, _))) | (Mode::Assistant, _) => "Gesit",
        (Mode::Assist, Some((CardKind::Say, Some(Bubble::Ask)))) => "Ask this",
        (Mode::Assist, Some((CardKind::Say, _))) => "Say this",
        (Mode::Assist, Some((CardKind::Word, _))) => "The word",
        (Mode::Assist, Some((CardKind::Plain, _))) => "Answer",
        (Mode::Assist, Some((CardKind::Code, _))) => "Write this",
        (Mode::Assist, None) => "Help",
    }
}

/// What the card says while there is no help on it yet.
fn waiting(board: &Board) -> &'static str {
    match board.mode {
        _ if board.busy => "Your AI is working on it.",
        Mode::Assist => {
            "Click a bubble above for a reply, the code, a side to take or the word you are looking for, or ask below. Nothing goes to your AI until you do."
        }
        Mode::Assistant => "Say or type what you want done. What Gesit answers shows here.",
    }
}

/// What the help goes by, in one line.
fn going_by(board: &Board) -> String {
    match (board.about.as_str(), board.path.as_str()) {
        ("", "") => "Say what you are busy with and the help fits better.".into(),
        ("", path) => format!("Goes by {}", shorten(path, 40)),
        (about, "") => format!("Goes by: {}", shorten(about, 40)),
        (about, path) => format!("Goes by: {}, and {}", shorten(about, 22), shorten(path, 22)),
    }
}

/// One line of the talk: who said it, then what.
fn said(line: &Said, theme: &Theme, width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let (who, color) = if line.mine {
        ("You  ", theme.accent)
    } else {
        ("Them  ", theme.quiet)
    };
    job.append(
        who,
        0.0,
        TextFormat {
            font_id: FontId::new(12.5, theme::bold()),
            color,
            ..Default::default()
        },
    );
    job.append(
        &line.text,
        0.0,
        TextFormat {
            font_id: FontId::new(14.0, FontFamily::Proportional),
            color: theme.text,
            ..Default::default()
        },
    );
    job
}

impl eframe::App for Panel {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // The panel draws its own rounded shape, or its dot, on nothing.
        [0.0; 4]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (board, notice, gone) = {
            let shared = self.shared.lock().unwrap();
            (shared.board.clone(), shared.notice.clone(), shared.gone)
        };
        if gone {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let board = match &self.pictures {
            Some(pictures) => {
                let Sample {
                    board,
                    small,
                    editing,
                    ..
                } = &pictures.samples[pictures.at];
                self.small = *small;
                self.context = editing.then(|| (board.about.clone(), board.path.clone()));
                board.clone()
            }
            None => board.unwrap_or_default(),
        };
        self.follow(ctx, &board);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                if self.small {
                    self.dot(ui, &board);
                } else {
                    self.draw(ui, &board, &notice);
                }
            });
        if !self.small && self.pictures.is_none() {
            let whole = ctx.content_rect();
            if window::resize_edges(ctx, whole) {
                self.resizing = true;
            }
        }
        if !self.small && ctx.input(|input| input.key_pressed(Key::Escape)) {
            self.small = true;
        }
        self.frames += 1;
        self.stay_on_top(ctx);
        self.picture(ctx);
    }
}

/// Opens the panel and returns when it is closed. With `pictures`, it
/// writes a picture of each of its looks into that directory and closes.
pub fn run(pictures: Option<PathBuf>) -> Result<()> {
    let first = Board {
        mode: Mode::Assist,
        ..Board::default()
    };
    let viewport = egui::ViewportBuilder::default()
        .with_title("Gesit panel")
        .with_app_id("gesit")
        .with_inner_size(size_with(
            &first,
            false,
            pictures
                .is_none()
                .then(window::remembered_panel_size)
                .flatten(),
        ))
        .with_min_inner_size([DOT, DOT])
        // Undecorated: its own edges resize it (`window::resize_edges`).
        .with_resizable(true)
        .with_decorations(false)
        .with_transparent(true)
        // Always, and asked again once it is on the screen: see `LIFTS`.
        .with_window_level(WindowLevel::AlwaysOnTop);
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "gesit-panel",
        options,
        Box::new(move |cc| Ok(Box::new(Panel::new(cc, pictures)))),
    )
    .map_err(|e| anyhow!("could not open the panel: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_is_a_dot_at_rest_and_wider_for_code() {
        let board = |mode, code: &str| Board {
            mode,
            card: Some(Card {
                code: code.into(),
                ..Card::default()
            }),
            ..Board::default()
        };
        let (talk, code) = (board(Mode::Assist, ""), board(Mode::Assist, "x = 1"));
        assert_eq!(size_for(&talk, true), Vec2::splat(DOT));
        assert_eq!(size_for(&code, true), Vec2::splat(DOT));
        assert!(size_for(&code, false).x > size_for(&talk, false).x);
        let requests = board(Mode::Assistant, "");
        assert!(size_for(&requests, false).y < size_for(&talk, false).y);
    }

    #[test]
    fn the_users_size_holds_for_the_open_panel_only() {
        let code = Board {
            mode: Mode::Assist,
            card: Some(Card {
                code: "x = 1".into(),
                ..Card::default()
            }),
            ..Board::default()
        };
        let mine = vec2(500.0, 400.0);
        assert_eq!(size_with(&code, false, Some(mine)), mine);
        assert_eq!(size_with(&code, true, Some(mine)), Vec2::splat(DOT));
        assert_eq!(size_with(&code, false, None), size_for(&code, false));
    }

    #[test]
    fn every_look_of_the_panel_has_a_sample_to_picture() {
        let samples = samples();
        for mode in Mode::ALL {
            let shown = |sample: &Sample| sample.board.mode == mode && !sample.small;
            assert!(samples.iter().any(shown), "{mode:?}");
        }
        let kinds = [
            CardKind::Say,
            CardKind::Plain,
            CardKind::Code,
            CardKind::Word,
            CardKind::Note,
        ];
        for kind in kinds {
            let has = |sample: &Sample| sample.board.card.as_ref().is_some_and(|c| c.kind == kind);
            assert!(samples.iter().any(has), "{kind:?}");
        }
        assert!(samples.iter().any(|sample| sample.small));
        // Every bubble, and one being worded, is pictured.
        for bubble in Bubble::ALL {
            assert!(
                samples
                    .iter()
                    .any(|sample| sample.board.bubbles.contains(&bubble)),
                "{bubble:?}"
            );
        }
        assert!(
            samples
                .iter()
                .any(|sample| sample.board.working_on.is_some())
        );
        assert!(samples.iter().any(|sample| sample.editing));
        // No sample says nothing where a card should be.
        for sample in &samples {
            assert!(!waiting(&sample.board).is_empty(), "{}", sample.name);
            assert!(!going_by(&sample.board).is_empty(), "{}", sample.name);
        }
    }

    /// Lays out every look without a window, and checks that no words stand
    /// outside the panel.
    #[test]
    fn every_look_fits_the_panel() {
        for theme in [Theme::dark(), Theme::light()] {
            for sample in samples().into_iter().filter(|sample| !sample.small) {
                let ctx = egui::Context::default();
                theme::install(&ctx, &theme);
                let (requests, _inbox) = channel();
                let board = &sample.board;
                let mut panel = Panel {
                    theme: theme.clone(),
                    shared: Default::default(),
                    requests,
                    typed: String::new(),
                    context: sample
                        .editing
                        .then(|| (board.about.clone(), board.path.clone())),
                    small: false,
                    size: None,
                    user_size: None,
                    resizing: false,
                    unsaved: None,
                    lift: None,
                    frames: 0,
                    placed: false,
                    seen_raise: 0,
                    seen_card: None,
                    copied: None,
                    focus: false,
                    opacity: 1.0,
                    pictures: None,
                };
                let window = Rect::from_min_size(pos2(0.0, 0.0), size_for(board, false));
                let input = || egui::RawInput {
                    screen_rect: Some(window),
                    ..Default::default()
                };
                let mut look = || {
                    ctx.run(input(), |ctx| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE)
                            .show(ctx, |ui| panel.draw(ui, board, ""));
                    })
                };
                look();
                let mut seen = 0;
                for shown in look().shapes {
                    let egui::Shape::Text(text) = &shown.shape else {
                        continue;
                    };
                    let at = text.visual_bounding_rect();
                    // What scrolls has a window of its own.
                    let free = shown.clip_rect.contains_rect(window);
                    seen += usize::from(free);
                    assert!(
                        !free || window.shrink(8.0).contains_rect(at),
                        "{}: \u{201c}{}\u{201d} at {at:?}",
                        sample.name,
                        text.galley.text()
                    );
                }
                assert!(
                    seen > 2,
                    "{}: only {seen} texts were looked at",
                    sample.name
                );
            }
        }
    }

    #[test]
    fn a_line_of_talk_names_who_said_it() {
        let theme = Theme::dark();
        let mine = said(
            &Said {
                mine: true,
                text: "Sudah sembilan puluh persen.".into(),
            },
            &theme,
            300.0,
        );
        assert!(mine.text.starts_with("You"), "{}", mine.text);
        assert!(mine.text.ends_with("Sudah sembilan puluh persen."));
        let theirs = said(
            &Said {
                mine: false,
                text: "When is it done?".into(),
            },
            &theme,
            300.0,
        );
        assert!(theirs.text.starts_with("Them"), "{}", theirs.text);
    }
}
