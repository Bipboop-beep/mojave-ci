//! What Windows' profile write takes out of a file: a key (`WritePrivateProfileStringA` with no
//! value) and a section (the same call with no key), as Windows does them (measured on scratch
//! files, 2026-11-16, `build43-scratch/measure/jip-cmds/files-measure`, `ini3-`, `ini4-` and
//! `ini5-2026-11-16.txt`; the tests hold every case). Plain functions on the file's text; the
//! game's import (`engine_platform::ini`) reads and writes the file.
//!
//! What Windows does, as these calls see a file:
//! - A line ends at CR LF, a lone CR or a lone LF (each one line end: `x=1\r\r\n` is the line
//!   `x=1` and a blank line).
//! - A line's first character after spaces and tabs makes it a heading (`[`: its name is the
//!   text up to the first `]` or the line's end, without surrounding spaces), a comment (`;`), a
//!   blank line (none), else an entry (with or without `=`; `#` starts no comment).
//! - Before a change Windows trims spaces, tabs and backspaces off the end of the file, then adds
//!   CR LF when it does not end with LF; it writes the file back when it changed it or added that
//!   line end (a trimmed blank last line alone leaves the file as it was).
//! - Only the first section of a name counts.
//! - A section that is the file's last and whose last line is blank reaches the end of the file;
//!   any other ends at its last entry's line end, or at its heading's when it has none.

use super::trim_spaces;

/// One line: where it starts, where its text ends (before the line end) and where the next
/// starts.
#[derive(Clone, Copy, Debug)]
struct Line {
    start: usize,
    text_end: usize,
    end: usize,
}

/// What a line is (its first character after spaces and tabs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Blank,
    Heading,
    Comment,
    Entry,
}

/// A space, a tab or a form feed: what Windows skips at a line's start (`\f[A]` is a heading,
/// `\fx=1` the key `x`: `files-measure/ini6-2026-11-16.txt`, `form feed ...`).
fn blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | 0x0c)
}

/// The lines of `text`, each line end CR LF, CR or LF.
fn lines(text: &[u8]) -> Vec<Line> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let start = at;
        while at < text.len() && text[at] != b'\r' && text[at] != b'\n' {
            at += 1;
        }
        let text_end = at;
        if at < text.len() {
            at += if text[at] == b'\r' && text.get(at + 1) == Some(&b'\n') {
                2
            } else {
                1
            };
        }
        out.push(Line {
            start,
            text_end,
            end: at,
        });
    }
    out
}

/// Where a line's text starts after spaces and tabs.
fn first(text: &[u8], l: Line) -> usize {
    (l.start..l.text_end)
        .find(|&i| !blank(text[i]))
        .unwrap_or(l.text_end)
}

fn kind(text: &[u8], l: Line) -> Kind {
    let at = first(text, l);
    // A line of blanks and backspaces is blank (`x=1\r\n\b` reads the one entry `x=1`: ini6,
    // `trailing backspace` and `trailing backspace line`).
    if text[at..l.text_end].iter().all(|&b| blank(b) || b == 0x08) {
        return Kind::Blank;
    }
    match text[at] {
        b'[' => Kind::Heading,
        b';' => Kind::Comment,
        _ => Kind::Entry,
    }
}

/// A heading's name: after `[`, up to the first `]` or the line's end, trimmed.
fn heading_name(text: &[u8], l: Line) -> &[u8] {
    let rest = &text[first(text, l) + 1..l.text_end];
    let name = rest.split(|&b| b == b']').next().unwrap_or(rest);
    trim_spaces(name)
}

/// The first section named `section` (without case or surrounding spaces): its heading's index
/// in `ls` and the index past its last line.
fn find_section(text: &[u8], ls: &[Line], section: &[u8]) -> Option<(usize, usize)> {
    let section = trim_spaces(section);
    let at = ls.iter().position(|&l| {
        kind(text, l) == Kind::Heading && heading_name(text, l).eq_ignore_ascii_case(section)
    })?;
    let end = ls[at + 1..]
        .iter()
        .position(|&l| kind(text, l) == Kind::Heading)
        .map_or(ls.len(), |n| at + 1 + n);
    Some((at, end))
}

/// The file as Windows holds it before a change: spaces, tabs and backspaces off its end, then
/// CR LF added when it does not end with LF (the flag: added, so the file is written back).
fn loaded(old: &[u8]) -> (Vec<u8>, bool) {
    let keep = old
        .iter()
        .rposition(|&b| !matches!(b, b' ' | b'\t' | 0x08))
        .map_or(0, |i| i + 1);
    let mut text = old[..keep].to_vec();
    let added = !text.is_empty() && text.last() != Some(&b'\n');
    if added {
        text.extend_from_slice(b"\r\n");
    }
    (text, added)
}

/// Where a section's lines end for a change: the end of the file when it is the last section and
/// the file's last line is blank; else the end of its last entry, else its heading's.
fn section_end(text: &[u8], ls: &[Line], (at, end): (usize, usize)) -> usize {
    if end == ls.len() && ls.last().is_some_and(|&l| kind(text, l) == Kind::Blank) {
        return text.len();
    }
    ls[at + 1..end]
        .iter()
        .rev()
        .find(|&&l| kind(text, l) == Kind::Entry)
        .map_or(ls[at].end, |l| l.end)
}

/// An entry with `=`.
fn key_line(text: &[u8], l: Line) -> bool {
    kind(text, l) == Kind::Entry && text[l.start..l.text_end].contains(&b'=')
}

/// `text` after `WritePrivateProfileStringA(section, key, NULL)`: the first entry `key=...` of the
/// section (keys compared as reads do) taken out from its first character after spaces and tabs
/// through its line end (the spaces before it stay). `None`: Windows leaves the file as it was
/// (no such key, or an empty key name, and nothing to add at the end).
pub fn removed_key(old: &[u8], section: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    let (text, added) = loaded(old);
    let key = trim_spaces(key);
    let ls = lines(&text);
    let found = (!key.is_empty())
        .then(|| find_section(&text, &ls, section))
        .flatten()
        .and_then(|(at, end)| {
            ls[at + 1..end].iter().copied().find(|&l| {
                let line = &text[l.start..l.text_end];
                key_line(&text, l)
                    && line
                        .iter()
                        .position(|&b| b == b'=')
                        .is_some_and(|eq| trim_spaces(&line[..eq]).eq_ignore_ascii_case(key))
            })
        });
    match found {
        Some(l) => Some([&text[..first(&text, l)], &text[l.end..]].concat()),
        None => added.then_some(text),
    }
}

/// `text` after `WritePrivateProfileStringA(section, NULL, NULL)` (Windows' other profile write,
/// `WritePrivateProfileStructA`, does the same): the section taken out from its heading's `[`
/// through its last entry's line end (comments and blank lines after it stay, unless the
/// section reaches the end of the file). `None`: Windows leaves the file as it was.
pub fn removed_section(old: &[u8], section: &[u8]) -> Option<Vec<u8>> {
    let (text, added) = loaded(old);
    let ls = lines(&text);
    match find_section(&text, &ls, section) {
        Some(found) => {
            let from = first(&text, ls[found.0]);
            let to = section_end(&text, &ls, found);
            Some([&text[..from], &text[to..]].concat())
        }
        None => added.then_some(text),
    }
}

#[cfg(test)]
#[path = "mod_files_sections_tests.rs"]
mod tests;
