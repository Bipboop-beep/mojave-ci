//! The write guard: folders nv-rs must never write into and its own-folder exception.

use std::path::{Component, Path, PathBuf};

use crate::{
    escape, own_folder, path_bytes, scan, steam_places, whole_folders, xdg_documents, Home, Scan,
    System,
};

/// A folder nv-rs never writes into, but for nv-rs's own folder when it lies inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guarded {
    pub root: PathBuf,
    /// nv-rs's own folder ([`own_folder`]): taken only as the real folder at its own place.
    pub except: Option<PathBuf>,
    /// Whose rule names the exception: on Linux its names must match exactly (`NV-RS` is another
    /// folder there); macOS's disks ignore case, so there they are compared without it. The
    /// guarded folder itself is compared without case on both (refusing more, never less).
    pub system: System,
}

/// The player's own folders, which nv-rs never writes into (saves, settings, anything), each with
/// nv-rs's own folder as its one exception: what Documents and AppData are on Windows. Linux:
/// `~/Documents` and the XDG Documents folder; Steam's and the Wine tools' whole folders
/// ([`whole_folders`]), every Steam folder and library (the game, Proton's prefixes with the
/// player's Proton saves), every game folder, prefix and saves folder found. macOS: `~/Documents`
/// and `~/Library` (CrossOver's bottles and their saves found too). On macOS a prefix outside
/// `~/Library` (plain Wine's `~/.wine`, a Game Porting Toolkit or Homebrew Wine prefix, Heroic's
/// `~/Games/Heroic/Prefixes`) is not named: it is left to the `drive_c/users` shape ([`by_shape`],
/// which refuses every prefix's users folder, where the saves are). The game folder the port was
/// started with is guarded by the host whether this finds it or not (`host::save_out::prepare`).
pub fn never_written(home: &Home) -> Vec<Guarded> {
    never_written_from(home, &scan(home))
}

/// [`never_written`] from a [`scan`] already made.
pub fn never_written_from(home: &Home, scan: &Scan) -> Vec<Guarded> {
    let mut roots = vec![home.home.join("Documents")];
    match home.system {
        System::MacOs => roots.push(home.home.join("Library")),
        System::Linux => {
            roots.extend(xdg_documents(home));
            roots.extend(whole_folders(home));
            roots.extend(steam_places(home));
            roots.extend(scan.libraries.iter().cloned());
            roots.extend(scan.games.iter().map(|f| f.folder.clone()));
        }
    }
    roots.extend(scan.saves.iter().map(|s| s.folder.clone()));
    roots.extend(scan.prefixes.iter().cloned());
    let own = own_folder(home);
    roots
        .into_iter()
        .map(|root| Guarded {
            root,
            except: Some(own.clone()),
            system: home.system,
        })
        .collect()
}

/// The path the system really means: links resolved, a part that does not exist yet kept after
/// the real path of the longest part that does.
fn real_path(path: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut at = path.to_path_buf();
    loop {
        if let Ok(real) = std::fs::canonicalize(&at) {
            let mut out = real;
            for part in rest.iter().rev() {
                out.push(part);
            }
            return out;
        }
        match (at.file_name().map(|n| n.to_owned()), at.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                at = parent.to_path_buf();
            }
            _ => return path.to_path_buf(),
        }
    }
}

/// `path`'s parts, each without case (macOS's disks compare names without case; on Linux this
/// refuses a little more than it must, never less), the Windows verbatim prefix (`\\?\`, which
/// canonicalize gives there) left out.
pub(crate) fn parts(path: &Path) -> Vec<String> {
    path.components()
        .filter(|c| !matches!(c, Component::CurDir))
        .map(|c| match c {
            Component::Prefix(p) => match p.kind() {
                std::path::Prefix::VerbatimDisk(d) | std::path::Prefix::Disk(d) => {
                    format!("{}:", (d as char).to_ascii_lowercase())
                }
                _ => c.as_os_str().to_string_lossy().to_lowercase(),
            },
            _ => c.as_os_str().to_string_lossy().to_lowercase(),
        })
        .collect()
}

