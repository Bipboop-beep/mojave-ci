//! What the bridge looks up while the game runs, looked up here first. A miss there is a stop in
//! the middle of play, or an answer of 0 to a plugin, not an error of the compiler:
//! - the engine's Windows functions, which the bridge asks for by name (`win.rs`, `waits.rs`,
//!   `x86.rs`). The names are read from those files, so a new one is covered as it is written;
//! - the engine's Windows functions that a DLL can ask for by name (`FOR_DLLS`);
//! - the methods of the engine's Direct3D, DirectInput, DirectSound and DirectShow objects, which
//!   a DLL calls by the address in the object's table (`src/tables/com.txt`).
//!
//! These tests see that something is there, not what it does. Two functions exchanged behind their
//! names or addresses stay green, so whoever moves such a function also needs a check of what it
//! does: a call through its name or address whose result tells it from its neighbours.
//! Not seen either: the number of words in a row of com.txt, and the import places in `waits.rs`
//! and `mod.rs`.

use super::{win, x86};
use engine_core::{Engine, Ret};
use engine_platform::machine_table::{display_part, DisplayInputs, Mode, Monitor};
use engine_platform::{d3d9, d3d9device, d3d9query, d3d9resource, dinput, dsound};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

// ---- Windows functions by name ----

/// A file of the bridge, and the same text with nothing between its quotation marks and blanks
/// for its comments and characters, so that a search in it finds code only. Both have the same
/// length.
struct Source {
    file: String,
    text: String,
    code: String,
}

/// A function's name, its parameters that are texts (place and name), and its body.
struct Function<'a> {
    name: &'a str,
    texts: Vec<(usize, &'a str)>,
    body: Range<usize>,
}

/// A name the bridge asks for: one written there, or the asking function's own parameter.
enum Name {
    Written(String),
    Parameter(usize),
}

fn part_of_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// How many bytes at the start of `b` are a comment, a text or a character.
fn no_code(b: &[u8], in_word: bool) -> Option<usize> {
    let find = |from: usize, what: &[u8]| {
        let at = b[from..].windows(what.len()).position(|w| w == what);
        at.map_or(b.len(), |at| from + at + what.len())
    };
    match b {
        [b'/', b'/', ..] => Some(find(2, b"\n") - 1),
        [b'/', b'*', ..] => {
            let (mut depth, mut i) = (1, 2);
            while depth > 0 && i < b.len() {
                match b[i..] {
                    [b'/', b'*', ..] => (depth, i) = (depth + 1, i + 2),
                    [b'*', b'/', ..] => (depth, i) = (depth - 1, i + 2),
                    _ => i += 1,
                }
            }
            Some(i)
        }
        [b'"', ..] => {
            let mut i = 1;
            while b[i] != b'"' {
                i += 1 + usize::from(b[i] == b'\\');
            }
            Some(i + 1)
        }
        [b'r', b'"' | b'#', ..] if !in_word => {
            let marks = b[1..].iter().take_while(|&&b| b == b'#').count();
            let end = [&b"\""[..], &vec![b'#'; marks]].concat();
            (b[1 + marks] == b'"').then(|| find(2 + marks, &end))
        }
        [b'b' | b'c', b'r', b'"' | b'#', ..] if !in_word => no_code(&b[1..], false).map(|n| n + 1),
        [b'\'', b'\\', ..] => Some(find(3, b"'")),
        // Not a lifetime: one character, then the mark that ends it.
        [b'\'', first, ..] => {
            let one = [1, 2, 3, 4][(first.leading_ones().saturating_sub(1)).min(3) as usize];
            (b.get(1 + one) == Some(&b'\'')).then_some(2 + one)
        }
        _ => None,
    }
}

impl Source {
    fn new(file: &str, text: &str) -> Source {
        // A file's own tests stand at its end.
        let (text, tests) = text
            .split_once("#[cfg(test)]\nmod tests {")
            .unwrap_or((text, "\n}"));
        assert_eq!(
            tests.find("\n}"),
            Some(tests.trim_end().len() - 2),
            "{file}: code after its tests is not read"
        );
        let mut code = text.as_bytes().to_vec();
        let mut i = 0;
        while i < code.len() {
            let in_word = i > 0 && part_of_word(code[i - 1]);
            let Some(n) = no_code(&text.as_bytes()[i..], in_word) else {
                i += 1;
                continue;
            };
            let kept = usize::from(code[i] == b'"');
            for b in &mut code[i + kept..i + n - kept] {
                if *b != b'\n' {
                    *b = b' ';
                }
            }
            i += n;
        }
        Source {
            file: file.to_owned(),
            text: text.to_owned(),
            code: String::from_utf8(code).expect("only whole characters are blanked"),
        }
    }

    fn stop(&self, at: usize, why: &str) -> ! {
        let line = self.text[..at].matches('\n').count() + 1;
        panic!("{}:{line}: {why}", self.file)
    }

    /// Where the bracket at `open` ends.
    fn close(&self, open: usize) -> usize {
        let mut depth = 0;
        for (i, b) in self.code.bytes().enumerate().skip(open) {
            match b {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return i;
            }
        }
        self.stop(open, "a bracket without its end")
    }

    /// The arguments or parameters in the bracket at `open`.
    fn arguments(&self, open: usize) -> Vec<Range<usize>> {
        let (end, b) = (self.close(open), self.code.as_bytes());
        let (mut parts, mut from, mut i) = (vec![], open + 1, open + 1);
        while i < end {
            match b[i] {
                b'(' | b'[' | b'{' => i = self.close(i),
                b',' => {
                    parts.push(from..i);
                    from = i + 1;
                }
                _ => {}
            }
            i += 1;
        }
        parts.push(from..end);
        parts
    }

    /// Where `word` stands as a whole word in `within`.
    fn words(&self, word: &str, within: Range<usize>) -> Vec<usize> {
        let b = self.code.as_bytes();
        self.code[within.clone()]
            .match_indices(word)
            .map(|(i, _)| within.start + i)
            .filter(|&i| i == 0 || !part_of_word(b[i - 1]))
            .filter(|&i| b.get(i + word.len()).is_none_or(|&b| !part_of_word(b)))
            .collect()
    }

    /// The brackets of the calls of `name` in `within`; not of a method, nor where it is declared.
    fn calls(&self, name: &str, within: Range<usize>) -> Vec<usize> {
        let mut found = self.words(name, within);
        found.retain(|&i| {
            let before = &self.code[..i];
            self.code[i + name.len()..].starts_with('(')
                && !before.ends_with('.')
                && !before.ends_with("fn ")
        });
        found.into_iter().map(|i| i + name.len()).collect()
    }

