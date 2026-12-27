//! The translator under several of the engine's real threads at once, without the game: code made
//! here, the helper DLL (`nt/nt.c`) and the engine's own `CreateThread`.
//!
//! One test, and one that is run by itself, because a process has one translator. Most of what it
//! looks for shows only when two threads meet, so it does each thing many times; with the
//! translator from before threads ran side by side it failed or stopped every time it was tried
//! (README.md).

use super::listing::Lister;
use super::{counts, jit, win, x86, HELPER};
use engine_core::exe::Import;
use engine_core::{Engine, Ret};
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU32, Ordering::*};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Where the import places of the engine's own Windows functions lie here.
const IMPORTS: u32 = 0x00fd_f000;
const THREADS: u32 = 6;
/// Guest memory of the test: code, then words.
const CODE: u32 = 0x3000_0000;
const WORDS: u32 = 0x3010_0000;
/// Functions in a chain, of which each calls a later one.
const CHAIN: u32 = 4000;
const TURNS: u32 = 3000;
const WAIT_FAILED: u32 = u32::MAX;

/// A program file with nothing in it but its imports.
fn program(imports: &[Import]) -> Vec<u8> {
    let (base, at) = (0x0040_0000, IMPORTS);
    // One descriptor for each import, then for each its lookup entry and its names.
    let names = 0x1000 + 20 * (imports.len() + 1);
    let mut raw = vec![0u8; names + 0x80 * imports.len()];
    let set = |raw: &mut [u8], o: usize, v: u32| raw[o..o + 4].copy_from_slice(&v.to_le_bytes());
    let rva = |o: usize| at - base + o as u32;
    for (n, i) in imports.iter().enumerate() {
        let (d, name) = (0x1000 + 20 * n, names + 0x80 * n);
        set(&mut raw, d, rva(name));
        set(&mut raw, d + 12, rva(name + 8));
        set(&mut raw, d + 16, i.slot - base);
        let entry = match i.name.strip_prefix('#') {
            Some(number) => 0x8000_0000 | number.parse::<u32>().unwrap(),
            None => rva(name + 0x18),
        };
        set(&mut raw, name, entry);
        raw[name + 8..][..i.dll.len()].copy_from_slice(i.dll.as_bytes());
        raw[name + 0x1a..][..i.name.len()].copy_from_slice(i.name.as_bytes());
    }
    let mut file = vec![0u8; 0x400];
    set(&mut file, 0x3c, 0x40);
    file[0x40..0x44].copy_from_slice(b"PE\0\0");
    file[0x46] = 1;
    file[0x54] = 0xe0;
    set(&mut file, 0x58 + 28, base);
    set(&mut file, 0x58 + 96 + 8, rva(0x1000));
    let s = 0x58 + 0xe0;
    file[s..s + 6].copy_from_slice(b".rdata");
    for (o, v) in [
        (8, raw.len() as u32),
        (12, at - base),
        (16, raw.len() as u32),
        (20, 0x400),
    ] {
        set(&mut file, s + o, v);
    }
    file.extend(raw);
    file
}

/// Code made here in the game's place: the changed functions, and one of each [`Method`]'s kind.
fn made_code() -> Vec<u8> {
    let mut code = vec![0xccu8; (x86::TEXT.end - x86::TEXT.start) as usize];
    for &Method(at, stack, this) in &METHODS {
        let mut b = vec![0x55, 0x8b, 0xec]; // push ebp; mov ebp, esp
        b.extend(if this {
            vec![0x51, 0x89, 0x4d, 0xfc] // push ecx; mov [ebp-4], ecx
        } else {
            vec![0x8b, 0x4d, 0x08] // mov ecx, [ebp+8]
        });
        // `call METHOD_CODE; mov esp, ebp; pop ebp`: without a call it would run as x86.
        b.push(0xe8);
        b.extend(
            METHOD_CODE
                .wrapping_sub(at + b.len() as u32 + 4)
                .to_le_bytes(),
        );
        b.extend([0x8b, 0xe5, 0x5d, 0xc2, 4 * stack as u8, 0]); // ret 4 * stack
        let i = (at - x86::TEXT.start) as usize;
        code[i..i + b.len()].copy_from_slice(&b);
    }
    code
}

