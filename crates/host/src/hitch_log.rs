//! The hitch log, on in every run (`NV_HITCH_LOG=0` turns it off): each frame a player could feel as a jump writes
//! one `hitch:` line to the log, saying how long the frame was against the frames around it, where the player was,
//! where in the frame the time went, the one-off work counted in it (`engine_core::hitch`, `engine_platform::stream_hitch`) and
//! a plain-word guess of the main cause. An F12 report carries the session's lines (`hitches.txt`). Nothing in the
//! game changes, or when it runs: the log only reads counters and memory between two of main's frames.
//! `hitch_detection` decides which frames to log. `hitch_line` formats each line.
//!
//! **A hitch** is a frame of at least [`FLOOR_MS`] (8 ms; 6 ms where the typical frame is under 4 ms, above 250 fps) and at least twice the typical frame (the median of the
//! last [`WINDOW`] frames that were not loading screens). Twice the typical frame is the goal's own test (a frame
//! twice as long as those around it is a visible jump at any frame rate); the 8 ms floor keeps out the doubling of
//! a 3 ms frame, which no screen shows, while a 10-15 ms frame in a 5 ms stream (the 200 fps target on a fast
//! screen) is still caught. Lines of [`BIG_MS`] (16 ms, a whole 60 Hz refresh) or more say `big`. Loading-screen
//! frames are neither judged nor counted in the median; the first frame after one is judged and its line says so. Play
//! and menus keep a typical frame each; a frame is judged against the kind the
//! frame before it showed, so the frame that opens the Pip-Boy is judged against play. A loading screen is the
//! game's own (`uncap::screen`), a game loaded in the frame, or the loading screen's frames shown inside one of
//! main's frames (a `coc`, a door, fast travel: more than two presents in the frame).
//! At most [`BURST`] lines are written in any [`BURST_SECS`] seconds; the next line written says how many were not.
//! A measured run (`NV_FRAME_LOG` set) writes every one.
//!
//! **What it costs** (`a_normal_frame_costs_microseconds`: about 1.9 microseconds in a debug build): a frame that is not a hitch
//! takes two counter snapshots (about 60 relaxed loads), the stage marks' take and a median every 16 frames over
//! 128 values: a few microseconds. The counters cost one relaxed add at each counted event (heap blocks: a plain
//! load and store under the heap's lock) and, for waits and reads, a clock read pair around a call that already
//! blocks or reads the disk. The stage split costs about ten clock reads a frame (`engine_core::stage_time`'s
//! points), the frame tail's split sixteen more, main's own processor clock twice (about a microsecond each)
//! and two for each task main drains from the task queues there. Main's time
//! in the guest heap and in each script run is timed only with `NV_HITCH_HEAP=1` (two clock reads a block or a run:
//! about 4 ms on the pause menu's 80,000-block opening frame). A hitch frame adds one formatted line, handed to the
//! log's own thread, which writes it ([`Lines`]: a write that blocks never holds main), and, when the player's cell
//! changed since the last line, one call of the cell's `GetEditorID`.

pub use crate::hitch_detection::{
    judge, Cap, Detector, Judge, Judged, Shown, Verdict, BIG_MS, BURST, BURST_SECS, FAST_FLOOR_MS,
    FAST_MS, FLOOR_MS, LOADING_PRESENTS, WINDOW,
};
pub use crate::hitch_line::{stages_of, Frame, TAIL_SPLIT_MS};
use engine::Engine;
use engine_core::hitch::{Count, COUNTS};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// `PlayerCharacter` and its parent cell (`008d6f30`).
const PLAYER: u32 = 0x011d_ea3c;
/// `Tile::iHibernatingTileCount` (Xbox PDB): the interface's hibernating tiles.
const HIBERNATING_TILE_COUNT: u32 = 0x011f_32d8;
const PARENT_CELL: u32 = 0x40;
const POSITION: u32 = 0x30;

/// The stage marks of the frame just ended (taken once a frame for the hitch log and the frame log), when the
/// points are timed.
pub fn take_stages() -> Option<[(f64, u64); engine_core::stage_time::COLUMNS]> {
    if !engine_core::stage_time::points_on() {
        return None;
    }
    // The game's frame tail ends and the host's time between frames starts here.
    engine_core::stage_time::point(engine_core::stage_time::Point::Host);
    Some(engine_core::stage_time::take())
}

