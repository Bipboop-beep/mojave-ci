//! Parsers for Steam `.vdf`/`.acf`, Heroic `.json`, and Lutris `.yml` files.

use std::path::PathBuf;

/// A token of a Steam `.vdf` or `.acf` file.
#[derive(Debug, PartialEq)]
enum Token {
    Text(String),
    Open,
    Close,
}

/// The tokens of a `.vdf`: quoted strings (`\\` and `\"` read as `\` and `"`), `{` and `}`;
/// `//` comments and anything else skipped. An unterminated string ends the text.
fn vdf_tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => out.push(Token::Open),
            '}' => out.push(Token::Close),
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '"' => {
                let mut s = String::new();
                let mut closed = false;
                while let Some(c) = chars.next() {
                    match c {
                        '"' => {
                            closed = true;
                            break;
                        }
                        '\\' => {
                            if let Some(next) = chars.next() {
                                s.push(next);
                            }
                        }
                        other => s.push(other),
                    }
                }
                if !closed {
                    break;
                }
                out.push(Token::Text(s));
            }
            _ => {}
        }
    }
    out
}

/// The `"key" "value"` pairs of a `.vdf`, read by position (a key, then its value or its block),
/// each with the depth of its block (the top-level object's own pairs are depth 1).
pub fn vdf_pairs(text: &str) -> Vec<(usize, String, String)> {
    let tokens = vdf_tokens(text);
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut at = 0;
    while at < tokens.len() {
        match &tokens[at] {
            Token::Text(key) => match tokens.get(at + 1) {
                Some(Token::Text(value)) => {
                    out.push((depth, key.clone(), value.clone()));
                    at += 2;
                }
                Some(Token::Open) => {
                    depth += 1;
                    at += 2;
                }
                _ => at += 1,
            },
            Token::Open => {
                depth += 1;
                at += 1;
            }
            Token::Close => {
                depth = depth.saturating_sub(1);
                at += 1;
            }
        }
    }
    out
}

/// The value of each `key` pair in a `.vdf`, any case, read by position.
pub fn vdf_values(text: &str, key: &str) -> Vec<String> {
    vdf_pairs(text)
        .into_iter()
        .filter(|(_, k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, _, v)| v)
        .collect()
}

/// The libraries a `libraryfolders.vdf` lists: each `"path"` value (the format since 2021) and each
/// numbered pair right under the top-level object (`"1" "/mnt/games/SteamLibrary"`, the older
/// format). Only full paths.
pub fn library_paths(text: &str) -> Vec<PathBuf> {
    vdf_pairs(text)
        .into_iter()
        .filter(|(depth, key, _)| {
            key.eq_ignore_ascii_case("path")
                || (*depth == 1 && !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(|(_, _, value)| PathBuf::from(value))
        .filter(|p| p.has_root())
        .collect()
}

mod heroic_json;
pub use heroic_json::json_strings;

/// A YAML double-quoted scalar's text after its opening quote (several lines joined with `\n`):
/// the value (every escape YAML has decoded: `\\ \" \/ \  \n \t \r \0 \a \b \e \f \v \N \_ \L \P
/// \xNN \uNNNN \UNNNNNNNN`, the ones PyYAML writes included, a line break folded to a space, one
/// ending in `\` joined without one), or `None` when it never closes or an escape is broken or
/// unknown.
fn yaml_double_quoted(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\n' => {
                while chars.peek().is_some_and(|c| *c == ' ' || *c == '\t') {
                    chars.next();
                }
                out.push(' ');
            }
            '\\' => {
                fn code(
                    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
                    n: usize,
                ) -> Option<char> {
                    let digits: String = chars.take(n).collect();
                    if digits.len() != n {
                        return None;
                    }
                    u32::from_str_radix(&digits, 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                match chars.next()? {
                    'n' => out.push('\n'),
                    't' | '\t' => out.push('\t'),
                    'r' => out.push('\r'),
                    '0' => out.push('\0'),
                    'a' => out.push('\u{7}'),
                    'b' => out.push('\u{8}'),
                    'e' => out.push('\u{1b}'),
                    'f' => out.push('\u{c}'),
                    'v' => out.push('\u{b}'),
                    'N' => out.push('\u{85}'),
                    '_' => out.push('\u{a0}'),
                    'L' => out.push('\u{2028}'),
                    'P' => out.push('\u{2029}'),
                    'x' => out.push(code(&mut chars, 2)?),
                    'u' => out.push(code(&mut chars, 4)?),
                    'U' => out.push(code(&mut chars, 8)?),
                    '\n' => {
                        while chars.peek().is_some_and(|c| *c == ' ' || *c == '\t') {
                            chars.next();
                        }
                    }
                    other @ (' ' | '"' | '/' | '\\') => out.push(other),
                    // Not an escape YAML has: the value is broken.
                    _ => return None,
                }
            }
            other => out.push(other),
        }
    }
    None
}

/// The value of each `key:` of a YAML text (Lutris's game files): a plain value with the lines
/// after it that are indented deeper folded on with spaces (PyYAML's folding of long values), a
/// single-quoted one (`''` read as `'`), or a double-quoted one with its escapes decoded (PyYAML
/// writes a non-ASCII home folder as `\xF6` and the like), over as many lines as it takes.
pub fn yaml_values(text: &str, key: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    fn indent(line: &str) -> usize {
        line.len() - line.trim_start().len()
    }
    let mut out = Vec::new();
    for (i, &line) in lines.iter().enumerate() {
        let Some(value) = line
            .trim_start()
            .strip_prefix(key)
            .and_then(|r| r.strip_prefix(':'))
        else {
            continue;
        };
        let value = value.trim();
        let deeper: Vec<&str> = lines[i + 1..]
            .iter()
            .copied()
            .take_while(|l: &&str| !l.trim().is_empty() && indent(l) > indent(line))
            .map(str::trim)
            .collect();
        let found = if let Some(quoted) = value.strip_prefix('"') {
            let all = std::iter::once(quoted)
                .chain(deeper.iter().copied())
                .collect::<Vec<_>>()
                .join("\n");
            yaml_double_quoted(&all)
        } else if let Some(quoted) = value.strip_prefix('\'') {
            let all = std::iter::once(quoted)
                .chain(deeper.iter().copied())
                .collect::<Vec<_>>()
                .join(" ");
            let mut s = String::new();
            let mut chars = all.chars().peekable();
            let mut closed = None;
            while let Some(c) = chars.next() {
                if c == '\'' {
                    if chars.peek() == Some(&'\'') {
                        chars.next();
                        s.push('\'');
                    } else {
                        closed = Some(s.clone());
                        break;
                    }
                } else {
                    s.push(c);
                }
            }
            closed
        } else {
            let mut s = value.to_string();
            for more in &deeper {
                s.push(' ');
                s.push_str(more);
            }
            Some(s)
        };
        if let Some(found) = found.filter(|f| !f.is_empty()) {
            out.push(found);
        }
    }
    out
}
