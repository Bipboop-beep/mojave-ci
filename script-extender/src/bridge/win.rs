//! Where a DLL's import comes from: the small 32-bit helper (nt.dll), the handlers here, the
//! engine's own
//! Windows functions, Wine's 32-bit C runtime (its folder: [`set_runtime`]); else a stub that
//! answers with the function's failure and says so (`refuse.rs`).
//!
//! Several threads may be in here at once. What the handlers keep for themselves has a lock of its
//! own, never held across a call of the engine or of a DLL.
use super::counts::{self, Failure};
use super::jit;
use super::memory;
use super::refuse;
use super::waits::WAITS;
use super::x86::{
    self, engine_function, import, modules, note, pop_of, put, run, stub, text, Call, Do, HostFn,
    TEXT,
};
use engine_core::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::string::String;
use std::sync::atomic::{AtomicU32, Ordering::*};
use std::sync::{Mutex, PoisonError};

type Table = HashMap<&'static str, AbiFn>;
/// The engine's Windows functions as they are.
pub fn engine_functions() -> Table {
    engine_platform::imports()
        .into_iter()
        .chain(engine_core::units::platform::imports())
        .map(|(_, name, f)| (name, f))
        .collect()
}
/// The Windows functions the DLLs get from the engine: its own, but for the main thread's waits
/// while the game's threads run one at a time.
fn engine_table() -> &'static Table {
    static T: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t = engine_functions();
        t.extend(WAITS.map(|(name, _, f)| (name, f)));
        t
    })
}
static RUNTIME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
/// The folder of Wine's 32-bit DLLs.
pub fn set_runtime(folder: PathBuf) {
    let _ = RUNTIME.set(folder);
}
/// Loads one of the C runtime's DLLs.
fn attach_runtime(e: &mut Engine, dll: &str) -> Result<&'static x86::Module, String> {
    let bytes = std::fs::read(
        RUNTIME
            .get()
            .ok_or("no folder for the C runtime")?
            .join(dll),
    )
    .map_err(|w| w.to_string())?;
    attach(e, dll, None, &bytes)
}
fn runtime(dll: &str) -> Option<&'static str> {
    if dll.starts_with("api-ms-win-crt") || dll.starts_with("ucrtbase") {
        return Some("ucrtbase.dll");
    }
    [
        "msvcp140_atomic_wait.dll",
        "msvcp140.dll",
        "vcruntime140.dll",
        "msvcp140_1.dll",
        "msvcp140_2.dll",
        "msvcp140_codecvt_ids.dll",
        "concrt140.dll",
        "msvcp_win.dll",
        "msvcr100.dll",
        "msvcp100.dll",
        "msvcr120.dll",
        "msvcp120.dll",
        "msvcr90.dll",
    ]
    .into_iter()
    .find(|d| *d == dll)
}
pub fn resolve(e: &mut Engine, dll: &str, name: &str) -> u32 {
    if let Some(d) = runtime(dll) {
        let m = match find(d) {
            Some(m) => m,
            None => attach_runtime(e, d).unwrap_or_else(|w| panic!("{d}: {w}")),
        };
        return m.exports.get(name).copied().unwrap_or_else(|| {
            note(format!("{d} has no {name}"));
            stub(name, 0, Do::Missing)
        });
    }
    if let Some(m) = find("nt.dll") {
        if let Some(&v) = m.exports.get(name) {
            if handler(name).is_none() {
                return v;
            }
        }
    }
    windows(name)
}
fn windows(name: &str) -> u32 {
    let pop = pop_of(name);
    if let Some(f) = handler(name) {
        return stub(name, pop.unwrap_or(0), Do::Host(f));
    }
    let Some(pop) = pop else {
        return stub(name, 0, Do::Missing);
    };
    if let Some(&f) = engine_table().get(name) {
        return stub(name, pop, Do::Engine(f, pop / 4, import(name)));
    }
    stub(name, pop, Do::Zero)
}
fn find(name: &str) -> Option<&'static x86::Module> {
    let n = name
        .rsplit(['\\', '/'])
        .next()
        .unwrap()
        .to_ascii_lowercase();
    modules().find(|m| m.name == n || m.name.strip_suffix(".dll") == Some(&n))
}
/// Loads a DLL and runs its `DllMain` (attach).
pub fn attach(
    e: &mut Engine,
    name: &str,
    file: Option<&Path>,
    bytes: &[u8],
) -> Result<&'static x86::Module, String> {
    // A damaged file must not end the game: what is wrong with it shows as an index out of range.
    let m = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        x86::load(e, name, file, bytes, resolve)
    }))
    .unwrap_or_else(|_| Err("the file is damaged or needs something that is missing".into()))?;
    if m.entry != 0 {
        let r = run(e, m.entry, &[m.base, 1, 0], 0, 0).map_err(|w| format!("DllMain: {w}"))?;
        if r.eax == 0 {
            return Err("DllMain answered FALSE".into());
        }
    }
    Ok(m)
}
pub fn wide(e: &Engine, at: u32) -> String {
    let mut s = Vec::new();
    let mut p = at;
    while e.mem.u16(p) != 0 {
        s.push(e.mem.u16(p));
        p += 2;
    }
    String::from_utf16_lossy(&s)
}
fn set_wide(e: &mut Engine, to: u32, room: u32, t: &str) -> u32 {
    let v: Vec<u8> = t
        .encode_utf16()
        .chain([0])
        .flat_map(|u| u.to_le_bytes())
        .collect();
    let n = v.len() as u32 / 2;
    if n > room {
        return n;
    }
    e.mem.write(to, &v);
    n - 1
}
fn set_text(e: &mut Engine, to: u32, room: u32, t: &str) -> u32 {
    let n = t.len() as u32 + 1;
    if n > room {
        return n;
    }
    e.mem.write(to, t.as_bytes());
    e.mem.set_u8(to + n - 1, 0);
    n - 1
}
/// A call of one of the engine's own Windows functions.
fn eng(e: &mut Engine, name: &str, words: &[u32]) -> u32 {
    let f = engine_table()
        .get(name)
        .copied()
        .unwrap_or_else(|| panic!("the engine has no {name}"));
    engine_function(e, f, import(name), words).eax
}
/// The error the engine's last call on this thread left.
fn last_error(e: &mut Engine) -> u32 {
    if e.real.is_some() {
        return eng(e, "GetLastError", &[]);
    }
    e.kernel.last_error
}
/// `GetAsyncKeyState` for the keys plugins ask for beside the engine's Tab and Alt: down as in the
/// keyboard state the game itself polled (`+0x18f8` of its controls, by scan code).
fn key_state(e: &mut Engine, key: u32) -> u32 {
    let codes: &[u32] = match key {
        0x10 => &[0x2a, 0x36], // either Shift
        0x53 => &[0x1f],       // S
        0xa2 => &[0x1d],       // left Ctrl
        _ => return eng(e, "GetAsyncKeyState", &[key]),
    };
    let controls = e.mem.u32(0x011f_35cc);
    let down = |code: &u32| e.mem.u8(controls + 0x18f8 + code) & 0x80 != 0;
    if controls != 0 && codes.iter().any(down) {
        0x8000
    } else {
        0
    }
}
/// Whether a `ShellExecuteA` opens a settings file, as nvse_stewie_tweaks does with its own when
/// left Ctrl, Shift and S are held at the start. Anything else, a program above all, is the
/// engine's to answer or to stop at.
pub fn opens_settings(e: &Engine, verb: u32, file: u32) -> bool {
    (verb == 0 || text(e, verb) == "open") && text(e, file).to_ascii_lowercase().ends_with(".ini")
}
/// The words of a `W` call with the path at argument `i` turned to the engine's code page, given to
/// the `A` function.
fn as_a(e: &mut Engine, name: &str, mut w: Vec<u32>, at: &[usize]) -> u32 {
    let t: Vec<Vec<u8>> = at
        .iter()
        .map(|&i| {
            if w[i] == 0 {
                vec![0; 520]
            } else {
                let mut b: Vec<u8> = wide(e, w[i])
                    .chars()
                    .map(|c| if (c as u32) < 256 { c as u8 } else { b'?' })
                    .collect();
                b.push(0);
                b
            }
        })
        .collect();
    e.with_stack(1100, |e, p| {
        let mut q = p.addr();
        for (k, &i) in at.iter().enumerate() {
            if w[i] != 0 {
                e.mem.write(q, &t[k]);
                w[i] = q;
                q += t[k].len() as u32;
            }
        }
        eng(e, name, &w)
    })
}
fn args(e: &Engine, c: &Call, n: u32) -> Vec<u32> {
    (0..n).map(|i| c.arg(e, i)).collect()
}
pub fn error(e: &mut Engine, n: u32) {
    let f = find("nt.dll").unwrap().exports["SetLastError"];
    let _ = run(e, f, &[n], 0, 0);
}
/// The engine's file functions leave their error in its own kernel; the DLLs ask nt.dll's.
fn file(e: &mut Engine, name: &str, w: &[u32]) -> u32 {
    let r = eng(e, name, w);
    let n = last_error(e);
    error(e, n);
    r
}
fn folder(e: &Engine) -> String {
    let _guard = engine_core::real_threads::kernel_guard(e);
    String::from_utf8_lossy(&e.kernel.current_directory).into_owned()
}
pub fn host_path(e: &Engine, p: &str) -> PathBuf {
    let p = p.strip_prefix("\\\\?\\").unwrap_or(p);
    let full = if p.as_bytes().get(1) == Some(&b':') {
        p.to_string()
    } else {
        format!("{}\\{}", folder(e), p.trim_start_matches(".\\"))
    };
    engine_platform::files::host_path(full.as_bytes())
}
/// The full path of `p`, a path as [`text`] reads it, as the engine's file functions take it.
fn game_path(e: &Engine, p: &str) -> Vec<u8> {
    let p = p.strip_prefix("\\\\?\\").unwrap_or(p);
    let name: Vec<u8> = p.chars().map(|c| c as u8).collect();
    let _guard = engine_core::real_threads::kernel_guard(e);
    engine_platform::files::full_path(e, &name)
}
/// The bytes of a file: as the game or a DLL wrote it in this run (the engine keeps such files in
/// its memory), else the player's own. None where the game finds none. [`host_path`] knows only
/// the disk.
fn contents(e: &Engine, p: &str) -> Option<Vec<u8>> {
    let path = game_path(e, p);
    let _guard = engine_core::real_threads::kernel_guard(e);
    engine_platform::files::read_whole(e, &path)
}
/// Its size alone, without reading a file on the disk, which may be a large archive.
fn size(e: &Engine, p: &str) -> u64 {
    let path = game_path(e, p);
    let _guard = engine_core::real_threads::kernel_guard(e);
    if engine_platform::files::made_in_this_run(e, &path) {
        return engine_platform::files::read_whole(e, &path).map_or(0, |b| b.len() as u64);
    }
    let file = engine_platform::files::host_path(&path);
    std::fs::metadata(file).map_or(0, |m| m.len())
}
/// Changes a `find` record of the A kind (0x140 bytes) to the W kind.
fn find_w(e: &mut Engine, from: u32, to: u32) {
    let b = e.mem.bytes(from, 44);
    e.mem.write(to, &b);
    let n = text(e, from + 44);
    set_wide(e, to + 44, 260, &n);
    e.mem.set_u16(to + 44 + 520, 0);
}
fn attributes(e: &mut Engine, a: u32, to: u32) -> u32 {
    let v = eng(e, "GetFileAttributesA", &[a]);
    if v == u32::MAX {
        error(e, 2);
        return 0;
    }
    let folder = v & 0x10 != 0;
    let n = if folder { 0 } else { size(e, &text(e, a)) };
    e.mem.write(to, &[0; 36]);
    for (o, x) in [
        (0, v),
        (4, 0xd000_0000),
        (8, 0x01d9_0000),
        (12, 0xd000_0000),
        (16, 0x01d9_0000),
        (20, 0xd000_0000),
        (24, 0x01d9_0000),
        (28, (n >> 32) as u32),
        (32, n as u32),
    ] {
        e.mem.set_u32(to + o, x);
    }
    1
}
fn module(e: &Engine, name: &str) -> u32 {
    let n = name
        .rsplit(['\\', '/'])
        .next()
        .unwrap()
        .to_ascii_lowercase();
    let _ = e;
    if n.is_empty() || n.starts_with("falloutnv") {
        return 0x0040_0000;
    }
    if let Some(d) = runtime(&n) {
        return find(d).map_or(0, |m| m.base);
    }
    if let Some(m) = find(&n) {
        return m.base;
    }
    if [
        "kernel32",
        "kernelbase",
        "ntdll",
        "user32",
        "api-ms-win-core",
        "advapi32",
        "gdi32",
        "shell32",
    ]
    .iter()
    .any(|d| n.starts_with(d))
    {
        return find("nt.dll").unwrap().base;
    }
    note(format!("no module {name}"));
    0
}
/// Loads a DLL unless it is there. One thread at a time, as under Windows' loader lock; the thread
/// that loads may load more on the way (`DllMain`, imports).
fn library(e: &mut Engine, name: &str) -> u32 {
    /// The thread that loads (its number and 1), and how deep it is in here.
    static LOADING: Mutex<(usize, u32)> = Mutex::new((0, 0));
    let loading = || LOADING.lock().unwrap_or_else(PoisonError::into_inner);
    let me = e.thread_index() + 1;
    loop {
        let mut l = loading();
        if l.1 == 0 || l.0 == me {
            *l = (me, l.1 + 1);
            break;
        }
        drop(l);
        eng(e, "Sleep", &[1]);
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| library_now(e, name)));
    loading().1 -= 1;
    r.unwrap_or_else(|stop| std::panic::resume_unwind(stop))
}
fn library_now(e: &mut Engine, name: &str) -> u32 {
    if let Some(m) = Some(name)
        .filter(|n| n.contains(['\\', '/']) || find(n).is_some())
        .and_then(find)
    {
        return m.base;
    }
    if let Some(d) = runtime(&name.to_ascii_lowercase()) {
        return find(d)
            .or_else(|| attach_runtime(e, d).ok())
            .map_or(0, |m| m.base);
    }
    let p = host_path(e, name);
    if !p.is_file() {
        let m = module(e, name);
        if m == 0 {
            error(e, 126);
        }
        return m;
    }
    let name = p.file_name().unwrap().to_string_lossy().into_owned();
    match std::fs::read(&p)
        .map_err(|w| w.to_string())
        .and_then(|b| attach(e, &name, Some(&p), &b))
    {
        Ok(m) => {
            eprintln!("script extender: {name} is loaded");
            m.base
        }
        Err(w) => {
            eprintln!("script extender: {name} could not be loaded: {w}");
            counts::failed(u8::MAX, Failure::GaveUp, 1, || {
                format!("{name} could not be loaded: {w}")
            });
            error(e, 1114);
            0
        }
    }
}
fn proc_address(e: &mut Engine, m: u32, n: u32) -> u32 {
    let name = if n < 0x1_0000 {
        format!("#{n}")
    } else {
        text(e, n)
    };
    if let Some(x) = modules().find(|x| x.base == m && x.name != "nt.dll") {
        return match x.exports.get(&name) {
            Some(&v) => v,
            None => {
                let s = x.name.clone();
                if !name.starts_with("NVSE") {
                    note(format!("GetProcAddress: no {name} in {s}"));
                }
                error(e, 127);
                0
            }
        };
    }
    if let Some(&v) = find("nt.dll").unwrap().exports.get(&name) {
        return v;
    }
    if handler(&name).is_some()
        || engine_table().contains_key(name.as_str()) && pop_of(&name).is_some()
    {
        return windows(&name);
    }
    note(format!("GetProcAddress: none for {name}"));
    error(e, 127);
    0
}
const GAME_PROC: u32 = 0x0086_a0a0;
/// The window procedure in force.
static WNDPROC: AtomicU32 = AtomicU32::new(GAME_PROC);
/// The game's window procedure, once a DLL has put its own in front.
fn window_message(e: &mut Engine, w: &[u32]) -> Ret {
    let p = WNDPROC.load(Acquire);
    if p == GAME_PROC {
        x86::original(p);
    }
    run(e, p, w, 0, 0).unwrap_or_else(|m| panic!("window procedure: {m}"))
}
/// The file mappings: their handles are [`MAPPING`] and four times their number here.
static MAPS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
const MAPPING: u32 = 0x5a00_0000;
fn section(e: &mut Engine, path: &str, key: Option<&str>) -> Option<Vec<String>> {
    let t = contents(e, path)?;
    let t: String = t.iter().map(|&b| b as char).collect();
    let names = |l: &str| {
        l.trim()
            .strip_prefix('[')
            .and_then(|l| l.split(']').next())
            .map(|s| s.trim().to_string())
    };
    match key {
        None => Some(t.lines().filter_map(names).collect()),
        Some(k) => {
            let mut on = false;
            let mut v = vec![];
            for l in t.lines() {
                if let Some(n) = names(l) {
                    on = n.eq_ignore_ascii_case(k);
                    continue;
                }
                let l = l.trim();
                if on && !l.is_empty() && !l.starts_with(';') {
                    v.push(l.to_string());
                }
            }
            Some(v)
        }
    }
}
fn list(e: &mut Engine, v: Vec<String>, to: u32, room: u32) -> u32 {
    let mut b: Vec<u8> = v
        .iter()
        .flat_map(|s| s.chars().map(|c| c as u8).chain([0]))
        .collect();
    if b.len() + 1 > room as usize {
        b.truncate(room as usize - 2);
        b.push(0);
    }
    let n = b.len() as u32;
    b.push(0);
    if n == 0 {
        b.push(0);
    }
    e.mem.write(to, &b);
    n
}

