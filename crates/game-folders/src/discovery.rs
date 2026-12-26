//! Search a home for games, saves and plugin lists, keeping the first source for each path.

use super::{
    data_folder, files_in, json_strings, library_paths, resolve_all, steam_places, vdf_values,
    yaml_values, Found, Home, Saves, Scan, System, STEAM_APPS,
};
use std::path::{Path, PathBuf};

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
