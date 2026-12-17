//! The controls the settings pages are built from. Each one is drawn here so
//! that every state it can be in (resting, hovered, pressed, focused, off)
//! looks like it belongs to Gesit.

use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CornerRadius, EventFilter, FocusDirection, FontFamily, FontId, Galley,
    Key, Layout, Popup, PopupCloseBehavior, Pos2, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, WidgetInfo, WidgetType,
    emath::RectAlign,
    pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use super::theme::{self, Theme};

/// The room a row keeps at its right edge for its control.
const CONTROL_COLUMN: f32 = 250.0;
/// No row is lower than this, so rows of one line and of three line up.
const ROW_MIN: f32 = 58.0;
/// The same for rows that state a fact.
const FACT_MIN: f32 = 44.0;
/// The height of buttons and other one-line controls.
pub const CONTROL_HEIGHT: f32 = 34.0;

fn body_font() -> FontId {
    FontId::new(14.0, FontFamily::Proportional)
}

fn small_font() -> FontId {
    FontId::new(12.5, FontFamily::Proportional)
}

/// The ring around whatever the keyboard is on.
fn focus_ring(ui: &Ui, theme: &Theme, rect: Rect, radius: f32) {
    ui.painter().rect_stroke(
        rect.expand(3.0),
        CornerRadius::same((radius + 3.0).round().clamp(0.0, 255.0) as u8),
        Stroke::new(2.0_f32, theme.accent),
        StrokeKind::Inside,
    );
}

/// A title with an optional note under it, laid out to a width.
struct Lines {
    title: Arc<Galley>,
    note: Option<Arc<Galley>>,
}

impl Lines {
    const GAP: f32 = 3.0;

    fn new(
        ui: &Ui,
        title: &str,
        title_color: Color32,
        note: &str,
        note_color: Color32,
        width: f32,
    ) -> Self {
        let width = width.max(120.0);
        let painter = ui.painter();
        Self {
            title: painter.layout(title.to_string(), body_font(), title_color, width),
            note: (!note.is_empty())
                .then(|| painter.layout(note.to_string(), small_font(), note_color, width)),
        }
    }

    fn height(&self) -> f32 {
        let note = self
            .note
            .as_ref()
            .map_or(0.0, |note| Self::GAP + note.size().y);
        self.title.size().y + note
    }

    /// Paints the lines with their left edge at `left` and their middle on
    /// the height of `middle`.
    fn paint(&self, ui: &Ui, left: f32, middle: f32) {
        let top = (middle - self.height() / 2.0).round();
        let painter = ui.painter();
        painter.galley(pos2(left, top), self.title.clone(), Color32::PLACEHOLDER);
        if let Some(note) = &self.note {
            let at = pos2(left, top + self.title.size().y + Self::GAP);
            painter.galley(at, note.clone(), Color32::PLACEHOLDER);
        }
    }
}

/// The name of a page and one line about it.
pub fn page(ui: &mut Ui, theme: &Theme, title: &str, lead: &str) {
    ui.label(
        RichText::new(title)
            .font(FontId::new(22.0, theme::bold()))
            .color(theme.text),
    );
    ui.add_space(2.0);
    ui.label(RichText::new(lead).font(body_font()).color(theme.quiet));
    ui.add_space(4.0);
}

/// The name of a group of settings.
pub fn section(ui: &mut Ui, theme: &Theme, title: &str) {
    ui.add_space(20.0);
    ui.label(
        RichText::new(title)
            .font(FontId::new(13.0, theme::bold()))
            .color(theme.text),
    );
    ui.add_space(8.0);
}

/// A box of rows, divided by hairlines.
pub struct Group<'a> {
    ui: &'a mut Ui,
    theme: &'a Theme,
    first: bool,
}

pub fn group(ui: &mut Ui, theme: &Theme, body: impl FnOnce(&mut Group<'_>)) {
    egui::Frame::new()
        .fill(theme.surface)
        .stroke(Stroke::new(1.0_f32, theme.hairline))
        .corner_radius(CornerRadius::same(theme::GROUP_RADIUS))
        .inner_margin(egui::Margin::symmetric(16, 2))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut group = Group {
                ui,
                theme,
                first: true,
            };
            body(&mut group);
        });
}

