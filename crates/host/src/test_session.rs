//! A test session (`NV_TEST_SESSION=DIR`, off unless a start script sets it): the run writes down
//! everything the player enters and every step of its clock, so that the same run can be played
//! again without a person (`NV_TEST_REPLAY=FILE`), and says live what it does (`live.txt`).
//!
//! **What makes a run repeat.** With its threads stepped the game depends on inputs from
//! outside: files, controls, the clock and GPU query answers. A session runs on the virtual
//! clock of `NV_REPEATABLE` (fixed wall clock and process id), and this module
//! moves that clock by the real time that passed, at points that come back in the same order in
//! every run: the game's own clock calls and sleeps ([`WRAPPED`]) and the end of each of main's
//! frames. Each move is written down with its place. A replay makes the same moves at the same
//! places. The game's random numbers need nothing more: their seeds come from the clock.
//!
//! **Files in DIR**: `input.tsv` ([`Event`] and `q` GPU answers), `track.tsv` (clock, calls and
//! the player's place: the same in every exact replay), `times.tsv` (each frame's real time),
//! `live.txt` (the state now, for a display beside the game) and `recordings/NN/` (F10 to F10).
//!
//! Nothing here touches the disk on main's frames: lines go to a thread of their own.

use engine::Engine;
use engine_core::abi::{AbiFn, Ret};
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

mod live;
mod queries;
mod sound_watch;

/// The recording key: `DIK_F10`. The game has no use for it and it is the session's alone, so it
/// never reaches the game.
const RECORD_KEY: u8 = 0x44;
/// The clock is moved inside a frame only when it is this far behind the real time (us).
const STEP_US: u64 = 2000;
/// A frame after the recorded ones: a 60th of a second.
const AFTER_US: u64 = 16_667;
/// The first line of `input.tsv`.
const HEADER: &str = "mci-input 2";
const LEGACY: &str = "mci-input 1";

/// One line of `input.tsv`. Lines before an [`Event::Frame`] belong to that frame.
#[derive(Clone, Debug, PartialEq)]
enum Event {
    /// `t FILETIME`: the date files are stamped with when the clock starts.
    Date(u64),
    /// `c CALL US`: at the frame's clock call CALL (from 0) the clock moves on by US.
    Clock(u32, u64),
    /// `k CODE 0|1`: a key goes up or down (DirectInput's code, hexadecimal).
    Key(u8, bool),
    /// `m DX DY DZ`: the mouse's motion and wheel.
    Motion([i32; 3]),
    /// `b MASK`: the mouse buttons held from now on (bit 0 the left one).
    Buttons(u8),
    /// `p X Y`: the menu cursor's place in the window (0 to 1).
    Pointer([f64; 2]),
    /// `a WORD`: the window became active again.
    Active(u32),
    /// `r N 0|1`: recording N ends or starts.
    Mark(u32, bool),
    /// `f US`: the frame ends and the clock moves on by US.
    Frame(u64),
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Event::Date(t) => write!(f, "t {t}"),
            Event::Clock(call, us) => write!(f, "c {call} {us}"),
            Event::Key(code, down) => write!(f, "k {code:02x} {}", u8::from(*down)),
            Event::Motion([x, y, z]) => write!(f, "m {x} {y} {z}"),
            Event::Buttons(mask) => write!(f, "b {mask}"),
            // `{:?}` gives the shortest text that reads back as the same number.
            Event::Pointer([x, y]) => write!(f, "p {x:?} {y:?}"),
            Event::Active(word) => write!(f, "a {word}"),
            Event::Mark(n, on) => write!(f, "r {n} {}", u8::from(*on)),
            Event::Frame(us) => write!(f, "f {us}"),
        }
    }
}

