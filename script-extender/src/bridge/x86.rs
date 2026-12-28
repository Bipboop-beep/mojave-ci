//! Runs original 32-bit DLLs (xNVSE, its plugins, a C runtime) over the engine's guest memory.
//! Only two kinds of code run here as x86: the DLLs, and whole game functions a DLL has written
//! into. Every other game
//! function, and every Windows call the engine has, is the engine's own native code.
//!
//! **Threads.** What this file knows is of three kinds:
//! - [`Fixed`]: set at the start, or added to and never changed after ([`Module`], [`Stub`]). Read
//!   without a lock.
//! - [`State`]: everything that changes, the translator ([`Jit`]) included, behind one lock
//!   ([`state`]). No lock of the game, a plugin or Windows is taken under it, and nobody holds it
//!   while their code runs, so it cannot be part of a deadlock. What runs all the time does not
//!   take it: translated code, calls in both directions once they are known.
//! - Each thread's own: its x86 stack, thread block and registers, by [`Engine::thread_index`].
//!
//! With real threads the engine's Windows functions are called through the game's import places
//! (`Do::Engine`), where the engine has put the versions for threads side by side.
use super::counts::{self, Failure, Work};
use super::jit::{self, Ctx, Jit, CTX};
use super::listing::Lister;
use super::refuse;
use engine_core::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::string::String;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering::*};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

pub const TEXT: std::ops::Range<u32> = 0x0040_0000..0x00fd_f000;
/// Threads in a session: none gets the place of one that ended. The stacks reach to `BIG`, the
/// thread blocks from `DATA` to `STUBS`.
pub const THREADS: u32 = 256;
const STACKS: u32 = 0x0800_0000; // 256 KB for each game thread
const TEBS: u32 = 0x0790_0000; // 8 KB for each: the thread block, then its TLS array
const DATA: u32 = 0x0780_0000;
pub const STUBS: u32 = 0x07b0_0000; // stubs of eight `hlt`s
pub const DLLS: std::ops::Range<u32> = 0x0380_0000..0x0780_0000;
// what may hold code: small allocations
const PAGES: std::ops::Range<u32> = 0x0140_0000..0x0380_0000;
// the DLLs' heaps and other large allocations
const BIG: std::ops::Range<u32> = 0x0c00_0000..0x1000_0000;

pub type HostFn = fn(&mut Engine, &Call) -> u32;
#[derive(Clone, Copy)]
pub enum Do {
    Host(HostFn),
    /// One of the engine's Windows functions: itself, the words it reads, and the place of the
    /// game's import of it (0: the game has none).
    Engine(AbiFn, u32, u32),
    Zero,
    Missing,
}
#[derive(Clone)]
pub struct Stub {
    pub name: String,
    pub pop: u32,
    pub what: Do,
    /// Arguments that nobody provides.
    pub check: Option<refuse::Check>,
}
pub struct Call {
    pub name: String,
    pub esp: u32,
}
impl Call {
    pub fn arg(&self, e: &Engine, i: u32) -> u32 {
        e.mem.u32(self.esp + 4 + 4 * i)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conv {
    pub this: bool,
    pub words: u32,
    pub pops: u32,
    pub float: Option<bool>,
    pub edx: bool,
}
#[derive(Clone, Debug)]
pub struct Module {
    pub name: String,
    pub file: Option<String>,
    pub base: u32,
    pub end: u32,
    pub entry: u32,
    pub exports: HashMap<String, u32>,
    pub code: Vec<std::ops::Range<u32>>,
}

/// What every thread reads without a lock.
pub struct Fixed {
    original: Vec<u8>,
    slots: HashMap<u32, (String, (u32, u32))>,
    imports: HashMap<String, u32>,
    starts: BTreeSet<u32>,
    names: HashMap<u32, String>,
    /// The conventions known at the start, and those earlier runs worked out.
    rows: HashMap<u32, Conv>,
    kept: HashMap<(u32, Option<u32>), Conv>,
    lister: Lister,
    /// A mark for each byte of game code that may run here.
    runs: Box<[AtomicU8]>,
    /// The first [`OnceLock`]s are set, in order, under the lock.
    stubs: Box<[OnceLock<Stub>]>,
    modules: Box<[OnceLock<Module>]>,
    /// For each guest address its newest [`Entry`]'s number, 0 for none.
    index: *const AtomicU32,
    entries: *mut Entry,
}
// Its two pointers are to memory that is there for good; `entry` says how it is used.
unsafe impl Sync for Fixed {}
unsafe impl Send for Fixed {}
/// What changes, under the lock.
pub struct State {
    pub jit: Jit,
    seen: Vec<u8>,
    by_name: HashMap<String, u32>,
    tebs: BTreeSet<usize>,
    data_top: u32,
    page_top: u32,
    big_top: u32,
    dll_top: u32,
    modules: usize,
    tls: Vec<(u32, Vec<u8>, u32)>,
    convs: HashMap<u32, Conv>,
    /// Game functions registered to run as x86, and the ones only x86 code runs as x86.
    routed: BTreeSet<u32>,
    inner: BTreeSet<u32>,
    entries: u32,
}
static FIXED: OnceLock<Fixed> = OnceLock::new();
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
/// How many functions are in [`State::routed`]: a thread that has not looked since asks the engine
/// ([`take_patches`]).
static ROUTED: AtomicU32 = AtomicU32::new(0);
fn fixed() -> &'static Fixed {
    FIXED.get().expect("the DLLs' code runs after the start")
}
/// The lock. Never keep it across [`run`] or a call of an engine function.
fn state() -> MutexGuard<'static, State> {
    let state = STATE.get().expect("the DLLs' code runs after the start");
    // A stop while it was held ends the run; until then what is known is whole enough.
    state.lock().unwrap_or_else(PoisonError::into_inner)
}
pub fn started() -> bool {
    STATE.get().is_some()
}
/// Registers a function with the engine under the lock [`State::take`] registers under. The engine
/// looks for other threads' functions before it adds its own, and one added in between would be
/// lost to this thread for good.
pub fn register(e: &mut Engine, at: u32, f: AbiFn) {
    let _one_at_a_time = state();
    e.register(at, f);
}
/// For the report of a fault: the guest address whose translation holds offset `at` of the cache.
pub fn guest_of(at: u32) -> Option<u32> {
    STATE.get()?.try_lock().ok()?.jit.guest_of(at)
}
pub fn modules() -> impl Iterator<Item = &'static Module> {
    fixed().modules.iter().map_while(OnceLock::get)
}
pub fn routed() -> usize {
    ROUTED.load(Relaxed) as usize
}
/// The place of the game's import of this name, 0 for none.
pub fn import(name: &str) -> u32 {
    fixed().imports.get(name).copied().unwrap_or(0)
}
#[inline(always)]
fn allowed(a: u32) -> bool {
    fixed()
        .runs
        .get((a - TEXT.start) as usize)
        .is_some_and(|m| m.load(Relaxed) != 0)
}
/// Said once each in the log, 400 at most.
pub fn note(s: String) {
    static NOTES: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let mut n = NOTES.lock().unwrap_or_else(PoisonError::into_inner);
    if n.len() < 400 && !n.contains(&s) {
        eprintln!("script extender: {s}");
        n.insert(s);
    }
}

