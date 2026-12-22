//! Every native function has a comparison of its own, and every `typed_call!` names the function that is at its address.
//!
//! A comparison (`Diff`) runs its function natively, but a callee of a family it doesn't name runs as its translation,
//! so neither a native nobody compares nor a call that names the wrong one shows there. Both are read here, in the
//! sources, for all natives at once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|why| panic!("{dir:?}: {why}"));
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn sources(dir: &str) -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    rust_files(&crates().join(dir), &mut files);
    let read = |f: PathBuf| {
        let text = std::fs::read_to_string(&f).unwrap_or_else(|why| panic!("{f:?}: {why}"));
        (f, text)
    };
    files.into_iter().map(read).collect()
}

/// The text without its line comments and without whitespace.
fn code(text: &str) -> String {
    text.lines()
        .map(|line| line.split("//").next().unwrap_or(line))
        .flat_map(str::chars)
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// The address at the start of `text` (`0x0040_1000` or `0x00401000`), and what follows it.
fn address(text: &str) -> Option<(u32, &str)> {
    let hex = text.strip_prefix("0x")?;
    let end = hex.find(|c: char| !c.is_ascii_hexdigit() && c != '_')?;
    let digits = hex[..end].replace('_', "");
    (digits.len() == 8).then_some((u32::from_str_radix(&digits, 16).ok()?, &hex[end..]))
}

/// The path at the start of `text`: its last name.
fn name(text: &str) -> &str {
    let end = text
        .find(|c: char| !c.is_alphanumeric() && c != '_' && c != ':')
        .unwrap_or(text.len());
    let path = text[..end].trim_end_matches(':');
    path.rsplit(':').next().unwrap_or(path)
}

/// The native functions of the typed sources by address, with the names they have: from their
/// `entry!`s and from their `Typed from` marks (a function with variable arguments has no `entry!`).
fn natives(typed: &[(PathBuf, String)]) -> BTreeMap<u32, BTreeSet<String>> {
    let mut all = BTreeMap::<u32, BTreeSet<String>>::new();
    for (_, text) in typed {
        for rest in code(text).split("entry!(").skip(1) {
            if let Some((at, rest)) = address(rest) {
                all.entry(at)
                    .or_default()
                    .insert(name(&rest[1..]).to_string());
            }
        }
        for rest in text.split("// Typed from ").skip(1) {
            let at = rest.get(..8).and_then(|a| u32::from_str_radix(a, 16).ok());
            let function = rest
                .lines()
                .skip(1)
                .filter(|line| !line.trim_start().starts_with("//"))
                .find_map(|line| Some(name(line.split_once("fn ")?.1)));
            if let (Some(at), Some(function)) = (at, function) {
                all.entry(at).or_default().insert(function.to_string());
            }
        }
    }
    all
}

#[test]
fn every_typed_call_names_the_function_at_its_address() {
    let typed = sources("engine-typed/src");
    let mut all = natives(&typed);
    // The leaves the engine's core holds.
    for (at, names) in natives(&sources("engine-core/src/typed")) {
        all.entry(at).or_default().extend(names);
    }
    let (mut calls, mut wrong) = (0, Vec::new());
    for (file, text) in &typed {
        let text = code(text);
        for rest in text.split("typed_call!(").skip(1) {
            let Some((_, rest)) = rest.split_once(',') else {
                continue;
            };
            // A macro's own body: its calls are read where the macro names them.
            if rest.starts_with('$') {
                continue;
            }
            // A constant for the address stands for the one its file gives it.
            let constant = || {
                let (word, after) = rest.split_once(',')?;
                let held = text.split_once(&format!("const{word}:u32="))?.1;
                Some((
                    address(held)?.0,
                    &rest[word.len()..word.len() + 1 + after.len()],
                ))
            };
            let Some((at, rest)) = address(rest).or_else(constant) else {
                wrong.push(format!("{}: no address in {:.60}", file.display(), rest));
                continue;
            };
            calls += 1;
            let function = name(&rest[1..]);
            if !all.get(&at).is_some_and(|names| names.contains(function)) {
                wrong.push(format!("{}: {at:08x} is not {function}", file.display()));
            }
        }
    }
    assert!(calls > 100_000, "only {calls} calls were read");
    assert!(
        wrong.is_empty(),
        "{} of {calls}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn every_native_has_a_comparison_of_its_own() {
    let mut compared = BTreeSet::new();
    for (file, text) in sources("engine/tests") {
        let text = code(&text);
        for start in ["entry!(", "Diff::new(("] {
            for rest in text.split(start).skip(1) {
                compared.extend(address(rest).map(|(at, _)| at));
            }
        }
        // The rows of the generated tests: `name: address, [arguments], ..`.
        if file.to_string_lossy().contains("typed_explored") {
            for (at, _) in text.match_indices(":0x") {
                let row = address(&text[at + 1..]).filter(|(_, rest)| rest.starts_with(",["));
                compared.extend(row.map(|(at, _)| at));
            }
        }
    }
    let missing: Vec<String> = natives(&sources("engine-typed/src"))
        .iter()
        .filter(|(at, _)| !compared.contains(at))
        .map(|(at, names)| format!("{at:08x} {names:?}"))
        .collect();
    assert!(
        missing.is_empty(),
        "{} natives with no `Diff` of their own in crates/engine/tests, so nothing compares them:\n{}",
        missing.len(),
        missing.join("\n")
    );
}