/// An engine with the engine's own imports, its threads side by side, and the bridge started over
/// `code`.
fn engine(mut code: Vec<u8>) -> (Engine, Vec<Import>, &'static x86::Module) {
    let mut e = Engine::new();
    let imports: Vec<Import> = engine_core::units::platform::imports()
        .into_iter()
        .enumerate()
        .map(|(i, (dll, name, _))| Import {
            dll: dll.to_owned(),
            name: name.to_owned(),
            slot: IMPORTS + 4 * i as u32,
        })
        .collect();
    e.mem.map(IMPORTS, 0x2000);
    e.mem.map(x86::TEXT.start, x86::TEXT.end - x86::TEXT.start);
    e.register_imports(&imports);
    e.start_real_clock();
    engine_core::real_threads::start(&mut e).expect("real threads");
    let own = std::env::temp_dir();
    let lister = Lister::find(&own, &[]).expect("objdump");
    // `mov eax, 0; ret` in every changed function's place.
    for s in CHANGED {
        let i = (s - x86::TEXT.start) as usize;
        code[i..i + 6].copy_from_slice(&[0xb8, 0, 0, 0, 0, 0xc3]);
    }
    x86::start(&mut e, code, &program(&imports), lister);
    let helper = win::attach(&mut e, "nt.dll", None, HELPER).expect("the helper DLL");
    NT.set(helper.exports.clone()).expect("one start");
    (e, imports, helper)
}

fn run(e: &mut Engine, at: u32, words: &[u32]) -> u32 {
    x86::run(e, at, words, 0, 0).expect("it returns").eax
}
/// A function of the helper DLL.
static NT: OnceLock<HashMap<String, u32>> = OnceLock::new();
fn nt(name: &str) -> u32 {
    NT.get().expect("loaded")[name]
}

/// Six functions of the game on one page, none of which takes a word by the tables.
const CHANGED: [u32; THREADS as usize] = [
    0x005b_5b90,
    0x005b_5bb0,
    0x005b_5cc0,
    0x005b_5cf0,
    0x005b_5d20,
    0x005b_5da0,
];
/// `mov eax, [esp+4]; mov edx, [esp+8]; mov [eax], edx; ret`: a DLL's write.
const WRITE: u32 = CODE + 0xf_0000;
/// `mov eax, [esp+4]; mov eax, [eax]; inc eax; mov edx, [esp+4]; mov [edx], eax; ret`.
const ADD_ONE: u32 = CODE + 0xf_0040;
/// `mov eax, [esp+4]; lock inc dword ptr [eax]; mov eax, 1; ret 12`: an `InitOnce` function.
const ONCE: u32 = CODE + 0xf_0080;

const COUNT: u32 = WORDS;
const LOCK: u32 = WORDS + 0x40;
const LOCKED: u32 = WORDS + 0x80;
const FIRST: u32 = WORDS + 0xc0;
const FIRSTS: u32 = WORDS + 0x100;
const LIST: u32 = WORDS + 0x140;
const SHARED: u32 = WORDS + 0x180;
const SHARED_BY: u32 = WORDS + 0x1c0;

/// What thread `n` last wrote into its changed function.
static WROTE: [AtomicU32; THREADS as usize] = [const { AtomicU32::new(0) }; THREADS as usize];
/// The threads start each part together.
static AT: AtomicU32 = AtomicU32::new(0);
static STARTED: AtomicU32 = AtomicU32::new(0);

fn together(part: u32) {
    AT.fetch_add(1, SeqCst);
    while AT.load(SeqCst) < THREADS * part {
        std::hint::spin_loop();
    }
}

