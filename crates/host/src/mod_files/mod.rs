//! The port's own folder beside the saves, one per profile, never in the game's folder
//! (`engine_platform::mod_files`). Nothing is written there; on Windows the game pads' controller
//! database reads the player's `gamecontrollerdb.txt` from it.
//!
//! `NV_MOD_FILES_OUT=DIR` names it; without it, `nv-rs mod files` beside `NV_SAVE_OUT`'s folder
//! (the launcher's `userdata\<game|mods>\Documents\My Games\FalloutNV\Saves` gives
//! `...\My Games\FalloutNV\nv-rs mod files`). With neither, there is none, and the start-up log
//! says so in one line. A folder inside the player's Documents or AppData ([`save_out::refused`]) or
//! inside the game's folder, by its text or by the real path it leads to (junctions, `subst`, short
//! names resolved), is refused, with a line, and none is used; so is any folder when the game's
//! folder cannot be told.

use crate::save_out;
use std::path::{Path, PathBuf};

/// The name of the folder beside the saves.
pub const BESIDE_SAVES: &str = "nv-rs mod files";

/// The folder `NV_MOD_FILES_OUT` (`mod_out`) or `NV_SAVE_OUT` (`save_out`) gives, before any
/// check: the first as it is, else the second's parent with [`BESIDE_SAVES`].
pub fn chosen(mod_out: Option<PathBuf>, save_out: Option<PathBuf>) -> Option<PathBuf> {
    if let Some(dir) = mod_out.filter(|d| !d.as_os_str().is_empty()) {
        return Some(dir);
    }
    let saves = save_out.filter(|d| !d.as_os_str().is_empty())?;
    let beside = saves.parent().unwrap_or(&saves).join(BESIDE_SAVES);
    Some(beside)
}

/// The game's folder for the Data folder `data`: its parent, from the full path (a relative
/// `data` is taken from the process's current folder, as the run opens it).
pub fn game_folder(data: &Path) -> PathBuf {
    let full = if data.is_absolute() {
        data.to_path_buf()
    } else {
        std::env::current_dir().map_or(data.to_path_buf(), |dir| dir.join(data))
    };
    full.parent().map_or(full.clone(), Path::to_path_buf)
}

/// Why `dir` may not be the port's folder: the save folder's refusals ([`save_out::refused`]), or it
/// is the game's folder `game` or inside it, by text (without case, `/` as `\`) or by the real
/// paths both lead to; or the game's folder is not a full path (it cannot be told).
pub fn refused(
    dir: &Path,
    game: &Path,
    profile: Option<&Path>,
    known: &[PathBuf],
) -> Option<&'static str> {
    refused_with(dir, game, |d| save_out::refused(d, profile, known))
}

/// [`refused`] with the save folder's rule `player` (on Windows [`save_out::refused`]; on Linux
/// and macOS the save guard's own rule, `save_out::refused_to_write`, which takes a full path
/// beginning with `/` and refuses the player's folders there), then the game's folder.
pub fn refused_with(
    dir: &Path,
    game: &Path,
    player: impl Fn(&Path) -> Option<&'static str>,
) -> Option<&'static str> {
    if let Some(why) = player(dir) {
        return Some(why);
    }
    if !game.is_absolute() {
        return Some("the game's folder is not known");
    }
    let norm = |p: &Path| {
        let text = p.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
        let text = match text.strip_prefix("\\\\?\\unc\\") {
            Some(rest) => format!("\\\\{rest}"),
            None => text
                .strip_prefix("\\\\?\\")
                .map_or(text.clone(), str::to_owned),
        };
        text.trim_end_matches('\\').to_owned()
    };
    let games = [norm(game), norm(&save_out::real_path(game))];
    let dirs = [norm(dir), norm(&save_out::real_path(dir))];
    for game in &games {
        for dir in &dirs {
            if !game.is_empty() && (dir == game || dir.starts_with(&format!("{game}\\"))) {
                return Some("inside the game's folder");
            }
        }
    }
    None
}

/// What [`folder_from`] decided, and the one log line that says so.
#[derive(Debug, PartialEq, Eq)]
pub struct Decision {
    pub folder: Option<PathBuf>,
    pub line: String,
}

/// The folder for a run with these variables (`NV_MOD_FILES_OUT`, `NV_SAVE_OUT`), this game
/// folder, the player's profile folder and Windows' known folders: [`chosen`], checked by
/// [`refused`]. A pure function: [`folder`] gives it the environment.
pub fn folder_from(
    mod_out: Option<PathBuf>,
    save_out: Option<PathBuf>,
    game: &Path,
    profile: Option<&Path>,
    known: &[PathBuf],
) -> Decision {
    folder_from_with(mod_out, save_out, game, |d| {
        save_out::refused(d, profile, known)
    })
}

/// [`folder_from`] with the save folder's rule `player` ([`refused_with`]).
pub fn folder_from_with(
    mod_out: Option<PathBuf>,
    save_out: Option<PathBuf>,
    game: &Path,
    player: impl Fn(&Path) -> Option<&'static str>,
) -> Decision {
    let Some(dir) = chosen(mod_out, save_out) else {
        return Decision {
            folder: None,
            line: "mod files: no folder beside the saves (NV_MOD_FILES_OUT and NV_SAVE_OUT are not set).".to_string(),
        };
    };
    if let Some(why) = refused_with(&dir, game, player) {
        return Decision {
            folder: None,
            line: format!(
                "mod files: {} refused ({why}); no folder is used.",
                dir.display()
            ),
        };
    }
    Decision {
        line: format!("mod files: the port's own folder is {}", dir.display()),
        folder: Some(dir),
    }
}

/// The folder for this run, for the game whose Data folder is `data` ([`game_folder`],
/// [`folder_from`] with the environment); its line printed. On Linux and macOS the save guard's
/// rule decides ([`folder_from_with`] with `save_out::refused_to_write`: the player's folders
/// there and the game's folder the port was started with); the first Linux start (2026-11-17)
/// refused `/home/USER/.local/share/nv-rs/...` as "not a full path" by Windows' rule.
pub fn folder(data: &Path) -> Option<PathBuf> {
    let mod_out = std::env::var_os("NV_MOD_FILES_OUT").map(PathBuf::from);
    let save_out = std::env::var_os("NV_SAVE_OUT").map(PathBuf::from);
    #[cfg(windows)]
    let decision = {
        let profile = std::env::var_os("USERPROFILE").map(PathBuf::from);
        folder_from(
            mod_out,
            save_out,
            &game_folder(data),
            profile.as_deref(),
            &save_out::known_folders(),
        )
    };
    #[cfg(not(windows))]
    let decision = folder_from_with(
        mod_out,
        save_out,
        &game_folder(data),
        save_out::refused_to_write,
    );
    println!("{}", decision.line);
    decision.folder
}

#[cfg(test)]
mod tests;