/// `code`: the exe's code as it lies in memory from [`TEXT`]'s start.
pub fn start(e: &mut Engine, code: Vec<u8>, exe: &[u8], lister: Lister) {
    e.map(STACKS, 0x4_0000 * THREADS);
    e.map(TEBS, 0x2000 * THREADS);
    e.map(DATA, 0x10_0000);
    e.map(STUBS, 0x2_0000);
    e.map(DLLS.start, DLLS.end - DLLS.start);
    e.map(PAGES.start, PAGES.end - PAGES.start);
    e.map(BIG.start, BIG.end - BIG.start);
    e.mem.write(STUBS, &vec![0xf4; 0x2_0000]);
    let host = e.mem.atomic_u32(STUBS).expect("mapped") as *const _ as usize - STUBS as usize;
    let base = host as *mut u8;
    let jit = jit::start(base);
    unsafe {
        std::ptr::copy_nonoverlapping(code.as_ptr(), base.add(TEXT.start as usize), code.len());
    }
    let seen = code.clone();
    let (mut starts, mut names, mut convs) = (BTreeSet::new(), HashMap::new(), HashMap::new());
    // Address, `this`, words, words popped, float result, marks: I __fastcall, F a plain function
    // (never `this`), V takes nothing, E takes "...".
    for l in table!("conv").lines().filter(|l| !l.starts_with('#')) {
        let v: Vec<&str> = l.splitn(6, ' ').collect();
        let a = u32::from_str_radix(v[0], 16).unwrap();
        starts.insert(a);
        if v.len() > 5 {
            names.insert(a, v[5].to_string());
        }
        if v[1] != "?" && !v.get(5).is_some_and(|n| n.contains('I')) {
            let n = |i: usize| v[i].parse().unwrap();
            convs.insert(
                a,
                Conv {
                    this: v[1] == "1",
                    words: n(2),
                    pops: n(3),
                    float: Some(v[4] == "1"),
                    edx: false,
                },
            );
        }
    }
    // The game's own `ret N` and the engine's own declarations correct what the names say.
    let mut unclear = vec![];
    for l in table!("code_pops").lines() {
        let (a, n) = l.split_once(' ').unwrap();
        let (a, n): (u32, u32) = (u32::from_str_radix(a, 16).unwrap(), n.parse().unwrap());
        if let Some(c) = convs.get_mut(&a).filter(|_| n < 16) {
            c.pops = n;
            c.words = c.words.max(n);
            if let Some((w, _)) = native_words(a) {
                if !c.this && n > 0 && w == c.words + 1 {
                    c.this = true;
                }
                if w > c.words + c.this as u32 {
                    c.words = w - c.this as u32;
                }
            }
            if let Some((w, _)) = native_words(a) {
                if c.this && w == c.words && n == c.words {
                    if n == 0 {
                        c.this = false;
                    } else {
                        unclear.push(a);
                    }
                }
            }
        }
    }
    // As many words in the engine as the code pops: either there is no `this`, or the engine leaves
    // out a last word that the function never reads. The counts cannot tell; `conv` reads the code.
    for a in unclear {
        convs.remove(&a);
    }
    for l in table!("takes_this").lines() {
        if let Some(c) = convs.get_mut(&u32::from_str_radix(l, 16).unwrap()) {
            c.this = true;
            c.words -= (c.words > 0
                && native_words(u32::from_str_radix(l, 16).unwrap())
                    .is_some_and(|n| n.0 == c.words)) as u32;
        }
    }
    // No words by its name, one by the engine's own declaration: that one is `this`.
    for (a, c) in convs.iter_mut() {
        if !c.this
            && c.words <= 1
            && c.pops == 0
            && names.get(a).is_some_and(|n: &String| n.contains('V'))
            && native_words(*a).is_some_and(|n| n.0 == 1)
        {
            c.this = true;
            c.words = 0;
        }
    }
    // The engine takes more words than the row says: the row is wrong. A method pops all its words,
    // so its row can be put right.
    // Any other row goes: without it `conv` reads the code and takes the engine's count.
    convs.retain(|a, c| {
        let Some((w, _)) = native_words(*a).filter(|n| n.0 > c.words + c.this as u32) else {
            return true;
        };
        let method = c.this && c.pops > 0 && c.pops == c.words;
        if method {
            c.words = w - 1;
            c.pops = w - 1;
        }
        method
    });
    // Whether a number comes back in ST0 the engine's own declaration says, not the row: a caller
    // whose number is missing computes with an empty register, and one too many stays in the FPU.
    for (a, c) in convs.iter_mut() {
        if let Some((_, float)) = native_words(*a) {
            c.float = Some(float);
        }
    }
    for l in table!("native_words").lines() {
        starts.insert(u32::from_str_radix(&l[..8], 16).unwrap());
    }
    let pops = |n: &str| pop_of(n).unwrap_or(0);
    let imports = engine_core::exe::imports(exe).unwrap();
    let by_import = imports.iter().map(|i| (i.name.clone(), i.slot)).collect();
    let slots = imports
        .into_iter()
        .map(|i| {
            let p = slot_pops(&i.dll, &i.name).unwrap_or_else(|| {
                let p = pops(&i.name);
                (p, p / 4)
            });
            (i.slot, (i.name, p))
        })
        .collect();
    for s in &starts {
        let i = (*s - TEXT.start) as usize;
        if code.get(i..i + 2) == Some(&[0xff, 0x25]) {
            convs.remove(s);
        }
    }
    let kept = read_kept(&kept_file(&lister));
    let set = FIXED.set(Fixed {
        original: code,
        slots,
        imports: by_import,
        starts,
        names,
        rows: convs,
        kept,
        lister,
        runs: (0..TEXT.end - TEXT.start)
            .map(|_| AtomicU8::new(0))
            .collect(),
        stubs: (0..(LEAF_BACK - STUBS) / 8)
            .map(|_| OnceLock::new())
            .collect(),
        modules: (0..MODULES).map(|_| OnceLock::new()).collect(),
        index: jit::zeroed(4usize << 32).cast(),
        entries: jit::zeroed(ENTRIES as usize * size_of::<Entry>()).cast(),
    });
    assert!(set.is_ok(), "one start in a process");
    let _ = STATE.set(Mutex::new(State {
        jit,
        seen,
        by_name: HashMap::new(),
        tebs: BTreeSet::new(),
        data_top: DATA + 0x1000,
        page_top: PAGES.start,
        big_top: BIG.start,
        dll_top: DLLS.start,
        modules: 0,
        tls: vec![],
        convs: HashMap::new(),
        routed: BTreeSet::new(),
        inner: BTreeSet::new(),
        entries: 1,
    }));
    for p in TEXT.start >> 12..TEXT.end >> 12 {
        jit::protect(p);
    }
    // `fld qword ptr fs:[RAW]`, `jmp dword ptr fs:[RAW + 8]`: see `entry_any`.
    let mut b = vec![0x64, 0xdd, 0x05];
    b.extend(RAW.to_le_bytes());
    b.extend([0x64, 0xff, 0x25]);
    b.extend((RAW + 8).to_le_bytes());
    e.mem.write(DATA, &b);
    stub("<return>", 0, Do::Zero);
    register(e, DIRECT_INPUT_THUNK, through_its_place);
}
/// The game's `jmp [00fdf02c]`, its only way to `DirectInput8Create`, and that import's place.
pub const DIRECT_INPUT_THUNK: u32 = 0x00ee_7f10;
pub const DIRECT_INPUT_PLACE: u32 = 0x00fd_f02c;
/// The thunk as the original has it: on to whatever address stands in the import's place. xNVSE
/// puts its own function there, which wraps the keyboard and the mouse. The engine's versions of
/// the thunk call the place itself and never read it. An untouched place holds its own address,
/// where the engine's function is, and that address is what xNVSE keeps and calls: no loop.
///
/// Registered before the first DLL is loaded, so a DLL that changes the thunk's code still has its
/// way ([`State::take`]). The engine's typed code calls by address what was registered over.
fn through_its_place(e: &mut Engine, words: &[u32]) -> Ret {
    let to = e.mem.u32(DIRECT_INPUT_PLACE);
    if e.is_registered(to) {
        return e.call(to, words);
    }
    // Code that no DLL's file names, made while the game runs.
    run(e, to, words, 0, 0).unwrap_or_else(|why| panic!("x86 code {} stopped: {why}", place(to)))
}
/// Imports by number, and the C ones (nothing popped): bytes popped, words read.
fn slot_pops(dll: &str, name: &str) -> Option<(u32, u32)> {
    let d = dll.to_ascii_lowercase();
    if d.starts_with("wsock32") {
        let n = name.strip_prefix('#')?.parse::<u32>().ok()?;
        let p = match n {
            1 | 2 | 4 | 10 | 23 => 12,
            3 | 9 | 11 | 12 | 15 | 52 => 4,
            13 | 57 | 115 | 151 => 8,
            16 | 19 | 101 => 16,
            18 | 21 => 20,
            _ => 0,
        };
        return Some((p, p / 4));
    }
    if d.starts_with("xinput") {
        return Some((8, 2));
    }
    if d.starts_with("dsound") {
        return Some((12, 3));
    }
    if d.starts_with("steam") || d.starts_with("libvorbis") {
        return Some((
            0,
            match name {
                "SteamAPI_RegisterCallback" | "ov_info" | "ov_pcm_total" => 2,
                "SteamAPI_UnregisterCallback" | "ov_clear" | "ov_seekable" => 1,
                "ov_open_callbacks" => 8,
                "ov_read" => 7,
                _ => 0,
            },
        ));
    }
    None
}
const POPS: &str = table!("pops");
pub fn pop_of(name: &str) -> Option<u32> {
    static T: std::sync::OnceLock<HashMap<&'static str, u32>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        POPS.lines()
            .filter_map(|l| {
                let (n, p) = l.split_once(' ')?;
                Some((n, p.trim().parse().ok()?))
            })
            .collect()
    })
    .get(name)
    .copied()
}
pub fn stub(name: &str, pop: u32, what: Do) -> u32 {
    let mut s = state();
    if let Some(&at) = s.by_name.get(name) {
        return at;
    }
    let n = s.by_name.len();
    let stub = Stub {
        name: name.into(),
        pop,
        what,
        check: refuse::check(name),
    };
    assert!(n < fixed().stubs.len(), "too many Windows functions");
    assert!(fixed().stubs[n].set(stub).is_ok());
    let at = STUBS + 8 * n as u32;
    s.by_name.insert(name.into(), at);
    at
}
fn stub_at(at: u32) -> Option<&'static Stub> {
    fixed()
        .stubs
        .get((at.checked_sub(STUBS)? / 8) as usize)?
        .get()
}
pub fn put(e: &mut Engine, b: &[u8]) -> u32 {
    let at = {
        let mut s = state();
        let at = s.data_top;
        s.data_top += (b.len() as u32 + 7) & !3;
        assert!(s.data_top < DATA + 0x10_0000);
        at
    };
    e.mem.write(at, b);
    at
}
/// New zeroed pages, 0 when there is no room for them (as Windows answers).
pub fn pages(n: u32) -> u32 {
    state().pages(n)
}
impl State {
    fn pages(&mut self, n: u32) -> u32 {
        let Some(n) = n.checked_add(0xffff).map(|n| n & !0xffff) else {
            return 0;
        };
        let mut take = |big: bool| {
            let (top, end) = if big {
                (&mut self.big_top, BIG.end)
            } else {
                (&mut self.page_top, PAGES.end)
            };
            let at = *top;
            if n > end - at {
                return 0;
            }
            *top += n;
            at
        };
        let big = n >= 0x10_0000;
        let at = take(big);
        if at != 0 {
            return at;
        }
        let at = take(!big);
        if at == 0 {
            note(format!("no room for {n:#x} bytes"));
        }
        at
    }
}
pub fn text(e: &Engine, at: u32) -> String {
    if at == 0 {
        return "(null)".into();
    }
    e.mem.cstr(at).iter().map(|&b| b as char).collect()
}
pub fn bytes(at: u32, n: usize) -> &'static [u8] {
    unsafe { std::slice::from_raw_parts(jit::base().add(at as usize), n) }
}
pub fn is_code(v: u32) -> bool {
    modules().any(|m| m.code.iter().any(|r| r.contains(&v))) || TEXT.contains(&v)
}
pub fn guest(e: &Engine, at: u32, n: u32) -> Vec<u8> {
    if TEXT.contains(&at) {
        let i = (at - TEXT.start) as usize;
        bytes(at, (n as usize).min((TEXT.end - TEXT.start) as usize - i)).to_vec()
    } else {
        e.mem.bytes(at, n)
    }
}

