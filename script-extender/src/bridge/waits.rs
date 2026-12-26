//! The main thread's waits without an end while the game's threads run one at a time
//! (`NV_THREADS=stepped`). With real threads they are the system's, and nothing here is used.
//!
//! The engine's thread host stops the game when it finds that no other thread can go on. It asks
//! the clock after its last look at the sleeping threads, and with the real clock one of them may
//! have become due in between: the game then stopped with "would block forever" although that
//! thread was about to run. The mods' threads sleep often and for a millisecond only: it was seen
//! in some starts. So the main thread waits here in parts and looks again; only a wait that gets
//! nowhere for [`LIMIT`] is left to the engine, which says what was waited for and stops.

use super::win::engine_functions;
use engine_core::prelude::*;
use engine_core::thread_host::on_main;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(60);
/// Milliseconds of one part.
const PART: u32 = 1000;
const INFINITE: u32 = u32::MAX;
const WAIT_TIMEOUT: u32 = 0x102;

/// The functions here by name, with their import places in the game.
pub const WAITS: [(&str, u32, AbiFn); 3] = [
    ("WaitForSingleObject", 0x00fd_f1c8, wait_for_one),
    ("WaitForMultipleObjects", 0x00fd_f108, wait_for_several),
    ("EnterCriticalSection", 0x00fd_f05c, enter_section),
];

/// The engine's functions as they are.
struct Own {
    wait_for_one: AbiFn,
    wait_for_several: AbiFn,
    enter: AbiFn,
    try_enter: AbiFn,
    sleep: AbiFn,
}
fn own() -> &'static Own {
    static OWN: OnceLock<Own> = OnceLock::new();
    OWN.get_or_init(|| {
        let all = engine_functions();
        Own {
            wait_for_one: all["WaitForSingleObject"],
            wait_for_several: all["WaitForMultipleObjects"],
            enter: all["EnterCriticalSection"],
            try_enter: all["TryEnterCriticalSection"],
            sleep: all["Sleep"],
        }
    })
}

fn wait_for_one(e: &mut Engine, words: &[u32]) -> Ret {
    in_parts(e, own().wait_for_one, &mut [words[0], words[1]])
}

fn wait_for_several(e: &mut Engine, words: &[u32]) -> Ret {
    let mut words = [words[0], words[1], words[2], words[3]];
    in_parts(e, own().wait_for_several, &mut words)
}

/// `wait` with these words, the last of which is the time.
fn in_parts(e: &mut Engine, wait: AbiFn, words: &mut [u32]) -> Ret {
    let time = words.len() - 1;
    if words[time] == INFINITE && on_main(e) {
        let start = Instant::now();
        words[time] = PART;
        while start.elapsed() < LIMIT {
            let answer = wait(e, words);
            if answer.eax != WAIT_TIMEOUT {
                return answer;
            }
        }
        words[time] = INFINITE;
    }
    wait(e, words)
}

fn enter_section(e: &mut Engine, words: &[u32]) -> Ret {
    if on_main(e) {
        let start = Instant::now();
        while start.elapsed() < LIMIT {
            if (own().try_enter)(e, words).eax != 0 {
                return Ret::default();
            }
            // Gives the other threads a turn.
            (own().sleep)(e, &[0]);
        }
    }
    (own().enter)(e, words)
}
