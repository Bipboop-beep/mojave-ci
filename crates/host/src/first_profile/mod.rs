//! The first start's profile files on Linux and macOS, where there is no Play.exe to prepare them
//! (review of #687): the game's `Fallout.ini` with nv-rs's own sections and the player's pending
//! choices, and `FalloutPrefs.ini` from the game's High preset at the desktop's size, borderless,
//! naming the card. The same steps and the same code as Play.exe's `prepare_profile`
//! (`crates/nv-launcher` play/mod.rs; the sections and lines from the shared `game_profile` crate), with
//! one difference: Play.exe first copies the player's own Windows files from their `My Games`; off
//! Windows the starting point is the game's `Fallout_default.ini` and `high.ini` (only read from
//! the game's folder). Both files live in nv-rs's own folder (the game's Documents there,
//! `engine_platform::machine_table::game_folders`) and are written only through the save guard
//! (`crate::save_out`). A file already there (one the player edited) keeps every byte outside the
//! lines this adds: `Fallout.ini` gets only the sections or keys it lacks, `FalloutPrefs.ini` is
//! made only when missing and then only the play lines are set.
// The pure part runs in the tests on every system; only Linux and macOS use it in a run.
#![cfg_attr(windows, allow(dead_code))]

use game_profile::game_ini;
use game_profile::settings::{self, Settings};

/// A file's bytes as text, one character per byte (as Play.exe reads them).
fn text_of(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// [`text_of`]'s text as the file's bytes again.
fn bytes_of(text: &str) -> Vec<u8> {
    text.chars().map(|c| c as u32 as u8).collect()
}

/// What a first start reads: the profile's two files as they are (`None`: missing), the game's
/// `Fallout_default.ini` and `high.ini`, the player's pending choices (`settings.ini`), the
/// desktop's size in the system's scaled pixels and the monitor's in its real pixels, and the
/// card's name (the machine table's: [`table_facts`]).
pub struct Inputs<'a> {
    pub ini: Option<Vec<u8>>,
    pub prefs: Option<Vec<u8>>,
    pub default_ini: Option<Vec<u8>>,
    pub high_ini: Option<Vec<u8>>,
    pub pending: Option<&'a Settings>,
    pub desktop: Option<(u32, u32)>,
    /// The monitor's size in real pixels (`GetAdapterDisplayMode`): the borderless window's.
    pub screen: Option<(u32, u32)>,
    pub device: Option<&'a str>,
}

/// What to write (`None`: leave the file as it is) and the log's lines.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub ini: Option<Vec<u8>>,
    pub prefs: Option<Vec<u8>>,
    pub log: Vec<String>,
    /// `Fallout.ini` has nv-rs's sections, and with them the pending choices (Play.exe's
    /// `Prepared::seeded`: a `settings.ini` may then be moved aside).
    pub seeded: bool,
}

