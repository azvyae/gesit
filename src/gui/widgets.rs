//! The controls the settings pages are built from. Each one is drawn here so
//! that every state it can be in (resting, hovered, pressed, focused, off)
//! looks like it belongs to Gesit, and moves the little it moves here: a
//! switch's knob slides, a chosen segment slides under its label, a press
//! answers at once, a row opens by its height. Nothing takes longer than
//! [`theme::QUICK`], nothing bounces, and nothing asks for a frame once it
//! has arrived.

use std::sync::Arc;

use eframe::egui::{
    self, Align, Color32, CornerRadius, EventFilter, FocusDirection, FontFamily, FontId, Galley,
    Id, Key, Layout, Mesh, Painter, Popup, PopupCloseBehavior, Pos2, Rect, Response, RichText,
    Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, WidgetType,
    emath::{RectAlign, easing},
    pos2,
    text::{LayoutJob, TextFormat, TextWrapping},
    vec2,
};

use super::theme::{self, Theme};

/// The room a row keeps at its right edge for its control. Every control of
/// a page ends on the same edge.
const CONTROL_COLUMN: f32 = 264.0;
/// No row is lower than this, so rows of one line and of three line up.
const ROW_MIN: f32 = 56.0;
/// The same for rows that state a fact.
const FACT_MIN: f32 = 48.0;
/// Above and below the words of a row.
const ROW_PAD: f32 = 12.0;
/// The height of buttons and other one-line controls.
pub const CONTROL_HEIGHT: f32 = 32.0;

fn body_font() -> FontId {
    FontId::new(theme::BODY, FontFamily::Proportional)
}

fn small_font() -> FontId {
    FontId::new(theme::NOTE, FontFamily::Proportional)
}

/// How far an animation of `seconds` is, eased out: quick at first, then
/// settling. The toolkit asks for frames only while it is under way.
fn eased(ui: &Ui, id: Id, on: bool, seconds: f32) -> f32 {
    ui.ctx()
        .animate_bool_with_time_and_easing(id, on, seconds, easing::cubic_out)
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

/// The outline of a rounded rectangle, clockwise from its top left corner.
fn rounded(rect: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let corners = [
        (pos2(rect.left() + radius, rect.top() + radius), 180.0_f32),
        (pos2(rect.right() - radius, rect.top() + radius), 270.0),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 90.0),
    ];
    const SEGMENTS: usize = 8;
    let mut points = Vec::with_capacity(4 * (SEGMENTS + 1));
    for (centre, start) in corners {
        for step in 0..=SEGMENTS {
            let angle = (start + 90.0 * step as f32 / SEGMENTS as f32).to_radians();
            points.push(centre + radius * vec2(angle.cos(), angle.sin()));
        }
    }
    points
}

/// Fills a rounded rectangle with the accent's gradient, mint on the left
/// to azure on the right. `strength` fades it in, 0 to 1; `press` darkens
/// it, 0 to 1.
pub fn gradient(
    painter: &Painter,
    theme: &Theme,
    rect: Rect,
    radius: f32,
    strength: f32,
    press: f32,
) {
    if strength <= 0.0 || rect.width() <= 0.0 {
        return;
    }
    let colour = |at: Pos2| {
        let along = (at.x - rect.left()) / rect.width().max(1.0);
        let fill = Theme::pressed_accent(theme.gradient(along), press);
        fill.gamma_multiply(strength.clamp(0.0, 1.0))
    };
    let mut mesh = Mesh::default();
    let centre = rect.center();
    mesh.colored_vertex(centre, colour(centre));
    let outline = rounded(rect, radius);
    for point in &outline {
        mesh.colored_vertex(*point, colour(*point));
    }
    let count = outline.len() as u32;
    for index in 0..count {
        mesh.add_triangle(0, 1 + index, 1 + (index + 1) % count);
    }
    painter.add(Shape::mesh(mesh));
}

/// A title with an optional note under it, laid out to a width.
struct Lines {
    title: Arc<Galley>,
    note: Option<Arc<Galley>>,
}