/// Where the log's lines leave main: main formats a line, keeps the F12 report's copy of it and hands it over
/// ([`Lines::send`], a channel push that never waits); a thread of the log's own writes it. The write can block for as
/// long as the file, pipe or console behind the stream makes it wait (a pipe whose reader a busy machine starves, a
/// disk flushing other writes): in the lead's route run with mods on 2026-11-23, while the Vulkan driver compiled a
/// cold pipeline cache, main spent 360 ms writing one hitch line, a stutter of the log's own making. Every other input
/// of the line is a counter or a record only main and the counting touch.
pub struct Lines {
    /// The writer thread's channel (none when the thread could not be started: main writes, as before).
    tx: Option<Sender<String>>,
    /// Lines handed over ([`Lines::send`]).
    sent: AtomicU64,
    /// Lines written, and the condition variable [`Lines::flush`] waits on.
    written: Arc<(Mutex<u64>, Condvar)>,
    /// What keeps a line on main before the hand-over (the F12 report's copy), so a report built after
    /// [`Lines::send`] has it whatever the writer thread is doing.
    keep: fn(String),
}

impl Lines {
    /// A writer thread over `sink`: each line written whole ([`write_line`]), in the order sent; `keep` takes each
    /// line on the caller's thread first.
    pub fn new(mut sink: Box<dyn Write + Send>, keep: fn(String)) -> Lines {
        let written = Arc::new((Mutex::new(0u64), Condvar::new()));
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let done = written.clone();
        let thread = std::thread::Builder::new()
            .name("hitch log".into())
            .spawn(move || {
                for line in rx {
                    write_line(&mut *sink, line);
                    count_written(&done);
                }
            });
        Lines {
            tx: thread.is_ok().then_some(tx),
            sent: AtomicU64::new(0),
            written,
            keep,
        }
    }

    /// Keeps `line` (on this thread) and hands it to the writer thread; never waits for its write.
    pub fn send(&self, line: String) {
        (self.keep)(line.clone());
        self.sent.fetch_add(1, SeqCst);
        let line = match &self.tx {
            Some(tx) => match tx.send(line) {
                Ok(()) => return,
                Err(std::sync::mpsc::SendError(line)) => line,
            },
            None => line,
        };
        // No writer thread: written here, as before.
        write_line(&mut std::io::stderr(), line);
        count_written(&self.written);
    }

    /// Waits until every line sent so far is written, at most `limit`; whether they all were.
    pub fn flush(&self, limit: Duration) -> bool {
        let want = self.sent.load(SeqCst);
        let deadline = Instant::now() + limit;
        let (count, wake) = &*self.written;
        let mut written = count.lock().unwrap_or_else(PoisonError::into_inner);
        while *written < want {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            written = wake
                .wait_timeout(written, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        true
    }
}

/// One more line written: counted, and [`Lines::flush`] woken.
fn count_written(written: &(Mutex<u64>, Condvar)) {
    let (count, wake) = written;
    *count.lock().unwrap_or_else(PoisonError::into_inner) += 1;
    wake.notify_all();
}

/// A line written with one call, its text and its newline together, so another thread's write to the same stream (the
/// viewer's 5-second summary, a panic's message) cannot land between them.
fn write_line(sink: &mut dyn Write, line: String) {
    let mut line = line;
    line.push('\n');
    let _ = sink.write_all(line.as_bytes());
}

/// The standard error stream as the run's line writer writes it ([`lines`]): each line in one `write_all` under the
/// stream's lock. (Tests can hold its writes: [`tests::hold_point`].)
struct ErrStream;

impl Write for ErrStream {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.write_all(bytes).map(|()| bytes.len())
    }

    fn write_all(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        #[cfg(test)]
        tests::hold_point();
        std::io::stderr().write_all(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        std::io::stderr().flush()
    }
}

/// The standard output stream for [`print_line`].
struct OutStream;

impl Write for OutStream {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.write_all(bytes).map(|()| bytes.len())
    }

    fn write_all(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        let mut out = std::io::stdout().lock();
        out.write_all(bytes)?;
        out.flush()
    }

    fn flush(&mut self) -> std::io::Result<()> {
        std::io::stdout().flush()
    }
}

static LINES: OnceLock<Lines> = OnceLock::new();
static OUT_LINES: OnceLock<Lines> = OnceLock::new();

/// How long a panic on the host's main thread waits for the lines on their way ([`lines`]' panic hook).
const PANIC_FLUSH: Duration = Duration::from_millis(250);

/// The run's line writer, started at the first line. Its lines are written out before the process ends: every end
/// goes through the platform layer's `end_process`, which runs [`flush_lines`] first (`engine_platform::on_end`); and
/// a panic on the host's main thread (the one that started it) waits a moment for them before its own message (a game
/// thread's panic is the game's, caught and kept quiet on purpose: nothing is waited for there).
fn lines() -> &'static Lines {
    LINES.get_or_init(|| {
        engine_platform::on_end(flush_lines);
        let host = std::thread::current().id();
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().id() == host {
                for lines in [&LINES, &OUT_LINES] {
                    if let Some(lines) = lines.get() {
                        lines.flush(PANIC_FLUSH);
                    }
                }
            }
            before(info)
        }));
        Lines::new(
            Box::new(ErrStream),
            engine_platform::d3d9real::note_report_hitch,
        )
    })
}