/// The engine's function `name` on the critical section that nt.dll asks about.
fn section_call(e: &mut Engine, c: &Call, name: &str) -> u32 {
    let section = c.arg(e, 0);
    eng(e, name, &[section])
}

/// A DLL may have changed the code in this range: it runs as it is now. An address of 0 stands for
/// all memory (`FlushInstructionCache`).
fn code_changed(e: &mut Engine, at: u32, size: u32) {
    let end = if at == 0 {
        u32::MAX
    } else {
        at.saturating_add(size)
    };
    x86::take_patches_in(e, at..end);
}

fn handler(name: &str) -> Option<HostFn> {
    Some(match name {
        // --- nt.dll's own questions ---
        "hSleep" => |e, c| {
            let n = c.arg(e, 0);
            eng(e, "Sleep", &[n])
        },
        // The `n`th wait for the same lock. Where threads run in turn, each wait sleeps: to yield
        // first would change the order of their turns.
        "hNap" => |e, c| match c.arg(e, 0) {
            _ if e.real.is_none() => eng(e, "Sleep", &[1]),
            ..64 => {
                std::hint::spin_loop();
                0
            }
            n => eng(e, "Sleep", &[(n >= 80) as u32]),
        },
        "hTid" => |e, _| eng(e, "GetCurrentThreadId", &[]),
        "hSlot" => |e, _| e.thread_index() as u32,
        // The engine keeps who holds a section beside the game's memory: a lock of a plugin's own
        // making would not keep the game out.
        "hInitSection" => |e, c| section_call(e, c, "InitializeCriticalSection"),
        "hDeleteSection" => |e, c| section_call(e, c, "DeleteCriticalSection"),
        "hEnterSection" => |e, c| section_call(e, c, "EnterCriticalSection"),
        "hTrySection" => |e, c| section_call(e, c, "TryEnterCriticalSection"),
        "hLeaveSection" => |e, c| section_call(e, c, "LeaveCriticalSection"),
        "hNow" => |e, c| {
            let w = args(e, c, 1);
            eng(e, "GetSystemTimeAsFileTime", &w)
        },
        "hPages" => |e, c| memory::pages(c.arg(e, 0)),
        // `VirtualAlloc(address, size, type)` with an address: the engine's own gives a place only
        // where nothing is. The protection stays in nt.c: the engine takes the game's alone
        // (`PAGE_READWRITE`), and code runs in any memory here.
        "hPagesAt" => |e, c| {
            let w = args(e, c, 3);
            if let Some(answer) = memory::without_the_engine(e, w[0], w[1], w[2]) {
                return answer;
            }
            let kind = w[2] & (memory::COMMIT | memory::RESERVE);
            let got = eng(e, "VirtualAlloc", &[w[0], w[1], kind, 4]);
            if got != 0 && kind & memory::RESERVE != 0 {
                jit::open_low(got, w[0] + w[1]);
            }
            got
        },
        "hNote" => |e, c| {
            note(format!("nt.dll: {}", text(e, c.arg(e, 0))));
            0
        },
        "hUnhandled" => |e, c| {
            let r = c.arg(e, 0);
            let w = args(
                e,
                &Call {
                    name: String::new(),
                    esp: r.wrapping_sub(4),
                },
                10,
            );
            let mut st = vec![];
            let mut p = c.esp;
            while st.len() < 24 && e.mem.is_mapped(p) && p < c.esp + 0x3000 {
                let v = e.mem.u32(p);
                if x86::module_at(v).is_some_and(|m| m.code.iter().any(|r| r.contains(&v)))
                    || TEXT.contains(&v)
                {
                    st.push(x86::place(v));
                }
                p += 4;
            }
            counts::failed(counts::row(w[3]), Failure::Fault, 1, || {
                format!(
                    "exception {:08x} at {} that nothing handles",
                    w[0],
                    x86::place(w[3])
                )
            });
            panic!(
                "unhandled exception {:08x} at {} info {:x?}; stack: {}",
                w[0],
                x86::place(w[3]),
                &w[5..],
                st.join(", ")
            )
        },
        // --- modules ---
        "GetModuleHandleA" => |e, c| {
            let n = c.arg(e, 0);
            let t = if n == 0 { String::new() } else { text(e, n) };
            module(e, &t)
        },
        "GetModuleHandleW" => |e, c| {
            let n = c.arg(e, 0);
            let t = if n == 0 { String::new() } else { wide(e, n) };
            module(e, &t)
        },
        "GetModuleHandleExW" | "GetModuleHandleExA" => |e, c| {
            let (f, n, to) = (c.arg(e, 0), c.arg(e, 1), c.arg(e, 2));
            let m = if f & 4 != 0 {
                x86::module_at(n).map_or(0x0040_0000, |m| m.base)
            } else {
                let t = if n == 0 {
                    String::new()
                } else if c.name.ends_with('W') {
                    wide(e, n)
                } else {
                    text(e, n)
                };
                module(e, &t)
            };
            e.mem.set_u32(to, m);
            (m != 0) as u32
        },
        "LoadLibraryA" | "LoadLibraryExA" => |e, c| {
            let n = c.arg(e, 0);
            let t = text(e, n);
            library(e, &t)
        },
        "LoadLibraryW" | "LoadLibraryExW" => |e, c| {
            let n = c.arg(e, 0);
            let t = wide(e, n);
            library(e, &t)
        },
        "FreeLibrary" => |_, _| 1,
        // Nothing is unloaded here, and the call never comes back: the thread ends.
        "FreeLibraryAndExitThread" => |e, c| {
            let code = c.arg(e, 1);
            eng(e, "ExitThread", &[code])
        },
        "GetProcAddress" => |e, c| {
            let (m, n) = (c.arg(e, 0), c.arg(e, 1));
            proc_address(e, m, n)
        },
        "GetModuleFileNameA" | "GetModuleFileNameW" => |e, c| {
            let (m, to, room) = (c.arg(e, 0), c.arg(e, 1), c.arg(e, 2));
            let t = match modules().find(|x| x.base == m) {
                Some(x86::Module {
                    file: Some(file), ..
                }) => engine_core::exe::game_view(file),
                Some(x) => format!("C:\\Windows\\SysWOW64\\{}", x.name),
                None => format!("{}\\FalloutNV.exe", folder(e)),
            };
            if c.name.ends_with('W') {
                set_wide(e, to, room, &t)
            } else {
                set_text(e, to, room, &t)
            }
        },
        "GetSystemDirectoryA" | "GetWindowsDirectoryA" => |e, c| {
            let (to, n) = (c.arg(e, 0), c.arg(e, 1));
            set_text(e, to, n, "C:\\Windows\\SysWOW64")
        },
        "GetSystemDirectoryW" => |e, c| {
            let (to, n) = (c.arg(e, 0), c.arg(e, 1));
            set_wide(e, to, n, "C:\\Windows\\SysWOW64")
        },
        "GetCurrentDirectoryW" => |e, c| {
            let t = folder(e);
            let (n, to) = (c.arg(e, 0), c.arg(e, 1));
            set_wide(e, to, n, &t)
        },
        "GetCurrentDirectoryA" => |e, c| {
            let t = folder(e);
            let (n, to) = (c.arg(e, 0), c.arg(e, 1));
            set_text(e, to, n, &t)
        },
        "VirtualProtect" => |e, c| {
            code_changed(e, c.arg(e, 0), c.arg(e, 1));
            let old = c.arg(e, 3);
            if old != 0 {
                e.mem.set_u32(old, 0x40);
            }
            1
        },
        "VirtualProtectEx" => |e, c| {
            code_changed(e, c.arg(e, 1), c.arg(e, 2));
            let old = c.arg(e, 4);
            if old != 0 {
                e.mem.set_u32(old, 0x40);
            }
            1
        },
        "VirtualQuery" => memory::query,
        "VirtualFree" => |e, c| {
            let w = args(e, c, 3);
            let (done, failed) = match memory::free(e, w[0], w[1], w[2]) {
                Ok(true) => (1, 0),
                Ok(false) => (eng(e, "VirtualFree", &w), 487),
                Err(failed) => (0, failed),
            };
            if done == 0 {
                error(e, failed);
            }
            done
        },
        "FlushInstructionCache" => |e, c| {
            code_changed(e, c.arg(e, 1), c.arg(e, 2));
            1
        },
        "WriteProcessMemory" => |e, c| {
            let (to, from, n) = (c.arg(e, 1), c.arg(e, 2), c.arg(e, 3));
            let f = find("vcruntime140.dll").unwrap().exports["memcpy"];
            let _ = run(e, f, &[to, from, n], 0, 0);
            1
        },
        "ReadProcessMemory" => |e, c| {
            let (from, to, n) = (c.arg(e, 1), c.arg(e, 2), c.arg(e, 3));
            let b = x86::guest(e, from, n);
            e.mem.write(to, &b);
            1
        },
        "OutputDebugStringA" | "OutputDebugStringW" => |_, _| 0,
        "MessageBoxA" => |e, c| {
            eprintln!(
                "MCI: a mod says: {}: {}",
                text(e, c.arg(e, 2)),
                text(e, c.arg(e, 1))
            );
            1
        },
        "MessageBoxW" => |e, c| {
            let said = |e: &Engine, at: u32| match at {
                0 => String::new(),
                _ => wide(e, at),
            };
            let (title, body) = (c.arg(e, 2), c.arg(e, 1));
            eprintln!("MCI: a mod says: {}: {}", said(e, title), said(e, body));
            1
        },
        // In the words the host knows as an end the game asked for, not a stop.
        "ExitProcess" | "TerminateProcess" => |e, c| {
            let code = c.arg(e, u32::from(c.name == "TerminateProcess"));
            let from = x86::place(e.mem.u32(c.esp));
            panic!("ExitProcess({code}): the game ended its process ({from} asked for it)")
        },
        // --- files: the engine's own functions, which keep every write out of the game's folder
        // ---
        "CreateFileA" => |e, c| {
            let w = args(e, c, 7);
            file(e, "CreateFileA", &w)
        },
        "CreateFileW" => |e, c| {
            let w = args(e, c, 7);
            let r = as_a(e, "CreateFileA", w, &[0]);
            let n = last_error(e);
            error(e, n);
            r
        },
        "CreateFile2" => |e, c| {
            let w = args(e, c, 5);
            let r = as_a(
                e,
                "CreateFileA",
                vec![w[0], w[1], w[2], 0, w[3], 0x80, 0],
                &[0],
            );
            let n = last_error(e);
            error(e, n);
            r
        },
        "ReadFile" | "WriteFile" => |e, c| {
            let w = args(e, c, 5);
            file(
                e,
                if c.name == "ReadFile" {
                    "ReadFile"
                } else {
                    "WriteFile"
                },
                &w,
            )
        },
        "SetFilePointer" => |e, c| {
            let w = args(e, c, 4);
            error(e, 0);
            eng(e, "SetFilePointer", &w)
        },
        "SetFilePointerEx" => |e, c| {
            let w = args(e, c, 5);
            e.with_stack(8, |e, p| {
                let p = p.addr();
                e.mem.set_u32(p, w[2]);
                let lo = eng(e, "SetFilePointer", &[w[0], w[1], p, w[4]]);
                if w[3] != 0 {
                    let hi = e.mem.u32(p);
                    e.mem.set_u32(w[3], lo);
                    e.mem.set_u32(w[3] + 4, hi);
                }
                1
            })
        },
        "GetFileSize" => |e, c| {
            let w = args(e, c, 2);
            e.with_stack(8, |e, p| {
                let p = p.addr();
                if eng(e, "GetFileSizeEx", &[w[0], p]) == 0 {
                    return u32::MAX;
                }
                if w[1] != 0 {
                    let h = e.mem.u32(p + 4);
                    e.mem.set_u32(w[1], h);
                }
                e.mem.u32(p)
            })
        },
        "GetFileInformationByHandleEx" => |e, c| {
            let w = args(e, c, 4);
            e.mem.write(w[2], &vec![0; w[3] as usize]);
            if w[1] == 1 {
                eng(e, "GetFileSizeEx", &[w[0], w[2]]);
                let (l, h) = (e.mem.u32(w[2]), e.mem.u32(w[2] + 4));
                e.mem.set_u32(w[2] + 8, l);
                e.mem.set_u32(w[2] + 12, h);
                e.mem.set_u32(w[2] + 16, 1);
            }
            1
        },
        "GetFileAttributesA" => |e, c| {
            let w = args(e, c, 1);
            file(e, "GetFileAttributesA", &w)
        },
        "GetFileAttributesW" => |e, c| {
            let w = args(e, c, 1);
            let r = as_a(e, "GetFileAttributesA", w, &[0]);
            if r == u32::MAX {
                error(e, 2);
            }
            r
        },
        "GetFileAttributesExA" => |e, c| {
            let w = args(e, c, 3);
            attributes(e, w[0], w[2])
        },
        "GetFileAttributesExW" => |e, c| {
            let w = args(e, c, 3);
            let mut b: Vec<u8> = wide(e, w[0]).chars().map(|c| c as u8).collect();
            b.push(0);
            e.with_stack(b.len() as u32, |e, p| {
                e.mem.write(p.addr(), &b);
                attributes(e, p.addr(), w[2])
            })
        },
        "PathIsDirectoryA" | "PathFileExistsA" => |e, c| {
            let w = args(e, c, 1);
            let r = eng(e, "GetFileAttributesA", &w);
            (r != u32::MAX && (c.name == "PathFileExistsA" || r & 0x10 != 0)) as u32
        },
        "FindFirstFileA" => |e, c| {
            let w = args(e, c, 2);
            file(e, "FindFirstFileA", &w)
        },
        "FindFirstFileExA" => |e, c| {
            let w = args(e, c, 3);
            file(e, "FindFirstFileA", &[w[0], w[2]])
        },
        "FindFirstFileW" | "FindFirstFileExW" => |e, c| {
            let (n, to) = (
                c.arg(e, 0),
                c.arg(e, if c.name == "FindFirstFileW" { 1 } else { 2 }),
            );
            e.with_stack(0x140, |e, p| {
                let p = p.addr();
                let h = as_a(e, "FindFirstFileA", vec![n, p], &[0]);
                let n = last_error(e);
                error(e, n);
                if h != u32::MAX {
                    find_w(e, p, to);
                }
                h
            })
        },
        "FindNextFileA" => |e, c| {
            let w = args(e, c, 2);
            file(e, "FindNextFileA", &w)
        },
        "FindNextFileW" => |e, c| {
            let w = args(e, c, 2);
            e.with_stack(0x140, |e, p| {
                let p = p.addr();
                let h = file(e, "FindNextFileA", &[w[0], p]);
                if h != 0 {
                    find_w(e, p, w[1]);
                }
                h
            })
        },
        "CreateDirectoryW" | "DeleteFileW" => |e, c| {
            let w = args(e, c, 2);
            let n = if c.name == "DeleteFileW" { 1 } else { 2 };
            let a = if n == 1 {
                "DeleteFileA"
            } else {
                "CreateDirectoryA"
            };
            as_a(e, a, w[..n].to_vec(), &[0])
        },
        "MoveFileExA" => |e, c| {
            let w = args(e, c, 2);
            if w[1] == 0 {
                eng(e, "DeleteFileA", &w[..1])
            } else {
                eng(e, "DeleteFileA", &w[1..]);
                file(e, "MoveFileA", &w)
            }
        },
        "MoveFileExW" => |e, c| {
            let w = args(e, c, 2);
            as_a(e, "DeleteFileA", vec![w[1]], &[0]);
            as_a(e, "MoveFileA", w, &[0, 1])
        },
        // The engine makes names full in its own drive, by rules measured on Windows. Another
        // drive's name goes the same way under that drive's letter; its current folder is its root.
        "GetFullPathNameA" => |e, c| {
            let mut w = args(e, c, 4);
            let (room, to, part) = (w[1], w[2], w[3]);
            let mut t = e.mem.cstr(w[0]);
            t.iter_mut()
                .filter(|b| **b == b'/')
                .for_each(|b| *b = b'\\');
            if t.starts_with(br"\\") {
                let n = t.len() as u32;
                if n >= room {
                    return n + 1;
                }
                if part != 0 {
                    let text: String = t.iter().map(|&b| b as char).collect();
                    let name = refuse::name_elsewhere(&text);
                    e.mem.set_u32(part, name.map_or(0, |k| to + n - k as u32));
                }
                t.push(0);
                e.mem.write(to, &t);
                return n;
            }
            let (ours, theirs) = (
                folder(e).bytes().next().unwrap_or(0),
                t.first().copied().unwrap_or(0),
            );
            let other = theirs.is_ascii_alphabetic()
                && !theirs.eq_ignore_ascii_case(&ours)
                && t.get(1) == Some(&b':');
            let n = if other {
                t[0] = ours;
                if t.get(2) != Some(&b'\\') {
                    t.insert(2, b'\\');
                }
                t.push(0);
                e.with_stack((t.len() as u32 + 3) & !3, |e, p| {
                    w[0] = p.addr();
                    e.mem.write(w[0], &t);
                    eng(e, "GetFullPathNameA", &w)
                })
            } else {
                eng(e, "GetFullPathNameA", &w)
            };
            if n == 0 {
                let failed = last_error(e);
                error(e, failed);
            } else if other && n < room {
                e.mem.set_u8(to, theirs);
            }
            n
        },
        "GetFullPathNameW" => |e, c| {
            let (n, room, to, part) = (c.arg(e, 0), c.arg(e, 1), c.arg(e, 2), c.arg(e, 3));
            let t = wide(e, n).replace('/', "\\");
            if t.starts_with(r"\\") {
                let n = set_wide(e, to, room, &t);
                if n < room && part != 0 {
                    let name = refuse::name_elsewhere(&t);
                    e.mem
                        .set_u32(part, name.map_or(0, |k| to + 2 * (n - k as u32)));
                }
                return n;
            }
            let t = if t.as_bytes().get(1) == Some(&b':') {
                t
            } else {
                format!("{}\\{}", folder(e), t.trim_start_matches(".\\"))
            };
            let k = t.rfind('\\').map_or(0, |i| i + 1);
            if part != 0 {
                e.mem.set_u32(part, to + 2 * k as u32);
            }
            set_wide(e, to, room, &t)
        },
        "SetEndOfFile" | "FlushFileBuffers" => |_, _| 1,
        "GetTempPathA" => |e, c| {
            let (n, to) = (c.arg(e, 0), c.arg(e, 1));
            set_text(e, to, n, "C:\\Temp\\")
        },
        // A mapping is the file read into memory; a write to it does not go back.
        "CreateFileMappingA" | "CreateFileMappingW" => |e, c| {
            let (h, n) = (c.arg(e, 0), c.arg(e, 4));
            e.with_stack(16, |e, p| {
                let p = p.addr();
                let size = if h == u32::MAX {
                    n
                } else {
                    eng(e, "GetFileSizeEx", &[h, p]);
                    e.mem.u32(p)
                };
                if size == 0 {
                    return 0;
                }
                let at = memory::pages(size + 16);
                if at == 0 {
                    return 0;
                }
                if h != u32::MAX {
                    // Windows maps a file without moving where it stands: the game may read on.
                    // `p + 8` holds the upper half of the position.
                    e.mem.set_u32(p + 8, 0);
                    let stood = eng(e, "SetFilePointer", &[h, 0, p + 8, 1]);
                    eng(e, "SetFilePointer", &[h, 0, 0, 0]);
                    eng(e, "ReadFile", &[h, at, size, p, 0]);
                    eng(e, "SetFilePointer", &[h, stood, p + 8, 0]);
                }
                let mut maps = MAPS.lock().unwrap_or_else(PoisonError::into_inner);
                maps.push(at);
                MAPPING + 4 * (maps.len() as u32 - 1)
            })
        },
        "MapViewOfFile" => |e, c| {
            let maps = MAPS.lock().unwrap_or_else(PoisonError::into_inner);
            let n = c.arg(e, 0).wrapping_sub(MAPPING);
            let at = maps.get((n / 4) as usize).filter(|_| n % 4 == 0);
            at.map_or(0, |a| a + c.arg(e, 3))
        },
        "UnmapViewOfFile" => |_, _| 1,
        "CloseHandle" => |e, c| {
            let h = c.arg(e, 0);
            if h & 0xff00_0000 == MAPPING {
                return 1;
            }
            eng(e, "CloseHandle", &[h])
        },
        "MapAndLoad" => |e, c| {
            let (n, to) = (c.arg(e, 0), c.arg(e, 2));
            let mut t = text(e, n);
            let d = c.arg(e, 1);
            if d != 0 && !t.contains('\\') {
                t = format!("{}\\{t}", text(e, d).trim_end_matches('\\'));
            }
            let Some(b) = contents(e, &t) else {
                note(format!("MapAndLoad: no {t}"));
                return 0;
            };
            let at = memory::pages(b.len() as u32 + 16);
            if at == 0 {
                return 0;
            }
            e.mem.write(at, &b);
            let nt = at + e.mem.u32(at + 60);
            let sec = nt + 24 + e.mem.u16(nt + 20) as u32;
            for (i, v) in [
                n,
                u32::MAX,
                at,
                nt,
                sec,
                e.mem.u16(nt + 6) as u32,
                sec,
                e.mem.u16(nt + 22) as u32,
                0,
                0,
                0,
                b.len() as u32,
            ]
            .into_iter()
            .enumerate()
            {
                e.mem.set_u32(to + 4 * i as u32, v);
            }
            1
        },
        "UnMapAndLoad" => |_, _| 1,
        // --- INI files ---
        "GetPrivateProfileSectionNamesA" => |e, c| {
            let w = args(e, c, 3);
            let p = text(e, w[2]);
            let v = section(e, &p, None).unwrap_or_default();
            list(e, v, w[0], w[1])
        },
        "GetPrivateProfileSectionA" => |e, c| {
            let w = args(e, c, 4);
            let (k, p) = (text(e, w[0]), text(e, w[3]));
            let v = section(e, &p, Some(&k)).unwrap_or_default();
            list(e, v, w[1], w[2])
        },
        // --- clocks and threads not in the engine's table ---
        "GetTickCount64" => |e, _| eng(e, "GetTickCount", &[]),
        "GetSystemTimePreciseAsFileTime" => |e, c| {
            let w = args(e, c, 1);
            eng(e, "GetSystemTimeAsFileTime", &w)
        },
        "QueryPerformanceCounter" | "QueryPerformanceFrequency" => |e, c| {
            let w = args(e, c, 1);
            eng(
                e,
                if c.name.ends_with('r') {
                    "QueryPerformanceCounter"
                } else {
                    "QueryPerformanceFrequency"
                },
                &w,
            )
        },
        "WaitForSingleObjectEx" => |e, c| {
            let w = args(e, c, 2);
            eng(e, "WaitForSingleObject", &w)
        },
        "CreateEventW" => |e, c| {
            let w = args(e, c, 3);
            eng(e, "CreateEventA", &[w[0], w[1], w[2], 0])
        },
        "CreateEventExW" => |e, c| {
            let f = c.arg(e, 2);
            eng(e, "CreateEventA", &[0, f & 1, f >> 1 & 1, 0])
        },
        "CreateToolhelp32Snapshot" => |_, _| u32::MAX,
        "GetKeyboardState" => |e, c| {
            let p = c.arg(e, 0);
            e.mem.write(p, &[0; 256]);
            1
        },
        "GetKeyboardLayout" => |_, _| 0x0409_0409,
        "GetWindowLongA" => |e, c| {
            let w = args(e, c, 2);
            if w[1] as i32 == -4 {
                return WNDPROC.load(Acquire);
            }
            eng(e, "GetWindowLongA", &w)
        },
        "SetWindowLongA" => |e, c| {
            let w = args(e, c, 3);
            if w[1] as i32 != -4 {
                note(format!("SetWindowLongA({}) ignored", w[1] as i32));
                return 0;
            }
            let old = WNDPROC.swap(w[2], AcqRel);
            x86::register(e, GAME_PROC, window_message);
            old
        },
        "CallWindowProcA" => |e, c| {
            let w = args(e, c, 5);
            if w[0] == GAME_PROC {
                x86::original(GAME_PROC);
            }
            run(e, w[0], &w[1..], 0, 0).map_or_else(|m| panic!("window procedure: {m}"), |r| r.eax)
        },
        // The game's window, always: the engine tells the game nothing of a lost focus either. A
        // plugin compares it with the handle the game keeps, and one mutes the game if they differ.
        "GetForegroundWindow" => |e, _| {
            let _guard = engine_core::real_threads::kernel_guard(e);
            e.kernel.main_window
        },
        "GetAsyncKeyState" => |e, c| key_state(e, c.arg(e, 0)),
        // Nothing is opened on the player's desktop: 31, no program for this kind of file.
        "ShellExecuteA" => |e, c| {
            let w = args(e, c, 6);
            if !opens_settings(e, w[1], w[2]) {
                return eng(e, "ShellExecuteA", &w);
            }
            note(format!("not opened for a plugin: {}", text(e, w[2])));
            31
        },
        "FormatMessageA" => |e, c| {
            let (f, to, n) = (c.arg(e, 0), c.arg(e, 4), c.arg(e, 5));
            let t = format!("error {}", c.arg(e, 2));
            if f & 0x100 != 0 {
                let p = put(e, format!("{t}\0").as_bytes());
                e.mem.set_u32(to, p);
                t.len() as u32
            } else {
                set_text(e, to, n, &t)
            }
        },
        "GetComputerNameA" => |e, c| {
            let (to, n) = (c.arg(e, 0), c.arg(e, 1));
            e.mem.set_u32(n, 2);
            set_text(e, to, 3, "PC");
            1
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(e: &mut Engine, name: &str, words: &[u32]) -> u32 {
        let esp = e.mem.alloc(4 + 4 * words.len() as u32);
        for (i, &word) in words.iter().enumerate() {
            e.mem.set_u32(esp + 4 + 4 * i as u32, word);
        }
        let name = name.to_owned();
        handler(&name).expect("an answer of the bridge's own")(e, &Call { name, esp })
    }

    /// As itr-nvse asks (`100166b1`): it mutes the game while the window in front is not the handle
    /// the game keeps (`+8` of its `Main`, `011dea0c`).
    #[test]
    fn the_window_in_front_is_the_games() {
        let mut e = Engine::new();
        e.map(0x011d_e000, 0x1000);
        let main = e.mem.alloc(0x10);
        e.kernel.main_window = 0x94;
        e.mem.set_u32(main + 8, 0x94);
        e.mem.set_u32(0x011d_ea0c, main);
        assert_eq!(ask(&mut e, "GetForegroundWindow", &[]), 0x94);
    }

    /// With the game's window in front, nvse_stewie_tweaks asks for left Ctrl, Shift and S.
    #[test]
    fn a_plugin_sees_the_keys_the_game_polled() {
        let mut e = Engine::new();
        e.map(0x011f_3000, 0x1000);
        assert_eq!(ask(&mut e, "GetAsyncKeyState", &[0xa2]), 0);
        let controls = e.mem.alloc(0x1c00);
        e.mem.set_u32(0x011f_35cc, controls);
        for (key, code) in [(0xa2, 0x1d), (0x10, 0x2a), (0x10, 0x36), (0x53, 0x1f)] {
            assert_eq!(ask(&mut e, "GetAsyncKeyState", &[key]), 0);
            e.mem.set_u8(controls + 0x18f8 + code, 0x80);
            assert_eq!(ask(&mut e, "GetAsyncKeyState", &[key]), 0x8000);
            e.mem.set_u8(controls + 0x18f8 + code, 0);
        }
    }

    /// As nvse_stewie_tweaks asks (`10074cef`): no verb, its settings file. It reads no answer.
    #[test]
    fn a_settings_file_is_not_opened_and_a_program_not_answered_for() {
        let mut e = Engine::new();
        let mut word = |t: &str| {
            let at = e.mem.alloc(t.len() as u32 + 1);
            e.mem.set_cstr(at, t.as_bytes());
            at
        };
        let (ini, program) = (word("Z:\\Plugins\\A.INI"), word("Z:\\a.exe"));
        let (open, runas) = (word("open"), word("runas"));
        assert_eq!(ask(&mut e, "ShellExecuteA", &[0, 0, ini, 0, 0, 5]), 31);
        assert!(opens_settings(&e, open, ini));
        assert!(!opens_settings(&e, runas, ini));
        assert!(!opens_settings(&e, 0, program));
    }
}