    /// Whether `at` stands in a trait, or in what a type has of one.
    fn of_a_trait(&self, at: usize) -> bool {
        ["trait", "impl"].into_iter().any(|word| {
            self.words(word, 0..at).into_iter().any(|i| {
                let Some(open) = self.code[i..].find('{').map(|n| i + n) else {
                    return false;
                };
                let of_one = word == "trait" || !self.words("for", i..open).is_empty();
                of_one && (open..self.close(open)).contains(&at)
            })
        })
    }

    /// Whether the block around `from` is still open at `to`.
    fn same_block(&self, from: usize, to: usize) -> bool {
        let mut depth = 0;
        self.code[from..to].bytes().all(|b| {
            depth += i32::from(b == b'{') - i32::from(b == b'}');
            depth >= 0
        })
    }

    fn functions(&self) -> Vec<Function<'_>> {
        let b = self.code.as_bytes();
        let mut found = vec![];
        for at in self.words("fn", 0..self.code.len()) {
            let start = at + 3;
            let len = self.code[start.min(b.len())..]
                .bytes()
                .take_while(|&b| part_of_word(b))
                .count();
            // `fn(...)` is a type.
            if b.get(at + 2) != Some(&b' ') || len == 0 {
                continue;
            }
            let open = start + self.code[start..].find('(').expect("parameters");
            let texts = self
                .arguments(open)
                .into_iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let (name, kind) = self.code[p].split_once(':')?;
                    (kind.trim() == "&str").then_some((i, name.trim()))
                })
                .collect();
            let mut i = self.close(open);
            while !matches!(b.get(i), None | Some(b';' | b'{')) {
                i = if b[i] == b'[' { self.close(i) } else { i } + 1;
            }
            if b.get(i) == Some(&b'{') {
                found.push(Function {
                    name: &self.code[start..start + len],
                    texts,
                    body: i..self.close(i) + 1,
                });
            }
        }
        found
    }

    /// The names that the expression at `at` in `f` can be. One this does not understand stops the
    /// test: it may ask for a name that nobody has checked.
    fn names(&self, f: &Function, at: Range<usize>, names: &mut Vec<Name>) {
        let blank = |s: &str| s.len() - s.trim_start().len();
        let start = at.start + blank(&self.code[at.clone()]);
        let e = self.code[start..at.end].trim_end();
        if e.len() > 1
            && e.starts_with('"')
            && e.find('"') == Some(0)
            && e[1..].find('"') == Some(e.len() - 2)
        {
            let written = &self.text[start + 1..start + e.len() - 1];
            return names.push(Name::Written(written.to_owned()));
        }
        if e.starts_with("if ") {
            let open = start + e.find('{').expect("a block");
            let end = self.close(open);
            self.names(f, open + 1..end, names);
            let rest = end + 1 + blank(&self.code[end + 1..at.end]);
            if !self.code[rest..at.end].starts_with("else") {
                self.stop(start, "a name without an `else`");
            }
            let other = rest + 4 + blank(&self.code[rest + 4..at.end]);
            return if self.code[other..].starts_with('{') {
                let end = self.close(other);
                if !self.code[end + 1..at.end].trim().is_empty() {
                    self.stop(end, "a name that is changed after its `else`");
                }
                self.names(f, other + 1..end, names)
            } else {
                self.names(f, other..at.end, names)
            };
        }
        if !e.is_empty() && e.bytes().all(part_of_word) {
            // Only where nothing else can have bound the word: its last mention before this one is
            // the `let` of a block around this place, or there is none and it is a parameter.
            let declared = format!("let {e} = ");
            match self.words(e, f.body.start..start).last() {
                Some(&i) if self.code[..i + e.len() + 3].ends_with(&declared) => {
                    let from = i + e.len() + 3;
                    let end = from + self.code[from..].find(';').expect("a statement's end");
                    if self.same_block(end, start) {
                        return self.names(f, from..end, names);
                    }
                }
                None => {
                    if let Some(&(i, _)) = f.texts.iter().find(|(_, name)| *name == e) {
                        return names.push(Name::Parameter(i));
                    }
                }
                _ => {}
            }
        }
        self.stop(
            start,
            &format!(
                "asks for a Windows function by `{}`: teach lookups.rs to read this name",
                &self.text[start..start + e.len()]
            ),
        )
    }
}