impl Event {
    fn parse(line: &str) -> Option<Event> {
        let mut words = line.split(' ');
        let kind = words.next()?;
        let mut word = || words.next();
        Some(match kind {
            "t" => Event::Date(word()?.parse().ok()?),
            "c" => Event::Clock(word()?.parse().ok()?, word()?.parse().ok()?),
            "k" => Event::Key(u8::from_str_radix(word()?, 16).ok()?, word()? == "1"),
            "m" => Event::Motion([
                word()?.parse().ok()?,
                word()?.parse().ok()?,
                word()?.parse().ok()?,
            ]),
            "b" => Event::Buttons(word()?.parse().ok()?),
            "p" => Event::Pointer([word()?.parse().ok()?, word()?.parse().ok()?]),
            "a" => Event::Active(word()?.parse().ok()?),
            "r" => Event::Mark(word()?.parse().ok()?, word()? == "1"),
            "f" => Event::Frame(word()?.parse().ok()?),
            _ => return None,
        })
    }
}

/// `input.tsv`'s events. A last line cut short (the run was ended by force) is left out; any
/// other line that can't be read refuses the file.
fn read_input(text: &str) -> Result<(VecDeque<Event>, Option<queries::Reads>), String> {
    let mut lines = text.split_inclusive('\n');
    let mut reads = match lines.next().map(str::trim_end) {
        Some(HEADER) => Some(queries::Reads::default()),
        Some(LEGACY) => None,
        _ => return Err(format!("expected {HEADER} or {LEGACY}")),
    };
    let mut frame = 0;
    let mut events = VecDeque::new();
    for (i, line) in lines.enumerate() {
        if !line.ends_with('\n') {
            break;
        }
        if line.starts_with("q ") {
            reads
                .as_mut()
                .and_then(|r| r.parse(line.trim_end(), frame))
                .ok_or_else(|| format!("invalid query in frame {frame} at line {}", i + 2))?;
            continue;
        }
        let event = Event::parse(line.trim_end());
        if matches!(event, Some(Event::Frame(_))) {
            frame += 1;
        }
        events.push_back(event.ok_or_else(|| format!("line {} can't be read", i + 2))?);
    }
    Ok((events, reads))
}

/// The mouse of one frame, as `Host::mouse` hands it to the game.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouse {
    pub motion: [i32; 3],
    pub buttons: [bool; 8],
    pub pointer: Option<[f64; 2]>,
    pub reactivated: Option<u32>,
}

fn mask(buttons: &[bool; 8]) -> u8 {
    (0..8).fold(0, |m, i| m | u8::from(buttons[i]) << i)
}

/// What to write: the input's changes and the clock's moves, as lines.
struct Recorder {
    keys: [bool; 256],
    buttons: u8,
    /// Lines of `input.tsv` not handed over yet.
    text: String,
    /// The recording that runs, and the frame it started in.
    running: Option<(u32, u64)>,
    recordings: u32,
}

impl Recorder {
    fn new(date: u64) -> Recorder {
        Recorder {
            keys: [false; 256],
            buttons: 0,
            text: format!("{HEADER}\n{}\n", Event::Date(date)),
            running: None,
            recordings: 0,
        }
    }

    fn add(&mut self, event: &Event) {
        let _ = writeln!(self.text, "{event}");
    }

    fn end_frame(&mut self, reads: Option<&mut queries::Reads>, us: u64) {
        if let Some(reads) = reads {
            reads.write(&mut self.text);
        }
        self.add(&Event::Frame(us));
    }

    fn keys(&mut self, now: &[bool; 256]) {
        for code in 0..=255u8 {
            let down = now[usize::from(code)];
            if down != self.keys[usize::from(code)] {
                self.add(&Event::Key(code, down));
            }
        }
        self.keys = *now;
    }

    fn mouse(&mut self, now: &Mouse) {
        if now.motion != [0; 3] {
            self.add(&Event::Motion(now.motion));
        }
        let held = mask(&now.buttons);
        if held != self.buttons {
            self.buttons = held;
            self.add(&Event::Buttons(held));
        }
        if let Some(at) = now.pointer {
            self.add(&Event::Pointer(at));
        }
        if let Some(word) = now.reactivated {
            self.add(&Event::Active(word));
        }
    }
}

