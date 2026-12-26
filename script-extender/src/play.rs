//! The program: `viewer/src/main.rs`'s start and frame loop, with the script extender put in at the
//! start and the game's threads one at a time.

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
    NV_SE_CALLS=FILE      counts once a second what the plugins' code does and what of it does not
                          work, and writes that to FILE
    The other variables are nv-viewer's; its fixes and its threads side by side are off here.
";

/// The mods' code uses the thread's stack for every call into the engine and back.
const STACK: usize = 1 << 30;

pub fn main() {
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

/// The player's choice as this mode can take it: nothing but how the picture is shown. No fix is
/// on (they replace game functions that mods change too, and were never tried together) and the
/// threads are stepped, whatever the settings say.
fn choice(players: &Choice) -> Choice {
    let mut choice = Choice::vanilla();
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
        "script extender mode (experimental): preset {}, threads {}, render thread {}, whatever the settings say",
        choice.preset.name(),
        choice.threads,
        if choice.render_thread { "on" } else { "off" },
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

    /// The fixes, the real threads and the render thread of a play run never reach this mode.
    #[test]
    fn a_play_run_s_settings_do_not_change_the_mode() {
        let mut players = Choice::vanilla();
        players.preset = host::fixes::Preset::Fixes;
        players.threads = "real".to_owned();
        players.render_thread = true;
        players.borderless = Some(true);
        let ours = choice(&players);
        assert_eq!(ours.threads, "stepped");
        assert!(ours.preset == host::fixes::Preset::Vanilla && !ours.render_thread);
        assert_eq!(ours.borderless, Some(true));
        assert!(host::fixes::FIXES.iter().all(|fix| !ours.is_on(fix)));
    }
}
