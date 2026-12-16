//! The panel: a small window that stays above the others while Gesit is
//! among people. In a meeting it shows what to say and takes what the user
//! wants to say; in coding mode it shows the code to write. It shrinks to a
//! dot, which a click opens again.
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
    Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, ViewportCommand, WidgetInfo, WidgetType, pos2,
    vec2,
};

use super::theme::{self, Theme};
use super::widgets::{self, Kind};
use crate::actions::shorten;
use crate::config::Replies;
use crate::edit::{self, Change};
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
fn size_for(mode: Mode, small: bool) -> Vec2 {
    if small {
        return Vec2::splat(DOT);
    }
    match mode {
        Mode::Assistant => vec2(WIDTH, ASSISTANT_HEIGHT),
        Mode::Meeting => vec2(WIDTH, HEIGHT),
        Mode::Coding => vec2(CODE_WIDTH, HEIGHT),
    }
}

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

/// Made-up boards, for pictures of the panel: how its design is looked at
/// without a meeting.
fn samples() -> Vec<(&'static str, Board, bool)> {
    let line = |mine: bool, text: &str, translated: &str| Said {
        mine,
        text: text.into(),
        translated: translated.into(),
    };
    let meeting = Board {
        mode: Mode::Meeting,
        transcript: true,
        replies: Replies::Suggest,
        language: "English".into(),
        call: "Gesit".into(),
        lines: vec![
            line(
                false,
                "Thanks for joining. Before we start, can you tell us where the migration stands?",
                "Terima kasih sudah bergabung. Sebelum mulai, bisa ceritakan migrasinya sampai mana?",
            ),
            line(true, "Eh, migrasinya sudah sembilan puluh persen.", ""),
            line(
                false,
                "Great. And when do you expect the last tables to be moved?",
                "Bagus. Kapan kira-kira tabel terakhir dipindahkan?",
            ),
        ],
        card: Some(Card {
            kind: CardKind::Say,
            text: "We expect to move the last tables by [date]. The remaining ten percent are the audit logs, which we are copying in the background.".into(),
            gloss: "Kami perkirakan tabel terakhir pindah pada [tanggal]. Sepuluh persen sisanya log audit, yang sedang disalin di latar belakang.".into(),
            about: "Great. And when do you expect the last tables to be moved?".into(),
            ..Card::default()
        }),
        ..Board::default()
    };
    let coding = Board {
        mode: Mode::Coding,
        transcript: true,
        language: "English".into(),
        call: "Gesit".into(),
        lines: vec![line(
            false,
            "Given a list of numbers and a target, return the indices of the two numbers that add up to the target.",
            "",
        )],
        card: Some(Card {
            kind: CardKind::Code,
            text: "Walk the list once and remember each number's index. For every number, look up whether the one that completes the target was seen already.".into(),
            code: "def two_sum(nums: list[int], target: int) -> list[int]:\n    seen: dict[int, int] = {}\n    for i, n in enumerate(nums):\n        if target - n in seen:\n            return [seen[target - n], i]\n        seen[n] = i\n    return []".into(),
            code_language: "python".into(),
            gloss: "O(n) time, O(n) space.".into(),
            about: "Return the indices of the two numbers that add up to the target.".into(),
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
        mode: Mode::Meeting,
        transcript: true,
        replies: Replies::Suggest,
        language: "English".into(),
        call: "Gesit".into(),
        busy: true,
        ..Board::default()
    };
    vec![
        ("meeting", meeting.clone(), false),
        ("meeting-empty", waiting, false),
        ("coding", coding, false),
        ("assistant", assistant, false),
        ("dot", meeting, true),
    ]
}

/// A run that writes pictures of the panel and closes.
struct Pictures {
    dir: PathBuf,
    samples: Vec<(&'static str, Board, bool)>,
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
    /// Shrunk to the dot.
    small: bool,
    /// The size the window was last asked to be.
    size: Option<Vec2>,
    placed: bool,
    seen_raise: u64,
    seen_card: Option<Card>,
    copied: Option<Instant>,
    /// Put the caret in the field on the next frame.
    focus: bool,
    pictures: Option<Pictures>,
}

impl Panel {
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
            small: false,
            size: None,
            placed: false,
            seen_raise,
            seen_card: None,
            copied: None,
            focus: true,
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

    /// Changes one of the settings the panel carries: now, in the Gesit
    /// that runs, and in the config, so that it holds.
    fn set(&self, key: &'static str, change: Change, control: Control) {
        if let Err(e) = edit::save(&[(&["hearing", key], change)]) {
            self.shared.lock().unwrap().notice = format!("{e:#}");
        }
        self.send(Request::Hear { control });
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

        let want = size_for(board.mode, self.small);
        if self.size != Some(want) {
            // The right edge stays where it is: the dot sits where the
            // panel's corner was.
            if self.size.is_some()
                && let Some(outer) = ctx.input(|input| input.viewport().outer_rect)
            {
                let at = pos2(outer.right() - want.x, outer.top());
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(at));
            }
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(want));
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

    // --- The dot -------------------------------------------------------------

    fn dot(&mut self, ui: &mut Ui, board: &Board) {
        let theme = self.theme.clone();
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
        let theme = self.theme.clone();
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
                Mode::Meeting => self.meeting(ui, board),
                Mode::Coding => self.coding(ui, board),
                Mode::Assistant => self.assistant(ui, board),
            }
        });
    }

    fn header(&mut self, ui: &mut Ui, rect: Rect, board: &Board) {
        let theme = self.theme.clone();
        // The whole strip moves the window; its controls sit above it.
        let grip = ui.interact(rect, Id::new("gesit-panel-grip"), Sense::click_and_drag());
        if grip.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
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
            });
        });
    }

    /// The field at the bottom, where the user types, with the mode's own
    /// switches above it.
    fn entry(&mut self, ui: &mut Ui, board: &Board, notice: &str) {
        let theme = self.theme.clone();
        let (hint, action) = match board.mode {
            Mode::Meeting => ("Type what you want to say, in your own language", "Word it"),
            Mode::Coding => ("Ask about the problem or the code", "Ask"),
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
        let theme = self.theme.clone();
        if board.mode == Mode::Assistant {
            return;
        }
        if board.mode == Mode::Meeting {
            let mut replies = board.replies;
            let kinds = [
                (Replies::Suggest, "Suggest replies"),
                (Replies::Translate, "Only word mine"),
                (Replies::Off, "Off"),
            ];
            if widgets::segmented(ui, &theme, &mut replies, &kinds) {
                self.set(
                    "reply",
                    Change::Text(replies.key().into()),
                    Control::Replies(replies),
                );
            }
        }
        ui.horizontal(|ui| {
            let mut shown = board.transcript;
            if widgets::toggle(ui, &theme, &mut shown, "Show the conversation").changed() {
                self.set(
                    "transcript",
                    Change::Flag(shown),
                    Control::Transcript(shown),
                );
            }
            ui.label(RichText::new("Conversation").color(theme.text));
            if !board.call.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::remark(
                        ui,
                        theme.quiet,
                        &format!(
                            "Say or type \u{201c}{}, \u{2026}\u{201d} to have it act",
                            board.call
                        ),
                    );
                });
            }
        });
    }

    fn meeting(&mut self, ui: &mut Ui, board: &Board) {
        let theme = self.theme.clone();
        let room = ui.available_height();
        // What to say comes first: the talk has what is left.
        let share = if board.transcript { 0.62 } else { 1.0 };
        self.card(ui, board, room * share);
        if board.transcript {
            self.talk(ui, board, &theme);
        }
    }

    fn coding(&mut self, ui: &mut Ui, board: &Board) {
        let theme = self.theme.clone();
        if board.transcript {
            egui::TopBottomPanel::bottom("gesit-panel-talk")
                .frame(egui::Frame::NONE)
                .show_separator_line(false)
                .exact_height(96.0)
                .show_inside(ui, |ui| self.talk(ui, board, &theme));
        }
        let room = ui.available_height();
        self.card(ui, board, room);
    }

    fn assistant(&mut self, ui: &mut Ui, board: &Board) {
        let room = ui.available_height();
        self.card(ui, board, room);
    }

    /// The help on offer: what to say, the code to write, or what Gesit
    /// answered. `room` is the height it may take.
    fn card(&mut self, ui: &mut Ui, board: &Board, room: f32) {
        let theme = self.theme.clone();
        let card = board.card.as_ref();
        let title = match (board.mode, card.map(|card| card.kind)) {
            (_, Some(CardKind::Note)) => "Gesit",
            (Mode::Meeting, _) => "Say this",
            (Mode::Coding, _) => "Write this",
            (Mode::Assistant, _) => "Gesit",
        };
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
        let size = if card.kind == CardKind::Say {
            19.0
        } else {
            15.0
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
                CardKind::Say => "For",
                CardKind::Code => "For",
                CardKind::Note => "You asked",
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
            let ask = match board.mode {
                Mode::Meeting => Some("What can I say?"),
                Mode::Coding => Some("Solve what is on screen"),
                Mode::Assistant => None,
            };
            if let Some(ask) = ask
                && widgets::button(ui, theme, Kind::Plain, ask).clicked()
            {
                self.send(Request::Help);
            }
        });
    }

    /// The conversation, newest at the bottom, which is where it stays.
    fn talk(&self, ui: &mut Ui, board: &Board, theme: &Theme) {
        egui::ScrollArea::vertical()
            .id_salt("gesit-panel-talk-lines")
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
                    if !line.translated.is_empty() {
                        widgets::remark(ui, theme.quiet, &line.translated);
                    }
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
            let name = pictures.samples[pictures.at].0;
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

/// What the card says while there is no help on it yet.
fn waiting(board: &Board) -> &'static str {
    match (board.mode, board.replies) {
        (Mode::Meeting, Replies::Suggest) => {
            "When someone asks you something, what you can answer shows here. Or type below what you want to say, in your own language."
        }
        (Mode::Meeting, Replies::Translate) => {
            "Say or type what you want to say, in your own language. It shows here in the meeting's language."
        }
        (Mode::Meeting, Replies::Off) => {
            "Replies are off: Gesit only writes down what is said. Type below to have something worded all the same."
        }
        (Mode::Coding, _) => {
            "When a problem is asked, or you ask for it, the code to write shows here."
        }
        (Mode::Assistant, _) => "Say or type what you want done. What Gesit answers shows here.",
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
                let (_, board, small) = &pictures.samples[pictures.at];
                self.small = *small;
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
        if !self.small && ctx.input(|input| input.key_pressed(Key::Escape)) {
            self.small = true;
        }
        self.picture(ctx);
    }
}