fn worker(e: &mut Engine, _: &[u32]) -> Ret {
    let n = STARTED.fetch_add(1, SeqCst);
    let mut random = 0x9e37_79b9u32.wrapping_mul(n + 1);
    let mut any = |below: u32| {
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        random % below
    };
    // Code that nobody has run yet, reached by all at once: each function's translation, and the
    // jumps that are turned once the function they lead to is translated.
    together(1);
    for k in 0..CHAIN {
        let i = CHAIN - 1 - (k + n) % CHAIN;
        assert_eq!(run(e, CODE + 0x20 * i, &[7]), chain(i, 7), "function {i}");
    }
    // The helper's counters, locks, lists and one-time functions.
    together(2);
    let [add, take, give, take_shared, give_shared] = [
        "InterlockedIncrement",
        "AcquireSRWLockExclusive",
        "ReleaseSRWLockExclusive",
        "AcquireSRWLockShared",
        "ReleaseSRWLockShared",
    ]
    .map(nt);
    run(e, nt("InitOnceExecuteOnce"), &[FIRST, ONCE, FIRSTS, 0]);
    assert_eq!(e.mem.u32(FIRSTS), 1, "whoever comes back finds it done");
    let push = nt("InterlockedPushEntrySList");
    for k in 0..TURNS {
        run(e, add, &[COUNT]);
        run(e, take, &[LOCK]);
        assert_eq!(e.mem.u32(SHARED_BY), 0, "nobody shares a lock one holds");
        run(e, ADD_ONE, &[LOCKED]);
        run(e, give, &[LOCK]);
        if k % 8 == 0 {
            run(e, take_shared, &[LOCK]);
            let locked = e.mem.u32(LOCKED);
            run(e, add, &[SHARED_BY]);
            assert_eq!(e.mem.u32(LOCKED), locked);
            run(e, nt("InterlockedDecrement"), &[SHARED_BY]);
            run(e, give_shared, &[LOCK]);
            run(e, add, &[SHARED]);
        }
        run(e, push, &[LIST, WORDS + 0x1000 + 8 * (n * TURNS + k)]);
    }
    // The helper's heap: a block is one thread's until it gives it back.
    together(3);
    let (alloc, free) = (nt("HeapAlloc"), nt("HeapFree"));
    let mut mine: Vec<(u32, u32)> = vec![];
    for k in 0..2 * TURNS {
        if mine.len() < 40 {
            let size = 16 + 16 * any(40);
            let at = run(e, alloc, &[0, 0, size]);
            assert_ne!(at, 0);
            let mark = n << 24 | k;
            for i in 0..size / 4 {
                e.mem.set_u32(at + 4 * i, mark);
            }
            mine.push((at, mark));
        } else {
            let (at, mark) = mine.swap_remove(any(40) as usize);
            for i in 0..4 {
                assert_eq!(
                    e.mem.u32(at + 4 * i),
                    mark,
                    "another thread has the block too"
                );
            }
            run(e, free, &[0, 0, at]);
        }
    }
    // Game functions changed while other threads run what lies on the same page: a thread sees its
    // own change in its next call, and another thread's once it was told of it. The first change of
    // a function counts for the others from their next call into a DLL on.
    let mut seen = [false; THREADS as usize];
    together(4);
    for k in 1..=TURNS / 10 {
        run(e, WRITE, &[CHANGED[n as usize] + 1, k]);
        assert_eq!(e.call(CHANGED[n as usize], &[]).eax, k, "the change of now");
        WROTE[n as usize].store(k, SeqCst);
        let other = any(THREADS) as usize;
        let told = WROTE[other].load(SeqCst);
        if told != 0 {
            if !std::mem::replace(&mut seen[other], true) {
                run(e, nt("GetACP"), &[]);
            }
            let got = e.call(CHANGED[other], &[]).eax;
            assert!(got >= told, "told of {told}, got {got}");
        }
    }
    Ret::default()
}

/// What function `i` of the chain makes of `x`.
fn chain(i: u32, x: u32) -> u32 {
    let next = 2 * i + 1;
    let below = if next < CHAIN { chain(next, x) } else { x };
    below.wrapping_add(i)
}

/// Calls the Windows function `name` as a DLL does.
fn windows(e: &mut Engine, name: &str, words: &[u32]) -> u32 {
    let at = win::resolve(e, "kernel32.dll", name);
    x86::run(e, at, words, 0, 0).expect("it returns").eax
}

