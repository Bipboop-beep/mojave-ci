//! Holds `scripts/check` to a real lexer. It names the game code by the code of its Rust files:
//! without comments, without the amount of whitespace and without the items under
//! `#[cfg(test)]`. A change of real code that it left out would pass without a comparison with
//! the original, and it reads Rust with regular expressions. So here `proc-macro2` lexes every
//! Rust file of the game code and what `scripts/check --code-text` makes of it, and the tokens
//! must be the same but for what the rule takes out, which this test finds on its own, on the
//! token trees. Files made by hand and files put together from awkward pieces go the same way.
//! What an item under `#[cfg(test)]` is, the test says a second time, by the same reading of Rust
//! as the script: it shows that the script keeps to that rule on real tokens, not that the rule
//! itself is right.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::str::FromStr;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `scripts/check` with Python, in the repository's root.
fn check(argument: &[&str]) -> Command {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let mut command = Command::new(python);
    command
        .arg("scripts/check")
        .args(argument)
        .current_dir(root());
    command
}

/// What `scripts/check --code-text` makes of each file: its code, or `None` when the file counts
/// by its bytes. `each` gets them one by one.
fn code_texts(paths: &[PathBuf], mut each: impl FnMut(&Path, Option<String>)) {
    let mut child = check(&["--code-text"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("scripts/check needs Python");
    let mut input = child.stdin.take().unwrap();
    for path in paths {
        input.write_all(path.to_str().unwrap().as_bytes()).unwrap();
        input.write_all(&[0]).unwrap();
    }
    drop(input);
    let mut output = BufReader::new(child.stdout.take().unwrap());
    for path in paths {
        let mut about = String::new();
        output.read_line(&mut about).unwrap();
        let (kind, size) = about.trim_end().split_once(' ').expect("a kind and a size");
        let mut text = vec![0; size.parse::<usize>().unwrap() + 1];
        output.read_exact(&mut text).unwrap();
        assert_eq!(text.pop(), Some(b'\n'));
        let text = String::from_utf8(text).expect("the code of a file is UTF-8");
        each(
            path,
            match kind {
                "text" => Some(text),
                "bytes" => None,
                other => panic!("scripts/check wrote {other}"),
            },
        );
    }
    assert!(child.wait().unwrap().success());
}

fn is_punct(token: Option<&TokenTree>, c: char) -> bool {
    matches!(token, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn is_ident(token: Option<&TokenTree>, name: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(i)) if i == name)
}

/// The content of a group with this delimiter.
fn group(token: Option<&TokenTree>, delimiter: Delimiter) -> Option<Vec<TokenTree>> {
    match token {
        Some(TokenTree::Group(g)) if g.delimiter() == delimiter => {
            Some(g.stream().into_iter().collect())
        }
        _ => None,
    }
}

fn is_group(token: Option<&TokenTree>, delimiter: Delimiter) -> bool {
    matches!(token, Some(TokenTree::Group(g)) if g.delimiter() == delimiter)
}

/// The tokens without `#[doc = ".."]` and `#![doc = ".."]`, which is how the lexer gives a doc
/// comment.
fn without_docs(stream: TokenStream) -> Vec<TokenTree> {
    let mut kept: Vec<TokenTree> = Vec::new();
    for token in stream {
        let doc = group(Some(&token), Delimiter::Bracket).is_some_and(|inside| {
            inside.len() == 3
                && is_ident(inside.first(), "doc")
                && is_punct(inside.get(1), '=')
                && matches!(inside[2], TokenTree::Literal(_))
        });
        let hash = kept.len().wrapping_sub(1);
        if doc && is_punct(kept.get(hash), '#') {
            kept.truncate(hash);
        } else if doc && is_punct(kept.last(), '!') && is_punct(kept.get(hash.wrapping_sub(1)), '#')
        {
            kept.truncate(hash - 1);
        } else {
            kept.push(token);
        }
    }
    kept
}

/// Whether `#[cfg(test)]` starts at `at`.
fn is_test_only(tokens: &[TokenTree], at: usize) -> bool {
    is_punct(tokens.get(at), '#')
        && group(tokens.get(at + 1), Delimiter::Bracket).is_some_and(|cfg| {
            cfg.len() == 2
                && is_ident(cfg.first(), "cfg")
                && group(cfg.get(1), Delimiter::Parenthesis)
                    .is_some_and(|test| test.len() == 1 && is_ident(test.first(), "test"))
        })
}

/// Whether an item can start at `at`: at the start of a file or of a `{..}`, or after a `;`, a
/// `{..}` or an inner attribute.
fn may_start_item(tokens: &[TokenTree], at: usize, in_braces: bool) -> bool {
    if at == 0 {
        return in_braces;
    }
    let before = Some(&tokens[at - 1]);
    is_punct(before, ';')
        || is_group(before, Delimiter::Brace)
        || (at > 2
            && is_group(before, Delimiter::Bracket)
            && is_punct(tokens.get(at - 2), '!')
            && is_punct(tokens.get(at - 3), '#'))
}

/// When an item starts at `at`: where the rest of it goes on after its keyword and name, and
/// whether only a `;` ends it.
fn item(tokens: &[TokenTree], mut at: usize) -> Option<(usize, bool)> {
    let word = |at: usize, name: &str| is_ident(tokens.get(at), name);
    let any_word = |at: usize| matches!(tokens.get(at), Some(TokenTree::Ident(_)));
    if word(at, "pub") {
        at += 1;
        // `pub(crate)`, `pub(in a::b)`: no brackets in the brackets.
        if let Some(place) = group(tokens.get(at), Delimiter::Parenthesis) {
            if place.iter().any(|t| matches!(t, TokenTree::Group(_))) {
                return None;
            }
            at += 1;
        }
    }
    let named = ["mod", "struct", "enum", "union", "trait"];
    if named.iter().any(|name| word(at, name)) && any_word(at + 1) {
        return Some((at + 2, false));
    }
    if word(at, "use") {
        return Some((at + 1, true));
    }
    if word(at, "type") && any_word(at + 1) {
        return Some((at + 2, true));
    }
    if word(at, "const") || word(at, "static") {
        let name = at + 1 + usize::from(word(at, "static") && word(at + 1, "mut"));
        if any_word(name) && is_punct(tokens.get(name + 1), ':') {
            return Some((name + 2, true));
        }
    }
    if word(at, "macro_rules") && is_punct(tokens.get(at + 1), '!') && any_word(at + 2) {
        return Some((at + 3, false));
    }
    if word(at, "extern") && word(at + 1, "crate") && any_word(at + 2) {
        return Some((at + 3, false));
    }
    let behind_unsafe = at + usize::from(word(at, "unsafe"));
    if word(behind_unsafe, "trait") && any_word(behind_unsafe + 1) {
        return Some((behind_unsafe + 2, false));
    }
    if word(behind_unsafe, "impl") {
        return Some((behind_unsafe + 1, false));
    }
    let behind_abi =
        |at: usize| at + 1 + usize::from(matches!(tokens.get(at + 1), Some(TokenTree::Literal(_))));
    if word(behind_unsafe, "extern")
        && is_group(tokens.get(behind_abi(behind_unsafe)), Delimiter::Brace)
    {
        return Some((behind_abi(behind_unsafe), false));
    }
    for name in ["const", "async", "unsafe"] {
        at += usize::from(word(at, name));
    }
    if word(at, "extern") {
        at = behind_abi(at);
    }
    (word(at, "fn") && any_word(at + 1)).then_some((at + 2, false))
}

/// Where the item under the `#[cfg(test)]` at `at` ends; `None` when the rule leaves it in.
fn test_item_end(tokens: &[TokenTree], at: usize, in_braces: bool) -> Option<usize> {
    if !is_test_only(tokens, at) || !may_start_item(tokens, at, in_braces) {
        return None;
    }
    let mut start = at + 2;
    while is_punct(tokens.get(start), '#') && is_group(tokens.get(start + 1), Delimiter::Bracket) {
        start += 2;
    }
    let (rest, only_semicolon) = item(tokens, start)?;
    let end = (rest..tokens.len())
        .find(|&i| is_punct(tokens.get(i), ';') || is_group(tokens.get(i), Delimiter::Brace));
    let end = end.expect("an item under #[cfg(test)] without an end: the file counts by its bytes");
    let goes_on = is_group(tokens.get(end), Delimiter::Brace)
        && (only_semicolon
            || is_punct(tokens.get(end + 1), '>')
            || is_punct(tokens.get(end + 1), ','));
    (!goes_on).then_some(end + 1)
}

/// Writes the tokens to `out`, one to a line: the lexer's own text of each literal. With `rule`,
/// without the items under `#[cfg(test)]`; what a macro gets stays whole.
fn write_tokens(
    tokens: &[TokenTree],
    rule: bool,
    in_braces: bool,
    in_macro: bool,
    out: &mut String,
) {
    let mut at = 0;
    while at < tokens.len() {
        if rule && !in_macro {
            if let Some(end) = test_item_end(tokens, at, in_braces) {
                at = end;
                continue;
            }
        }
        match &tokens[at] {
            TokenTree::Group(g) => {
                let (open, close) = match g.delimiter() {
                    Delimiter::Parenthesis => ("(\n", ")\n"),
                    Delimiter::Bracket => ("[\n", "]\n"),
                    Delimiter::Brace => ("{\n", "}\n"),
                    Delimiter::None => ("none\n", "none\n"),
                };
                // `name!(..)`, `macro_rules! name {..}`; `!value {..}` looks the same.
                let word_before = at > 0
                    && match &tokens[at - 1] {
                        TokenTree::Ident(_) => true,
                        TokenTree::Literal(l) => {
                            let text = l.to_string();
                            text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                        }
                        _ => false,
                    };
                let for_macro = (at > 0 && is_punct(tokens.get(at - 1), '!'))
                    || (at > 1 && word_before && is_punct(tokens.get(at - 2), '!'));
                out.push_str(open);
                write_tokens(
                    &without_docs(g.stream()),
                    rule,
                    g.delimiter() == Delimiter::Brace,
                    in_macro || for_macro,
                    out,
                );
                out.push_str(close);
            }
            TokenTree::Punct(p) => {
                out.push(p.as_char());
                // A `;` joins nothing, and what stood right behind it may be left out.
                let joint = p.spacing() == Spacing::Joint && p.as_char() != ';';
                out.push_str(if joint { " joint\n" } else { "\n" });
            }
            TokenTree::Ident(i) => {
                out.push_str(&i.to_string());
                out.push('\n');
            }
            TokenTree::Literal(l) => {
                let text = l.to_string();
                out.push_str(&format!("literal {} {text}\n", text.len()));
            }
        }
        at += 1;
    }
}

/// `None` when `scripts/check` kept the code of `source` and nothing else, or what is wrong.
fn difference(source: &str, text: Option<&str>) -> Option<String> {
    // By its bytes: every change counts.
    let text = text?;
    let mut written = [String::new(), String::new()];
    for (out, (code, rule)) in written.iter_mut().zip([(source, true), (text, false)]) {
        let Ok(stream) = TokenStream::from_str(code) else {
            return Some(format!(
                "the lexer does not read the {}, and scripts/check does not take the file by its bytes",
                if rule { "file" } else { "code text" }
            ));
        };
        write_tokens(&without_docs(stream), rule, true, false, out);
    }
    let [file, code] = &written;
    if file == code {
        return None;
    }
    let (at, (a, b)) = file
        .lines()
        .chain(["the end"])
        .zip(code.lines().chain(["the end"]))
        .enumerate()
        .find(|(_, (a, b))| a != b)?;
    Some(format!(
        "token {at} is `{a}` in the file and `{b}` in the code text"
    ))
}

/// Writes the sources to files of their own and returns the code text of each.
fn code_texts_of(name: &str, sources: &[String]) -> Vec<Option<String>> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let paths: Vec<PathBuf> = (0..sources.len())
        .map(|i| folder.join(format!("{i}.rs")))
        .collect();
    for (path, source) in paths.iter().zip(sources) {
        std::fs::write(path, source).unwrap();
    }
    let mut texts = Vec::new();
    code_texts(&paths, |_, text| texts.push(text));
    std::fs::remove_dir_all(&folder).unwrap();
    texts
}

#[test]
fn the_code_text_of_every_file_has_the_tokens_of_its_code() {
    let mut paths = BTreeSet::new();
    for scope in ["engine", "program"] {
        let listed = check(&["--game-code", scope])
            .output()
            .expect("scripts/check needs Python");
        assert!(listed.status.success());
        let listed = String::from_utf8(listed.stdout).unwrap();
        let rust = listed.lines().filter(|path| path.ends_with(".rs"));
        paths.extend(rust.map(PathBuf::from));
    }
    // A link counts by its text, not by the file it leads to.
    paths.retain(|path| !root().join(path).is_symlink());
    assert!(paths.len() > 1000, "only {} files", paths.len());
    let paths: Vec<PathBuf> = paths.into_iter().collect();
    // Neighbours are of one crate and alike in size: deal them out one by one.
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let (wrong, by_bytes) = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|worker| {
                let share: Vec<PathBuf> = paths
                    .iter()
                    .skip(worker)
                    .step_by(threads)
                    .cloned()
                    .collect();
                scope.spawn(move || {
                    let (mut wrong, mut by_bytes) = (Vec::new(), Vec::new());
                    code_texts(&share, |path, text| {
                        if text.is_none() {
                            by_bytes.push(path.display().to_string());
                            return;
                        }
                        let source = std::fs::read_to_string(root().join(path)).unwrap();
                        if let Some(what) = difference(&source, text.as_deref()) {
                            wrong.push(format!("{}: {what}", path.display()));
                        }
                    });
                    (wrong, by_bytes)
                })
            })
            .collect();
        let mut all = (Vec::new(), Vec::new());
        for worker in workers {
            let (wrong, by_bytes) = worker.join().unwrap();
            all.0.extend(wrong);
            all.1.extend(by_bytes);
        }
        all
    });
    println!(
        "{} files, {} by their bytes: {by_bytes:?}",
        paths.len(),
        by_bytes.len()
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Files that try to mislead the lexer, with the code text each must have; `None`: by its bytes.
const MADE_BY_HAND: &[(&str, Option<&str>)] = &[
    // Comments.
    ("a /* /* b */ \" */ c", Some("a c")),
    ("a /*/ b */ c", Some("a c")),
    ("a /***/ b /**/ c /** d */ e", Some("a b c e")),
    ("a /* **/ b", Some("a b")),
    ("a // b \\\nc", Some("a c")),
    ("a */ b", Some("a */ b")),
    ("a / b / c", Some("a / b / c")),
    ("a //", Some("a")),
    ("a /* b", None),
    ("a /* /* b */", None),
    ("a /*1/*2/*3/*4/*5/*6/*7/*8*/*/*/*/*/*/*/*/ b", Some("a b")),
    ("a /*1/*2/*3/*4/*5/*6/*7/*8/*9*/*/*/*/*/*/*/*/*/ b", None),
    // Strings.
    (r#"a("\\") // ")"#, Some(r#"a("\\")"#)),
    (r#"a("\"//") // b"#, Some(r#"a("\"//")"#)),
    ("a(\"b  \\\n   c\")", Some("a(\"b  \\\n   c\")")),
    (r##"r"\" /* " */ "##, Some(r##"r"\""##)),
    ("r##\"\"# // \"## // b", Some("r##\"\"# // \"##")),
    ("br#\"\"//\"#  cr#\"//\"#", Some("br#\"\"//\"# cr#\"//\"#")),
    ("b\"//\" c\"//\" b'\"' // d", Some("b\"//\" c\"//\" b'\"'")),
    ("r#type  r#fn // \"", Some("r#type r#fn")),
    (
        "\"\u{e9}  \u{2028}\" // \u{e9}",
        Some("\"\u{e9}  \u{2028}\""),
    ),
    ("a \"b", None),
    ("\"\\q\" // a", None),
    ("r#\"a\"", None),
    // Whose letter or # is it? The editions differ.
    ("\"a\"r\"\\\" // \"", None),
    ("r#r\"\\\" // \"", None),
    ("cr\"\\\" // \"", None),
    ("ar\"\\\" // \"", None),
    ("1r\"\\\" // \"", None),
    // Characters and lifetimes.
    ("'\"' /* \" */ '\"'", Some("'\"' '\"'")),
    ("'/'/* a */'/'", Some("'/' '/'")),
    ("'\\'' // '", Some("'\\''")),
    ("'\\\\' // '", Some("'\\\\'")),
    (
        "'\\u{1F600}'  '\u{1F600}'  '\u{e9}'",
        Some("'\\u{1F600}' '\u{1F600}' '\u{e9}'"),
    ),
    ("<'a, 'b>  'a' // '", Some("<'a, 'b> 'a'")),
    ("&'a  \"//\" 'static: '_", Some("&'a \"//\" 'static: '_")),
    ("' '  '\t", None),
    ("'ab'", None),
    ("''", None),
    // Not plain Rust.
    ("\u{e9} // a", None),
    ("a \\ b", None),
    ("(]", None),
    ("a }", None),
    ("#!/bin/sh '\na", None),
    ("#![a]  b", Some("#![a] b")),
    // Items under #[cfg(test)].
    ("a; #[cfg(test)] mod b; c", Some("a; c")),
    (
        "# [ cfg ( /* a */ test ) ] mod b { \"}\" '{' } c",
        Some("c"),
    ),
    (
        "#[cfg(test)] #[a(b)] #[c] pub(in d::e) struct F(u8); g",
        Some("g"),
    ),
    (
        "#[cfg(test)] fn a() where [u8; { 1 }]: B { c } d",
        Some("d"),
    ),
    ("#[cfg(test)] unsafe impl<'a> A for B<'a> {} c", Some("c")),
    ("#[cfg(test)] extern \"C\" { fn a(); } b", Some("b")),
    ("#[cfg(test)] macro_rules! a { () => {} } b", Some("b")),
    ("#[cfg(test)] static mut A: u8 = 1; b", Some("b")),
    ("#![a] #[cfg(test)] use b; \"c\"", Some("#![a] \"c\"")),
    (
        "mod a { #[cfg(test)] mod b { \"c\" } \"d\" }",
        Some("mod a { \"d\" }"),
    ),
    // What stays.
    (
        "#[cfg(test)] use a::{b, c}; d",
        Some("#[cfg(test)] use a::{b, c}; d"),
    ),
    (
        "#[cfg(test)] fn a() -> B<{ 1 }> { c }",
        Some("#[cfg(test)] fn a() -> B<{ 1 }> { c }"),
    ),
    (
        "#[b] #[cfg(test)] mod a {}",
        Some("#[b] #[cfg(test)] mod a {}"),
    ),
    (
        "a! { #[cfg(test)] mod b {} }",
        Some("a! { #[cfg(test)] mod b {} }"),
    ),
    (
        "macro_rules! a { () => { #[cfg(test)] mod b {} } }",
        Some("macro_rules! a { () => { #[cfg(test)] mod b {} } }"),
    ),
    ("#![cfg(test)] mod a {}", Some("#![cfg(test)] mod a {}")),
    ("#[cfg(test,)] mod a {}", Some("#[cfg(test,)] mod a {}")),
    (
        "struct A(#[cfg(test)] fn(u8), u8);",
        Some("struct A(#[cfg(test)] fn(u8), u8);"),
    ),
    (
        "{ #[cfg(test)] pub a: b, c }",
        Some("{ #[cfg(test)] pub a: b, c }"),
    ),
    (
        "{ #[cfg(test)] r#mod b; }",
        Some("{ #[cfg(test)] r#mod b; }"),
    ),
    (
        "{ #[cfg(test)] static || a; b }",
        Some("{ #[cfg(test)] static || a; b }"),
    ),
    (
        "{ #[cfg(test)] const { a } b }",
        Some("{ #[cfg(test)] const { a } b }"),
    ),
    // No end of the item.
    ("{ #[cfg(test)] mod a } b;", None),
    ("#[cfg(test)] mod a", None),
];

#[test]
fn files_that_try_to_mislead_the_lexer() {
    let sources: Vec<String> = MADE_BY_HAND.iter().map(|(s, _)| s.to_string()).collect();
    let texts = code_texts_of("made-by-hand", &sources);
    for ((source, wanted), text) in MADE_BY_HAND.iter().zip(&texts) {
        assert_eq!(text.as_deref(), *wanted, "the code text of {source:?}");
        assert_eq!(difference(source, text.as_deref()), None, "{source:?}");
    }
}

/// Pieces that mean something else after one another.
const PIECES: &[&str] = &[
    "a",
    "r",
    "b",
    "br",
    "c",
    "cr",
    "1",
    "1.",
    "#",
    "##",
    "!",
    "/",
    "*",
    "-",
    "=",
    ";",
    ",",
    ":",
    "<",
    ">",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "'",
    "\"",
    "\\",
    " ",
    " ",
    " ",
    "\n",
    "\n",
    "\t",
    "//",
    "/*",
    "*/",
    "///",
    "//!",
    "/**",
    "/*!",
    "'a",
    "'a'",
    "'\"'",
    "'/'",
    "'\\''",
    "b'\"'",
    "'static",
    "\"//\"",
    "\"/*\"",
    "\"\\\"\"",
    "\"\\\\\"",
    "r\"\\\"",
    "r#\"\"//\"#",
    "br\"/*\"",
    "c\"'\"",
    "\u{e9}",
    "#[cfg(test)]",
    "#[cfg(test)] ",
    "#[cfg(test)]\nmod t {",
    "#[cfg(test)] use a;",
    "#[a]",
    "#![a]",
    "#[cfg(test)] fn t() {",
    "#[cfg(test)] const A: u8 =",
    "mod ",
    "fn a",
    "pub ",
    "pub(crate) ",
    "use ",
    "const ",
    "static ",
    "struct A",
    "enum ",
    "union ",
    "impl ",
    "type ",
    "trait ",
    "extern ",
    "unsafe ",
    "async ",
    "macro_rules! a ",
    "a!",
    "{}",
    "()",
    "[]",
    "{ a }",
    "a: ",
    "a;\n",
];

#[test]
fn files_of_awkward_pieces() {
    // The same files at every run (xorshift). NV_PIECES_SEED makes others.
    let seed = std::env::var("NV_PIECES_SEED").map_or(1, |s| s.parse::<u64>().unwrap());
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut next = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 33) as usize % below
    };
    let mut sources = Vec::new();
    for _ in 0..20_000 {
        let mut source = String::new();
        let mut open = Vec::new();
        for _ in 0..2 + next(12) {
            let piece = PIECES[next(PIECES.len())];
            // The lexer reads no word with a # right behind it but the start of a raw string or name.
            if piece.starts_with('#') && source.ends_with(|c: char| c.is_alphanumeric()) {
                source.push(' ');
            }
            source.push_str(piece);
            if next(2) == 0 {
                source.push(' ');
            }
            // Close most of what a piece opens, or hardly a file would lex.
            match piece.trim_end().chars().last() {
                Some('{') => open.push(" }"),
                Some('(') => open.push(")"),
                Some('[') => open.push("]"),
                _ => {}
            }
            if next(3) == 0 {
                source.extend(open.pop());
            }
        }
        while let Some(close) = open.pop() {
            source.push_str(close);
        }
        sources.push(source);
    }
    let texts = code_texts_of(&format!("pieces-{seed}"), &sources);
    let by_code = texts.iter().flatten().count();
    let shorter = sources
        .iter()
        .zip(&texts)
        .filter(|(source, text)| {
            source.contains("#[cfg(test)]")
                && text.as_ref().is_some_and(|t| !t.contains("#[cfg(test)]"))
        })
        .count();
    println!("{by_code} by their code, {shorter} of them without an item for tests");
    assert!(by_code > 2_000, "only {by_code} files by their code");
    assert!(shorter > 100, "only {shorter} files without an item");
    for (source, text) in sources.iter().zip(&texts) {
        assert_eq!(
            difference(source, text.as_deref()),
            None,
            "{source:?} gives {text:?}"
        );
    }
}
