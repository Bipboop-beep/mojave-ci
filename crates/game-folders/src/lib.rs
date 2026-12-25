//! The player's game and saves on Linux and macOS, the folders MCI must never write to there,
//! and MCI's own data folder (where its saves, settings and logs go).
//!
//! Everything here is a plain function over a [`Home`] (the home folder and the XDG variables), so
//! the tests run on made-up folder trees on any system. Nothing here writes anything: the stores'
//! files and the game's folders are only read. On Windows the launcher (`crates/nv-launcher`, `play/`
//! `find.rs`) finds the game through the registry instead; only [`nvse_plugin_dlls`] is used
//! there.
//!
//! Where a Linux player's game is (docs: the Linux/macOS census, "Run-time matters"):
//! - Steam for Linux keeps the Windows game in a Steam library:
//!   `<library>/steamapps/common/Fallout New Vegas`, the libraries listed in
//!   `<steam>/steamapps/libraryfolders.vdf` (the newer `"path"` entries and the older flat numbered
//!   ones); Steam itself is in `~/.steam/steam` (usually a link to `~/.local/share/Steam`), in
//!   Flathub's `~/.var/app/com.valvesoftware.Steam/...`, or in the Snap's `~/snap/steam/common/...`.
//! - The game's `Documents\My Games\FalloutNV` (saves, Fallout.ini) is inside a Proton prefix:
//!   `<library>/steamapps/compatdata/<id>/pfx/drive_c/users/steamuser/Documents/My Games/FalloutNV`,
//!   the id 22380 or 22490, or a non-Steam shortcut's own id: every prefix there is looked in.
//! - GOG and Epic copies installed with Heroic, and copies installed with Lutris, are found only
//!   where those programs' own files name the folder, and only when that folder really holds the
//!   game (its `Data/FalloutNV.esm`): no folder name is guessed. Anything else: the player names
//!   the folder. Saves are also looked for in plain Wine's `~/.wine`, Bottles', PlayOnLinux's and
//!   CrossOver's prefixes (macOS: CrossOver's bottles).
//! - macOS: the game was never sold for macOS, so no store installs it there: the player copies a
//!   Windows installation's folder over and names it.
//!
//! Names are matched without case (`Data`, `FalloutNV.esm`, `My Games`), and every candidate is
//! tried: a Windows game copied to a Linux disk keeps whatever case its files had.
//!
//! The guard ([`refused`]): MCI never writes into the player's own folders ([`never_written`]),
//! and never into anything shaped like a Steam library's game or prefix folder or a Wine prefix's
//! users folder, whatever the lists say ([`by_shape`]). MCI's own folder ([`own_folder`]) is the
//! one exception inside any of them, and only as the real folder at its own place (a link there
//! opens nothing up).

use std::path::{Component, Path, PathBuf};

/// Steam's app ids of Fallout: New Vegas (the main one and the one sold in some regions), as the
/// Windows launcher's finder has them.
pub const STEAM_APPS: [u32; 2] = [22380, 22490];

/// The game's master file, which its `Data` folder holds.
pub const MAIN_MASTER: &str = "FalloutNV.esm";

/// Which system's folders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Linux,
    MacOs,
}

impl System {
    /// The system this program was built for (Linux's rules for every system but macOS).
    pub fn this() -> System {
        if cfg!(target_os = "macos") {
            System::MacOs
        } else {
            System::Linux
        }
    }
}

/// The player's home folder and the variables that move folders out of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    pub home: PathBuf,
    /// `XDG_DATA_HOME`, when set to a full path (the XDG rule: a relative one is ignored).
    pub data_home: Option<PathBuf>,
    /// `XDG_CONFIG_HOME`, the same.
    pub config_home: Option<PathBuf>,
    pub system: System,
}

