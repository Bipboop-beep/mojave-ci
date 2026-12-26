//! Which paths MCI may write to, given player folders, exceptions and links.

use super::{vdf_library, Scratch};
use crate::{never_written, own_folder, own_folder_warnings, refused, xdg_documents, Home, System};
#[cfg(unix)]
use crate::{own_folder_refusal, LEAVES_OWN};
use std::path::{Path, PathBuf};

#[test]
fn refusal_checks_the_root_before_parents_and_parents_before_shape() {
    let s = Scratch::new("refusal-order");
    let relative = Path::new("steamapps/common/../game");
    assert_eq!(refused(relative, &[]), Some("not a full path"));
    assert_eq!(
        refused(&s.0.join(relative), &[]),
        Some("a `..` in the path")
    );
    assert_eq!(
        refused(&s.0.join("steamapps/common/game"), &[]),
        Some("inside a Steam library's or a Wine prefix's folders")
    );
}

#[test]
fn the_players_folders_are_refused_and_the_own_folder_taken_on_linux() {
    let s = Scratch::new("guard-linux");
    let home = s.home(System::Linux);
    let lib2 = s.dir("mnt/SteamLibrary");
    s.dir("mnt/SteamLibrary/steamapps");
    s.file(
        "home/.local/share/Steam/steamapps/libraryfolders.vdf",
        &vdf_library(&lib2),
    );
    let game = s.game(
        "mnt/SteamLibrary/steamapps/common/Fallout New Vegas",
        "Data",
        "FalloutNV.esm",
    );
    s.file(
        "home/.config/user-dirs.dirs",
        "XDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\n",
    );
    let never = never_written(&home);
    let h = s.0.join("home");
    for dir in [
        h.join("Documents/My Games/FalloutNV/Saves"),
        h.join("DOCUMENTS"),
        h.join("Dokumente/x"),
        h.join(".steam/steam/steamapps/compatdata/22380/pfx/drive_c"),
        h.join(".local/share/Steam/userdata"),
        h.join(".var/app/com.valvesoftware.Steam/data"),
        lib2.join("steamapps/compatdata/22380/pfx/drive_c/users/steamuser/Documents"),
        game.join("Data"),
        PathBuf::from("relative/saves"),
        h.join("x/../Documents"),
    ] {
        assert!(refused(&dir, &never).is_some(), "{}", dir.display());
    }
    for dir in [
        own_folder(&home).join("Saves"),
        h.join("DocumentsScratch"),
        h.join("Games/mojave-ci"),
        s.0.join("mnt/other"),
    ] {
        assert_eq!(refused(&dir, &never), None, "{}", dir.display());
    }
}

#[test]
fn the_players_folders_are_refused_and_the_own_folder_taken_on_macos() {
    let s = Scratch::new("guard-mac");
    let home = s.home(System::MacOs);
    let never = never_written(&home);
    let h = s.0.join("home");
    for dir in [
        h.join("Documents/My Games/FalloutNV"),
        h.join("Library/Preferences"),
        h.join("library/application support/CrossOver/Bottles"),
        h.join("Library/Application Support/mojave-ci-other"),
    ] {
        assert!(refused(&dir, &never).is_some(), "{}", dir.display());
    }
    for dir in [
        own_folder(&home),
        own_folder(&home).join("Saves"),
        h.join("Library/Application Support/MOJAVE-CI/Saves"),
        h.join("Games/FalloutNV"),
    ] {
        assert_eq!(refused(&dir, &never), None, "{}", dir.display());
    }
}

/// A link that leads into the player's folders is refused by where it leads.
#[cfg(unix)]
#[test]
fn a_link_into_the_players_folders_is_refused() {
    let s = Scratch::new("guard-link");
    let home = s.home(System::Linux);
    let documents = s.dir("home/Documents");
    std::os::unix::fs::symlink(&documents, s.0.join("innocent")).unwrap();
    let never = never_written(&home);
    assert!(refused(&s.0.join("innocent/Saves"), &never).is_some());
    assert_eq!(refused(&s.0.join("elsewhere"), &never), None);
}