/// Play.exe's `prepare_profile` steps on [`Inputs`].
pub fn prepare(inputs: &Inputs) -> Outcome {
    let mut out = Outcome::default();
    // An empty file is no file: the game's defaults are taken, as at a first start.
    let start = match &inputs.ini {
        Some(bytes) if !bytes.is_empty() => bytes.clone(),
        _ => inputs
            .default_ini
            .clone()
            .filter(|b| !b.is_empty())
            .unwrap_or_default(),
    };
    let mut seeded = false;
    let mut text = text_of(&start);
    if start.is_empty() {
        out.log.push(
            "Fallout.ini: none to start from (no Fallout_default.ini in the game's folder): none made"
                .into(),
        );
    } else if let Some(s) = game_ini::with_sections(&text) {
        text = game_ini::apply_choices(&s.text, inputs.pending).0;
        seeded = true;
        if s.fresh {
            out.log
                .push("Fallout.ini: nv-rs's own sections added".into());
        } else if !s.added.is_empty() {
            out.log.push(format!(
                "Fallout.ini: nv-rs's own sections completed: {} added",
                s.added.join(", ")
            ));
        }
    } else {
        out.log
            .push("Fallout.ini is UTF-16 text: left as it is, without nv-rs's own sections".into());
    }
    let ini = bytes_of(&text);
    if !ini.is_empty() && inputs.ini.as_ref() != Some(&ini) {
        out.ini = Some(ini.clone());
    }

    let mut first_time = false;
    let old_prefs = match &inputs.prefs {
        Some(bytes) => bytes.clone(),
        None => {
            first_time = true;
            out.log
                .push("FalloutPrefs.ini: none yet: starting from the game's High preset".into());
            inputs.high_ini.clone().unwrap_or_default()
        }
    };
    let mut lines = inputs
        .pending
        .map(Settings::prefs_lines)
        .unwrap_or_default();
    let borderless = if seeded {
        game_ini::borderless(&settings::decode(&ini))
    } else {
        inputs
            .pending
            .and_then(Settings::borderless)
            .unwrap_or_else(|| game_ini::borderless(""))
    };
    if borderless {
        lines.push(("bFull Screen".into(), "0".into()));
    }
    if let Some(device) = inputs.device {
        // The game compares this name with the card's at every start (`004da570`, without case)
        // and, when they differ, shuts its renderer and asks for its launcher; it is written
        // again at every start, so a renamed card (a driver update can rename it) is said here.
        // Only a saved file's name is compared: a first start's text is the High preset's.
        let saved = if first_time {
            None
        } else {
            settings::ini_value(&text_of(&old_prefs), "Display", "sD3DDevice").map(str::to_string)
        };
        if let Some(before) = saved {
            let before = before.trim().trim_matches('"');
            if !before.eq_ignore_ascii_case(device) {
                out.log.push(format!(
                    "FalloutPrefs.ini: the graphics card's name changed from \"{before}\" to \
                     \"{device}\": the new name written"
                ));
            }
        }
        lines.push(("sD3DDevice".into(), format!("\"{device}\"")));
    }
    // The game's window starts at the desktop's size: borderless, the monitor's real pixels (the
    // window covers them: a back buffer in the system's scaled pixels would be stretched and soft
    // on a scaled desktop, the first Linux start's 2194x1234 on 2560x1440, 2026-11-17); framed, the
    // scaled size the window is made in. A FalloutPrefs.ini an earlier start made with the scaled
    // size of a borderless window (exactly that size, the scale not 1) is corrected once: the
    // file then carries [`SIZE_CHECKED`] (written by every start of this build, a fresh file's
    // at once), so a scaled size the player picks later is kept.
    let size = if borderless {
        inputs.screen.or(inputs.desktop)
    } else {
        inputs.desktop
    };
    let checked = size_checked(&text_of(&old_prefs));
    let earlier_scaled = !first_time
        && !checked
        && borderless
        && inputs.screen.is_some()
        && inputs.desktop.is_some()
        && inputs.desktop != inputs.screen
        && prefs_size(&text_of(&old_prefs)) == inputs.desktop;
    if let (Some((w, h)), true) = (size, first_time || earlier_scaled) {
        if !lines.iter().any(|(n, _)| n == "iSize W") {
            if earlier_scaled {
                let (sw, sh) = inputs.desktop.unwrap_or_default();
                out.log.push(format!(
                    "FalloutPrefs.ini: the window's size {sw}x{sh} (the desktop's scaled size an \
                     earlier start set) set to the monitor's {w}x{h}"
                ));
            }
            lines.push(("iSize W".into(), w.to_string()));
            lines.push(("iSize H".into(), h.to_string()));
        }
    }
    let mut new = if lines.is_empty() {
        old_prefs.clone()
    } else {
        bytes_of(&settings::apply_to_prefs(&text_of(&old_prefs), &lines))
    };
    if !checked {
        let (section, key) = SIZE_CHECKED;
        new = bytes_of(&game_ini::set_key(&text_of(&new), section, key, "1"));
    }
    if inputs.prefs.as_ref() != Some(&new) {
        out.prefs = Some(new);
    }
    out.seeded = seeded;
    out
}

/// The marker in `FalloutPrefs.ini` (nv-rs's own profile folder, never the game's folders) that
/// the window's first size has been looked at by a start that gives a borderless window the
/// monitor's real pixels: section `[nv-rs]` (the game reads no such section), key
/// `bWindowSizeChecked=1`. With it, the one-time correction of a scaled size never runs again.
const SIZE_CHECKED: (&str, &str) = ("nv-rs", "bWindowSizeChecked");

/// Whether a `FalloutPrefs.ini`'s text carries [`SIZE_CHECKED`].
fn size_checked(text: &str) -> bool {
    let (section, key) = SIZE_CHECKED;
    settings::ini_value(text, section, key).is_some_and(|v| v.trim() == "1")
}

/// The `iSize W` and `iSize H` of a `FalloutPrefs.ini`'s text (keys without case), when both are
/// there.
fn prefs_size(text: &str) -> Option<(u32, u32)> {
    let value = |key: &str| {
        text.lines().find_map(|line| {
            let (k, v) = line.split_once('=')?;
            k.trim()
                .eq_ignore_ascii_case(key)
                .then(|| v.trim().parse::<u32>().ok())
                .flatten()
        })
    };
    value("iSize W").zip(value("iSize H"))
}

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
/// (docs/PLAYTESTING.md), and a game with no `Fallout.ini` would not have nv-rs's sections. A file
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
    let outcome = prepare(&Inputs {
        ini: read(&ini),
        prefs: read(&prefs),
        default_ini: std::fs::read(game_folder.join("Fallout_default.ini")).ok(),
        high_ini: std::fs::read(game_folder.join("high.ini")).ok(),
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
                    "nv-rs could not make the game's first {} ({why}). The game needs it to start \
                     (without it the game asks for its own launcher and stops). Make sure nv-rs's \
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
mod tests;