/// Every name that these files ask the engine's Windows functions for, with where they do.
fn asked(sources: &[Source]) -> BTreeMap<String, BTreeSet<String>> {
    let mut asked: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for s in sources {
        let functions = s.functions();
        // The innermost function around a place.
        let around = |at: usize| functions.iter().rfind(|f| f.body.contains(&at));
        let mut found = |at: usize, name: &str| {
            let place = around(at).map_or("", |f| f.name);
            let places = asked.entry(name.to_owned()).or_default();
            places.insert(format!("{} {place}", s.file));
        };

        // `eng` asks for the name it is given, and so does what gives it a parameter of its own.
        let mut askers = BTreeMap::from([("eng", 1)]);
        loop {
            let known = askers.clone();
            for (&asker, &place) in &known {
                for open in s.calls(asker, 0..s.code.len()) {
                    let Some(f) = around(open) else {
                        s.stop(open, "a call outside a function")
                    };
                    let mut names = vec![];
                    s.names(f, s.arguments(open)[place].clone(), &mut names);
                    for name in names {
                        match name {
                            Name::Written(name) => found(open, &name),
                            Name::Parameter(i) => {
                                let declared = s.code[..f.body.start].rfind("fn ").unwrap();
                                if !s.words("self", declared..f.body.start).is_empty() {
                                    s.stop(open, "a method asks: its calls are not read");
                                }
                                if s.of_a_trait(declared) {
                                    s.stop(
                                        open,
                                        "a trait's function asks: other files can call it",
                                    );
                                }
                                if askers.insert(f.name, i).is_some_and(|other| other != i) {
                                    s.stop(
                                        open,
                                        "asks for two of its parameters: teach lookups.rs",
                                    );
                                }
                            }
                        }
                    }
                }
            }
            if askers.len() == known.len() {
                break;
            }
        }
        for asker in askers.keys() {
            for at in s.words(asker, 0..s.code.len()) {
                let line = s.code[..at].rfind('\n').map_or(0, |i| i + 1);
                let before = s.code[line..at].trim_start();
                if before.starts_with("pub") && before.ends_with("fn ") {
                    s.stop(at, "other files can ask through this: teach lookups.rs");
                }
            }
        }

        // An asker under another name, or handed on. A variable may have the name of one, where the
        // function's first mention of the word declares it: a parameter, the `let` of a block around
        // this place, or a pattern's field in the same statement.
        for asker in askers.keys() {
            let bare = |&at: &usize| !s.code[at + asker.len()..].starts_with('(');
            for at in s.words(asker, 0..s.code.len()).into_iter().filter(bare) {
                let body = around(at).map(|f| f.body.start);
                let head = body.map(|body| s.code[..body].rfind("fn ").unwrap());
                let first = s.words(asker, head.unwrap_or(at)..at + asker.len());
                let first = first.into_iter().find(bare).unwrap();
                let near = body.is_none_or(|body| first < body) || !s.code[first..at].contains(';');
                let declared = near && s.code[first + asker.len()..].starts_with(": ")
                    || s.code[..first].ends_with("let ") && s.same_block(first, at);
                if *asker == "eng" || !declared {
                    s.stop(
                        at,
                        &format!("`{asker}` without a call: its calls are not read"),
                    );
                }
            }
        }
        // The two tables that `engine_functions` joins, read past it. Both are in a module called
        // so; under another name, or in a list of imports, they would not be found.
        for module in ["engine_platform", "platform"] {
            for at in s.words(module, 0..s.code.len()) {
                let after = &s.code[at + module.len()..];
                let item = after.strip_prefix("::").unwrap_or("");
                if !item.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    s.stop(
                        at,
                        "write out what is used of this module: lookups.rs reads it",
                    );
                }
                let imports = item.strip_prefix("imports");
                if imports.is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphabetic()))
                    && around(at).is_none_or(|f| f.name != "engine_functions")
                {
                    s.stop(at, "reads the engine's functions past `engine_functions`");
                }
            }
        }

        // The table itself, by the functions that take a name from there or from a DLL.
        for at in s.words("engine_table", 0..s.code.len()) {
            let place = around(at).map(|f| f.name);
            let declared = s.code[..at].ends_with("fn ");
            let by_name = [
                "()\n        .get(name)",
                "().get(name)",
                "().contains_key(name",
            ];
            let by_name = by_name.iter().any(|b| s.code[at + 12..].starts_with(b));
            let asker = matches!(place, Some("eng" | "windows" | "proc_address"));
            if !declared && !(asker && by_name) {
                s.stop(
                    at,
                    "reads the engine's functions: teach lookups.rs its names",
                );
            }
        }
        for at in s.words("engine_functions", 0..s.code.len()) {
            let statement = s.code[..at].rfind([';', '{', '}', '\n']);
            let before = s.code[statement.map_or(0, |i| i + 1)..at].trim_start();
            let Some(f) = around(at).filter(|f| f.name != "engine_table") else {
                let used = before.starts_with("use ")
                    && s.code[at + "engine_functions".len()..].starts_with(';');
                if around(at).is_none() && !used && !before.ends_with("fn ") {
                    s.stop(
                        at,
                        "reads the engine's functions: teach lookups.rs its names",
                    );
                }
                continue;
            };
            let table = before
                .strip_prefix("let ")
                .and_then(|l| l.strip_suffix(" = "))
                .filter(|l| l.bytes().all(part_of_word))
                .unwrap_or_else(|| s.stop(at, "teach lookups.rs which names this asks for"));
            for at in s.words(table, at..f.body.end) {
                let open = at + table.len();
                if !s.code[open..].starts_with("[\"") {
                    s.stop(at, "teach lookups.rs which names this asks for");
                }
                found(at, &s.text[open + 2..s.close(open) - 1]);
            }
        }
        // The game's import of a name: the engine puts its function there.
        for at in s.words("import", 0..s.code.len()) {
            // Variables are called so too: only another name for it, or it alone handed on.
            let (before, after) = (&s.code[..at], &s.code[at + "import".len()..]);
            let alone = before.ends_with('(') && after.starts_with(')');
            let renamed = before.ends_with(" = ") && after.starts_with(';');
            if alone || renamed || after.starts_with(" as ") {
                s.stop(at, "`import` without a call: its calls are not read");
            }
        }
        for open in s.calls("import", 0..s.code.len()) {
            let within = s.arguments(open)[0].clone();
            if s.code[within.clone()].starts_with('"') {
                found(open, s.text[within].trim_matches('"'));
            } else if !around(open).is_some_and(|f| matches!(f.name, "eng" | "windows")) {
                s.stop(open, "teach lookups.rs which names this asks for");
            }
        }
    }
    asked
}

fn bridge() -> Vec<Source> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bridge");
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .expect("the bridge's source")
        .map(|entry| entry.unwrap().path())
        .inspect(|path| assert!(path.is_file(), "{path:?}: lookups.rs reads no subfolder"))
        .collect();
    files.sort();
    let name = |file: &std::path::Path| file.file_name().unwrap().to_str().unwrap().to_owned();
    files
        .iter()
        .filter(|file| !matches!(name(file).as_str(), "tests.rs" | "lookups.rs"))
        .map(|file| Source::new(&name(file), &std::fs::read_to_string(file).unwrap()))
        .collect()
}

/// Names that two DLLs have for different functions. The bridge keeps one function for a name, so
/// it must never answer for these.
const SHARED_NAMES: [(&str, [&str; 2], &str); 2] = [
    (
        "#2",
        ["wsock32.dll", "xinput1_3.dll"],
        "ordinals: `bind` and `XInputGetState`",
    ),
    (
        "#3",
        ["wsock32.dll", "xinput1_3.dll"],
        "ordinals: `closesocket` and `XInputSetState`",
    ),
];

