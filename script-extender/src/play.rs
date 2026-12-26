//! The program: `viewer/src/main.rs`'s start and frame loop, with the script extender put in at the
//! start.

use crate::bridge;
use crate::checks::Found;
use host::fixes::Choice;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const USAGE: &str = "\
nv-viewer-se - run Fallout: New Vegas through the engine port with xNVSE and its plugins
(experimental: GOG's FalloutNV.exe 1.4.0.525 on Linux x86-64 only)

USAGE:
    nv-viewer-se <GAME FOLDER> [--check]

    GAME FOLDER  the installation folder with FalloutNV.exe and nvse_1_4.dll, or its Data folder;
                 the plugins are those in Data/NVSE/Plugins
    --check      only check that everything needed is there, print it and end: status 0 when the
                 game can start

ENVIRONMENT:
    MOJAVE_CI_SE_RUNTIME  the folder with Wine's 32-bit Windows files (ucrtbase.dll and others),
                          when they are not where Wine's packages put them
    The other variables are nv-viewer's. Its fixes are off here, whatever they say, but for the six
    that threads side by side need.
    NV_THREADS=stepped runs the game's threads one at a time, not side by side: slower, and the way
    to try after a freeze.
    NV_SE_CALLS=FILE counts once a second what the plugins' code does and
    what of it does not work, and writes that to FILE.
";

/// The mods' code uses the thread's stack for every call into the engine and back.
const STACK: usize = 1 << 30;

pub fn main() {
    // The engine's own way to walk the scene on several cores at once calls game functions on
    // threads the game does not have, and mods change such functions. Before any other thread is.
    if blank(std::env::var("NV_PAR_RENDER").ok()) {
        std::env::set_var("NV_PAR_RENDER", "off");
    }
    let ended = std::thread::Builder::new()
        .name("nv-viewer-se".to_owned())
        .stack_size(STACK)
        .spawn(run)
        .map(std::thread::JoinHandle::join);
    match ended {
        Ok(Ok(())) => {}
        Ok(Err(_)) => host::end_process(3),
        Err(e) => {
            eprintln!("error: no thread for the game: {e}");
            host::end_process(1);
        }
    }
}

/// Whether a variable names nothing.
fn blank(value: Option<String>) -> bool {
    value.is_none_or(|v| v.trim().is_empty())
}

/// The game's folder and whether only to check; `None` for the usage text.
fn parse(raw: &[OsString]) -> Option<(PathBuf, bool)> {
    let is = |arg: &OsString, name: &str| arg.to_str() == Some(name);
    if raw.iter().any(|arg| is(arg, "-h") || is(arg, "--help")) {
        return None;
    }
    let folder = raw
        .iter()
        .find(|arg| !arg.to_string_lossy().starts_with('-'))?;
    Some((
        PathBuf::from(folder),
        raw.iter().any(|arg| is(arg, "--check")),
    ))
}

/// Whether this switch is one the project lead counts as MCI's own to repair: by reading, MCI's
/// threads, timing or memory make its fault show more easily than in the original, whose code has
/// most of these faults too. No run has compared the two. With threads side by side these are on.
/// A plugin that changes such a function has its own way: it is loaded after them, and what it
/// changed runs in their place.
fn for_real_threads(switch: &str) -> bool {
    use host::fixes::{PART_LOCK_BEFORE_FACE_GEN, SCRIPTS_AFTER_AI_TASKS};
    let rows = [
        SCRIPTS_AFTER_AI_TASKS.env,
        PART_LOCK_BEFORE_FACE_GEN.env,
        host::half_loaded_move::FIX.env,
    ];
    rows.contains(&switch) || host::crash_fixes::PARTS.iter().any(|p| p.env == switch)
}

/// The threads are the player's choice, as in `nv-viewer`: side by side, or one at a time. No fix
/// is on but those of [`for_real_threads`], whatever the settings say.
fn choice(players: &Choice) -> Choice {
    let real = players.threads == "real";
    let mut choice = Choice::from_parts(None, |name| match name {
        "NV_PRESET" => Some("vanilla".to_owned()),
        _ => (real && for_real_threads(name)).then(|| "1".to_owned()),
    })
    .expect("words of its own");
    choice.threads = if real { "real" } else { "stepped" }.to_owned();
    choice.render_thread = real && players.render_thread;
    choice.renderer = players.renderer;
    choice.borderless = players.borderless;
    choice.show_frame_rate = players.show_frame_rate;
    choice
}

fn stop(message: &str, status: i32) -> ! {
    eprintln!("error: {message}");
    host::end_process(status)
}

fn run() {
    let raw: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some((folder, check)) = parse(&raw) else {
        print!("{USAGE}");
        host::end_process(if raw.is_empty() { 2 } else { 0 });
    };
    let Some(data) = game_folders::data_folder(&folder) else {
        stop(
            &format!(
                "neither {} nor a Data folder inside it contains FalloutNV.esm",
                folder.display()
            ),
            1,
        );
    };
    let installation = match host::check_installation(&data) {
        Ok(lines) => lines,
        Err(e) => stop(&e, host::error_status(&e)),
    };
    let found = Found::look(&data).unwrap_or_else(|e| stop(&e, 1));
    if check {
        for line in installation.iter().chain(&found.describe()) {
            println!("{line}");
        }
        return;
    }
    play(&data, found);
}

/// Starts the game and runs main's frames until the process ends.
fn play(data: &Path, found: Found) {
    let choice = match Choice::read_with(false) {
        Ok(players) => choice(&players),
        Err(e) => stop(&e, 1),
    };
    eprintln!(
        "script extender mode (experimental): threads {} (your settings), render thread {}; MCI's fixes off, whatever the settings say{}",
        choice.threads,
        if choice.render_thread { "on" } else { "off" },
        if choice.threads == "real" {
            ", but for six that are on with threads side by side"
        } else {
            ""
        },
    );
    static FOUND: OnceLock<Found> = OnceLock::new();
    let _ = FOUND.set(found);
    host::set_after_static_init(|engine| match FOUND.get() {
        Some(found) => bridge::load(engine, found),
        None => Err("the script extender was not looked for".to_owned()),
    });
    let mut game = match host::Host::start_with(data, &choice) {
        Ok(host) => host,
        Err(e) => stop(&e, host::error_status(&e)),
    };
    println!("{}", game.describe());
    // From here on as nv-viewer: the run ends where the game's `main` ends.
    game.at_main_end = Some(Box::new(
        |_: &host::Host, end: host::player_move::MainEnd| {
            host::run_exit_hooks();
            host::end_process(end.status());
        },
    ));
    game.end_if_main_ended();
    let mut last: Option<Instant> = None;
    let mut frame_log = host::frame_log::FrameLog::from_env();
    let mut hitch_log = host::hitch_log::HitchLog::from_env();
    loop {
        bridge::frame();
        game.set_keys_down(&[]);
        game.mouse([0; 3], [false; 8]);
        if !game.main_frame() {
            break;
        }
        // `NV_REPEATABLE=FRAMES` (a test mode): the run ends after FRAMES of main's frames.
        if game.repeatable_end() {
            host::end_process(0);
        }
        let stages = host::hitch_log::take_stages();
        if let Some(log) = &mut hitch_log {
            log.record(&mut game.engine, stages.as_ref().map(|s| &s[..]));
        }
        if let Some(log) = &mut frame_log {
            log.record(&mut game.engine, stages.as_ref().map(|s| &s[..]));
        }
        host::report_place::note(&mut game.engine);
        if last.map_or(true, |at| at.elapsed() >= Duration::from_secs(5)) {
            last = Some(Instant::now());
            host::hitch_log::print_line(game.movement.summary());
        }
    }
    stop(
        &format!(
            "the game's main is not running ({})",
            game.movement.summary()
        ),
        1,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(a: &[&str]) -> Vec<OsString> {
        a.iter().map(OsString::from).collect()
    }

    #[test]
    fn the_command_line_is_the_viewers() {
        let folder = PathBuf::from("/games/New Vegas");
        assert_eq!(
            parse(&strings(&["/games/New Vegas"])),
            Some((folder.clone(), false))
        );
        assert_eq!(
            parse(&strings(&["/games/New Vegas", "--check"])),
            Some((folder, true))
        );
        assert_eq!(parse(&strings(&["--help"])), None);
        assert_eq!(parse(&[]), None);
    }

    #[test]
    fn a_blank_value_does_not_turn_the_parallel_walk_on() {
        assert!(blank(None) && blank(Some(String::new())) && blank(Some(" ".to_owned())));
        assert!(!blank(Some("off".to_owned())));
    }

    #[test]
    fn a_play_run_s_settings_choose_the_threads_and_no_fix() {
        let on = |c: &Choice| -> Vec<&str> {
            let rows = host::fixes::FIXES
                .iter()
                .filter(|f| c.is_on(f))
                .map(|f| f.env);
            let parts = host::crash_fixes::PARTS.iter().filter(|p| c.is_part_on(p));
            rows.chain(parts.map(|p| p.env)).collect()
        };
        let mut players = Choice::from_parts(None, |_| None).unwrap();
        players.borderless = Some(true);
        assert!(players.is_on(&host::cell_offsets::FIX));
        let real = choice(&players);
        assert!(real.threads == "real" && real.render_thread);
        assert_eq!(real.borderless, Some(true));
        assert_eq!(
            on(&real),
            [
                "NV_HALF_LOADED_MOVE",
                "NV_PART_LOCK_FACE_GEN",
                "NV_SCRIPTS_AFTER_AI_TASKS",
                "NV_CRASH_FIX_TEXTURE_ENTRIES",
                "NV_CRASH_FIX_TEXTURE_LOOKUPS",
                "NV_CRASH_FIX_NAVMESH_FALLBACK",
            ]
        );
        players.render_thread = false;
        assert!(!choice(&players).render_thread);
        players.threads = "stepped".to_owned();
        players.render_thread = true;
        let stepped = choice(&players);
        assert!(stepped.threads == "stepped" && !stepped.render_thread);
        assert!(stepped.preset == host::fixes::Preset::Vanilla && on(&stepped).is_empty());
    }
}
