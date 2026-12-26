//! What the launcher reads from the player's installed game to look like its terminal: files from
//! the game's Data folder (a loose file first, then the archive that holds it, as the game's own
//! file finder prefers loose files), the terminal's settings strings from the player's
//! `FalloutNV.exe`, and the terminal colour from the game's INI. Everything is only read; nothing
//! of the game is copied anywhere.
use std::path::{Path, PathBuf};

/// The player's installed game, found or named.
pub struct Game {
    pub folder: PathBuf,
    pub data: PathBuf,
}

impl Game {
    /// The game at `folder` (its installation folder, the one holding Data and FalloutNV.exe).
    pub fn at(folder: &Path) -> Option<Game> {
        let data = child(folder, "Data")?;
        child(&data, "FalloutNV.esm")?;
        Some(Game {
            folder: folder.to_path_buf(),
            data,
        })
    }

    /// The bytes of `path` (a Data-relative path such as `textures\fonts\x.fnt`): the loose file
    /// when there is one, else from `archive` (a file name in Data).
    pub fn read(&self, path: &str, archive: &str) -> Option<Vec<u8>> {
        self.loose(path).or_else(|| {
            let bsa = bsa::Archive::open(child(&self.data, archive)?).ok()?;
            let entry = bsa.find(path)?;
            bsa.read(entry).ok()
        })
    }

    /// [`Game::read`] with the archive already open (`archive`; None: loose files only).
    pub fn read_in(&self, path: &str, archive: Option<&bsa::Archive>) -> Option<Vec<u8>> {
        self.loose(path).or_else(|| {
            let bsa = archive?;
            bsa.read(bsa.find(path)?).ok()
        })
    }

    /// The files of the Data folder `folder` (a Data-relative path) whose names end in `ext`
    /// (lower case), as Data-relative paths: the loose ones first (by name), then the archive's
    /// that are not loose (in its order). The game's own list is its file finder's
    /// (`FileFinder::BuildFileList`); which file is picked is random either way.
    pub fn list(&self, folder: &str, ext: &str, archive: Option<&bsa::Archive>) -> Vec<String> {
        let folder = bsa::normalize_path(folder)
            .trim_end_matches('\\')
            .to_string();
        let mut names: Vec<String> = Vec::new();
        let mut at = Some(self.data.clone());
        for part in folder.split('\\').filter(|p| !p.is_empty()) {
            at = at.and_then(|a| child(&a, part));
        }
        if let Some(entries) = at.and_then(|dir| std::fs::read_dir(dir).ok()) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                if name.ends_with(ext) && e.path().is_file() {
                    names.push(name);
                }
            }
        }
        names.sort();
        if let Some(bsa) = archive {
            if let Some(f) = bsa.folders().iter().find(|f| f.name == folder) {
                for e in &bsa.files()[f.files.clone()] {
                    if e.name.ends_with(ext) && !names.contains(&e.name) {
                        names.push(e.name.clone());
                    }
                }
            }
        }
        names
            .into_iter()
            .map(|n| format!("{folder}\\{n}"))
            .collect()
    }

    fn loose(&self, path: &str) -> Option<Vec<u8>> {
        let mut at = self.data.clone();
        for part in path.split(['\\', '/']) {
            at = child(&at, part)?;
        }
        std::fs::read(&at).ok()
    }

    /// The terminal colour (`[Interface] iSystemColorTerminalRed`, `Green`, `Blue`): the first
    /// of `inis` (the profile's own files, then the game's `Fallout_default.ini`) that has all
    /// three.
    pub fn terminal_colour(&self, inis: &[PathBuf]) -> Option<[u8; 3]> {
        let default = child(&self.folder, "Fallout_default.ini");
        for path in inis.iter().cloned().chain(default) {
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let text: String = bytes.iter().map(|&b| b as char).collect();
            let get = |key: &str| -> Option<u8> {
                game_profile::settings::ini_value(&text, "Interface", key)?
                    .trim()
                    .parse::<u8>()
                    .ok()
            };
            if let (Some(r), Some(g), Some(b)) = (
                get("iSystemColorTerminalRed"),
                get("iSystemColorTerminalGreen"),
                get("iSystemColorTerminalBlue"),
            ) {
                return Some([r, g, b]);
            }
        }
        None
    }
}

/// `dir`'s entry named `name`, any case (the exact name first): the game's folders are read on
/// systems whose names have case.
pub fn child(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if exact.exists() {
        return Some(exact);
    }
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        e.file_name()
            .to_string_lossy()
            .eq_ignore_ascii_case(name)
            .then(|| e.path())
    })
}

mod exe_text;

#[test]
fn the_terminal_reads_quoted_colours() {
    let folder = std::env::temp_dir().join(format!("nv-colour-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let game = Game {
        data: folder.join("Data"),
        folder,
    };
    let ini = game.folder.join("Fallout.ini");
    std::fs::write(
        &ini,
        "[Interface]\niSystemColorTerminalRed=\"128\"\niSystemColorTerminalGreen='42'\niSystemColorTerminalBlue=0\n",
    )
    .unwrap();
    assert_eq!(game.terminal_colour(&[ini]), Some([128, 42, 0]));
    std::fs::remove_dir_all(game.folder).unwrap();
}
