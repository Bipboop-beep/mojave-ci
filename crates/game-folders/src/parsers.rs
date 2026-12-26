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

mod lutris_yaml;
pub use lutris_yaml::yaml_values;