/// Review of #630: MCI's own folder is never taken away by a broad player folder: an XDG
/// Documents folder that is the home folder ("$HOME/", xdg-user-dirs' "none"), XDG_DATA_HOME inside
/// the Flathub Steam's folder, a Lutris prefix that holds the own folder.
#[test]
fn the_own_folder_stays_writable_inside_broad_player_folders() {
    let s = Scratch::new("own-broad");
    let h = s.0.join("home");
    s.file(
        "home/.config/user-dirs.dirs",
        "XDG_DOCUMENTS_DIR=\"$HOME/\"\n",
    );
    let home = s.home(System::Linux);
    assert_eq!(xdg_documents(&home), None);
    let never = never_written(&home);
    assert_eq!(refused(&own_folder(&home).join("Saves"), &never), None);
    assert!(refused(&h.join("Documents/x"), &never).is_some());
    // Started from the Flathub Steam: XDG_DATA_HOME inside its folder.
    let flatpak = Home::new(
        h.clone(),
        Some(h.join(".var/app/com.valvesoftware.Steam/data")),
        None,
        System::Linux,
    )
    .unwrap();
    let never = never_written(&flatpak);
    assert_eq!(refused(&own_folder(&flatpak).join("Saves"), &never), None);
    // Review of #630 (round 2): on Linux names that differ in case are other folders, so the
    // exception is the own folder named exactly.
    for other in ["MOJAVE-CI/Saves", "Mojave-Ci/Saves"] {
        let dir = h.join(".var/app/com.valvesoftware.Steam/data").join(other);
        assert!(refused(&dir, &never).is_some(), "{}", dir.display());
    }
    assert!(refused(
        &h.join(".var/app/com.valvesoftware.Steam/data/Steam"),
        &never
    )
    .is_some());
    assert!(!own_folder_warnings(&flatpak, &never).is_empty());
    // A Lutris prefix that is the whole data folder.
    s.file(
        "home/.local/share/lutris/games/x.yml",
        &format!("game:\n  prefix: {}\n", h.join(".local/share").display()),
    );
    let home = s.home(System::Linux);
    let never = never_written(&home);
    assert_eq!(refused(&own_folder(&home).join("Saves"), &never), None);
    assert!(refused(&h.join(".local/share/other"), &never).is_some());
    // A prefix trick is not the own folder.
    assert!(refused(&h.join(".local/share/mojave-ci-other"), &never).is_some());
}

/// A link AT MCI's own folder opens nothing up: on macOS a link from it to ~/Library leaves
/// ~/Library refused; a link planted inside it to a player folder is refused by where it leads.
#[cfg(unix)]
#[test]
fn a_link_at_or_inside_the_own_folder_opens_nothing() {
    let s = Scratch::new("own-link");
    let home = s.home(System::MacOs);
    let library = s.dir("home/Library");
    s.dir("home/Library/Application Support");
    std::os::unix::fs::symlink(&library, own_folder(&home)).unwrap();
    let never = never_written(&home);
    assert!(refused(&own_folder(&home).join("Preferences"), &never).is_some());
    assert!(refused(&library.join("Preferences"), &never).is_some());
    assert!(!own_folder_warnings(&home, &never).is_empty());
    let linux = s.home(System::Linux);
    let own = own_folder(&linux);
    std::fs::create_dir_all(&own).unwrap();
    let documents = s.dir("home/Documents");
    std::os::unix::fs::symlink(&documents, own.join("planted")).unwrap();
    let never = never_written(&linux);
    assert!(refused(&own.join("planted/x.fos"), &never).is_some());
    assert_eq!(refused(&own.join("Saves/x.fos"), &never), None);
    // Review of #630 (round 2): a link inside a player's folder that leads into the own folder is
    // still the player's folder by its name: the exception needs the place inside the own folder
    // by its text too.
    std::os::unix::fs::symlink(&own, documents.join("to-own")).unwrap();
    assert!(refused(&documents.join("to-own/Saves"), &never).is_some());
}