impl Lines {
    const GAP: f32 = 4.0;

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
            .font(FontId::new(theme::TITLE, theme::bold()))
            .color(theme.text),
    );
    ui.add_space(6.0);
    ui.label(RichText::new(lead).font(body_font()).color(theme.quiet));
    ui.add_space(2.0 * theme::STEP);
}

/// The name of a group of settings: a chapter of its page, with air above.
pub fn section(ui: &mut Ui, theme: &Theme, title: &str) {
    ui.add_space(5.0 * theme::STEP);
    ui.label(
        RichText::new(title)
            .font(FontId::new(theme::SECTION, theme::bold()))
            .color(theme.text),
    );
    ui.add_space(theme::STEP / 2.0);
}

/// A run of rows, divided by hairlines. No box around it: space and the
/// section's title group it.
pub struct Group<'a> {
    ui: &'a mut Ui,
    theme: &'a Theme,
    /// What came last: nothing, a row, or one of several options.
    last: Last,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Last {
    Nothing,
    Row,
    Choice,
}

pub fn group(ui: &mut Ui, theme: &Theme, body: impl FnOnce(&mut Group<'_>)) {
    ui.scope(|ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut group = Group {
            ui,
            theme,
            last: Last::Nothing,
        };
        body(&mut group);
    });
}

impl Group<'_> {
    /// A hairline between two rows. Options of one choice go without: the
    /// chosen one has a fill of its own.
    fn divider(&mut self, now: Last) {
        let between_options = now == Last::Choice && self.last == Last::Choice;
        if self.last != Last::Nothing && !between_options {
            let size = vec2(self.ui.available_width(), 1.0);
            let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
            self.ui
                .painter()
                .rect_filled(rect, 0.0, self.theme.hairline);
        } else if between_options {
            self.ui.add_space(2.0);
        }
        self.last = now;
    }

    /// The `Ui` the rows are added to, for what is not a row.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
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
        self.divider(Last::Row);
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
        let height = (lines.height() + 2.0 * ROW_PAD).max(lowest).round();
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
        child.spacing_mut().item_spacing = vec2(theme::STEP, 0.0);
        control(&mut child);
    }

    /// A row about a command to copy: its name, a line about it, and the
    /// command itself in the code face, on a tint of its own.
    pub fn command(&mut self, title: &str, about: &str, code: &str, control: impl FnOnce(&mut Ui)) {
        self.divider(Last::Row);
        let theme = self.theme;
        let width = self.ui.available_width();
        let room = width - CONTROL_COLUMN;
        let lines = Lines::new(self.ui, title, theme.text, about, theme.quiet, room);
        // The command may reach under the control: buttons sit in the
        // middle of the row's height, beside the words above it.
        let code = self.ui.painter().layout(
            code.to_string(),
            FontId::new(12.5, FontFamily::Monospace),
            theme.text,
            (width - 120.0).max(120.0) - 20.0,
        );
        const GAP: f32 = 8.0;
        let block = vec2(code.size().x + 20.0, code.size().y + 12.0);
        let height = (2.0 * ROW_PAD + lines.height() + GAP + block.y).round();
        let (rect, _) = self
            .ui
            .allocate_exact_size(vec2(width, height), Sense::hover());
        let words = Rect::from_min_size(rect.min + vec2(0.0, ROW_PAD), vec2(room, lines.height()));
        lines.paint(self.ui, words.left(), words.center().y);
        let tint = Rect::from_min_size(pos2(rect.left(), words.bottom() + GAP), block);
        let painter = self.ui.painter();
        painter.rect_filled(tint, CornerRadius::same(6), theme.surface);
        painter.galley(tint.min + vec2(10.0, 6.0), code, Color32::PLACEHOLDER);
        let mut child = self.ui.new_child(
            UiBuilder::new()
                .id_salt(title)
                .max_rect(rect)
                .layout(Layout::right_to_left(Align::Center)),
        );
        child.spacing_mut().item_spacing = vec2(theme::STEP, 0.0);
        control(&mut child);
    }

    /// One of several things to choose between. `tag` is a word shown at
    /// the right edge, after a dot of the given colour.
    pub fn choice(
        &mut self,
        selected: bool,
        enabled: bool,
        title: &str,
        note: &str,
        tag: Option<(&str, Color32)>,
    ) -> Response {
        self.divider(Last::Choice);
        let theme = self.theme;
        let width = self.ui.available_width();
        let tag = tag.map(|(text, color)| {
            let label =
                self.ui
                    .painter()
                    .layout_no_wrap(text.to_string(), small_font(), theme.quiet);
            (label, color)
        });
        let tag_width = tag.as_ref().map_or(0.0, |(tag, _)| tag.size().x + 32.0);
        let faded = Theme::blend(theme.quiet, theme.ground, 0.45);
        let (title_color, note_color) = if enabled {
            (theme.text, theme.quiet)
        } else {
            (faded, faded)
        };
        const LEAD: f32 = 36.0;
        let lines = Lines::new(
            self.ui,
            title,
            title_color,
            note,
            note_color,
            width - LEAD - tag_width - 16.0,
        );
        let height = (lines.height() + 2.0 * ROW_PAD + 4.0).max(ROW_MIN).round();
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
        // The fill reaches past the words, so that they stay on the edge
        // every other row has.
        let wash = rect.expand2(vec2(12.0, 0.0));
        let how_chosen = eased(self.ui, response.id.with("chosen"), selected, theme::QUICK);
        let pressed = response.is_pointer_button_down_on();
        let mut fill = Theme::blend(theme.ground, theme.chosen(), how_chosen);
        if enabled && pressed {
            fill = theme.press(fill);
        } else if enabled && response.hovered() {
            fill = theme.hover(fill);
        }
        let radius = CornerRadius::same(10);
        if fill != theme.ground {
            self.ui.painter().rect_filled(wash, radius, fill);
        }
        if response.has_focus() {
            focus_ring(self.ui, theme, wash.shrink(3.0), 8.0);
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
        if how_chosen > 0.0 {
            painter.circle_filled(dot, 4.5 * how_chosen, theme.accent);
        }
        lines.paint(self.ui, rect.left() + LEAD, rect.center().y);
        if let Some((tag, color)) = tag {
            let at = pos2(
                rect.right() - tag.size().x,
                (rect.center().y - tag.size().y / 2.0).round(),
            );
            painter.circle_filled(pos2(at.x - 10.0, rect.center().y), 3.0, color);
            painter.galley(at, tag, Color32::PLACEHOLDER);
        }
        response
    }
}

