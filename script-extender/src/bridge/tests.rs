//! The bridge without the game: the helper DLL (`nt/nt.c`), the Windows calls, code made here and
//! the counting of what the DLLs do (`counts.rs`).
//!
//! One test, because a process has one translator.

use super::listing::Lister;
use super::{counts, win, x86, HELPER};
use engine_core::exe::Import;
use engine_core::{Engine, Ret};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};

/// Where the import places of the engine's own Windows functions lie here.
const IMPORTS: u32 = 0x00fd_f000;
/// A game function that takes no word by the tables.
const CHANGED: u32 = 0x005b_5b90;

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

/// An engine with the engine's own imports, and the bridge started with the helper DLL.
fn engine() -> (Engine, Vec<Import>, x86::Module) {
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
    let lister = Lister::find(&std::env::temp_dir(), &[]).expect("objdump");
    let mut code = vec![0xccu8; (x86::TEXT.end - x86::TEXT.start) as usize];
    // `mov eax, 0; ret`
    let i = (CHANGED - x86::TEXT.start) as usize;
    code[i..i + 6].copy_from_slice(&[0xb8, 0, 0, 0, 0, 0xc3]);
    x86::start(&mut e, code, &program(&imports), lister);
    let helper = win::attach(&mut e, "nt.dll", None, HELPER).expect("the helper DLL");
    (e, imports, helper)
}

/// Calls the Windows function `name` as a DLL does.
fn windows(e: &mut Engine, name: &str, words: &[u32]) -> u32 {
    let at = win::resolve(e, "kernel32.dll", name);
    x86::run(e, at, words, 0, 0).expect("it returns").eax
}

#[test]
fn the_bridge_does_what_windows_does() {
    let (mut e, imports, helper) = engine();
    a_mapping_leaves_the_file_where_it_stands(&mut e);
    many_threads_run_a_dll_s_code(&mut e, &imports);
    // Last: the parts above run without the counting, as for every player.
    the_dlls_calls_and_failures_are_counted(&mut e, &helper);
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

fn worker(e: &mut Engine, _: &[u32]) -> Ret {
    windows(e, "GetCurrentThreadId", &[]);
    CAME_BACK.fetch_add(1, SeqCst);
    Ret::default()
}

/// Stewie's Tweaks starts a thread for each hacking menu: a session makes far more threads, one
/// after another, than ever run at once.
fn many_threads_run_a_dll_s_code(e: &mut Engine, imports: &[Import]) {
    let import = |name: &str| imports.iter().find(|i| i.name == name).unwrap().slot;
    let (start, threads) = (0x3100_0000, 250);
    e.mem.map(start, 0x1000);
    e.register(start, worker);
    for n in 1..=threads {
        let thread = e.call(import("CreateThread"), &[0, 0, start, 0, 0, 0]).eax;
        e.call(import("WaitForSingleObject"), &[thread, 10_000]);
        assert_eq!(CAME_BACK.load(SeqCst), n, "thread {n}");
    }
}

/// The test tools read these counts: they have to be right, and off unless asked for.
fn the_dlls_calls_and_failures_are_counted(e: &mut Engine, helper: &x86::Module) {
    assert!(!counts::on());
    counts::frame();
    let file = std::env::temp_dir().join(format!("se-counts-{}.tsv", std::process::id()));
    counts::start_into(file.clone(), Duration::from_millis(20)).expect("the count file");

    // A DLL gets its row when it is loaded; this one was there before.
    counts::module(0, "nt.dll", helper.base..helper.end);
    // A DLL loaded now gets its row from the loader.
    let second = win::attach(e, "second.dll", None, HELPER).expect("the helper DLL again");
    e.call(second.exports["GetACP"], &[]);
    let nt = |name: &str| helper.exports[name];
    // Calls that go through the engine, some of them after the first block is written.
    let calls = 50;
    for i in 0..calls {
        e.call(nt("GetACP"), &[]);
        if i == calls / 2 {
            let text = || std::fs::read_to_string(&file).unwrap();
            let began = Instant::now();
            while !text().contains("\tnt.dll\t") && began.elapsed() < Duration::from_secs(30) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
    // Code that is first reached now, and the Windows call in it.
    let sleep = nt("SwitchToThread");
    x86::run(e, sleep, &[], 0, 0).expect("it returns");
    // A game function that a DLL's jump replaces belongs to that DLL. Its answer is the DLL's.
    let answer = x86::run(e, nt("GetACP"), &[], 0, 0)
        .expect("it returns")
        .eax;
    let mut jump = vec![0xe9];
    jump.extend((nt("GetACP").wrapping_sub(CHANGED + 5)).to_le_bytes());
    e.mem.write(CHANGED, &jump);
    x86::take_patches(e);
    assert_eq!(x86::owner(CHANGED), counts::row(sleep));
    assert_eq!(e.call(CHANGED, &[]).eax, answer, "the changed function");
    // `call` to where nothing is, in the empty end of the DLL's room: the DLL's failure.
    let (at, nowhere) = (helper.end - 0x100, 0x3000_0000u32);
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
    assert!(text
        .lines()
        .skip(1)
        .all(|l| l.split('\t').nth(1) == Some("0")));
    assert_eq!(total("second.dll")[0], 1, "a call into the second DLL");
    let helper = total("nt.dll");
    assert_eq!(helper[0], calls + 1, "calls into the helper DLL");
    assert!(helper[1] > 0, "pieces translated");
    assert!(helper[2] > 0, "Windows calls answered");
    assert_eq!(helper[3..], [0, 2, 0, 1], "failures");
    let blocks: Vec<u64> = text
        .lines()
        .filter(|l| !l.starts_with("total") && l.split('\t').nth(2) == Some("nt.dll"))
        .map(|l| l.split('\t').nth(3).unwrap().parse().unwrap())
        .collect();
    assert!(blocks.len() > 1, "a block at a time");
    assert_eq!(
        blocks.iter().sum::<u64>(),
        helper[0],
        "the blocks add up to the totals"
    );
}