/// Keys pressed after the recorded frames: the console's `save NAME`, in frames from the end.
fn save_keys(name: &str) -> Vec<(u64, u8, u64)> {
    const CONSOLE: u8 = 0x29;
    const ENTER: u8 = 0x1c;
    let mut keys = vec![(30, CONSOLE, 3)];
    let mut at = 80;
    for c in format!("save {name}").chars() {
        if let Some(code) = code_of(c) {
            keys.push((at, code, 3));
            at += 8;
        }
    }
    keys.push((at, ENTER, 3));
    keys
}

/// The DirectInput code of a letter, a digit or a space.
fn code_of(c: char) -> Option<u8> {
    let rows = [
        (0x02, "1234567890"),
        (0x10, "qwertyuiop"),
        (0x1e, "asdfghjkl"),
        (0x2c, "zxcvbnm"),
    ];
    if c == ' ' {
        return Some(0x39);
    }
    rows.iter()
        .find_map(|(first, row)| row.find(c).map(|i| first + i as u8))
}

/// Plays recorded events again.
struct Player {
    events: VecDeque<Event>,
    /// The recorded run's date ([`Event::Date`]).
    date: Option<u64>,
    keys: [bool; 256],
    mouse: Mouse,
    /// The frame the replay ends after (`NV_TEST_REPLAY_TO`), or the last recorded one.
    to: u64,
    /// The first frame past the recorded ones, once reached.
    ended: Option<u64>,
    /// Frames to run after that, and the keys pressed in them.
    after: u64,
    after_keys: Vec<(u64, u8, u64)>,
    /// The first frame whose clock calls were not the recorded ones.
    differs: Option<u64>,
}

impl Player {
    fn new(mut events: VecDeque<Event>, to: Option<u64>, save: Option<&str>) -> Player {
        // The clock's first moves lie right behind it: the game reads its clock before main's
        // first frame.
        let date = match events.front() {
            Some(&Event::Date(date)) => {
                events.pop_front();
                Some(date)
            }
            _ => None,
        };
        let frames = events
            .iter()
            .filter(|e| matches!(e, Event::Frame(_)))
            .count() as u64;
        let after_keys = save.map(save_keys).unwrap_or_default();
        Player {
            events,
            date,
            keys: [false; 256],
            mouse: Mouse::default(),
            to: to.unwrap_or(frames).min(frames),
            ended: None,
            after: after_keys.last().map_or(60, |k| k.0 + 300),
            after_keys,
            differs: None,
        }
    }

    /// How far the clock moves at clock call `call` of this frame.
    fn step(&mut self, call: u32) -> u64 {
        match self.events.front() {
            Some(&Event::Clock(at, us)) if at == call && self.ended.is_none() => {
                self.events.pop_front();
                us
            }
            _ => 0,
        }
    }

    /// The input main's frame `frame` starts with. The clock moves of a frame lie behind its
    /// input, so it is read up to the first other line.
    fn input(&mut self, frame: u64) -> ([bool; 256], Mouse) {
        self.mouse = Mouse {
            buttons: self.mouse.buttons,
            ..Mouse::default()
        };
        if self.ended.is_none() && frame >= self.to {
            self.ended = Some(frame);
        }
        if let Some(end) = self.ended {
            let mut keys = [false; 256];
            for &(at, code, hold) in &self.after_keys {
                if (end + at..end + at + hold).contains(&frame) {
                    keys[usize::from(code)] = true;
                }
            }
            return (keys, Mouse::default());
        }
        while let Some(event) = self.events.front() {
            match *event {
                Event::Key(code, down) => self.keys[usize::from(code)] = down,
                Event::Motion(motion) => self.mouse.motion = motion,
                Event::Buttons(held) => {
                    self.mouse.buttons = std::array::from_fn(|i| held & (1 << i) != 0);
                }
                Event::Pointer(at) => self.mouse.pointer = Some(at),
                Event::Active(word) => self.mouse.reactivated = Some(word),
                Event::Mark(..) | Event::Date(_) => {}
                Event::Clock(..) | Event::Frame(_) => break,
            }
            self.events.pop_front();
        }
        (self.keys, self.mouse)
    }

