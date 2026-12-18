//! How the settings window looks: Gesit's ink, the mint to azure gradient as
//! its one accent, its own typeface, and the type scale and spacing every
//! page shares.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
    Vec2,
};

use crate::overlay::{BOLD, MEDIUM};

/// The window's corner radius, and that of the groups inside it.
pub const WINDOW_RADIUS: u8 = 14;
pub const GROUP_RADIUS: u8 = 12;
pub const CONTROL_RADIUS: u8 = 8;

/// The type scale: a page's title, a section's, a row's label, a note.
pub const TITLE: f32 = 26.0;
pub const SECTION: f32 = 16.0;
pub const BODY: f32 = 14.0;
pub const NOTE: f32 = 12.5;
/// The sentence on the Home page.
pub const STATUS: f32 = 24.0;

/// The spacing rhythm, in steps of 8.
pub const STEP: f32 = 8.0;

/// How long a control takes to answer, and a page to come in, in seconds.
pub const QUICK: f32 = 0.14;
pub const PAGE: f32 = 0.12;

/// The name of the heavy cut of the typeface.
pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub dark: bool,
    /// The window itself.
    pub ground: Color32,
    /// The navigation rail and the title strip.
    pub rail: Color32,
    /// Groups of settings.
    pub surface: Color32,
    /// Fields and menus, one step above a group.
    pub raised: Color32,
    pub hairline: Color32,
    pub text: Color32,
    /// Descriptions and secondary text.
    pub quiet: Color32,
    /// Where the gradient begins: mint. Also the accent's flat colour.
    pub accent: Color32,
    /// Where it ends: azure.
    pub accent_end: Color32,
    /// Text on the accent colour, at either end of the gradient.
    pub on_accent: Color32,
    pub warn: Color32,
    pub fail: Color32,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            dark: true,
            ground: Color32::from_rgb(0x0e, 0x12, 0x18),
            rail: Color32::from_rgb(0x0a, 0x0d, 0x12),
            surface: Color32::from_rgb(0x14, 0x1a, 0x22),
            raised: Color32::from_rgb(0x1c, 0x23, 0x2e),
            hairline: Color32::from_rgb(0x22, 0x2a, 0x36),
            text: Color32::from_rgb(0xee, 0xf2, 0xf5),
            quiet: Color32::from_rgb(0x9b, 0xa6, 0xb4),
            accent: Color32::from_rgb(0x3d, 0xdc, 0x97),
            accent_end: Color32::from_rgb(0x62, 0xa6, 0xff),
            on_accent: Color32::from_rgb(0x06, 0x1f, 0x15),
            warn: Color32::from_rgb(0xff, 0xb6, 0x48),
            fail: Color32::from_rgb(0xff, 0x7b, 0x7b),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            ground: Color32::from_rgb(0xfb, 0xfc, 0xfd),
            rail: Color32::from_rgb(0xf0, 0xf3, 0xf6),
            surface: Color32::from_rgb(0xf2, 0xf5, 0xf8),
            raised: Color32::from_rgb(0xff, 0xff, 0xff),
            hairline: Color32::from_rgb(0xdf, 0xe4, 0xea),
            text: Color32::from_rgb(0x13, 0x19, 0x22),
            quiet: Color32::from_rgb(0x52, 0x5e, 0x6d),
            accent: Color32::from_rgb(0x08, 0x76, 0x4b),
            accent_end: Color32::from_rgb(0x1f, 0x5f, 0xd1),
            on_accent: Color32::from_rgb(0xff, 0xff, 0xff),
            warn: Color32::from_rgb(0x87, 0x4f, 0x00),
            fail: Color32::from_rgb(0xb4, 0x24, 0x24),
        }
    }

    /// Light or dark, as the desktop is set. A desktop that cannot say gets
    /// the dark one, which is Gesit's own.
    pub fn system() -> Self {
        Self::for_light(crate::os::prefers_light())
    }

    pub fn for_light(light: Option<bool>) -> Self {
        match light {
            Some(true) => Self::light(),
            _ => Self::dark(),
        }
    }

    /// The accent at a point of the gradient, 0 mint to 1 azure.
    pub fn gradient(&self, at: f32) -> Color32 {
        Self::blend(self.accent, self.accent_end, at.clamp(0.0, 1.0))
    }

    /// The fill of something chosen: an option, the page in the sidebar.
    pub fn chosen(&self) -> Color32 {
        Self::blend(
            self.ground,
            self.accent,
            if self.dark { 0.09 } else { 0.07 },
        )
    }

    /// The fill under something hovered on `under`, and under something
    /// pressed.
    pub fn hover(&self, under: Color32) -> Color32 {
        Self::blend(under, self.text, 0.06)
    }

    pub fn press(&self, under: Color32) -> Color32 {
        Self::blend(under, self.text, 0.12)
    }

    /// The gradient's colour under a hover (`amount` 0.5) or a press (1):
    /// darker, so its words keep their contrast in both themes.
    pub fn pressed_accent(fill: Color32, amount: f32) -> Color32 {
        Self::blend(fill, Color32::BLACK, 0.16 * amount)
    }

    /// A colour between two of the theme's, for hover and pressed states.
    pub fn blend(a: Color32, b: Color32, amount: f32) -> Color32 {
        let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * amount).round() as u8;
        Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
    }
}

