//! Hide save names and character directories without consuming adjacent path components.

use super::{ends_path, is_name_char, is_separator, same, starts_other, Unit, BACKSLASH};

/// The length of a save file's extension at `text[i..]` (`.fos`, `.nvse`, any case, not part of
/// a longer word), if one is there.
fn save_extension(text: &[char], i: usize) -> Option<usize> {
    [".fos", ".nvse"].iter().find_map(|ext| {
        let n = ext.chars().count();
        let here = text.len() - i >= n && ext.chars().zip(&text[i..]).all(|(a, &b)| same(a, b));
        (here && !text.get(i + n).is_some_and(|c| c.is_alphanumeric())).then_some(n)
    })
}

/// save_out's word before a save's name (`NV_SAVE_OUT: copied <name>`).
const COPIED: [char; 7] = [' ', 'c', 'o', 'p', 'i', 'e', 'd'];

/// Where the save name ending at `ext` starts (not before `from`): a quoted name after the quote
/// that opens it; else after a separator, a double quote, a tab, `<`, `>` or `|`, after `: `, `= `
/// or `copied ` (save_out's `NV_SAVE_OUT: copied <name>`), else at `from`. Save names have
/// spaces in them, and a character's name can have an apostrophe or brackets.
fn save_start(text: &[char], ext: usize, from: usize) -> usize {
    // Quoted (`"Jo Hero: run.fos"`): from the quote that opens it.
    let closing = text.get(
        ext + text[ext..]
            .iter()
            .take_while(|c| c.is_alphanumeric() || **c == '.')
            .count(),
    );
    if let Some(&q) = closing.filter(|&&q| q == '"' || q == '\'') {
        // The quote that opens it starts a word (an apostrophe inside the name does not), and is
        // not escaped (`{:?}` prints a name's own `"` as `\"`).
        let opens = |p: usize| {
            text[p] == q
                && (p == from || !(text[p - 1].is_alphanumeric() || text[p - 1] == BACKSLASH))
        };
        if let Some(open) = (from..ext).rev().find(|&p| opens(p)) {
            return open + 1;
        }
    }
    let mut s = ext;
    while s > from {
        let c = text[s - 1];
        if is_separator(c) || matches!(c, '"' | '`' | '\t' | '\n' | '<' | '>' | '|') {
            break;
        }
        if c == ' ' && s >= 2 {
            let head = &text[..s - 1];
            if matches!(head.last(), Some(':' | '=')) || head.ends_with(&COPIED) {
                break;
            }
        }
        s -= 1;
    }
    // Spaces before the name are the line's, and so are a list's comma and a bracket the name
    // does not close (`(Save 3   Jo Hero.fos, SAVE 3   JO HERO.fos)`).
    loop {
        let unclosed = matches!(text.get(s), Some('(' | '['))
            && !text[s..ext].iter().any(|&c| c == ')' || c == ']');
        if s < ext && (matches!(text[s], ' ' | ',' | ';') || unclosed) {
            s += 1;
        } else {
            break;
        }
    }
    s
}

/// Save names in a run: `<save>` and the extension. A folder of its own under `Saves` (the
/// game's `SLocalSavePath=Saves\<character>\`) is the character's name too: `<save>` as well.
pub(super) fn save_names(text: &[char], in_path: &[bool], _: Option<char>) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut from = 0;
    // A name starts after the last one's extension at the earliest (and the walk back is short).
    let mut bound = 0;
    let mut i = 0;
    while i < text.len() {
        let Some(n) = save_extension(text, i) else {
            i += 1;
            continue;
        };
        let start = save_start(text, i, bound);
        if start < i {
            let folder = character_folder(text, bound, start);
            let keep_to = folder.map_or(start, |(f, _)| f);
            out.extend((from..keep_to).map(|k| Unit::Char(text[k], in_path[k])));
            if let Some((_, end)) = folder {
                out.push(Unit::Mark("<save>"));
                out.extend((end..start).map(|k| Unit::Char(text[k], in_path[k])));
            }
            out.push(Unit::Mark("<save>"));
            from = i;
        }
        i += n;
        bound = i;
    }
    out.extend((from..text.len()).map(|k| Unit::Char(text[k], in_path[k])));
    out
}

/// The folder a save's name at `start` is in, when it is a folder of its own under `Saves`: its
/// start and end in `text` (at or after `from`).
fn character_folder(text: &[char], from: usize, start: usize) -> Option<(usize, usize)> {
    // A run of separators counts as one (Rust's `{:?}` and JSON double them).
    let back = |mut k: usize| {
        while k > from && is_separator(text[k - 1]) {
            k -= 1;
        }
        k
    };
    let end = back(start);
    if end == start {
        return None;
    }
    let begin = from + text[from..end].iter().rposition(|&c| is_separator(c))? + 1;
    let parent_end = back(begin);
    let parent_begin = from
        + text[from..parent_end]
            .iter()
            .rposition(|&c| is_separator(c))
            .map_or(0, |p| p + 1);
    let parent: String = text[parent_begin..parent_end].iter().collect();
    (parent.eq_ignore_ascii_case("saves") && begin < end).then_some((begin, end))
}