/// A line for the standard output, written off main as the hitch lines are (the viewer's 5-second summary).
pub fn print_line(line: String) {
    // Started with the hitch lines' writer, whose end flush and panic hook cover both.
    let _ = lines();
    OUT_LINES
        .get_or_init(|| Lines::new(Box::new(OutStream), |_| {}))
        .send(line);
}

/// Waits (at most a second each) until every line handed over is written: before the process ends.
pub fn flush_lines() {
    for lines in [&LINES, &OUT_LINES] {
        if let Some(lines) = lines.get() {
            lines.flush(Duration::from_secs(1));
        }
    }
}

/// The hitch log of a run.
pub struct HitchLog {
    judge: Judge,
    cap: Cap,
    /// A measured run (`NV_FRAME_LOG`): every hitch is written, none left out.
    uncapped: bool,
    /// The presents submitted so far.
    presents: u32,
    last: Option<Instant>,
    start: Instant,
    frame: u64,
    game: [u64; COUNTS],
    stream: [u64; engine_platform::stream_hitch::COUNTS],
    /// Hitches this session: all, and the big ones.
    pub hitches: u64,
    pub big: u64,
}

impl HitchLog {
    /// The log, unless `NV_HITCH_LOG=0` (which also stops the counting and the stage split).
    pub fn from_env() -> Option<HitchLog> {
        let off = std::env::var("NV_HITCH_LOG").is_ok_and(|v| v.trim() == "0");
        engine_core::hitch::set_on(!off);
        engine_core::stage_time::set_points(!off);
        // The render and queue threads' blocking calls are timed with the log on.
        engine_platform::stream_hitch::set_on(!off);
        if off {
            engine_platform::d3d9real::set_report_hitch_totals(None);
            return None;
        }
        engine_platform::d3d9real::set_report_hitch_totals(Some((0, 0, 0)));
        Some(HitchLog {
            judge: Judge::default(),
            cap: Cap::default(),
            uncapped: std::env::var_os("NV_FRAME_LOG").is_some(),
            presents: 0,
            last: None,
            start: Instant::now(),
            frame: 0,
            game: engine_core::hitch::snapshot(),
            stream: engine_platform::stream_hitch::snapshot(),
            hitches: 0,
            big: 0,
        })
    }

    /// After one of main's frames: `stages` the stage marks' take of this frame (none when nothing took them). Reads
    /// counters and guest memory only: no guest code runs here, so a recorded or repeatable run is the same with the
    /// log on or off.
    pub fn record(&mut self, e: &mut Engine, stages: Option<&[(f64, u64)]>) {
        self.record_frame(e, stages);
        // The record's own time (its line built and written) is the first part of the host's time to the next frame.
        engine_core::stage_time::host_mark(engine_core::stage_time::HostMark::HitchLog);
    }