#[test]
fn every_windows_function_the_bridge_asks_for_by_name_is_there() {
    // The platform's functions join the table with the first engine.
    let _engine = Engine::new();
    let table = win::engine_functions();
    let asked = asked(&bridge());
    for (name, places) in &asked {
        println!("asked for\t{name}\t{places:?}");
    }
    assert!(!asked.is_empty());
    let missing: Vec<_> = asked
        .iter()
        .filter(|(name, _)| !table.contains_key(name.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "the bridge asks for Windows functions that the engine does not have (name, who asks): \
         {missing:#?}"
    );
}

#[test]
fn no_other_name_is_two_functions() {
    let _engine = Engine::new();
    let mut functions: BTreeMap<&str, BTreeMap<usize, BTreeSet<String>>> = BTreeMap::new();
    for (dll, name, f) in engine_platform::imports() {
        let dlls = functions.entry(name).or_default();
        dlls.entry(f as usize)
            .or_default()
            .insert(dll.to_ascii_lowercase());
    }
    let shared: Vec<(&str, BTreeSet<String>)> = functions
        .into_iter()
        .filter(|(_, by_function)| by_function.len() > 1)
        .map(|(name, by_function)| (name, by_function.into_values().flatten().collect()))
        .collect();
    let known: Vec<(&str, BTreeSet<String>)> = SHARED_NAMES
        .iter()
        .map(|(name, dlls, _)| (*name, dlls.iter().map(|d| (*d).to_owned()).collect()))
        .collect();
    assert_eq!(
        shared, known,
        "names that two DLLs have for different functions (left: today's; right: the known ones)"
    );
    let asked = asked(&bridge());
    for (name, _, why) in SHARED_NAMES {
        assert!(!asked.contains_key(name), "{name}: {why}");
        assert_eq!(
            x86::pop_of(name),
            None,
            "{name} ({why}): with a row in pops.txt a DLL gets whichever comes last"
        );
    }
}

/// Every name in the engine's import table that a DLL can ask for too (it has a row in pops.txt).
/// The bridge answers for some of these itself, mostly by asking the engine. For the others, a name
/// that leaves the table stops nothing: the DLL's call is answered with 0, which means success for
/// many functions. Who adds a function to the engine's table adds its name here.
const FOR_DLLS: &str = "
    AdjustWindowRect AdjustWindowRectEx CloseHandle CoCreateInstance CoFreeUnusedLibraries
    CoInitialize CoInitializeEx CoTaskMemAlloc CoTaskMemFree CoUninitialize CommandLineToArgvW
    CompareFileTime CopyFileA CreateDirectoryA CreateEventA CreateFileA CreateFileW CreateMutexA
    CreateSemaphoreA CreateThread CreateWindowExA D3DPERF_SetOptions
    D3DXCreateCubeTextureFromFileInMemory D3DXCreateTextureFromFileInMemory
    D3DXGetImageInfoFromFileInMemory D3DXGetPixelShaderProfile D3DXGetVertexShaderProfile
    D3DXMatrixInverse D3DXMatrixMultiply D3DXMatrixMultiplyTranspose D3DXMatrixRotationYawPitchRoll
    D3DXMatrixTranspose D3DXPlaneNormalize D3DXPlaneTransform D3DXVec3Normalize
    D3DXVec3TransformCoord D3DXVec3TransformNormal D3DXVec4Transform DefWindowProcA
    DeleteCriticalSection DeleteFileA DirectInput8Create DispatchMessageA EnterCriticalSection
    EnumDisplayDevicesA ExitProcess ExitThread FileTimeToLocalFileTime FileTimeToSystemTime
    FindClose FindFirstFileA FindNextFileA FindWindowA FreeEnvironmentStringsW FreeLibrary GetACP
    GetActiveWindow GetAsyncKeyState GetCPInfo GetClassLongA GetCommandLineA GetCommandLineW
    GetCurrentDirectoryA GetCurrentProcess GetCurrentProcessId GetCurrentThread GetCurrentThreadId
    GetDoubleClickTime GetEnvironmentStringsW GetExitCodeThread GetFileAttributesA GetFileSizeEx
    GetFileType GetFullPathNameA GetLastError GetLocalTime GetModuleFileNameA GetModuleHandleA
    GetModuleHandleW GetOEMCP GetPrivateProfileIntA GetPrivateProfileStringA GetProcAddress
    GetStartupInfoA GetStdHandle GetStockObject GetStringTypeW GetSystemInfo GetSystemMetrics
    GetSystemTimeAsFileTime GetTickCount GetTimeZoneInformation GetUserNameA GetWindowLongA
    GlobalMemoryStatus GlobalMemoryStatusEx HeapAlloc HeapCreate HeapFree HeapReAlloc
    InitializeCriticalSection InitializeCriticalSectionAndSpinCount InterlockedCompareExchange
    InterlockedDecrement InterlockedExchange InterlockedExchangeAdd InterlockedIncrement
    IsDebuggerPresent IsValidCodePage LCMapStringW LeaveCriticalSection LoadIconA LoadLibraryA
    LocalFree MessageBoxA MoveFileA MultiByteToWideChar PeekMessageA QueryPerformanceCounter
    QueryPerformanceFrequency RaiseException ReadFile RegCloseKey RegOpenKeyExA RegQueryValueExA
    RegisterClassA ReleaseSemaphore ResetEvent ResumeThread SHGetFolderPathA SetEvent
    SetFilePointer SetForegroundWindow SetHandleCount SetLastError SetThreadIdealProcessor
    SetThreadPriority SetUnhandledExceptionFilter SetWindowPos SetWindowTextA ShellExecuteA Sleep
    SuspendThread SwapMouseButton SystemTimeToTzSpecificLocalTime TlsAlloc TlsFree TlsGetValue
    TlsSetValue TranslateMessage TryEnterCriticalSection VirtualAlloc VirtualFree
    WaitForMultipleObjects WaitForSingleObject WideCharToMultiByte WriteFile
    WritePrivateProfileStringA _BinkClose@4 _BinkCopyToBufferRect@44 _BinkDoFrame@4
    _BinkNextFrame@4 _BinkOpen@8 _BinkOpenDirectSound@4 _BinkPause@8 _BinkSetSoundSystem@8
    _BinkWait@4 lstrcatA lstrcpyA mmioAdvance mmioAscend mmioClose mmioDescend mmioGetInfo
    mmioOpenA mmioRead timeGetTime
";

#[test]
fn every_windows_function_a_dll_can_ask_for_is_there() {
    let _engine = Engine::new();
    let there: BTreeSet<&str> = win::engine_functions()
        .into_keys()
        .filter(|name| x86::pop_of(name).is_some())
        .collect();
    let listed: BTreeSet<&str> = FOR_DLLS.split_whitespace().collect();
    let lost: Vec<_> = listed.difference(&there).collect();
    assert!(
        lost.is_empty(),
        "these left the engine's table, so a DLL that asks may get 0: {lost:?}"
    );
    let new: Vec<_> = there.difference(&listed).collect();
    assert!(new.is_empty(), "add these to FOR_DLLS: {new:?}");
}

/// The reader of the names on a source with every way to ask that the bridge has.
#[test]
fn the_names_are_read_from_every_way_to_ask() {
    let read =
        |text: &str| -> Vec<String> { asked(&[Source::new("a.rs", text)]).into_keys().collect() };
    let through = "fn eng(e: &mut Engine, name: &str) { engine_table().get(name); import(name) }\n\
                   fn outer(e: &mut Engine, n: &[u32], name: &str) { eng(e, name) }\n\
                   fn most(name: &str, e: &mut Engine) -> [u8; 2] { outer(e, &[1, 2], name) }\n";
    let asks = |body: &str| read(&format!("{through}fn asks(e: &mut Engine) {{ {body} }}"));
    assert_eq!(asks("eng(e, \"A\"); // eng(e, \"B\")\n"), ["A"]);
    assert_eq!(asks(r#"outer(e, &[1, 2], "A"); most("B", e);"#), ["A", "B"]);
    assert_eq!(
        asks(r#"eng(e, if c.name == "X" || x == '"' { "A" } else if y { "B" } else { "C" })"#),
        ["A", "B", "C"]
    );
    assert_eq!(
        asks(r#"let a = if n == 1 { "A" } else { "B" }; most(a, e)"#),
        ["A", "B"]
    );
    assert_eq!(
        asks(r#"let all = engine_functions(); all["A"]; all["B"]; import("C")"#),
        ["A", "B", "C"]
    );
    for unread in [
        "eng(e, name_of(1))",
        "eng(e, other)",
        r#"eng(e, if x { "A" } else { other })"#,
        "let all = engine_functions(); all.get(other)",
        "engine_table().get(other)",
        "import(other)",
        "let ask = eng; ask(e, \"A\")",
        "with(e, eng, \"A\")",
        "let all: Table = engine_functions(); all[\"A\"]",
        "engine_platform::imports().iter().find(|i| i.1 == \"A\")",
        "use engine_platform::{imports as all}; all()",
        "use engine_core::units::platform as p; p::imports()",
        "let ask = outer; ask(e, &[], \"A\")",
        "let a = \"A\"; for a in [\"B\"] { eng(e, a) }",
        "if x { let a = \"A\"; } eng(e, a)",
        "if x { let outer = 1; } let ask = outer; ask(e, &[], \"A\")",
        "let y = Y { outer: 1 }; let ask = outer; ask(e, &[], \"A\")",
        "eng(e, if x { \"A\" } else { \"B\" }.trim())",
        "[\"A\"].map(import)",
    ] {
        assert!(
            std::panic::catch_unwind(|| asks(unread)).is_err(),
            "{unread} was not noticed"
        );
    }
    for unread in [
        "impl X { fn ask(&self, e: &mut Engine, name: &str) { eng(e, name) } }",
        "fn ask(e: &mut Engine, name: &str) { for name in [\"A\"] { eng(e, name) } }",
        "fn ask(e: &mut Engine, a: &str, b: &str) { eng(e, a); eng(e, b) }",
        "pub trait Asks { fn ask(e: &mut Engine, name: &str) { eng(e, name) } }",
        "impl Asks for X { fn ask(e: &mut Engine, name: &str) { eng(e, name) } }",
        "use super::win::engine_functions as all;",
        "#[cfg(test)]\nmod tests {\n}\nfn ask(e: &mut Engine) { eng(e, \"A\") }\n",
    ] {
        let text = format!("{through}{unread}");
        assert!(
            std::panic::catch_unwind(|| read(&text)).is_err(),
            "{unread} was not noticed"
        );
    }
    assert_eq!(asks("let outer = 1; other(outer); eng(e, \"A\")"), ["A"]);
    assert_eq!(asks("/* /* \" */ \" */ eng(e, \"A\")"), ["A"]);
    assert_eq!(asks(r#"let a = br"\"; eng(e, "A")"#), ["A"]);
}

// ---- methods by address ----

/// A row of `com.txt`: the object's interface and the method, by its name or its number.
type Rows = BTreeMap<u32, (&'static str, &'static str)>;

fn rows() -> Rows {
    let mut rows = Rows::new();
    for line in table!("com").lines() {
        let v: Vec<&str> = line.splitn(4, ' ').collect();
        let at = u32::from_str_radix(v[0], 16).unwrap();
        let name = v[3].split_once('.').unwrap_or((v[3], ""));
        assert_eq!(rows.insert(at, name), None, "two rows for {at:08x}");
    }
    rows
}

/// A new object's place, as a method answers it.
struct Maker {
    e: Engine,
    out: u32,
}

impl Maker {
    /// A word of guest memory for each of `words`.
    fn put(&mut self, words: &[u32]) -> u32 {
        let at = self.e.mem.alloc(4 * words.len() as u32);
        for (i, &w) in words.iter().enumerate() {
            self.e.mem.set_u32(at + 4 * i as u32, w);
        }
        at
    }
    fn id(&mut self, id: &[u8; 16]) -> u32 {
        let at = self.e.mem.alloc(16);
        self.e.mem.write(at, id);
        at
    }
    fn made(&mut self, what: &str, answer: u32) -> u32 {
        assert_eq!(answer, 0, "{what}");
        std::mem::replace(&mut self.out, 0)
    }
    /// What the engine's Windows function makes, given the words before and after the place for it.
    fn import(&mut self, dll: &str, name: &str, before: &[u32], after: &[u32]) -> u32 {
        let (_, _, f) = engine_platform::imports()
            .into_iter()
            .find(|(d, n, _)| d.eq_ignore_ascii_case(dll) && *n == name)
            .unwrap_or_else(|| panic!("no {name} of {dll}"));
        let out = self.put(&[0]);
        let answer = f(&mut self.e, &[before, &[out], after].concat()).eax;
        self.out = self.e.mem.u32(out);
        self.made(name, answer)
    }
    /// What a method makes, as [`Maker::import`].
    fn method(&mut self, object: u32, slot: u32, before: &[u32], after: &[u32]) -> u32 {
        let out = self.put(&[0]);
        let words = [before, &[out], after].concat();
        let answer = self.e.vcall(object, 4 * slot, &words).eax;
        self.out = self.e.mem.u32(out);
        self.made(&format!("method {slot} of {object:08x}"), answer)
    }
}

/// `text` as the 16 bytes of an id.
const fn id(a: u32, b: u16, c: u16, d: [u8; 8]) -> [u8; 16] {
    let (a, b, c) = (a.to_le_bytes(), b.to_le_bytes(), c.to_le_bytes());
    [
        a[0], a[1], a[2], a[3], b[0], b[1], c[0], c[1], d[0], d[1], d[2], d[3], d[4], d[5], d[6],
        d[7],
    ]
}
const DIRECT_INPUT_8A: [u8; 16] = id(
    0xbf79_8030,
    0x483a,
    0x4da2,
    *b"\xaa\x99\x5d\x64\xed\x36\x97\x00",
);
const LISTENER: [u8; 16] = id(
    0x279a_fa84,
    0x4981,
    0x11ce,
    *b"\xa5\x21\x00\x20\xaf\x0b\xe5\x60",
);
const BUFFER_3D: [u8; 16] = id(
    0x279a_fa86,
    0x4981,
    0x11ce,
    *b"\xa5\x21\x00\x20\xaf\x0b\xe5\x60",
);
const DISTORTION: [u8; 16] = id(
    0xef11_4c90,
    0xcd1d,
    0x484e,
    *b"\x96\xe5\x09\xcf\xaf\x91\x2a\x21",
);
const DISTORTION_8: [u8; 16] = id(
    0x8ecf_4326,
    0x455f,
    0x4d8b,
    *b"\xbd\xa9\x8d\x5d\x3e\x9e\x3e\x0b",
);
const FILTER_GRAPH: [u8; 16] = id(
    0xe436_ebb3,
    0x524f,
    0x11ce,
    *b"\x9f\x53\x00\x20\xaf\x0b\xa7\x70",
);
const GRAPH_BUILDER: [u8; 16] = id(
    0x56a8_68a9,
    0x0ad4,
    0x11ce,
    *b"\xb0\x3a\x00\x20\xaf\x0b\xa7\x70",
);

/// An object's table: the interfaces its rows may name, where it is, its methods in order.
struct Methods {
    interfaces: &'static [&'static str],
    table: u32,
    names: Vec<String>,
}

/// An engine that has made one object of each kind, as the game or a DLL has it made, and the
/// tables of these objects.
fn objects(rows: &Rows) -> (Engine, Vec<Methods>) {
    let mut m = Maker {
        e: Engine::new(),
        out: 0,
    };
    let mut tables = vec![];
    let mut named = |table: u32, interfaces: &'static [&'static str], names: &[&str]| {
        tables.push(Methods {
            interfaces,
            table,
            names: names.iter().map(|n| (*n).to_owned()).collect(),
        })
    };

    let iid = m.id(&DIRECT_INPUT_8A);
    let input = m.import("dinput8.dll", "DirectInput8Create", &[0, 0x800, iid], &[0]);
    named(
        m.e.mem.u32(input),
        &["DirectInput8A"],
        &dinput::DIRECT_INPUT_SLOTS,
    );
    let keyboard = m.id(&dinput::GUID_SYS_KEYBOARD);
    let keyboard = m.method(input, 3, &[keyboard], &[0]);
    named(
        m.e.mem.u32(keyboard),
        &["DirectInputDevice8A"],
        &dinput::DEVICE_SLOTS,
    );

    // A machine with one monitor and the graphics card every Linux player's game is told of.
    let (table, _) = display_part(&DisplayInputs {
        monitors: Ok(vec![Monitor {
            size: (640, 480),
            scale: 1.0,
            refresh_millihertz: Some(60_000),
            modes: vec![Mode {
                width: 640,
                height: 480,
                bit_depth: 32,
                refresh_millihertz: 60_000,
            }],
            primary: true,
        }]),
        card: Err("a test".to_owned()),
    });
    d3d9::load_adapter_table(&mut m.e, &table);
    let create = d3d9::proc_address(&mut m.e, b"Direct3DCreate9").expect("Direct3DCreate9");
    assert_eq!(
        rows.get(&create),
        Some(&("Direct3DCreate9", "")),
        "{create:08x}"
    );
    let direct3d = m.e.call(create, &[d3d9::D3D_SDK_VERSION]).eax;
    named(m.e.mem.u32(direct3d), &["Direct3D9"], &d3d9::D3D9_SLOTS);
    let window = 0x11c;
    let present = m.put(&[640, 480, 0, 1, 0, 0, 1, window, 1, 0, 0, 0, 0, 0]);
    let device = m.e.mem.alloc(4);
    let hardware = 0x40;
    let words = [0, 1, window, hardware, present, device];
    assert_eq!(m.e.vcall(direct3d, 4 * 16, &words).eax, 0, "CreateDevice");
    let device = m.e.mem.u32(device);
    named(
        m.e.mem.u32(device),
        &["Direct3DDevice9"],
        &d3d9device::DEVICE_SLOTS,
    );
    let surface = m.method(device, 18, &[0, 0, 0], &[]);
    named(
        m.e.mem.u32(surface),
        &["Direct3DSurface9"],
        &d3d9device::SURFACE_SLOTS,
    );
    let (argb, managed) = (0x15, 1);
    let texture = m.method(device, 23, &[4, 4, 1, 0, argb, managed], &[0]);
    named(
        m.e.mem.u32(texture),
        &["Direct3DTexture9"],
        &d3d9device::TEXTURE_SLOTS,
    );
    // A cube texture's methods have a texture's names, but for the one that gives a face.
    let faces = d3d9device::TEXTURE_SLOTS.map(|n| match n {
        "GetSurfaceLevel" => "GetCubeMapSurface",
        n => n,
    });
    let cube = m.method(device, 25, &[4, 1, 0, argb, managed], &[0]);
    named(m.e.mem.u32(cube), &["Direct3DCubeTexture9"], &faces);
    let vertices = m.method(device, 26, &[0x100, 0x208, 0, 0], &[0]);
    let buffer = &d3d9resource::BUFFER_SLOTS;
    named(m.e.mem.u32(vertices), &["Direct3DVertexBuffer9"], buffer);
    let index16 = 101;
    let indices = m.method(device, 27, &[0x100, 0x208, index16, 0], &[0]);
    named(m.e.mem.u32(indices), &["Direct3DIndexBuffer9"], buffer);
    let end_of_elements = m.put(&[0, 0, 0xff, 17]);
    let declaration = m.method(device, 86, &[end_of_elements], &[]);
    let mut declared = d3d9resource::SHADER_SLOTS;
    declared[4] = "GetDeclaration";
    named(
        m.e.mem.u32(declaration),
        &["Direct3DVertexDeclaration9"],
        &declared,
    );
    let vertex_code = m.put(&[0xfffe_0300, 0xffff]);
    let shader = m.method(device, 91, &[vertex_code], &[]);
    named(
        m.e.mem.u32(shader),
        &["Direct3DVertexShader9"],
        &d3d9resource::SHADER_SLOTS,
    );
    let pixel_code = m.put(&[0xffff_0300, 0xffff]);
    let shader = m.method(device, 106, &[pixel_code], &[]);
    named(
        m.e.mem.u32(shader),
        &["Direct3DPixelShader9"],
        &d3d9resource::SHADER_SLOTS,
    );
    let event = 8;
    let query = m.method(device, 118, &[event], &[]);
    named(
        m.e.mem.u32(query),
        &["Direct3DQuery9"],
        &d3d9query::QUERY_SLOTS,
    );
    // The tables of what the engine's own drawing makes, on one page: the buffers' and shaders',
    // then a texture's, a cube texture's and a level's. The first four methods are the same ones.
    let native = d3d9resource::NATIVE_TABLE;
    named(native, &["NativeDirect3DVertexBuffer9"], buffer);
    let shared = &["NativeDirect3DVertexBuffer9", "Direct3DTexture9"];
    named(native + 0x100, shared, &d3d9device::TEXTURE_SLOTS);
    let shared = &[
        "NativeDirect3DVertexBuffer9",
        "Direct3DTexture9",
        "Direct3DCubeTexture9",
    ];
    named(native + 0x200, shared, &faces);
    let shared = &["NativeDirect3DVertexBuffer9", "Direct3DSurface9"];
    named(native + 0x300, shared, &d3d9device::SURFACE_SLOTS);

    // The answers of a PC with a sound device, whatever this one has. Nothing is played.
    dsound::load_table(&mut m.e, &dsound::fixed_table(true));
    let sound = m.import("dsound.dll", "#11", &[0], &[0]);
    named(m.e.mem.u32(sound), &["DirectSound8"], &dsound::SOUND_SLOTS);
    let primary = m.put(&[0x24, 0x91, 0, 0, 0, 0, 0, 0, 0]);
    let primary = m.method(sound, 3, &[primary], &[0]);
    let iid = m.id(&LISTENER);
    let listener = m.method(primary, 0, &[iid], &[]);
    // One channel of 16 bits at 44100 Hz; a buffer in space that can have effects.
    let format = m.put(&[0x0001_0001, 44_100, 88_200, 0x0010_0002, 0]);
    let buffer = m.put(&[0x24, 0x3_02b0, 0x1_5888, 0, format, 0, 0, 0, 0]);
    let buffer = m.method(sound, 3, &[buffer], &[0]);
    named(
        m.e.mem.u32(buffer),
        &["DirectSoundBuffer8"],
        &dsound::BUFFER_SLOTS,
    );
    let iid = m.id(&BUFFER_3D);
    let in_space = m.method(buffer, 0, &[iid], &[]);
    let class = m.id(&DISTORTION);
    let effect = m.put(&[0x20, 0, 0, 0, 0, 0, 0, 0]);
    m.e.mem.write(effect + 8, &DISTORTION);
    assert_eq!(m.e.vcall(buffer, 4 * 21, &[1, effect, 0]).eax, 0, "SetFX");
    let iid = m.id(&DISTORTION_8);
    let distortion = m.method(buffer, 23, &[class, 0, iid], &[]);
    let (class, iid) = (m.id(&FILTER_GRAPH), m.id(&GRAPH_BUILDER));
    let graph = m.import("ole32.dll", "CoCreateInstance", &[class, 0, 1, iid], &[]);
    // The pin that `Render` hands to the other side's `Connect`, which takes note and says no.
    let connect = 0x7f00_0000;
    m.e.register(connect, |e, words| {
        let table = e.mem.u32(words[1]);
        e.mem.set_u32(words[0] + 4, table);
        Ret {
            eax: 0x8000_4005,
            ..Ret::default()
        }
    });
    let other_table = m.put(&[0, 0, 0, connect]);
    let other = m.put(&[other_table, 0]);
    m.e.vcall(graph, 4 * 12, &[other]);
    let pin = other + 4;
    // com.txt has numbers for the names of these. A graph's five interfaces lie side by side.
    for (object, interface) in [
        (listener, &["Listener"]),
        (in_space, &["Buffer3D"]),
        (distortion, &["Distortion"]),
        (graph, &["GraphBuilder"]),
        (graph + 4, &["MediaControl"]),
        (graph + 8, &["MediaPosition"]),
        (graph + 12, &["BasicAudio"]),
        (graph + 16, &["MediaEvent"]),
        (pin, &["Pin"]),
    ] {
        let count = rows.values().filter(|r| r.0 == interface[0]).count();
        tables.push(Methods {
            interfaces: interface,
            table: m.e.mem.u32(object),
            names: (0..count).map(|n| n.to_string()).collect(),
        });
    }
    (m.e, tables)
}

/// Rows of methods that the engine does not have: a call stops the game and says so.
const NOT_MADE: &str = "
    DirectInput8A
        7e000014 GetDeviceStatus 7e000018 RunControlPanel 7e00001c Initialize
        7e000020 FindDevice 7e000024 EnumDevicesBySemantics 7e000028 ConfigureDevices
    DirectInputDevice8A
        7e000110 EnumObjects 7e000114 GetProperty 7e000138 GetObjectInfo
        7e00013c GetDeviceInfo 7e000140 RunControlPanel 7e000144 Initialize
        7e000148 CreateEffect 7e00014c EnumEffects 7e000150 GetEffectInfo
        7e000154 GetForceFeedbackState 7e000158 SendForceFeedbackCommand
        7e00015c EnumCreatedEffectObjects 7e000160 Escape 7e000168 SendDeviceData
        7e00016c EnumEffectsInFile 7e000170 WriteEffectToFile 7e000174 BuildActionMap
        7e000178 SetActionMap 7e00017c GetImageInfo
    DirectSound8
        7e000414 DuplicateSoundBuffer 7e00041c Compact 7e000424 SetSpeakerConfig
        7e000428 Initialize 7e00042c VerifyCertification
    DirectSoundBuffer8
        7e000528 Initialize 7e000538 SetFormat 7e000550 Restore 7e000558 AcquireResources
    Listener
        7e000610 4 7e000614 5 7e000618 6 7e000620 8 7e000624 9
    Buffer3D
        7e00070c 3 7e000710 4 7e000714 5 7e000718 6 7e00071c 7 7e000720 8 7e000724 9
        7e000728 10 7e00072c 11 7e000730 12 7e000734 13 7e000738 14 7e00073c 15 7e000748 18
    Distortion
        7e000790 4
    GraphBuilder
        7e000810 4 7e000814 5 7e000818 6 7e00081c 7 7e000820 8 7e000824 9 7e000828 10
        7e00082c 11 7e000834 13 7e000838 14 7e00083c 15 7e000840 16 7e000844 17
    MediaControl
        7e00088c 3 7e000890 4 7e000894 5 7e000898 6 7e0008a8 10 7e0008ac 11 7e0008b0 12
        7e0008b4 13 7e0008b8 14 7e0008bc 15
    MediaPosition
        7e00090c 3 7e000910 4 7e000914 5 7e000918 6 7e000928 10 7e00092c 11 7e000930 12
        7e000934 13 7e000938 14 7e00093c 15 7e000940 16 7e000944 17
    BasicAudio
        7e00098c 3 7e000990 4 7e000994 5 7e000998 6 7e0009a4 9 7e0009a8 10
    MediaEvent
        7e000a0c 3 7e000a10 4 7e000a14 5 7e000a18 6 7e000a1c 7 7e000a24 9 7e000a28 10
        7e000a2c 11 7e000a34 13 7e000a38 14 7e000a3c 15
    Pin
        7e000a8c 3 7e000a98 6 7e000a9c 7 7e000aa0 8 7e000aa8 10 7e000aac 11 7e000ab4 13
        7e000ab8 14 7e000abc 15 7e000ac0 16 7e000ac4 17
    Direct3DDevice9
        7e020210 GetAvailableTextureMem 7e020214 EvictManagedResources
        7e020228 SetCursorProperties 7e02022c SetCursorPosition 7e020230 ShowCursor
        7e020234 CreateAdditionalSwapChain 7e020238 GetSwapChain
        7e02023c GetNumberOfSwapChains 7e02024c GetRasterStatus 7e020250 SetDialogBoxMode
        7e020258 GetGammaRamp 7e020260 CreateVolumeTexture 7e020278 UpdateSurface
        7e020284 GetFrontBufferData 7e0202b8 MultiplyTransform 7e0202c8 GetMaterial
        7e0202d0 GetLight 7e0202d8 GetLightEnable 7e0202e0 GetClipPlane
        7e0202ec CreateStateBlock 7e0202f0 BeginStateBlock 7e0202f4 EndStateBlock
        7e0202f8 SetClipStatus 7e0202fc GetClipStatus 7e020318 ValidateDevice
        7e02031c SetPaletteEntries 7e020320 GetPaletteEntries
        7e020324 SetCurrentTexturePalette 7e020328 GetCurrentTexturePalette
        7e020338 GetSoftwareVertexProcessing 7e02033c SetNPatchMode 7e020340 GetNPatchMode
        7e020350 DrawIndexedPrimitiveUP 7e020354 ProcessVertices
        7e020398 SetStreamSourceFreq 7e02039c GetStreamSourceFreq 7e0203cc DrawRectPatch
        7e0203d0 DrawTriPatch 7e0203d4 DeletePatch
    Direct3DSurface9
        7e020410 SetPrivateData 7e020414 GetPrivateData 7e020418 FreePrivateData
        7e02041c SetPriority 7e020420 GetPriority 7e020424 PreLoad 7e02043c GetDC
        7e020440 ReleaseDC
    Direct3DTexture9
        7e020510 SetPrivateData 7e020514 GetPrivateData 7e020518 FreePrivateData
        7e020538 SetAutoGenFilterType 7e02053c GetAutoGenFilterType
        7e020540 GenerateMipSubLevels 7e020554 AddDirtyRect
    Direct3DVertexBuffer9
        7e020610 SetPrivateData 7e020614 GetPrivateData 7e020618 FreePrivateData
        7e02061c SetPriority 7e020620 GetPriority
    Direct3DIndexBuffer9
        7e020690 SetPrivateData 7e020694 GetPrivateData 7e020698 FreePrivateData
        7e02069c SetPriority 7e0206a0 GetPriority
    Direct3DCubeTexture9
        7e020910 SetPrivateData 7e020914 GetPrivateData 7e020918 FreePrivateData
        7e020938 SetAutoGenFilterType 7e02093c GetAutoGenFilterType
        7e020940 GenerateMipSubLevels 7e020954 AddDirtyRect
";

/// Rows of the objects that the shader compiler of Windows makes (`d3dxreal.rs`): the bridge runs
/// on Linux only.
const ON_WINDOWS: &str = "
    D3DXBuffer
        7e020a00 QueryInterface 7e020a04 AddRef 7e020a08 Release 7e020a0c GetBufferPointer
        7e020a10 GetBufferSize
    D3DXConstantTable
        7e020a40 QueryInterface 7e020a44 AddRef 7e020a48 Release 7e020a4c GetBufferPointer
        7e020a50 GetBufferSize 7e020a54 GetDesc 7e020a58 GetConstantDesc
        7e020a5c GetSamplerIndex 7e020a60 GetConstant 7e020a64 GetConstantByName
        7e020a68 GetConstantElement 7e020a6c SetDefaults 7e020a70 SetValue 7e020a74 SetBool
        7e020a78 SetBoolArray 7e020a7c SetInt 7e020a80 SetIntArray 7e020a84 SetFloat
        7e020a88 SetFloatArray 7e020a8c SetVector 7e020a90 SetVectorArray 7e020a94 SetMatrix
        7e020a98 SetMatrixArray 7e020a9c SetMatrixPointerArray 7e020aa0 SetMatrixTranspose
        7e020aa4 SetMatrixTransposeArray 7e020aa8 SetMatrixTransposePointerArray
";

/// Rows of the tables that the engine's own drawing makes, for methods that these tables take from
/// another one (see [`objects`]): no object leads a DLL there.
const IN_NO_TABLE: &str = "
    Direct3DTexture9
        7e020b00 QueryInterface 7e020b04 AddRef 7e020b08 Release 7e020b0c GetDevice
    Direct3DCubeTexture9
        7e020b80 QueryInterface 7e020b84 AddRef 7e020b88 Release 7e020b8c GetDevice
        7e020b90 SetPrivateData 7e020b94 GetPrivateData 7e020b98 FreePrivateData
        7e020b9c SetPriority 7e020ba0 GetPriority 7e020ba4 PreLoad 7e020ba8 GetType
        7e020bac SetLOD 7e020bb0 GetLOD 7e020bb4 GetLevelCount 7e020bb8 SetAutoGenFilterType
        7e020bbc GetAutoGenFilterType 7e020bc0 GenerateMipSubLevels 7e020bc4 GetLevelDesc
    Direct3DSurface9
        7e020c00 QueryInterface 7e020c04 AddRef 7e020c08 Release 7e020c0c GetDevice
";

/// The addresses and names in one of the lists above. A line with one word names the interface.
fn listed(list: &str) -> BTreeSet<String> {
    let mut interface = "";
    let mut rows = BTreeSet::new();
    for line in list.lines() {
        match *line.split_whitespace().collect::<Vec<_>>() {
            [] => {}
            [name] => interface = name,
            ref words => {
                for row in words.chunks(2) {
                    assert!(rows.insert(format!("{} {interface}.{}", row[0], row[1])));
                }
            }
        }
    }
    rows
}

#[test]
fn every_device_method_a_dll_can_reach_has_its_row() {
    let rows = rows();
    let (e, tables) = objects(&rows);
    let mut wrong = vec![];
    for t in &tables {
        for (i, name) in t.names.iter().enumerate() {
            let at = e.mem.u32(t.table + 4 * i as u32);
            let fits = rows
                .get(&at)
                .is_some_and(|r| t.interfaces.contains(&r.0) && r.1 == name);
            if !fits {
                wrong.push(format!(
                    "{}.{name} (slot {i}) is at {at:08x}, and com.txt has {:?} there",
                    t.interfaces.last().unwrap(),
                    rows.get(&at)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    let not_there: BTreeSet<String> = rows
        .iter()
        .filter(|(at, _)| !e.is_registered(**at))
        .map(|(at, (interface, method))| format!("{at:08x} {interface}.{method}"))
        .collect();
    let known: BTreeSet<String> = [NOT_MADE, ON_WINDOWS, IN_NO_TABLE]
        .into_iter()
        .flat_map(listed)
        .collect();
    let lost: Vec<_> = not_there.difference(&known).collect();
    assert!(lost.is_empty(), "rows that lead to no method: {lost:#?}");
    let new: Vec<_> = known.difference(&not_there).collect();
    assert!(
        new.is_empty(),
        "these lead to a method now: take them out of the list they are in (NOT_MADE, \
         ON_WINDOWS or IN_NO_TABLE): {new:#?}"
    );
    let reached: BTreeSet<u32> = tables
        .iter()
        .flat_map(|t| (0..t.names.len() as u32).map(|i| e.mem.u32(t.table + 4 * i)))
        .collect();
    for row in listed(IN_NO_TABLE) {
        let at = u32::from_str_radix(&row[..8], 16).unwrap();
        assert!(!reached.contains(&at), "an object's table leads to {row}");
    }
    let no_row: Vec<String> = (0x7e00_0000..0x7e01_0000)
        .chain(0x7e02_0000..0x7e03_0000)
        .filter(|at| e.is_registered(*at) && !rows.contains_key(at))
        .map(|at| format!("{at:08x}"))
        .collect();
    assert!(no_row.is_empty(), "registered without a row: {no_row:?}");
}
