//! The translator under several of the engine's real threads at once, without the game: code made
//! here, the helper DLL (`nt/nt.c`) and the engine's own `CreateThread`.
//!
//! One test, and one that is run by itself, because a process has one translator. Most of what it
//! looks for shows only when two threads meet, so it does each thing many times; with the
//! translator from before threads ran side by side it failed or stopped every time it was tried
//! (README.md).

use super::listing::Lister;
use super::{counts, jit, refuse, win, x86, HELPER};
use engine_core::exe::Import;
use engine_core::{Engine, Ret};
use std::collections::{BTreeSet, HashMap};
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
    // The original's own bytes: `jmp [00fdf02c]`.
    let i = (x86::DIRECT_INPUT_THUNK - x86::TEXT.start) as usize;
    code[i..i + 6].copy_from_slice(&[0xff, 0x25, 0x2c, 0xf0, 0xfd, 0]);
    code
}

/// An engine with the engine's own imports, its threads side by side, and the bridge started over
/// `code`.
fn engine(mut code: Vec<u8>) -> (Engine, Vec<Import>, &'static x86::Module) {
    let mut e = Engine::new();
    let mut table = engine_core::units::platform::imports();
    // This one lies where it does in the game.
    let input = table.iter().position(|i| i.1 == "DirectInput8Create");
    let place = (x86::DIRECT_INPUT_PLACE - IMPORTS) / 4;
    table.swap(input.expect("the engine's DirectInput"), place as usize);
    let imports: Vec<Import> = table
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
    // The engine's own version of the thunk, which does not look into the place.
    e.register(x86::DIRECT_INPUT_THUNK, |e, words| {
        e.call(x86::DIRECT_INPUT_PLACE, words)
    });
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
    // Pages that go back and forth between the threads: zeroed, and one thread's at a time.
    for k in 0..TURNS / 10 {
        let size = 0x1000 * (1 + any(40));
        let at = windows(e, "VirtualAlloc", &[0, size, RESERVE | COMMIT, 4]);
        assert_ne!(at, 0);
        for word in [at, at + size - 4] {
            assert_eq!(e.mem.u32(word), 0, "new pages at {at:08x}");
            e.mem.set_u32(word, n << 24 | k | 1);
        }
        std::thread::yield_now();
        for word in [at, at + size - 4] {
            assert_eq!(e.mem.u32(word), n << 24 | k | 1, "another thread's too");
        }
        assert_eq!(windows(e, "VirtualFree", &[at, 0, RELEASE]), 1);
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
    an_untouched_import_place_leads_to_the_engine(e);
    a_plugin_s_function_in_the_import_place_is_called(e);
    a_search_for_memory_below_the_game_finds_it(e, helper);
    released_memory_is_given_again(e);
    code_changed_before_a_flush_runs_as_it_is(e);
    a_path_that_is_full_comes_back(e);
    a_call_that_is_not_provided_fails_as_documented(e, helper);
    a_thread_ends_itself(e, &imports);
    // Both are tried before one of them ends the test.
    let numbers = catch_unwind(AssertUnwindSafe(|| numbers_reach_the_x86_code(e)));
    let files = catch_unwind(AssertUnwindSafe(|| a_dll_sees_the_files_of_this_run(e)));
    assert!(numbers.is_ok() && files.is_ok(), "see above");
    a_mapping_leaves_the_file_where_it_stands(e);
    // The keys are the engine's to answer: Tab, left Ctrl, S and either Shift, by virtual key and
    // scan code. What the game polled, which a DLL may have changed, is not asked.
    for (key, code) in [
        (0x09, 0x0f),
        (0xa2, 0x1d),
        (0x53, 0x1f),
        (0x10, 0x2a),
        (0x10, 0x36),
        (0xa0, 0x2a),
        (0xa1, 0x36),
    ] {
        for down in [false, true, false] {
            engine_platform::dinput::key(e, code, down);
            let state = windows(e, "GetAsyncKeyState", &[key]) & 0x8000;
            assert_eq!(state != 0, down, "key {key:#x}, code {code:#x}");
        }
    }
    for (code, held, other) in [(0x2a, 0xa0, 0xa1), (0x36, 0xa1, 0xa0)] {
        engine_platform::dinput::key(e, code, true);
        let down = [held, other].map(|key| windows(e, "GetAsyncKeyState", &[key]) & 0x8000 != 0);
        assert_eq!(down, [true, false], "one Shift key, code {code:#x}");
        engine_platform::dinput::key(e, code, false);
    }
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

/// Guest memory for the two tests of `DirectInput8Create`'s import place: code, then words.
const INPUT_CODE: u32 = 0x3500_0000;
const INPUT_WORDS: u32 = 0x3500_8000;
const INTERFACE: u32 = INPUT_WORDS;
const KEYBOARD: u32 = INPUT_WORDS + 0x10;
const MADE: u32 = INPUT_WORDS + 0x20;
/// `IID_IDirectInput8A`, as it lies in the game at 01100ed4.
const DIRECT_INPUT_8A: [u8; 16] = [
    0x30, 0x80, 0x79, 0xbf, 0x3a, 0x48, 0xa2, 0x4d, 0xaa, 0x99, 0x5d, 0x64, 0xed, 0x36, 0x97, 0x00,
];
/// The words of the game's own call at 00a226c5.
const CREATE: [u32; 5] = [0x0040_0000, 0x800, INTERFACE, MADE, 0];

/// The object `DirectInput8Create` gives for a call from Rust.
fn direct_input(e: &mut Engine) -> u32 {
    e.mem.set_u32(MADE, 0);
    assert_eq!(e.call(x86::DIRECT_INPUT_THUNK, &CREATE).eax, 0);
    e.mem.u32(MADE)
}

/// Calls `at` from x86 code with these words; the callee has to take them off the stack.
fn from_x86(e: &mut Engine, at: u32, words: &[u32]) -> u32 {
    let (caller, before, after) = (INPUT_CODE, INPUT_WORDS + 0x30, INPUT_WORDS + 0x34);
    // `push ebp; mov ebp, esp; mov [before], esp`, the words, `mov eax, at; call eax;
    // mov [after], esp; mov esp, ebp; pop ebp; ret`.
    let mut b = vec![0x55, 0x8b, 0xec, 0x89, 0x25];
    b.extend(before.to_le_bytes());
    for i in (0..words.len()).rev() {
        b.extend([0xff, 0x75, 8 + 4 * i as u8]);
    }
    b.push(0xb8);
    b.extend(at.to_le_bytes());
    b.extend([0xff, 0xd0, 0x89, 0x25]);
    b.extend(after.to_le_bytes());
    b.extend([0x8b, 0xe5, 0x5d, 0xc3]);
    // Code that ran is not written over: each call has its own.
    let n = e.mem.u32(INPUT_WORDS + 0x38);
    e.mem.set_u32(INPUT_WORDS + 0x38, n + 1);
    let caller = caller + 0x80 * n;
    e.mem.write(caller, &b);
    let answer = run(e, caller, words);
    assert_eq!(e.mem.u32(before), e.mem.u32(after), "the stack is cleaned");
    answer
}

/// Without a plugin's function there, the import's place holds its own address and the thunk
/// reaches the engine's DirectInput, from Rust and from x86 code.
fn an_untouched_import_place_leads_to_the_engine(e: &mut Engine) {
    use engine_platform::dinput;
    e.mem.map(INPUT_CODE, 0x1_0000);
    e.mem.write(INTERFACE, &DIRECT_INPUT_8A);
    e.mem.write(KEYBOARD, &dinput::GUID_SYS_KEYBOARD);
    let place = x86::DIRECT_INPUT_PLACE;
    assert_eq!(e.mem.u32(place), place);
    let object = direct_input(e);
    let methods = e.mem.u32(object);
    assert_eq!(e.mem.u32(methods), dinput::DIRECT_INPUT_CODE);
    e.mem.set_u32(MADE, 0);
    assert_eq!(from_x86(e, x86::DIRECT_INPUT_THUNK, &CREATE), 0);
    let object = e.mem.u32(MADE);
    assert_eq!(e.mem.u32(object), methods, "the engine's object again");
}

/// What xNVSE does (its 1007cc30 and 1007cab0 on): its function in the import's place calls the one
/// that was there and gives the game an object of its own, whose methods hand the call on.
fn a_plugin_s_function_in_the_import_place_is_called(e: &mut Engine) {
    use engine_platform::dinput;
    let [hook, method] = [0x4000, 0x4100].map(|o| INPUT_CODE + o);
    let [saved, object, methods, hooked, called, made] =
        [0x40, 0x50, 0x60, 0x80, 0x84, 0x88].map(|o| INPUT_WORDS + o);
    // `push ebp; mov ebp, esp; inc [hooked]; push [ebp+18]; lea ecx, [ebp+18]; push ecx;
    // push [ebp+10]; push [ebp+c]; push [ebp+8]; call [saved]; test eax, eax; jne over`
    let mut b = vec![0x55, 0x8b, 0xec, 0xff, 0x05];
    b.extend(hooked.to_le_bytes());
    b.extend([0xff, 0x75, 0x18, 0x8d, 0x4d, 0x18, 0x51]);
    b.extend([0xff, 0x75, 0x10, 0xff, 0x75, 0x0c, 0xff, 0x75, 0x08]);
    b.extend([0xff, 0x15]);
    b.extend(saved.to_le_bytes());
    b.extend([0x85, 0xc0, 0x75, 18]);
    // `mov ecx, [ebp+18]; mov [object+4], ecx; mov ecx, [ebp+14]; mov [ecx], object;`
    // `over: pop ebp; ret 14`
    b.extend([0x8b, 0x4d, 0x18, 0x89, 0x0d]);
    b.extend((object + 4).to_le_bytes());
    b.extend([0x8b, 0x4d, 0x14, 0xc7, 0x01]);
    b.extend(object.to_le_bytes());
    b.extend([0x5d, 0xc2, 0x14, 0]);
    e.mem.write(hook, &b);
    // `push ebp; mov ebp, esp; inc [called]; mov eax, [ebp+8]; mov ecx, [eax+4]; mov eax, [ecx];
    // mov [ebp+8], ecx; pop ebp; jmp [eax+c]`
    let mut b = vec![0x55, 0x8b, 0xec, 0xff, 0x05];
    b.extend(called.to_le_bytes());
    b.extend([0x8b, 0x45, 0x08, 0x8b, 0x48, 0x04, 0x8b, 0x01]);
    b.extend([0x89, 0x4d, 0x08, 0x5d, 0xff, 0x60, 0x0c]);
    e.mem.write(method, &b);
    e.mem.set_u32(object, methods);
    e.mem.set_u32(methods + 0xc, method);

    let place = x86::DIRECT_INPUT_PLACE;
    let was = e.mem.u32(place);
    e.mem.set_u32(saved, was);
    e.mem.set_u32(place, hook);
    // First as code that no DLL's file names, then as the loader registers a DLL's own.
    assert_eq!(direct_input(e), object, "the plugin's object");
    x86::register(e, hook, x86::entry_any);
    x86::register(e, method, x86::entry_any);
    assert_eq!(direct_input(e), object, "the plugin's object");
    e.mem.set_u32(MADE, 0);
    assert_eq!(from_x86(e, x86::DIRECT_INPUT_THUNK, &CREATE), 0);
    assert_eq!(e.mem.u32(MADE), object, "for x86 code too");
    assert_eq!(e.mem.u32(hooked), 3, "once for each call");

    // `CreateDevice` as the game calls it at 00a2272b: the plugin's method, then the engine's.
    let device = |e: &mut Engine| {
        let device = e.mem.u32(made);
        e.mem.set_u32(made, 0);
        let methods = e.mem.u32(device);
        assert_eq!(e.mem.u32(methods), dinput::DEVICE_CODE);
    };
    assert_eq!(e.vcall(object, 0xc, &[KEYBOARD, made, 0]).eax, 0);
    device(e);
    assert_eq!(from_x86(e, method, &[object, KEYBOARD, made, 0]), 0);
    device(e);
    assert_eq!(e.mem.u32(called), 2);

    e.mem.set_u32(place, was);
    assert_ne!(direct_input(e), object, "the engine's own again");
}

/// `search(target, VirtualQuery, VirtualAlloc)`: how Microsoft's Detours looks for 64 KB below a
/// function it changes. From one 64 KB step below the target down to 0x80000: where the memory is
/// free and large enough it asks for it, else it goes on one step below the allocation's base. 0
/// if there is none, and here after a thousand steps too, where Detours would go on for ever.
const SEARCH: [u8; 0x7d] = [
    0x55, 0x89, 0xe5, 0x53, 0x56, 0x83, 0xec, 0x1c, // push ebp, ebx, esi; 28 bytes
    0xbe, 0xe8, 0x03, 0, 0, 0x8b, 0x5d, 0x08, // mov esi, 1000; mov ebx, [ebp+8]
    0x81, 0xeb, 0, 0, 1, 0, 0x81, 0xe3, 0, 0, 0xff, 0xff, // sub ebx, 10000; and ebx, ffff0000
    0x4e, 0x74, 0x55, // again: dec esi; je fail
    0x81, 0xfb, 0, 0, 8, 0, 0x76, 0x4d, // cmp ebx, 80000; jbe fail
    0x6a, 0x1c, 0x8d, 0x45, 0xdc, 0x50, 0x53, 0xff, 0x55, 0x0c, // query(ebx, [ebp-24], 28)
    0x85, 0xc0, 0x74, 0x3f, // test eax, eax; je fail
    0x81, 0x7d, 0xec, 0, 0, 1, 0, 0x75, 0x25, // cmp State, MEM_FREE; jne step
    0x81, 0x7d, 0xe8, 0, 0, 1, 0, 0x72, 0x1c, // cmp RegionSize, 10000; jb step
    0x6a, 0x40, 0x68, 0, 0x30, 0, 0, 0x68, 0, 0, 1, 0, 0x53, 0xff, 0x55,
    0x10, // alloc(ebx, 10000, MEM_RESERVE | MEM_COMMIT, PAGE_EXECUTE_READWRITE)
    0x85, 0xc0, 0x75, 0x1b, // test eax, eax; jne done
    0x81, 0xeb, 0, 0, 1, 0, 0xeb, 0xb9, // sub ebx, 10000; jmp again
    0x8b, 0x5d, 0xe0, // step: mov ebx, AllocationBase
    0x81, 0xeb, 0, 0, 1, 0, 0x81, 0xe3, 0, 0, 0xff, 0xff, 0xeb, 0xa8, // as above; jmp again
    0x31, 0xc0, // fail: xor eax, eax
    0x8d, 0x65, 0xf8, 0x5e, 0x5b, 0x5d, 0xc3, // done: pop esi, ebx, ebp; ret
];

const COMMIT: u32 = 0x1000;
const RESERVE: u32 = 0x2000;
const DECOMMIT: u32 = 0x4000;
const RELEASE: u32 = 0x8000;
const FREE: u32 = 0x1_0000;
/// More than a page is written to before it is no longer watched (`jit::protect`).
const ROUNDS: u32 = 50;

/// `VirtualQuery`: base, allocation's base, size and state of the region at an address.
fn region(e: &mut Engine, at: u32) -> [u32; 4] {
    let to = INPUT_WORDS + 0x200;
    assert_eq!(windows(e, "VirtualQuery", &[at, to, 28]), 28, "{at:08x}");
    [0, 4, 12, 16].map(|o| e.mem.u32(to + o))
}

/// The search finds the next place below the game, and what it finds is the caller's own: code
/// written there runs, also after it was changed.
fn a_search_for_memory_below_the_game_finds_it(e: &mut Engine, helper: &x86::Module) {
    let search = INPUT_CODE + 0x6000;
    e.mem.write(search, &SEARCH);
    let [query, alloc] =
        ["VirtualQuery", "VirtualAlloc"].map(|name| win::resolve(e, "kernel32.dll", name));
    let words = [CHANGED[0], query, alloc];
    let game = x86::TEXT.start;
    for n in 1..=2 {
        let at = run(e, search, &words);
        assert_eq!(at, game - 0x1_0000 * n, "the next place below the game");
        assert_eq!(e.mem.bytes(at, 0x1_0000), [0; 0x1_0000]);
        for more in [5u8, 9] {
            // `mov eax, [esp+4]; add eax, more; ret`
            e.mem
                .write(at + 0x20, &[0x8b, 0x44, 0x24, 4, 0x83, 0xc0, more, 0xc3]);
            // As a DLL does after a change; what was translated before is dropped there.
            let words = [at, 0x1000, 0x20, INPUT_WORDS + 0x200];
            assert_eq!(windows(e, "VirtualProtect", &words), 1);
            assert_eq!(run(e, at + 0x20, &[100]), 100 + u32::from(more));
        }
    }

    let (committed, reserved, free) = (COMMIT, RESERVE, FREE);
    let low = game - 0x1_0000;
    let is = [low + 0x1000, low, 0xf000, committed];
    assert_eq!(region(e, low + 0x1234), is, "what the search was given");
    let is = [0x1_0000, game - 0x3_0000, free];
    let got = region(e, 0x1_0000);
    assert_eq!([got[0], got[2], got[3]], is, "free up to it");
    let [_, base, size, state] = region(e, CHANGED[0]);
    assert_eq!((base, state), (game, committed), "the game's image");
    assert!(size > 0x1000, "the pages behind it too");
    let at = helper.base + 0x1000;
    let is = [at, helper.base, helper.end - at, committed];
    assert_eq!(region(e, at + 1), is, "a DLL");
    // Each region leads on to the next, to the end of what a process has.
    let (mut at, mut regions) = (0u32, 0);
    while at < 0xffff_0000 {
        let [base, _, size, _] = region(e, at);
        assert!(base == at && size != 0, "{at:08x}: {base:08x} {size:#x}");
        (at, regions) = (at + size, regions + 1);
        assert!(regions < 0x1_0000, "too many regions");
    }
    let words = [at, INPUT_WORDS + 0x200, 28];
    assert_eq!(windows(e, "VirtualQuery", &words), 0, "the end");
    assert_eq!(run(e, nt("GetLastError"), &[]), 87);

    // Reserved first, a page of it committed later; and never where something is.
    let (at, all) = (game - 0x10_0000, 0x2_0000);
    assert_eq!(windows(e, "VirtualAlloc", &[at, all, reserved, 4]), at);
    assert_eq!(region(e, at), [at, at, all, reserved]);
    let page = at + 0x3000;
    assert_eq!(
        windows(e, "VirtualAlloc", &[page + 8, 8, committed, 4]),
        page
    );
    assert_eq!(region(e, page), [page, at, 0x1000, committed]);
    e.mem.set_u32(page, 7);
    for taken in [at, game, helper.base] {
        let words = [taken, 0x1000, reserved | committed, 0x40];
        assert_eq!(windows(e, "VirtualAlloc", &words), 0, "{taken:08x}");
        assert_eq!(run(e, nt("GetLastError"), &[]), 487);
    }
    // Memory from a call without an address may be committed again.
    let any = windows(e, "VirtualAlloc", &[0, 0x2000, reserved | committed, 4]);
    let words = [any + 0x1000, 0x1000, committed, 4];
    assert_eq!(windows(e, "VirtualAlloc", &words), any + 0x1000);
}

/// Calls the Windows function `name` from x86 code.
fn ask(e: &mut Engine, name: &str, words: &[u32]) -> u32 {
    let at = win::resolve(e, "kernel32.dll", name);
    from_x86(e, at, words)
}

/// `VirtualFree` gives memory back: it is free, whoever asks next gets it, with zeros and without
/// what was translated from it, and a wrong call changes nothing.
fn released_memory_is_given_again(e: &mut Engine) {
    let alloc = |e: &mut Engine, at: u32, size: u32| {
        windows(e, "VirtualAlloc", &[at, size, RESERVE | COMMIT, 0x40])
    };
    let free = |e: &mut Engine, at: u32, size: u32, kind: u32| {
        win::error(e, 7);
        let done = windows(e, "VirtualFree", &[at, size, kind]);
        (done, run(e, nt("GetLastError"), &[]))
    };
    let (done, wrong, nowhere) = ((1, 7), (0, 87), (0, 487));
    // `mov eax, n; ret`
    let code = |n: u8| [0xb8, n, 0, 0, 0, 0xc3];

    // A large range goes back and a part of it is asked for: how memory with a larger alignment is
    // got. Then the same at a place of the caller's own choice, which the engine gives.
    let large = alloc(e, 0, 0x30_0000);
    let chosen = x86::TEXT.start - 0x20_0000;
    assert_eq!(alloc(e, chosen, 0x3_0000), chosen);
    for (all, size, part) in [
        (large, 0x30_0000, large + 0x10_0000),
        (chosen, 0x3_0000, chosen + 0x1_0000),
    ] {
        assert_ne!(all, 0);
        let inside = [all + 0x1000, all, size - 0x1000, COMMIT];
        assert_eq!(region(e, all + 0x1234), inside, "the caller's own");
        e.mem.write(part, &code(1));
        assert_eq!(run(e, part, &[]), 1);
        assert_eq!(free(e, all + 0x1000, 0, RELEASE), nowhere, "not its start");
        assert_eq!(free(e, all, size, RELEASE), wrong, "a size");
        assert_eq!(free(e, all, 0, 0), wrong, "no type");
        assert_eq!(region(e, all), [all, all, size, COMMIT], "still there");
        assert_eq!(free(e, all, 0, RELEASE), done);
        let [base, none, room, state] = region(e, all);
        assert_eq!((base, none, state), (all, 0, FREE));
        assert!(room >= size, "free: {room:#x}");
        assert_eq!(free(e, all, 0, RELEASE), nowhere, "twice");
        assert_eq!(windows(e, "VirtualAlloc", &[part, 0x1000, COMMIT, 4]), 0);

        assert_eq!(alloc(e, part, 0x5000), part, "a part of it");
        assert_eq!(region(e, part), [part, part, 0x5000, COMMIT]);
        assert_eq!(e.mem.bytes(part, 0x5000), [0; 0x5000]);
        e.mem.write(part, &code(2));
        assert_eq!(run(e, part, &[]), 2, "the new code");
        assert_eq!(free(e, part, 0, RELEASE), done);
    }

    // Decommitted pages: whole ones, and zero when they are committed again.
    let at = alloc(e, 0, 0x4000);
    for page in 0..4 {
        e.mem.set_u32(at + 0x1000 * page, 9);
    }
    assert_eq!(free(e, at + 0x1ffe, 4, DECOMMIT), done, "two pages");
    assert_eq!(free(e, at + 0x3000, 0x1001, DECOMMIT), nowhere, "too far");
    assert_eq!(free(e, at + 0x1000, 0, DECOMMIT), nowhere, "not its start");
    let words = [at, 0x4000, COMMIT, 4];
    assert_eq!(windows(e, "VirtualAlloc", &words), at);
    let left = [0, 1, 2, 3].map(|page| e.mem.u32(at + 0x1000 * page));
    assert_eq!(left, [9, 0, 0, 9]);
    assert_eq!(free(e, at, 0, DECOMMIT), done);
    assert_eq!(e.mem.u32(at), 0);
    assert_eq!(free(e, at, 0, RELEASE), done);

    // Tried until it fits: twelve times 16 MB is more than all of the DLLs' room.
    for _ in 0..12 {
        let more = alloc(e, 0, 0x100_0000);
        assert_ne!(more, 0, "the room is used up");
        let fits = more.next_multiple_of(0x40_0000);
        assert_eq!(free(e, more, 0, RELEASE), done);
        assert_eq!(alloc(e, fits, 0x40_0000), fits);
        assert_eq!(free(e, fits, 0, RELEASE), done);
    }

    // A DLL's code that gives its page back, gets it again, writes `mov eax, n; ret` there and
    // calls it, with nothing else in between.
    let again = INPUT_CODE + 0x6400;
    e.mem.write(
        again,
        &[
            0x55, 0x8b, 0xec, // push ebp; mov ebp, esp
            0x68, 0, 0x80, 0, 0, 0x6a, 0, 0xff, 0x75, 0x08, 0xff, 0x55, 0x10, // free
            0x6a, 0x40, 0x68, 0, 0x30, 0, 0, 0x68, 0, 0x10, 0,
            0, // alloc(code, 1000, 3000, 40)
            0xff, 0x75, 0x08, 0xff, 0x55, 0x14, // eax: the page
            0x8b, 0x4d, 0x0c, 0xc6, 0x00, 0xb8, 0x89, 0x48, 0x01, 0xc6, 0x40, 0x05, 0xc3, 0xff,
            0xd0, 0x5d, 0xc3, // call eax; pop ebp; ret
        ],
    );
    let [give, take] =
        ["VirtualFree", "VirtualAlloc"].map(|name| win::resolve(e, "kernel32.dll", name));
    for at in [alloc(e, 0, 0x1000), alloc(e, chosen, 0x1000)] {
        for n in 1..=ROUNDS {
            assert_eq!(run(e, again, &[at, n, give, take]), n, "at {at:08x}");
        }
        assert_eq!(free(e, at, 0, RELEASE), done);
    }

    // The thread's own stack: `mov eax, esp; ret`.
    let stack = INPUT_CODE + 0x6200;
    e.mem.write(stack, &[0x89, 0xe0, 0xc3]);
    let at = run(e, stack, &[]);
    let start = at - (at - x86::STACKS) % x86::STACK;
    let page = at & !0xfff;
    let is = [page, start, start + x86::STACK - page, COMMIT];
    assert_eq!(region(e, at), is, "one thread's stack");
    let second = x86::TEBS + x86::TEB;
    assert_eq!(region(e, second), [second, second, x86::TEB, COMMIT]);
}

/// Code that ran is changed, flushed or given its protection, and run again by code that calls
/// nothing else.
fn code_changed_before_a_flush_runs_as_it_is(e: &mut Engine) {
    let (caller, code) = (INPUT_CODE + 0x6300, INPUT_CODE + 0x7000);
    e.mem.write(code, &[0xb8, 0, 0, 0, 0, 0xc3]); // `mov eax, 0; ret`
    e.mem.write(
        caller,
        &[
            0x55, 0x8b, 0xec, // push ebp; mov ebp, esp
            0x8b, 0x45, 0x08, 0x8b, 0x4d, 0x0c, // mov eax, [ebp+8]; mov ecx, [ebp+c]
            0x89, 0x48, 0x01, // mov [eax+1], ecx
            0x6a, 6, 0x50, 0x6a, 0xff, 0xff, 0x55, 0x10, // flush(-1, eax, 6)
            0xff, 0x55, 0x08, 0x5d, 0xc3, // call [ebp+8]; pop ebp; ret
        ],
    );
    let flush = win::resolve(e, "kernel32.dll", "FlushInstructionCache");
    for n in 1..=ROUNDS {
        let now = run(e, caller, &[code, n, flush]);
        assert_eq!(now, n, "the code as it is after a flush");
    }

    let (caller, code) = (caller + 0x40, code + 0x2000);
    e.mem.write(code, &[0xb8, 0, 0, 0, 0, 0xc3]);
    e.mem.write(
        caller,
        &[
            0x55, 0x8b, 0xec, // push ebp; mov ebp, esp
            0x8b, 0x45, 0x08, 0x8b, 0x4d, 0x0c, // mov eax, [ebp+8]; mov ecx, [ebp+c]
            0x89, 0x48, 0x01, // mov [eax+1], ecx
            0xff, 0x75, 0x14, 0x6a, 0x40, 0x6a, 6, // protect(eax, 6, 40, [ebp+14])
            0x50, 0xff, 0x55, 0x10, 0xff, 0x55, 0x08, 0x5d,
            0xc3, // call [ebp+8]; pop ebp; ret
        ],
    );
    let protect = win::resolve(e, "kernel32.dll", "VirtualProtect");
    for n in 1..=ROUNDS {
        let now = run(e, caller, &[code, n, protect, INPUT_WORDS + 0x200]);
        assert_eq!(now, n, "the code as it is after VirtualProtect");
    }
}

/// `GetFullPathName`: a path on another machine or of a device is full, and one on another drive
/// is made full on that drive.
fn a_path_that_is_full_comes_back(e: &mut Engine) {
    let to = x86::put(e, &[0; 0x80]);
    let part = x86::put(e, &[0; 4]);
    let was = std::mem::replace(&mut e.kernel.current_directory, br"Z:\games".to_vec());
    for (name, full, last) in [
        (r"\\.\pipe\se-none", r"\\.\pipe\se-none", "se-none"),
        (r"\\se-none/share\a.txt", r"\\se-none\share\a.txt", "a.txt"),
        (r"\\se-none\share", r"\\se-none\share", ""),
        (r"\\?\UNC\se-none\share\a", r"\\?\UNC\se-none\share\a", "a"),
        (r"\\se-none\share\a\", r"\\se-none\share\a\", ""),
        (r"q:\x\..\a.txt", r"q:\a.txt", "a.txt"),
        (r"q:a.txt", r"q:\a.txt", "a.txt"),
        (r"a.txt", r"Z:\games\a.txt", "a.txt"),
    ] {
        let length = full.len() as u32;
        for wide in [false, true] {
            // The W call's own way with a drive's name is as it was.
            if wide && !name.starts_with(r"\\") {
                continue;
            }
            let bytes = |t: &str| -> Vec<u8> {
                let unit = |c: u8| if wide { vec![c, 0] } else { vec![c] };
                t.bytes().chain([0]).flat_map(unit).collect()
            };
            let call = ["GetFullPathNameA", "GetFullPathNameW"][usize::from(wide)];
            let at = x86::put(e, &bytes(name));
            e.mem.write(to, &[0xff; 0x80]);
            let short = ask(e, call, &[at, length, to, part]);
            assert_eq!(short, length + 1, "{call} {name}: the room it takes");
            assert_eq!(e.mem.u8(to), 0xff, "{call} {name}: too little room");
            assert_eq!(ask(e, call, &[at, 0x40, to, part]), length, "{call} {name}");
            let text = bytes(full);
            assert_eq!(e.mem.bytes(to, text.len() as u32), text, "{call} {name}");
            let start = (length as usize - last.len()) * (1 + usize::from(wide));
            let is = if last.is_empty() {
                0
            } else {
                to + start as u32
            };
            assert_eq!(e.mem.u32(part), is, "{call} {name}: the last name");
        }
    }
    e.kernel.current_directory = was;
}

/// The name of a pipe that is not there, as a `W` call takes it.
fn pipe_name(e: &mut Engine) -> u32 {
    let units = r"\\.\pipe\se-none".encode_utf16().chain([0]);
    let bytes: Vec<u8> = units.flat_map(u16::to_le_bytes).collect();
    x86::put(e, &bytes)
}

/// A DLL gets a failure of each kind where the engine would stop, unless the bridge is strict, as
/// it is in tests. Faults stop in both.
fn a_call_that_is_not_provided_fails_as_documented(e: &mut Engine, helper: &x86::Module) {
    use engine_platform::dinput::{DEVICE_CODE, DIRECT_INPUT_CODE};
    const FAILS: u32 = u32::MAX;
    const NOT_IMPLEMENTED: u32 = 0x8000_4001;
    const NO_AGGREGATION: u32 = 0x8004_0110;
    let put = |e: &mut Engine, text: &str| x86::put(e, &[text.as_bytes(), &[0]].concat());
    let folder = format!(
        "Z:{}\\se-made-{}",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let folder = folder.replace('/', "\\");
    let (made, all) = (put(e, &folder), put(e, &format!("{folder}\\*")));
    let (event, to) = (put(e, "an event"), x86::put(e, &[0xff; 0x48]));
    assert_eq!(windows(e, "CreateDirectoryA", &[made, 0]), 1);

    let named = [0, 1, 0, event];
    let strict = catch_unwind(AssertUnwindSafe(|| ask(e, "CreateEventA", &named)));
    assert!(strict.is_err(), "strict: the engine stops");
    assert!(refuse::refused("CreateEventA").is_empty());

    refuse::answer(true);
    let info = x86::put(e, &[0; 0x48]);
    let image = [0; 15];
    let pipe = put(e, r"\\.\pipe\se-none");
    let pipe_w = pipe_name(e);
    let share = put(e, r"\\se-none\share\*");
    let up = put(e, r"\\se-none\share\..\x");
    // The function, its words, its answer, and the last error if it sets one.
    let cases: [(&str, &[u32], u32, Option<u32>); 36] = [
        ("CreateEventA", &named, 0, Some(120)),
        ("FindFirstFileA", &[made, to], FAILS, Some(120)),
        ("FindFirstFileA", &[all, to], FAILS, Some(120)),
        ("FindClose", &[0x1234_5678], 0, Some(998)),
        ("FindNextFileA", &[FAILS, to], 0, Some(6)),
        // No such device, no such machine.
        ("CreateFileA", &[pipe, 0, 0, 0, 3, 0, 0], FAILS, Some(2)),
        ("CreateFileW", &[pipe_w, 0, 0, 0, 3, 0, 0], FAILS, Some(2)),
        ("GetFileAttributesA", &[pipe], FAILS, Some(2)),
        ("DeleteFileW", &[pipe_w], 0, Some(2)),
        ("MoveFileA", &[made, share], 0, Some(53)),
        ("FindFirstFileA", &[share, to], FAILS, Some(53)),
        ("GetFullPathNameA", &[up, 0, 0, 0], 0, Some(120)),
        ("ReadFile", &[1, to, 4, 0, to], 0, Some(120)),
        ("GetWindowLongA", &[1, -12i32 as u32], 0, Some(120)),
        (
            "GetPrivateProfileStringA",
            &[0, 0, 0, to, 16, 0],
            0,
            Some(120),
        ),
        (
            "SHGetFolderPathA",
            &[0, 0x8005, 0, 0, to + 8],
            NOT_IMPLEMENTED,
            None,
        ),
        ("mmioOpenA", &[0, info, 0], 0, None),
        ("mmioRead", &[0, to, 9000], FAILS, None),
        ("mmioClose", &[info, 0x10], 0x106, None),
        // Functions that nobody answers.
        ("GetWindowRect", &[0, to], 0, Some(120)),
        (
            "D3DXCreateTextureFromFileInMemoryEx",
            &image,
            0x8876_086a,
            None,
        ),
        ("CreateDXGIFactory2", &[0, to, to], 0x887a_0004, None),
        ("K32EnumProcessModules", &[1, to, 4, to], 0, Some(120)),
        ("Process32First", &[1, to], 0, Some(18)),
        ("GdiplusStartup", &[to, info, 0], 6, None),
        ("EnumDynamicTimeZoneInformation", &[0, to], 259, None),
        ("GdipFree", &[0], 0, None),
        ("RegOpenKeyExW", &[0, to, 0, 0, to], 2, None),
        ("RegQueryValueExW", &[0, to, 0, 0, to, to], 2, None),
        ("WSAStartup", &[0x202, to], 10091, None),
        (
            "SHGetFolderPathW",
            &[0, 5, 0, 0, to + 16],
            0x8000_4005,
            None,
        ),
        (
            "SHGetKnownFolderPath",
            &[to, 0, 0, to + 24],
            0x8000_4005,
            None,
        ),
        ("CreateDXGIFactory", &[to, to], 0x887a_0004, None),
        ("D3DXCreateTexture", &image[..8], 0x8876_086a, None),
        ("D3DXCreateFontA", &image[..12], 0x8876_086c, None),
        ("GdipLoadImageFromFile", &[to, to], 6, None),
    ];
    for (name, words, answer, last) in cases {
        win::error(e, 7);
        assert_eq!(ask(e, name, words), answer, "{name}");
        assert_eq!(run(e, nt("GetLastError"), &[]), last.unwrap_or(7), "{name}");
        assert!(!refuse::refused(name).is_empty(), "{name} is in the log");
    }
    assert_eq!(e.mem.u16(to), 0, "an empty list ends with two zeros");
    assert_eq!(e.mem.u8(to + 8), 0, "no path");
    assert_eq!(e.mem.u16(to + 16), 0, "no path in the W call either");
    assert_eq!(e.mem.u32(to + 24), 0, "nothing to free");
    assert_eq!(e.mem.u32(info + 0xc), 0x110, "why there is no sound file");

    // What the engine does provide still reaches it.
    let before = refuse::refused("CreateEventA").len();
    let handle = ask(e, "CreateEventA", &[0, 1, 0, 0]);
    assert_ne!(handle, 0);
    assert_eq!(windows(e, "CloseHandle", &[handle]), 1);
    assert_eq!(refuse::refused("CreateEventA").len(), before);

    // A DLL's calls count together: `push 0; push 0; mov eax, at; call eax; ret` in its empty end.
    let caller = helper.end - 0x200;
    assert_eq!(e.mem.bytes(caller, 0x20), [0; 0x20], "the DLL's empty end");
    let mut b = vec![0x6a, 0, 0x6a, 0, 0xb8];
    b.extend(win::resolve(e, "user32.dll", "GetWindowRect").to_le_bytes());
    b.extend([0xff, 0xd0, 0xc3]);
    e.mem.write(caller, &b);
    for _ in 0..3 {
        run(e, caller, &[]);
    }
    let line = ("nt.dll".to_owned(), "-".to_owned(), 3);
    assert!(refuse::refused("GetWindowRect").contains(&line));

    // The engine's DirectInput refuses these by itself.
    let outer = [CREATE[0], CREATE[1], INTERFACE, MADE, 1];
    assert_eq!(from_x86(e, x86::DIRECT_INPUT_PLACE, &outer), NO_AGGREGATION);
    assert_eq!(refuse::refused("DirectInput8Create").len(), 1);
    let object = direct_input(e);
    let create = DIRECT_INPUT_CODE + 0xc;
    let words = [object, KEYBOARD, MADE, 1];
    assert_eq!(from_x86(e, create, &words), NO_AGGREGATION);
    assert_eq!(refuse::refused("DirectInput8A.CreateDevice").len(), 1);
    assert_eq!(from_x86(e, create, &[object, KEYBOARD, MADE, 0]), 0);
    let device = e.mem.u32(MADE);
    let notify = DEVICE_CODE + 0x30;
    assert_eq!(from_x86(e, notify, &[device, 1]), NOT_IMPLEMENTED);
    assert_eq!(from_x86(e, notify, &[device, 0]), 0);
    let name = "DirectInputDevice8A.SetEventNotification";
    assert_eq!(refuse::refused(name).len(), 1, "the event alone");

    // An end the DLL asked for, and a jump to where nothing is.
    let end = catch_unwind(AssertUnwindSafe(|| ask(e, "ExitProcess", &[0])));
    assert!(end.is_err(), "ExitProcess");
    let fault = catch_unwind(AssertUnwindSafe(|| from_x86(e, 0x3900_0000, &[])));
    assert!(fault.is_err(), "a jump to nowhere");
    refuse::answer(false);
}

/// Runs the x86 code at its parameter.
fn leaver(e: &mut Engine, words: &[u32]) -> Ret {
    run(e, words[0], &[]);
    Ret::default()
}

/// Neither function that ends a thread comes back, and the thread has the code it was given.
fn a_thread_ends_itself(e: &mut Engine, imports: &[Import]) {
    let import = |name: &str| imports.iter().find(|i| i.name == name).unwrap().slot;
    let (start, came_back, code) = (0x3700_0000, INPUT_WORDS + 0x100, INPUT_WORDS + 0x104);
    e.mem.map(start, 0x1000);
    e.register(start, leaver);
    for (n, name) in ["ExitThread", "FreeLibraryAndExitThread"]
        .into_iter()
        .enumerate()
    {
        // `push 77; push 0; mov eax, at; call eax; mov [came_back], 1; ret`; the module only for
        // the second.
        let mut b = vec![0x6a, 77];
        b.extend(&[0x6a, 0][..2 * n]);
        b.push(0xb8);
        b.extend(win::resolve(e, "kernel32.dll", name).to_le_bytes());
        b.extend([0xff, 0xd0, 0xc7, 0x05]);
        b.extend(came_back.to_le_bytes());
        b.extend([1, 0, 0, 0, 0xc3]);
        let at = INPUT_CODE + 0x5000 + 0x80 * n as u32;
        e.mem.write(at, &b);
        let thread = e.call(import("CreateThread"), &[0, 0, start, at, 0, 0]).eax;
        let ended = e.call(import("WaitForSingleObject"), &[thread, 10_000]).eax;
        assert_eq!(ended, 0, "{name}: the thread ends");
        assert_eq!(e.call(import("GetExitCodeThread"), &[thread, code]).eax, 1);
        assert_eq!(e.mem.u32(code), 77, "{name}");
        assert_eq!(e.mem.u32(came_back), 0, "{name} came back");
    }
}

/// Functions that leave a number in ST0 by the original's own code, or by what every caller there
/// does with it, where the two tables did not agree. Without the number the caller's next FPU
/// instruction finds its register empty and makes a NaN, which as an integer is -2147483648.
const NUMBERS: [u32; 65] = [
    0x004a_1a00,
    0x004a_4240,
    0x004b_4ea0,
    0x004b_df90,
    0x004b_e060,
    0x004c_e340,
    0x004d_fea0,
    0x0050_7da0,
    0x0050_8090,
    0x0050_8140,
    0x0057_7c10,
    0x005c_9b30,
    0x005c_9b70,
    0x005c_9bb0,
    0x005c_9bf0,
    0x005c_9c30,
    0x005c_9cb0,
    0x0061_6a60,
    0x0064_3670,
    0x0064_3820,
    0x0066_33d0,
    0x0066_33e0,
    0x0068_5d20,
    0x006b_9940,
    0x006d_1600,
    0x007d_1b30,
    0x0086_c0c0,
    0x0086_c0d0,
    0x0086_c0e0,
    0x0086_c0f0,
    0x0086_c100,
    0x0086_c110,
    0x0086_c120,
    0x0086_c130,
    0x0088_8af0,
    0x0088_b850,
    0x008a_0a90,
    0x008a_0ad0,
    0x008a_0cd0,
    0x008b_e1b0,
    0x008b_e350,
    0x008b_e600,
    0x008b_e6d0,
    0x008b_e870,
    0x008b_ebb0,
    0x008b_ec80,
    0x008d_4870,
    0x0094_c640,
    0x0098_9e20,
    0x0098_9eb0,
    0x00c5_d320,
    0x00ce_00f0,
    0x00db_aa00,
    0x00db_ac80,
    0x00dc_7110,
    0x00dc_b400,
    0x00dd_d5a0,
    0x00df_6b10,
    0x00df_72c0,
    0x00df_72e0,
    0x00e5_4ad0,
    0x00e5_4b20,
    0x00e5_4ba0,
    0x00e6_2ac0,
    0x00e7_5a40,
];
/// Functions of which one table said so, and that leave none: one too many fills the FPU's stack.
const NO_NUMBERS: [u32; 3] = [0x008d_1e50, 0x0095_2720, 0x00df_b6d0];
/// Guest memory for the code that calls them.
const NUMBER_CODE: u32 = 0x3400_0000;
const NUMBER_WORDS: u32 = 0x3400_8000;

fn answer_a_number(_: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        st0: 2.5,
        ..Ret::default()
    }
}

/// x86 code gets the number a game function leaves in ST0, and finds the FPU's stack as it was
/// where the function leaves none.
fn numbers_reach_the_x86_code(e: &mut Engine) {
    e.mem.map(NUMBER_CODE, 0x1_0000);
    let (two, whole) = (NUMBER_WORDS, NUMBER_WORDS + 4);
    e.mem.set_u32(two, 2f32.to_bits());
    let mut wrong = vec![];
    // What BuildMenuString (00406620) does with a healing item's effect: the function's number,
    // `fmul`, and then a whole number of it.
    for (n, at) in [0x008b_ebb0u32, 0x008b_ec80].into_iter().enumerate() {
        x86::register(e, at, answer_a_number);
        let caller = NUMBER_CODE + 0x40 * n as u32;
        let mut b = vec![0xe8];
        b.extend(at.wrapping_sub(caller + 5).to_le_bytes());
        b.extend([0xd8, 0x0d]);
        b.extend(two.to_le_bytes());
        b.extend([0xdb, 0x1d]);
        b.extend(whole.to_le_bytes());
        b.push(0xc3);
        e.mem.write(caller, &b);
        run(e, caller, &[]);
        let got = e.mem.u32(whole) as i32;
        if got != 5 {
            wrong.push(format!("{at:08x}: 2.5 * 2 is {got} in the x86 code"));
        }
    }
    let rows = x86::numbers_by_the_engine();
    assert!(rows.len() > 1000, "{} functions with a number", rows.len());
    let with: BTreeSet<u32> = rows.into_iter().chain(NUMBERS).collect();
    let with = with.into_iter().map(|at| (at, 2.5));
    let without = NO_NUMBERS.into_iter().map(|at| (at, 0.0));
    for (at, number) in with.chain(without) {
        // Its original code runs, and nothing crosses.
        if x86::runs_itself(at) {
            continue;
        }
        x86::register(e, at, answer_a_number);
        // Where the code ends, `run` takes the number that stands on the FPU's stack, if any.
        let got = x86::run(e, at, &[0; 16], 0, 0).expect("it returns").st0;
        if got != number {
            wrong.push(format!("{at:08x}: {got} on the FPU's stack, not {number}"));
        }
    }
    assert!(wrong.is_empty(), "wrong numbers:\n{}", wrong.join("\n"));
}

/// What the game or a DLL writes in a run stays in the engine's memory: whoever asks for it by its
/// name must hear of that, not of what lies on the disk. itr-nvse asks for a save's size so.
fn a_dll_sees_the_files_of_this_run(e: &mut Engine) {
    let dir = std::env::temp_dir().join(format!("se-written-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("old.fos"), b"0123456789").unwrap();
    std::fs::write(dir.join("other.fos"), b"0123456789").unwrap();
    let path = |name: &str| format!("Z:{}\\{name}", dir.display()).replace('/', "\\");
    let put = |e: &mut Engine, text: &str| x86::put(e, &[text.as_bytes(), &[0]].concat());
    let (to, got) = (x86::put(e, &[0; 64]), x86::put(e, &[0; 4]));
    let write = |e: &mut Engine, name: &str, bytes: &[u8]| {
        let (at, from) = (put(e, &path(name)), x86::put(e, bytes));
        let (write, create_always) = (0x4000_0000, 2);
        let file = windows(e, "CreateFileA", &[at, write, 0, 0, create_always, 0x80, 0]);
        assert_ne!(file, u32::MAX);
        let words = [file, from, bytes.len() as u32, got, 0];
        assert_eq!(windows(e, "WriteFile", &words), 1);
        windows(e, "CloseHandle", &[file]);
    };
    write(e, "new.fos", &[7; 300]);
    write(e, "old.fos", &[7; 20]);
    let mut wrong = vec![];
    for (name, size) in [("new.fos", 300), ("old.fos", 20), ("other.fos", 10)] {
        let name = path(name);
        let at = put(e, &name);
        let wide: Vec<u8> = (name.bytes().chain([0])).flat_map(|b| [b, 0]).collect();
        let at_w = x86::put(e, &wide);
        for (call, at) in [("GetFileAttributesExA", at), ("GetFileAttributesExW", at_w)] {
            assert_eq!(windows(e, call, &[at, 0, to]), 1, "{call} {name}");
            let got = (e.mem.u32(to + 28), e.mem.u32(to + 32));
            if got != (0, size) {
                wrong.push(format!("{call}: {name} has {got:?} bytes, not {size}"));
            }
        }
    }
    // By another spelling of the name, and a folder, which has no size.
    std::fs::create_dir_all(dir.join("folder")).unwrap();
    let other = path("NEW.FOS").replace('\\', "/");
    for (name, size) in [(other, 300), (path("folder"), 0)] {
        let at = put(e, &name);
        assert_eq!(
            windows(e, "GetFileAttributesExA", &[at, 0, to]),
            1,
            "{name}"
        );
        let got = e.mem.u32(to + 32);
        if got != size {
            wrong.push(format!("{name} has {got} bytes, not {size}"));
        }
    }
    // A program file the run wrote over: `MapAndLoad` hands out its number of sections.
    let mut program = vec![0; 0x200];
    program[60] = 0x80;
    std::fs::write(dir.join("mapped.dll"), &program).unwrap();
    program[0x86] = 3;
    write(e, "mapped.dll", &program);
    let at = put(e, &path("mapped.dll"));
    let map = win::resolve(e, "imagehlp.dll", "MapAndLoad");
    assert_eq!(run(e, map, &[at, 0, to, 0, 1]), 1);
    let sections = e.mem.u32(to + 20);
    if sections != 3 {
        wrong.push(format!("MapAndLoad: {sections} sections, not 3"));
    }
    let gone = put(e, &path("other.fos"));
    assert_eq!(windows(e, "DeleteFileA", &[gone]), 1);
    assert_eq!(windows(e, "GetFileAttributesExA", &[gone, 0, to]), 0);

    // A settings file: its sections and their lines, as they were written.
    std::fs::write(dir.join("set.ini"), b"[Old]\r\na=1\r\n").unwrap();
    let ini = put(e, &path("set.ini"));
    let [new, key, value] = ["New", "b", "2"].map(|t| put(e, t));
    let words = [new, key, value, ini];
    assert_eq!(windows(e, "WritePrivateProfileStringA", &words), 1);
    let n = windows(e, "GetPrivateProfileSectionNamesA", &[to, 64, ini]);
    let names = e.mem.bytes(to, n);
    if names != b"Old\0New\0" {
        wrong.push(format!("sections {:?}", String::from_utf8_lossy(&names)));
    }
    let n = windows(e, "GetPrivateProfileSectionA", &[new, to, 64, ini]);
    let lines = e.mem.bytes(to, n);
    if lines != b"b=2\0" {
        wrong.push(format!("lines {:?}", String::from_utf8_lossy(&lines)));
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "wrong files:\n{}", wrong.join("\n"));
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