/// An on/off switch. `label` is what a screen reader calls it.
pub fn toggle(ui: &mut Ui, theme: &Theme, on: &mut bool, label: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let (enabled, state) = (ui.is_enabled(), *on);
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, state, label));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let how_on = eased(ui, response.id, state, theme::QUICK);
    // Off must still read as a control against the page it sits on.
    let mut off = Theme::blend(
        theme.ground,
        theme.text,
        if theme.dark { 0.3 } else { 0.34 },
    );
    if response.hovered() {
        off = Theme::blend(off, theme.text, 0.1);
    }
    let radius = rect.height() / 2.0;
    let painter = ui.painter();
    if how_on < 1.0 {
        painter.rect_filled(
            rect,
            CornerRadius::same(11),
            off.gamma_multiply(1.0 - how_on),
        );
    }
    let hover = if response.hovered() { 0.5 } else { 0.0 };
    gradient(painter, theme, rect, radius, how_on, hover);
    // A press stretches the knob toward where it goes.
    let stretch = if response.is_pointer_button_down_on() {
        4.0
    } else {
        0.0
    };
    let knob_radius = radius - 3.0;
    let x = egui::lerp(
        (rect.left() + radius)..=(rect.right() - radius - stretch),
        how_on,
    );
    let knob = Rect::from_min_max(
        pos2(x - knob_radius, rect.center().y - knob_radius),
        pos2(x + knob_radius + stretch, rect.center().y + knob_radius),
    );
    painter.rect_filled(
        knob.translate(vec2(0.0, 1.0)),
        CornerRadius::same(knob_radius as u8),
        Color32::from_black_alpha(40),
    );
    painter.rect_filled(
        knob,
        CornerRadius::same(knob_radius as u8),
        Color32::from_rgb(0xfb, 0xfc, 0xfd),
    );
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
    let font = match kind {
        Kind::Primary => FontId::new(theme::BODY, theme::bold()),
        Kind::Plain => body_font(),
    };
    let label = ui.painter().layout_no_wrap(text.to_string(), font, ink);
    let size = vec2((label.size().x + 32.0).max(72.0), CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let pressed = response.is_pointer_button_down_on();
    // A press answers at once: the button sinks by a pixel on each side.
    let shape = if pressed { rect.shrink(1.0) } else { rect };
    let radius = theme::CONTROL_RADIUS as f32;
    let painter = ui.painter();
    match kind {
        Kind::Primary => {
            let press = if pressed {
                1.0
            } else if response.hovered() {
                0.5
            } else {
                0.0
            };
            gradient(painter, theme, shape, radius, 1.0, press);
        }
        Kind::Plain => {
            let fill = if pressed {
                theme.press(theme.raised)
            } else if response.hovered() {
                theme.hover(theme.raised)
            } else {
                theme.raised
            };
            let corner = CornerRadius::same(theme::CONTROL_RADIUS);
            painter.rect_filled(shape, corner, fill);
            painter.rect_stroke(
                shape,
                corner,
                Stroke::new(1.0_f32, theme.hairline),
                StrokeKind::Inside,
            );
        }
    }
    let at = pos2(
        (rect.center().x - label.size().x / 2.0).round(),
        (rect.center().y - label.size().y / 2.0).round(),
    );
    painter.galley(at, label, Color32::PLACEHOLDER);
    if response.has_focus() {
        focus_ring(ui, theme, rect, radius);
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
    let labels: Vec<(Arc<Galley>, Arc<Galley>)> = options
        .iter()
        .map(|(_, text)| {
            let painter = ui.painter();
            (
                painter.layout_no_wrap((*text).to_string(), body_font(), theme.quiet),
                painter.layout_no_wrap((*text).to_string(), body_font(), theme.text),
            )
        })
        .collect();
    let widths: Vec<f32> = labels
        .iter()
        .map(|(label, _)| (label.size().x + 28.0).max(64.0))
        .collect();
    let size = vec2(widths.iter().sum::<f32>() + 6.0, CONTROL_HEIGHT);
    // One allocation for the whole control: its parts are placed by hand,
    // so the order reads left to right whatever the layout around it.
    let (rect, outer) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(theme::CONTROL_RADIUS);
    ui.painter().rect_filled(rect, radius, theme.surface);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(1.0_f32, theme.hairline),
        StrokeKind::Inside,
    );
    let mut parts = Vec::with_capacity(options.len());
    let mut left = rect.left() + 3.0;
    for width in &widths {
        parts.push(Rect::from_min_size(
            pos2(left, rect.top() + 3.0),
            vec2(*width, rect.height() - 6.0),
        ));
        left += width;
    }
    let chosen = options
        .iter()
        .position(|(option, _)| *option == *value)
        .unwrap_or(0);
    // The chosen one's pill slides to where the choice is.
    let ctx = ui.ctx().clone();
    let from =
        ctx.animate_value_with_time(outer.id.with("left"), parts[chosen].left(), theme::QUICK);
    let wide =
        ctx.animate_value_with_time(outer.id.with("width"), parts[chosen].width(), theme::QUICK);
    let pill = Rect::from_min_size(
        pos2(from, parts[chosen].top()),
        vec2(wide, parts[chosen].height()),
    );
    let tint = if theme.dark { 0.2 } else { 0.12 };
    let inner = CornerRadius::same(theme::CONTROL_RADIUS - 2);
    ui.painter()
        .rect_filled(pill, inner, Theme::blend(theme.raised, theme.accent, tint));
    ui.painter().rect_stroke(
        pill,
        inner,
        Stroke::new(1.0_f32, Theme::blend(theme.hairline, theme.accent, 0.45)),
        StrokeKind::Inside,
    );
    let mut changed = false;
    for (index, (((option, text), (quiet, strong)), part)) in
        options.iter().zip(labels).zip(&parts).enumerate()
    {
        let response = ui.interact(*part, outer.id.with(index), Sense::click());
        let selected = *value == *option;
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::RadioButton, enabled, selected, *text)
        });
        if response.clicked() && !selected {
            *value = *option;
            changed = true;
        }
        if !selected && (response.hovered() || response.is_pointer_button_down_on()) {
            let fill = if response.is_pointer_button_down_on() {
                theme.press(theme.surface)
            } else {
                theme.hover(theme.surface)
            };
            ui.painter().rect_filled(*part, inner, fill);
        }
        let label = if selected || response.hovered() {
            strong
        } else {
            quiet
        };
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
            theme.press(theme.raised)
        } else if response.hovered() || open {
            theme.hover(theme.raised)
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
        // A chevron, pointing to where the list is; it turns as it opens.
        let turn = eased(ui, response.id.with("open"), open, theme::QUICK);
        let tip = egui::lerp(2.5..=-2.5, turn);
        let middle = pos2(rect.right() - 18.0, rect.center().y);
        let stroke = Stroke::new(1.6_f32, theme.quiet);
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
        .scroll_source(super::window::SCROLL)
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
    let track = Theme::blend(theme.ground, theme.text, 0.14);
    ui.painter().rect_filled(rect, radius, track);
    let done = Rect::from_min_size(
        rect.min,
        vec2((rect.width() * fraction).max(6.0), rect.height()),
    );
    gradient(ui.painter(), theme, done, 3.0, 1.0, 0.0);
}

