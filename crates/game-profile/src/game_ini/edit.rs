//! Set the first active key or comment every active match in the first named section.

use super::{ends_line, file_lines, line_end, section_of};

/// `text` with `key=value` in `section`: the first such key's value replaced where it stands
/// (names compared without case, as the game finds them); else a `;key=` line of that section
/// turned into the key; else the line added under the section's first heading; else the section
/// added at the end. Every other byte stays. Only the first section of the name is looked in:
/// Windows reads and writes that one alone (measured), so a key in a later section of the same
/// name is left as it is and the key goes into the first.
pub fn set_key(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut inside = false;
    let mut under_heading = None;
    let mut commented = None;
    let mut at = 0;
    for line in file_lines(text) {
        let start = at;
        at += line.len();
        let body = line.trim_end_matches(['\r', '\n']);
        if let Some(name) = section_of(body) {
            if inside {
                break;
            }
            inside = name.eq_ignore_ascii_case(section.trim());
            if inside && under_heading.is_none() {
                under_heading = Some(at);
            }
            continue;
        }
        let Some((name, _)) = body.split_once('=').filter(|_| inside) else {
            continue;
        };
        let name = name.trim();
        if name.eq_ignore_ascii_case(key) {
            let equals = start + body.find('=').unwrap_or(0);
            return format!(
                "{}{value}{}",
                &text[..equals + 1],
                &text[start + body.len()..]
            );
        }
        let off = name.strip_prefix(';').map(str::trim);
        if commented.is_none() && off.is_some_and(|n| n.eq_ignore_ascii_case(key)) {
            commented = Some((start, start + body.len()));
        }
    }
    let eol = line_end(text);
    if let Some((from, to)) = commented {
        return format!("{}{key}={value}{}", &text[..from], &text[to..]);
    }
    if let Some(at) = under_heading {
        let gap = if ends_line(&text[..at]) { "" } else { eol };
        return format!("{}{gap}{key}={value}{eol}{}", &text[..at], &text[at..]);
    }
    let gap = if text.is_empty() || ends_line(text) {
        ""
    } else {
        eol
    };
    format!("{text}{gap}[{section}]{eol}{key}={value}{eol}")
}

