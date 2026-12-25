//! The text rules of Windows' profile (INI) calls, as plain functions: [`ini_value`]
//! (`GetPrivateProfileStringA`'s reading), [`written_profile`] (`WritePrivateProfileStringA`'s
//! writing), [`removed_key`] and [`removed_section`] (the same call without a value or a key) and
//! [`text`] (how the calls see a file's encoding), all measured on scratch files. The platform
//! layer's profile imports (`engine_platform::ini`) apply them to the game's files, and the host
//! reads nv-rs's own keys in `Fallout.ini` by them (`host::game_ini`).

/// Windows' error code for what the profile rules were not measured on (winerror.h).
pub const ERROR_NOT_SUPPORTED: u32 = 50;

/// ASCII white space taken off both ends.
pub fn trim_spaces(s: &[u8]) -> &[u8] {
    let start = s
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(s.len());
    let end = s
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map_or(start, |i| i + 1);
    &s[start..end.max(start)]
}

/// The value of `key` in section `section` of the INI text `text` (names compared without case,
/// spaces around names and values trimmed, one pair of the same surrounding quotes, single or
/// double, taken off), as
/// `GetPrivateProfileStringA` finds it: only in the first section of that name, as Windows reads
/// a file with a repeated section name (measured on scratch files, 2026-11-09; the platform's
/// `ini.rs` tests hold the answers). A comment after a value is part of it (`350\t;note` reads
/// `350\t;note`, measured 2026-11-16). A line ends at LF or at CR, alone or together
/// (`[A]\rx=1\ry=2\r` reads y as 2: `jip-cmds/files-measure/ini4-2026-11-16.txt`, `STRING cr
/// only`; `ini5-...`, `SECTION cr cr lf` and `lf cr`).
pub fn ini_value(text: &[u8], section: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    // The arguments' own spaces go too (` A `/` x ` find `[A]` and `x`:
    // `jip-cmds/files-measure/ini6-2026-11-16.txt`, `STRING spaced ...`).
    let (section, key) = (trim_spaces(section), trim_spaces(key));
    let mut inside = false;
    for line in text.split(|&b| b == b'\n' || b == b'\r') {
        let line = trim_spaces(line);
        if let Some(rest) = line.strip_prefix(b"[") {
            // The first section of the name ends here: Windows reads no later one.
            if inside {
                return None;
            }
            let name = rest.split(|&b| b == b']').next().unwrap_or(rest);
            inside = trim_spaces(name).eq_ignore_ascii_case(section);
            continue;
        }
        if !inside {
            continue;
        }
        let Some(at) = line.iter().position(|&b| b == b'=') else {
            continue;
        };
        if trim_spaces(&line[..at]).eq_ignore_ascii_case(key) {
            let value = trim_spaces(&line[at + 1..]);
            // One pair of the same quote, single or double, taken off (measured 2026-11-16,
            // `ini3-2026-11-16.txt`): `"1"` and `'1'` read 1, `""` reads nothing, a lone `"` or
            // `"1'` stays, `"a"b"` reads `a"b`, `"1" ;c` stays whole.
            let value = match value {
                [q @ (b'"' | b'\x27'), middle @ .., last] if q == last => middle,
                _ => value,
            };
            return Some(value.to_vec());
        }
    }
    None
}

/// What Windows ends every line it writes with, and a last line that had none (not blank).
const CRLF: &[u8] = b"\r\n";

/// A byte a write trims off the end of the file before it splits it into lines (measured: a
/// space, a tab, a backspace; a CR is kept). So a last line with no end loses its trailing
/// blanks, and is dropped when nothing else is left.
fn blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | 0x08)
}

/// `text` as Windows' profile writer splits it into lines: each line's bytes and the bytes that
/// ended it. An LF ends a line (a CR right before it stays in the line, so a CR LF file is
/// written back as it was); a CR followed by any other byte ends a line too; a CR at the very
/// end does not (`ini-measure/ini-cr-2026-11-16.txt`: `[A]\rx=1\ry=2\r` with x=5 is
/// `[A]\rx=5\ry=2\r\r\n`; `jip-cmds/files-measure/ini4-2026-11-16.txt` and `ini5-...`, the same
/// lines through Windows' other profile writes; `x=1\r\r\ny=2` and `\n\ry=2` keep the extra line).
fn profile_lines(text: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut lines = Vec::new();
    let mut start = 0;
    for (i, &b) in text.iter().enumerate() {
        let ends = match b {
            b'\n' => true,
            b'\r' => text.get(i + 1).is_some_and(|&next| next != b'\n'),
            _ => false,
        };
        if ends {
            lines.push((&text[start..i], &text[i..=i]));
            start = i + 1;
        }
    }
    if start < text.len() {
        lines.push((&text[start..], &[][..]));
    }
    lines
}