    /// [`HitchLog::record`]'s work.
    fn record_frame(&mut self, e: &mut Engine, stages: Option<&[(f64, u64)]>) {
        let now = Instant::now();
        let frame_ms = self.last.map(|t| now.duration_since(t).as_secs_f64() * 1e3);
        self.last = Some(now);
        let frame = self.frame;
        self.frame += 1;
        let game_now = engine_core::hitch::snapshot();
        let stream_now = engine_platform::stream_hitch::snapshot();
        let game = engine_core::hitch::since(&game_now, &self.game);
        let stream: Vec<u64> = stream_now
            .iter()
            .zip(&self.stream)
            .map(|(a, b)| a.wrapping_sub(*b))
            .collect();
        self.game = game_now;
        self.stream = stream_now;
        let longest_wait = engine_core::hitch::take_longest_wait();
        let largest_read = engine_core::hitch::take_largest_read();
        let lock_holder = engine_core::hitch::take_lock_holder(e.kernel.id());
        let section_holder = engine_core::hitch::take_section_holder(e.kernel.id());
        let hibernating = if e.mem.is_mapped(HIBERNATING_TILE_COUNT) {
            e.mem.u32(HIBERNATING_TILE_COUNT)
        } else {
            0
        };
        let longest_task = engine_core::hitch::take_longest_task();
        let longest_calls = engine_platform::stream_hitch::take_longest();
        // Taken every frame (its drains are the frame's), after `take_stages` passed the host's mark.
        let tail = engine_core::stage_time::take_tail();
        // The host's time that ended at this frame's `OnIdle`, taken every frame too.
        let host_gap = engine_core::stage_time::take_host_gap();
        let screen = crate::uncap::screen(e);
        let presents = engine_platform::d3d9real::present_count(e).unwrap_or(0);
        let shown = Shown {
            loading_screen: screen == crate::uncap::Screen::Loading,
            menu: screen == crate::uncap::Screen::Menu,
            loads: game[Count::Loads as usize],
            presents: presents.wrapping_sub(self.presents),
        };
        self.presents = presents;
        let Some(judged) = self.judge.frame(frame_ms, shown) else {
            return;
        };
        let ms = frame_ms.unwrap_or(0.0);
        let secs = now.duration_since(self.start).as_secs_f64();
        let typical = match judged.verdict {
            Verdict::Normal => return,
            Verdict::Slowed(from, to) => {
                let line = format!(
                    "hitch log: frames slowed at frame {frame} ({secs:.1} s): the typical frame went from {from:.1} to \
                     {to:.1} ms (a new scene, the window out of focus or a slow stretch), measured again from here"
                );
                lines().send(line);
                return;
            }
            Verdict::Hitch(typical) => typical,
        };
        self.hitches += 1;
        if ms >= BIG_MS {
            self.big += 1;
        }
        let admitted = if self.uncapped {
            Some((0, 0.0))
        } else {
            self.cap.admit(secs, ms)
        };
        engine_platform::d3d9real::set_report_hitch_totals(Some((
            self.hitches,
            self.big,
            self.cap.left_out_in_all,
        )));
        let Some((left_out, longest_left_out)) = admitted else {
            return;
        };
        let f = Frame {
            ms,
            typical,
            frame,
            secs,
            after_load: judged.after_load,
            menu: judged.menu,
            place: place(e),
            stages: stages.map(stages_of),
            game: game.to_vec(),
            stream,
            longest_wait,
            largest_read,
            lock_holder,
            section_holder,
            hibernating,
            longest_task,
            longest_calls,
            tail,
            host_gap,
            left_out,
            longest_left_out,
        };
        lines().send(f.line());
    }
}