#[test]
fn the_mods_code_runs_on_several_threads_at_once() {
    let (mut e, imports, helper) = engine(made_code());
    let e = &mut e;
    assert_eq!(methods_get_their_words(e), METHODS.len());
    a_mapping_leaves_the_file_where_it_stands(e);
    // Tab is the engine's to answer, as every key the bridge has no answer for.
    assert_eq!(windows(e, "GetAsyncKeyState", &[0x09]) & 0x8000, 0);
    engine_platform::dinput::key(e, 0x0f, true);
    assert_eq!(windows(e, "GetAsyncKeyState", &[0x09]) & 0x8000, 0x8000);
    many_threads_run_a_dll_s_code(e, &imports);

    // The parts above run without the counting, as for every player; the rest with it.
    assert!(!counts::on());
    let file = std::env::temp_dir().join(format!("se-calls-{}.tsv", std::process::id()));
    counts::start_into(file.clone(), Duration::from_millis(20)).expect("the count file");
    // A DLL gets its row when it is loaded; this one was there before.
    counts::module(0, "nt.dll", helper.base..helper.end);
    // A DLL loaded now gets its row from the loader.
    let second = win::attach(e, "second.dll", None, HELPER).expect("the helper DLL again");
    e.call(second.exports["GetACP"], &[]);
    e.mem.map(CODE, 0x10_0000);
    e.mem.map(WORDS, 0x10_0000);
    for i in 0..CHAIN {
        let at = CODE + 0x20 * i;
        let next = 2 * i + 1;
        let mut b = if next < CHAIN {
            // `push [esp+4]; call next; add esp, 4`
            let mut b = vec![0xff, 0x74, 0x24, 4, 0xe8];
            b.extend((0x20 * (next - i)).wrapping_sub(9).to_le_bytes());
            b.extend([0x83, 0xc4, 4]);
            b
        } else {
            vec![0x8b, 0x44, 0x24, 4]
        };
        // `add eax, i; ret`
        b.push(0x05);
        b.extend(i.to_le_bytes());
        b.push(0xc3);
        e.mem.write(at, &b);
    }
    e.mem.write(
        WRITE,
        &[0x8b, 0x44, 0x24, 4, 0x8b, 0x54, 0x24, 8, 0x89, 0x10, 0xc3],
    );
    e.mem.write(
        ADD_ONE,
        &[
            0x8b, 0x44, 0x24, 4, 0x8b, 0, 0x40, 0x8b, 0x54, 0x24, 4, 0x89, 0x02, 0xc3,
        ],
    );
    e.mem.write(
        ONCE,
        &[
            0x8b, 0x44, 0x24, 8, 0xf0, 0xff, 0, 0xb8, 1, 0, 0, 0, 0xc2, 12, 0,
        ],
    );
    let import = |name: &str| imports.iter().find(|i| i.name == name).unwrap().slot;
    e.mem.map(0x3100_0000, 0x1000);
    e.register(0x3100_0000, worker);
    let handles = 0x3100_0800;
    for n in 0..THREADS {
        let made = e.call(import("CreateThread"), &[0, 0, 0x3100_0000, 0, 0, 0]);
        e.mem.set_u32(handles + 4 * n, made.eax);
    }
    // A thread that stops ends this wait with a panic that says why; one that hangs, the time.
    let wait = import("WaitForMultipleObjects");
    let ended = e.call(wait, &[THREADS, handles, 1, 100_000]).eax;
    assert!(
        ended != WAIT_FAILED && ended < THREADS,
        "a thread hangs: {ended:#x}"
    );

    assert_eq!(e.mem.u32(COUNT), THREADS * TURNS, "locked counting");
    assert_eq!(e.mem.u32(LOCKED), THREADS * TURNS, "counting under a lock");
    assert_eq!(e.mem.u32(SHARED), THREADS * TURNS.div_ceil(8));
    assert_eq!(e.mem.u32(FIRSTS), 1, "a one-time function ran once");
    let mut entries = 0;
    let mut at = run(e, nt("InterlockedFlushSList"), &[LIST]);
    while at != 0 {
        (entries, at) = (entries + 1, e.mem.u32(at));
    }
    assert_eq!(entries, THREADS * TURNS, "entries in the list");

    // The counts: calls that go through the engine, and a Windows call nobody answers.
    let calls = 50;
    for _ in 0..calls {
        e.call(nt("GetACP"), &[]);
    }
    let sleep = nt("SwitchToThread");
    run(e, sleep, &[]);
    // A game function that a DLL's jump replaces belongs to that DLL. Its answer is the DLL's.
    let answer = run(e, nt("GetACP"), &[]);
    let mut jump = vec![0xe9];
    jump.extend((nt("GetACP").wrapping_sub(CHANGED[0] + 5)).to_le_bytes());
    e.mem.write(CHANGED[0], &jump);
    x86::take_patches(e);
    assert_eq!(x86::owner(CHANGED[0]), counts::row(sleep));
    assert_eq!(e.call(CHANGED[0], &[]).eax, answer, "the changed function");
    // `call` to where nothing is, in the empty end of the DLL's room: the DLL's failure.
    let (at, nowhere) = (helper.end - 0x100, 0x3800_0000u32);
    let mut call = vec![0xe8];
    call.extend(nowhere.wrapping_sub(at + 5).to_le_bytes());
    e.mem.write(at, &call);
    let went = AssertUnwindSafe(|| x86::run(e, at, &[], 0, 0).map(|r| r.eax));
    assert!(catch_unwind(went).is_err(), "nothing is there");
    counts::failed(counts::row(sleep), counts::Failure::Unanswered, 2, || {
        "a test".into()
    });
    counts::finish();
    let text = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_file(&file);
    assert_eq!(
        text.lines().next().unwrap(),
        "time_s\tframe\tplugin\tcalls\tpieces\twindows_calls\tunknown\tunanswered\tfaults\tgave_up"
    );
    let total = |plugin: &str| -> Vec<u64> {
        let line = text.lines().find(|l| {
            let mut w = l.split('\t');
            w.next() == Some("total") && w.nth(1) == Some(plugin)
        });
        let line = line.unwrap_or_else(|| panic!("no totals of {plugin} in:\n{text}"));
        line.split('\t')
            .skip(3)
            .map(|n| n.parse().unwrap())
            .collect()
    };
    assert_eq!(total("second.dll")[0], 1, "a call into the second DLL");
    let helper = total("nt.dll");
    assert_eq!(helper[0], calls + 1, "calls into the helper DLL");
    assert!(helper[1] > 0, "pieces translated");
    assert!(helper[2] > 0, "Windows calls answered");
    assert_eq!(helper[3..], [0, 2, 0, 1], "failures");
    let game = total(counts::GAME);
    assert!(
        game[0] >= u64::from(THREADS * (TURNS / 10)),
        "calls of changed functions"
    );
    let blocks: u64 = text
        .lines()
        .filter(|l| !l.starts_with("total") && l.split('\t').nth(2) == Some("nt.dll"))
        .map(|l| l.split('\t').nth(3).unwrap().parse::<u64>().unwrap())
        .sum();
    assert_eq!(blocks, helper[0], "the blocks add up to the totals");
}

