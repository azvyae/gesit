//! Text for the bar: the caption is laid out and turned into one coverage
//! mask when it changes, so drawing a frame never touches the font.

use std::collections::HashMap;
use std::path::PathBuf;

use fontdue::{Font, FontSettings};

/// Gesit's own typeface, Plus Jakarta Sans (SIL Open Font License; see
/// `assets/fonts/OFL.txt`).
pub const MEDIUM: &[u8] = include_bytes!("../../assets/fonts/PlusJakartaSans-Medium.ttf");
pub const BOLD: &[u8] = include_bytes!("../../assets/fonts/PlusJakartaSans-Bold.ttf");

/// What the bar says: the main line or lines, and a quieter note under them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Caption {
    pub main: String,
    pub note: String,
    /// It is a question: the bar carries a button for each of these. The one
    /// that stops first, the one that goes ahead last and nearest the edge.
    pub answers: &'static [&'static str],
}

/// The answers to whether something may be done.
pub const ANSWERS: &[&str] = &["Deny", "Allow"];
/// The answers to any other question that wants a yes or a no.
pub const YES_OR_NO: &[&str] = &["No", "Yes"];

impl Caption {
    pub fn new(main: impl Into<String>) -> Self {
        Self {
            main: main.into(),
            note: String::new(),
            answers: &[],
        }
    }

    /// Makes the caption ask whether something may be done, with buttons.
    pub fn with_answers(mut self) -> Self {
        self.answers = ANSWERS;
        self
    }

    /// The same for a question that is answered with yes or no.
    pub fn with_yes_or_no(mut self) -> Self {
        self.answers = YES_OR_NO;
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub fn is_empty(&self) -> bool {
        self.main.trim().is_empty() && self.note.trim().is_empty()
    }
}

/// A caption drawn at one size: two coverage masks of the same dimensions,
/// one for the main text and one for the note.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drawn {
    /// In device pixels.
    pub width: usize,
    pub height: usize,
    pub main: Vec<u8>,
    pub note: Vec<u8>,
    /// The labels of a question's buttons, in the order of [`Caption::answers`].
    pub choices: Vec<Label>,
    /// Which drawing this is: every caption the typesetter draws has its
    /// own, so the canvas knows the text under it is the one it drew last.
    /// 0 for one made by hand.
    pub stamp: u64,
}

/// The next caption's stamp.
static STAMPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// A button's label drawn at one size: a coverage mask, in device pixels.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Label {
    pub width: usize,
    pub height: usize,
    pub mask: Vec<u8>,
}

/// Breaks `text` into at most `max_lines` lines no wider than `max_width`,
/// measuring words with `measure`. What does not fit ends in an ellipsis.
pub fn wrap(
    text: &str,
    max_width: f32,
    max_lines: usize,
    measure: &mut dyn FnMut(&str) -> f32,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut words = text.split_whitespace().peekable();
    let mut line = String::new();
    while let Some(word) = words.next() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{line} {word}")
        };
        if measure(&candidate) <= max_width || line.is_empty() {
            line = candidate;
        } else {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        }
        if lines.len() + 1 == max_lines && words.peek().is_some() {
            // The last line: take words while they fit with room for "…".
            while let Some(next) = words.peek() {
                let longer = format!("{line} {next}");
                if measure(&format!("{longer}…")) > max_width {
                    break;
                }
                line = longer;
                words.next();
            }
            if words.peek().is_some() {
                line.push('…');
            }
            break;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    // A single word wider than the bar is cut, not left to overflow.
    for line in &mut lines {
        while measure(line) > max_width && line.chars().count() > 2 {
            let mut shorter: String = line.trim_end_matches('…').to_string();
            shorter.pop();
            shorter.push('…');
            *line = shorter;
        }
    }
    lines
}

/// The typeface and, for writing it does not cover, the system's fonts.
pub struct Typesetter {
    own: Font,
    /// Fonts found for characters the typeface lacks, by file.
    borrowed: Vec<Font>,
    /// Which borrowed font draws a character; None when nothing does.
    found: HashMap<char, Option<usize>>,
    files: Vec<PathBuf>,
}

impl Typesetter {
    pub fn new() -> Self {
        let own = Font::from_bytes(MEDIUM, FontSettings::default())
            .expect("the typeface built into Gesit is a valid font");
        Self {
            own,
            borrowed: Vec::new(),
            found: HashMap::new(),
            files: Vec::new(),
        }
    }

    /// The font that draws `c`: the typeface, or a system font that has it.
    fn font_for(&mut self, c: char) -> &Font {
        if self.own.has_glyph(c) || c.is_whitespace() {
            return &self.own;
        }
        let slot = match self.found.get(&c) {
            Some(slot) => *slot,
            None => {
                let slot = self.borrow_for(c);
                self.found.insert(c, slot);
                slot
            }
        };
        match slot {
            Some(index) => &self.borrowed[index],
            None => &self.own,
        }
    }

