//! Decide when each folder may receive its pending launcher settings and intro flag.

use std::path::{Path, PathBuf};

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

#[cfg(test)]
mod tests {
    use super::{
        intro_ended, intro_seen, intro_shown, launcher_ini, note_intro_if_shown, note_intro_shown,
        set_key_when_allowed, set_launcher_key, set_sounds, sounds_on, write_held_keys,
    };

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

    #[test]
    fn deferred_preferences_flush_once_per_folder_even_after_an_intro_error() {
        if std::env::var_os("MCI_HELD_PREFERENCES_TEST").is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap()])
                .env("MCI_HELD_PREFERENCES_TEST", "1")
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(stdout.contains("test result: ok. 1 passed;"), "{stdout}");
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
}
