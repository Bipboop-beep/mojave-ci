//! Decode profile bytes and find the first matching key in the first matching section.

/// The file's text as the game decodes it (host `fixes.rs`): a UTF-8 byte order mark dropped,
/// UTF-16 (what PowerShell 5.1's `>` writes) decoded, anything else read as UTF-8 with bad bytes
/// replaced. The launcher passes the preset on, so it must read the same lines the game would.
pub fn decode(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], big: bool| {
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| {
                if big {
                    u16::from_be_bytes(c)
                } else {
                    u16::from_le_bytes(c)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => utf16(rest, false),
        [0xfe, 0xff, rest @ ..] => utf16(rest, true),
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// The value of `key` in `section` of an INI text, found as the game finds it (the same rules as
/// the engine's one reader, `engine_core::mod_files::ini_value`, which this crate does not link):
/// only in the first section of that name (Windows reads no later one, measured), names compared
/// without case, ASCII spaces trimmed, one pair of the same quotes, double or single, taken off
/// (`ini3-2026-11-16.txt`: `'1'` reads 1, `"1'` stays), a line ending at LF or a lone CR
/// (`ini4-2026-11-16.txt`, `STRING cr only`), the first match wins; a `;` line never matches.
pub fn ini_value<'a>(text: &'a str, section: &str, key: &str) -> Option<&'a str> {
    let ascii_trim = |s: &'a str| s.trim_matches(|c: char| c.is_ascii_whitespace());
    let mut inside = false;
    for line in text.split(['\n', '\r']) {
        let line = ascii_trim(line);
        if let Some(rest) = line.strip_prefix('[') {
            // The first section of the name ends here.
            if inside {
                return None;
            }
            let name = rest.split(']').next().unwrap_or(rest);
            inside = ascii_trim(name)
                .eq_ignore_ascii_case(section.trim_matches(|c: char| c.is_ascii_whitespace()));
            continue;
        }
        let Some((name, value)) = line.split_once('=').filter(|_| inside) else {
            continue;
        };
        if ascii_trim(name)
            .eq_ignore_ascii_case(key.trim_matches(|c: char| c.is_ascii_whitespace()))
        {
            let value = ascii_trim(value);
            let quoted = value.len() >= 2
                && (value.starts_with('"') || value.starts_with('\''))
                && value.as_bytes()[0] == value.as_bytes()[value.len() - 1];
            return Some(if quoted {
                &value[1..value.len() - 1]
            } else {
                value
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{decode, ini_value};

    /// The game's reader's rules measured on scratch files (2026-11-16), as the engine's
    /// `engine_core::mod_files::ini_value` holds them: one pair of the same quotes, double or
    /// single, taken off (`ini3-2026-11-16.txt`: `'1'` reads 1, `"1'` and a lone `"` stay, `""`
    /// reads nothing); a line ends at LF or at a lone CR (`ini4-2026-11-16.txt`, `STRING cr
    /// only`: `[A]\rx=1\ry=2\r` reads y as 2).
    #[test]
    fn values_read_with_the_measured_quote_and_line_rules() {
        let text = "[A]\r\na='1'\r\nb=\"1'\r\nc=\"\r\nd=\"\"\r\ne=\"x\"\r\n";
        assert_eq!(ini_value(text, "A", "a"), Some("1"));
        assert_eq!(ini_value(text, "A", "b"), Some("\"1'"));
        assert_eq!(ini_value(text, "A", "c"), Some("\""));
        assert_eq!(ini_value(text, "A", "d"), Some(""));
        assert_eq!(ini_value(text, "A", "e"), Some("x"));
        assert_eq!(ini_value("[A]\rx=1\ry=2\r", "A", "y"), Some("2"));
        assert_eq!(ini_value("[A]\rx=1\r[B]\ry=2\r", "A", "y"), None);
    }

    #[test]
    fn a_key_is_found_as_the_game_finds_it() {
        let ini =
            " [ MOJAVE-CI display ]\n ;iMenuFrameLimit=9\n IMENUFRAMELIMIT = \"5\" \n[Other]\niMenuFrameLimit=7\n";
        assert_eq!(
            ini_value(ini, "mojave-ci Display", "iMenuFrameLimit"),
            Some("5")
        );
        assert_eq!(ini_value(ini, "Other", "iMenuFrameLimit"), Some("7"));
        assert_eq!(ini_value(ini, "mojave-ci Display", "bBorderless"), None);
        // A repeated section name: only the first section counts, as Windows reads it
        // (measure/ini/repeated-sections.md); an empty first one hides the later one too.
        let ini = "[A]\r\nx=1\r\n[B]\r\nz=3\r\n[a]\r\ny=2\r\nx=9\r\n[ A ]\r\nw=6\r\n";
        assert_eq!(ini_value(ini, "A", "x"), Some("1"));
        assert_eq!(ini_value(ini, "A", "y"), None);
        assert_eq!(ini_value(ini, "A", "w"), None);
        assert_eq!(ini_value(ini, " A ", "x"), Some("1"));
        assert_eq!(ini_value("[A]\r\n[A]\r\nx=1\r\n", "A", "x"), None);
        assert_eq!(ini_value("[A]\r\nx=\r\n[A]\r\nx=1\r\n", "A", "x"), Some(""));
    }

    /// Three more of Windows' answers (measure/ini/repeated-sections.md, scratch files): a key
    /// repeated in one section gives its first line, whatever the case and spaces; a heading is
    /// the text up to its first `]` (text after it, or no `]` at all, changes nothing, and
    /// `[A]x=9` is a heading, not a key); a key before any heading is in no section, and `[]` is a
    /// section named "".
    #[test]
    fn repeated_keys_headings_and_keys_before_any_section_read_as_windows_does() {
        assert_eq!(ini_value("[A]\r\nx=1\r\nx=2\r\n", "A", "x"), Some("1"));
        assert_eq!(ini_value("[A]\r\nx=1\r\n X =2\r\n", "A", "x"), Some("1"));
        assert_eq!(ini_value("[A]\r\nX=1\r\nx=2\r\n", "A", "x"), Some("1"));
        for text in [
            "[A] trailing\r\nx=1\r\n",
            "[A]; note\r\nx=1\r\n",
            "[A]]\r\nx=1\r\n",
            "[A\r\nx=1\r\n",
            "[A]x=9\r\nx=1\r\n",
            " [A] \r\nx=1\r\n",
        ] {
            assert_eq!(ini_value(text, "A", "x"), Some("1"), "{text:?}");
        }
        assert_eq!(ini_value("[A]]\r\nx=1\r\n", "A]", "x"), None);
        assert_eq!(ini_value("x=1\r\n[A]\r\ny=2\r\n", "", "x"), None);
        assert_eq!(ini_value("x=1\r\n[A]\r\ny=2\r\n", "A", "x"), None);
        assert_eq!(ini_value("x=1\r\n[]\r\nz=3\r\n", "", "z"), Some("3"));
        assert_eq!(ini_value("x=1\r\n[]\r\nz=3\r\n", "", "x"), None);
    }

    #[test]
    fn incomplete_units_are_dropped_and_only_ascii_space_is_trimmed() {
        assert_eq!(decode(&[0xff, 0xfe, 65, 0, 7]), "A");
        assert_eq!(decode(&[0xfe, 0xff, 0, 65, 7]), "A");
        assert_eq!(decode(&[0xff]), "\u{fffd}");
        assert_eq!(ini_value("[A]\n\u{a0}x=1", "A", "x"), None);
    }
}
