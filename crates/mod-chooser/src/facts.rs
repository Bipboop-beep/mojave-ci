//! Reading the game's Data folder, installed mods, and loose archives for FOMOD conditions.

use std::io::Read;
use std::path::{Path, PathBuf};

use fomod::config::FileState;
use fomod::install::Facts;
use mod_install::installs::{self, Record};

use crate::disk::full_path;
use crate::{Places, GAME_VERSION, MAX_FACT_DEPTH, MAX_FACT_FILES, MAX_RECORD};

/// The archives waiting in the loose folder (its top level, told by their first bytes; RAR too,
/// to say it can't be read), by name.
pub(crate) fn waiting(loose: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(loose) else {
        return vec![];
    };
    let mut out: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.path())
        .filter(|p| is_archive(p))
        .collect();
    out.sort();
    out
}

/// Whether the file at `path` is an archive, by its first bytes.
pub(crate) fn is_archive(path: &Path) -> bool {
    let mut head = [0u8; 8];
    let read = std::fs::File::open(path)
        .and_then(|f| {
            let mut got = 0;
            let mut f = f.take(head.len() as u64);
            loop {
                match f.read(&mut head[got..])? {
                    0 => return Ok(got),
                    n => got += n,
                }
                if got == head.len() {
                    return Ok(got);
                }
            }
        })
        .unwrap_or(0);
    !matches!(
        mod_archive::format_of(&head[..read]),
        mod_archive::Format::Unknown
    )
}

/// An installed mod's record (empty when it can't be read).
pub(crate) fn read_record(folder: &Path) -> Record {
    let mut text = String::new();
    if let Ok(file) = std::fs::File::open(folder.join(mod_install::RECORD)) {
        let _ = file.take(MAX_RECORD).read_to_string(&mut text);
    }
    Record::parse(&text)
}

/// "a folder could not be read (why):" and its full path on a line of its own.
fn unreadable(folder: &Path, e: &std::io::Error) -> String {
    format!(
        "a folder could not be read ({e}):\n{}",
        full_path(folder).display()
    )
}

/// Files and plugin states for the installers' questions, in the order the first match wins.
pub(crate) fn facts(places: &Places) -> Result<Facts, String> {
    facts_with(places, MAX_FACT_FILES, MAX_FACT_DEPTH)
}

/// Each folder has its own limits. Stop if any folder is unreadable or over a limit.
pub(crate) fn facts_with(
    places: &Places,
    max_files: usize,
    max_depth: usize,
) -> Result<Facts, String> {
    use mod_install::overlay::OFFICIAL;
    use FileState::{Active, Inactive};
    let mut plugins = Vec::new();
    let list = game_folders::find_child(&places.loose, "plugins.txt")
        .and_then(|p| std::fs::read(p).ok())
        .map(|b| String::from_utf8_lossy(&b).into_owned());
    let names: Option<std::collections::HashSet<_>> =
        list.map(|s| s.lines().map(|l| l.trim().to_lowercase()).collect());
    let mut walk = |root: &Path, layer: bool| -> Result<(), String> {
        let mut files = 0usize;
        let mut stack = vec![(root.to_path_buf(), String::new(), 0usize)];
        while let Some((dir, relative, depth)) = stack.pop() {
            let entries = match std::fs::read_dir(&dir) {
                Ok(e) => e,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && depth == 0 => continue,
                Err(e) => return Err(unreadable(&dir, &e)),
            };
            for entry in entries {
                let entry = entry.map_err(|e| unreadable(&dir, &e))?;
                files += 1;
                if files > max_files {
                    return Err(format!(
                        "a folder holds more than {max_files} files, more than the installer reads:\n{}",
                        full_path(root).display()
                    ));
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                let path = format!("{relative}{name}");
                let kind = entry
                    .file_type()
                    .map_err(|e| unreadable(&entry.path(), &e))?;
                let top = relative.is_empty();
                if layer
                    && top
                    && (mod_install::overlay::left_out(&name, kind.is_dir())
                        || (kind.is_file() && is_archive(&entry.path())))
                {
                    continue;
                }
                if kind.is_dir() {
                    if depth >= max_depth {
                        return Err(format!(
                            "a folder is more than {max_depth} folders deep, deeper than the installer reads:\n{}",
                            full_path(&entry.path()).display()
                        ));
                    }
                    stack.push((entry.path(), format!("{path}/"), depth + 1));
                } else if kind.is_file() {
                    let n = name.to_lowercase();
                    let state = match &names {
                        _ if !top || (!n.ends_with(".esp") && !n.ends_with(".esm")) => Active,
                        _ if n == "falloutnv.esm" || (layer && root != places.loose) => Active,
                        Some(set) if set.contains(&n) => Active,
                        None if layer || OFFICIAL.iter().any(|m| n.eq_ignore_ascii_case(m)) => {
                            Active
                        }
                        _ => Inactive,
                    };
                    plugins.push((path, state));
                }
            }
        }
        Ok(())
    };
    let installed = installs::installed(&places.installs)
        .map_err(|e| format!("the installed mods could not be read: {e}"))?;
    for mod_folder in installed {
        walk(&mod_folder.folder, true)?;
    }
    walk(&places.loose, true)?;
    if let Some(data) = mod_install::overlay::game_data(&places.game) {
        walk(&data, false)?;
    }
    Ok(Facts {
        plugins,
        game_version: Some(GAME_VERSION.to_owned()),
        extenders: places.extenders.clone(),
    })
}

/// Why the chooser must not start: the installs or the mods folder inside the game's folder, or
/// the game's folder inside one of them (through a link too); `None` when they are apart.
pub(crate) fn inside_game(places: &Places) -> Option<String> {
    use mod_install::fsops::real;
    let game = match real(&places.game) {
        Ok(g) => g,
        Err(e) => {
            return Some(format!(
                "The game's folder could not be read ({e}):\n{}",
                full_path(&places.game).display()
            ))
        }
    };
    for (what, folder) in [
        ("The mod installs folder", &places.installs),
        ("The mods folder", &places.loose),
    ] {
        let place = match real(folder) {
            Ok(p) => p,
            Err(e) => {
                return Some(format!(
                    "{what} could not be read ({e}):\n{}",
                    full_path(folder).display()
                ))
            }
        };
        if place.starts_with(&game) || game.starts_with(&place) {
            return Some(format!(
                "{what} is inside the game's folder, or leads there through a link:\n{}\nMCI never changes the game's folder, so it can't install mods there. Keep the MCI folder (and its mods folder) outside the game's folder, then start this again.",
                full_path(folder).display()
            ));
        }
    }
    None
}