    /// Asks fontconfig for a font with `c` and loads it.
    fn borrow_for(&mut self, c: char) -> Option<usize> {
        let output = std::process::Command::new("fc-match")
            .args(["-f", "%{file}\n%{index}"])
            .arg(format!(":charset={:x}", c as u32))
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        let answer = String::from_utf8_lossy(&output.stdout).into_owned();
        let mut answer = answer.lines();
        let file = PathBuf::from(answer.next()?.trim());
        let index: u32 = answer
            .next()
            .and_then(|i| i.trim().parse().ok())
            .unwrap_or(0);
        if let Some(known) = self.files.iter().position(|f| *f == file) {
            return self.borrowed[known].has_glyph(c).then_some(known);
        }
        let bytes = std::fs::read(&file).ok()?;
        let settings = FontSettings {
            collection_index: index,
            ..FontSettings::default()
        };
        let font = Font::from_bytes(bytes, settings).ok()?;
        if !font.has_glyph(c) {
            return None;
        }
        self.files.push(file);
        self.borrowed.push(font);
        Some(self.borrowed.len() - 1)
    }

    /// The width of `text` at `px` pixels.
    pub fn measure(&mut self, text: &str, px: f32) -> f32 {
        let mut width = 0.0;
        let mut previous: Option<char> = None;
        for c in text.chars() {
            if let Some(p) = previous
                && let Some(kern) = self.own.horizontal_kern(p, c, px)
            {
                width += kern;
            }
            width += self.font_for(c).metrics(c, px).advance_width;
            previous = Some(c);
        }
        width
    }

    /// Draws one line into `mask` with its baseline at `baseline`.
    fn draw_line(
        &mut self,
        text: &str,
        px: f32,
        baseline: f32,
        mask: &mut [u8],
        (width, height): (usize, usize),
    ) {
        let mut pen = 0.0f32;
        let mut previous: Option<char> = None;
        for c in text.chars() {
            if let Some(p) = previous
                && let Some(kern) = self.own.horizontal_kern(p, c, px)
            {
                pen += kern;
            }
            let (metrics, bitmap) = self.font_for(c).rasterize(c, px);
            let left = pen.round() as i64 + metrics.xmin as i64;
            let top = baseline.round() as i64 - metrics.ymin as i64 - metrics.height as i64;
            for row in 0..metrics.height {
                let y = top + row as i64;
                if y < 0 || y >= height as i64 {
                    continue;
                }
                for col in 0..metrics.width {
                    let x = left + col as i64;
                    if x < 0 || x >= width as i64 {
                        continue;
                    }
                    let at = y as usize * width + x as usize;
                    let ink = bitmap[row * metrics.width + col];
                    // Glyphs that touch add up instead of cutting each other.
                    mask[at] = mask[at].saturating_add(ink);
                }
            }
            pen += metrics.advance_width;
            previous = Some(c);
        }
    }

    /// Draws the label of a button.
    fn label(&mut self, text: &str, scale: f32) -> Label {
        const SIZE: f32 = 13.5;
        const LEADING: f32 = 18.0;
        let px = SIZE * scale;
        let width = self.measure(text, px).ceil() as usize + 1;
        let height = (LEADING * scale).round() as usize;
        let (ascent, descent) = self
            .own
            .horizontal_line_metrics(px)
            .map_or((px * 0.8, -px * 0.2), |m| (m.ascent, m.descent));
        let baseline = (height as f32 - (ascent - descent)) / 2.0 + ascent;
        let mut mask = vec![0; width * height];
        self.draw_line(text, px, baseline, &mut mask, (width, height));
        Label {
            width,
            height,
            mask,
        }
    }