impl Home {
    /// From this process's `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME`; `None` when `HOME` is
    /// not set or not a full path.
    pub fn from_process() -> Option<Home> {
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        Home::new(
            var("HOME")?,
            var("XDG_DATA_HOME"),
            var("XDG_CONFIG_HOME"),
            System::this(),
        )
    }

    /// `None` when `home` is not a full path; an XDG folder that is not one is ignored.
    pub fn new(
        home: PathBuf,
        data_home: Option<PathBuf>,
        config_home: Option<PathBuf>,
        system: System,
    ) -> Option<Home> {
        let full = |p: &PathBuf| p.has_root();
        if !full(&home) {
            return None;
        }
        Some(Home {
            home,
            data_home: data_home.filter(full),
            config_home: config_home.filter(full),
            system,
        })
    }

    /// `$XDG_CONFIG_HOME`, else `~/.config`.
    fn config(&self) -> PathBuf {
        self.config_home
            .clone()
            .unwrap_or_else(|| self.home.join(".config"))
    }

    /// `$XDG_DATA_HOME`, else `~/.local/share`.
    fn data(&self) -> PathBuf {
        self.data_home
            .clone()
            .unwrap_or_else(|| self.home.join(".local").join("share"))
    }
}

/// MCI's own folder: its saves, settings, logs and the game folder it remembers. Linux:
/// `$XDG_DATA_HOME/mojave-ci`, else `~/.local/share/mojave-ci`; macOS: `~/Library/Application Support/mojave-ci`.
pub fn own_folder(home: &Home) -> PathBuf {
    match home.system {
        System::Linux => home.data().join("mojave-ci"),
        System::MacOs => home
            .home
            .join("Library")
            .join("Application Support")
            .join("mojave-ci"),
    }
}

/// Every entry of `dir` named `name` without case: the one of exactly that name first, then the
/// others in name order. Empty when there is none or `dir` can't be read.
pub fn find_children(dir: &Path, name: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return vec![];
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.eq_ignore_ascii_case(name))
        .collect();
    names.sort();
    names.sort_by_key(|n| n != name);
    names.into_iter().map(|n| dir.join(n)).collect()
}

/// The first of [`find_children`].
pub fn find_child(dir: &Path, name: &str) -> Option<PathBuf> {
    find_children(dir, name).into_iter().next()
}

/// Every path `base` joined with `parts` leads to, each part matched without case
/// ([`find_children`]), every candidate followed.
pub fn resolve_all(base: &Path, parts: &[&str]) -> Vec<PathBuf> {
    let mut at = vec![base.to_path_buf()];
    for part in parts {
        at = at.iter().flat_map(|a| find_children(a, part)).collect();
    }
    at
}

/// The first of [`resolve_all`].
pub fn resolve(base: &Path, parts: &[&str]) -> Option<PathBuf> {
    resolve_all(base, parts).into_iter().next()
}

/// Whether `dir` holds the game's master as a file (any case, every candidate).
fn has_master(dir: &Path) -> bool {
    find_children(dir, MAIN_MASTER).iter().any(|f| f.is_file())
}

/// The game's `Data` folder when `folder` is the game's folder or its `Data` (it holds
/// `FalloutNV.esm`, any case): every folder named `Data` without case is tried.
pub fn data_folder(folder: &Path) -> Option<PathBuf> {
    if has_master(folder) {
        return Some(folder.to_path_buf());
    }
    find_children(folder, "Data")
        .into_iter()
        .find(|d| has_master(d))
}

/// The game's folder (the one holding `Data`) for a folder the player named: the game's folder
/// itself, or its `Data`.
pub fn game_folder(named: &Path) -> Option<PathBuf> {
    let data = data_folder(named)?;
    if data == named {
        // `named` is Data itself: its parent is the game's folder.
        data.parent().map(Path::to_path_buf)
    } else {
        Some(named.to_path_buf())
    }
}

mod guard;
mod parsers;
mod report;