/// Opens the panel and returns when it is closed. With `pictures`, it
/// writes a picture of each of its looks into that directory and closes.
pub fn run(pictures: Option<PathBuf>) -> Result<()> {
    let viewport = egui::ViewportBuilder::default()
        .with_title("Gesit panel")
        .with_app_id("gesit")
        .with_inner_size(size_for(Mode::Meeting, false))
        .with_min_inner_size([DOT, DOT])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top();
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
        assert_eq!(size_for(Mode::Meeting, true), Vec2::splat(DOT));
        assert_eq!(size_for(Mode::Coding, true), Vec2::splat(DOT));
        assert!(size_for(Mode::Coding, false).x > size_for(Mode::Meeting, false).x);
        assert!(size_for(Mode::Assistant, false).y < size_for(Mode::Meeting, false).y);
    }

    #[test]
    fn every_look_of_the_panel_has_a_sample_to_picture() {
        let samples = samples();
        for mode in Mode::ALL {
            assert!(
                samples
                    .iter()
                    .any(|(_, board, small)| board.mode == mode && !small),
                "{mode:?}"
            );
        }
        assert!(samples.iter().any(|(_, _, small)| *small));
        // No sample says nothing where a card should be.
        for (name, board, _) in &samples {
            assert!(!waiting(board).is_empty(), "{name}");
        }
    }

    #[test]
    fn a_line_of_talk_names_who_said_it() {
        let theme = Theme::dark();
        let mine = said(
            &Said {
                mine: true,
                text: "Sudah sembilan puluh persen.".into(),
                translated: String::new(),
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
                translated: String::new(),
            },
            &theme,
            300.0,
        );
        assert!(theirs.text.starts_with("Them"), "{}", theirs.text);
    }
}
