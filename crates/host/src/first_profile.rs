//! The first start's profile files on Linux and macOS, where there is no Play.exe to prepare them
//! (review of #687): the game's `Fallout.ini` with MCI's own sections and the player's pending
//! choices, and `FalloutPrefs.ini` from the game's High preset at the desktop's size, borderless,
//! naming the card. The same steps and the same code as Play.exe's `prepare_profile`
//! (`crates/nv-launcher` play/mod.rs; the sections and lines from the shared `game_profile` crate), with
//! one difference: Play.exe first copies the player's own Windows files from their `My Games`; off
//! Windows the starting point is the game's `Fallout_default.ini` and `high.ini` (only read from
//! the game's folder). Both files live in MCI's own folder (the game's Documents there,
//! `engine_platform::machine_table::game_folders`) and are written only through the save guard
//! (`crate::save_out`). A file already there (one the player edited) keeps every byte outside the
//! lines this adds: `Fallout.ini` gets only the sections or keys it lacks, `FalloutPrefs.ini` is
//! made only when missing and then only the play lines are set.
//! `profile_contents` prepares the file contents and log messages on every system in tests.
#![cfg_attr(windows, allow(dead_code))]

pub use crate::profile_contents::{prepare, Inputs, Outcome};
use game_profile::settings::{self, Settings};

/// What a first start takes from the machine table ([`table_facts`]).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// The desktop's size (`GetSystemMetrics` 0 and 1, in the scaled pixels the game sees).
    pub desktop: Option<(u32, u32)>,
    /// The monitor's size in real pixels (`GetAdapterDisplayMode`'s width and height).
    pub screen: Option<(u32, u32)>,
    /// The card's name (`GetAdapterIdentifier`'s description).
    pub device: Option<String>,
}

/// The [`Facts`] in a machine table's text.
pub fn table_facts(table: &str) -> Facts {
    let mut w = None;
    let mut h = None;
    let mut screen = None;
    let mut device = None;
    let bytes_of_hex = |bytes: &str| -> Vec<u8> {
        (0..bytes.len() / 2)
            .filter_map(|i| u8::from_str_radix(bytes.get(2 * i..2 * i + 2)?, 16).ok())
            .collect()
    };
    for line in table.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.as_slice() {
            ["GetSystemMetrics", "0", v] => w = u32::from_str_radix(v, 16).ok(),
            ["GetSystemMetrics", "1", v] => h = u32::from_str_radix(v, 16).ok(),
            ["GetAdapterDisplayMode", "0", "0", bytes] => {
                let b = bytes_of_hex(bytes);
                let word =
                    |at: usize| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
                screen = word(0).zip(word(4)).filter(|&(w, h)| w > 0 && h > 0);
            }
            ["GetAdapterIdentifier", "0 0", "0", bytes] => {
                let b = bytes_of_hex(bytes);
                let name = b.get(512..1024).unwrap_or_default();
                let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                device = Some(String::from_utf8_lossy(&name[..end]).into_owned());
            }
            _ => {}
        }
    }
    Facts {
        desktop: w.zip(h),
        screen,
        device: device.filter(|d| !d.is_empty()),
    }
}

/// A file as a first start reads it: its bytes, `None` when it is not there, or why it could not
/// be read (any error but "not found": such a file is never replaced, as Play.exe does).
fn read_file(path: &std::path::Path) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// How [`first_start_with`] writes a file (the bytes to the path) and moves `settings.ini`.
pub type Write = dyn Fn(&std::path::Path, Vec<u8>) -> Result<(), String>;
pub type Rename = dyn Fn(&std::path::Path, &std::path::Path) -> Result<(), String>;