/// Where the player is, read from guest memory only (no guest code runs: the names are the forms' full names, as
/// `TESFullName` keeps them): an interior's name and form id, or outside the worldspace's and the grid cell.
fn place(e: &Engine) -> String {
    let player = e.mem.u32(PLAYER);
    if player == 0 {
        return "no player yet".into();
    }
    let cell = e.mem.u32(player + PARENT_CELL);
    let position = [0, 4, 8].map(|o| e.mem.f32(player + POSITION + o));
    crate::report_place::cell_place(e, cell, position)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cost of a normal frame's work (`--ignored`, release: `cargo test --release -p host --lib
    /// a_normal_frame_costs -- --ignored --nocapture`): the snapshots, the differences and the detector.
    #[test]
    #[ignore]
    fn a_normal_frame_costs_microseconds() {
        let mut d = Detector::default();
        let mut g = engine_core::hitch::snapshot();
        let n = 100_000;
        let t = Instant::now();
        for i in 0..n {
            let now = engine_core::hitch::snapshot();
            let s = engine_platform::stream_hitch::snapshot();
            std::hint::black_box(engine_core::hitch::since(&now, &g));
            std::hint::black_box(s);
            g = now;
            std::hint::black_box(engine_core::stage_time::take());
            std::hint::black_box(d.frame(5.0 + (i % 7) as f64 * 0.1));
        }
        println!(
            "{:.2} µs a frame",
            t.elapsed().as_secs_f64() * 1e6 / n as f64
        );
    }

    /// A stream whose writes wait until the test opens it (a pipe whose reader a busy machine starves, a console or
    /// file that holds the write): each write call it took, in order.
    struct HeldStream {
        open: Arc<(Mutex<bool>, Condvar)>,
        took: Arc<Mutex<Vec<String>>>,
    }

    impl Write for HeldStream {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            let (open, wake) = &*self.open;
            let mut o = open.lock().unwrap();
            while !*o {
                o = wake.wait(o).unwrap();
            }
            self.took
                .lock()
                .unwrap()
                .push(String::from_utf8_lossy(bytes).into_owned());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// The lines [`keep_for_test`] kept.
    static KEPT: Mutex<Vec<String>> = Mutex::new(Vec::new());

    fn keep_for_test(line: String) {
        KEPT.lock().unwrap().push(line);
    }

    /// A write that blocks (one hitch line's write took 360 ms in a route run) does not hold up main: each line is
    /// kept (the report's copy) and handed over at once while the stream holds every write, nothing is written
    /// meanwhile, and once the stream takes writes again each line is written in one call, text and newline together,
    /// in order, and a flush waits for them.
    #[test]
    fn a_write_that_blocks_does_not_hold_up_main() {
        let open = Arc::new((Mutex::new(false), Condvar::new()));
        let took = Arc::new(Mutex::new(Vec::new()));
        let lines = Lines::new(
            Box::new(HeldStream {
                open: open.clone(),
                took: took.clone(),
            }),
            keep_for_test,
        );
        // The stream opens by itself after 5 s, so a send that waited for the write would show as a slow send
        // (not a test that never ends).
        let (done, ended) = std::sync::mpsc::channel::<()>();
        let opener = {
            let open = open.clone();
            std::thread::spawn(move || {
                let _ = ended.recv_timeout(Duration::from_secs(5));
                *open.0.lock().unwrap() = true;
                open.1.notify_all();
            })
        };
        let t = Instant::now();
        for i in 0..3 {
            lines.send(format!("hitch {i}"));
        }
        let sent_in = t.elapsed();
        assert!(
            sent_in < Duration::from_secs(2),
            "the sends waited for the write: {sent_in:?}"
        );
        assert_eq!(
            *KEPT.lock().unwrap(),
            ["hitch 0", "hitch 1", "hitch 2"],
            "kept on the sending thread before any write"
        );
        assert!(
            !lines.flush(Duration::from_millis(100)),
            "nothing written while the stream holds its writes"
        );
        assert!(took.lock().unwrap().is_empty());
        *open.0.lock().unwrap() = true;
        open.1.notify_all();
        let _ = done.send(());
        assert!(lines.flush(Duration::from_secs(30)), "all written");
        assert_eq!(
            *took.lock().unwrap(),
            ["hitch 0\n", "hitch 1\n", "hitch 2\n"],
            "one write a line"
        );
        opener.join().unwrap();
    }

    /// The run's writer's stream held ([`hold_point`]; the global writer's test sets it).
    static HOLD: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

    /// [`ErrStream`]'s writes wait here while [`HOLD`] is set.
    pub(super) fn hold_point() {
        let mut held = HOLD.0.lock().unwrap_or_else(PoisonError::into_inner);
        while *held {
            held = HOLD.1.wait(held).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// The run's own writer ([`lines`]): a line sent is in the F12 report's hitch lines at once, while its write to the
    /// standard error stream is still held; and the platform layer's end of the process (its end hooks, which
    /// `end_process` runs first) waits for the held write before it goes on.
    #[test]
    fn the_run_s_lines_are_in_the_report_at_once_and_written_at_the_end() {
        engine_platform::d3d9real::set_report_hitch_totals(Some((0, 0, 0)));
        let line = format!("hitch log test line {}", std::process::id());
        *HOLD.0.lock().unwrap() = true;
        lines().send(line.clone());
        assert!(
            engine_platform::d3d9real::report_hitches_for_test().contains(&line),
            "in the report while its write is held"
        );
        let writer = LINES.get().expect("the run's writer");
        assert!(!writer.flush(Duration::ZERO), "its write is held");
        // The stream lets the write go 300 ms from now; the end hooks wait for it.
        let opener = std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            *HOLD.0.lock().unwrap() = false;
            HOLD.1.notify_all();
        });
        let t = Instant::now();
        engine_platform::run_end_hooks();
        assert!(
            writer.flush(Duration::ZERO),
            "written when the end hooks return (after {:?})",
            t.elapsed()
        );
        opener.join().unwrap();
    }
}
