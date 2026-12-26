//! What the mods' code does and whether it works, counted for each DLL: `NV_SE_CALLS=FILE`, off
//! without it.
//!
//! The file has a head line and then, once a second, a line for each DLL for which something was
//! counted since the block before; at a normal end of the run come its totals, with `total` in the
//! first column. The columns, with tabs between them:
//!
//! | Column | What |
//! |---|---|
//! | `time_s` | seconds since the script extender was loaded, or `total` |
//! | `frame` | the main thread's frame |
//! | `plugin` | the DLL; [`GAME`] for changed game functions of which no DLL can be named |
//! | `calls` | entries from the engine into it, or into a game function that it changed |
//! | `pieces` | pieces of its code translated |
//! | `windows_calls` | Windows calls of it that the program answered |
//! | `unknown` | instructions left out of a translation; reaching one ends the run |
//! | `unanswered` | Windows calls that nobody answers |
//! | `faults` | faults inside its code |
//! | `gave_up` | anything else the translator could not do for it |
//!
//! Calls from xNVSE or another DLL are not in `calls`, and a changed game function counts there
//! whether its hook is reached or not. Windows calls passed on by the helper DLL count for nt.dll.
//!
//! **What it costs the game.** A thread adds to words of its own; another thread adds them up and
//! writes the file.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::*};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

const HEAD: &str =
    "time_s\tframe\tplugin\tcalls\tpieces\twindows_calls\tunknown\tunanswered\tfaults\tgave_up\n";
/// Row 0, and the last row.
pub const GAME: &str = "(game functions)";
const OTHERS: &str = "(other DLLs)";
const ROWS: usize = 128;
const THREADS: usize = super::x86::THREADS as usize;

/// What a thread counts in its own words.
#[derive(Clone, Copy)]
pub enum Work {
    Calls,
    Pieces,
    WindowsCalls,
}
const WORK: usize = 3;
/// What does not work. Rare, so in words all threads share.
#[derive(Clone, Copy)]
pub enum Failure {
    Unknown,
    Unanswered,
    Fault,
    GaveUp,
}
const FAILURES: usize = 4;

static ON: AtomicBool = AtomicBool::new(false);
static DONE: [[[AtomicU64; WORK]; ROWS]; THREADS] =
    [const { [const { [const { AtomicU64::new(0) }; WORK] }; ROWS] }; THREADS];
static FAILED: [[AtomicU64; FAILURES]; ROWS] =
    [const { [const { AtomicU64::new(0) }; FAILURES] }; ROWS];
static FRAME: AtomicU64 = AtomicU64::new(0);
static LOG: OnceLock<Mutex<Log>> = OnceLock::new();

/// Whether anything is counted.
#[inline(always)]
pub fn on() -> bool {
    ON.load(Relaxed)
}

/// Adds `n` for game thread `thread`, which is the calling one.
#[inline(always)]
pub fn add(thread: usize, row: u8, what: Work, n: u64) {
    let word = &DONE[thread % THREADS][row as usize % ROWS][what as usize];
    word.store(word.load(Relaxed).wrapping_add(n), Relaxed);
}

/// Counts a failure; the first of its kind for a DLL is written to the game's log. A `row` past
/// the last stands for a DLL that has none.
#[cold]
pub fn failed(row: u8, what: Failure, n: u64, first: impl FnOnce() -> String) {
    if !on() || n == 0 {
        return;
    }
    let row = (row as usize).min(ROWS - 1);
    if FAILED[row][what as usize].fetch_add(n, Relaxed) == 0 {
        let kind = match what {
            Failure::Unknown => "an instruction is left out",
            Failure::Unanswered => "a Windows call nobody answers",
            Failure::Fault => "a fault in its code",
            Failure::GaveUp => "given up",
        };
        eprintln!(
            "script extender: {}: first time: {kind}: {}",
            name(row),
            first()
        );
    }
}

/// The main thread's frame, for the file.
pub fn frame() {
    if on() {
        FRAME.fetch_add(1, Relaxed);
    }
}

// ---- which DLL ----
/// The row of each 64 KB of the room for DLLs.
static ROW_OF: [AtomicU8; ROOM] = [const { AtomicU8::new(0) }; ROOM];
const ROOM: usize = ((super::x86::DLLS.end - super::x86::DLLS.start) >> 16) as usize;

/// The DLLs' names, by row.
static NAMES: [OnceLock<String>; ROWS] = [const { OnceLock::new() }; ROWS];