/// Whether `inner` is `outer` or lies inside it, by their parts.
fn inside(inner: &[String], outer: &[String]) -> bool {
    !outer.is_empty() && inner.len() >= outer.len() && inner[..outer.len()] == *outer
}

/// Whether `parts` (without case) hold a Steam library's game or prefix folder
/// (`steamapps/common`, `steamapps/compatdata`) or a Wine prefix's users folder (`drive_c/users`):
/// refused whatever the lists say, so a library or prefix nobody listed is guarded too.
pub fn by_shape(parts: &[String]) -> bool {
    parts.windows(2).any(|pair| {
        matches!(
            (pair[0].as_str(), pair[1].as_str()),
            ("steamapps", "common") | ("steamapps", "compatdata") | ("drive_c", "users")
        )
    })
}

/// `path`'s parts exactly as named (each part's bytes, [`escape`]d so that no two names give the
/// same text): Linux's rule, where names differing only in case are different folders.
/// (A Windows drive, met only when the tests run there, is [`parts`]'s.)
fn exact_parts(path: &Path) -> Vec<String> {
    path.components()
        .filter(|c| !matches!(c, Component::CurDir))
        .map(|c| match c {
            Component::Prefix(_) => parts(Path::new(c.as_os_str())).concat(),
            _ => escape(&path_bytes(Path::new(c.as_os_str()))),
        })
        .collect()
}

/// Whether the place (`dir`, really `real_dir`) lies inside nv-rs's own folder `own` as the real
/// folder at its own place: `own`'s real path must be its parent's real path plus its own name (a
/// link AT the own folder opens nothing up), and the place must be inside it both by text and by
/// where it leads (a link inside it to elsewhere is not inside it). Names compared by `system`'s
/// rule: exactly on Linux, without case on macOS.
fn excepted(dir: &Path, real_dir: &Path, own: &Path, system: System) -> bool {
    let (Some(parent), Some(name)) = (own.parent(), own.file_name()) else {
        return false;
    };
    let key = match system {
        System::Linux => exact_parts,
        System::MacOs => parts,
    };
    let own_real = key(&real_path(own));
    own_real == key(&real_path(parent).join(name))
        && inside(&key(dir), &key(own))
        && inside(&key(real_dir), &own_real)
}

/// Why nv-rs may not write into `dir` (Linux and macOS): it is not a full path, it has a `..`, its
/// parts are shaped like a Steam library's or a Wine prefix's ([`by_shape`]), or it lies inside one
/// of `never` ([`never_written`]) but not inside that one's exception, by its text or by the real
/// path it leads to (a link doesn't get round this), parts compared without case; or it lies
/// inside nv-rs's own folder (an exception's) by its text but leads out of it ([`leaves_own`]).
pub fn refused(dir: &Path, never: &[Guarded]) -> Option<&'static str> {
    if !dir.has_root() {
        return Some("not a full path");
    }
    if dir.components().any(|c| matches!(c, Component::ParentDir)) {
        return Some(PARENT);
    }
    let real_dir = real_path(dir);
    let text = parts(dir);
    let real = parts(&real_dir);
    if by_shape(&text) || by_shape(&real) {
        return Some(SHAPED);
    }
    for guarded in never {
        let roots = [parts(&guarded.root), parts(&real_path(&guarded.root))];
        if !roots.iter().any(|r| inside(&text, r) || inside(&real, r)) {
            continue;
        }
        if let Some(own) = &guarded.except {
            if excepted(dir, &real_dir, own, guarded.system) {
                continue;
            }
        }
        return Some("inside the player's own folders");
    }
    // Review of #630 (round 5): a place inside nv-rs's own folder by its text must stay inside it
    // by where it leads. A link in there to a place no list names (a mounted Windows partition's
    // `Users/<name>/Documents/My Games/FalloutNV`, another disk's saves) is refused too: nv-rs
    // never makes a link in its own folder (play.sh refuses any it finds), so ordinary play never
    // meets this. This rule compares the place with where the own folder leads, so a link AT the
    // own folder (moved to another disk) passes it; but only on Linux is such a folder written:
    // on macOS the own folder lies inside ~/Library, whose exception takes only the real folder at
    // its own place ([`excepted`]), and play.sh refuses a link there on both systems.
    for guarded in never {
        if let Some(own) = &guarded.except {
            if leaves_own(dir, &real_dir, own, guarded.system) {
                return Some(LEAVES_OWN);
            }
        }
    }
    None
}