/// Review of #630 (round 5): a link inside MCI's own folder to a place no list names (a mounted
/// Windows partition's Documents with the player's real saves) is refused, and `--find` says why;
/// a plain folder in the own folder is allowed, and so is, by this guard on Linux, the own folder
/// moved to another disk (the own folder itself a link; macOS refuses that by design, and play.sh
/// refuses a link there on both systems).
#[cfg(unix)]
#[test]
fn a_link_out_of_the_own_folder_to_an_unlisted_place_is_refused() {
    let s = Scratch::new("own-leaves");
    let home = s.home(System::Linux);
    let own = own_folder(&home);
    std::fs::create_dir_all(own.join("game")).unwrap();
    let windows = s.dir("mnt/c/Users/x/Documents");
    std::fs::create_dir_all(windows.join("My Games/FalloutNV/Saves")).unwrap();
    let never = never_written(&home);
    // Before the link: the own folder's saves are allowed, the mounted partition is not guarded.
    let saves = own.join("game/Documents/My Games/FalloutNV/Saves/x.fos");
    assert_eq!(refused(&saves, &never), None);
    assert_eq!(
        refused(&windows.join("My Games/FalloutNV/Saves/x.fos"), &never),
        None
    );
    std::os::unix::fs::symlink(&windows, own.join("game/Documents")).unwrap();
    assert_eq!(refused(&saves, &never), Some(LEAVES_OWN));
    assert_eq!(
        refused(&own.join("game/Documents"), &never),
        Some(LEAVES_OWN)
    );
    assert_eq!(refused(&own.join("logs/x.log"), &never), None);
    // A link AT a file's own name (not a folder) is never written or deleted through by the host,
    // so only its folder counts: allowed here (the host's own tests pin what it does with one).
    let outside_file = s.file("elsewhere/x.fos", "not MCI's");
    std::fs::create_dir_all(own.join("Saves")).unwrap();
    std::os::unix::fs::symlink(&outside_file, own.join("Saves/x.fos.part")).unwrap();
    assert_eq!(refused(&own.join("Saves/x.fos.part"), &never), None);
    // Through a folder link it is still refused.
    let through = own.join("game/Documents/My Games/FalloutNV/Saves/x.fos.part");
    std::os::unix::fs::symlink(
        &outside_file,
        windows.join("My Games/FalloutNV/Saves/x.fos.part"),
    )
    .unwrap();
    assert_eq!(refused(&through, &never), Some(LEAVES_OWN));
    let why = own_folder_refusal(&home, &never).expect("--find refuses the own folder");
    assert!(why.contains("a link to a place outside it"), "{why}");
    // The own folder moved to another disk (a link AT it): its places are still its own.
    let moved = Home::new(s.0.join("home2"), None, None, System::Linux).unwrap();
    let moved_own = own_folder(&moved);
    std::fs::create_dir_all(moved_own.parent().unwrap()).unwrap();
    let disk2 = s.dir("disk2/mojave-ci");
    std::os::unix::fs::symlink(&disk2, &moved_own).unwrap();
    let never = never_written(&moved);
    assert_eq!(refused(&moved_own.join("game/Saves/x.fos"), &never), None);
    assert_eq!(own_folder_refusal(&moved, &never), None);
}

/// Review of #630 (round 2): a plainly named link that leads into a Steam library's prefixes is
/// refused by where it leads, though no list names that library.
#[cfg(unix)]
#[test]
fn a_plain_link_into_a_libraries_prefixes_is_refused() {
    let s = Scratch::new("shape-link");
    let pfx = s.dir("mnt/Lib/steamapps/compatdata/22380/pfx");
    std::os::unix::fs::symlink(&pfx, s.0.join("innocent")).unwrap();
    let empty = Home::new(s.0.join("nobody"), None, None, System::Linux).unwrap();
    let never = never_written(&empty);
    assert!(refused(&s.0.join("innocent/x"), &never).is_some());
    assert_eq!(refused(&s.0.join("mnt/Lib/notes"), &never), None);
}

/// Review of #630 (round 1, owed): a guarded folder that is itself a link (Documents kept on
/// another disk) is guarded where it leads too.
#[cfg(unix)]
#[test]
fn a_guarded_folder_that_is_a_link_is_guarded_where_it_leads() {
    let s = Scratch::new("root-link");
    let elsewhere = s.dir("disk2/Documents");
    s.dir("home");
    std::os::unix::fs::symlink(&elsewhere, s.0.join("home/Documents")).unwrap();
    let home = s.home(System::Linux);
    let never = never_written(&home);
    assert!(refused(&elsewhere.join("My Games/FalloutNV/Saves"), &never).is_some());
    assert!(refused(&s.0.join("home/Documents/x"), &never).is_some());
    assert_eq!(refused(&s.0.join("disk2/other"), &never), None);
}

/// Review of #630 (round 2): when the own folder itself is refused, the warning names the cause
/// and the folder, not a guess: a `..` in XDG_DATA_HOME, a path shaped like Steam's folders.
#[test]
fn the_own_folders_warning_names_the_cause() {
    let s = Scratch::new("own-cause");
    let h = s.0.join("home");
    let dotted = Home::new(
        h.clone(),
        Some(h.join(".local/../data")),
        None,
        System::Linux,
    )
    .unwrap();
    let never = never_written(&dotted);
    let warnings = own_folder_warnings(&dotted, &never).join("\n");
    assert!(warnings.contains("`..`"), "{warnings}");
    assert!(warnings.contains("MCI's own folder"), "{warnings}");
    assert!(!warnings.contains("link"), "{warnings}");
    let shaped = Home::new(
        h.clone(),
        Some(s.0.join("lib/steamapps/common/x")),
        None,
        System::Linux,
    )
    .unwrap();
    let never = never_written(&shaped);
    let warnings = own_folder_warnings(&shaped, &never).join("\n");
    assert!(warnings.contains("Steam library"), "{warnings}");
    assert!(!warnings.contains("link"), "{warnings}");
}