/// The DLL loaded as number `n` lies at these addresses.
pub fn module(n: usize, name: &str, at: std::ops::Range<u32>) {
    if !on() {
        return;
    }
    let row = (n + 1).min(ROWS - 1) as u8;
    let _ = NAMES[row as usize].set(name.to_owned());
    for a in at.step_by(0x1_0000) {
        let i = a.wrapping_sub(super::x86::DLLS.start) >> 16;
        if let Some(r) = ROW_OF.get(i as usize) {
            r.store(row, Relaxed);
        }
    }
}
/// The row of the DLL that holds this address, 0 for none.
#[inline(always)]
pub fn row(at: u32) -> u8 {
    let i = at.wrapping_sub(super::x86::DLLS.start) >> 16;
    ROW_OF.get(i as usize).map_or(0, |r| r.load(Relaxed))
}
fn name(row: usize) -> &'static str {
    match row {
        0 => GAME,
        _ if row == ROWS - 1 => OTHERS,
        _ => NAMES[row].get().map_or("(not loaded)", |n| n.as_str()),
    }
}

// ---- the file ----
/// One DLL's counts: calls, pieces, Windows calls, failures.
type Counts = [u64; WORK + FAILURES];
struct Log {
    to: std::fs::File,
    before: Vec<Counts>,
    began: Instant,
    over: bool,
}
fn read() -> Vec<Counts> {
    let mut rows = vec![[0; WORK + FAILURES]; ROWS];
    for thread in &DONE {
        for (row, words) in rows.iter_mut().zip(thread) {
            for (to, from) in row.iter_mut().zip(words) {
                *to += from.load(Relaxed);
            }
        }
    }
    for (row, words) in rows.iter_mut().zip(&FAILED) {
        for (to, from) in row[WORK..].iter_mut().zip(words) {
            *to = from.load(Relaxed);
        }
    }
    rows
}
impl Log {
    fn new(to: std::fs::File) -> Log {
        Log {
            to,
            before: vec![[0; WORK + FAILURES]; ROWS],
            began: Instant::now(),
            over: false,
        }
    }
    // Individual words can straddle a sample. Use the same sample for the final
    // interval and totals, even if a game thread is still running at shutdown.
    fn sample(&mut self, last: bool) {
        let frame = FRAME.load(Relaxed);
        let now = read();
        self.block(&now, frame, false);
        if last {
            self.block(&now, frame, true);
        }
        self.before = now;
    }

    fn block(&mut self, now: &[Counts], frame: u64, total: bool) {
        let seconds = self.began.elapsed().as_secs_f64();
        let time = match total {
            true => "total".to_owned(),
            false => format!("{seconds:.1}"),
        };
        let mut lines = String::new();
        for (i, (now, before)) in now.iter().zip(&self.before).enumerate() {
            let mut n = *now;
            if !total {
                n.iter_mut().zip(before).for_each(|(n, b)| *n -= *b);
            }
            if n.iter().all(|n| *n == 0) {
                continue;
            }
            let _ = write!(lines, "{time}\t{frame}\t{}", name(i));
            n.iter().for_each(|n| {
                let _ = write!(lines, "\t{n}");
            });
            lines.push('\n');
        }
        // A full disk must not end the game.
        let _ = self.to.write_all(lines.as_bytes());
    }
}

/// Counts from here on, if [`VARIABLE`] names a file.
pub fn start() -> Result<(), String> {
    match std::env::var_os(VARIABLE).filter(|v| !v.is_empty()) {
        Some(file) => start_into(file.into(), Duration::from_secs(1)),
        None => Ok(()),
    }
}
const VARIABLE: &str = "NV_SE_CALLS";
pub fn start_into(file: PathBuf, every: Duration) -> Result<(), String> {
    let failed = |w: std::io::Error| format!("{VARIABLE}={}: {w}", file.display());
    let mut to = std::fs::File::create(&file).map_err(failed)?;
    to.write_all(HEAD.as_bytes()).map_err(failed)?;
    if LOG.set(Mutex::new(Log::new(to))).is_err() {
        return Ok(());
    }
    ON.store(true, Relaxed);
    engine_platform::on_end(finish);
    std::thread::Builder::new()
        .name("NV_SE_CALLS".to_owned())
        .spawn(move || loop {
            std::thread::sleep(every);
            let mut log = LOG.get().expect("set above").lock();
            match &mut log {
                Ok(log) if !log.over => log.sample(false),
                _ => return,
            }
        })
        .map_err(failed)?;
    eprintln!("{VARIABLE}: counting into {}", file.display());
    Ok(())
}
/// The last block and the totals. Also from the handler of a fault that ends the run, so it does
/// not wait long for the writer.
pub fn finish() {
    let Some(log) = LOG.get() else { return };
    let mut log = match (0..200).find_map(|_| {
        log.try_lock().ok().or_else(|| {
            std::thread::sleep(Duration::from_millis(5));
            None
        })
    }) {
        Some(log) => log,
        None if log.is_poisoned() => log.lock().unwrap_or_else(PoisonError::into_inner),
        None => return,
    };
    if !std::mem::replace(&mut log.over, true) {
        log.sample(true);
    }
}