/// One line of text in a setting row's control column.
pub fn remark(ui: &mut Ui, color: Color32, text: &str) {
    ui.label(RichText::new(text).font(small_font()).color(color));
}

/// The same on one line, cut short rather than run under what stands
/// beside it.
pub fn remark_line(ui: &mut Ui, color: Color32, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).font(small_font()).color(color)).truncate());
}

/// A short state in a row's control column, in small quiet words after a
/// dot of its colour: "In use", "Ready".
pub fn tag(ui: &mut Ui, theme: &Theme, dot: Color32, text: &str) {
    let label = ui
        .painter()
        .layout_no_wrap(text.to_string(), small_font(), theme.quiet);
    let size = vec2(label.size().x + 14.0, CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    let middle = rect.center().y;
    ui.painter()
        .circle_filled(pos2(rect.left() + 3.0, middle), 3.0, dot);
    let at = pos2(rect.left() + 14.0, (middle - label.size().y / 2.0).round());
    ui.painter().galley(at, label, Color32::PLACEHOLDER);
}

/// A state in a row's control column: a dot and its word.
pub fn status(ui: &mut Ui, theme: &Theme, dot: Color32, text: &str) {
    let label = ui
        .painter()
        .layout_no_wrap(text.to_string(), body_font(), theme.text);
    let size = vec2(label.size().x + 16.0, CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, text));
    let middle = rect.center().y;
    ui.painter()
        .circle_filled(pos2(rect.left() + 4.0, middle), 4.0, dot);
    let at = pos2(rect.left() + 16.0, (middle - label.size().y / 2.0).round());
    ui.painter().galley(at, label, Color32::PLACEHOLDER);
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

/// A message that stands apart from the settings around it: a tint of its
/// tone, and no border.
pub fn callout(ui: &mut Ui, theme: &Theme, tone: Tone, title: &str, text: &str) {
    let color = match tone {
        Tone::Info => theme.accent,
        Tone::Warn => theme.warn,
        Tone::Fail => theme.fail,
    };
    egui::Frame::new()
        .fill(Theme::blend(theme.ground, color, 0.08))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            if !title.is_empty() {
                ui.label(
                    RichText::new(title)
                        .font(FontId::new(theme::BODY, theme::bold()))
                        .color(color),
                );
            }
            if !text.is_empty() {
                ui.label(RichText::new(text).font(body_font()).color(theme.text));
            }
        });
}