impl Group<'_> {
    fn divider(&mut self) {
        if self.first {
            self.first = false;
            return;
        }
        let size = vec2(self.ui.available_width(), 1.0);
        let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
        self.ui
            .painter()
            .rect_filled(rect, 0.0, self.theme.hairline);
    }

    /// A setting: what it is on the left, its control on the right. The
    /// control is laid out from the right edge, so the first thing added
    /// sits furthest right.
    pub fn row(&mut self, title: &str, note: &str, control: impl FnOnce(&mut Ui)) {
        self.item(ROW_MIN, title, note, control);
    }

    /// A row for lists of facts rather than settings: lower, so that many
    /// of them fit.
    pub fn fact(&mut self, title: &str, note: &str, control: impl FnOnce(&mut Ui)) {
        self.item(FACT_MIN, title, note, control);
    }

    fn item(&mut self, lowest: f32, title: &str, note: &str, control: impl FnOnce(&mut Ui)) {
        self.divider();
        let theme = self.theme;
        let width = self.ui.available_width();
        let lines = Lines::new(
            self.ui,
            title,
            theme.text,
            note,
            theme.quiet,
            width - CONTROL_COLUMN,
        );
        let height = (lines.height() + 24.0).max(lowest);
        let (rect, _) = self
            .ui
            .allocate_exact_size(vec2(width, height), Sense::hover());
        lines.paint(self.ui, rect.left(), rect.center().y);
        let mut child = self.ui.new_child(
            UiBuilder::new()
                .id_salt(title)
                .max_rect(rect)
                .layout(Layout::right_to_left(Align::Center)),
        );
        child.spacing_mut().item_spacing = vec2(10.0, 0.0);
        control(&mut child);
    }

    /// One of several things to choose between. `tag` is a word shown at
    /// the right edge, in the given colour.
    pub fn choice(
        &mut self,
        selected: bool,
        enabled: bool,
        title: &str,
        note: &str,
        tag: Option<(&str, Color32)>,
    ) -> Response {
        self.divider();
        let theme = self.theme;
        let width = self.ui.available_width();
        let tag = tag.map(|(text, color)| {
            self.ui
                .painter()
                .layout_no_wrap(text.to_string(), small_font(), color)
        });
        let tag_width = tag.as_ref().map_or(0.0, |tag| tag.size().x + 16.0);
        let faded = Theme::blend(theme.quiet, theme.surface, 0.45);
        let (title_color, note_color) = if enabled {
            (theme.text, theme.quiet)
        } else {
            (faded, faded)
        };
        const LEAD: f32 = 32.0;
        let lines = Lines::new(
            self.ui,
            title,
            title_color,
            note,
            note_color,
            width - LEAD - tag_width,
        );
        let height = (lines.height() + 24.0).max(ROW_MIN);
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = self.ui.allocate_exact_size(vec2(width, height), sense);
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::RadioButton, enabled, selected, title)
        });
        if !self.ui.is_rect_visible(rect) {
            return response;
        }
        let wash = rect.expand2(vec2(8.0, -4.0));
        if enabled && (response.hovered() || response.is_pointer_button_down_on()) {
            let amount = if response.is_pointer_button_down_on() {
                0.09
            } else {
                0.05
            };
            self.ui.painter().rect_filled(
                wash,
                CornerRadius::same(theme::CONTROL_RADIUS),
                Theme::blend(theme.surface, theme.text, amount),
            );
        }
        if response.has_focus() {
            focus_ring(
                self.ui,
                theme,
                wash.shrink(3.0),
                theme::CONTROL_RADIUS as f32,
            );
        }
        let dot = pos2(rect.left() + 9.0, rect.center().y);
        let ring = if selected {
            theme.accent
        } else if enabled {
            theme.quiet
        } else {
            faded
        };
        let painter = self.ui.painter();
        painter.circle_stroke(dot, 8.0, Stroke::new(1.5_f32, ring));
        if selected {
            painter.circle_filled(dot, 4.5, theme.accent);
        }
        lines.paint(self.ui, rect.left() + LEAD, rect.center().y);
        if let Some(tag) = tag {
            let at = pos2(
                rect.right() - tag.size().x,
                (rect.center().y - tag.size().y / 2.0).round(),
            );
            self.ui.painter().galley(at, tag, Color32::PLACEHOLDER);
        }
        response
    }
}

