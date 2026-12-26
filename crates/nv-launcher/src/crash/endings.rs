//! Classify a run from its shell status and log tail and describe the ending.

/// The game's stop line (host `player_move.rs`): `Game's main stopped in frame N: <why>`, where
/// `<why>` often ends with the exe's call path, `(in 00a1b2c3 < 00400000)`.
pub const STOP: &str = "Game's main stopped in frame";

/// The lines of a clean end: main returned, or the game ended its own process.
const CLEAN_ENDS: [&str; 2] = ["Game's main returned", "The game ended its process"];

/// How near the log's end a panic must be to be the run's end: its line, its message, the
/// backtrace note, the host's own last lines.
const PANIC_LINES: usize = 12;

/// play.sh's status for the expected stop on a processor MCI is not built for: no crash.
const NOT_PROVIDED_STATUS: i32 = 69;

/// Whose rules read the run's status.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shell {
    /// Windows: the game's own exit code.
    #[cfg_attr(not(windows), allow(dead_code))]
    Windows,
    /// Linux and macOS: play.sh's status, which is the program's (`sh`'s 128 + N for a signal).
    Unix,
}

/// How a run ended badly.
#[derive(Clone, Debug, PartialEq)]
pub enum Ending {
    /// The game's code stopped: the log's stop line.
    Stop(String),
    /// MCI's own code panicked: the panic's line and, after it, its message.
    Panic(String),
    /// The system ended the program with this signal (Linux, macOS).
    Signal(i32),
    /// Any other status that is not a clean end.
    Exit(i32),
}

/// How the run ended, from the log's last part `tail` and the status: none for a good end.
pub fn ending(tail: &str, status: Option<i32>, shell: Shell) -> Option<Ending> {
    if status == Some(0) || (shell == Shell::Unix && status == Some(NOT_PROVIDED_STATUS)) {
        return None;
    }
    let lines: Vec<&str> = tail
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty())
        .collect();
    // The run's own end first: a clean end is one, whatever was said before it.
    if lines
        .last()
        .is_some_and(|l| CLEAN_ENDS.iter().any(|c| l.trim_start().starts_with(c)))
    {
        return None;
    }
    // Main's stop ends the game's code for good: its line is the run's last word.
    if let Some(line) = lines.iter().rev().find(|l| l.contains(STOP)) {
        return Some(Ending::Stop(line.trim().to_string()));
    }
    // A panic only as the run's end (its last lines): one caught and printed earlier (a save
    // copy's, say) is not why a later end happened.
    // A backtrace after it (RUST_BACKTRACE set) is not counted.
    let lines: Vec<&str> = lines.into_iter().filter(|l| !is_backtrace(l)).collect();
    let last = lines.len().saturating_sub(PANIC_LINES);
    if let Some(at) = lines[last..]
        .iter()
        .rposition(|l| l.contains(" panicked at "))
    {
        let at = last + at;
        let mut line = lines[at].trim().to_string();
        if let Some(message) = lines.get(at + 1) {
            line.push(' ');
            line.push_str(message.trim());
        }
        return Some(Ending::Panic(line));
    }
    match (shell, status) {
        (Shell::Unix, Some(s)) if (129..=192).contains(&s) => Some(Ending::Signal(s - 128)),
        (_, Some(s)) => Some(Ending::Exit(s)),
        (_, None) => None,
    }
}

/// Whether `line` is a Rust backtrace's: its heading, a numbered frame, a frame's `at` place, or
/// the `note:` about backtraces.
fn is_backtrace(line: &str) -> bool {
    let t = line.trim_start();
    let numbered = t
        .split_once(':')
        .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    t.starts_with("stack backtrace:") || t.starts_with("at ") || t.starts_with("note: ") || numbered
}

/// An exit code as people look it up: Windows' crash codes in hex (`0xc0000005`).
pub fn code_text(code: i32) -> String {
    if code as u32 >= 0xc000_0000 {
        format!("{:#010x}", code as u32)
    } else {
        code.to_string()
    }
}

/// The plain name of a few crash codes and signals everyone meets.
fn known_name(ending: &Ending) -> Option<&'static str> {
    match ending {
        Ending::Exit(c) => match *c as u32 {
            0xc000_0005 => Some("an access violation"),
            0xc000_00fd => Some("a stack overflow"),
            0xc000_0409 => Some("a fast fail"),
            _ => None,
        },
        Ending::Signal(n) => match n {
            4 => Some("SIGILL"),
            6 => Some("SIGABRT"),
            7 => Some("SIGBUS"),
            8 => Some("SIGFPE"),
            9 => Some("SIGKILL"),
            11 => Some("SIGSEGV"),
            15 => Some("SIGTERM"),
            _ => None,
        },
        _ => None,
    }
}

impl Ending {
    /// What happened, in plain words.
    pub fn plain(&self, status: Option<i32>) -> String {
        let status = status.map_or("unknown".to_string(), code_text);
        match self {
            Ending::Stop(_) => format!("The game's code stopped (status {status})"),
            Ending::Panic(_) => {
                format!("MCI stopped on an error in its own code (status {status})")
            }
            Ending::Signal(n) => match known_name(self) {
                Some(name) => format!("The system ended the game (signal {n}, {name})"),
                None => format!("The system ended the game (signal {n})"),
            },
            Ending::Exit(c) => match known_name(self) {
                Some(name) => format!("The game ended with status {} ({name})", code_text(*c)),
                None => format!("The game ended with status {}", code_text(*c)),
            },
        }
    }