/// A round button with a drawn mark, for the corners of the windows.
fn corner_button(
    ui: &mut Ui,
    theme: &Theme,
    name: &str,
    mark: impl FnOnce(&Painter, Pos2, Stroke),
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    let hot = response.hovered() || response.has_focus();
    let under = ui.visuals().panel_fill;
    if response.is_pointer_button_down_on() {
        ui.painter()
            .circle_filled(rect.center(), 15.0, theme.press(under));
    } else if hot {
        ui.painter()
            .circle_filled(rect.center(), 15.0, theme.hover(under));
    }
    let stroke = Stroke::new(1.6_f32, if hot { theme.text } else { theme.quiet });
    mark(ui.painter(), rect.center(), stroke);
    if response.has_focus() {
        focus_ring(ui, theme, rect.shrink(2.0), 13.0);
    }
    response
}

/// The window's close button: a drawn cross.
pub fn close(ui: &mut Ui, theme: &Theme) -> Response {
    corner_button(ui, theme, "Close", |painter, centre, stroke| {
        let arm = 4.5;
        for side in [-1.0, 1.0] {
            painter.line_segment(
                [
                    pos2(centre.x - arm, centre.y - arm * side),
                    pos2(centre.x + arm, centre.y + arm * side),
                ],
                stroke,
            );
        }
    })
}