/// [`first_start`] with its writes and its move of `settings.ini` given (`write`, `rename`), for
/// the tests: the profile in `profile` (`My Games\FalloutNV`), the game in `game_folder`, the
/// pending choices in `settings` (a `settings.ini`, when there is one), the machine table's
/// `table`. A file that was missing and could not be written stops the start (the error): without
/// `FalloutPrefs.ini` naming the card the game asks for its launcher and stops in the renderer
/// (docs/PLAYTESTING.md), and a game with no `Fallout.ini` would not have MCI's sections. A file
/// that was there and could not be updated is said in the log; the game reads it as it is.
/// `settings.ini` is moved aside (Play.exe's rule, `game_profile::settings::migrated_name`) once
/// both files hold its choices, so it is applied once.
pub fn first_start_with(
    profile: &std::path::Path,
    game_folder: &std::path::Path,
    settings_file: Option<&std::path::Path>,
    table: &str,
    write: &Write,
    rename: &Rename,
) -> Result<Vec<String>, String> {
    let ini_path = profile.join("Fallout.ini");
    let prefs_path = profile.join("FalloutPrefs.ini");
    let ini = read_file(&ini_path);
    let prefs = read_file(&prefs_path);
    let pending = settings_file
        .and_then(|p| std::fs::read(p).ok())
        .map(|b| Settings::parse(&settings::decode(&b)));
    let facts = table_facts(table);
    let read = |file: &Result<Option<Vec<u8>>, String>| file.as_ref().ok().cloned().flatten();
    let preset =
        |name| game_folders::find_child(game_folder, name).and_then(|p| std::fs::read(p).ok());
    let outcome = prepare(&Inputs {
        ini: read(&ini),
        prefs: read(&prefs),
        default_ini: preset("Fallout_default.ini"),
        high_ini: preset("high.ini"),
        pending: pending.as_ref(),
        desktop: facts.desktop,
        screen: facts.screen,
        device: facts.device.as_deref(),
    });
    let mut log = outcome.log.clone();
    let mut all_written = true;
    for (path, before, bytes) in [
        (&ini_path, &ini, outcome.ini),
        (&prefs_path, &prefs, outcome.prefs),
    ] {
        if let Err(why) = before {
            log.push(format!("could not be read, so left as it is: {why}"));
            all_written = false;
            continue;
        }
        let Some(bytes) = bytes else { continue };
        if let Err(why) = write(path, bytes) {
            if matches!(before, Ok(None)) {
                return Err(format!(
                    "MCI could not make the game's first {} ({why}). The game needs it to start \
                     (without it the game asks for its own launcher and stops). Make sure MCI's \
                     own folder can be written, then start again.",
                    path.display()
                ));
            }
            log.push(format!("{}: not updated: {why}", path.display()));
            all_written = false;
        }
    }
    if let (Some(file), true, true) = (
        settings_file,
        pending.is_some(),
        outcome.seeded && all_written,
    ) {
        let moved = settings::migrated_name(file);
        match rename(file, &moved) {
            Ok(()) => log.push(format!(
                "{} moved into the files and renamed {}",
                file.display(),
                moved.display()
            )),
            Err(why) => log.push(format!(
                "{}: not renamed ({why}): the next start moves it in again",
                file.display()
            )),
        }
    }
    Ok(log)
}

/// The same Documents folder the game and `Fallout.ini` reader use. A supplied adapter table
/// can name an isolated profile; first-start writes must not fall back to the normal profile.
/// The INI reader appends `My Games/FalloutNV/Fallout.ini`, so its third ancestor is Documents.
pub fn documents_from_table(table: &str) -> Result<Option<std::path::PathBuf>, String> {
    Ok(crate::game_ini::path_from_table(table)?
        .and_then(|ini| ini.ancestors().nth(3).map(std::path::Path::to_path_buf)))
}

