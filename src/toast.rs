//! The size of a notice's toast. It is a window of its own, so this has to be known before
//! it opens: the text is measured as it will be wrapped.

use gpui::{SharedString, TextRun, WindowTextSystem, px};

pub const LINE: f32 = 18.;
pub const FONT: f32 = 13.;
pub const GAP: f32 = 16.;
pub const LEFT: f32 = 16.;
pub const RIGHT: f32 = 8.;
pub const DISMISS: (f32, f32) = (84., 32.);
/// An action's button beside Dismiss (View, on a Send later notice), and the room between.
pub const ACTION: f32 = 64.;
pub const ACTION_GAP: f32 = 8.;
const PAD_Y: f32 = 12.;
const BORDER: f32 = 1.;
const WIDEST: f32 = 620.;
const LEAST_TEXT: f32 = 120.;
/// Longer than this ends in an ellipsis: the toast must not cover the mail it is about.
const MOST_LINES: usize = 6;
const MOST_CHARS: usize = 1000;

#[derive(Clone)]
pub struct Toast {
    pub text: SharedString,
    /// A button beside Dismiss, when the notice offers one.
    pub action: Option<crate::app::NoticeAction>,
    pub text_width: f32,
    pub width: f32,
    pub height: f32,
}

impl Toast {
    /// `room` is how wide the window under it is.
    pub fn new(text: &str, room: f32, text_system: &WindowTextSystem) -> Self {
        Self::with_action(text, None, room, text_system)
    }

    /// The same, with an action's button beside Dismiss.
    pub fn with_action(
        text: &str,
        action: Option<crate::app::NoticeAction>,
        room: f32,
        text_system: &WindowTextSystem,
    ) -> Self {
        let buttons = DISMISS.0 + action.map_or(0., |_| ACTION + ACTION_GAP);
        let chrome = LEFT + GAP + buttons + RIGHT + 2. * BORDER;
        let wrap = ((room - 48.).min(WIDEST) - chrome).max(LEAST_TEXT);
        let width_of = |line: &str| -> f32 {
            let run = TextRun {
                len: line.len(),
                font: gpui::font(crate::theme::SANS),
                color: gpui::black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            text_system
                .shape_line(line.to_string().into(), px(FONT), &[run], None)
                .width
                .into()
        };
        let measure = |text: &str| -> (usize, f32) {
            let lines = break_lines(text, width_of, wrap);
            let widest = lines.iter().map(|line| width_of(line)).fold(0., f32::max);
            (lines.len(), widest)
        };
        let (text, lines, widest) = fit(text.trim(), measure);
        // Broken here, not by GPUI: its wrapper may break before any character it does not
        // count as part of a word, such as the ’ in "it’s". The toast draws these lines
        // as they are, without wrapping them again.
        let text = break_lines(&text, width_of, wrap).join("\n");
        let text_width = (widest.ceil() + 1.).clamp(LEAST_TEXT, wrap);
        Self {
            text: text.into(),
            action,
            text_width,
            width: text_width + chrome,
            height: (lines as f32 * LINE).max(DISMISS.1) + 2. * (PAD_Y + BORDER),
        }
    }
}

/// The text in lines no wider than `wrap`, broken only at spaces (and at its own line
/// breaks), so a word is never split; a word wider than a line on its own is broken where
/// it reaches the edge.
fn break_lines(text: &str, width_of: impl Fn(&str) -> f32, wrap: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split(' ').filter(|word| !word.is_empty()) {
            let joined = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if width_of(&joined) <= wrap {
                line = joined;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            // Too wide on its own: as many characters as fit on each line.
            for c in word.chars() {
                line.push(c);
                if line.chars().count() > 1 && width_of(&line) > wrap {
                    line.pop();
                    lines.push(std::mem::take(&mut line));
                    line.push(c);
                }
            }
        }
        lines.push(line);
    }
    lines
}

/// As much of the text as fits in `MOST_LINES`, with the lines it takes and the widest one.
fn fit(text: &str, measure: impl Fn(&str) -> (usize, f32)) -> (String, usize, f32) {
    let chars: Vec<char> = text.chars().collect();
    let mut kept = chars.len().min(MOST_CHARS);
    loop {
        let mut shown: String = chars[..kept].iter().collect();
        if kept < chars.len() {
            shown = format!("{}…", shown.trim_end());
        }
        let (lines, widest) = measure(&shown);
        if lines <= MOST_LINES || kept <= 1 {
            return (shown, lines, widest);
        }
        kept = kept * 19 / 20;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ten_a_line(text: &str) -> (usize, f32) {
        let chars = text.chars().count();
        (chars.div_ceil(10).max(1), chars.min(10) as f32)
    }

    #[test]
    fn what_fits_is_shown_whole_and_the_rest_ends_in_an_ellipsis() {
        assert_eq!(fit("Message sent.", ten_a_line).0, "Message sent.");
        let full = "é".repeat(MOST_LINES * 10);
        assert_eq!(fit(&full, ten_a_line).0, full);
        let (shown, lines, _) = fit(&"é".repeat(5000), ten_a_line);
        assert!(shown.ends_with('…') && lines == MOST_LINES);
    }

    /// Ten pixels a character.
    fn ten_each(text: &str) -> f32 {
        text.chars().count() as f32 * 10.
    }

    #[test]
    fn a_line_breaks_between_words_never_inside_one() {
        // GPUI's own wrapper would break before the ’, leaving "it" on the first line.
        let lines = break_lines("Keep it open; if it’s closed", ten_each, 140.);
        assert_eq!(lines, ["Keep it open;", "if it’s closed"]);
        assert!(lines.iter().all(|line| ten_each(line) <= 140.));
        assert_eq!(
            break_lines("“Plan” is ready.", ten_each, 100.),
            ["“Plan” is", "ready."]
        );
    }

    #[test]
    fn a_word_wider_than_a_line_is_cut_at_the_edge() {
        assert_eq!(
            break_lines("see abcdefghij", ten_each, 50.),
            ["see", "abcde", "fghij"]
        );
        assert_eq!(break_lines("one\ntwo", ten_each, 500.), ["one", "two"]);
        assert_eq!(break_lines("", ten_each, 500.), [""]);
    }
}