/// The button that shrinks a window to its dot: a drawn dash.
pub fn shrink(ui: &mut Ui, theme: &Theme) -> Response {
    corner_button(ui, theme, "Shrink", |painter, centre, stroke| {
        painter.line_segment(
            [
                pos2(centre.x - 5.0, centre.y + 4.0),
                pos2(centre.x + 5.0, centre.y + 4.0),
            ],
            stroke,
        );
    })
}

/// The name of a group in the sidebar.
pub fn rail_group(ui: &mut Ui, theme: &Theme, text: &str) {
    ui.add_space(10.0);
    let mut job = LayoutJob::default();
    job.append(
        text,
        0.0,
        TextFormat {
            font_id: FontId::new(12.0, theme::bold()),
            color: theme.quiet,
            extra_letter_spacing: 0.4,
            ..TextFormat::default()
        },
    );
    let galley = ui.painter().layout_job(job);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let at = pos2(rect.left() + 16.0, rect.bottom() - galley.size().y - 6.0);
    ui.painter().galley(at, galley, Color32::PLACEHOLDER);
}

/// An entry of the sidebar: the page that is shown has the accent's bar at
/// its edge and stands in bold.
pub fn rail_item(ui: &mut Ui, theme: &Theme, selected: bool, text: &str) -> Response {
    let size = vec2(ui.available_width(), 36.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, text));
    let radius = CornerRadius::same(theme::CONTROL_RADIUS);
    let how = eased(ui, response.id, selected, theme::QUICK);
    let mut fill = Theme::blend(
        theme.rail,
        Theme::blend(theme.rail, theme.accent, 0.08),
        how,
    );
    if response.is_pointer_button_down_on() {
        fill = theme.press(fill);
    } else if response.hovered() {
        fill = theme.hover(fill);
    }
    if fill != theme.rail {
        ui.painter().rect_filled(rect, radius, fill);
    }
    if how > 0.0 {
        // The bar grows from the middle as the page is chosen.
        let tall = 16.0 * how;
        let bar = Rect::from_center_size(pos2(rect.left() + 1.5, rect.center().y), vec2(3.0, tall));
        let mut mesh = Mesh::default();
        for (corner, at) in [
            (bar.left_top(), 0.0),
            (bar.right_top(), 0.0),
            (bar.right_bottom(), 1.0),
            (bar.left_bottom(), 1.0),
        ] {
            mesh.colored_vertex(corner, theme.gradient(at));
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(Shape::mesh(mesh));
    }
    let font = if selected {
        FontId::new(theme::BODY, theme::bold())
    } else {
        body_font()
    };
    let color = if selected || response.hovered() {
        theme.text
    } else {
        theme.quiet
    };
    let label = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let at = pos2(
        rect.left() + 16.0,
        (rect.center().y - label.size().y / 2.0).round(),
    );
    ui.painter().galley(at, label, Color32::PLACEHOLDER);
    if response.has_focus() {
        focus_ring(ui, theme, rect.shrink(3.0), theme::CONTROL_RADIUS as f32);
    }
    response
}

