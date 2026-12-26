//! Where things are, for the start screen: MCI's own folder (the launcher's own file goes there),
//! the game remembered or found (only for the look and the status line: Play checks it), the play
//! profile's `Fallout.ini` (the renderer it chooses), whether there are mods to play with, and
//! whether MCI may write in its own folder at all. Windows: the package's `userdata`, Play's own
//! checks (`play::place`); Linux and macOS: MCI's own folder and the game as play.sh finds them
//! (`game_folders`, the finder `nv-viewer --find` answers play.sh with).

use std::path::{Path, PathBuf};

pub struct Place {
    /// MCI's own folder: Windows `userdata` in the package, Linux `~/.local/share/mojave-ci`, macOS
    /// `~/Library/Application Support/mojave-ci`.
    pub own: PathBuf,
    /// The game's folder: the one remembered, else the first a store names (no check run).
    pub game: Option<PathBuf>,
    /// The play profile's `Fallout.ini`.
    pub fallout_ini: PathBuf,
    /// Windows: the card the last start's adapter table names (the real Direct3D 9's card).
    pub adapter_card: Option<String>,
    /// Mods are installed, or put in the mods folder by hand.
    pub mods: bool,
    /// Saves to import were found (Windows: `Documents\My Games\FalloutNV\Saves`; Linux: a
    /// Proton or Wine prefix's), so the start screen offers Import saves.
    pub saves: bool,
    /// Why MCI must not write in its own folder, in the player's words, and Play.exe's stop
    /// code for it (`None`: it may).
    pub refused: Option<(String, i32)>,
}

/// The intro was shown at this start and is still to be noted: on Windows only once Play has
/// passed its own first-write checks with the game's folder (nothing is written into the package
/// before), elsewhere at once into MCI's own folder when that may be written.
static INTRO_TO_NOTE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The intro was shown (or skipped): noted at once ([`note_intro_shown`]) where `now` (Linux and
/// macOS, the own folder not refused), else kept until Play's checks pass
/// ([`note_intro_if_shown`]).
pub fn intro_seen(own: &Path, now: bool) -> std::io::Result<()> {
    if now {
        note_intro_shown(own)
    } else {
        INTRO_TO_NOTE.store(true, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }
}

/// The intro is over at the start screen (the window's `end_intro`): nothing where MCI may not
/// write in its own folder (`refused`); else noted at once on Linux and macOS, and on Windows kept
/// for Play's first write (the package gets nothing before Play's own checks).
pub fn intro_ended(own: &Path, refused: bool) -> std::io::Result<()> {
    if refused {
        return Ok(());
    }
    intro_seen(own, cfg!(not(windows)))
}

/// Play's first write has passed its checks: the intro seen at this start is noted now.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn note_intro_if_shown(own: &Path) -> std::io::Result<()> {
    if INTRO_TO_NOTE.swap(false, std::sync::atomic::Ordering::Relaxed) {
        note_intro_shown(own)?;
    }
    Ok(())
}

/// The launcher's own file's keys chosen where nothing may be written yet (Windows, before Play's
/// first write: the package gets nothing before Play's own checks, as the intro's note waits),
/// written by [`write_held_keys`] then, each for MCI's own folder it was chosen for. A first
/// answer held and never written (the launcher closed without playing) is simply asked again at
/// the next start.
type HeldKeys = Vec<(std::path::PathBuf, &'static str, String)>;
static HELD_KEYS: std::sync::Mutex<HeldKeys> = std::sync::Mutex::new(Vec::new());

/// `key` set to `value` in the launcher's own file in `own`: at once where `now` (and a value
/// held for it before is dropped), else held for Play's first write ([`write_held_keys`]).
pub fn set_key_when_allowed(
    own: &Path,
    now: bool,
    key: &'static str,
    value: &str,
) -> std::io::Result<()> {
    let mut held = HELD_KEYS
        .lock()
        .map_err(|_| std::io::Error::other("held keys poisoned"))?;
    held.retain(|(dir, k, _)| !(dir == own && *k == key));
    if now {
        return set_launcher_key(own, key, value);
    }
    held.push((own.to_path_buf(), key, value.to_string()));
    Ok(())
}

/// Play's first write has passed its checks: the keys held until now for `own` are written.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn write_held_keys(own: &Path) -> std::io::Result<()> {
    let mine: HeldKeys = match HELD_KEYS.lock() {
        Ok(mut h) => {
            let (mine, rest) = std::mem::take(&mut *h)
                .into_iter()
                .partition(|(dir, _, _)| dir == own);
            *h = rest;
            mine
        }
        Err(_) => Vec::new(),
    };
    for (_, key, value) in mine {
        set_launcher_key(own, key, &value)?;
    }
    Ok(())
}

/// Whether the mods folder `dir` holds anything but its READ ME.
pub fn has_mods(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            !e.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with("read me")
        })
    })
}