/// A known folder's rest with a character's own save folder (`Saves\<character>\...`) as
/// `<save>`: below the home folder, before its rest is cut to its last two parts (the folder at
/// the rest's end is [`character_folders`]').
pub(super) fn character_folder_in(part: &[char]) -> Vec<char> {
    let mut parts: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < part.len() {
        while i < part.len() && is_separator(part[i]) {
            i += 1;
        }
        let s = i;
        while i < part.len() && !is_separator(part[i]) {
            i += 1;
        }
        if i > s {
            parts.push((s, i));
        }
    }
    let saves = (0..parts.len()).find(|&k| {
        let (s, e) = parts[k];
        k + 2 < parts.len() && is_saves(&part[s..e])
    });
    let Some(k) = saves else {
        return part.to_vec();
    };
    let (s, e) = parts[k + 1];
    let mut out = part[..s].to_vec();
    out.extend("<save>".chars());
    out.extend_from_slice(&part[e..]);
    out
}

/// Whether a path's part is the game's `Saves` folder (any case).
fn is_saves(part: &[char]) -> bool {
    part.iter()
        .collect::<String>()
        .eq_ignore_ascii_case("saves")
}

/// A character's own save folder where it ends a path, right after its `Saves` (a save in it is
/// `<save>` already: [`save_names`]; one in the middle of a path goes with the path's cut), as
/// the host's `files: <folder> holds ...` lines print it on Linux and macOS: `<save>`, its name
/// up to ` holds `, `: `, `, `, `; `, a quote, another path or address, ` (in ` or the line's end
/// (a name has spaces).
pub(super) fn character_folders(
    text: &[char],
    in_path: &[bool],
    before: Option<char>,
) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let prev = if i == 0 { before } else { Some(text[i - 1]) };
        let saves = prev.is_none_or(|c| is_separator(c) || !is_name_char(c))
            && text.len() - i > 5
            && is_saves(&text[i..i + 5])
            && is_separator(text[i + 5]);
        // The path's own separators: those of the word that holds this `Saves`.
        let own = || -> Vec<char> {
            let from = text[..i]
                .iter()
                .rposition(|c| c.is_whitespace())
                .map_or(0, |p| p + 1);
            [BACKSLASH, '/']
                .into_iter()
                .filter(|s| text[from..=i + 5].contains(s))
                .collect()
        };
        let found = saves
            .then(|| folder_at_end(text, i + 5, &own(), false))
            .flatten();
        let Some((s, end)) = found else {
            out.push(Unit::Char(text[i], in_path[i]));
            i += 1;
            continue;
        };
        out.extend((i..s).map(|k| Unit::Char(text[k], in_path[k])));
        out.push(Unit::Mark("<save>"));
        i = end;
    }
    out
}

/// The folder name after the separators at `text[at..]` when it ends its path: its start and
/// end ([`character_folders`]' end rules); none when more of the path follows it, or it names
/// nothing (`Saves\*`, `Saves\.`). `own` holds the path's own separators (a later word with
/// only another kind is the line's: `Saves\Jo Hero 3/4 done`); `nested` when it is the folder
/// after a later `Saves` of the same name's.
fn folder_at_end(text: &[char], at: usize, own: &[char], nested: bool) -> Option<(usize, usize)> {
    let s = at + text[at..].iter().take_while(|&&c| is_separator(c)).count();
    // `Saves\ folder`: no name right after it.
    if text.get(s).is_none_or(|c| c.is_whitespace()) {
        return None;
    }
    let next_is = |k: usize, word: &str| {
        let w: Vec<char> = word.chars().collect();
        text[k..].starts_with(&w)
    };
    // Another character's folder where it ends its own path (`..., Saves/Benny and Saves/Jo
    // Hero holds ...`); not a folder named `Old Saves` with more of the path after it.
    let saves_next = |k: usize| {
        !nested
            && text.len() - k > 5
            && is_saves(&text[k..k + 5])
            && is_separator(text[k + 5])
            && folder_at_end(text, k + 5, own, true).is_some()
    };
    // A later word with a separator, but none of the path's own kind.
    let foreign = |k: usize| {
        let word = text[k..].iter().take_while(|c| !c.is_whitespace());
        let seps: Vec<char> = word.filter(|&&c| is_separator(c)).copied().collect();
        !seps.is_empty() && !seps.iter().any(|c| own.contains(c))
    };
    let mut end = s;
    while end < text.len() {
        let c = text[end];
        // A space inside the name goes on (`Saves\Jo Hero\Private`: the separator then says
        // whether the path goes on); another path's start, an address, ` holds ` or a word
        // with only another kind of separator end it.
        let other = c == ' '
            && (next_is(end, " holds ")
                || starts_other(text, end + 1)
                || saves_next(end + 1)
                || foreign(end + 1));
        if is_separator(c)
            || (ends_path(c) && !matches!(c, ' ' | '\''))
            || (matches!(c, ':' | ',' | ';') && text.get(end + 1) == Some(&' '))
            || other
        {
            break;
        }
        end += 1;
    }
    // Spaces before what ends it are the line's.
    while end > s && text[end - 1] == ' ' {
        end -= 1;
    }
    // More of the path after it: not where it ends.
    let past = end + text[end..].iter().take_while(|&&c| is_separator(c)).count();
    let more = past > end && text.get(past).is_some_and(|&c| !ends_path(c));
    let names = text[s..end].iter().any(|c| c.is_alphanumeric());
    (names && !more).then_some((s, end))
}