/// Whether `dir` lies inside nv-rs's own folder `own` by its text but its real path `real_dir`
/// leads out of `own`'s real path. Names compared by `system`'s rule, as [`excepted`] does.
/// A link AT `dir`'s own name that does not lead to a folder is not followed: the host never
/// writes or deletes through one (a write removes it and makes a new file, the rename replaces
/// it, a delete leaves it), so only where its folder leads counts. A link to a folder is followed.
/// This exception covers only this own-folder rule: a link at a save's name that leads into a
/// LISTED player folder still blocks that save's copy (the listed folders' rule), deliberately.
fn leaves_own(dir: &Path, real_dir: &Path, own: &Path, system: System) -> bool {
    let key = match system {
        System::Linux => exact_parts,
        System::MacOs => parts,
    };
    let file_link =
        std::fs::symlink_metadata(dir).is_ok_and(|m| m.file_type().is_symlink()) && !dir.is_dir();
    let real = match (file_link, dir.parent(), dir.file_name()) {
        (true, Some(parent), Some(name)) => real_path(parent).join(name),
        _ => real_dir.to_path_buf(),
    };
    inside(&key(dir), &key(own)) && !inside(&key(&real), &key(&real_path(own)))
}

/// [`refused`]'s reason for a place in nv-rs's own folder that a link leads out of it.
pub(crate) const LEAVES_OWN: &str = "a link inside nv-rs's own folder leads out of it";

/// [`refused`]'s reason for a path with a `..` in it.
const PARENT: &str = "a `..` in the path";

/// [`refused`]'s reason for a path shaped like a Steam library's or a Wine prefix's folders.
const SHAPED: &str = "inside a Steam library's or a Wine prefix's folders";

/// The player folders nv-rs's own folder lies inside (its exception keeps it writable, but the
/// player should know), and why the own folder itself would be refused, in plain words with what
/// to do: a `..` in its path, a path shaped like Steam's or Wine's folders, or (the one cause
/// left) a link at it or above it leading elsewhere.
pub fn own_folder_warnings(home: &Home, never: &[Guarded]) -> Vec<String> {
    let mut out = own_folder_notes(home, never);
    out.extend(own_folder_refusal(home, never));
    out
}

/// The player folders nv-rs's own folder lies inside (its exception keeps it writable, but the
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
                "nv-rs's own folder {} lies inside {}, one of your own folders: nv-rs writes only into its own folder there",
                own.display(),
                g.root.display()
            ));
        }
    }
    out
}

/// The deepest folder play.sh writes into: the game's own save folder inside nv-rs's own folder
/// (`game/Documents/My Games/FalloutNV/Saves`, where the game finds its saves).
pub fn own_saves_folder(home: &Home) -> PathBuf {
    own_folder(home)
        .join("game")
        .join("Documents")
        .join("My Games")
        .join("FalloutNV")
        .join("Saves")
}

/// Why nv-rs's own folder may not be written at all, in plain words with the folder's name and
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
                "its path has a `..` in it, which nv-rs never writes through. Set {set} to a plain full path without `..`"
            ),
            SHAPED => format!(
                "its path lies inside what looks like a Steam library's or a Wine prefix's folders (steamapps/common, steamapps/compatdata or drive_c/users), which nv-rs never writes into. Set {set} to a folder outside those"
            ),
            LEAVES_OWN => format!(
                "a folder inside it is a link to a place outside it, which nv-rs never writes through. Make that folder a plain folder (not a link), or set {set} elsewhere"
            ),
            _ => format!(
                "it leads into one of your own folders (it, or a folder above it, is a link to elsewhere). Make it a plain folder, or set {set} elsewhere"
            ),
        };
        Some(format!(
            "nv-rs's own folder {} cannot be written, so saves will NOT be kept: {cause}",
            own.display()
        ))
    }
}