/// Loads a PE32 DLL (`f`: its file's bytes, `file`: where it lies, none for one that Windows would
/// have): sections, relocations, imports, exports, thread storage. Every address of its own code
/// that it holds
/// (each is a relocation) is registered with the engine, so native code can call back into it.
pub fn load(
    e: &mut Engine,
    name: &str,
    file: Option<&Path>,
    f: &[u8],
    resolve: fn(&mut Engine, &str, &str) -> u32,
) -> Result<&'static Module, String> {
    if !is_pe32(f) {
        return Err("not a 32-bit x86 PE".into());
    }
    let r32 = |o: usize| u32::from_le_bytes(f[o..o + 4].try_into().unwrap());
    let r16 = |o: usize| u16::from_le_bytes(f[o..o + 2].try_into().unwrap());
    let pe = r32(0x3c) as usize;
    let opt = pe + 24;
    let (want, size, entry) = (r32(opt + 28), r32(opt + 56), r32(opt + 16));
    let len = (size + 0xffff) & !0xffff;
    let base = {
        let mut s = state();
        let base = s.dll_top;
        if base + len > DLLS.end {
            return Err("no room for DLLs".into());
        }
        s.dll_top += len;
        base
    };
    e.mem
        .write(base, &f[..(r32(opt + 60) as usize).min(f.len())]);
    let mut code = vec![];
    for i in 0..r16(pe + 6) as usize {
        let s = opt + r16(pe + 20) as usize + 40 * i;
        let (vs, va, rs, rp) = (r32(s + 8), r32(s + 12), r32(s + 16), r32(s + 20) as usize);
        let n = rs.min(vs.max(1)) as usize;
        if va.checked_add(n as u32).is_none_or(|end| end > len) {
            return Err("a section lies outside the file's own room".into());
        }
        if n > 0 && rp > 0 {
            e.mem.write(base + va, &f[rp..(rp + n).min(f.len())]);
        }
        if r32(s + 36) & 0x2000_0000 != 0 {
            code.push(base + va..base + va + vs);
        }
    }
    let dir = |i: usize| (r32(opt + 96 + 8 * i), r32(opt + 100 + 8 * i));
    let (mut at, end) = (dir(5).0, dir(5).0 + dir(5).1);
    let mut held = BTreeSet::new();
    while at < end {
        let (page, n) = (e.mem.u32(base + at), e.mem.u32(base + at + 4));
        if n == 0 {
            break;
        }
        for i in 0..(n - 8) / 2 {
            let w = e.mem.u16(base + at + 8 + 2 * i) as u32;
            if w >> 12 == 3 {
                let p = base + page + (w & 0xfff);
                let v = e.mem.u32(p).wrapping_sub(want).wrapping_add(base);
                e.mem.set_u32(p, v);
                if code.iter().any(|r| r.contains(&v)) {
                    held.insert(v);
                }
            }
        }
        at += n;
    }
    let mut exports = HashMap::new();
    let (x, xn) = dir(0);
    if x != 0 {
        let (ord0, funcs) = (e.mem.u32(base + x + 16), e.mem.u32(base + x + 28));
        let get = |e: &mut Engine, i: u32| {
            let v = e.mem.u32(base + funcs + 4 * i);
            if (x..x + xn).contains(&v) {
                let t = text(e, base + v);
                let (d, n) = t.split_once('.').unwrap();
                resolve(e, &format!("{}.dll", d.to_ascii_lowercase()), n)
            } else {
                base + v
            }
        };
        for i in 0..e.mem.u32(base + x + 20) {
            if e.mem.u32(base + funcs + 4 * i) != 0 {
                let v = get(e, i);
                exports.insert(format!("#{}", ord0 + i), v);
            }
        }
        for i in 0..e.mem.u32(base + x + 24) {
            let name = text(e, base + e.mem.u32(base + e.mem.u32(base + x + 32) + 4 * i));
            let o = e.mem.u16(base + e.mem.u32(base + x + 36) + 2 * i) as u32;
            if let Some(&v) = exports.get(&format!("#{}", ord0 + o)) {
                exports.insert(name, v);
            }
        }
    }
    let mut d = dir(1).0;
    while d != 0 && e.mem.u32(base + d + 12) != 0 {
        let dll = text(e, base + e.mem.u32(base + d + 12)).to_ascii_lowercase();
        let (names, slots) = (e.mem.u32(base + d), e.mem.u32(base + d + 16));
        let names = if names == 0 { slots } else { names };
        for i in 0.. {
            let n = e.mem.u32(base + names + 4 * i);
            if n == 0 {
                break;
            }
            let name = if n >> 31 != 0 {
                format!("#{}", n & 0xffff)
            } else {
                text(e, base + n + 2)
            };
            let v = resolve(e, &dll, &name);
            e.mem.set_u32(base + slots + 4 * i, v);
        }
        d += 20;
    }
    let t = dir(9).0;
    if t != 0 {
        let w: Vec<u32> = (0..6).map(|i| e.mem.u32(base + t + 4 * i)).collect();
        let mut s = state();
        let i = 1 + s.tls.len() as u32;
        let b = e.mem.bytes(w[0], w[1] - w[0]);
        e.mem.set_u32(w[2], i);
        s.tls.push((i, b, w[4]));
        for k in s.tebs.clone() {
            s.thread_storage(e, k, i as usize - 1);
        }
    }
    for v in held {
        register(e, v, entry_any);
    }
    for v in exports.values() {
        if code.iter().any(|r| r.contains(v)) {
            register(e, *v, entry_any);
        }
    }
    let m = Module {
        name: name.to_ascii_lowercase(),
        file: file.map(|p| p.to_string_lossy().into()),
        base,
        end: base + len,
        entry: if entry == 0 { 0 } else { base + entry },
        exports,
        code,
    };
    let mut s = state();
    let n = s.modules;
    let room = fixed().modules.get(n).ok_or("too many DLLs")?;
    s.modules += 1;
    counts::module(n, &m.name, m.base..m.end);
    Ok(room.get_or_init(|| m))
}
/// Whether these bytes start as a 32-bit x86 program or DLL does.
pub fn is_pe32(f: &[u8]) -> bool {
    let Some(pe) = f
        .get(0x3c..0x40)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
    else {
        return false;
    };
    f.get(pe..pe.saturating_add(6)) == Some(b"PE\0\0\x4c\x01")
        && f.get(pe.saturating_add(24)..pe.saturating_add(26)) == Some(b"\x0b\x01")
        && f.len() >= pe + 0x400
}
impl State {
    fn thread_storage(&mut self, e: &mut Engine, k: usize, i: usize) {
        let (idx, b, zeros) = self.tls[i].clone();
        let at = self.pages(b.len() as u32 + zeros + 16);
        assert!(at != 0, "no room for a plugin's thread storage");
        e.mem.write(at, &b);
        e.mem
            .set_u32(TEBS + 0x2000 * k as u32 + 0x1000 + 4 * idx, at);
    }
    /// Thread `k`'s block, made at its first run.
    fn teb(&mut self, e: &mut Engine, k: usize) -> u32 {
        let at = TEBS + 0x2000 * k as u32;
        if self.tebs.insert(k) {
            let top = STACKS + 0x4_0000 * (k as u32 + 1);
            for (o, v) in [
                (0, u32::MAX),
                (4, top),
                (8, top - 0x4_0000),
                (0x18, at),
                (0x24, k as u32),
                (0x2c, at + 0x1000),
                (0x30, at + 0xe00),
                (0xe10, at + 0xf00),
            ] {
                e.mem.set_u32(at + o, v);
            }
            e.mem.set_u32(at + 0xe08, 0x0040_0000);
            e.mem.set_u32(at + 0xe18, 0x1234);
            let g = DATA + 0x100 + 8 * (1 + k as u32);
            e.mem.set_u32(g, at << 16 | 0x1fff);
            e.mem.set_u32(
                g + 4,
                at & 0xff00_0000 | 0x0040_0000 | 0xf300 | at >> 16 & 0xff,
            );
            for i in 0..self.tls.len() {
                self.thread_storage(e, k, i);
            }
        }
        let (i, t) = (e.mem.u32(0x0126_fd98), e.tls());
        e.mem.set_u32(at + 0x1000 + 4 * i, t);
        at
    }
}
/// The DLLs that lie in a `Plugins` folder.
pub fn plugins() -> usize {
    modules()
        .filter(|m| {
            m.file.as_ref().is_some_and(|f| {
                Path::new(f)
                    .parent()
                    .is_some_and(|d| d.ends_with("Plugins") || d.ends_with("plugins"))
            })
        })
        .count()
}
/// The row in [`counts`] of the code at `at`: its DLL's, or for a changed game function that of
/// the first DLL its changed bytes jump to or call.
pub fn owner(at: u32) -> u8 {
    if !counts::on() {
        return 0;
    }
    if !TEXT.contains(&at) {
        return counts::row(at);
    }
    let s = start_of(at);
    let (now, i) = (
        bytes(s, (end_of(s) - s) as usize),
        (s - TEXT.start) as usize,
    );
    let was = &fixed().original[i..i + now.len()];
    (0..now.len().saturating_sub(4))
        .filter(|&i| matches!(now[i], 0xe8 | 0xe9) && now[i..i + 5] != was[i..i + 5])
        .map(|i| {
            let to = u32::from_le_bytes(now[i + 1..i + 5].try_into().unwrap());
            counts::row(to.wrapping_add(s + i as u32 + 5))
        })
        .find(|&row| row != 0)
        .unwrap_or(0)
}
pub fn module_at(at: u32) -> Option<&'static Module> {
    modules().find(|m| (m.base..m.end).contains(&at))
}
pub fn place(at: u32) -> String {
    if let Some(m) = module_at(at) {
        return format!("{}+{:#x}", m.name, at - m.base);
    }
    if TEXT.contains(&at) {
        let s = start_of(at);
        return format!(
            "{at:08x} (in {s:08x} {})",
            fixed().names.get(&s).map_or("", |n| n)
        );
    }
    if (STUBS..STUBS + 0x2_0000).contains(&at) {
        return stub_at(at).map_or(String::new(), |s| s.name.clone());
    }
    format!("{at:08x}")
}
fn start_of(at: u32) -> u32 {
    fixed()
        .starts
        .range(..=at)
        .next_back()
        .copied()
        .unwrap_or(at)
}
fn end_of(at: u32) -> u32 {
    fixed()
        .starts
        .range(at + 1..)
        .next()
        .copied()
        .unwrap_or(TEXT.end)
}