/// An on/off switch. `label` is what a screen reader calls it.
pub fn toggle(ui: &mut Ui, theme: &Theme, on: &mut bool, label: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(42.0, 24.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let (enabled, state) = (ui.is_enabled(), *on);
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, state, label));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let how_on = ui.ctx().animate_bool_with_time(response.id, state, 0.14);
    // Off must still read as a control against the group it sits in.
    let off = Theme::blend(
        theme.surface,
        theme.text,
        if theme.dark { 0.36 } else { 0.46 },
    );
    let mut track = Theme::blend(off, theme.accent, how_on);
    if response.hovered() {
        track = Theme::blend(track, theme.text, 0.1);
    }
    let radius = rect.height() / 2.0;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(12), track);
    let x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    let knob = Theme::blend(Color32::from_rgb(0xfb, 0xfc, 0xfd), theme.on_accent, how_on);
    painter.circle_filled(pos2(x, rect.center().y), radius - 3.0, knob);
    if response.has_focus() {
        focus_ring(ui, theme, rect, radius);
    }
    response
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// The one thing this row is for.
    Primary,
    Plain,
}

/// A button. Drawn here rather than by the toolkit so that hovering,
/// pressing and keyboard focus all show.
pub fn button(ui: &mut Ui, theme: &Theme, kind: Kind, text: &str) -> Response {
    let ink = match kind {
        Kind::Primary => theme.on_accent,
        Kind::Plain => theme.text,
    };
    let label = ui
        .painter()
        .layout_no_wrap(text.to_string(), body_font(), ink);
    let size = vec2((label.size().x + 28.0).max(64.0), CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let rest = match kind {
        Kind::Primary => theme.accent,
        Kind::Plain => theme.raised,
    };
    let fill = if response.is_pointer_button_down_on() {
        Theme::blend(rest, ink, 0.2)
    } else if response.hovered() {
        Theme::blend(rest, ink, 0.1)
    } else {
        rest
    };
    let radius = CornerRadius::same(theme::CONTROL_RADIUS);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fill);
    if kind == Kind::Plain {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0_f32, theme.hairline),
            StrokeKind::Inside,
        );
    }
    let at = pos2(
        (rect.center().x - label.size().x / 2.0).round(),
        (rect.center().y - label.size().y / 2.0).round(),
    );
    painter.galley(at, label, Color32::PLACEHOLDER);
    if response.has_focus() {
        focus_ring(ui, theme, rect, theme::CONTROL_RADIUS as f32);
    }
    response
}

/// A few options side by side, one of them chosen. Returns true when the
/// choice changed.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    theme: &Theme,
    value: &mut T,
    options: &[(T, &str)],
) -> bool {
    let enabled = ui.is_enabled();
    let labels: Vec<Arc<Galley>> = options
        .iter()
        .map(|(_, text)| {
            ui.painter()
                .layout_no_wrap((*text).to_string(), body_font(), theme.text)
        })
        .collect();
    let widths: Vec<f32> = labels
        .iter()
        .map(|label| (label.size().x + 28.0).max(64.0))
        .collect();
    let size = vec2(widths.iter().sum::<f32>() + 6.0, CONTROL_HEIGHT);
    // One allocation for the whole control: its parts are placed by hand,
    // so the order reads left to right whatever the layout around it.
    let (rect, outer) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(theme::CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, theme.raised);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, theme.hairline),
        StrokeKind::Inside,
    );
    let mut changed = false;
    let mut left = rect.left() + 3.0;
    for (index, ((option, text), label)) in options.iter().zip(labels).enumerate() {
        let part = Rect::from_min_size(
            pos2(left, rect.top() + 3.0),
            vec2(widths[index], rect.height() - 6.0),
        );
        left += widths[index];
        let response = ui.interact(part, outer.id.with(index), Sense::click());
        let selected = *value == *option;
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::RadioButton, enabled, selected, *text)
        });
        if response.clicked() && !selected {
            *value = *option;
            changed = true;
        }
        let inner = CornerRadius::same(theme::CONTROL_RADIUS - 2);
        if selected {
            ui.painter()
                .rect_filled(part, inner, Theme::blend(theme.raised, theme.accent, 0.3));
        } else if response.hovered() {
            ui.painter()
                .rect_filled(part, inner, Theme::blend(theme.raised, theme.text, 0.08));
        }
        let at = pos2(
            (part.center().x - label.size().x / 2.0).round(),
            (part.center().y - label.size().y / 2.0).round(),
        );
        ui.painter().galley(at, label, Color32::PLACEHOLDER);
        if response.has_focus() {
            focus_ring(ui, theme, part.shrink(3.0), 6.0);
        }
    }
    changed
}

