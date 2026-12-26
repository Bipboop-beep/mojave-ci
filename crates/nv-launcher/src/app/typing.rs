//! Use previous text to decide which lines type and which sounds accompany them.

use crate::{pacing, screen};

/// Which of a screen's lines show at once instead of typing, as the game's terminal does it:
/// the two header lines once the first screen has typed them (`FinishIntro` types them once);
/// the title when it is the one already shown; the welcome text when it is the same text as the
/// last screen's (the terminal display function 007586e0 adds it only when it differs). The entries always type again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AtOnce {
    pub header: bool,
    pub title: bool,
    pub welcome: bool,
}

/// [`AtOnce`] for a screen with `title` and `welcome` after the screen `last` (its title and
/// welcome text; None: no screen yet, or the intro).
pub fn shown_at_once(
    last: Option<&(String, Vec<String>)>,
    title: &str,
    welcome: &[String],
) -> AtOnce {
    match last {
        None => AtOnce::default(),
        Some((t, w)) => AtOnce {
            header: true,
            title: t == title,
            welcome: w.as_slice() == welcome,
        },
    }
}

/// Which of a screen's lines (`texts`, the entries from `first_entry`) show whole at once
/// ([`AtOnce`]).
fn whole_lines(texts: &[String], first_entry: usize, at_once: AtOnce) -> Vec<bool> {
    // The prompt, the last line, types once with the header (`FinishIntro`).
    let prompt = texts.len().saturating_sub(1).max(3);
    (0..texts.len())
        .map(|i| match i {
            0 | 1 => at_once.header,
            2 => at_once.title,
            i if i == prompt => at_once.header,
            i if i < first_entry => at_once.welcome,
            _ => false,
        })
        .collect()
}

/// The text manager's queue for a screen: its lines that type ([`whole_lines`] the others), in
/// order, 6 ms a character.
pub fn screen_queue(texts: &[String], first_entry: usize, at_once: AtOnce) -> Vec<pacing::Line> {
    let whole = whole_lines(texts, first_entry, at_once);
    texts
        .iter()
        .zip(&whole)
        .filter(|(_, &w)| !w)
        .map(|(t, _)| pacing::Line {
            chars: t.chars().count(),
            ms: screen::MS_PER_CHAR,
            intro: false,
            keyed: false,
        })
        .collect()
}

/// The characters typed of each of a screen's lines (`texts`, the entries from `first_entry`)
/// `t` milliseconds after it showed, frames `frame` milliseconds apart: the lines [`AtOnce`]
/// whole, the rest in order on the game's clock ([`pacing::typed`], 6 ms a character).
pub fn typed_lines(
    texts: &[String],
    first_entry: usize,
    at_once: AtOnce,
    frame: f64,
    t: f64,
) -> Vec<usize> {
    let whole = whole_lines(texts, first_entry, at_once);
    let queue = screen_queue(texts, first_entry, at_once);
    let (mut typed, _) = pacing::typed(&queue, frame, t);
    typed.reverse();
    texts
        .iter()
        .zip(&whole)
        .map(|(text, &w)| {
            if w {
                text.chars().count()
            } else {
                typed.pop().unwrap_or(0)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{pacing, screen_queue, shown_at_once, typed_lines, AtOnce};

    /// Lines shown at once are whole from the start; the others type in order on the frame
    /// clock, the entries always among them, the prompt last on the first screen only.
    #[test]
    fn typed_lines_skip_what_shows_at_once() {
        let texts: Vec<String> = ["AB", "CD", "-t-", "wel", "> x", "> yz", "> "]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let f = pacing::frame_ms(120);
        let at_once = AtOnce {
            header: true,
            title: true,
            welcome: true,
        };
        // Only the entries type: one character a frame at 120 frames a second; the prompt whole.
        assert_eq!(
            typed_lines(&texts, 4, at_once, f, 0.0),
            [2, 2, 3, 3, 1, 0, 2]
        );
        assert_eq!(
            typed_lines(&texts, 4, at_once, f, 2.0 * f),
            [2, 2, 3, 3, 3, 0, 2]
        );
        // The next line starts the frame after.
        assert_eq!(
            typed_lines(&texts, 4, at_once, f, 3.0 * f),
            [2, 2, 3, 3, 3, 1, 2]
        );
        // Nothing at once (the first screen): the header types first, the prompt last.
        assert_eq!(
            typed_lines(&texts, 4, AtOnce::default(), f, 0.0),
            [1, 0, 0, 0, 0, 0, 0]
        );
        let first = AtOnce::default();
        // 2 + 2 + 3 + 3 + 3 + 4 characters, one a frame, and a frame between lines (6 starts).
        let before_prompt = typed_lines(&texts, 4, first, f, 16.0 * f);
        assert_eq!(before_prompt, [2, 2, 3, 3, 3, 4, 0]);
        assert_eq!(
            typed_lines(&texts, 4, first, f, 17.0 * f),
            [2, 2, 3, 3, 3, 4, 1]
        );
        // A title that changed types although the header does not.
        let title_only = AtOnce {
            header: true,
            title: false,
            welcome: true,
        };
        assert_eq!(
            typed_lines(&texts, 4, title_only, f, 0.0),
            [2, 2, 1, 3, 0, 0, 2]
        );
    }

    /// The screen's sound queue is the lines that type: on a later screen the header, title,
    /// welcome text shown before and the prompt are not in it, the entries are.
    #[test]
    fn the_sound_queue_is_the_lines_that_type() {
        let texts: Vec<String> = ["AB", "CD", "-t-", "wel", "> x", "> "]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let later = AtOnce {
            header: true,
            title: true,
            welcome: true,
        };
        let q = screen_queue(&texts, 4, later);
        assert_eq!(q.iter().map(|l| l.chars).collect::<Vec<_>>(), [3]);
        assert!(q.iter().all(|l| !l.intro && !l.keyed));
        assert_eq!(screen_queue(&texts, 4, AtOnce::default()).len(), 6);
    }

    #[test]
    fn a_changed_welcome_types_before_the_entry_with_the_prompt_whole() {
        let last = ("Menu".to_string(), vec!["old".to_string()]);
        let texts = ["AB", "CD", "Menu", "éx", "Go", "> "].map(String::from);
        let shown = shown_at_once(Some(&last), "Menu", &texts[3..4]);
        let queue = screen_queue(&texts, 4, shown);
        assert_eq!(
            queue.iter().map(|l| (l.chars, l.ms)).collect::<Vec<_>>(),
            [(2, 6), (2, 6)]
        );
        assert_eq!(
            typed_lines(&texts, 4, shown, pacing::frame_ms(120), 0.0),
            [2, 2, 4, 1, 0, 2]
        );
    }
}