// ---- how a function takes its words ----
/// objdump's lines of the code from here on. Nothing to go on is the end of the run: a guessed
/// count of words would corrupt the game.
fn listing(e: &Engine, from: u32, len: u32) -> Vec<String> {
    let b = if TEXT.contains(&from) {
        let i = (from - TEXT.start) as usize;
        let code = &fixed().original;
        code[i..(i + len as usize).min(code.len())].to_vec()
    } else {
        e.mem.bytes(from, len.min(0xf000_0000 - from))
    };
    fixed()
        .lister
        .list(&b, from)
        .unwrap_or_else(|why| panic!("the code at {} could not be read: {why}", place(from)))
}
/// Whether `reg` (its byte name `low`) is read before it is written, before the first call.
fn reads(l: &[String], reg: &str, low: &str) -> Option<bool> {
    for i in l {
        if i.starts_with("call") || i.starts_with("ret") || i.starts_with("jmp") {
            break;
        }
        let has =
            i.contains(reg) || i.contains(&format!(",{low}")) || i.contains(&format!(" {low},"));
        if !has {
            continue;
        }
        if ["mov", "setne", "sete"]
            .iter()
            .any(|m| i.starts_with(&format!("{m} {low},")) || i == &format!("{m} {low}"))
            && !i.contains(reg)
        {
            return Some(false);
        }
        if *i == format!("push {reg}") {
            continue;
        }
        // Filler between loops, and ways to set a register that name it twice: neither reads it
        // (strpbrk, strrchr).
        if *i == format!("lea {reg},[{reg}+0x0]") {
            continue;
        }
        if [
            format!("or {reg},0xffffffff"),
            format!("and {reg},0x0"),
            format!("sub {reg},{reg}"),
        ]
        .contains(i)
        {
            return Some(false);
        }
        let write = ["mov", "lea", "movzx", "movsx", "pop"]
            .iter()
            .any(|m| i.starts_with(&format!("{m} {reg}")))
            && !i.get(m_len(i, reg)..).unwrap_or("").contains(reg)
            || *i == format!("xor {reg},{reg}");
        return Some(!write);
    }
    None
}
fn m_len(i: &str, reg: &str) -> usize {
    i.find(reg).unwrap_or(0) + reg.len()
}
impl State {
    /// How the function at `at` takes its words; `given`: how many the engine gave it.
    fn conv(&mut self, e: &Engine, at: u32, given: Option<u32>) -> Conv {
        let known = self.convs.get(&at).or_else(|| fixed().rows.get(&at));
        if let Some(&c) = known {
            return c;
        }
        let c = match fixed().kept.get(&(at, given)) {
            Some(&c) => c,
            None => self.conv_new(e, at, given),
        };
        self.convs.insert(at, c);
        c
    }
    fn conv_new(&mut self, e: &Engine, at: u32, given: Option<u32>) -> Conv {
        let l = listing(e, at, 0x4000);
        if let Some(to) = l.first().and_then(|i| i.strip_prefix("jmp 0x")) {
            let to = u32::from_str_radix(to, 16).unwrap();
            if !(STUBS..STUBS + 0x2_0000).contains(&to) {
                return self.conv(e, to, given);
            }
        }
        // A hook that ends in a jump through a pointer to what it replaced takes its words the same
        // way.
        if !TEXT.contains(&at) {
            if let Some(j) = l
                .iter()
                .position(|i| i.starts_with("ret") || i.starts_with("jmp DWORD PTR ds:0x"))
            {
                if let Some(p) = l[j]
                    .strip_prefix("jmp DWORD PTR ds:0x")
                    .and_then(|x| u32::from_str_radix(x, 16).ok())
                {
                    let to = if e.mem.is_mapped(p) { e.mem.u32(p) } else { 0 };
                    if TEXT.contains(&to)
                        && l[..j].iter().filter(|i| i.starts_with("push")).count()
                            == l[..j]
                                .iter()
                                .filter(|i| i.starts_with("pop") || i.starts_with("leave"))
                                .count()
                    {
                        return self.conv(e, to, given);
                    }
                }
            }
        }
        // A jump straight into one of the exe's imports: the import's own words.
        if TEXT.contains(&at) {
            if let Some(s) = l
                .first()
                .and_then(|i| i.strip_prefix("jmp DWORD PTR ds:0x"))
                .and_then(|x| u32::from_str_radix(x, 16).ok())
            {
                if let Some((_, (pop, words))) = fixed().slots.get(&s).cloned() {
                    let w = native_words(at).map_or(words, |n| n.0);
                    let c = Conv {
                        this: false,
                        words: w,
                        pops: pop / 4,
                        float: Some(false),
                        edx: false,
                    };
                    note(format!(
                        "import thunk {}: {w} words, {} popped",
                        place(at),
                        c.pops
                    ));
                    return c;
                }
            }
        }
        let end = l
            .iter()
            .position(|i| i.starts_with("ret"))
            .unwrap_or(l.len() - 1);
        let pops = l[end]
            .strip_prefix("ret 0x")
            .map_or(0, |n| u32::from_str_radix(n, 16).unwrap_or(0) / 4);
        let deepest = l[..=end]
            .iter()
            .filter_map(|i| {
                let s = i.split("[ebp+0x").nth(1)?;
                u32::from_str_radix(s.split(']').next()?, 16).ok()
            })
            .filter(|&n| (8..0x80).contains(&n))
            .max()
            .map_or(0, |n| (n - 8) / 4 + 1);
        let this = reads(&l[..=end], "ecx", "cl").unwrap_or_else(|| {
            // Never touched (a hook that hands it on) or only pushed: the caller's count of words
            // tells.
            let kept = l[..=end]
                .iter()
                .take_while(|i| !i.starts_with("call"))
                .any(|i| i == "push ecx");
            let stack = l[..=end]
                .iter()
                .any(|i| i.contains("[esp+0x") && !(kept && i.contains("[esp+0x4]")));
            given
                .or_else(|| native_words(at).map(|n| n.0))
                .is_some_and(|g| {
                    if pops > 0 {
                        g == pops + 1
                    } else {
                        !stack && kept && deepest == 0 && g > 0
                    }
                })
        });
        // The engine's own count settles it where the code pops its words: one more is `this`. With
        // as many, only code that reads ECX takes `this`, and the engine leaves out the last word.
        let this = match native_words(at) {
            Some((n, _)) if TEXT.contains(&at) && pops > 0 && n == pops + 1 => true,
            Some((n, _)) if TEXT.contains(&at) && pops > 0 && n == pops => {
                reads(&l[..=end], "ecx", "cl") == Some(true)
            }
            _ => this,
        };
        // A name that says cdecl or stdcall settles it: no `this`.
        let this = this && !fixed().names.get(&at).is_some_and(|n| n.contains('F'));
        let edx = this && reads(&l[..=end], "edx", "dl") == Some(true);
        let words = if pops > 0 {
            pops
        } else {
            native_words(at).map_or(deepest, |n| n.0.saturating_sub(this as u32))
        };
        let c = Conv {
            this,
            words,
            pops,
            float: native_words(at).map(|n| n.1),
            edx,
        };
        if TEXT.contains(&at) {
            use std::io::Write;
            let _ = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(kept_file(&fixed().lister))
                .and_then(|mut f| {
                    f.write_all(
                        format!(
                            "{at:x} {} {} {} {} {} {}\n",
                            given.map_or(-1, |g| g as i32),
                            c.this as u8,
                            c.words,
                            c.pops,
                            c.float.map_or(2, |f| f as u8),
                            c.edx as u8
                        )
                        .as_bytes(),
                    )
                });
        }
        c
    }
}
/// What earlier runs of the same build worked out ([`conv`]): a build with other tables or other
/// code has a file of its own.
fn kept_file(lister: &Lister) -> PathBuf {
    lister.folder.join(concat!(
        "conventions-",
        env!("SCRIPT_EXTENDER_BUILD"),
        ".txt"
    ))
}
/// Its rows; a line that is not whole is left out.
fn read_kept(file: &Path) -> HashMap<(u32, Option<u32>), Conv> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let v: Vec<&str> = l.split(' ').collect();
            if v.len() != 7 {
                return None;
            }
            let n = |i: usize| v[i].parse::<i32>().ok();
            let float = match n(5)? {
                0 => Some(false),
                1 => Some(true),
                2 => None,
                _ => return None,
            };
            Some((
                (
                    u32::from_str_radix(v[0], 16).ok()?,
                    u32::try_from(n(1)?).ok(),
                ),
                Conv {
                    this: n(2)? == 1,
                    words: n(3)?.try_into().ok()?,
                    pops: n(4)?.try_into().ok()?,
                    float,
                    edx: n(6)? == 1,
                },
            ))
        })
        .collect()
}
fn native_words(at: u32) -> Option<(u32, bool)> {
    static T: std::sync::OnceLock<HashMap<u32, (u32, bool)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        table!("native_words")
            .lines()
            .map(|l| {
                let v: Vec<&str> = l.split(' ').collect();
                (
                    u32::from_str_radix(v[0], 16).unwrap(),
                    (v[1].parse().unwrap(), v[2] == "1"),
                )
            })
            .collect()
    })
    .get(&at)
    .copied()
}
/// The functions that answer with a number (in ST0) by the engine's own declarations.
#[cfg(test)]
pub fn numbers_by_the_engine() -> Vec<u32> {
    let row = |l: &str| u32::from_str_radix(&l[..8], 16).unwrap();
    let mut v: Vec<u32> = table!("native_words").lines().map(row).collect();
    v.retain(|&at| native_words(at).is_some_and(|n| n.1));
    v
}
/// Whether x86 code that calls this function runs its original code, so that nothing crosses.
#[cfg(test)]
pub fn runs_itself(at: u32) -> bool {
    raw(at) || own_more(at) || jit::is_leaf(at, true) || allowed(at)
}
/// Direct3D, DirectInput and DirectSound methods of the engine: words (with `this`) and name.
fn device_method(at: u32) -> Option<(u32, &'static str)> {
    static T: std::sync::OnceLock<HashMap<u32, (u32, &'static str)>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        table!("com")
            .lines()
            .map(|l| {
                let v: Vec<&str> = l.splitn(4, ' ').collect();
                (
                    u32::from_str_radix(v[0], 16).unwrap(),
                    (v[1].parse().unwrap(), v[3]),
                )
            })
            .collect()
    })
    .get(&at)
    .copied()
}
fn takes_float(back: u32) -> bool {
    thread_local!(static KNOWN: RefCell<HashMap<u32, bool>> = RefCell::default());
    if let Some(f) = KNOWN.with_borrow(|k| k.get(&back).copied()) {
        return f;
    }
    let mut d = iced_x86::Decoder::with_ip(32, bytes(back, 32), back as u64, 0);
    let f = loop {
        let i = d.decode();
        if i.mnemonic() == iced_x86::Mnemonic::Add && i.op0_register() == iced_x86::Register::ESP {
            continue;
        }
        break format!("{:?}", i.mnemonic()).starts_with('F');
    };
    KNOWN.with_borrow_mut(|k| k.insert(back, f));
    f
}