/// `text` with every `key=` line of the first `section` of that name (the one [`set_key`] writes
/// and the game reads) turned back into the note `;key=value`, as the generated sections write a
/// fix line that follows `sPreset` (`value`: the host table's default): the game then finds no
/// value for the key. Names compared without case; every other byte stays, and the text is as it
/// was when that section has no such line.
pub fn unset_key(text: &str, section: &str, key: &str, value: &str) -> String {
    // 0: before the first section of the name, 1: inside it, 2: past it.
    let mut state = 0;
    let mut out = String::with_capacity(text.len());
    for line in file_lines(text) {
        let body = line.trim_end_matches(['\r', '\n']);
        if let Some(name) = section_of(body) {
            state = match state {
                0 if name.eq_ignore_ascii_case(section.trim()) => 1,
                1 => 2,
                s => s,
            };
            out.push_str(line);
            continue;
        }
        let ours = state == 1
            && body
                .split_once('=')
                .is_some_and(|(name, _)| name.trim().eq_ignore_ascii_case(key));
        if ours {
            out.push_str(&format!(";{key}={value}"));
            out.push_str(&line[body.len()..]);
        } else {
            out.push_str(line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{set_key, unset_key};
    use crate::settings::ini_value;

    #[test]
    fn a_key_is_set_where_it_stands() {
        let ini = "[A]\r\nx=1\r\n[mojave-ci Display]\r\n; note\r\n  bBorderless = 0 \r\n[B]\r\nbBorderless=7\r\n";
        assert_eq!(
            set_key(ini, "MOJAVE-CI DISPLAY", "bborderless", "1"),
            "[A]\r\nx=1\r\n[mojave-ci Display]\r\n; note\r\n  bBorderless =1\r\n[B]\r\nbBorderless=7\r\n"
        );
        // A commented line of that section becomes the key.
        let ini = "[mojave-ci Fixes]\n; Half-loaded.\n;bHalfLoadedMove=1\n";
        assert_eq!(
            set_key(ini, "mojave-ci Fixes", "bHalfLoadedMove", "0"),
            "[mojave-ci Fixes]\n; Half-loaded.\nbHalfLoadedMove=0\n"
        );
        // Missing key: under the heading; missing section: at the end, in the file's line ends.
        assert_eq!(
            set_key("[Display]\r\nfX=1\r\n", "Display", "iPresentInterval", "0"),
            "[Display]\r\niPresentInterval=0\r\nfX=1\r\n"
        );
        assert_eq!(
            set_key("[Display]", "Display", "iPresentInterval", "0"),
            "[Display]\r\niPresentInterval=0\r\n"
        );
        assert_eq!(
            set_key("[General]\nx=1", "Display", "iPresentInterval", "1"),
            "[General]\nx=1\n[Display]\niPresentInterval=1\n"
        );
    }

    /// A fix line handed back to the preset: every line of the key in the first section of the
    /// name becomes the note the generated sections write, its line end kept; a later section of
    /// the name, a key of another name and every other byte stay, and the game then reads no value.
    #[test]
    fn a_key_unset_is_the_generated_note_again() {
        let ini = "[mojave-ci Fixes]\r\n; Half-loaded.\r\n  BHALFLOADEDMOVE = 0 \r\nbScriptsAfterAITasks=0\r\nbHalfLoadedMove=1\r\n[A]\r\nbHalfLoadedMove=0\r\n[mojave-ci fixes]\r\nbHalfLoadedMove=0";
        let out = unset_key(ini, "MOJAVE-CI FIXES", "bHalfLoadedMove", "1");
        assert_eq!(
            out,
            "[mojave-ci Fixes]\r\n; Half-loaded.\r\n;bHalfLoadedMove=1\r\nbScriptsAfterAITasks=0\r\n;bHalfLoadedMove=1\r\n[A]\r\nbHalfLoadedMove=0\r\n[mojave-ci fixes]\r\nbHalfLoadedMove=0"
        );
        assert_eq!(ini_value(&out, "mojave-ci Fixes", "bHalfLoadedMove"), None);
        assert_eq!(
            ini_value(&out, "mojave-ci Fixes", "bScriptsAfterAITasks"),
            Some("0")
        );
        // Set again, the note becomes the key once more.
        let again = set_key(&out, "mojave-ci Fixes", "bHalfLoadedMove", "0");
        assert_eq!(
            ini_value(&again, "mojave-ci Fixes", "bHalfLoadedMove"),
            Some("0")
        );
        // Nothing to unset: the text as it was (a note, another section, no section, a lone CR).
        for text in [
            "[mojave-ci Fixes]\n;bHalfLoadedMove=1\n",
            "[A]\nbHalfLoadedMove=0\n",
            "",
            "[mojave-ci Fixes]\rbScriptsAfterAITasks=0\r",
        ] {
            assert_eq!(
                unset_key(text, "mojave-ci Fixes", "bHalfLoadedMove", "1"),
                text
            );
        }
        assert_eq!(
            unset_key(
                "[mojave-ci Fixes]\rbHalfLoadedMove=0\rx=1",
                "mojave-ci Fixes",
                "bHalfLoadedMove",
                "1"
            ),
            "[mojave-ci Fixes]\r;bHalfLoadedMove=1\rx=1"
        );
    }

    /// Windows' writes measured for three more shapes (measure/ini/repeated-sections.md): a key
    /// repeated in one section has its first line changed, the spaces around its name kept; a
    /// heading with text after its `]` is that section; a key before any heading belongs to no
    /// section and stays as it is, and the key goes into the section asked for, made at the end
    /// when missing (`[]` for the section named "").
    #[test]
    fn repeated_keys_headings_and_keys_before_any_section_are_written_as_windows_does() {
        assert_eq!(
            set_key("[A]\r\n X =1\r\nx=2\r\n", "A", "x", "5"),
            "[A]\r\n X =5\r\nx=2\r\n"
        );
        assert_eq!(
            set_key("[A] trailing\r\nx=1\r\n", "A", "x", "5"),
            "[A] trailing\r\nx=5\r\n"
        );
        let added = set_key("[A] trailing\r\nx=1\r\n", "A", "n", "8");
        assert!(added.starts_with("[A] trailing\r\n") && added.contains("\r\nn=8\r\n"));
        assert_eq!(
            set_key("x=1\r\n[A]\r\ny=2\r\n", "A", "x", "5"),
            "x=1\r\n[A]\r\nx=5\r\ny=2\r\n"
        );
        assert_eq!(
            set_key("x=1\r\n[A]\r\ny=2\r\n", "", "x", "5"),
            "x=1\r\n[A]\r\ny=2\r\n[]\r\nx=5\r\n"
        );
    }

    #[test]
    fn active_keys_take_priority_and_keep_their_line_endings() {
        let ini = "[A]\r\n;x=0\r\nX=1\nx=2";
        assert_eq!(set_key(ini, "A", "x", "7"), "[A]\r\n;x=0\r\nX=7\nx=2");
        assert_eq!(unset_key(ini, "A", "x", "9"), "[A]\r\n;x=0\r\n;x=9\n;x=9");
    }
}