/// One thing a dropdown offers.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub text: String,
    /// A second, smaller line. Empty for none.
    pub note: String,
    /// Off: it is shown, and cannot be chosen.
    pub enabled: bool,
    pub selected: bool,
}

impl Entry {
    pub fn new(text: impl Into<String>, note: impl Into<String>, selected: bool) -> Self {
        Self {
            text: text.into(),
            note: note.into(),
            enabled: true,
            selected,
        }
    }

    /// One that is only there to be read.
    pub fn off(text: impl Into<String>, note: impl Into<String>) -> Self {
        Self {
            enabled: false,
            ..Self::new(text, note, false)
        }
    }
}

/// How a dropdown's entry looks in one of its states.
#[derive(Debug, PartialEq)]
struct EntryLook {
    fill: Color32,
    ink: Color32,
    note: Color32,
}

fn entry_look(theme: &Theme, entry: &Entry, hovered: bool, pressed: bool) -> EntryLook {
    let mut fill = theme.raised;
    if !entry.enabled {
        return EntryLook {
            fill,
            ink: theme.quiet,
            note: theme.quiet,
        };
    }
    if entry.selected {
        fill = Theme::blend(fill, theme.accent, 0.3);
    }
    if pressed {
        fill = Theme::blend(fill, theme.text, 0.13);
    } else if hovered {
        fill = Theme::blend(fill, theme.text, 0.07);
    }
    EntryLook {
        fill,
        ink: theme.text,
        // The quiet colour is meant for the plain surface only.
        note: if fill == theme.raised {
            theme.quiet
        } else {
            theme.text
        },
    }
}

/// The entry the keyboard goes to from `from`, passing over those that
/// cannot be chosen. Stays where it is at either end.
fn entry_after(entries: &[Entry], from: usize, key: Key) -> Option<usize> {
    let can = |index: &usize| entries[*index].enabled;
    match key {
        Key::ArrowDown => (from + 1..entries.len()).find(can),
        Key::ArrowUp => (0..from).rev().find(can),
        Key::Home => (0..entries.len()).find(can),
        Key::End => (0..entries.len()).rev().find(can),
        _ => None,
    }
}

/// Text on one line, cut short where the room ends.
fn one_line(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = TextWrapping::truncate_at_width(width.max(20.0));
    ui.painter().layout_job(job)
}

/// The height of the list before it scrolls.
const LIST_HEIGHT: f32 = 320.0;
/// The least width of the list: notes are longer than what is chosen.
const LIST_WIDTH: f32 = 330.0;

/// A button that opens a list to choose one thing from. `label` is what a
/// screen reader calls it, `shown` what it says while closed. Returns the
/// index of the entry that was chosen.
///
/// The keyboard opens it with Enter or Space, goes through it with the
/// arrow keys, Home and End, chooses with Enter and leaves with Escape.
pub fn dropdown(
    ui: &mut Ui,
    theme: &Theme,
    label: &str,
    shown: &str,
    width: f32,
    entries: &[Entry],
) -> Option<usize> {
    let size = vec2(width, CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(WidgetType::ComboBox, enabled, label);
        info.current_text_value = Some(shown.to_string());
        info
    });
    let ctx = ui.ctx().clone();
    let list = Popup::default_response_id(&response);
    let was_open = Popup::is_id_open(&ctx, list);
    let open = was_open != response.clicked();
    if ui.is_rect_visible(rect) {
        let fill = if response.is_pointer_button_down_on() {
            Theme::blend(theme.raised, theme.text, 0.13)
        } else if response.hovered() || open {
            Theme::blend(theme.raised, theme.text, 0.07)
        } else {
            theme.raised
        };
        let edge = if open { theme.accent } else { theme.hairline };
        let radius = CornerRadius::same(theme::CONTROL_RADIUS);
        let text = one_line(ui, shown, body_font(), theme.text, width - 46.0);
        let painter = ui.painter();
        painter.rect_filled(rect, radius, fill);
        painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
        let at = pos2(
            rect.left() + 12.0,
            (rect.center().y - text.size().y / 2.0).round(),
        );
        painter.galley(at, text, Color32::PLACEHOLDER);
        // An arrowhead, pointing to where the list is.
        let tip = if open { -2.5 } else { 2.5 };
        let middle = pos2(rect.right() - 18.0, rect.center().y);
        let stroke = Stroke::new(1.6_f32, theme.text);
        for side in [-4.5, 4.5] {
            painter.line_segment(
                [
                    pos2(middle.x + side, middle.y - tip),
                    pos2(middle.x, middle.y + tip),
                ],
                stroke,
            );
        }
        if response.has_focus() {
            focus_ring(ui, theme, rect, theme::CONTROL_RADIUS as f32);
        }
    }

    let chosen = Popup::menu(&response)
        .align(RectAlign::BOTTOM_END)
        .gap(4.0)
        .width(width.max(LIST_WIDTH))
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(width.max(LIST_WIDTH) - 12.0);
            let picked = entry_list(ui, theme, list, entries);
            if picked.is_some() {
                ui.close();
            }
            picked
        })
        .and_then(|shown| shown.inner);
    // The keyboard goes back to where it came from.
    let left = was_open && ctx.input(|input| input.key_pressed(Key::Escape));
    if chosen.is_some() || left {
        response.request_focus();
    }
    chosen
}