/// Whether the folder `dir` holds a save (a `.fos` file, any case), as the import counts them.
pub fn has_saves(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            let p = e.path();
            p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("fos"))
        })
    })
}

/// The launcher's own file in MCI's own folder: what it remembers between starts.
pub fn launcher_ini(own: &Path) -> PathBuf {
    own.join("launcher.ini")
}

/// Whether the game's intro was shown (the launcher's own file says `bIntroShown=1`).
pub fn intro_shown(own: &Path) -> bool {
    std::fs::read(launcher_ini(own)).is_ok_and(|bytes| {
        let text: String = bytes.iter().map(|&b| b as char).collect();
        game_profile::settings::ini_value(&text, "Launcher", "bIntroShown")
            .is_some_and(|v| v.trim() == "1")
    })
}

/// Notes that the intro was shown, keeping the file's other lines. Never through a link, and only
/// into a folder MCI may write ([`Place::refused`] is checked by the caller).
pub fn note_intro_shown(own: &Path) -> std::io::Result<()> {
    set_launcher_key(own, "bIntroShown", "1")
}

/// Whether the terminal's sounds are on (`bSounds` in the launcher's own file): on unless it says
/// 0.
pub fn sounds_on(own: &Path) -> bool {
    std::fs::read(launcher_ini(own)).map_or(true, |bytes| {
        let text: String = bytes.iter().map(|&b| b as char).collect();
        game_profile::settings::ini_value(&text, "Launcher", "bSounds")
            .is_none_or(|v| v.trim() != "0")
    })
}

/// Turns the terminal's sounds on or off in the launcher's own file.
pub fn set_sounds(own: &Path, on: bool) -> std::io::Result<()> {
    set_launcher_key(own, "bSounds", if on { "1" } else { "0" })
}

/// Sets `key` in the launcher's own file's `[Launcher]` section, keeping its other lines; never
/// through a link; written beside it and moved over it.
pub fn set_launcher_key(own: &Path, key: &str, value: &str) -> std::io::Result<()> {
    let file = launcher_ini(own);
    if std::fs::symlink_metadata(&file).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(std::io::Error::other("the launcher's file is a link"));
    }
    let old: String = std::fs::read(&file)
        .unwrap_or_default()
        .iter()
        .map(|&b| b as char)
        .collect();
    let text = game_profile::game_ini::set_key(&old, "Launcher", key, value);
    std::fs::create_dir_all(own)?;
    let part = own.join("launcher.ini.part");
    let _ = std::fs::remove_file(&part);
    std::fs::write(
        &part,
        text.chars().map(|c| c as u32 as u8).collect::<Vec<u8>>(),
    )?;
    std::fs::rename(&part, &file)
}