    /// The end of frame `frame`: how far the clock moves. Clock moves whose call never came are
    /// made up for here, and the frame is remembered as the first that differs.
    fn frame_end(&mut self, frame: u64) -> u64 {
        if self.ended.is_some() {
            return AFTER_US;
        }
        let mut left = 0;
        while let Some(event) = self.events.pop_front() {
            match event {
                Event::Frame(us) => return left + us,
                Event::Clock(_, us) => {
                    left += us;
                    self.differs.get_or_insert(frame);
                }
                // The next frame's input can't stand before this frame's end.
                _ => {}
            }
        }
        left + AFTER_US
    }

    fn done(&self, frame: u64) -> bool {
        self.ended.is_some_and(|end| frame >= end + self.after)
    }
}

enum Side {
    Record(Recorder),
    Replay(Player),
}

struct State {
    side: Side,
    reads: Option<queries::Reads>,
    /// When the clock started, and what it read then (us).
    origin: Instant,
    start_us: u64,
    date: u64,
    /// Main's frame that runs now and the clock calls in it so far.
    frame: u64,
    calls: u32,
    last_frame: Instant,
    track: String,
    times: String,
    out: Out,
    live: Arc<Mutex<live::Now>>,
}

/// The way to the writing thread.
struct Out(Sender<Job>);

enum Job {
    Text {
        input: String,
        track: String,
        times: String,
    },
    /// A recording ended: its number, its first frame and the frame after its last.
    Recording(u32, u64, u64),
    Flush(Sender<()>),
}

static SESSION: OnceLock<Mutex<State>> = OnceLock::new();
/// Presses of the recording key not taken yet.
static PRESSES: AtomicU32 = AtomicU32::new(0);
static STOP: AtomicBool = AtomicBool::new(false);

/// Whether this run is a test session.
pub fn on() -> bool {
    SESSION.get().is_some()
}

/// The folder `NV_TEST_SESSION` names, if any.
pub fn folder() -> Option<PathBuf> {
    std::env::var_os("NV_TEST_SESSION")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn state() -> Option<MutexGuard<'static, State>> {
    let session = SESSION.get()?;
    Some(session.lock().unwrap_or_else(PoisonError::into_inner))
}

/// The game's imports the session stands in front of: they read the clock or sleep.
const WRAPPED: [(&str, AbiFn); 4] = [
    ("GetTickCount", get_tick_count),
    ("timeGetTime", time_get_time),
    ("QueryPerformanceCounter", query_performance_counter),
    ("Sleep", sleep),
];

fn own(which: usize) -> AbiFn {
    static OWN: OnceLock<[AbiFn; 4]> = OnceLock::new();
    OWN.get_or_init(|| {
        let table = engine_core::units::platform::imports();
        WRAPPED.map(|(name, _)| {
            let found = table.iter().find(|(_, n, _)| *n == name);
            found.expect("the engine's own import").2
        })
    })[which]
}

fn get_tick_count(e: &mut Engine, words: &[u32]) -> Ret {
    clock_call(e);
    own(0)(e, words)
}
fn time_get_time(e: &mut Engine, words: &[u32]) -> Ret {
    clock_call(e);
    own(1)(e, words)
}
fn query_performance_counter(e: &mut Engine, words: &[u32]) -> Ret {
    clock_call(e);
    own(2)(e, words)
}
fn sleep(e: &mut Engine, words: &[u32]) -> Ret {
    clock_call(e);
    let answer = own(3)(e, words);
    wait_for_real_time(e);
    answer
}

/// The virtual clock since the session's start (us).
fn passed(s: &State, e: &Engine) -> u64 {
    e.clock_peek_us().saturating_sub(s.start_us)
}