/// The list of an open dropdown.
fn entry_list(ui: &mut Ui, theme: &Theme, list: egui::Id, entries: &[Entry]) -> Option<usize> {
    let ctx = ui.ctx().clone();
    // When this opening of the list was first drawn, and last.
    let now = ctx.cumulative_pass_nr();
    let first = match ctx.data(|data| data.get_temp::<(u64, u64)>(list)) {
        Some((first, last)) if last + 1 >= now => first,
        _ => now,
    };
    ctx.data_mut(|data| data.insert_temp(list, (first, now)));
    // The key that opened the list is still down while it is first drawn:
    // it must not choose as well. One pass later the keyboard moves in.
    let opening = now == first;
    let settling = now == first + 1;
    if opening {
        ctx.request_repaint();
    }
    let id = |index: usize| list.with(("entry", index));
    let start = entries
        .iter()
        .position(|entry| entry.selected && entry.enabled)
        .or_else(|| entries.iter().position(|entry| entry.enabled));
    let mut goes_to = None;
    if settling {
        goes_to = start;
    } else if let Some(at) =
        (0..entries.len()).find(|index| ctx.memory(|m| m.has_focus(id(*index))))
    {
        for key in [Key::ArrowDown, Key::ArrowUp, Key::Home, Key::End] {
            if ctx.input(|input| input.key_pressed(key)) {
                goes_to = entry_after(entries, at, key);
            }
        }
        ctx.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                id(at),
                EventFilter {
                    vertical_arrows: true,
                    horizontal_arrows: true,
                    ..EventFilter::default()
                },
            );
        });
    }
    if let Some(index) = goes_to {
        ctx.memory_mut(|memory| {
            memory.request_focus(id(index));
            // Moved here already: the toolkit's own move would come on top.
            memory.move_focus(FocusDirection::None);
        });
        ctx.request_repaint();
    }

    let mut picked = None;
    egui::ScrollArea::vertical()
        .id_salt("entries")
        .max_height(LIST_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            for (index, entry) in entries.iter().enumerate() {
                let height = if entry.note.is_empty() { 34.0 } else { 48.0 };
                let (_, rect) = ui.allocate_space(vec2(ui.available_width(), height));
                let sense = if entry.enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                };
                let response = ui.interact(rect, id(index), sense);
                response.widget_info(|| {
                    WidgetInfo::selected(
                        WidgetType::SelectableLabel,
                        entry.enabled,
                        entry.selected,
                        format!("{} {}", entry.text, entry.note).trim(),
                    )
                });
                if entry.enabled && response.clicked() && !opening {
                    picked = Some(index);
                }
                if goes_to == Some(index) {
                    response.scroll_to_me(None);
                }
                if !ui.is_rect_visible(rect) {
                    continue;
                }
                let look = entry_look(
                    theme,
                    entry,
                    response.hovered(),
                    response.is_pointer_button_down_on(),
                );
                let room = rect.width() - 24.0;
                let text = one_line(ui, &entry.text, body_font(), look.ink, room);
                let note = (!entry.note.is_empty())
                    .then(|| one_line(ui, &entry.note, small_font(), look.note, room));
                let tall = text.size().y + note.as_ref().map_or(0.0, |note| 2.0 + note.size().y);
                let top = (rect.center().y - tall / 2.0).round();
                let left = rect.left() + 12.0;
                let painter = ui.painter();
                painter.rect_filled(rect, CornerRadius::same(6), look.fill);
                let below = top + text.size().y + 2.0;
                painter.galley(pos2(left, top), text, Color32::PLACEHOLDER);
                if let Some(note) = note {
                    painter.galley(pos2(left, below), note, Color32::PLACEHOLDER);
                }
                if response.has_focus() {
                    focus_ring(ui, theme, rect.shrink(3.0), 3.0);
                }
            }
        });
    picked
}