/// The window's lines for the launcher's log kept until it may be written (Windows: Play's first
/// write, as the intro's note waits for it).
static HELD_LINES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// A line of the window's for the launcher's log (`logs/launcher.log` in MCI's own folder),
/// also on stderr: written at once where `now` (Linux and macOS, the own folder not refused),
/// else kept for Play's first write ([`take_held_lines`]).
pub fn log_line(own: &Path, now: bool, text: &str) {
    eprintln!("{text}");
    if !now {
        if let Ok(mut held) = HELD_LINES.lock() {
            held.push(text.to_string());
        }
        return;
    }
    let logs = own.join("logs");
    let written = std::fs::create_dir_all(&logs).and_then(|()| {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(logs.join("launcher.log"))?;
        writeln!(f, "{text}")
    });
    if let Err(e) = written {
        eprintln!("{}: {e}", logs.display());
    }
}

/// The lines [`log_line`] kept, taken.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn take_held_lines() -> Vec<String> {
    HELD_LINES
        .lock()
        .map(|mut h| std::mem::take(&mut *h))
        .unwrap_or_default()
}

/// Linux and macOS: MCI's own folder and the game, as play.sh finds them.
#[cfg(not(windows))]
pub fn place() -> Place {
    match game_folders::Home::from_process() {
        Some(home) => place_from(&home, std::env::var_os("MOJAVE_CI_GAME").map(PathBuf::from)),
        None => Place {
            own: PathBuf::new(),
            game: None,
            fallout_ini: PathBuf::new(),
            adapter_card: None,
            mods: false,
            saves: false,
            refused: Some((
                "HOME is not set to a full path, so MCI has no folder of its own".into(),
                1,
            )),
        },
    }
}

/// [`place`] for the home folder `home` (Linux's and macOS's rules; it runs on every system, so
/// its test does): the game named (`MOJAVE_CI_GAME`), then the folder play.sh remembers
/// (`game-folder.txt`), then the first copy a store names.
#[cfg_attr(windows, allow(dead_code))]
pub fn place_from(home: &game_folders::Home, named: Option<PathBuf>) -> Place {
    use game_folders as gf;
    let own = gf::own_folder(home);
    // play.sh stops with status 1 on the same refusal.
    let refused = gf::own_folder_refusal(home, &gf::never_written(home)).map(|why| (why, 1));
    let remembered = std::fs::read(own.join("game-folder.txt"))
        .ok()
        .map(|b| {
            String::from_utf8_lossy(&b)
                .trim_end_matches('\n')
                .to_string()
        })
        .map(PathBuf::from);
    let scan = gf::scan(home);
    let game = named
        .into_iter()
        .chain(remembered)
        .chain(scan.games.into_iter().map(|f| f.folder))
        .find_map(|folder| gf::game_folder(&folder));
    // The saves play.sh offers to copy: a Proton or Wine prefix's `My Games/FalloutNV/Saves`.
    let saves = scan
        .saves
        .iter()
        .any(|s| gf::find_child(&s.folder, "Saves").is_some_and(|d| has_saves(&d)));
    let fallout_ini = own
        .join("game")
        .join("Documents")
        .join("My Games")
        .join("FalloutNV")
        .join("Fallout.ini");
    let mods = has_mods(&own.join("my mods")) || has_mods(&own.join("mod installs"));
    Place {
        own,
        game,
        fallout_ini,
        adapter_card: None,
        mods,
        saves,
        refused,
    }
}

