//! What a test session says about itself while it runs: `live.txt`, rewritten four times a
//! second by a thread of its own, one `name<TAB>value` a line. A display beside the game shows it.

use super::STOP;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The state now, kept by main's frames.
pub struct Now {
    /// Whether the run records (and doesn't replay).
    records: bool,
    /// The frames of the last second: when each ended and how long it took (ms).
    frames: VecDeque<(Instant, f64)>,
    pub place: String,
    pub position: [f32; 3],
    pub plugins: u32,
    pub extender_plugins: Option<usize>,
    /// The recording that runs and its start.
    pub recording: Option<(u32, Instant)>,
    pub recordings: u32,
    /// A replay's frame and its last one.
    pub replay: Option<(u64, u64)>,
    pub sound: &'static str,
}

impl Now {
    pub fn new(records: bool) -> Now {
        Now {
            records,
            frames: VecDeque::new(),
            place: "no place yet".to_owned(),
            position: [0.0; 3],
            plugins: 0,
            extender_plugins: None,
            recording: None,
            recordings: 0,
            replay: None,
            sound: "not started",
        }
    }

    /// A frame ended at `now` after `ms`.
    pub fn frame(&mut self, now: Instant, ms: f64) {
        self.frames.push_back((now, ms));
        let old = |f: &(Instant, f64)| now.duration_since(f.0) >= Duration::from_secs(1);
        while self.frames.front().is_some_and(old) {
            self.frames.pop_front();
        }
    }

    fn text(&self, now: Instant, memory_mb: Option<u64>) -> String {
        let second: Vec<f64> = self
            .frames
            .iter()
            .filter(|f| now.duration_since(f.0) < Duration::from_secs(1))
            .map(|f| f.1)
            .collect();
        let slowest = second.iter().copied().fold(0.0, f64::max);
        let last = second.last().copied().unwrap_or(0.0);
        let [x, y, z] = self.position;
        let mut t = String::new();
        let _ = writeln!(t, "fps\t{}", second.len());
        let _ = writeln!(
            t,
            "frame\t{last:.1} ms, slowest of the last second {slowest:.1} ms"
        );
        let _ = writeln!(t, "place\t{}", self.place);
        let _ = writeln!(t, "position\t{x:.0} {y:.0} {z:.0}");
        if let Some(mb) = memory_mb {
            let _ = writeln!(t, "memory\t{mb} MB");
        }
        let extender = self
            .extender_plugins
            .map_or(String::new(), |n| format!(", {n} of the script extender"));
        let _ = writeln!(t, "plugins\t{}{extender}", self.plugins);
        let _ = writeln!(t, "sound\t{}", self.sound);
        let _ = writeln!(t, "recording\t{}", self.recording_text(now));
        t
    }

    fn recording_text(&self, now: Instant) -> String {
        if let Some((frame, last)) = self.replay {
            return format!("REPLAY, frame {frame} of {last}");
        }
        if !self.records {
            return "REPLAY".to_owned();
        }
        match self.recording {
            Some((n, since)) => {
                let s = now.duration_since(since).as_secs();
                format!("RECORDING {n}, {}:{:02} (F10 stops)", s / 60, s % 60)
            }
            None => format!("off, {} made (F10 starts)", self.recordings),
        }
    }
}

/// The memory the program holds (MB), where the system says it.
fn memory_mb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?;
    Some(line.trim().split(' ').next()?.parse::<u64>().ok()? / 1024)
}

/// Writes the file until the run ends.
pub fn show(file: &Path, now: &Mutex<Now>) {
    let part = file.with_extension("part");
    while !STOP.load(Relaxed) {
        let memory = memory_mb();
        let text = now
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .text(Instant::now(), memory);
        // Moved into place whole: a reader never sees half of it.
        if std::fs::write(&part, text).is_ok() {
            let _ = std::fs::rename(&part, file);
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let _ = std::fs::remove_file(file);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_and_the_slowest_frame_are_the_last_seconds() {
        let t0 = Instant::now();
        let mut now = Now::new(true);
        now.frame(t0, 900.0);
        for i in 0..10 {
            now.frame(t0 + Duration::from_millis(1100 + i * 20), 20.0 + i as f64);
        }
        now.plugins = 31;
        now.extender_plugins = Some(12);
        let text = now.text(t0 + Duration::from_millis(1300), Some(2048));
        assert!(text.starts_with("fps\t10\nframe\t29.0 ms, slowest of the last second 29.0 ms\n"));
        assert!(text.contains("memory\t2048 MB\nplugins\t31, 12 of the script extender\n"));
        assert!(text.contains("recording\toff, 0 made (F10 starts)\n"));
        // A game that stands still for a second has no frames left to count.
        let later = now.text(t0 + Duration::from_secs(4), None);
        assert!(later.starts_with("fps\t0\n"));
    }

    #[test]
    fn the_recording_and_the_replay_are_shown() {
        let t0 = Instant::now();
        let mut now = Now::new(true);
        now.recording = Some((2, t0));
        let text = now.recording_text(t0 + Duration::from_secs(75));
        assert_eq!(text, "RECORDING 2, 1:15 (F10 stops)");
        let mut now = Now::new(false);
        now.replay = Some((7, 90));
        assert_eq!(now.recording_text(t0), "REPLAY, frame 7 of 90");
    }
}
