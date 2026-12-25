//! The port's own folder beside the saves (`mojave-ci mod files`), never in the game's folder.
//! The host chooses it (`host::mod_files`, refused inside the player's Documents and AppData and
//! the game's folder) and hands it over with [`set_folder`]. Nothing is written there; on Windows
//! the game pads' controller database reads the player's lines from it (`xinput`:
//! `gamecontrollerdb.txt`).

use crate::Engine;
use std::path::PathBuf;

/// The folder of this run.
#[derive(Debug, Default)]
pub struct ModFiles {
    /// The port's folder beside the saves, if any.
    pub folder: Option<PathBuf>,
}

/// The port's folder from now on (the host's choice; `None`: none).
pub fn set_folder(e: &mut Engine, folder: Option<PathBuf>) {
    state!(e).mod_files.folder = folder;
}

/// The port's folder, if any.
pub fn folder(e: &Engine) -> Option<PathBuf> {
    state_ref!(e).mod_files.folder.clone()
}