#[cfg(windows)]
pub fn place() -> Place {
    crate::play::place()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deferred_preferences_flush_once_per_folder_even_after_an_intro_error() {
        if std::env::var_os("MCI_HELD_PREFERENCES_TEST").is_none() {
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap()])
                .env("MCI_HELD_PREFERENCES_TEST", "1")
                .status()
                .unwrap();
            assert!(result.success());
            return;
        }
        let root = std::env::temp_dir().join(format!("mci-held-{}", std::process::id()));
        let a = root.join("A");
        let b = root.join("B");
        set_key_when_allowed(&a, false, "Choice", "first").unwrap();
        set_key_when_allowed(&b, false, "Choice", "other").unwrap();
        set_key_when_allowed(&a, false, "Choice", "last").unwrap();
        assert!(!a.exists() && !b.exists());
        for _ in 0..2 {
            write_held_keys(&a).unwrap();
            assert_eq!(
                std::fs::read(launcher_ini(&a)).unwrap(),
                b"[Launcher]\r\nChoice=last\r\n"
            );
            assert!(!b.exists());
        }
        write_held_keys(&b).unwrap();
        assert_eq!(
            std::fs::read(launcher_ini(&b)).unwrap(),
            b"[Launcher]\r\nChoice=other\r\n"
        );
        let blocked = root.join("blocked");
        intro_ended(&blocked, true).unwrap();
        note_intro_if_shown(&blocked).unwrap();
        assert!(!blocked.exists());
        std::fs::write(&blocked, "").unwrap();
        intro_seen(&blocked, false).unwrap();
        assert!(note_intro_if_shown(&blocked).is_err());
        std::fs::remove_file(&blocked).unwrap();
        note_intro_if_shown(&blocked).unwrap();
        assert!(!blocked.exists());
        #[cfg(unix)]
        {
            std::fs::create_dir(&blocked).unwrap();
            std::os::unix::fs::symlink(launcher_ini(&a), launcher_ini(&blocked)).unwrap();
            assert!(set_launcher_key(&blocked, "Choice", "wrong").is_err());
            assert_eq!(
                std::fs::read(launcher_ini(&a)).unwrap(),
                b"[Launcher]\r\nChoice=last\r\n"
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The intro is noted in the launcher's own file, and its other lines stay.
    #[test]
    fn the_intro_is_noted_once_and_other_lines_stay() {
        let dir = std::env::temp_dir().join(format!("nv-launcher-ini-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!intro_shown(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(launcher_ini(&dir), "[Launcher]\r\nsOther=x\r\n").unwrap();
        assert!(!intro_shown(&dir));
        note_intro_shown(&dir).unwrap();
        assert!(intro_shown(&dir));
        let text = std::fs::read_to_string(launcher_ini(&dir)).unwrap();
        assert!(text.contains("sOther=x"), "{text}");
        assert!(!dir.join("launcher.ini.part").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The sounds are on until the launcher's file says 0; turning them off and on keeps its other
    /// lines.
    #[test]
    fn the_sounds_are_on_until_turned_off() {
        let dir = std::env::temp_dir().join(format!("nv-launcher-sounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(sounds_on(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            launcher_ini(&dir),
            "[Launcher]
bIntroShown=1
",
        )
        .unwrap();
        assert!(sounds_on(&dir));
        set_sounds(&dir, false).unwrap();
        assert!(!sounds_on(&dir));
        assert!(intro_shown(&dir));
        set_sounds(&dir, true).unwrap();
        assert!(sounds_on(&dir));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Linux and macOS: the game play.sh remembers in MCI's own folder, the play profile's
    /// Fallout.ini there, and the mods folders there ("my mods", "mod installs").
    #[test]
    fn linux_and_macos_read_mojave_ci_own_folder() {
        use game_folders::{Home, System};
        let dir = std::env::temp_dir().join(format!("nv-launcher-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let home = Home::new(dir.join("home"), None, None, System::Linux).unwrap();
        let own = dir.join("home/.local/share/mojave-ci");
        let game = dir.join("games/Fallout New Vegas");
        std::fs::create_dir_all(game.join("Data")).unwrap();
        std::fs::write(game.join("Data/FalloutNV.esm"), b"x").unwrap();
        std::fs::create_dir_all(own.join("my mods")).unwrap();
        std::fs::write(own.join("game-folder.txt"), format!("{}\n", game.display())).unwrap();
        let p = place_from(&home, None);
        assert_eq!(p.own, own);
        assert_eq!(p.game.as_deref(), Some(game.as_path()));
        assert_eq!(
            p.fallout_ini,
            own.join("game/Documents/My Games/FalloutNV/Fallout.ini")
        );
        assert!(!p.mods);
        assert_eq!(p.adapter_card, None);
        std::fs::write(own.join("my mods/a.esp"), b"x").unwrap();
        assert!(place_from(&home, None).mods);
        // A game named by MOJAVE_CI_GAME comes first; a folder without the game is passed over.
        let p = place_from(&home, Some(dir.join("no game here")));
        assert_eq!(p.game.as_deref(), Some(game.as_path()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The folder an nv-rs playtest kept its files in, beside the place of MCI's own.
    const FORKS_FOLDER: &str = "nv-rs";

    /// Every folder and file below `dir`: its path, its bytes (a folder has none) and when it was
    /// last written.
    fn snapshot(dir: &Path) -> Vec<(PathBuf, Option<Vec<u8>>, std::time::SystemTime)> {
        let mut found = Vec::new();
        let mut open = vec![dir.to_path_buf()];
        while let Some(path) = open.pop() {
            let written = std::fs::symlink_metadata(&path)
                .unwrap()
                .modified()
                .unwrap();
            if path.is_dir() {
                open.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
                found.push((path, None, written));
            } else {
                found.push((path.clone(), Some(std::fs::read(&path).unwrap()), written));
            }
        }
        found.sort();
        found
    }

    /// Linux and macOS: the launcher's start beside a folder an nv-rs playtest left takes nothing
    /// from it (no game, mods, intro note, sound choice or answer about crash reports), makes and
    /// writes MCI's own folder, and leaves the old one byte for byte as it was, its times included.
    #[test]
    fn a_playtests_folder_is_not_used_and_stays_as_it_was() {
        use crate::crash::consent;
        use game_folders::{Home, System};
        let dir = std::env::temp_dir().join(format!("nv-launcher-playtest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let game = dir.join("games/Fallout New Vegas");
        std::fs::create_dir_all(game.join("Data")).unwrap();
        std::fs::write(game.join("Data/FalloutNV.esm"), b"x").unwrap();
        for (name, system, beside) in [
            ("linux", System::Linux, ".local/share"),
            ("mac", System::MacOs, "Library/Application Support"),
        ] {
            let home = Home::new(dir.join(name), None, None, system).unwrap();
            let old = dir.join(name).join(beside).join(FORKS_FOLDER);
            let year_2020 = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_577_836_800);
            for (rel, text) in [
                ("game-folder.txt", format!("{}\n", game.display())),
                (
                    "launcher.ini",
                    "[Launcher]\nbIntroShown=1\nbSounds=0\nsCrashReports=send\n".into(),
                ),
                ("my mods/a.esp", "a mod".into()),
                (
                    "game/Documents/My Games/FalloutNV/Saves/x.fos",
                    "a save".into(),
                ),
            ] {
                let path = old.join(rel);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, text).unwrap();
                let file = std::fs::File::options().write(true).open(path).unwrap();
                file.set_modified(year_2020).unwrap();
            }
            let before = snapshot(&old);
            assert_eq!(
                before
                    .iter()
                    .filter(|(_, bytes, _)| bytes.is_some())
                    .count(),
                4
            );

            let p = place_from(&home, None);
            assert_eq!(p.own, dir.join(name).join(beside).join("mojave-ci"));
            assert_eq!(p.refused, None);
            assert_eq!(p.game, None);
            assert!(!p.mods && !p.saves);
            assert!(!intro_shown(&p.own) && sounds_on(&p.own));
            assert_eq!(consent::read(&p.own), consent::Consent::Unanswered);
            note_intro_shown(&p.own).unwrap();
            log_line(&p.own, true, "a line");
            assert!(intro_shown(&p.own));
            assert!(p.own.join("logs/launcher.log").is_file());
            assert_eq!(snapshot(&old), before, "{name}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A mods folder with only its READ ME has nothing to play with.
    #[test]
    fn a_mods_folder_with_only_its_read_me_is_empty() {
        let dir = std::env::temp_dir().join(format!("nv-launcher-mods-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!has_mods(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("READ ME.txt"), "x").unwrap();
        assert!(!has_mods(&dir));
        std::fs::write(dir.join("a.esp"), "x").unwrap();
        assert!(has_mods(&dir));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