/// Gesit's typeface, with the system's fonts behind it for writing it does
/// not cover.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    fonts
        .font_data
        .insert("medium".into(), Arc::new(FontData::from_static(MEDIUM)));
    fonts
        .font_data
        .insert("bold".into(), Arc::new(FontData::from_static(BOLD)));
    let mut text = vec!["medium".to_string()];
    let mut heavy = vec!["bold".to_string(), "medium".to_string()];
    let mut code = Vec::new();
    if let Some(bytes) = crate::os::system_font(false) {
        fonts
            .font_data
            .insert("system".into(), Arc::new(FontData::from_owned(bytes)));
        text.push("system".into());
        heavy.push("system".into());
    }
    if let Some(bytes) = crate::os::system_font(true) {
        fonts
            .font_data
            .insert("code".into(), Arc::new(FontData::from_owned(bytes)));
        code.push("code".to_string());
    }
    code.extend(text.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, text);
    fonts.families.insert(FontFamily::Monospace, code);
    fonts.families.insert(bold(), heavy);
    fonts
}

/// Applies the theme to the whole window.
pub fn install(ctx: &egui::Context, theme: &Theme) {
    ctx.set_fonts(fonts());
    ctx.set_theme(if theme.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(22.0, bold())),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(12.5, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        ),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 7.0);
    style.spacing.interact_size = Vec2::new(40.0, 34.0);
    style.spacing.combo_width = 220.0;
    style.spacing.slider_width = 170.0;
    style.spacing.icon_width = 18.0;
    style.spacing.menu_margin = egui::Margin::same(6);
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    let mut visuals = if theme.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let radius = CornerRadius::same(CONTROL_RADIUS);
    let hover = Theme::blend(theme.raised, theme.text, 0.07);
    let press = Theme::blend(theme.raised, theme.text, 0.13);
    visuals.panel_fill = theme.ground;
    visuals.window_fill = theme.raised;
    visuals.window_stroke = Stroke::new(1.0_f32, theme.hairline);
    visuals.window_corner_radius = CornerRadius::same(GROUP_RADIUS);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.extreme_bg_color = theme.raised;
    visuals.faint_bg_color = theme.surface;
    visuals.override_text_color = Some(theme.text);
    visuals.hyperlink_color = theme.accent;
    visuals.warn_fg_color = theme.warn;
    visuals.error_fg_color = theme.fail;
    visuals.selection.bg_fill = Theme::blend(theme.raised, theme.accent, 0.38);
    visuals.selection.stroke = Stroke::new(1.5_f32, theme.accent);
    visuals.text_cursor.stroke = Stroke::new(1.5_f32, theme.accent);
    visuals.slider_trailing_fill = true;

    let line = Stroke::new(1.0_f32, theme.hairline);
    let ink = Stroke::new(1.0_f32, theme.text);
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = theme.surface;
    widgets.noninteractive.weak_bg_fill = theme.surface;
    widgets.noninteractive.bg_stroke = line;
    widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, theme.quiet);
    widgets.noninteractive.corner_radius = radius;
    widgets.inactive.bg_fill = theme.raised;
    widgets.inactive.weak_bg_fill = theme.raised;
    widgets.inactive.bg_stroke = line;
    widgets.inactive.fg_stroke = ink;
    widgets.inactive.corner_radius = radius;
    widgets.hovered.bg_fill = hover;
    widgets.hovered.weak_bg_fill = hover;
    widgets.hovered.bg_stroke =
        Stroke::new(1.0_f32, Theme::blend(theme.hairline, theme.text, 0.25));
    widgets.hovered.fg_stroke = ink;
    widgets.hovered.corner_radius = radius;
    widgets.hovered.expansion = 0.0;
    widgets.active.bg_fill = press;
    widgets.active.weak_bg_fill = press;
    widgets.active.bg_stroke = Stroke::new(1.0_f32, theme.accent);
    widgets.active.fg_stroke = ink;
    widgets.active.corner_radius = radius;
    widgets.active.expansion = 0.0;
    widgets.open.bg_fill = hover;
    widgets.open.weak_bg_fill = hover;
    widgets.open.bg_stroke = Stroke::new(1.0_f32, theme.accent);
    widgets.open.fg_stroke = ink;
    widgets.open.corner_radius = radius;
    style.visuals = visuals;
    ctx.set_style(style);
}

