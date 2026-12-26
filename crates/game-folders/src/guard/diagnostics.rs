//! Explain overlapping player roots and the refusal at the deepest save path.

use super::{
    inside, own_folder, parts, real_path, refused, Guarded, Home, System, LEAVES_OWN, PARENT,
    SHAPED,
};
use std::path::PathBuf;

/// The player folders MCI's own folder lies inside (its exception keeps it writable, but the
/// player should know), and why the own folder itself would be refused, in plain words with what
/// to do: a `..` in its path, a path shaped like Steam's or Wine's folders, or (the one cause
/// left) a link at it or above it leading elsewhere.
pub fn own_folder_warnings(home: &Home, never: &[Guarded]) -> Vec<String> {
    let mut out = own_folder_notes(home, never);
    out.extend(own_folder_refusal(home, never));
    out
}

/// The player folders MCI's own folder lies inside (its exception keeps it writable, but the
/// player should know).
pub fn own_folder_notes(home: &Home, never: &[Guarded]) -> Vec<String> {
    let own = own_folder(home);
    let text = parts(&own);
    let real = parts(&real_path(&own));
    let mut out = Vec::new();
    for g in never {
        let root = [parts(&g.root), parts(&real_path(&g.root))];
        if root.iter().any(|r| inside(&text, r) || inside(&real, r)) {
            out.push(format!(
                "MCI's own folder {} lies inside {}, one of your own folders: MCI writes only into its own folder there",
                own.display(),
                g.root.display()
            ));
        }
    }
    out
}

/// The deepest folder play.sh writes into: the game's own save folder inside MCI's own folder
/// (`game/Documents/My Games/FalloutNV/Saves`, where the game finds its saves).
pub fn own_saves_folder(home: &Home) -> PathBuf {
    own_folder(home)
        .join("game")
        .join("Documents")
        .join("My Games")
        .join("FalloutNV")
        .join("Saves")
}

/// Why MCI's own folder may not be written at all, in plain words with the folder's name and
/// what to do (`--find`'s `refused` record: play.sh stops before its first write): checked at
/// the deepest folder written ([`own_saves_folder`]), so a link anywhere along the way counts.
pub fn own_folder_refusal(home: &Home, never: &[Guarded]) -> Option<String> {
    let own = own_folder(home);
    let why = refused(&own_saves_folder(home), never)?;
    {
        let set = match home.system {
            System::Linux => "XDG_DATA_HOME (or HOME)",
            System::MacOs => "HOME",
        };
        let cause = match why {
            PARENT => format!(
                "its path has a `..` in it, which MCI never writes through. Set {set} to a plain full path without `..`"
            ),
            SHAPED => format!(
                "its path lies inside what looks like a Steam library's or a Wine prefix's folders (steamapps/common, steamapps/compatdata or drive_c/users), which MCI never writes into. Set {set} to a folder outside those"
            ),
            LEAVES_OWN => format!(
                "a folder inside it is a link to a place outside it, which MCI never writes through. Make that folder a plain folder (not a link), or set {set} elsewhere"
            ),
            _ => format!(
                "it leads into one of your own folders (it, or a folder above it, is a link to elsewhere). Make it a plain folder, or set {set} elsewhere"
            ),
        };
        Some(format!(
            "MCI's own folder {} cannot be written, so saves will NOT be kept: {cause}",
            own.display()
        ))
    }
}
