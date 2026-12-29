//! The bridge between the engine and the original 32-bit DLLs: xNVSE, its plugins and the C
//! runtime they need run as x86 code over the engine's game memory (`x86.rs`), translated to
//! 64-bit code when it is first reached (`jit.rs`); `win.rs` answers their Windows calls.
//!
//! `x86.rs`, `jit.rs` and `win.rs` come from the prototype that was measured (README.md). The
//! game's threads run side by side in them: `x86.rs` and `jit.rs` say what the threads share and
//! by which rules.

/// One of the crate's tables (`src/tables`) without its comment lines (`build.rs`).
macro_rules! table {
    ($name:literal) => {
        include_str!(concat!(env!("OUT_DIR"), "/", $name, ".txt"))
    };
}

mod counts;
mod jit;
pub mod listing;
#[cfg(test)]
mod lookups;
mod memory;
mod refuse;
#[cfg(test)]
mod tests;
mod waits;
mod win;
mod x86;

pub use counts::frame;
pub use x86::is_pe32;

use crate::checks::Found;
use engine_core::{Engine, Ret};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The 32-bit helper (`nt/nt.c`): the part of kernel32 and ntdll that is easiest as x86 code.
static HELPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/nt.dll"));

/// The exe's code as it lies in memory from [`x86::TEXT`]'s start: its headers and `.text`.
fn code(exe: &[u8]) -> Result<Vec<u8>, String> {
    let mut code = vec![0u8; (x86::TEXT.end - x86::TEXT.start) as usize];
    code[..0x1000].copy_from_slice(&exe[..0x1000]);
    let text = engine_core::exe::sections(exe)?
        .into_iter()
        .find(|s| s.name == ".text")
        .ok_or("FalloutNV.exe has no code section")?;
    let at = (text.va - x86::TEXT.start) as usize;
    let len = text.raw.len().min(code.len() - at);
    code[at..at + len].copy_from_slice(&text.raw[..len]);
    Ok(code)
}

/// Loads xNVSE into the engine, which loads its plugins itself: called where xNVSE's own loader
/// puts it, when the game's globals exist and its `main` has not run.
pub fn load(e: &mut Engine, found: &Found) -> Result<(), String> {
    let code = code(&found.exe)?;
    counts::start()?;
    refuse::start();
    let nvse = std::fs::read(&found.nvse).map_err(|w| format!("{}: {w}", found.nvse.display()))?;
    win::set_runtime(found.runtime.clone());
    // With real threads the engine's own waits are the system's.
    if e.real.is_none() {
        for (_, at, f) in waits::WAITS {
            e.register(at, f);
        }
    }
    let loaded = catch_unwind(AssertUnwindSafe(|| {
        x86::start(e, code, &found.exe, found.lister.clone());
        win::attach(e, "nt.dll", None, HELPER).map_err(|w| format!("the helper DLL: {w}"))?;
        win::attach(e, "nvse_1_4.dll", Some(&found.nvse), &nvse)
            .map_err(|w| format!("nvse_1_4.dll: {w}"))?;
        x86::take_patches(e);
        Ok(())
    }))
    .unwrap_or_else(|_| Err("it stopped while it was loaded (the reason is above)".to_owned()));
    loaded.map_err(|w: String| format!("the script extender could not be started: {w}"))?;
    x86::register(e, SHUTDOWN, end_of_game);
    host::test_session::set_extender_plugins(x86::plugins());
    eprintln!(
        "script extender: xNVSE and {} plugins are loaded; {} game functions are changed by them",
        x86::plugins(),
        x86::routed()
    );
    Ok(())
}

/// The game's `main` calls this first of all once the player has quit (`0086b67b`), and nothing
/// else does.
const SHUTDOWN: u32 = 0x006f_f620;
/// The start menu, its flags, and the function that writes changed settings (`007d6d70`).
const START_MENU: u32 = 0x011d_aac0;
const START_MENU_FLAGS: u32 = 0x1a8;
const SETTINGS_CHANGED: u32 = 2;
const WRITE_SETTINGS: u32 = 0x007d_6d70;
/// `ExitProcess`, an import of the game.
const EXIT_PROCESS: u32 = 0x00fd_f0ec;

/// Ends the game when it starts to take itself apart, as `bFastExit` of New Vegas Tick Fix does in
/// the same function: settings changed in the menu are written, then the process ends. Left out
/// is the clean-up, and with it main's own last write of `FalloutPrefs.ini`, which the original
/// always makes. The original waits there forever for its audio thread when
/// `bMultiThreadAudio=1`, and frees memory that plugins have put in place of its own.
fn end_of_game(e: &mut Engine, _: &[u32]) -> Ret {
    let menu = e.mem.u32(START_MENU);
    if menu != 0 && e.mem.u32(menu + START_MENU_FLAGS) & SETTINGS_CHANGED != 0 {
        e.call(WRITE_SETTINGS, &[]);
    }
    e.call(EXIT_PROCESS, &[0])
}