use guard::parts;
#[cfg(all(test, unix))]
use guard::LEAVES_OWN;
pub use guard::{
    by_shape, never_written, never_written_from, own_folder_notes, own_folder_refusal,
    own_folder_warnings, own_saves_folder, refused, Guarded,
};
pub use parsers::{json_strings, library_paths, vdf_pairs, vdf_values, yaml_values};
pub use report::{escape, path_bytes, report};

/// `paths` without the ones that lead to a folder already listed (by the real folder: Steam's
/// `~/.steam/steam` is usually a link to `~/.local/share/Steam`), in order.
fn distinct(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    for path in paths {
        let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen.contains(&key) {
            seen.push(key);
            out.push(path);
        }
    }
    out
}

/// Where Steam keeps itself, whether there or not: `~/.steam/steam` and `~/.steam/root`,
/// `~/.local/share/Steam`, the Flathub Steam's and the Snap Steam's.
fn steam_places(home: &Home) -> Vec<PathBuf> {
    let flatpak = home.home.join(".var/app/com.valvesoftware.Steam");
    let snap = home.home.join("snap/steam/common");
    vec![
        home.home.join(".steam/steam"),
        home.home.join(".steam/root"),
        home.home.join(".local/share/Steam"),
        flatpak.join(".local/share/Steam"),
        flatpak.join(".steam/steam"),
        flatpak.join("data/Steam"),
        snap.join(".local/share/Steam"),
        snap.join(".steam/steam"),
    ]
}

/// Whole folders of Steam and of the Wine tools whose prefixes hold Windows games and their saves
/// (guarded whole): Steam's `~/.steam`, Flathub's and the Snap's Steam, plain Wine's `~/.wine`,
/// CrossOver's `~/.cxoffice`, PlayOnLinux's `~/.PlayOnLinux`, Bottles' (its own and Flathub's).
fn whole_folders(home: &Home) -> Vec<PathBuf> {
    [
        ".steam",
        ".var/app/com.valvesoftware.Steam",
        "snap/steam",
        ".wine",
        ".cxoffice",
        ".PlayOnLinux",
        ".var/app/com.usebottles.bottles",
    ]
    .iter()
    .map(|rel| home.home.join(rel))
    .chain([home.data().join("bottles")])
    .collect()
}

/// The `.json` (or other `extension`) files in `dir`, in name order.
fn files_in(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case(extension))
        })
        .collect();
    files.sort();
    files
}

/// The folders in `dir`, in name order.
fn folders_in(dir: &Path) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    folders.sort();
    folders
}

/// Heroic's configuration folders: its own and the Flathub Heroic's.
fn heroic_configs(home: &Home) -> Vec<PathBuf> {
    vec![
        home.config().join("heroic"),
        home.home
            .join(".var/app/com.heroicgameslauncher.hgl/config/heroic"),
    ]
}

/// Lutris's game files (`games/*.yml`) in its own folders and the Flathub Lutris's.
fn lutris_files(home: &Home) -> Vec<PathBuf> {
    let flatpak = home.home.join(".var/app/net.lutris.Lutris");
    [
        home.config().join("lutris/games"),
        home.data().join("lutris/games"),
        flatpak.join("config/lutris/games"),
        flatpak.join("data/lutris/games"),
    ]
    .iter()
    .flat_map(|dir| files_in(dir, "yml"))
    .collect()
}

/// A game folder found, with who installed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// "Steam", "Heroic" or "Lutris".
    pub store: &'static str,
    /// The game's folder (the one holding `Data`).
    pub folder: PathBuf,
}

/// Saves found: the game's `My Games/FalloutNV` folder in a prefix, and whose prefix it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saves {
    /// "Steam (Proton)" or "Wine prefix".
    pub from: &'static str,
    /// The `My Games/FalloutNV` folder (its `Saves` holds the saves).
    pub folder: PathBuf,
}

