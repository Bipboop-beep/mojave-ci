//! Checks for mistakes that kept coming back, each with the past case that proves it. The table in
//! CONTRIBUTING.md ("Rules and what enforces them") pairs every rule with its check.
//!
//! There is no exception list: a finding is fixed. The two patterns that were already common
//! (copied helpers, plain calls in translations) fail only when a change adds more.

use super::*;
use nvinspect::native_batches;

/// Functions that narrow their last argument to an `f32`.
const NARROWING: [&str; 6] = [
    "narrow(",
    "to_float(",
    "store_float(",
    "store(",
    "stored(",
    "x87_store32(",
];

/// Where the steps themselves are made.
const X87: &str = "crates/engine-core/src/x87";

/// The bracket that closes the one at `open`.
fn closing(code: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in code.bytes().enumerate().skip(open) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// The bracket that opens the one closed at `close`.
fn opening(code: &str, close: usize) -> Option<usize> {
    let mut depth = 0usize;
    for i in (0..=close).rev() {
        match code.as_bytes()[i] {
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether what ends at `before` is called or indexed by a bracket after it, rather than grouped.
fn called(before: &str) -> bool {
    (before.bytes().last()).is_some_and(|c| is_ident(c) || matches!(c, b')' | b']' | b'>' | b'!'))
}

/// The arithmetic on the value itself: how many operators, and the text outside the arguments of
/// calls and indexes (`e.mem.f32(at + 4 * i)` has none).
fn value_arithmetic(expr: &str) -> (usize, String) {
    let bytes = expr.as_bytes();
    let (mut steps, mut own, mut nested) = (0, String::new(), Vec::new());
    for (i, c) in expr.char_indices() {
        let inside = nested.last().copied().unwrap_or(false);
        match c {
            '(' | '[' | '{' => nested.push(inside || c != '(' || called(&expr[..i])),
            ')' | ']' | '}' => {
                nested.pop();
            }
            _ if inside => {}
            _ => {
                let spaced = i > 0
                    && bytes[i - 1].is_ascii_whitespace()
                    && bytes.get(i + 1).is_some_and(u8::is_ascii_whitespace);
                if matches!(c, '+' | '-' | '*' | '/') && spaced {
                    steps += 1;
                }
                own.push(c);
            }
        }
    }
    (steps, own)
}

fn has_float_literal(code: &str) -> bool {
    (code.as_bytes().windows(3))
        .any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit())
}

fn calls_x87(expr: &str) -> bool {
    expr.match_indices("x87_").any(|(at, _)| {
        let end = expr[at..].bytes().take_while(|&c| is_ident(c)).count();
        expr[at + end..].trim_start().starts_with('(')
    })
}

/// Float arithmetic of two or more steps that rounds once, at the end. The x87 unit rounds every
/// step at the thread's precision, so the result differs in play.
fn rounded_once(text: &str) -> Vec<(usize, String)> {
    let code = code_only(text);
    let lines: Vec<&str> = code.lines().collect();
    let tests = test_module_lines(&lines);
    let mut ends: Vec<(usize, usize)> = Vec::new();
    for (at, _) in code.match_indices(')') {
        let Some(after) = code[at + 1..]
            .trim_start()
            .strip_prefix("as")
            .filter(|s| s.starts_with(char::is_whitespace))
            .and_then(|s| s.trim_start().strip_prefix("f32"))
        else {
            continue;
        };
        if after.bytes().next().is_some_and(is_ident) {
            continue;
        }
        if let Some(open) = opening(&code, at).filter(|open| !called(&code[..*open])) {
            ends.push((open + 1, at));
        }
    }
    for name in NARROWING {
        for (at, _) in code.match_indices(name) {
            if code[..at].bytes().last().is_some_and(is_ident) || code[..at].ends_with("fn ") {
                continue;
            }
            let open = at + name.len() - 1;
            if let Some(close) = closing(&code, open) {
                // The value is the last argument.
                let list = &code[open + 1..close];
                let last = arguments(list).last().copied().unwrap_or(list);
                let from = open + 1 + (last.as_ptr() as usize - list.as_ptr() as usize);
                ends.push((from, from + last.len()));
            }
        }
    }
    ends.sort_unstable();
    ends.dedup();
    let mut found = Vec::new();
    for (from, to) in ends {
        let line = code[..from].matches('\n').count();
        let expr = &code[from..to];
        let rounds = [".single()", ".value()", "R::", "<R>"];
        if tests.get(line).copied().unwrap_or(false)
            || calls_x87(expr)
            || rounds.iter().any(|r| expr.contains(r))
        {
            continue;
        }
        let (steps, own) = value_arithmetic(expr);
        if steps < 2 {
            continue;
        }
        let start = (0..=line).rev().find(|k| starts_fn(lines[*k])).unwrap_or(0);
        let signature = lines[start..=line].join(" ");
        let signature = signature.split('{').next().unwrap_or("");
        // `R: Real` rounds every step by its type; only a double beside it does not.
        if (signature.contains("Real>") || signature.contains("Real,"))
            && !expr.contains("f64")
            && !expr.contains(".wide()")
        {
            continue;
        }
        let floats = || {
            let names = float_names(&lines[start..=line]);
            (own.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')).any(|w| names.contains(w))
        };
        if expr.contains("f64") || has_float_literal(&own) || floats() {
            let expr = expr.split_whitespace().collect::<Vec<_>>().join(" ");
            found.push((
                line + 1,
                format!(
                    "`{expr}` rounds once where the x87 unit rounds every step: start each sum and \
                     product with `engine_core::x87::x87_step(..)` and end with `.single()`"
                ),
            ));
        }
    }
    found
}

/// Names `lines` give a double: a parameter or `let` of that type, or a `let` of a conversion.
fn double_names(lines: &[&str]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in lines {
        for (at, _) in line.match_indices(": f64") {
            names.insert(ident_before(line, at).1.to_string());
        }
        let rest = line.trim_start().strip_prefix("let ").unwrap_or("");
        let rest = rest.strip_prefix("mut ").unwrap_or(rest);
        // A `let` of the same names, the pattern's own line included, makes them something else.
        let (pattern, value) = rest.split_once(" =").unwrap_or((rest, ""));
        if !pattern.contains(": f64") {
            for name in pattern.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                names.remove(name);
            }
        }
        let double = ["f64::from(", ".f64()", " as f64", ".value()"];
        if pattern.bytes().all(is_ident) && double.iter().any(|d| value.contains(d)) {
            names.insert(pattern.to_string());
        }
    }
    names.remove("");
    names
}

/// The same in a double kept in a variable: `let xy = (dy * dx) * weight;`. Only in functions of the
/// executable, which are the ones that have x87 steps to keep.
fn kept_unrounded(text: &str) -> Vec<(usize, String)> {
    let code = code_only(text);
    let lines: Vec<&str> = code.lines().collect();
    let tests = test_module_lines(&lines);
    let mut found = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let raw = raw.trim_start();
        if !raw.starts_with(typed_marker::PREFIX) && !raw.starts_with("// Translated from ") {
            continue;
        }
        let Some(start) = marked_fn_line(&lines, i).filter(|s| !tests[*s]) else {
            continue;
        };
        let end = block_end(&lines, start);
        for at in start + 1..=end {
            let Some(rest) = lines[at].trim_start().strip_prefix("let ") else {
                continue;
            };
            let mut statement = rest.to_string();
            for more in &lines[at + 1..=end] {
                if statement.contains(';') {
                    break;
                }
                statement.push(' ');
                statement.push_str(more.trim());
            }
            let Some((name, value)) = statement.split_once(" = ") else {
                continue;
            };
            let value = value.split(';').next().unwrap_or(value);
            let rounds = [".single()", ".value()", "R::", "as f32", "{", "|"];
            if name.starts_with('(') || calls_x87(value) || rounds.iter().any(|r| value.contains(r))
            {
                continue;
            }
            let (steps, own) = value_arithmetic(value);
            let doubles = double_names(&lines[start..at]);
            let mut words = own.split(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            let double = name.ends_with(": f64") || value.contains("f64");
            if steps >= 2 && (double || words.any(|w| doubles.contains(w))) {
                found.push((
                    at + 1,
                    format!(
                        "`{name}` keeps `{value}` unrounded where the x87 unit rounds every step: \
                         start each sum and product with `engine_core::x87::x87_step(..)` and end with \
                         `.value()`"
                    ),
                ));
            }
        }
    }
    found
}

/// Counts of native functions written by hand. [`native_batches::DOC`] has the counted ones.
fn native_counts(text: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let near = lines[i.saturating_sub(1)..(i + 2).min(lines.len())].join(" ");
        if !near.contains("native") && !near.contains("Native") {
            continue;
        }
        for word in line.split(|c: char| !c.is_ascii_digit() && c != ',') {
            let word = word.trim_matches(',');
            let grouped = word.split(',').count() == 2
                && word.rsplit(',').next().is_some_and(|g| g.len() == 3);
            // How many functions the game has does not change.
            if grouped && !["47,770", "48,000"].contains(&word) {
                found.push((
                    i + 1,
                    format!(
                        "`{word}` beside \"native\": a count written by hand goes stale, so link to \
                         {} instead (`native-batches -- write` counts there)",
                        native_batches::DOC
                    ),
                ));
            }
        }
    }
    found
}

/// The constants of a file without comments: name and value.
fn constants(code: &str) -> BTreeMap<&str, String> {
    let mut out = BTreeMap::new();
    for (at, _) in code.match_indices("const ") {
        let rest = &code[at + "const ".len()..];
        let Some((head, value)) = rest.split_once(" = ") else {
            continue;
        };
        if let (Some((name, _)), Some(end)) = (head.split_once(':'), value.find(';')) {
            if name.bytes().all(is_ident) {
                let value = value[..end].split_whitespace().collect();
                out.insert(name, value);
            }
        }
    }
    out
}

/// The helpers of typed code (functions with no address of their own), without comments and spacing,
/// and where each is. Where two name a constant that their files give different values, they are two
/// helpers: the first of each kind after the first kind is left out.
fn helpers(files: &[(String, String)]) -> BTreeMap<String, Vec<(String, usize, String)>> {
    let mut out: BTreeMap<String, Vec<_>> = BTreeMap::new();
    let mut kinds = BTreeMap::new();
    for (rel, text) in files {
        let code = code_only(text);
        let lines: Vec<&str> = code.lines().collect();
        let raw: Vec<&str> = text.lines().collect();
        let tests = test_module_lines(&lines);
        let constants = constants(&code);
        let marked: BTreeSet<usize> = (raw.iter().enumerate())
            .filter(|(_, l)| l.trim_start().starts_with(typed_marker::PREFIX))
            .filter_map(|(i, _)| marked_fn_line(&lines, i))
            .collect();
        for (i, line) in lines.iter().enumerate() {
            if !starts_fn(line) || tests[i] || marked.contains(&i) {
                continue;
            }
            let body = lines[i..=block_end(&lines, i)].join(" ");
            let body = body.split_whitespace().collect::<Vec<_>>().join(" ");
            let body = &body[body.find("fn ").unwrap_or(0)..];
            if body.len() < 60 || !body.contains('{') {
                continue;
            }
            let name = body[3..].split(['(', '<']).next().unwrap_or("").to_string();
            let place = (rel.clone(), i + 1, name);
            let named: BTreeMap<String, String> = body
                .split(|c: char| !c.is_ascii() || !is_ident(c as u8))
                .filter_map(|w| constants.get_key_value(w))
                .map(|(name, value)| (name.to_string(), value.clone()))
                .collect();
            let kinds: &mut Vec<BTreeMap<String, String>> =
                kinds.entry(body.to_string()).or_default();
            let same = |kind: &&mut BTreeMap<String, String>| {
                (named.iter()).all(|(name, value)| kind.get(name).map_or(true, |v| v == value))
            };
            if let Some(kind) = kinds.iter_mut().find(same) {
                kind.extend(named);
            } else {
                kinds.push(named);
                if kinds.len() > 1 {
                    continue;
                }
            }
            out.entry(body.to_string()).or_default().push(place);
        }
    }
    out
}

/// FNV-1a, to name a helper's text in the table.
fn fingerprint(text: &str) -> String {
    let hash = (text.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// Helpers with more copies than `table` (fingerprint, copies, name) allows.
fn copied_helpers(table: &str, files: &[(String, String)]) -> Vec<String> {
    let allowed: BTreeMap<&str, usize> = (table.lines())
        .filter_map(|l| {
            let mut cells = l.split('\t');
            Some((cells.next()?, cells.next()?.parse().ok()?))
        })
        .collect();
    let mut found = Vec::new();
    for (body, places) in helpers(files) {
        let allowed = allowed.get(fingerprint(&body).as_str()).copied();
        if places.len() > allowed.unwrap_or(1) {
            let (file, line, name) = &places[0];
            let others: Vec<String> = (places[1..].iter())
                .map(|(f, l, _)| format!("{f}:{l}"))
                .collect();
            found.push(format!(
                "`{name}` is copied: import the one at {file}:{line} (make it `pub(crate)`) or move it \
                 to the family's shared module, and delete the new copy among {}",
                others.join(", ")
            ));
        }
    }
    found
}

/// Tests that excuse a translation's plain Rust call where the exe calls by address. Lower it when
/// one goes; never raise it.
const PLAIN_CALL_LISTS: usize = 693;

/// The functions `entry!(0x.., path(..))` names: line, address, module (when the path has one) and name.
fn entry_functions(code: &str) -> Vec<(usize, u32, Option<&str>, &str)> {
    const MACRO: &str = "entry!";
    let mut found = Vec::new();
    for (at, _) in code.match_indices(MACRO) {
        let rest = code[at + MACRO.len()..].trim_start();
        let Some(rest) = rest.strip_prefix(['(', '[', '{']).map(str::trim_start) else {
            continue;
        };
        let Some((address, rest)) = rest.strip_prefix("0x").and_then(|r| r.split_once(',')) else {
            continue;
        };
        let Ok(address) = u32::from_str_radix(&address.trim().replace('_', ""), 16) else {
            continue;
        };
        let rest = rest.trim_start();
        let end = (rest.bytes().position(|c| !is_ident(c) && c != b':')).unwrap_or(rest.len());
        let mut path = rest[..end].trim_end_matches(':').rsplit("::");
        let name = path.next().unwrap_or("");
        let module = path
            .next()
            .filter(|m| !["self", "super", "crate"].contains(m));
        found.push((code[..at].matches('\n').count() + 1, address, module, name));
    }
    found
}

/// The module a source file is.
fn module_of(rel: &str) -> &str {
    let mut parts = rel.trim_end_matches(".rs").rsplit('/');
    let last = parts.next().unwrap_or("");
    if last == "mod" || last == "lib" {
        parts.next().unwrap_or("")
    } else {
        last
    }
}

/// Tests that compare a function other than the one registered at the address: a copy the game
/// never runs, so the test says nothing about the one it does.
fn compares_another(typed: &[(String, String)], tests: &[(String, String)]) -> Vec<String> {
    let mut registered: BTreeMap<u32, BTreeSet<(String, String)>> = BTreeMap::new();
    let mut defined: BTreeSet<(String, String)> = BTreeSet::new();
    for (rel, text) in typed {
        let code = code_only(text);
        for (_, address, module, name) in entry_functions(&code) {
            let module = module.unwrap_or(module_of(rel)).to_string();
            let functions = registered.entry(address).or_default();
            functions.insert((module, name.to_string()));
        }
        for (at, _) in code.match_indices("fn ") {
            let name = code[at + 3..].split(|c: char| !c.is_ascii_alphanumeric() && c != '_');
            let name = name.into_iter().next().unwrap_or("").to_string();
            defined.insert((module_of(rel).to_string(), name));
        }
    }
    let mut found = Vec::new();
    for (rel, text) in tests {
        let code = code_only(text);
        let entries = entry_functions(&code);
        let renamed: BTreeMap<&str, &str> = (code.match_indices(" as "))
            .map(|(at, _)| {
                let new = code[at + 4..].split(|c: char| !c.is_ascii_alphanumeric() && c != '_');
                (
                    new.into_iter().next().unwrap_or(""),
                    ident_before(&code, at).1,
                )
            })
            .collect();
        for (line, address, module, name) in entries {
            let Some(functions) = registered.get(&address) else {
                continue;
            };
            let same = match module {
                Some(module) => {
                    let module = renamed.get(module).copied().unwrap_or(module);
                    let this = (module.to_string(), name.to_string());
                    // A module that only passes the function on defines none of that name.
                    functions.contains(&this)
                        || !defined.contains(&this) && functions.iter().any(|(_, n)| n == name)
                }
                None => {
                    let name = renamed.get(name).copied().unwrap_or(name);
                    // The test's own function: a reference, not a native one.
                    code.contains(&format!("fn {name}("))
                        || functions.iter().any(|(_, n)| n == name)
                }
            };
            if !same {
                let names: Vec<String> = (functions.iter())
                    .map(|(m, n)| format!("`{m}::{n}`"))
                    .collect();
                found.push(format!(
                    "{rel}:{line}: `{name}` is not the function registered at {address:08x}: compare {} \
                     and delete the copy",
                    names.join(" or ")
                ));
            }
        }
    }
    found
}

fn listed(found: &[String]) -> String {
    format!("{} problem(s):\n{}", found.len(), found.join("\n"))
}

fn read(root: &Path, keep: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    (list_files(root).files.into_iter())
        .filter(|f| keep(&f.rel))
        .map(|f| {
            let text = fs::read(&f.path).map(|b| String::from_utf8_lossy(&b).into_owned());
            (f.rel, text.unwrap_or_default())
        })
        .collect()
}

#[test]
fn every_x87_step_rounds() {
    let files = read(&repo_root(), |rel| {
        rel.starts_with("crates/engine") && is_engine_source(rel) && !rel.starts_with(X87)
    });
    assert!(files.len() > 1000, "only {} engine sources", files.len());
    let found: Vec<String> = (files.iter())
        .flat_map(|(rel, text)| {
            (rounded_once(text).into_iter().chain(kept_unrounded(text)))
                .map(move |(line, m)| format!("{rel}:{line}: {m}"))
        })
        .collect();
    assert!(found.is_empty(), "{}", listed(&found));
}

#[test]
fn native_counts_are_only_in_the_batch_list() {
    let docs = ["README.md", "CONTRIBUTING.md"];
    let files = read(&repo_root(), |rel| docs.contains(&rel));
    let found: Vec<String> = (files.iter())
        .flat_map(|(rel, text)| {
            (native_counts(text).into_iter()).map(move |(line, m)| format!("{rel}:{line}: {m}"))
        })
        .collect();
    assert!(found.is_empty(), "{}", listed(&found));
}

#[test]
fn no_helper_is_copied_again() {
    let root = repo_root();
    let table = fs::read_to_string(root.join("crates/nvinspect/data/copied_helpers.tsv"))
        .expect("the table of copied helpers");
    let files = read(&root, |rel| {
        rel.starts_with("crates/engine-typed/src/") && rel.ends_with(".rs")
    });
    assert!(files.len() > 1000, "only {} typed sources", files.len());
    let found = copied_helpers(&table, &files);
    assert!(found.is_empty(), "{}", listed(&found));
}

/// Prints the table of copied helpers, for a change that removes copies.
#[test]
#[ignore = "prints crates/nvinspect/data/copied_helpers.tsv"]
fn print_copied_helpers() {
    let files = read(&repo_root(), |rel| {
        rel.starts_with("crates/engine-typed/src/") && rel.ends_with(".rs")
    });
    for (body, places) in helpers(&files) {
        if places.len() > 1 {
            println!(
                "row\t{}\t{}\t{}",
                fingerprint(&body),
                places.len(),
                places[0].2
            );
        }
    }
}

#[test]
fn translations_make_no_new_plain_calls() {
    let files = read(&repo_root(), |rel| {
        rel.starts_with("crates/engine/tests/") && rel.ends_with(".rs")
    });
    let count: usize = (files.iter())
        .map(|(_, t)| code_only(t).matches(".translation_calls_plainly(").count())
        .sum();
    assert!(
        count <= PLAIN_CALL_LISTS,
        "{count} tests list `translation_calls_plainly`, {PLAIN_CALL_LISTS} allowed: where the exe calls \
         a function, the translation calls it by address too (`e.call(0x.., &args![..])`), and the \
         test needs no list"
    );
}

#[test]
fn tests_compare_the_registered_function() {
    let files = read(&repo_root(), |rel| {
        rel.ends_with(".rs")
            && (rel.starts_with("crates/engine-typed/src/")
                || rel.starts_with("crates/engine/tests/"))
    });
    let (typed, tests): (Vec<_>, Vec<_>) =
        (files.into_iter()).partition(|(rel, _)| rel.starts_with("crates/engine-typed/"));
    let entries: usize = (tests.iter())
        .map(|(_, t)| t.matches("entry!(").count())
        .sum();
    assert!(
        typed.len() > 1000 && entries > 30_000,
        "{} sources, {entries} entries",
        typed.len()
    );
    let found = compares_another(&typed, &tests);
    assert!(found.is_empty(), "{}", listed(&found));
}

mod past_mistakes {
    use super::*;

    fn rounding(text: &str) -> Vec<usize> {
        rounded_once(text).into_iter().map(|(l, _)| l).collect()
    }

    /// The capsule determinant sent back twice in review (#38) and the HUD positions no review saw.
    #[test]
    fn arithmetic_that_rounds_once_is_found() {
        let capsule = "fn f(vv_d: f64, ur_d: f64, uv_d: f64, vr_d: f64) -> f32 {\n    \
                       stored(vv_d * ur_d - uv_d * vr_d)\n}\n";
        assert_eq!(rounding(capsule), [2]);
        let hud = "fn f(e: &Engine, d: D) {\n    let width = get(e, 0x138);\n    let half: f64 = \
                   e.global(0x0101_1590);\n    let x = (f64::from(d.width / 2) - width / half) as f32;\n}\n";
        assert_eq!(rounding(hud), [4]);
        let literal = "fn f(v: f64) {\n    let y = (top(v) - height(v) - 50.0) as f32;\n}\n";
        assert_eq!(rounding(literal), [2]);
        // The value is the last argument.
        let stored = "fn f(e: &mut Engine, a: f64, b: f64) {\n    store(e, 4, a * b + 1.0);\n}\n";
        assert_eq!(rounding(stored), [2]);
    }

    /// The inertia tensor (`00cedcb0`): the translation and the native made the same mistake, so no
    /// comparison of the two could show it.
    #[test]
    fn a_double_kept_unrounded_is_found() {
        let body = "pub fn f(e: &mut Engine) {\n    let weight = f64::from(per_point);\n    let xy = (dy * \
                    dx) * weight;\n}\n";
        let kept = |text: &str| -> Vec<usize> {
            kept_unrounded(text).into_iter().map(|(l, _)| l).collect()
        };
        assert_eq!(
            kept(&format!("{}00cedcb0\n{body}", typed_marker::PREFIX)),
            [4]
        );
        assert_eq!(kept(&format!("// Translated from 00cedcb0\n{body}")), [4]);
        // Our own code has no steps to keep, and floats of the SSE unit round by their type.
        assert!(kept(body).is_empty());
        let sse = "// Translated from 00cedcb0\nfn f(x: f32, y: f32) {\n    let len = x * x + y * y;\n}\n";
        assert!(kept(sse).is_empty());
        // The names of a later `let` are no doubles any more (`00e2d6c0`'s unit vector).
        let again = "// Translated from 00e2d6c0\nfn f(x: f64) {\n    let [x, y] =\n        lanes(e);\n    let len = \
                     x * x + y * y;\n}\n";
        assert!(kept(again).is_empty());
        let steps =
            "// Translated from 00cedcb0\nfn f(w: f64) {\n    let xy = (x87_step(dy) * dx * \
                     w).value();\n}\n";
        assert!(kept(steps).is_empty());
    }

    #[test]
    fn arithmetic_that_rounds_every_step_and_addresses_pass() {
        for text in [
            "fn f(a: f64, b: f64) -> f32 {\n    (x87_step(a) * b + 1.0).single()\n}\n",
            "fn f(a: f64, b: f64) -> f32 {\n    (a * b) as f32\n}\n",
            "fn f(e: &Engine, r: f64) -> f32 {\n    (e.mem.f32(p + 4 * i) as f64 * r) as f32\n}\n",
            "fn f(e: &mut Engine) {\n    store(e, t + 0x64 + 4 * slot, 0.0);\n}\n",
            "fn f<R: Real>(a: f32) -> f32 {\n    let two = R::narrow(2.0f64);\n    stored((w(a) + w(a)) * two)\n}\n",
            "fn f(n: i32) -> f32 {\n    (n + n * 2) as f32\n}\n",
            "#[cfg(test)]\nmod tests {\n    fn f(a: f64) -> f32 {\n        (a * a + a) as f32\n    }\n}\n",
        ] {
            assert_eq!(rounding(text), [0usize; 0], "{text}");
        }
    }

    /// What README.md and CONTRIBUTING.md said while 47,513 were native.
    #[test]
    fn a_hand_written_count_is_found() {
        let readme = "native Rust versions of 35,145 of the game's 47,770 functions (74%).";
        assert_eq!(native_counts(readme).len(), 1);
        let guide = "About 48,000 functions are translated, and about 11,500 of them have a\nnative rewrite.";
        assert_eq!(native_counts(guide).len(), 1);
        assert!(
            native_counts("all 47,770 functions; see NATIVE-BATCHES.md for the native ones")
                .is_empty()
        );
        assert!(native_counts("a texture of 65,536 bytes").is_empty());
    }

    /// `store_float`, asked to be merged in the review of #69 and copied thirty times by then.
    #[test]
    fn a_new_copy_of_a_helper_is_found() {
        let helper = "fn store_float(v: f64) -> u32 {\n    crate::native::to_float(v).to_bits() // bits\n}\n";
        let file = |name: &str, text: &str| {
            (
                format!("crates/engine-typed/src/{name}.rs"),
                text.to_string(),
            )
        };
        let two = [
            file("a", helper),
            file("b", &format!("pub(crate) {helper}")),
        ];
        let found = copied_helpers("", &two);
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("src/a.rs:1"), "{found:?}");
        let body = helpers(&two).into_keys().next().expect("the helper");
        let table = format!("{}\t2\tstore_float\n", fingerprint(&body));
        assert!(copied_helpers(&table, &two).is_empty());
        let three = [two[0].clone(), two[1].clone(), file("c", helper)];
        assert_eq!(copied_helpers(&table, &three).len(), 1);
        // The same words over a constant of another value are another helper, not over an imported one.
        let page = "fn page(e: &Engine, at: u32) -> u32 {\n    e.mem.u32(PAGE + at * 4) + e.mem.u32(PAGE)\n}\n";
        let over = |value: &str| format!("const PAGE: u32 = {value};\n{page}");
        let (one, other) = (
            file("a", &over("0x011d_9ea8")),
            file("b", &over("0x011d_93fc")),
        );
        assert!(copied_helpers("", &[one.clone(), other.clone()]).is_empty());
        let imported = file("c", &format!("use super::PAGE;\n{page}"));
        assert_eq!(copied_helpers("", &[one.clone(), imported]).len(), 1);
        assert_eq!(
            copied_helpers("", &[one.clone(), other, file("d", &over("0x011d_9ea8"))]).len(),
            1
        );
        // A native function is no helper.
        let native = format!("{}00cc5f10\n{helper}", typed_marker::PREFIX);
        assert!(copied_helpers("", &[file("a", &native), file("b", &native)]).is_empty());
    }

    /// `006cb050`: two pull requests converted it, the merge registered one, and the test kept
    /// comparing the other. 99 more tests did on main on 22 December.
    #[test]
    fn a_test_of_an_unregistered_copy_is_found() {
        let file = |rel: &str, text: &str| (rel.to_string(), text.to_string());
        let typed = [
            file(
                "crates/engine-typed/src/pathing/mod.rs",
                "entry!(0x006d_7a20, objects::differs(Ptr) -> bool),",
            ),
            file(
                "crates/engine-typed/src/pathing/rest.rs",
                "pub fn build(e: &mut Engine) {}\nentry!(0x006c_b050, build(Ptr) -> i32),",
            ),
            file(
                "crates/engine-typed/src/pathing/segments.rs",
                "pub fn build_path(e: &mut Engine) {}",
            ),
            file(
                "crates/engine-typed/src/pathing/objects.rs",
                "pub fn differs(e: &mut Engine) {}",
            ),
            file(
                "crates/engine-typed/src/pathing/find.rs",
                "pub fn differs(e: &mut Engine) {}",
            ),
        ];
        let found =
            |test: &str| compares_another(&typed, &[file("crates/engine/tests/t.rs", test)]);
        let copy = found("fn t() {\n    Diff::new(entry!(\n        0x006c_b050,\n        segments::build_path(Ptr<_>) -> i32\n    ))\n}");
        assert_eq!(copy.len(), 1);
        assert!(
            copy[0].contains("t.rs:2") && copy[0].contains("`rest::build`"),
            "{copy:?}"
        );
        // A copy with the same name in another module.
        assert_eq!(
            found("Diff::new(entry!(0x006d_7a20, find::differs(Ptr) -> bool))").len(),
            1
        );
        for fine in [
            "Diff::new(entry!(0x006c_b050, engine_typed::pathing::rest::build(Ptr<_>) -> i32))",
            "Diff::new(entry!(0x006d_7a20, objects::differs(Ptr) -> bool))",
            "use pathing::objects as o;\nDiff::new(entry!(0x006d_7a20, o::differs(Ptr) -> bool))",
            "use rest::build as run;\nDiff::new(entry!(0x006c_b050, run(Ptr) -> i32))",
            "fn reference(e: &mut Engine) {}\nDiff::new(entry!(0x006c_b050, reference(Ptr) -> i32))",
        ] {
            assert!(found(fine).is_empty(), "{fine}");
        }
    }

    #[test]
    fn entries_allow_comments_and_all_macro_delimiters() {
        for entry in [
            "entry!(0x006a_08a0 /* goal */, f())",
            "entry![0x006a_08a0, f()]",
            "entry! {0x006a_08a0, f()}",
        ] {
            assert_eq!(
                entry_functions(&code_only(entry)),
                [(1, 0x006a_08a0, None, "f")],
                "{entry}"
            );
        }
    }

    #[test]
    fn a_name_does_not_round_a_value() {
        let kept = "// Typed from 006a08a0\nfn f(x87_a: f64, b: f64) {\n    let x: f64 = x87_a + b - x87_a;\n}";
        assert_eq!(kept_unrounded(kept).len(), 1);
        for cast in [" as f32", "\n        as f32"] {
            let text = format!("// Typed from 006a08a0\nfn f(x87_a: f64, b: f64) -> f32 {{\n    (x87_a + b - x87_a){cast}\n}}");
            assert_eq!(rounded_once(&text).len(), 1);
            assert_eq!(rounded_once(&text.replace("x87_a", "a")).len(), 1);
        }
    }
}