    /// Lays a caption out and draws it. `scale` is device pixels per unit;
    /// sizes and `max_width` are in units.
    pub fn draw(&mut self, caption: &Caption, max_width: f32, scale: f32) -> Drawn {
        const MAIN: f32 = 15.5;
        const NOTE: f32 = 13.0;
        const MAIN_LEADING: f32 = 22.0;
        const NOTE_LEADING: f32 = 19.0;
        const MAIN_LINES: usize = 3;

        let (main_px, note_px) = (MAIN * scale, NOTE * scale);
        // A question's buttons stand beside the caption and take their
        // room from it.
        let choices: Vec<Label> = caption
            .answers
            .iter()
            .map(|answer| self.label(answer, scale))
            .collect();
        let widths: Vec<f32> = choices
            .iter()
            .map(|label| label.width as f32 / scale)
            .collect();
        let room = (max_width - super::paint::choices_room(&widths)) * scale;
        let main = wrap(caption.main.trim(), room, MAIN_LINES, &mut |t| {
            self.measure(t, main_px)
        });
        let note = wrap(caption.note.trim(), room, 1, &mut |t| {
            self.measure(t, note_px)
        });
        if main.is_empty() && note.is_empty() {
            return Drawn::default();
        }

        let mut width = 0.0f32;
        for line in &main {
            width = width.max(self.measure(line, main_px));
        }
        for line in &note {
            width = width.max(self.measure(line, note_px));
        }
        let width = width.ceil() as usize + 1;
        let main_step = (MAIN_LEADING * scale).round();
        let note_step = (NOTE_LEADING * scale).round();
        let height = (main.len() as f32 * main_step + note.len() as f32 * note_step) as usize;
        let mut drawn = Drawn {
            width,
            height,
            main: vec![0; width * height],
            note: vec![0; width * height],
            choices,
            stamp: STAMPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        };

        // The baseline sits where the font's own ascent and descent centre
        // the text in its line.
        let baseline_in = |step: f32, px: f32, font: &Font| {
            let (ascent, descent) = font
                .horizontal_line_metrics(px)
                .map_or((px * 0.8, -px * 0.2), |m| (m.ascent, m.descent));
            (step - (ascent - descent)) / 2.0 + ascent
        };
        let main_base = baseline_in(main_step, main_px, &self.own);
        let note_base = baseline_in(note_step, note_px, &self.own);
        let mut top = 0.0;
        for line in &main {
            self.draw_line(
                line,
                main_px,
                top + main_base,
                &mut drawn.main,
                (width, height),
            );
            top += main_step;
        }
        for line in &note {
            self.draw_line(
                line,
                note_px,
                top + note_base,
                &mut drawn.note,
                (width, height),
            );
            top += note_step;
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every character is ten wide.
    fn tens(text: &str) -> f32 {
        text.chars().count() as f32 * 10.0
    }

    #[test]
    fn text_that_fits_stays_on_one_line() {
        assert_eq!(wrap("close chrome", 200.0, 3, &mut tens), ["close chrome"]);
        assert!(wrap("  ", 200.0, 3, &mut tens).is_empty());
    }

    #[test]
    fn long_text_wraps_at_words_and_the_last_line_ends_in_an_ellipsis() {
        let lines = wrap("one two three four five six seven", 100.0, 2, &mut tens);
        assert_eq!(lines, ["one two", "three…"]);
        for line in &lines {
            assert!(tens(line) <= 100.0, "{line}");
        }
        // Enough lines: nothing is cut.
        let lines = wrap("one two three four", 100.0, 3, &mut tens);
        assert_eq!(lines, ["one two", "three four"]);
    }

    #[test]
    fn a_word_wider_than_the_bar_is_cut() {
        let lines = wrap("supercalifragilistic", 100.0, 2, &mut tens);
        assert_eq!(lines.len(), 1);
        assert!(
            tens(&lines[0]) <= 100.0 && lines[0].ends_with('…'),
            "{lines:?}"
        );
    }

    #[test]
    fn a_caption_is_drawn_with_ink_inside_its_box() {
        let mut type_ = Typesetter::new();
        let caption = Caption::new("Close Chrome").with_note("Say yes or no");
        let drawn = type_.draw(&caption, 400.0, 2.0);
        assert!(drawn.width > 100 && drawn.width <= 801, "{}", drawn.width);
        // One main line and the note: 22 + 19 units at twice the size.
        assert_eq!(drawn.height, 82);
        assert!(drawn.main.iter().any(|&a| a > 200));
        assert!(drawn.note.iter().any(|&a| a > 200));
        // The main text stays in its own line.
        assert!(drawn.main[44 * drawn.width..].iter().all(|&a| a == 0));
        assert!(type_.draw(&Caption::default(), 400.0, 2.0).width == 0);
    }

    #[test]
    fn a_question_is_drawn_with_a_label_for_each_answer() {
        let mut type_ = Typesetter::new();
        let words = "Allow? type a long message and send it to everyone in the group";
        let plain = type_.draw(&Caption::new(words), 400.0, 2.0);
        assert!(plain.choices.is_empty());
        let asked = type_.draw(&Caption::new(words).with_answers(), 400.0, 2.0);
        assert_eq!(asked.choices.len(), ANSWERS.len());
        for label in &asked.choices {
            assert_eq!(label.mask.len(), label.width * label.height);
            assert!(label.mask.iter().any(|&a| a > 200));
            // 18 units tall at twice the size.
            assert_eq!(label.height, 36);
        }
        // The buttons take their room from the text, which wraps sooner.
        assert!(asked.width < plain.width, "{} {}", asked.width, plain.width);
        assert!(asked.height >= plain.height);
    }

    #[test]
    fn a_wider_limit_never_makes_the_text_taller() {
        let mut type_ = Typesetter::new();
        let caption = Caption::new("open the calculator and add two and two then tell me");
        let narrow = type_.draw(&caption, 160.0, 1.0);
        let wide = type_.draw(&caption, 620.0, 1.0);
        assert!(wide.height <= narrow.height);
        assert!(narrow.width <= 161);
    }
}