// ---- game functions as x86 ----
impl State {
    fn allow(&mut self, at: u32, end: u32) {
        for m in &fixed().runs[(at - TEXT.start) as usize..(end - TEXT.start) as usize] {
            m.store(1, Relaxed);
        }
        self.jit.forget(at, end);
    }
    /// Lets x86 code run the original code of the function that starts at `s`.
    fn original(&mut self, s: u32) -> u32 {
        let end = end_of(s);
        self.inner.insert(s);
        self.allow(s, end);
        end
    }
}
/// Lets x86 code run this function's original code.
pub fn original(s: u32) {
    if !allowed(s) {
        state().original(s);
    }
}
/// Every game function written into since the last look runs as x86 from now on, for native callers
/// too. A thread calls this before it goes on into the host, so what it wrote itself, or saw
/// another thread write, counts from there on.
#[inline(always)]
pub fn take_patches(e: &mut Engine) {
    if jit::news() {
        take_now(e);
    }
    if ROUTED.load(Acquire) != KNOWN_ROUTED.get() {
        catch_up(e);
    }
}
thread_local!(static KNOWN_ROUTED: Cell<u32> = const { Cell::new(0) });
/// Another thread registered functions with its engine. This thread's engine looks for such at a
/// Windows call under the engine's lock, so it makes a harmless one.
#[cold]
#[inline(never)]
fn catch_up(e: &mut Engine) {
    KNOWN_ROUTED.set(ROUTED.load(Acquire));
    let harmless = import("GetCurrentProcess");
    if e.real.is_some() && harmless != 0 {
        e.call(harmless, &[]);
    }
}
#[cold]
#[inline(never)]
fn take_now(e: &mut Engine) {
    let mut s = state();
    if jit::news() {
        s.take(e);
        jit::done();
    }
}
impl State {
    fn take(&mut self, e: &mut Engine) {
        let mut w = vec![];
        for p in jit::written() {
            let a = p << 12;
            self.jit.forget(a, a + 0x1000);
            if !TEXT.contains(&a) {
                continue;
            }
            // Held again before it is read: a write after this makes a new note.
            jit::protect(p);
            let i = (a - TEXT.start) as usize;
            for (k, now) in bytes(a, 4096).iter().enumerate() {
                if *now != self.seen[i + k] {
                    self.seen[i + k] = *now;
                    w.push(a + k as u32);
                }
            }
        }
        if w.is_empty() {
            return;
        }
        PATCHES.fetch_add(1, Release);
        for at in w {
            let i = (at - TEXT.start) as usize;
            let s = start_of(at);
            if self.routed.contains(&s) || self.seen[i] == fixed().original[i] {
                continue;
            }
            let end = end_of(s);
            if at < s || at >= end {
                note(format!("patch at {at:08x}: in no function"));
                continue;
            }
            if !e.is_registered(s) {
                note(format!(
                    "patch at {at:08x}: {} is not a function of its own in the engine",
                    place(s)
                ));
            }
            self.routed.insert(s);
            self.allow(s, end);
            e.register(s, entry_any);
        }
        ROUTED.store(self.routed.len() as u32, Release);
    }
}
/// What is known of a function the engine calls here, for one count of words. Never changed once
/// another thread can see it, but for `patches`.
struct Entry {
    /// [`PATCHES`] when it was last found right.
    patches: AtomicU32,
    /// The number of the entry made before it for the same address, 0 for none.
    older: u32,
    words: u32,
    off: u32,
    k: Conv,
    quick: u8,
    leaf: bool,
    fp: bool,
    raw: bool,
    /// For [`counts`].
    row: u8,
}
/// Goes up whenever game code was written into, which can change what an [`Entry`] says.
static PATCHES: AtomicU32 = AtomicU32::new(1);
/// Room for entries; only what is used takes memory.
const ENTRIES: u32 = 1 << 22;
#[inline(always)]
fn entry(e: &mut Engine, at: u32, n: u32) -> &'static Entry {
    let f = fixed();
    let now = PATCHES.load(Acquire);
    let mut i = unsafe { (*f.index.add(at as usize)).load(Acquire) };
    while i != 0 {
        let x = unsafe { &*f.entries.add(i as usize) };
        if x.words == n && x.patches.load(Relaxed) == now {
            return x;
        }
        i = x.older;
    }
    entry_new(e, at, n)
}
#[cold]
#[inline(never)]
fn entry_new(e: &mut Engine, at: u32, n: u32) -> &'static Entry {
    let mut s = state();
    let now = PATCHES.load(Acquire);
    let (mut quick, mut off) = (0, 0);
    if TEXT.contains(&at) {
        let b = bytes(at, 28);
        if n == 1 {
            if b[..9] == [0x8b, 0xc1, 0x85, 0xc0, 0x74, 2, 0x8b, 0, 0xc3] {
                quick = 1;
            } else if b[..2] == [0x8b, 0x41] && b[3] == 0xc3 {
                quick = 2;
                off = b[2] as i8 as u32;
            } else if b[..6] == [0x8b, 0x81, 0x40, 2, 0, 0]
                && b[6..28]
                    == [
                        0x3b, 5, 0x20, 0x70, 0x18, 1, 0x74, 10, 0xf7, 0x81, 0x48, 2, 0, 0, 0, 0, 4,
                        0, 0x0f, 0x95, 0xc0, 0xc3,
                    ]
            {
                quick = 3;
            } else if b[..3] == [0x89, 0xc8, 0xc3] {
                quick = 4;
            }
        }
        if n == 2
            && b[..16]
                == [
                    0x8b, 0x44, 0x24, 4, 0x8d, 0x14, 0x40, 0x8b, 0x41, 4, 0x8d, 4, 0x90, 0xc2, 4, 0,
                ]
        {
            quick = 5;
        }
        if n == 3
            && b[..14]
                == [
                    0x8b, 0x4c, 0x24, 4, 0x3b, 0x4c, 0x24, 8, 0x0f, 0x94, 0xc0, 0xc2, 8, 0,
                ]
        {
            quick = 6;
        }
        if n == 2
            && b[..19]
                == [
                    0x81, 0xc1, 0x9c, 0, 0, 0, 0x8b, 0x49, 4, 0x8b, 0x44, 0x24, 4, 0x8b, 4, 0x81,
                    0xc2, 4, 0,
                ]
        {
            quick = 7;
        }
        if n == 2
            && b[..19]
                == [
                    0x8b, 0xc1, 0x8b, 0x4c, 0x24, 4, 0x89, 8, 0x85, 0xc9, 0x74, 4, 0xf0, 0xff,
                    0x41, 4, 0xc2, 4, 0,
                ]
        {
            quick = 8;
        }
        if n <= 2 && b[..3] == [0x8b, 0xc1, 0xc3] {
            quick = 4;
        }
        if n == 2 && b[..9] == [0x8b, 0xc1, 0x85, 0xc0, 0x74, 2, 0x8b, 0, 0xc3] {
            quick = 1;
        }
    }
    let r = n == 2 && at >= 0x00ec_4000 && TEXT.contains(&at) && raw(at);
    let k = if quick == 0 && !r {
        s.conv(e, at, Some(n))
    } else {
        Conv {
            this: false,
            words: 0,
            pops: 0,
            float: None,
            edx: false,
        }
    };
    let leaf = quick == 0 && !r && jit::is_leaf(at, false);
    let fp = !leaf && quick == 0 && !r && jit::is_leaf(at, true);
    let f = fixed();
    let index = unsafe { &*f.index.add(at as usize) };
    let first = index.load(Relaxed);
    let new = Entry {
        patches: AtomicU32::new(now),
        older: first,
        words: n,
        off,
        k,
        quick,
        leaf: leaf || fp,
        fp,
        raw: r,
        row: owner(at),
    };
    // Mostly nothing about it has changed.
    let mut i = first;
    while i != 0 {
        let x = unsafe { &*f.entries.add(i as usize) };
        if x.says() == new.says() {
            x.patches.store(now, Release);
            return x;
        }
        i = x.older;
    }
    assert!(s.entries < ENTRIES, "too many functions");
    let i = s.entries;
    s.entries += 1;
    unsafe { f.entries.add(i as usize).write(new) };
    index.store(i, Release);
    unsafe { &*f.entries.add(i as usize) }
}
impl Entry {
    fn says(&self) -> (u32, u32, Conv, [u8; 2], [bool; 3]) {
        (
            self.words,
            self.off,
            self.k,
            [self.quick, self.row],
            [self.leaf, self.fp, self.raw],
        )
    }
}
/// Not small, but busy: the original asks the device only when a state changes, or calls mostly
/// what a mod has replaced.
const OWN_MORE: [u32; 18] = [
    0x00e9_10a0,
    0x00e8_8930,
    0x0069_aee0,
    0x0069_af10,
    0x0045_3470,
    0x00e8_9250,
    0x00e8_92d0,
    0x00e8_79e0,
    0x00a7_fd90,
    0x00e8_8780,
    0x00e8_9410,
    0x00b9_8540,
    0x00e7_2c20,
    0x00b9_9a90,
    0x006c_23c0,
    0x006c_24d0,
    0x006c_2550,
    0x006c_62d0,
];
fn own_more(a: u32) -> bool {
    OWN_MORE.contains(&a)
}
const LEAF_FP_BACK: u32 = STUBS + 0x1_7fe0;
const LEAF_BACK: u32 = STUBS + 0x1_7ff0; // where a leaf's return goes
/// In each thread block: the number and the target of the call that `DATA` starts with.
const RAW: u32 = 0x1f00;
/// DLLs in one run at most.
const MODULES: usize = 1024;
pub fn entry_any(e: &mut Engine, words: &[u32]) -> Ret {
    let at = *e.call_stack.last().expect("called by address");
    take_patches(e);
    jit::own_gs();
    let x = entry(e, at, words.len() as u32);
    if counts::on() {
        counts::add(e.thread_index(), x.row, Work::Calls, 1);
    }
    match x.quick {
        0 => {}
        1 => {
            return Ret {
                eax: if words[0] == 0 {
                    0
                } else {
                    e.mem.u32(words[0])
                },
                ..Ret::default()
            }
        }
        2 => {
            return Ret {
                eax: e.mem.u32(words[0].wrapping_add(x.off)),
                ..Ret::default()
            }
        }
        3 => {
            let v = e.mem.u32(words[0] + 0x240);
            let set = v != e.mem.u32(0x0118_7020) && e.mem.u32(words[0] + 0x248) & 0x4_0000 != 0;
            return Ret {
                eax: v & !0xff | set as u32,
                ..Ret::default()
            };
        }
        4 => {
            return Ret {
                eax: words[0],
                ..Ret::default()
            }
        }
        6 => {
            return Ret {
                eax: words[0] & !0xff | (words[1] == words[2]) as u32,
                ..Ret::default()
            }
        }
        7 => {
            return Ret {
                eax: e.mem.u32(
                    e.mem
                        .u32(words[0].wrapping_add(0xa0))
                        .wrapping_add(words[1].wrapping_mul(4)),
                ),
                ..Ret::default()
            }
        }
        8 => {
            e.mem.set_u32(words[0], words[1]);
            if words[1] != 0 {
                unsafe {
                    (*jit::base().add(words[1] as usize + 4).cast::<AtomicU32>())
                        .fetch_add(1, SeqCst);
                }
            }
            return Ret {
                eax: words[0],
                ..Ret::default()
            };
        }
        _ => {
            return Ret {
                eax: e
                    .mem
                    .u32(words[0] + 4)
                    .wrapping_add(words[1].wrapping_mul(12)),
                ..Ret::default()
            }
        }
    }
    // A replaced helper of the C runtime that takes its number in the FPU's register.
    if x.raw {
        let own = TEBS + 0x2000 * slot(e) as u32 + RAW;
        for (o, v) in [(0, words[0]), (4, words[1]), (8, at)] {
            e.mem.set_u32(own + o, v);
        }
        return run(e, DATA, &[], 0, 0)
            .unwrap_or_else(|why| panic!("x86 code {} stopped: {why}", place(at)));
    }
    let k = x.k;
    let (mut ecx, mut edx, mut rest) = (0, 0, words);
    if k.this && !rest.is_empty() {
        ecx = rest[0];
        rest = &rest[1..];
    }
    if k.edx && rest.len() as u32 > k.pops && !rest.is_empty() {
        edx = rest[0];
        rest = &rest[1..];
    }
    if x.leaf {
        let t = slot(e);
        let c = unsafe { &mut *ctx(t) };
        if c.cache != 0 {
            let old = (c.esp, c.engine);
            c.engine = e;
            let mut sp = (c.esp - 0x40) & !0xf;
            let b = jit::base();
            for &a in rest.iter().rev() {
                sp -= 4;
                unsafe {
                    b.add(sp as usize).cast::<u32>().write(a);
                }
            }
            sp -= 4;
            unsafe {
                b.add(sp as usize)
                    .cast::<u32>()
                    .write(if x.fp { LEAF_FP_BACK } else { LEAF_BACK });
            }
            if x.fp {
                let r = jit::leaf_fp(TEBS + 0x2000 * t as u32, at, sp, ecx, edx);
                (c.esp, c.engine) = old;
                return Ret {
                    eax: r as u32,
                    edx: (r >> 32) as u32,
                    st0: if c.had != 0 { c.st0 } else { 0.0 },
                };
            }
            let r = jit::leaf(TEBS + 0x2000 * t as u32, at, sp, ecx, edx);
            (c.esp, c.engine) = old;
            return Ret {
                eax: r as u32,
                edx: (r >> 32) as u32,
                ..Ret::default()
            };
        }
    }
    run(e, at, rest, ecx, edx).unwrap_or_else(|why| panic!("x86 code {} stopped: {why}", place(at)))
}