    /// The line that says where it stopped, if the log has one.
    pub fn line(&self) -> Option<&str> {
        match self {
            Ending::Stop(l) | Ending::Panic(l) => Some(l),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ending, Ending, Shell, PANIC_LINES};

    #[test]
    fn a_stop_line_a_panic_a_signal_and_a_code_are_crashes_a_clean_end_is_not() {
        let stop =
            "x\nGame's main stopped in frame 12: open function 00123456 (in 00a1b2c3 < 00400000)\n";
        assert_eq!(
            ending(stop, Some(3), Shell::Windows),
            Some(Ending::Stop(
                "Game's main stopped in frame 12: open function 00123456 (in 00a1b2c3 < 00400000)"
                    .into()
            ))
        );
        let panic = "a\nthread 'main' panicked at mojave-ci/crates/host/src/lib.rs:12:5:\nno table\nnote: run with RUST_BACKTRACE=1\n";
        assert_eq!(
            ending(panic, Some(101), Shell::Unix),
            Some(Ending::Panic(
                "thread 'main' panicked at mojave-ci/crates/host/src/lib.rs:12:5: no table".into()
            ))
        );
        assert_eq!(
            ending("x\n", Some(139), Shell::Unix),
            Some(Ending::Signal(11))
        );
        // The same number from Windows is a code, not a signal.
        assert_eq!(
            ending("x\n", Some(139), Shell::Windows),
            Some(Ending::Exit(139))
        );
        assert_eq!(
            ending("x\n", Some(0xc000_0005_u32 as i32), Shell::Windows),
            Some(Ending::Exit(0xc000_0005_u32 as i32))
        );
        // Good ends: status 0, play.sh's expected stop, the game's own end with a code.
        assert_eq!(ending(stop, Some(0), Shell::Windows), None);
        assert_eq!(ending("x\n", Some(69), Shell::Unix), None);
        assert_eq!(
            ending("x\n", Some(69), Shell::Windows),
            Some(Ending::Exit(69))
        );
        assert_eq!(
            ending(
                "The game ended its process in frame 9: ExitProcess(1)\r\n",
                Some(1),
                Shell::Windows
            ),
            None
        );
        assert_eq!(
            ending("Game's main returned 2 in frame 9\n", Some(2), Shell::Unix),
            None
        );
        assert_eq!(ending("x\n", None, Shell::Unix), None);
        // A panic caught and printed long before the end is not the end: the run's own end is.
        let mut caught = String::from(
            "thread 'saves' panicked at mojave-ci/crates/host/src/save_out.rs:871:9:\nfull disk\n",
        );
        for n in 0..PANIC_LINES {
            caught.push_str(&format!("line {n}\n"));
        }
        assert_eq!(
            ending(&caught, Some(0xc000_0005_u32 as i32), Shell::Windows),
            Some(Ending::Exit(0xc000_0005_u32 as i32))
        );
        caught.push_str("Game's main returned 2 in frame 9\n");
        assert_eq!(ending(&caught, Some(2), Shell::Windows), None);
        // A clean end after a panic near the end is a clean end; a panic at the end is a panic.
        assert_eq!(
            ending(
                "thread 'x' panicked at x.rs:1:2:\nboom\nGame's main returned 0 in frame 3\n",
                Some(2),
                Shell::Unix
            ),
            None
        );
        assert!(matches!(
            ending(
                "a\nthread 'main' panicked at x.rs:1:2:\nboom\n",
                Some(101),
                Shell::Windows
            ),
            Some(Ending::Panic(_))
        ));
    }

    #[test]
    fn endings_are_said_plainly() {
        assert_eq!(
            Ending::Signal(11).plain(Some(139)),
            "The system ended the game (signal 11, SIGSEGV)"
        );
        assert_eq!(
            Ending::Exit(0xc000_0005_u32 as i32).plain(None),
            "The game ended with status 0xc0000005 (an access violation)"
        );
        assert_eq!(
            Ending::Stop(String::new()).plain(Some(3)),
            "The game's code stopped (status 3)"
        );
    }

    /// A panic followed by its backtrace (RUST_BACKTRACE set) is still the run's end.
    #[test]
    fn a_panic_with_its_backtrace_is_the_end() {
        let mut log = String::from(
            "x\nthread 'main' panicked at mojave-ci/crates/host/src/lib.rs:12:5:\nno table\nstack backtrace:\n",
        );
        for n in 0..40 {
            log.push_str(&format!(
                "  {n}: std::panicking::frame_{n}\n             at /rustc/abc/library/std/src/panicking.rs:{n}:5\n"
            ));
        }
        log.push_str("note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.\n");
        assert_eq!(
            ending(&log, Some(101), Shell::Windows),
            Some(Ending::Panic(
                "thread 'main' panicked at mojave-ci/crates/host/src/lib.rs:12:5: no table".into()
            ))
        );
    }

    #[test]
    fn unix_signals_and_panics_have_inclusive_boundaries() {
        for (status, expected) in [
            (128, Ending::Exit(128)),
            (129, Ending::Signal(1)),
            (192, Ending::Signal(64)),
            (193, Ending::Exit(193)),
        ] {
            assert_eq!(ending("", Some(status), Shell::Unix), Some(expected));
        }
        for frames in ["", "  0: first\n  1: second\n"] {
            let mut tail = format!("thread panicked at x\n{frames}{}", "ordinary\n".repeat(11));
            assert_eq!(
                ending(&tail, Some(101), Shell::Unix),
                Some(Ending::Panic("thread panicked at x ordinary".into()))
            );
            tail.push_str("ordinary\n");
            assert_eq!(
                ending(&tail, Some(101), Shell::Unix),
                Some(Ending::Exit(101))
            );
        }
    }
}
