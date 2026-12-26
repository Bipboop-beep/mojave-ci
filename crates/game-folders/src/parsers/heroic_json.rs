//! Decode strings for a requested Heroic JSON field, skipping malformed values.

/// Four hex digits at the front of `chars`, taken only when they are there: otherwise nothing is
/// taken (a broken escape never swallows the value's closing quote).
fn hex4(chars: &mut std::str::Chars<'_>) -> Option<u32> {
    let mut ahead = chars.clone();
    let mut code = 0;
    for _ in 0..4 {
        code = code * 16 + ahead.next()?.to_digit(16)?;
    }
    *chars = ahead;
    Some(code)
}

/// Every string value of `field` in a JSON text (`"field": "value"`), its escapes decoded
/// (`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t` and `\uXXXX` with surrogate pairs, as Python's
/// json module writes a non-ASCII home folder). A value with a broken escape is left out.
pub fn json_strings(text: &str, field: &str) -> Vec<String> {
    let needle = format!("\"{field}\"");
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(&needle) {
        rest = &rest[at + needle.len()..];
        let Some(after) = rest.trim_start().strip_prefix(':') else {
            continue;
        };
        let Some(after) = after.trim_start().strip_prefix('"') else {
            continue;
        };
        let mut value = String::new();
        let mut chars = after.chars();
        let mut ok = true;
        let mut closed = false;
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    closed = true;
                    break;
                }
                '\\' => match chars.next() {
                    Some('n') => value.push('\n'),
                    Some('t') => value.push('\t'),
                    Some('r') => value.push('\r'),
                    Some('b') => value.push('\u{8}'),
                    Some('f') => value.push('\u{c}'),
                    Some('u') => {
                        let Some(high) = hex4(&mut chars) else {
                            ok = false;
                            continue;
                        };
                        let code = if (0xd800..0xdc00).contains(&high) {
                            // The low half's `\u` and digits, taken only when all are there.
                            let mut ahead = chars.clone();
                            let low = (ahead.next() == Some('\\') && ahead.next() == Some('u'))
                                .then(|| hex4(&mut ahead))
                                .flatten();
                            if low.is_some() {
                                chars = ahead;
                            }
                            match low {
                                Some(low) if (0xdc00..0xe000).contains(&low) => {
                                    0x10000 + ((high - 0xd800) << 10) + (low - 0xdc00)
                                }
                                _ => {
                                    ok = false;
                                    continue;
                                }
                            }
                        } else {
                            high
                        };
                        match char::from_u32(code) {
                            Some(c) => value.push(c),
                            None => ok = false,
                        }
                    }
                    Some(other) => value.push(other),
                    None => break,
                },
                other => value.push(other),
            }
        }
        if !closed {
            break;
        }
        rest = chars.as_str();
        if ok {
            out.push(value);
        }
    }
    out
}