fn ctx(k: usize) -> *mut Ctx {
    unsafe {
        jit::base()
            .add((TEBS + 0x2000 * k as u32 + CTX) as usize)
            .cast()
    }
}
/// The number of this game thread, by which it has its stack and its block here.
fn slot(e: &Engine) -> usize {
    let k = e.thread_index();
    assert!((k as u32) < THREADS, "a stack for thread {k}");
    k
}
/// Runs x86 code at `at` until it returns.
pub fn run(e: &mut Engine, at: u32, args: &[u32], ecx: u32, edx: u32) -> Result<Ret, String> {
    jit::own_gs();
    let k = slot(e);
    // Only thread `k` asks for `k`.
    static HAVE: [AtomicBool; THREADS as usize] = [const { AtomicBool::new(false) }; _];
    let fs = if HAVE[k].load(Relaxed) {
        let at = TEBS + 0x2000 * k as u32;
        let t = e.tls();
        let b = jit::base();
        unsafe {
            b.add((at + 0x1000 + 4 * b.add(0x0126_fd98).cast::<u32>().read()) as usize)
                .cast::<u32>()
                .write(t);
        }
        at
    } else {
        HAVE[k].store(true, Relaxed);
        state().teb(e, k)
    };
    let x = unsafe { &mut *ctx(k) };
    if x.cache == 0 {
        x.cache = jit::cache_at();
        x.esp = STACKS + 0x4_0000 * (k as u32 + 1) - 0x100;
        x.k = k as u32;
    }
    let (old_sp, old_e) = (x.esp, x.engine);
    if old_sp < STACKS + 0x4_0000 * k as u32 + 0x4000 {
        return Err("x86 stack used up".into());
    }
    let seh = e.mem.u32(fs);
    let mut sp = (old_sp - 0x40) & !0xf;
    let b = jit::base();
    for &a in args.iter().rev() {
        sp -= 4;
        unsafe {
            b.add(sp as usize).cast::<u32>().write(a);
        }
    }
    sp -= 4;
    unsafe {
        b.add(sp as usize).cast::<u32>().write(STUBS);
    }
    x.esp = sp;
    x.ecx = ecx;
    // A mod's shorter constructor may leave EAX alone: in the game it still holds the object there,
    // as the original answers.
    x.eax = ecx;
    x.edx = edx;
    x.eip = at;
    x.engine = e;
    let threw = jit::enter(fs);
    let r = Ret {
        eax: x.eax,
        edx: x.edx,
        st0: if x.had != 0 { x.st0 } else { 0.0 },
    };
    x.esp = old_sp;
    x.engine = old_e;
    if threw {
        e.mem.set_u32(fs, seh);
        let b = unsafe {
            Box::from_raw(std::mem::take(&mut x.thrown) as *mut Box<dyn std::any::Any + Send>)
        };
        std::panic::resume_unwind(*b);
    }
    if e.mem.u32(fs) != seh {
        note(format!("{}: left its exception frame", place(at)));
        counts::failed(owner(at), Failure::GaveUp, 1, || {
            format!("{} left its exception frame", place(at))
        });
        e.mem.set_u32(fs, seh);
    }
    take_patches(e);
    Ok(r)
}
/// What stands at a guest address that x86 code calls and the host answers. Never changed, and
/// never given back: a crossing in the cache points at it.
pub struct Site {
    at: u32,
    what: What,
    known: bool,
}
#[derive(Clone, Copy)]
enum What {
    Engine(Conv, u32),
    Stub(u32),
    Slot(u32, u32),
    Device(u32),
}
fn threw(x: &mut Ctx, b: Box<dyn std::any::Any + Send>) -> u32 {
    x.thrown = Box::into_raw(Box::new(b)) as u64;
    2
}