/// A game function whose row says `this`, and whose Rust function takes as many words as the
/// original pops: its address, the words it pops, and whether the original reads ECX (its own
/// instructions say so). Where it does, the Rust function leaves out the last word, which the
/// original never reads; where it does not, the row is wrong and there is no `this`.
struct Method(u32, u32, bool);
const METHODS: [Method; 13] = [
    // Not of that kind: `native_words` once held a test's count of words for it.
    Method(0x0040_2310, 1, true),
    Method(0x0041_ce50, 2, true),
    Method(0x0045_9750, 1, true),
    Method(0x0045_9840, 1, true),
    Method(0x008d_7340, 1, true),
    Method(0x008d_74a0, 1, true),
    Method(0x0095_ea30, 2, true),
    Method(0x0095_eb10, 2, true),
    Method(0x009f_a4e0, 2, false),
    Method(0x00b7_c0e0, 3, false),
    Method(0x00b7_c290, 3, false),
    Method(0x00c9_9210, 4, false),
    Method(0x00e9_3000, 1, false),
];
/// Guest memory for them: code, then the words that it writes down.
const METHOD_CODE: u32 = 0x3300_0000;
const METHOD_WORDS: u32 = 0x3300_8000;
/// What the Rust side was given last.
static GIVEN: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn take_down(_: &mut Engine, words: &[u32]) -> Ret {
    *GIVEN.lock().unwrap() = words.to_vec();
    Ret::default()
}