/// One look at the player's folders: everything the finder and the guard need, each store's files
/// read once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    /// Steam's folders that exist, each once.
    pub steam_roots: Vec<PathBuf>,
    /// Every Steam library that exists, each once (the Steam folders first).
    pub libraries: Vec<PathBuf>,
    /// The game folders found, Steam's first, each once.
    pub games: Vec<Found>,
    /// The game's `My Games/FalloutNV` folders found in prefixes, each once.
    pub saves: Vec<Saves>,
    /// The Wine prefixes Heroic and Lutris name, and the Wine tools' prefixes that exist.
    pub prefixes: Vec<PathBuf>,
    /// The local AppData folders holding the game's plugin list (`FalloutNV/plugins.txt`) that a
    /// mod manager deploys into a prefix ([`prefix_local_appdata`]): Proton's for the game's Steam
    /// ids first, then every other Proton prefix's, then the other prefixes'; each once.
    pub appdata: Vec<PathBuf>,
    /// What could not be read, for the player (a Steam library list that is there but unreadable).
    pub problems: Vec<String>,
}

/// The game's `My Games/FalloutNV` folders inside a Wine prefix: one for each user in
/// `drive_c/users` but `Public`, every case variant tried, those that are folders.
pub fn prefix_saves(prefix: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for users in resolve_all(prefix, &["drive_c", "users"]) {
        for user in folders_in(&users) {
            let public = user
                .file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("public"));
            if public {
                continue;
            }
            out.extend(
                resolve_all(&user, &["Documents", "My Games", "FalloutNV"])
                    .into_iter()
                    .filter(|f| f.is_dir()),
            );
        }
    }
    out
}

/// The local AppData folders inside a Wine prefix that hold the game's plugin list, where a mod
/// manager (Amethyst) deploys it: `drive_c/users/<user>/AppData/Local` for each user but `Public`
/// whose `FalloutNV/plugins.txt` is a file, every case variant tried. Only read: the "mod
/// manager" way to play (`play.sh --mod-manager`) reads the game's plugin list there, and every
/// file the game writes stays in memory.
pub fn prefix_local_appdata(prefix: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for users in resolve_all(prefix, &["drive_c", "users"]) {
        for user in folders_in(&users) {
            let public = user
                .file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("public"));
            if public {
                continue;
            }
            out.extend(
                resolve_all(&user, &["AppData", "Local"])
                    .into_iter()
                    .filter(|local| {
                        resolve_all(local, &["FalloutNV", "plugins.txt"])
                            .iter()
                            .any(|f| f.is_file())
                    }),
            );
        }
    }
    out
}