/// The game reads its clock: in a session it is brought up to the real time first, in a replay
/// moved as it was then.
fn clock_call(e: &mut Engine) {
    let Some(mut guard) = state() else { return };
    let s = &mut *guard;
    let call = s.calls;
    s.calls += 1;
    let now = passed(s, e);
    let us = match &mut s.side {
        Side::Record(r) => {
            let real = s.origin.elapsed().as_micros() as u64;
            match real.checked_sub(now) {
                Some(us) if us >= STEP_US => {
                    r.add(&Event::Clock(call, us));
                    us
                }
                _ => 0,
            }
        }
        Side::Replay(p) => p.step(call),
    };
    e.advance_clock_us(us);
}

/// The clock ran ahead of the real time (the game slept or waited): the player's run really
/// waits for it, as a run on the real clock does. A replay doesn't.
fn wait_for_real_time(e: &Engine) {
    let ahead = {
        let Some(s) = state() else { return };
        match s.side {
            Side::Record(_) => passed(&s, e).saturating_sub(s.origin.elapsed().as_micros() as u64),
            Side::Replay(_) => 0,
        }
    };
    if ahead > 0 {
        std::thread::sleep(Duration::from_micros(ahead));
    }
}

/// Now as a `FILETIME`.
fn date_now() -> u64 {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    116_444_736_000_000_000 + since.as_nanos() as u64 / 100
}

/// The date the game's files get: the session's own, not the fixed one of the virtual clock, so
/// that a save made now is the newest in the game's list.
fn stamp_files(e: &mut Engine, date: u64) {
    engine_platform::state_mut(&mut e.kernel.platform)
        .disk
        .clock = Some(date);
}

/// Starts the session `NV_TEST_SESSION` asks for in place of the run's clock: false without one.
/// `exe` is the game's program, whose import table says where the wrapped calls are.
pub fn start(e: &mut Engine, exe: &Path) -> Result<bool, String> {
    let Some(dir) = folder() else {
        return Ok(false);
    };
    let fail = |what: &Path, why: String| format!("NV_TEST_SESSION: {}: {why}", what.display());
    std::fs::create_dir_all(&dir).map_err(|w| fail(&dir, w.to_string()))?;
    let var = |name| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
    let (side, date, reads) = match var("NV_TEST_REPLAY").map(PathBuf::from) {
        None => {
            let date = date_now();
            (
                Side::Record(Recorder::new(date)),
                date,
                Some(queries::Reads::default()),
            )
        }
        Some(file) => {
            let text = std::fs::read_to_string(&file).map_err(|w| fail(&file, w.to_string()))?;
            let (events, reads) = read_input(&text).map_err(|w| fail(&file, w))?;
            let to = var("NV_TEST_REPLAY_TO").and_then(|v| v.parse().ok());
            let player = Player::new(events, to, var("NV_TEST_REPLAY_SAVE").as_deref());
            let date = player.date.unwrap_or_else(date_now);
            (Side::Replay(player), date, reads)
        }
    };
    let bytes = std::fs::read(exe).map_err(|w| fail(exe, w.to_string()))?;
    let imports = engine_core::exe::imports(&bytes)?;
    for (name, f) in WRAPPED {
        for import in imports.iter().filter(|i| i.name == name) {
            e.register(import.slot, f);
        }
    }
    e.start_repeatable_clock();
    stamp_files(e, date);
    let recording = matches!(side, Side::Record(_));
    eprintln!(
        "test session: {} in {} (virtual clock moved by the {} time, stepped threads, no game pad)",
        if recording {
            "recording what is entered"
        } else {
            "replaying a recorded run"
        },
        dir.display(),
        if recording { "real" } else { "recorded" },
    );
    let live = Arc::new(Mutex::new(live::Now::new(recording)));
    let out = writer(&dir).map_err(|w| fail(&dir, w.to_string()))?;
    let now = Instant::now();
    if let Some(filter) = queries::hook(&reads) {
        engine_platform::d3d9real::set_query_filter(e, Some(filter));
    }
    let _ = SESSION.set(Mutex::new(State {
        side,
        reads,
        origin: now,
        start_us: e.clock_peek_us(),
        date,
        frame: 0,
        calls: 0,
        last_frame: now,
        track: "frame\tclock_us\tcalls\tclock_calls\tpresent\tscreen\tcell\tx\ty\tz\theading\n"
            .to_owned(),
        times: "frame\treal_ms\tscreen\tplace\n".to_owned(),
        out,
        live: live.clone(),
    }));
    let spawn = |name: &str, work: Box<dyn FnOnce() + Send>| {
        std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(work)
            .map_err(|w| fail(&dir, w.to_string()))
    };
    if recording {
        spawn("test session key", Box::new(watch_key))?;
    }
    let file = dir.join("live.txt");
    let shown = live.clone();
    spawn(
        "test session live",
        Box::new(move || live::show(&file, &shown)),
    )?;
    if let Some(wav) = std::env::var_os("NV_SOUND_RECORD").map(PathBuf::from) {
        spawn(
            "test session sound",
            Box::new(move || sound_watch::watch(&wav, &live)),
        )?;
    }
    engine_platform::on_end(end);
    Ok(true)
}

