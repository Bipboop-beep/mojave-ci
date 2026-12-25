//! Terminal text wrapping, prompts, and input parsing.

use std::io::{BufRead, Write};

/// The most bytes of one typed line kept (the rest of a longer line is read and dropped).
pub(crate) const MAX_LINE: usize = 4096;
/// The width the text is wrapped to: an 80-column window with room to spare.
pub(crate) const WIDTH: usize = 78;

pub(crate) type Out<'a> = &'a mut dyn Write;

/// Whether a line is a path on its own (`C:\...`, `\\server\...`, `/...`, `~/...`): never wrapped,
/// so it can be copied whole, spaces and all.
pub(crate) fn path_line(line: &str) -> bool {
    let t = line.trim_start().as_bytes();
    t.starts_with(b"/")
        || t.starts_with(b"\\\\")
        || t.starts_with(b"~/")
        || (t.len() >= 3
            && t[0].is_ascii_alphabetic()
            && t[1] == b':'
            && matches!(t[2], b'\\' | b'/'))
}

/// `text` wrapped at [`WIDTH`] columns on spaces: each line keeps its own indent and its
/// continuation lines are indented four more (a hanging indent). A word longer than the width
/// stays whole, and a line that is a path ([`path_line`]) is never wrapped: every message puts a
/// path on a line of its own.
pub(crate) fn wrap(text: &str) -> String {
    let mut out = String::new();
    for line in text.split('\n') {
        if path_line(line) {
            out.push_str(line.trim_end());
            out.push('\n');
            continue;
        }
        let indent = line.len() - line.trim_start_matches(' ').len();
        let hang = indent + 4;
        let mut current = " ".repeat(indent);
        let mut width = indent;
        let mut empty = true;
        for word in line.split(' ').filter(|w| !w.is_empty()) {
            let length = word.chars().count();
            if !empty && width + 1 + length > WIDTH {
                out.push_str(&current);
                out.push('\n');
                current = " ".repeat(hang);
                width = hang;
                empty = true;
            }
            if !empty {
                current.push(' ');
                width += 1;
            }
            current.push_str(word);
            width += length;
            empty = false;
        }
        out.push_str(current.trim_end());
        out.push('\n');
    }
    out
}

/// Writes `text` wrapped ([`wrap`]).
pub(crate) fn say(out: Out, text: &str) -> std::io::Result<()> {
    write!(out, "{}", wrap(text))
}

/// One typed line, trimmed, at most [`MAX_LINE`] bytes kept; bytes that are not UTF-8 become
/// U+FFFD (a typo like any other, answered and asked again). `None` when the input ended.
pub(crate) fn read_answer(input: &mut dyn BufRead) -> std::io::Result<Option<String>> {
    let mut kept = Vec::new();
    let mut any = false;
    loop {
        let buffer = match input.fill_buf() {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if buffer.is_empty() {
            break;
        }
        any = true;
        let (part, ended) = match buffer.iter().position(|&b| b == b'\n') {
            Some(i) => (&buffer[..=i], true),
            None => (buffer, false),
        };
        let room = MAX_LINE.saturating_sub(kept.len());
        kept.extend_from_slice(&part[..part.len().min(room)]);
        let used = part.len();
        input.consume(used);
        if ended {
            break;
        }
    }
    if !any {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(&kept).trim().to_owned()))
}

/// Asks `question` and reads the answer ([`read_answer`]); `None` when the input ended (taken as
/// stopping, everywhere).
pub(crate) fn ask(
    input: &mut dyn BufRead,
    out: Out,
    question: &str,
) -> std::io::Result<Option<String>> {
    say(out, question)?;
    write!(out, "> ")?;
    out.flush()?;
    let answer = read_answer(input)?;
    if answer.is_none() {
        writeln!(out)?;
    }
    Ok(answer)
}

/// Numbers typed with spaces or commas between them, each from 1 to `count`, as indices from 0;
/// `Err` with what to type when one is not.
pub(crate) fn numbers(text: &str, count: usize) -> Result<Vec<usize>, String> {
    let mut out = Vec::new();
    for word in text.split([' ', ',']).filter(|w| !w.is_empty()) {
        match word.parse::<usize>() {
            Ok(n) if (1..=count).contains(&n) => out.push(n - 1),
            _ => {
                return Err(format!(
                    "\"{word}\" is not one of the numbers shown. Type a number from 1 to {count}."
                ))
            }
        }
    }
    Ok(out)
}

/// A size as a player reads it: bytes, KB, MB or GB (1,024 each, as Windows shows them).
pub(crate) fn size_text(bytes: u64) -> String {
    const KB: u64 = 1 << 10;
    const MB: u64 = 1 << 20;
    const GB: u64 = 1 << 30;
    match bytes {
        b if b < KB => format!("{b} bytes"),
        b if b < MB => format!("{:.1} KB", b as f64 / KB as f64),
        b if b < GB => format!("{:.1} MB", b as f64 / MB as f64),
        b => format!("{:.1} GB", b as f64 / GB as f64),
    }
}