/// How far along something is, 0 to 1.
pub fn progress(ui: &mut Ui, theme: &Theme, fraction: f32, width: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let fraction = fraction.clamp(0.0, 1.0);
    response.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::ProgressIndicator,
            true,
            format!("{:.0}%", fraction * 100.0),
        )
    });
    let radius = CornerRadius::same(3);
    let track = Theme::blend(theme.surface, theme.text, 0.14);
    ui.painter().rect_filled(rect, radius, track);
    let done = Rect::from_min_size(
        rect.min,
        vec2((rect.width() * fraction).max(6.0), rect.height()),
    );
    ui.painter().rect_filled(done, radius, theme.accent);
}

/// One line of text in a setting row's control column.
pub fn remark(ui: &mut Ui, color: Color32, text: &str) {
    ui.label(RichText::new(text).font(small_font()).color(color));
}

/// A single-line text field.
pub fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(width)
            // Quiet, so an example is not taken for something filled in.
            .hint_text(
                egui::RichText::new(hint)
                    .color(ui.visuals().widgets.noninteractive.fg_stroke.color),
            )
            .margin(egui::Margin::symmetric(10, 7)),
    )
}

/// A field for several lines.
pub fn lines(ui: &mut Ui, text: &mut String, hint: &str, rows: usize) -> Response {
    ui.add(
        egui::TextEdit::multiline(text)
            .desired_width(f32::INFINITY)
            .desired_rows(rows)
            .hint_text(
                egui::RichText::new(hint)
                    .color(ui.visuals().widgets.noninteractive.fg_stroke.color),
            )
            .margin(egui::Margin::symmetric(10, 7)),
    )
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tone {
    Info,
    Warn,
    Fail,
}

/// A message that stands apart from the settings around it.
pub fn callout(ui: &mut Ui, theme: &Theme, tone: Tone, title: &str, text: &str) {
    let color = match tone {
        Tone::Info => theme.accent,
        Tone::Warn => theme.warn,
        Tone::Fail => theme.fail,
    };
    egui::Frame::new()
        .fill(Theme::blend(theme.surface, color, 0.08))
        .stroke(Stroke::new(
            1.0_f32,
            Theme::blend(theme.hairline, color, 0.45),
        ))
        .corner_radius(CornerRadius::same(theme::GROUP_RADIUS))
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 3.0;
            if !title.is_empty() {
                ui.label(
                    RichText::new(title)
                        .font(FontId::new(14.0, theme::bold()))
                        .color(color),
                );
            }
            if !text.is_empty() {
                ui.label(RichText::new(text).font(body_font()).color(theme.text));
            }
        });
}

/// The window's close button: a drawn cross.
pub fn close(ui: &mut Ui, theme: &Theme) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Close"));
    let hot = response.hovered() || response.has_focus();
    if hot {
        ui.painter().circle_filled(
            rect.center(),
            15.0,
            Theme::blend(theme.rail, theme.text, 0.12),
        );
    }
    let stroke = Stroke::new(1.6_f32, if hot { theme.text } else { theme.quiet });
    let centre: Pos2 = rect.center();
    let arm = 4.5;
    ui.painter().line_segment(
        [
            pos2(centre.x - arm, centre.y - arm),
            pos2(centre.x + arm, centre.y + arm),
        ],
        stroke,
    );
    ui.painter().line_segment(
        [
            pos2(centre.x + arm, centre.y - arm),
            pos2(centre.x - arm, centre.y + arm),
        ],
        stroke,
    );
    if response.has_focus() {
        focus_ring(ui, theme, rect.shrink(2.0), 13.0);
    }
    response
}