/// x86 code called something of the host's. 0: go on at `eip`, 1: with a number on the FPU's stack,
/// 2: something was thrown.
pub unsafe extern "sysv64" fn cross(x: *mut Ctx, s: *const Site) -> u32 {
    let (x, s) = unsafe { (&mut *x, &*s) };
    let e = unsafe { &mut *x.engine };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cross_in(e, x, s))) {
        Ok(f) => f as u32,
        Err(b) => threw(x, b),
    }
}
#[inline(always)]
fn cross_in(e: &mut Engine, x: &mut Ctx, s: &Site) -> bool {
    take_patches(e);
    if let What::Stub(i) = s.what {
        cross_stub(e, x, s, i);
        false
    } else {
        cross_engine(e, x, s)
    }
}
/// A Windows call from `back`, for [`counts`].
fn counted_call(e: &Engine, back: u32, t: &Stub) {
    let row = counts::row(back);
    if !matches!(t.what, Do::Zero | Do::Missing) {
        return counts::add(e.thread_index(), row, Work::WindowsCalls, 1);
    }
    counts::failed(row, Failure::Unanswered, 1, || {
        format!("{} (from {})", t.name, place(back))
    });
}
/// A Windows call.
fn cross_stub(e: &mut Engine, x: &mut Ctx, s: &Site, i: u32) {
    let esp = x.esp;
    let back = e.mem.u32(esp);
    let t = fixed().stubs[i as usize]
        .get()
        .expect("a crossing for a stub");
    let (what, pop) = (t.what, t.pop);
    if counts::on() {
        counted_call(e, back, t);
    }
    let refused = t
        .check
        .and_then(|check| refuse::before(e, check, &t.name, esp, back));
    if refused.is_some() && counts::on() {
        counts::failed(counts::row(back), Failure::Unanswered, 1, || {
            format!("{} (from {})", t.name, place(back))
        });
    }
    let ret = match what {
        _ if refused.is_some() => Ret {
            eax: refused.unwrap_or_default(),
            ..Ret::default()
        },
        Do::Host(f) => {
            let name = t.name.clone();
            Ret {
                eax: f(e, &Call { name, esp }),
                ..Ret::default()
            }
        }
        Do::Engine(f, words, import) => {
            let w: Vec<u32> = (0..words).map(|i| e.mem.u32(esp + 4 + 4 * i)).collect();
            let ret = engine_function(e, f, import, &w);
            if (ret.eax as i32) < 0 && t.name == "DirectInput8Create" {
                refuse::direct_input(e, DIRECT_INPUT_PLACE, back, &w, ret.eax);
            }
            ret
        }
        Do::Zero => Ret {
            eax: refuse::unanswered(e, &t.name, back),
            ..Ret::default()
        },
        Do::Missing => panic!(
            "Windows call not provided: {} (from {})",
            t.name,
            place(back)
        ),
    };
    if s.known {
        know(x, ret.eax);
    }
    x.esp = esp + 4 + pop;
    x.eax = ret.eax;
    x.edx = ret.edx;
    x.eip = back;
}
/// Calls one of the engine's Windows functions. With real threads the engine keeps the right one
/// for the game's import at its place: with a lock around it, or made for threads side by side.
pub fn engine_function(e: &mut Engine, f: AbiFn, import: u32, words: &[u32]) -> Ret {
    if e.real.is_none() {
        return f(e, words);
    }
    if import != 0 {
        return e.call(import, words);
    }
    let _guard = engine_core::real_threads::kernel_guard(e);
    f(e, words)
}
/// The thread's id, for [`jit::Jit::known_thread`].
#[cold]
fn know(x: &mut Ctx, v: u32) {
    unsafe {
        (x as *mut Ctx)
            .cast::<u8>()
            .sub(CTX as usize)
            .add(jit::KNOWN_THREAD as usize)
            .cast::<u32>()
            .write(v);
    }
}
/// One of the engine's functions, by far the most frequent: the words read straight from the stack
/// and nothing cleared first.
#[inline(always)]
fn cross_engine(e: &mut Engine, x: &mut Ctx, s: &Site) -> bool {
    let (esp, eip) = (x.esp, s.at);
    let sp = unsafe { jit::base().add(esp as usize).cast::<u32>() };
    let back = unsafe { sp.read_unaligned() };
    let (this, words, pop, float) = match s.what {
        What::Engine(k, more) => (k.this as usize, k.words + more, k.pops * 4, k.float),
        What::Slot(pop, words) => (0, words, pop, Some(false)),
        What::Device(words) => (0, words, 4 * words, Some(false)),
        What::Stub(_) => unreachable!(),
    };
    if matches!(s.what, What::Slot(..)) && counts::on() {
        counts::add(e.thread_index(), counts::row(back), Work::WindowsCalls, 1);
    }
    let float = float.unwrap_or_else(|| takes_float(back));
    let words = words as usize;
    assert!(words < 40);
    let mut w = std::mem::MaybeUninit::<[u32; 41]>::uninit();
    let p = w.as_mut_ptr().cast::<u32>();
    let r = unsafe {
        if this != 0 {
            p.write(x.ecx);
        }
        for i in 0..words {
            p.add(this + i).write(sp.add(1 + i).read_unaligned());
        }
        e.call(eip, std::slice::from_raw_parts(p, this + words))
    };
    if matches!(s.what, What::Slot(..) | What::Device(_)) && (r.eax as i32) < 0 {
        let words = unsafe { std::slice::from_raw_parts(p, words) };
        refuse::direct_input(e, eip, back, words, r.eax);
    }
    if s.known {
        know(x, r.eax);
    }
    x.esp = esp + 4 + pop;
    x.eax = r.eax;
    x.edx = r.edx;
    x.eip = back;
    if float {
        x.st0 = r.st0;
    }
    float
}
/// Nothing stands at `eip` yet: a translation or a crossing is put there.
pub unsafe extern "sysv64" fn miss(x: *mut Ctx) -> u32 {
    let x = unsafe { &mut *x };
    let e = unsafe { &mut *x.engine };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        take_patches(e);
        state().settle(e, x.eip, x);
    })) {
        Ok(()) => 0,
        Err(b) => {
            if counts::on() {
                // The way mostly leads out of every DLL: then the caller's DLL.
                let mut row = counts::row(x.eip);
                if row == 0 && e.mem.is_mapped(x.esp) {
                    row = counts::row(e.mem.u32(x.esp));
                }
                counts::failed(row, Failure::GaveUp, 1, || {
                    format!("the way to {}", place(x.eip))
                });
            }
            threw(x, b)
        }
    }
}
fn site(at: u32, what: What, known: bool) -> u64 {
    Box::leak(Box::new(Site { at, what, known })) as *const Site as u64
}
fn range_of(eip: u32) -> std::ops::Range<u32> {
    let s = start_of(eip);
    s..end_of(s)
}
impl State {
    fn cross_at(&mut self, at: u32, what: What) {
        self.jit.crossing(at, site(at, what, false));
    }
    fn translate(&mut self, e: &Engine, at: u32, within: std::ops::Range<u32>) {
        let left_out = self.jit.translate(at, within);
        if counts::on() {
            let row = owner(at);
            counts::add(e.thread_index(), row, Work::Pieces, 1);
            counts::failed(row, Failure::Unknown, left_out.len() as u64, || {
                format!("at {}: {:02x?}", place(left_out[0]), bytes(left_out[0], 8))
            });
        }
    }
    /// Puts a translation or a crossing at `eip`, unless another thread has done so by now.
    fn settle(&mut self, e: &mut Engine, eip: u32, x: &Ctx) {
        if self.jit.at(eip) != 0 {
            return;
        }
        let back = if x.esp > 0x1000 && e.mem.is_mapped(x.esp) {
            e.mem.u32(x.esp)
        } else {
            0
        };
        if eip == LEAF_BACK || eip == LEAF_FP_BACK {
            return self.jit.leaf_leaving(eip, eip == LEAF_FP_BACK);
        }
        if (STUBS..STUBS + 0x2_0000).contains(&eip) {
            let i = (eip - STUBS) / 8;
            if i == 0 {
                self.jit.leaving(eip);
            } else if stub_at(eip).is_some_and(|s| s.name == "hTid") {
                self.jit.known_thread(eip, site(eip, What::Stub(i), true));
            } else {
                self.cross_at(eip, What::Stub(i));
            }
            return;
        }
        if TEXT.contains(&eip) {
            if allowed(eip) {
                return self.translate(e, eip, range_of(eip));
            }
            let s = start_of(eip);
            let k = if eip == s && e.is_registered(eip) {
                Some(self.conv(e, eip, None))
            } else {
                None
            };
            match k {
                // A small function that calls nothing: its original runs here, without a crossing.
                Some(_) if !raw(eip) && (jit::is_leaf(eip, true) || own_more(eip)) => {
                    let end = self.original(s);
                    self.translate(e, eip, s..end);
                }
                Some(k) if !k.edx && !raw(eip) => {
                    let more = if fixed().names.get(&eip).is_some_and(|n| n.contains('E')) {
                        12
                    } else {
                        0
                    };
                    self.cross_at(eip, What::Engine(k, more));
                }
                // Not a function the engine has (a jump into the middle of one, a register
                // convention): the original code runs.
                _ => {
                    let end = end_of(s);
                    if eip >= end || self.inner.contains(&s) {
                        panic!("no code at {} from {}", place(eip), place(back));
                    }
                    note(format!(
                        "original code of {} runs for {}",
                        place(eip),
                        place(back)
                    ));
                    self.original(s);
                    self.translate(e, eip, s..end);
                }
            }
            return;
        }
        if let Some((name, (pop, words))) = fixed().slots.get(&eip).cloned() {
            if !e.is_registered(eip) {
                panic!("the exe's import {name}: not in the engine");
            }
            if name == "GetCurrentThreadId" {
                return self
                    .jit
                    .known_thread(eip, site(eip, What::Slot(pop, words), true));
            }
            return self.cross_at(eip, What::Slot(pop, words));
        }
        if eip >= 0x7e00_0000 && e.is_registered(eip) {
            let Some((n, _)) = device_method(eip) else {
                panic!(
                    "call of the engine's device function {eip:08x} from {}",
                    place(back)
                )
            };
            return self.cross_at(eip, What::Device(n));
        }
        if let Some(m) = module_at(eip) {
            return self.translate(e, eip, m.base..m.end);
        }
        if e.mem.is_mapped(eip) && bytes(eip, 4) != [0; 4] {
            return self.translate(e, eip, eip.saturating_sub(0x1000)..eip + 0x1000);
        }
        panic!(
            "jump to {} (ecx {:x} eax {:x} esi {:x}), stack: {}",
            place(eip),
            x.ecx,
            x.eax,
            x.esi,
            (0..200)
                .map(|i| x.esp + 4 * i)
                .filter(|&a| e.mem.is_mapped(a))
                .map(|a| e.mem.u32(a))
                .filter(|&v| is_code(v))
                .take(10)
                .map(place)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}
/// Runtime helpers that take the FPU's registers or EAX: their original code runs.
fn raw(at: u32) -> bool {
    static T: std::sync::OnceLock<std::collections::HashSet<u32>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        table!("raw")
            .lines()
            .map(|l| u32::from_str_radix(l, 16).unwrap())
            .collect()
    })
    .contains(&at)
}