/// Content that opens by its height and closes the same way. The height it
/// had last is kept, so the first opening grows to it.
pub fn reveal(ui: &mut Ui, id: Id, open: bool, body: impl FnOnce(&mut Ui)) {
    let how = eased(ui, id, open, 0.16);
    if how <= 0.0 {
        return;
    }
    let ctx = ui.ctx().clone();
    let full = ctx.data(|data| data.get_temp::<f32>(id)).unwrap_or(0.0);
    let width = ui.available_width();
    let shown = full * how;
    let top = ui.cursor().min;
    let room = Rect::from_min_size(top, vec2(width, if how < 1.0 { shown } else { 10_000.0 }));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(Rect::from_min_size(top, vec2(width, 10_000.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(room.intersect(ui.clip_rect()));
    child.multiply_opacity(how);
    body(&mut child);
    let height = child.min_rect().height();
    if (height - full).abs() > 0.5 {
        ctx.data_mut(|data| data.insert_temp(id, height));
        if how < 1.0 {
            ctx.request_repaint();
        }
    }
    let used = if how < 1.0 { height * how } else { height };
    ui.allocate_exact_size(vec2(width, used), Sense::hover());
}

/// A link to another page that states what is in use there: its name above,
/// what it is set to below, with a dot of state where there is one.
pub fn summary(
    ui: &mut Ui,
    theme: &Theme,
    name: &str,
    value: &str,
    dot: Option<Color32>,
    width: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 64.0), Sense::click());
    response
        .widget_info(|| WidgetInfo::labeled(WidgetType::Link, true, format!("{name}: {value}")));
    let fill = if response.is_pointer_button_down_on() {
        theme.press(theme.ground)
    } else if response.hovered() {
        theme.hover(theme.ground)
    } else {
        theme.ground
    };
    let radius = CornerRadius::same(theme::CONTROL_RADIUS);
    if fill != theme.ground {
        ui.painter().rect_filled(rect, radius, fill);
    }
    let inside = rect.shrink2(vec2(12.0, 12.0));
    let label = one_line(ui, name, small_font(), theme.quiet, inside.width());
    let lead = if dot.is_some() { 14.0 } else { 0.0 };
    let shown = one_line(ui, value, body_font(), theme.text, inside.width() - lead);
    let painter = ui.painter();
    painter.galley(inside.left_top(), label, Color32::PLACEHOLDER);
    let below = pos2(inside.left(), inside.bottom() - shown.size().y);
    if let Some(dot) = dot {
        painter.circle_filled(
            pos2(below.x + 4.0, below.y + shown.size().y / 2.0),
            4.0,
            dot,
        );
    }
    painter.galley(below + vec2(lead, 0.0), shown, Color32::PLACEHOLDER);
    if response.hovered() || response.has_focus() {
        // A link says so: its value is underlined.
        let y = inside.bottom() + 2.0;
        painter.line_segment(
            [
                pos2(below.x + lead, y),
                pos2(inside.right().min(below.x + lead + 40.0), y),
            ],
            Stroke::new(1.0_f32, theme.quiet),
        );
    }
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
            for fill in [theme.hover(theme.raised), theme.press(theme.raised)] {
                assert!(theme::contrast(theme.text, fill) >= 4.5);
            }
        }
    }

    #[test]
    fn segments_and_buttons_are_readable_in_every_state() {
        for theme in [Theme::dark(), Theme::light()] {
            let tint = if theme.dark { 0.2 } else { 0.12 };
            let pill = Theme::blend(theme.raised, theme.accent, tint);
            assert!(theme::contrast(theme.text, pill) >= 4.5, "{theme:?}");
            for fill in [
                theme.surface,
                theme.hover(theme.surface),
                theme.press(theme.surface),
            ] {
                assert!(theme::contrast(theme.quiet, fill) >= 4.5, "{theme:?}");
                assert!(theme::contrast(theme.text, fill) >= 4.5, "{theme:?}");
            }
            for fill in [
                theme.raised,
                theme.hover(theme.raised),
                theme.press(theme.raised),
            ] {
                assert!(theme::contrast(theme.text, fill) >= 4.5, "{theme:?}");
            }
        }
    }

    #[test]
    fn a_rounded_shape_closes_on_itself() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 20.0));
        let outline = rounded(rect, 10.0);
        assert_eq!(outline.len(), 36);
        for point in &outline {
            assert!(rect.expand(0.01).contains(*point), "{point:?}");
        }
        // A radius larger than the shape allows is cut to it.
        assert!(
            rounded(rect, 50.0)
                .iter()
                .all(|p| rect.expand(0.01).contains(*p))
        );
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