/// The addresses of [`METHODS`]' kind by the tables alone: a new one needs its line above.
fn methods_by_the_tables() -> Vec<u32> {
    let counts = |table: &'static str| -> HashMap<u32, u32> {
        let row = |l: &str| {
            let mut v = l.split(' ');
            let at = u32::from_str_radix(v.next()?, 16).ok()?;
            Some((at, v.next()?.parse().ok()?))
        };
        table.lines().filter_map(row).collect()
    };
    let (pops, native) = (counts(table!("code_pops")), counts(table!("native_words")));
    let known = |l: &str| {
        let v: Vec<&str> = l.splitn(6, ' ').collect();
        let at = u32::from_str_radix(v[0], 16).unwrap();
        let words = v[2].parse::<u32>().ok().filter(|&n| n > 0)?;
        let this = v[1] == "1" && !v.get(5).is_some_and(|marks| marks.contains('I'));
        (this && pops.get(&at) == Some(&words) && native.get(&at) == Some(&words)).then_some(at)
    };
    table!("conv").lines().filter_map(known).collect()
}

/// Calls each of [`METHODS`] as the game's code does, and as the engine does once a plugin has
/// changed it: each side must get the words that the original's caller hands over, with an empty
/// last word and with one that is not, and the stack must be as the original leaves it. Returns
/// how many crossed.
fn methods_get_their_words(e: &mut Engine) -> usize {
    let kind: Vec<u32> = METHODS[1..].iter().map(|m| m.0).collect();
    let (before, after) = (METHOD_WORDS, METHOD_WORDS + 4);
    e.mem.map(METHOD_CODE, 0x1_0000);
    e.mem.write(METHOD_CODE, &[0xc3]);
    let mut wrong = vec![];
    if methods_by_the_tables() != kind {
        wrong.push(format!("the tables name {:08x?}", methods_by_the_tables()));
    }
    let mut crossed = 0;
    for (n, &Method(at, stack, this)) in METHODS.iter().enumerate() {
        // A small function that calls nothing runs as x86: nothing crosses.
        if jit::is_leaf(at, true) {
            continue;
        }
        crossed += 1;
        // `push ebp; mov ebp, esp; mov [before], esp`, the words from the last to the first,
        // `mov ecx, [ebp+8]; call at; mov [after], esp; mov esp, ebp; pop ebp; ret`.
        let caller = METHOD_CODE + 0x100 + 0x80 * n as u32;
        let mut b = vec![0x55, 0x8b, 0xec, 0x89, 0x25];
        b.extend(before.to_le_bytes());
        for i in (0..stack).rev() {
            b.extend([0xff, 0x75, 12 + 4 * i as u8]);
        }
        b.extend([0x8b, 0x4d, 8, 0xe8]);
        b.extend(at.wrapping_sub(caller + b.len() as u32 + 4).to_le_bytes());
        b.extend([0x89, 0x25]);
        b.extend(after.to_le_bytes());
        b.extend([0x8b, 0xe5, 0x5d, 0xc3]);
        e.mem.write(caller, &b);
        // What a plugin puts there: ECX and the words written down, `ret 4 * stack`.
        let hook = METHOD_CODE + 0x1000 + 0x80 * n as u32;
        let mut b = vec![0x89, 0x0d];
        b.extend((METHOD_WORDS + 0x10).to_le_bytes());
        for i in 0..stack {
            b.extend([0x8b, 0x44, 0x24, 4 + 4 * i as u8, 0xa3]);
            b.extend((METHOD_WORDS + 0x14 + 4 * i).to_le_bytes());
        }
        b.extend([0xc2, 4 * stack as u8, 0]);
        e.mem.write(hook, &b);

        x86::register(e, at, take_down);
        let calls = |last: u32| {
            let mut words = vec![0x1111_0000 + n as u32];
            words.extend((1..stack).map(|i| 0x2222_0000 + i));
            words.push(last);
            words
        };
        for last in [0, 0x3333_0000] {
            let words = calls(last);
            run(e, caller, &words);
            let got = GIVEN.lock().unwrap().clone();
            if got != words[usize::from(!this)..] {
                wrong.push(format!("{at:08x} from x86: {got:x?} of {words:x?}"));
            }
            if e.mem.u32(before) != e.mem.u32(after) {
                wrong.push(format!("{at:08x} from x86: the stack is not cleaned"));
            }
        }
        let mut jump = vec![0xe9];
        jump.extend(hook.wrapping_sub(at + 5).to_le_bytes());
        e.mem.write(at, &jump);
        x86::take_patches(e);
        for last in [0, 0x3333_0000] {
            let words = &calls(last)[usize::from(!this)..];
            e.call(at, words);
            let got: Vec<u32> = (u32::from(!this)..=stack)
                .map(|i| e.mem.u32(METHOD_WORDS + 0x10 + 4 * i))
                .collect();
            if got != words {
                wrong.push(format!("{at:08x} from Rust: {got:x?} of {words:x?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "wrong words:\n{}", wrong.join("\n"));
    crossed
}

/// The same with the game's own code in place of the code made here, which holds the last column
/// of [`METHODS`] against the original. By itself: a process has one translator.
/// `NV_EXE=.../FalloutNV.exe cargo test ... the_original -- --ignored`
#[test]
#[ignore = "needs an unencrypted FalloutNV.exe (set NV_EXE)"]
fn the_original_s_methods_get_their_words() {
    let exe = std::env::var_os("NV_EXE").expect("NV_EXE: an unencrypted FalloutNV.exe");
    let code = super::code(&std::fs::read(exe).unwrap()).unwrap();
    let (mut e, _, _) = engine(code);
    assert!(methods_get_their_words(&mut e) >= 8, "all that take `this`");
}

/// CellOffsetGenerator maps plugin files by the handles the game has open and goes on to read.
fn a_mapping_leaves_the_file_where_it_stands(e: &mut Engine) {
    let dir = std::env::temp_dir().join(format!("se-mapping-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("file.bin"), b"0123456789abcdef").unwrap();
    e.kernel.current_directory = dir.to_string_lossy().into_owned().into_bytes();
    let name = x86::put(e, b"file.bin\0");
    let (to, got) = (x86::put(e, &[0; 8]), x86::put(e, &[0; 4]));
    let next = |e: &mut Engine, file: u32| {
        assert_eq!(windows(e, "ReadFile", &[file, to, 4, got, 0]), 1);
        e.mem.bytes(to, e.mem.u32(got))
    };
    let (read, share, open_existing) = (0x8000_0000, 1, 3);
    let words = [name, read, share, 0, open_existing, 0x80, 0];
    let file = windows(e, "CreateFileA", &words);
    assert_ne!(file, u32::MAX);
    assert_eq!(next(e, file), b"0123");

    let mapping = windows(e, "CreateFileMappingA", &[file, 0, 2, 0, 0, 0]);
    let view = windows(e, "MapViewOfFile", &[mapping, 4, 0, 0, 0]);
    assert_eq!(e.mem.bytes(view, 16), b"0123456789abcdef");
    assert_eq!(next(e, file), b"4567", "the file stands where it stood");

    // A position needs both its words: here the low one alone is a valid position too.
    let (begin, current, far) = (0, 1, [4, 1]);
    let words = [file, far[0], far[1], to, begin];
    assert_eq!(windows(e, "SetFilePointerEx", &words), 1);
    assert_ne!(windows(e, "CreateFileMappingA", &[file, 0, 2, 0, 0, 0]), 0);
    let words = [file, 0, 0, to, current];
    assert_eq!(windows(e, "SetFilePointerEx", &words), 1);
    assert_eq!([e.mem.u32(to), e.mem.u32(to + 4)], far);
    windows(e, "CloseHandle", &[file]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// How often a thread came back from the DLL's code.
static CAME_BACK: AtomicU32 = AtomicU32::new(0);

fn visitor(e: &mut Engine, _: &[u32]) -> Ret {
    windows(e, "GetCurrentThreadId", &[]);
    CAME_BACK.fetch_add(1, SeqCst);
    Ret::default()
}

/// Stewie's Tweaks starts a thread for each hacking menu: a session makes far more threads, one
/// after another, than ever run at once.
fn many_threads_run_a_dll_s_code(e: &mut Engine, imports: &[Import]) {
    let import = |name: &str| imports.iter().find(|i| i.name == name).unwrap().slot;
    let (start, threads) = (0x3200_0000, 240);
    e.mem.map(start, 0x1000);
    e.register(start, visitor);
    for n in 1..=threads {
        let thread = e.call(import("CreateThread"), &[0, 0, start, 0, 0, 0]).eax;
        e.call(import("WaitForSingleObject"), &[thread, 10_000]);
        assert_eq!(CAME_BACK.load(SeqCst), n, "thread {n}");
    }
}