/// The recording key is looked at far more often than a slow frame comes, so that a short press
/// is never lost.
fn watch_key() {
    let mut was = false;
    while !STOP.load(Relaxed) {
        let down = engine_platform::d3d9real::held_keys()[usize::from(RECORD_KEY)];
        if down && !was {
            PRESSES.fetch_add(1, Relaxed);
        }
        was = down;
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The keys for the game's next frame, given those the real window holds.
pub fn keys(held: [bool; 256]) -> [bool; 256] {
    let Some(mut guard) = state() else {
        return held;
    };
    let s = &mut *guard;
    match &mut s.side {
        Side::Record(r) => {
            if PRESSES.swap(0, Relaxed) % 2 == 1 {
                toggle(r, s.frame, &s.out, &s.live, &mut s.track, &mut s.times);
            }
            let mut keys = held;
            keys[usize::from(RECORD_KEY)] = false;
            r.keys(&keys);
            keys
        }
        Side::Replay(p) => p.input(s.frame).0,
    }
}

/// The recording starts or stops with frame `frame`.
fn toggle(
    r: &mut Recorder,
    frame: u64,
    out: &Out,
    live: &Mutex<live::Now>,
    track: &mut String,
    times: &mut String,
) {
    let line = match r.running.take() {
        None => {
            r.recordings += 1;
            r.running = Some((r.recordings, frame));
            r.add(&Event::Mark(r.recordings, true));
            format!(
                "test session: recording {} starts at frame {frame}",
                r.recordings
            )
        }
        Some((n, from)) => {
            r.add(&Event::Mark(n, false));
            out.text(r, track, times);
            let _ = out.0.send(Job::Recording(n, from, frame));
            format!("test session: recording {n} ends at frame {frame}, from {from}")
        }
    };
    crate::hitch_log::print_line(line);
    let mut now = live.lock().unwrap_or_else(PoisonError::into_inner);
    now.recording = r.running.map(|(n, _)| (n, Instant::now()));
    now.recordings = r.recordings;
}

/// The mouse for the game's next frame, given what the real window's did.
pub fn mouse(now: Mouse) -> Mouse {
    let Some(mut s) = state() else { return now };
    match &mut s.side {
        Side::Record(r) => {
            r.mouse(&now);
            now
        }
        Side::Replay(p) => p.mouse,
    }
}

/// Main's frame `frame` ended: false without a session, and the caller moves the clock itself.
pub fn frame_end(e: &mut Engine, frames: u64) -> bool {
    let Some(mut guard) = state() else {
        return false;
    };
    let present = engine_platform::d3d9real::presents(e).map_or(0, |p| p.0);
    let s = &mut *guard;
    let now = passed(s, e);
    let us = match &mut s.side {
        Side::Record(r) => {
            let us = (s.origin.elapsed().as_micros() as u64).saturating_sub(now);
            r.end_frame(s.reads.as_mut(), us);
            us
        }
        Side::Replay(p) => {
            if let Some(reads) = &mut s.reads {
                // Waiting resumes next frame after a mismatch or the last recorded frame.
                if reads.over(s.frame, frames, p.to) {
                    engine_platform::d3d9real::set_query_filter(e, None);
                    s.reads = None;
                }
            }
            let before = p.differs;
            let us = p.frame_end(s.frame);
            if before.is_none() && p.differs.is_some() {
                crate::hitch_log::print_line(format!(
                    "test session: frame {} does not read the clock as it did when recorded: \
                     the replay may go another way from here",
                    s.frame
                ));
            }
            us
        }
    };
    e.advance_clock_us(us);
    stamp_files(e, s.date + passed(s, e) * 10);
    note(e, s, present);
    s.frame = frames;
    s.calls = 0;
    if frames % 64 == 0 {
        hand_over(s);
    }
    drop(guard);
    wait_for_real_time(e);
    true
}

/// `PlayerCharacter`, its place, its heading and its parent cell; a form's id.
const PLAYER: u32 = 0x011d_ea3c;
const POSITION: u32 = 0x30;
const HEADING: u32 = 0x2c;
const PARENT_CELL: u32 = 0x40;
const FORM_ID: u32 = 0x0c;
/// `TESDataHandler` and the number of plugins it loaded.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const PLUGINS: u32 = 0x218;

/// The player's cell, position and heading, from game memory only.
fn player(e: &Engine) -> (u32, [f32; 3], f32) {
    let player = e.mem.u32(PLAYER);
    if player == 0 {
        return (0, [0.0; 3], 0.0);
    }
    (
        e.mem.u32(player + PARENT_CELL),
        [0, 4, 8].map(|o| e.mem.f32(player + POSITION + o)),
        e.mem.f32(player + HEADING),
    )
}

/// Where an F12 report was taken, without game code.
pub fn place(e: &Engine) -> String {
    let (cell, at, heading) = player(e);
    let [x, y, z] = at;
    let name = crate::report_place::cell_place(e, cell, at);
    format!("place: {name}\nposition: {x} {y} {z}\nheading: {heading}\n")
}

/// The frame's lines in the track and the times. Only game memory is read: no game code runs, so
/// the run is the same with and without them.
fn note(e: &Engine, s: &mut State, present: u32) {
    let screen = crate::uncap::screen(e).name();
    let (cell, at, heading) = player(e);
    let id = if cell == 0 {
        0
    } else {
        e.mem.u32(cell + FORM_ID)
    };
    let (frame, clock, calls) = (s.frame, passed(s, e), e.kernel.threads.calls);
    let [x, y, z] = at;
    let _ = writeln!(
        s.track,
        "{frame}\t{clock}\t{calls}\t{}\t{present}\t{screen}\t{id:08x}\t{x:?}\t{y:?}\t{z:?}\t{heading:?}",
        s.calls
    );
    let place = crate::report_place::cell_place(e, cell, at);
    let now = Instant::now();
    let ms = now.duration_since(s.last_frame).as_secs_f64() * 1000.0;
    s.last_frame = now;
    let _ = writeln!(s.times, "{frame}\t{ms:.2}\t{screen}\t{place}");
    let handler = e.mem.u32(DATA_HANDLER);
    let mut live = s.live.lock().unwrap_or_else(PoisonError::into_inner);
    live.frame(now, ms);
    live.place = place;
    live.position = at;
    live.plugins = if handler == 0 {
        0
    } else {
        e.mem.u32(handler + PLUGINS)
    };
    if let Side::Replay(p) = &s.side {
        live.replay = Some((s.frame, p.to));
    }
}

/// The number of script extender plugins, for the display.
pub fn set_extender_plugins(count: usize) {
    if let Some(s) = state() {
        let mut live = s.live.lock().unwrap_or_else(PoisonError::into_inner);
        live.extender_plugins = Some(count);
    }
}

/// Whether a replay has run its last frame, said once: the caller then ends the run.
pub fn replay_ended() -> bool {
    let Some(mut guard) = state() else {
        return false;
    };
    let s = &mut *guard;
    let Side::Replay(p) = &s.side else {
        return false;
    };
    if !p.done(s.frame) {
        return false;
    }
    let same = match p.differs {
        None => "every recorded clock move was taken at its call".to_owned(),
        Some(frame) => format!("the clock was read otherwise from frame {frame} on"),
    };
    eprintln!("test session: the replay ran its {} frames; {same}", p.to);
    hand_over(s);
    true
}

fn hand_over(s: &mut State) {
    let mut none = Recorder::new(0);
    none.text.clear();
    let r = match &mut s.side {
        Side::Record(r) => r,
        Side::Replay(_) => &mut none,
    };
    s.out.text(r, &mut s.track, &mut s.times);
}

impl Out {
    fn text(&self, r: &mut Recorder, track: &mut String, times: &mut String) {
        let _ = self.0.send(Job::Text {
            input: std::mem::take(&mut r.text),
            track: std::mem::take(track),
            times: std::mem::take(times),
        });
    }
}

/// The run ends: an open recording is closed and every line is on the disk.
fn end() {
    STOP.store(true, Relaxed);
    let Some(session) = SESSION.get() else { return };
    // A stop inside a clock call holds the lock: then what was handed over has to do.
    let Ok(mut guard) = session.try_lock() else {
        return;
    };
    let s = &mut *guard;
    if let Side::Record(r) = &mut s.side {
        if r.running.is_some() {
            toggle(r, s.frame, &s.out, &s.live, &mut s.track, &mut s.times);
        }
    }
    hand_over(s);
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = s.out.0.send(Job::Flush(tx));
    let _ = rx.recv_timeout(Duration::from_secs(5));
}

/// The files and the thread that writes them.
fn writer(dir: &Path) -> std::io::Result<Out> {
    let (tx, rx) = std::sync::mpsc::channel();
    let open = |name: &str| std::fs::File::create_new(dir.join(name));
    let files = [open("input.tsv")?, open("track.tsv")?, open("times.tsv")?];
    let dir = dir.to_path_buf();
    std::thread::Builder::new()
        .name("test session files".to_owned())
        .spawn(move || write(&dir, files, &rx))?;
    Ok(Out(tx))
}

fn write(dir: &Path, mut files: [std::fs::File; 3], jobs: &Receiver<Job>) {
    for job in jobs {
        match job {
            Job::Text {
                input,
                track,
                times,
            } => {
                for (file, text) in files.iter_mut().zip([input, track, times]) {
                    if let Err(why) = file.write_all(text.as_bytes()) {
                        eprintln!("test session: a line could not be written: {why}");
                    }
                }
            }
            Job::Recording(n, from, to) => match keep(dir, n, from, to) {
                Ok(folder) => eprintln!("test session: recording {n} is in {}", folder.display()),
                Err(why) => eprintln!("test session: recording {n} could not be kept: {why}"),
            },
            Job::Flush(done) => {
                let _ = done.send(());
            }
        }
    }
}

/// Recording `n` in a folder of its own: the input from the session's start to its last frame (a
/// replay has to come to its first frame the same way) and which frames are its.
fn keep(dir: &Path, n: u32, from: u64, to: u64) -> std::io::Result<PathBuf> {
    let folder = dir.join("recordings").join(format!("{n:02}"));
    std::fs::create_dir_all(&folder)?;
    std::fs::copy(dir.join("input.tsv"), folder.join("input.tsv"))?;
    std::fs::write(
        folder.join("recording.txt"),
        format!("from: {from}\nto: {to}\n"),
    )?;
    Ok(folder)
}

#[cfg(test)]
mod tests;
