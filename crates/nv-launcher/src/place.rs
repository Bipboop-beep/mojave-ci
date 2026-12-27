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

mod preferences;
#[cfg(windows)]
pub use preferences::note_intro_if_shown;
#[cfg(any(windows, test))]
pub use preferences::write_held_keys;
pub use preferences::{
    intro_ended, intro_shown, launcher_ini, set_key_when_allowed, set_sounds, sounds_on,
};
#[cfg(test)]
pub use preferences::{note_intro_shown, set_launcher_key};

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