/// The button that shrinks a window to its dot: a drawn dash.
pub fn shrink(ui: &mut Ui, theme: &Theme) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Shrink"));
    let hot = response.hovered() || response.has_focus();
    if hot {
        ui.painter().circle_filled(
            rect.center(),
            15.0,
            Theme::blend(theme.rail, theme.text, 0.12),
        );
    }
    let stroke = Stroke::new(1.6_f32, if hot { theme.text } else { theme.quiet });
    let centre: Pos2 = rect.center();
    ui.painter().line_segment(
        [
            pos2(centre.x - 5.0, centre.y + 4.0),
            pos2(centre.x + 5.0, centre.y + 4.0),
        ],
        stroke,
    );
    if response.has_focus() {
        focus_ring(ui, theme, rect.shrink(2.0), 13.0);
    }
    response
}

/// An entry of the navigation rail.
pub fn rail_item(ui: &mut Ui, theme: &Theme, selected: bool, text: &str) -> Response {
    let size = vec2(ui.available_width(), 38.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, text));
    let radius = CornerRadius::same(theme::CONTROL_RADIUS);
    if selected {
        ui.painter()
            .rect_filled(rect, radius, Theme::blend(theme.rail, theme.text, 0.1));
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, radius, Theme::blend(theme.rail, theme.text, 0.05));
    }
    let font = if selected {
        FontId::new(14.0, theme::bold())
    } else {
        body_font()
    };
    let color = if selected { theme.text } else { theme.quiet };
    let label = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let at = pos2(
        rect.left() + 14.0,
        (rect.center().y - label.size().y / 2.0).round(),
    );
    ui.painter().galley(at, label, Color32::PLACEHOLDER);
    if response.has_focus() {
        focus_ring(ui, theme, rect.shrink(3.0), theme::CONTROL_RADIUS as f32);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropdown_is_readable_in_every_state_and_both_themes() {
        let mut entries = vec![Entry::off("a", "b")];
        entries.extend([true, false].map(|selected| Entry::new("a", "b", selected)));
        for theme in [Theme::dark(), Theme::light()] {
            for entry in &entries {
                for (hovered, pressed) in [(false, false), (true, false), (true, true)] {
                    let look = entry_look(&theme, entry, hovered, pressed);
                    for ink in [look.ink, look.note] {
                        let apart = theme::contrast(ink, look.fill);
                        assert!(apart >= 4.5, "{apart} {entry:?} {look:?}");
                    }
                }
            }
            // The button itself, with its list open and pressed.
            for amount in [0.07, 0.13] {
                let fill = Theme::blend(theme.raised, theme.text, amount);
                assert!(theme::contrast(theme.text, fill) >= 4.5);
            }
        }
    }

    #[test]
    fn what_can_be_chosen_looks_it() {
        let theme = Theme::dark();
        let plain = Entry::new("a", "", false);
        let rest = entry_look(&theme, &plain, false, false);
        assert_ne!(rest, entry_look(&theme, &plain, true, false));
        assert_ne!(
            entry_look(&theme, &plain, true, false),
            entry_look(&theme, &plain, true, true)
        );
        let off = Entry::off("a", "");
        assert_eq!(
            entry_look(&theme, &off, false, false),
            entry_look(&theme, &off, true, true)
        );
        assert_ne!(rest, entry_look(&theme, &off, false, false));
    }

    #[test]
    fn the_keyboard_passes_over_what_cannot_be_chosen() {
        let on = || Entry::new("", "", false);
        let off = || Entry::off("", "");
        let entries = [off(), on(), off(), on(), off()];
        assert_eq!(entry_after(&entries, 1, Key::ArrowDown), Some(3));
        assert_eq!(entry_after(&entries, 3, Key::ArrowDown), None);
        assert_eq!(entry_after(&entries, 3, Key::ArrowUp), Some(1));
        assert_eq!(entry_after(&entries, 1, Key::ArrowUp), None);
        assert_eq!(entry_after(&entries, 3, Key::Home), Some(1));
        assert_eq!(entry_after(&entries, 1, Key::End), Some(3));
        assert_eq!(entry_after(&[], 0, Key::End), None);
    }
}