/// The names of the script extender plugin DLLs in the game's `data` folder (`NVSE/Plugins/*.dll`,
/// any case): MCI has no script extender, so none of them can load. Sorted without case, each
/// once. Only read.
pub fn nvse_plugin_dlls(data: &Path) -> Vec<String> {
    let mut names: Vec<String> = resolve_all(data, &["NVSE", "Plugins"])
        .iter()
        .flat_map(|dir| files_in(dir, "dll"))
        .filter_map(|f| f.file_name().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    names.sort_by_key(|n| n.to_ascii_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names
}

/// Looks at the player's folders once ([`Scan`]). macOS: no store installs the game there, so no
/// game is looked for. Saves and mod managers' plugin lists are read from CrossOver's bottles.
pub fn scan(home: &Home) -> Scan {
    let mut scan = Scan::default();
    if home.system == System::MacOs {
        let bottles = home
            .home
            .join("Library/Application Support/CrossOver/Bottles");
        scan.prefixes = folders_in(&bottles);
        scan.saves = saves_in(&[], &scan.prefixes);
        scan.appdata = appdata_in(scan.prefixes.iter());
        return scan;
    }
    // Steam: its folders, their library lists, the game in each library.
    scan.steam_roots = distinct(
        steam_places(home)
            .into_iter()
            .filter(|p| p.join("steamapps").is_dir())
            .collect(),
    );
    let mut libraries = Vec::new();
    for root in &scan.steam_roots {
        libraries.push(root.clone());
        for file in ["steamapps/libraryfolders.vdf", "config/libraryfolders.vdf"] {
            let path = root.join(file);
            if !path.exists() {
                continue;
            }
            match std::fs::read(&path) {
                Ok(bytes) => libraries.extend(library_paths(&String::from_utf8_lossy(&bytes))),
                Err(e) => scan
                    .problems
                    .push(format!("{} could not be read ({e})", path.display())),
            }
        }
    }
    scan.libraries = distinct(
        libraries
            .into_iter()
            .filter(|l| l.join("steamapps").is_dir())
            .collect(),
    );
    let mut steam = Vec::new();
    for library in &scan.libraries {
        let apps = library.join("steamapps");
        for app in STEAM_APPS {
            if let Ok(text) = std::fs::read_to_string(apps.join(format!("appmanifest_{app}.acf"))) {
                for dir in vdf_values(&text, "installdir") {
                    steam.extend(resolve_all(&apps, &["common", dir.as_str()]));
                }
            }
        }
        steam.extend(resolve_all(&apps, &["common", "Fallout New Vegas"]));
    }
    // Heroic (GOG, Epic) and legendary: every install_path their lists name.
    let mut heroic = Vec::new();
    let mut lists = Vec::new();
    for config in heroic_configs(home) {
        lists.push(config.join("gog_store/installed.json"));
        lists.push(config.join("legendaryConfig/legendary/installed.json"));
    }
    lists.push(home.config().join("legendary/installed.json"));
    for list in lists {
        if let Ok(text) = std::fs::read_to_string(&list) {
            heroic.extend(
                json_strings(&text, "install_path")
                    .into_iter()
                    .map(PathBuf::from),
            );
        }
    }
    // Lutris: each game file's exe (a relative one under its game_path) and game_path.
    let mut lutris = Vec::new();
    let mut named_prefixes = Vec::new();
    for file in lutris_files(home) {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let game_path = yaml_values(&text, "game_path")
            .into_iter()
            .map(PathBuf::from)
            .find(|p| p.has_root());
        for exe in yaml_values(&text, "exe") {
            let exe = PathBuf::from(exe);
            let exe = match (&game_path, exe.has_root()) {
                (_, true) => exe,
                (Some(base), false) => base.join(exe),
                (None, false) => continue,
            };
            lutris.extend(exe.parent().map(Path::to_path_buf));
        }
        lutris.extend(game_path);
        named_prefixes.extend(yaml_values(&text, "prefix").into_iter().map(PathBuf::from));
    }
    for config in heroic_configs(home) {
        for file in files_in(&config.join("GamesConfig"), "json") {
            if let Ok(text) = std::fs::read_to_string(&file) {
                named_prefixes.extend(
                    json_strings(&text, "winePrefix")
                        .into_iter()
                        .map(PathBuf::from),
                );
            }
        }
    }
    let mut seen = Vec::new();
    for (store, folders) in [("Steam", steam), ("Heroic", heroic), ("Lutris", lutris)] {
        for folder in folders {
            if !folder.has_root() || data_folder(&folder).is_none() {
                continue;
            }
            let key = std::fs::canonicalize(&folder).unwrap_or_else(|_| folder.clone());
            if !seen.contains(&key) {
                seen.push(key);
                scan.games.push(Found { store, folder });
            }
        }
    }
    // Prefixes: every Proton prefix in every library (the game's ids and non-Steam shortcuts'),
    // the ones Heroic and Lutris name, and the Wine tools' own.
    let proton: Vec<PathBuf> = scan
        .libraries
        .iter()
        .flat_map(|l| folders_in(&l.join("steamapps/compatdata")))
        .map(|id| id.join("pfx"))
        .collect();
    let mut prefixes: Vec<PathBuf> = named_prefixes
        .into_iter()
        .filter(|p| p.has_root())
        .collect();
    prefixes.push(home.home.join(".wine"));
    prefixes.extend(folders_in(&home.home.join(".cxoffice")));
    prefixes.extend(folders_in(&home.home.join(".PlayOnLinux/wineprefix")));
    prefixes.extend(folders_in(&home.data().join("bottles/bottles")));
    prefixes.extend(folders_in(
        &home
            .home
            .join(".var/app/com.usebottles.bottles/data/bottles/bottles"),
    ));
    scan.prefixes = prefixes;
    scan.saves = saves_in(&proton, &scan.prefixes);
    // A mod manager's plugin list: in the game's own Proton prefixes first.
    let game_ids: Vec<PathBuf> = scan
        .libraries
        .iter()
        .flat_map(|l| {
            STEAM_APPS
                .iter()
                .map(move |id| l.join(format!("steamapps/compatdata/{id}/pfx")))
        })
        .collect();
    scan.appdata = appdata_in(game_ids.iter().chain(&proton).chain(&scan.prefixes));
    scan
}

/// Local AppData folders containing the plugin list, in prefix order, each reported once.
fn appdata_in<'a>(prefixes: impl Iterator<Item = &'a PathBuf>) -> Vec<PathBuf> {
    distinct(prefixes.flat_map(|p| prefix_local_appdata(p)).collect())
}

/// The saves folders in Proton's prefixes (`proton`) and the other prefixes, each once.
fn saves_in(proton: &[PathBuf], others: &[PathBuf]) -> Vec<Saves> {
    let mut out: Vec<Saves> = Vec::new();
    let mut seen = Vec::new();
    let sources = proton
        .iter()
        .map(|p| ("Steam (Proton)", p))
        .chain(others.iter().map(|p| ("Wine prefix", p)));
    for (from, prefix) in sources {
        for folder in prefix_saves(prefix) {
            let key = std::fs::canonicalize(&folder).unwrap_or_else(|_| folder.clone());
            if !seen.contains(&key) {
                seen.push(key);
                out.push(Saves { from, folder });
            }
        }
    }
    out
}

/// Every game folder found ([`scan`]).
pub fn games(home: &Home) -> Vec<Found> {
    scan(home).games
}

/// Every saves folder found ([`scan`]). Only read, never written: MCI offers to COPY the saves
/// out of them on the player's yes (the maintainer, 2026-11-15: "Yes, copy only").
pub fn save_folders(home: &Home) -> Vec<Saves> {
    scan(home).saves
}

/// Every Steam library that exists ([`scan`]).
pub fn steam_libraries(home: &Home) -> Vec<PathBuf> {
    scan(home).libraries
}

/// Steam's folders that exist ([`scan`]).
pub fn steam_roots(home: &Home) -> Vec<PathBuf> {
    scan(home).steam_roots
}

/// The XDG Documents folder from `user-dirs.dirs` (`XDG_DOCUMENTS_DIR="$HOME/..."` or a full
/// path), when it names one. One that is the home folder itself or `/` is xdg-user-dirs' way of
/// saying there is no Documents folder: `None`.
pub fn xdg_documents(home: &Home) -> Option<PathBuf> {
    let text = std::fs::read_to_string(home.config().join("user-dirs.dirs")).ok()?;
    let line = text
        .lines()
        .map(str::trim)
        .find_map(|l| l.strip_prefix("XDG_DOCUMENTS_DIR="))?;
    let value = line.trim().trim_matches('"');
    let path = if let Some(rest) = value.strip_prefix("$HOME") {
        let rest = rest.trim_start_matches('/');
        if rest.is_empty() {
            return None;
        }
        home.home.join(rest)
    } else {
        PathBuf::from(value)
    };
    let off = parts(&path).is_empty()
        || parts(&path) == parts(&home.home)
        || path.components().all(|c| matches!(c, Component::RootDir));
    (path.has_root() && !off).then_some(path)
}

#[cfg(test)]
mod tests;