/// The text of an INI file after `WritePrivateProfileStringA(section, key, value)`, as Windows
/// writes it (measured on scratch files, 2026-11-16, `build43-scratch/measure/mcm/ini-measure`,
/// `ini-2026-11-16.txt` and `ini2-2026-11-16.txt`):
/// - lines end at LF, or at a CR not followed by LF ([`profile_lines`]); each line the file had
///   keeps its bytes and its end (an LF-only or CR-only file stays so); spaces, tabs and
///   backspaces at the very end of the file are dropped first, and a last line with no end then
///   gets CR LF (a new file MCM made as one backspace byte becomes the section alone; `x=1  `
///   becomes `x=1` CR LF; `x=1\r ` becomes `x=1\r` CR LF: `ini-measure/ini-cr-2026-11-16.txt`,
///   and `jip-cmds/files-measure/ini5-2026-11-16.txt`, the `trailing spaces no eol` cases);
/// - the section is the first heading (`[name]`, the text up to the first `]`) whose name matches
///   without case or surrounding spaces; only that one is looked in;
/// - in it, the first line `key=...` whose key matches the same way (lines starting with `;` are
///   not keys) keeps everything up to `=`, then the new value, then the white space (spaces, tabs,
///   CR) that ended the old value; the old value's leading blanks and a comment after it go;
/// - a new key goes right after the section's last key line (after its heading when it has none),
///   before comments, other lines and blank lines, as `key=value` CR LF; but in the file's last
///   section, when the file's last line (after the trim above) is blank, at the very end, after
///   the blank lines (measured 2026-11-22 with the call, `build43-scratch/measure/player-bugs/
///   ini-write`; the removals' `sections::section_end` has the same rule);
/// - a new section goes at the end, `[section]` CR LF `key=value` CR LF, with no blank line;
/// - names are written without the spaces around them, the value as given.
pub fn written_profile(old: &[u8], section: &[u8], key: &[u8], value: &[u8]) -> Vec<u8> {
    // Blanks at the very end go before the text is split (`x=1\r ` is `x=1\r`, whose CR then
    // ends no line).
    let kept = old.iter().rposition(|&b| !blank(b)).map_or(0, |p| p + 1);
    let lines = profile_lines(&old[..kept]);
    let (section_name, key_name) = (trim_spaces(section), trim_spaces(key));
    let mut heading: Option<usize> = None;
    let mut last_key: Option<usize> = None;
    let mut replace: Option<(usize, usize)> = None;
    // The section ends at a later heading (else at the end of the file).
    let mut ended = false;
    for (i, &(line, _)) in lines.iter().enumerate() {
        let t = trim_spaces(line);
        if let Some(name) = t.strip_prefix(b"[") {
            if heading.is_some() {
                ended = true;
                break;
            }
            let name = name.split(|&b| b == b']').next().unwrap_or(name);
            if trim_spaces(name).eq_ignore_ascii_case(section_name) {
                heading = Some(i);
            }
            continue;
        }
        if heading.is_none() || t.first() == Some(&b';') {
            continue;
        }
        if let Some(eq) = line.iter().position(|&b| b == b'=') {
            if trim_spaces(&line[..eq]).eq_ignore_ascii_case(key_name) {
                replace = Some((i, eq));
                break;
            }
            last_key = Some(i);
        }
    }
    // The file's last section, the file's last line blank: a new key at the very end.
    let at_end = heading.is_some()
        && !ended
        && lines
            .last()
            .is_some_and(|&(line, _)| trim_spaces(line).is_empty());
    // A new key and a new heading are written without spaces around their names (` w `=v writes
    // `w=v`, ` C ` writes `[C]`: `jip-cmds/files-measure/ini6-2026-11-16.txt`, `spaced ... new`).
    let new_line: Vec<u8> = [key_name, b"=", value].concat();
    let mut out = Vec::with_capacity(old.len() + new_line.len() + section.len() + 8);
    let push = |out: &mut Vec<u8>, line: &[u8], ended: &[u8]| {
        out.extend_from_slice(line);
        out.extend_from_slice(if ended.is_empty() { CRLF } else { ended });
    };
    for (i, &(line, ended)) in lines.iter().enumerate() {
        match replace {
            Some((at, eq)) if at == i => {
                let old_value = &line[eq + 1..];
                let end = old_value
                    .iter()
                    .rposition(|&b| !matches!(b, b' ' | b'\t' | b'\r'))
                    .map_or(0, |p| p + 1);
                let mut changed = line[..eq + 1].to_vec();
                changed.extend_from_slice(value);
                changed.extend_from_slice(&old_value[end..]);
                push(&mut out, &changed, ended);
            }
            _ => push(&mut out, line, ended),
        }
        if replace.is_none() && !at_end && heading.is_some() && last_key.or(heading) == Some(i) {
            out.extend_from_slice(&new_line);
            out.extend_from_slice(CRLF);
        }
    }
    if replace.is_none() && at_end {
        out.extend_from_slice(&new_line);
        out.extend_from_slice(CRLF);
    }
    if heading.is_none() {
        out.push(b'[');
        out.extend_from_slice(section_name);
        out.push(b']');
        out.extend_from_slice(CRLF);
        out.extend_from_slice(&new_line);
        out.extend_from_slice(CRLF);
    }
    out
}

#[path = "mod_files_text.rs"]
pub mod text;

#[path = "mod_files_sections.rs"]
mod sections;
pub use sections::{removed_key, removed_section};

#[cfg(test)]
#[path = "mod_files_tests.rs"]
mod tests;