/// Relative luminance, as WCAG defines it.
#[cfg(test)]
fn luminance(c: Color32) -> f32 {
    let channel = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// How far two colours are apart, 1 to 21, as WCAG counts it.
#[cfg(test)]
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_readable_on_every_surface_in_both_themes() {
        for theme in [Theme::dark(), Theme::light()] {
            let surfaces = [
                theme.ground,
                theme.rail,
                theme.surface,
                theme.raised,
                theme.chosen(),
                theme.hover(theme.ground),
                theme.press(theme.ground),
                theme.hover(theme.rail),
                theme.hover(theme.surface),
                Theme::blend(theme.rail, theme.accent, 0.08),
            ];
            for surface in surfaces {
                assert!(contrast(theme.text, surface) >= 7.0, "{theme:?}");
                assert!(contrast(theme.quiet, surface) >= 4.5, "{theme:?}");
                assert!(contrast(theme.fail, surface) >= 4.5, "{theme:?}");
                assert!(contrast(theme.warn, surface) >= 4.5, "{theme:?}");
            }
            // Along the whole gradient, and under a press.
            for at in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let fill = theme.gradient(at);
                assert!(contrast(theme.on_accent, fill) >= 4.5, "{theme:?} {at}");
                let pressed = Theme::pressed_accent(fill, 1.0);
                assert!(contrast(theme.on_accent, pressed) >= 4.5, "{theme:?} {at}");
            }
            // A callout's words on its own tint.
            for tone in [theme.accent, theme.warn, theme.fail] {
                let tint = Theme::blend(theme.ground, tone, 0.08);
                assert!(contrast(theme.text, tint) >= 7.0, "{theme:?}");
                assert!(contrast(tone, tint) >= 4.5, "{theme:?}");
            }
            // The accent as text: "In use", "Connected".
            for surface in [theme.ground, theme.surface, theme.chosen()] {
                assert!(contrast(theme.accent, surface) >= 4.5, "{theme:?}");
            }
            // A switch that is on must stand out from the group it sits in.
            assert!(contrast(theme.accent, theme.surface) >= 3.0, "{theme:?}");
        }
    }

    #[test]
    fn the_desktop_decides_light_or_dark() {
        assert!(Theme::for_light(Some(false)).dark);
        assert!(!Theme::for_light(Some(true)).dark);
        // No answer: Gesit's own dark.
        assert!(Theme::for_light(None).dark);
    }
}