/// Off Windows, at a play run's start (after the renderer choice and the machine table, before the
/// game reads its INI files): the profile files in `documents` (`My Games\FalloutNV`) prepared
/// from the game in `game_folder` and the table's facts ([`first_start_with`]), written through
/// the save guard (`save_out::run`: a refused path is never written). Each step is said in the
/// log; the error stops the start.
#[cfg(not(windows))]
pub fn first_start(
    documents: &std::path::Path,
    game_folder: &std::path::Path,
    table: &str,
) -> Result<(), String> {
    let profile = documents.join("My Games").join("FalloutNV");
    let settings_file = crate::fixes::settings_file();
    let write = |target: &std::path::Path, bytes: Vec<u8>| -> Result<(), String> {
        let name = target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let job = crate::save_out::Job::Write {
            key: Vec::new(),
            dir: target.parent().map(std::path::Path::to_path_buf),
            temporary: target.with_file_name(format!("{name}.part")),
            target: target.to_path_buf(),
            bytes,
            copied: None,
        };
        crate::save_out::run(&job).map(|_| ())
    };
    let rename = |from: &std::path::Path, to: &std::path::Path| -> Result<(), String> {
        match crate::save_out::refused_to_write(to) {
            Some(why) => Err(format!("refused ({why})")),
            None => std::fs::rename(from, to).map_err(|e| e.to_string()),
        }
    };
    let log = first_start_with(
        &profile,
        game_folder,
        settings_file.as_deref(),
        table,
        &write,
        &rename,
    )?;
    for line in log {
        eprintln!("first start: {line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT_INI: &[u8] = b"[General]\r\nsLanguage=ENGLISH\r\n[Display]\r\nbDoTallGrass=1\r\n";
    const HIGH_INI: &[u8] = b"[Display]\r\niSize W=1280\r\niSize H=720\r\nbFull Screen=1\r\n";

    #[test]
    fn first_start_documents_follow_the_last_table_entry() {
        let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        let table = format!(
            "SHGetFolderPathA\t5 0\t0\t{}\nSHGetFolderPathA\t5 0\t0\t{}\n",
            hex(r"D:\normal\Documents"),
            hex(r"D:\isolated\Documents"),
        );
        assert_eq!(
            documents_from_table(&table).unwrap(),
            Some(std::path::PathBuf::from(r"D:\isolated\Documents")),
        );
        assert_eq!(documents_from_table(""), Ok(None));
        assert!(documents_from_table("SHGetFolderPathA\t5 0\t0\tff\n").is_err());
    }

    #[cfg(not(windows))]
    #[test]
    fn first_start_documents_on_drive_z_use_the_native_profile() {
        let hex: String = r"Z:\isolated\mods\Documents"
            .bytes()
            .map(|b| format!("{b:02x}"))
            .collect();
        let table = format!("SHGetFolderPathA\t5 0\t0\t{hex}\n");
        assert_eq!(
            documents_from_table(&table).unwrap(),
            Some(std::path::PathBuf::from("/isolated/mods/Documents")),
        );
    }

    #[test]
    fn the_tables_facts_are_read() {
        let mut id = vec![0u8; 1100];
        id[512..516].copy_from_slice(b"Card");
        let hex: String = id.iter().map(|b| format!("{b:02x}")).collect();
        let table = format!(
            "GetSystemMetrics\t0\t800\nGetSystemMetrics\t1\t480\nGetAdapterIdentifier\t0 0\t0\t{hex}\n"
        );
        assert_eq!(
            table_facts(&table),
            Facts {
                desktop: Some((2048, 1152)),
                screen: None,
                device: Some("Card".into())
            }
        );
        assert_eq!(table_facts(""), Facts::default());
    }

    /// The facts from the lines the machine table really writes (a 2x monitor, a card).
    #[test]
    fn the_facts_come_from_the_real_table_lines() {
        use engine_platform::machine_table::display::{card_lines, display_lines};
        use engine_platform::machine_table::{Card, Monitor};
        let monitor = Monitor {
            size: (3840, 2160),
            scale: 2.0,
            refresh_millihertz: Some(60_000),
            modes: Vec::new(),
            primary: true,
        };
        let card = Card {
            name: "Intel(R) Arc(tm) A770 Graphics (DG2)".into(),
            vendor: 0x8086,
            device: 0x56a0,
            driver: "Intel open-source Mesa driver".into(),
            driver_info: "Mesa 25.0.7".into(),
            sample_counts: vec![1, 2, 4, 8],
            bc: true,
            float32_blendable: true,
        };
        let table = card_lines(&card) + &display_lines(&[monitor], &card.name).unwrap();
        assert_eq!(
            table_facts(&table),
            Facts {
                desktop: Some((1920, 1080)),
                screen: Some((3840, 2160)),
                device: Some(card.name.clone())
            }
        );
    }

    /// A scratch profile and game folder for [`first_start_with`].
    fn scratch(tag: &str) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("nv-first-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let profile = root.join("profile");
        let game = root.join("game");
        std::fs::create_dir_all(&profile).unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("Fallout_default.ini"), DEFAULT_INI).unwrap();
        std::fs::write(game.join("high.ini"), HIGH_INI).unwrap();
        (root, profile, game)
    }

    fn plain_write(path: &std::path::Path, bytes: Vec<u8>) -> Result<(), String> {
        std::fs::write(path, bytes).map_err(|e| e.to_string())
    }

    fn plain_rename(from: &std::path::Path, to: &std::path::Path) -> Result<(), String> {
        std::fs::rename(from, to).map_err(|e| e.to_string())
    }

    /// A refused write of a file that is missing at a first start stops the start, naming it; of
    /// a file already there, it is said and the start goes on.
    #[test]
    fn a_refused_first_write_stops_the_start() {
        let (root, profile, game) = scratch("refused");
        let refuse_prefs = |path: &std::path::Path, bytes: Vec<u8>| {
            if path.ends_with("FalloutPrefs.ini") {
                Err("refused (a link out of MCI's folder)".to_string())
            } else {
                plain_write(path, bytes)
            }
        };
        let err =
            first_start_with(&profile, &game, None, "", &refuse_prefs, &plain_rename).unwrap_err();
        assert!(
            err.contains("FalloutPrefs.ini") && err.contains("refused"),
            "{err}"
        );
        // Once it is there, a refused update only goes into the log.
        std::fs::write(profile.join("FalloutPrefs.ini"), b"[Display]\r\n").unwrap();
        let log =
            first_start_with(&profile, &game, None, "", &refuse_prefs, &plain_rename).unwrap();
        assert!(log.iter().any(|l| l.contains("not updated")), "{log:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A file that cannot be read (here a folder by its name) is never replaced.
    #[test]
    fn an_unreadable_file_is_left_as_it_is() {
        let (root, profile, game) = scratch("unreadable");
        std::fs::create_dir_all(profile.join("Fallout.ini")).unwrap();
        let log = first_start_with(&profile, &game, None, "", &plain_write, &plain_rename).unwrap();
        assert!(
            log.iter().any(|l| l.contains("could not be read")),
            "{log:?}"
        );
        assert!(profile.join("Fallout.ini").is_dir());
        assert!(profile.join("FalloutPrefs.ini").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn first_start_finds_both_presets_in_any_case() {
        let (root, profile, game) = scratch("preset-case");
        let seed = |dir: &std::path::Path| {
            first_start_with(dir, &game, None, "", &plain_write, &plain_rename).unwrap();
            ["Fallout.ini", "FalloutPrefs.ini"].map(|name| std::fs::read(dir.join(name)).unwrap())
        };
        let expected = seed(&profile);
        for name in ["Fallout_default.ini", "high.ini"] {
            std::fs::rename(game.join(name), game.join(name.to_ascii_uppercase())).unwrap();
        }
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();
        assert_eq!(seed(&other), expected);
        std::fs::remove_dir_all(root).unwrap();
    }

    /// settings.ini is moved aside once both files hold its choices: applied once.
    #[test]
    fn settings_ini_is_applied_once() {
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
        let (root, profile, game) = scratch("settings");
        let settings_file = root.join("settings.ini");
        std::fs::write(&settings_file, b"Resolution=1600x900\n").unwrap();
        let log = first_start_with(
            &profile,
            &game,
            Some(&settings_file),
            "",
            &plain_write,
            &plain_rename,
        )
        .unwrap();
        assert!(!settings_file.exists(), "{log:?}");
        assert!(root.join("settings.ini.migrated").is_file());
        let prefs = std::fs::read(profile.join("FalloutPrefs.ini")).unwrap();
        assert!(text(&prefs).contains("iSize W=1600"));
        // The player changes the size later; the next start does not apply settings.ini again.
        let changed = text(&prefs).replace("iSize W=1600", "iSize W=1280");
        std::fs::write(profile.join("FalloutPrefs.ini"), changed).unwrap();
        first_start_with(
            &profile,
            &game,
            Some(&settings_file),
            "",
            &plain_write,
            &plain_rename,
        )
        .unwrap();
        let again = text(&std::fs::read(profile.join("FalloutPrefs.ini")).unwrap());
        assert!(again.contains("iSize W=1280"), "{again}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
