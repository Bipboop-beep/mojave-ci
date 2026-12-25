use super::*;

/// A folder link in the game's Data: left out on Windows (as before, so a junction to another
/// drive never stops a build); followed once on Linux and macOS.
#[test]
fn a_folder_link_in_the_games_data() {
    let dir = Scratch::new("data-link");
    let game = game(&dir.0);
    let elsewhere = dir.0.join("elsewhere");
    write(&elsewhere.join("far.dds"), b"far");
    folder_link(&elsewhere, &game.join("Data").join("Linked"));
    let target = dir.0.join("modgame");
    let built = build(&game, &[dir.0.join("mods")], &target, &dir.0.join("p.txt")).unwrap();
    let far = target.join("Data").join("Linked").join("far.dds");
    if cfg!(windows) {
        assert!(!far.exists(), "{built:?}");
    } else {
        assert_eq!(std::fs::read(&far).unwrap(), b"far");
    }
    assert_eq!(std::fs::read(elsewhere.join("far.dds")).unwrap(), b"far");
    #[cfg(windows)]
    std::fs::remove_dir(game.join("Data").join("Linked")).unwrap();
}

/// A link inside the folder pointing at the game: made again from nothing it is removed, not
/// followed; with its record, a name is never made through it. Every game file stays as it was.
#[test]
fn a_link_in_the_old_folder_never_reaches_the_game() {
    let dir = Scratch::new("old-link");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    write(&mods.join("Textures").join("a.dds"), b"mod's");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p.txt");
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    // The folder's Textures made a link to the game's own Textures; then the mod's file changes.
    let textures = target.join("Data").join("Textures");
    std::fs::remove_dir_all(&textures).unwrap();
    folder_link(&game.join("Data").join("Textures"), &textures);
    write(&mods.join("Textures").join("a.dds"), b"mod's, changed");
    let error = build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap_err();
    assert!(error.step.contains("not a plain folder"), "{}", error.step);
    assert_eq!(
        std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
    // The stopped build left no record: made again from nothing, the link removed, not followed.
    assert!(!state_path(&target).exists());
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert_eq!(
        std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
    assert_eq!(
        std::fs::read(game.join("Data").join("FalloutNV.esm")).unwrap(),
        b"esm"
    );
    assert_eq!(
        std::fs::read(textures.join("a.dds")).unwrap(),
        b"mod's, changed"
    );
}

/// Linux and macOS: hard links refused as a drive without them refuses them: the game's files are
/// symbolic links instead, a mod's file a copy, and the game's file is never written.
#[cfg(unix)]
#[test]
fn without_hard_links_symbolic_links_and_copies() {
    struct NoHardLinks(i32);
    impl Linker for NoHardLinks {
        fn hard_link(&self, _: &crate::fsops::Guard, _: &Path, _: &Path) -> std::io::Result<()> {
            Err(std::io::Error::from_raw_os_error(self.0))
        }
    }
    for code in [18, 1, 95, 31] {
        let dir = Scratch::new(&format!("nolinks-{code}"));
        let game = game(&dir.0);
        let mods = dir.0.join("mods");
        write(&mods.join("Textures").join("a.dds"), b"mod's");
        let target = dir.0.join("modgame");
        let built = build_with(
            &game,
            std::slice::from_ref(&mods),
            &target,
            &dir.0.join("p.txt"),
            Caps::default(),
            &NoHardLinks(code),
        )
        .unwrap();
        assert_eq!(built.copied, 1, "{code}");
        let esm = target.join("Data").join("FalloutNV.esm");
        assert!(std::fs::symlink_metadata(&esm)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(
            std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
            b"game's"
        );
    }
    assert_eq!(classify(Some(95), true), Failure::NoLinks);
}

/// Linux: of `Data` and `data`, the one holding FalloutNV.esm; `Data` exactly first; a relative
/// file link in the game's Data is linked as the file it leads to; two links back to the same
/// folder are walked once.
#[cfg(unix)]
#[test]
fn the_games_data_folder_and_links_on_unix() {
    let dir = Scratch::new("unix-data");
    let game = dir.0.join("game");
    write(&game.join("FalloutNV.exe"), b"exe");
    write(&game.join("data").join("stray.txt"), b"stray");
    // macOS's usual file system ignores case: one folder under three spellings, so the choice
    // between them is checked only where they can differ.
    let case_sensitive = !game.join("DATA").join("stray.txt").exists();
    if case_sensitive {
        write(&game.join("Data").join("stray.dds"), b"texture");
        write(&game.join("DATA").join("FalloutNV.esm"), b"esm");
        assert_eq!(game_data(&game).unwrap(), game.join("DATA"));
        assert_eq!(game_data(&game.join("DATA")).unwrap(), game.join("DATA"));
    }
    write(&game.join("Data").join("FalloutNV.esm"), b"exact");
    if case_sensitive {
        assert_eq!(game_data(&game).unwrap(), game.join("Data"));
    }
    std::os::unix::fs::symlink("FalloutNV.esm", game.join("Data").join("Alias.esm")).unwrap();
    std::fs::create_dir_all(game.join("Data").join("Loop")).unwrap();
    std::os::unix::fs::symlink("..", game.join("Data").join("Loop").join("up1")).unwrap();
    std::os::unix::fs::symlink("..", game.join("Data").join("Loop").join("up2")).unwrap();
    let target = dir.0.join("modgame");
    build(&game, &[dir.0.join("mods")], &target, &dir.0.join("p.txt")).unwrap();
    assert_eq!(
        std::fs::read(target.join("Data").join("Alias.esm")).unwrap(),
        b"exact"
    );
}

/// The folder swapped for a folder link to a copy of a game folder, then a mod changed: the link
/// is removed itself, the copy is not deleted or changed in any way.
#[test]
fn a_link_at_the_folders_place_is_never_followed() {
    let dir = Scratch::new("target-link");
    let game = game(&dir.0);
    let copy = dir.0.join("copy of the game");
    write(&copy.join("FalloutNV.exe"), b"copy exe");
    write(&copy.join("Data").join("Textures").join("a.dds"), b"copy's");
    write(&copy.join("Data").join("FalloutNV.esm"), b"copy esm");
    let mods = dir.0.join("mods");
    write(&mods.join("Textures").join("a.dds"), b"mod's");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p.txt");
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    std::fs::remove_dir_all(&target).unwrap();
    folder_link(&copy, &target);
    std::fs::remove_file(mods.join("Textures").join("a.dds")).unwrap();
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert_eq!(
        std::fs::read(copy.join("FalloutNV.exe")).unwrap(),
        b"copy exe"
    );
    assert_eq!(
        std::fs::read(copy.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"copy's"
    );
    assert_eq!(
        std::fs::read(copy.join("Data").join("FalloutNV.esm")).unwrap(),
        b"copy esm"
    );
    let meta = std::fs::symlink_metadata(&target).unwrap();
    assert!(meta.is_dir() && !meta.file_type().is_symlink());
    assert_eq!(
        std::fs::read(target.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
}

/// A leftover temporary name that is a hard link to a game file (on Linux and macOS also a
/// symbolic link): never opened for writing, so the game's file is unchanged; the build removes
/// the name and writes its own.
#[test]
fn a_link_at_a_temporary_name_never_leads_a_write() {
    let dir = Scratch::new("part-link");
    let game = game(&dir.0);
    let esm = game.join("Data").join("FalloutNV.esm");
    let mods = dir.0.join("mods");
    write(&mods.join("Mine.esp"), &plugin(&["FalloutNV.esm"]));
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p").join("plugins.txt");
    std::fs::create_dir_all(plugins.parent().unwrap()).unwrap();
    let mut parts = vec![
        (dir.0.join("modgame.mojave-ci-state.part"), false),
        (dir.0.join("p").join("plugins.txt.part"), false),
    ];
    if cfg!(unix) {
        parts.push((dir.0.join("p").join("plugins.txt.part"), true));
        parts.push((dir.0.join("modgame.mojave-ci-state.part"), true));
    }
    for (part, symbolic) in parts {
        let _ = std::fs::remove_file(&part);
        if symbolic {
            #[cfg(unix)]
            std::os::unix::fs::symlink(&esm, &part).unwrap();
        } else {
            std::fs::hard_link(&esm, &part).unwrap();
        }
        // From nothing each time, so the record is written too.
        let _ = std::fs::remove_file(state_path(&target));
        build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
        assert_eq!(std::fs::read(&esm).unwrap(), b"esm", "{}", part.display());
        assert!(!part.exists(), "{}", part.display());
        assert_eq!(std::fs::read_to_string(&plugins).unwrap(), "Mine.esp\r\n");
    }
}

/// A link at the built folder's place leading to the game's folder itself: the link is removed
/// (never followed), the folder built again, the game untouched.
#[test]
fn a_link_at_the_folders_place_to_the_game_itself() {
    let dir = Scratch::new("target-game-link");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    write(&mods.join("Textures").join("a.dds"), b"mod's");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p.txt");
    folder_link(&game, &target);
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    let meta = std::fs::symlink_metadata(&target).unwrap();
    assert!(meta.is_dir() && !meta.file_type().is_symlink());
    assert_eq!(
        std::fs::read(target.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"mod's"
    );
    assert_eq!(
        std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
    assert!(game.join("FalloutNV.exe").exists());
    assert!(game.join("Data").join("FalloutNV.esm").exists());
}
