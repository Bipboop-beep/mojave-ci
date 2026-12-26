//! Choose the first nonblank line and bound the cleaned text sent to the prompt.

/// At most this many characters are pasted: a clipboard holding a huge single line must not make
/// the launcher draw (or send play.sh) all of it.
pub const MAX_CHARS: usize = 4096;

/// Invisible format characters some programs add around a path (Explorer's "Copy as path", some
/// editors: direction marks and embeddings, zero-width spaces and joiners, the byte order mark):
/// a path with one fails without a word, so they never get in.
fn invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

/// The pasted line of `text`: its first line with anything on it, without control or invisible
/// format characters, spaces around it taken off, and the quotes around a whole path taken off
/// ("C:\Games\Some Game" pastes as C:\Games\Some Game); at most [`MAX_CHARS`] characters; `None`
/// when nothing is left.
pub fn line_of(text: &str) -> Option<String> {
    let line = text
        .lines()
        .map(|l| {
            l.chars()
                .filter(|c| !c.is_control() && !invisible(*c))
                .take(MAX_CHARS + 2)
                .collect::<String>()
        })
        .find(|l| !l.trim().is_empty())?;
    let line = line.trim();
    let line = match line.strip_prefix('"').and_then(|l| l.strip_suffix('"')) {
        Some(inner) if !inner.contains('"') => inner.trim(),
        _ => line,
    };
    let line: String = line.chars().take(MAX_CHARS).collect();
    (!line.is_empty()).then_some(line)
}

#[cfg(test)]
mod tests {
    use super::{line_of, MAX_CHARS};

    /// Invisible format characters never get in, and the quotes around a whole path go.
    #[test]
    fn invisible_characters_and_quotes_go() {
        assert_eq!(line_of("\u{202A}C:\\Games").as_deref(), Some("C:\\Games"));
        assert_eq!(
            line_of("\u{FEFF}\u{200B}/home/me\u{2066}/game\u{2069}").as_deref(),
            Some("/home/me/game")
        );
        assert_eq!(
            line_of("\"C:\\Games\\Some Game\"").as_deref(),
            Some("C:\\Games\\Some Game")
        );
        assert_eq!(
            line_of(" \u{202A}\"D:\\x\"\u{202C} ").as_deref(),
            Some("D:\\x")
        );
        // A quote inside the text is left as it is.
        assert_eq!(line_of("\"a\" \"b\"").as_deref(), Some("\"a\" \"b\""));
        assert_eq!(line_of("\u{200B}\u{FEFF}"), None);
    }

    /// A huge single line is cut to MAX_CHARS characters.
    #[test]
    fn a_huge_line_is_cut() {
        let huge = "x".repeat(1 << 20);
        let line = line_of(&huge).unwrap();
        assert_eq!(line.chars().count(), MAX_CHARS);
        let quoted = format!("\"{}\"", "y".repeat(MAX_CHARS));
        assert_eq!(line_of(&quoted).unwrap().chars().count(), MAX_CHARS);
    }

    #[test]
    fn the_quote_allowance_counts_characters_before_unquoting() {
        let quoted = |n| format!("\"{}\"", "é".repeat(n));
        assert_eq!(line_of(&quoted(4096)), Some("é".repeat(4096)));
        assert_eq!(
            line_of(&quoted(4097)),
            Some(format!("\"{}", "é".repeat(4095)))
        );
        assert_eq!(line_of("\"\"\nsecond"), None);
    }
}
