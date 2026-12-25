use super::*;

// ------------------------------------------------------------------------------------------------
// The game folder for mods

/// The game's own files are links, a mod's file replaces its link, and neither the build nor
/// removing the folder changes the game's files.
#[test]
fn the_game_folder_is_never_written() {
    let dir = Scratch::new("never");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    write(&mods.join("textures").join("a.dds"), b"mod's");
    write(
        &mods.join("Mine.esp"),
        &plugin(&["FalloutNV.esm", "HonestHearts.esm"]),
    );
    write(&mods.join("READ ME.txt"), b"not a mod");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p").join("plugins.txt");
    let built = build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert_eq!(
        (built.linked, built.mod_files, built.extender_plugins),
        (2, 2, false)
    );
    assert_eq!(
        std::fs::read(target.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"mod's"
    );
    assert_eq!(
        std::fs::read(target.join("Data").join("FalloutNV.esm")).unwrap(),
        b"esm"
    );
    assert!(!target.join("Data").join("READ ME.txt").exists());
    assert_eq!(
        std::fs::read_to_string(&plugins).unwrap(),
        "HonestHearts.esm\r\nMine.esp\r\n"
    );
    assert_eq!(
        std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
    // Again over the first one, then gone.
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    std::fs::remove_dir_all(&target).unwrap();
    assert_eq!(
        std::fs::read(game.join("Data").join("FalloutNV.esm")).unwrap(),
        b"esm"
    );
    assert_eq!(
        std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
    write(&mods.join("plugins.txt"), b"Own order.esp\r\n");
    // A script and a settings file in the plugins' folder are no plugin: nothing to say.
    let nvse = mods.join("nvse").join("plugins");
    write(&nvse.join("jip_nvse.ini"), b"x");
    write(&nvse.join("scripts").join("gr_a.txt"), b"x");
    let built = build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert!(!built.extender_plugins);
    write(&nvse.join("x.dll"), b"x");
    let built = build(&game, &[mods], &target, &plugins).unwrap();
    assert!(built.extender_plugins);
    assert_eq!(std::fs::read(&plugins).unwrap(), b"Own order.esp\r\n");
}

/// Only a DLL right in Data/NVSE/Plugins is a plugin that is not used: the extenders' other files
/// are no plugins.
#[test]
fn only_extender_plugin_dlls_are_not_used() {
    for name in [
        "Data/NVSE/Plugins/kNVSE.dll",
        "Data/nvse/plugins/ShowOffNVSE.DLL",
        "Data/NVSE/Plugins/JohnnyGuitarNVSE.dll",
        "Data/NVSE/Plugins/JIP_NVSE.dll",
        "Data/nvse/plugins/ui_organizer.dll",
        "Data/NVSE/Plugins/.Hidden Plugin.dll",
    ] {
        assert!(extender_plugin_dll(name), "{name}");
    }
    for name in [
        "Data/NVSE/Plugins/jip_nvse.ini",
        "Data/NVSE/Plugins/scripts/gr_start.txt",
        "Data/NVSE/Plugins/ShowOff/ShowOff.dll",
        "Data/NVSE/Plugins/.dll",
        "Data/NVSE/nvse_config.ini",
        "Data/Textures/x.dll",
        "Data/Mine.esp",
        "FalloutNV.exe",
    ] {
        assert!(!extender_plugin_dll(name), "{name}");
    }
}

/// Installed mods in their order, then the loose folder; records, archives and the installed
/// archives folder stay out; a folder of another case is filled, not doubled (on every system).
#[test]
fn layers_go_over_the_game_in_order() {
    let dir = Scratch::new("layers");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let loose = dir.0.join("mods");
    let first = installs.join("01 Base");
    let second = installs.join("02 Patch");
    write(&first.join("Base.esm"), &plugin(&["FalloutNV.esm"]));
    write(&first.join("textures").join("b.dds"), b"base");
    write(&first.join("TEXTURES").join("c.dds"), b"base c");
    write(&first.join(RECORD), b"name: Base\n");
    write(
        &second.join("Patch.esp"),
        &plugin(&["Base.esm", "DeadMoney.esm"]),
    );
    let patch = second.join("Textures").join("b.dds");
    write(&patch, b"patch");
    // Older than the base's: the order of the layers decides, not the files' times.
    std::fs::OpenOptions::new()
        .write(true)
        .open(&patch)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000))
        .unwrap();
    write(&second.join(RECORD), b"name: Patch\n");
    write(&loose.join("Textures").join("c.dds"), b"by hand");
    write(&loose.join("Gun Pack.7z"), b"7z...");
    write(&loose.join("other.FOMOD"), b"PK...");
    write(&loose.join("installed archives").join("old.zip"), b"PK...");
    std::fs::create_dir_all(installs.join("not a mod")).unwrap();
    let layers = layers(&installs, &loose).unwrap();
    assert_eq!(layers, [first.clone(), second.clone(), loose.clone()]);
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("plugins.txt");
    let built = build(&game, &layers, &target, &plugins).unwrap();
    // In the folder: Base.esm, Patch.esp, b.dds (the patch's) and c.dds (the loose one).
    assert_eq!(built.mod_files, 4);
    let data = target.join("Data");
    // The game's folder is "Textures": every layer's files went there.
    let tex = data.join("Textures");
    assert_eq!(std::fs::read(tex.join("a.dds")).unwrap(), b"game's");
    assert_eq!(std::fs::read(tex.join("b.dds")).unwrap(), b"patch");
    assert_eq!(std::fs::read(tex.join("c.dds")).unwrap(), b"by hand");
    let folders: Vec<String> = std::fs::read_dir(&data)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.eq_ignore_ascii_case("textures"))
        .collect();
    assert_eq!(folders, ["Textures"]);
    for left in [RECORD, "Gun Pack.7z", "other.FOMOD", "installed archives"] {
        assert!(!data.join(left).exists(), "{left}");
    }
    assert_eq!(
        std::fs::read_to_string(&plugins).unwrap(),
        "DeadMoney.esm\r\nBase.esm\r\nPatch.esp\r\n"
    );
}

#[test]
fn each_failure_gets_its_own_words() {
    #[cfg(windows)]
    {
        assert_eq!(classify(Some(17), true), Failure::OtherDrive);
        assert_eq!(classify(Some(1), true), Failure::NoLinks);
        assert_eq!(classify(Some(1), false), Failure::Other);
        assert_eq!(classify(Some(32), false), Failure::Locked);
        assert_eq!(classify(Some(33), false), Failure::Locked);
        assert_eq!(classify(Some(5), false), Failure::Denied);
        assert_eq!(classify(Some(112), false), Failure::Full);
    }
    #[cfg(not(windows))]
    {
        assert_eq!(classify(Some(13), false), Failure::Denied);
        // EPERM linking falls back to a symbolic link: failing both is NoLinks.
        assert_eq!(classify(Some(1), true), Failure::NoLinks);
        assert_eq!(classify(Some(1), false), Failure::Denied);
        assert_eq!(classify(Some(16), false), Failure::Locked);
        assert_eq!(classify(Some(28), false), Failure::Full);
        assert_eq!(classify(Some(2), false), Failure::Other);
    }
    let text = |kind| {
        ModError {
            kind,
            step: "linking X: boom".into(),
        }
        .player_text()
    };
    assert!(text(Failure::OtherDrive).contains("another drive"));
    // Windows names the drive kind; Linux and macOS say neither kind of link could be made.
    let drive_words = if cfg!(windows) {
        "NTFS"
    } else {
        "symbolic link"
    };
    assert!(text(Failure::NoLinks).contains(drive_words));
    assert!(text(Failure::Locked).contains("open"));
    assert!(text(Failure::Denied).contains("read-only"));
    assert!(!text(Failure::Locked).contains("same drive"));
    assert!(text(Failure::Locked).contains("linking X: boom"));
}

/// A file of the old folder held open by another program: the error says locked, not drive.
#[cfg(windows)]
#[test]
fn a_locked_file_is_reported_as_locked() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = Scratch::new("lock");
    let game = game(&dir.0);
    let (mods, target) = (dir.0.join("mods"), dir.0.join("modgame"));
    let plugins = dir.0.join("plugins.txt");
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(target.join("FalloutNV.exe"))
        .unwrap();
    // Without its record the folder is made again from nothing: removing it meets the held file.
    std::fs::remove_file(state_path(&target)).unwrap();
    let error = build(&game, &[mods], &target, &plugins).unwrap_err();
    drop(held);
    assert_eq!(error.kind, Failure::Locked, "{}", error.step);
    assert!(error.step.starts_with("removing "));
    assert_eq!(std::fs::read(game.join("FalloutNV.exe")).unwrap(), b"exe");
}

/// A second build with nothing changed makes and removes nothing; a changed file is redone
/// alone; a mod's file gone brings the game's back. Mods' files are hard links, not copies.
#[test]
fn only_what_changed_is_redone() {
    let dir = Scratch::new("incremental");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let loose = dir.0.join("mods");
    let one = installs.join("01 One");
    write(&one.join("Textures").join("a.dds"), b"one's");
    write(&one.join("Textures").join("b.dds"), b"one's b");
    write(&one.join(RECORD), b"name: One\n");
    write(&loose.join("Meshes").join("m.nif"), b"loose");
    let layers = layers(&installs, &loose).unwrap();
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("plugins.txt");
    let first = build(&game, &layers, &target, &plugins).unwrap();
    assert_eq!(first.made, 5, "{first:?}");
    assert_eq!(first.copied, 0);
    let again = build(&game, &layers, &target, &plugins).unwrap();
    assert_eq!(
        (again.made, again.removed, again.linked),
        (0, 0, 0),
        "{again:?}"
    );
    // A hard link: a change made in place to the installed file is the folder's too.
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(one.join("Textures").join("b.dds"))
            .unwrap();
        f.write_all(b"+").unwrap();
    }
    assert_eq!(
        std::fs::read(target.join("Data").join("Textures").join("b.dds")).unwrap(),
        b"one's b+"
    );
    // b.dds's size changed: only it is redone.
    let changed = build(&game, &layers, &target, &plugins).unwrap();
    assert_eq!((changed.made, changed.removed), (1, 1), "{changed:?}");
    // The installed a.dds gone: the game's a.dds is back, alone.
    std::fs::remove_file(one.join("Textures").join("a.dds")).unwrap();
    let gone = build(&game, &layers, &target, &plugins).unwrap();
    assert_eq!((gone.made, gone.removed), (1, 1), "{gone:?}");
    assert_eq!(
        std::fs::read(target.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
    assert_eq!(
        std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
}

/// Two mods with different versions of the same texture, the same length: the last layer wins,
/// reversing the layers rebuilds that one name into the same target so the other wins, and
/// neither mod's file nor the game's own file changes.
#[test]
fn reversing_two_layers_swaps_the_winning_texture() {
    let dir = Scratch::new("reversed-layers");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let first = installs.join("01 First");
    let second = installs.join("02 Second");
    write(&first.join("Textures").join("a.dds"), b"first");
    write(&second.join("Textures").join("a.dds"), b"other");
    // The same time too, so only the source's path tells the two apart.
    let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    for layer in [&first, &second] {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(layer.join("Textures").join("a.dds"))
            .unwrap();
        file.set_modified(time).unwrap();
    }
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("plugins.txt");
    let texture = target.join("Data").join("Textures").join("a.dds");

    let built = build(&game, &[first.clone(), second.clone()], &target, &plugins).unwrap();
    assert_eq!(
        (built.made, built.removed, built.linked, built.mod_files),
        (3, 0, 2, 1),
        "{built:?}"
    );
    assert_eq!(std::fs::read(&texture).unwrap(), b"other");

    let reversed = build(&game, &[second.clone(), first.clone()], &target, &plugins).unwrap();
    assert_eq!(
        (reversed.made, reversed.removed, reversed.linked),
        (1, 1, 0),
        "{reversed:?}"
    );
    assert_eq!(std::fs::read(&texture).unwrap(), b"first");

    assert_eq!(
        std::fs::read(first.join("Textures").join("a.dds")).unwrap(),
        b"first"
    );
    assert_eq!(
        std::fs::read(second.join("Textures").join("a.dds")).unwrap(),
        b"other"
    );
    assert_eq!(
        std::fs::read(game.join("Data").join("Textures").join("a.dds")).unwrap(),
        b"game's"
    );
}

/// A folder deleted by hand inside the built folder, then its mod's file removed: nothing there
/// to remove, the build goes on.
#[test]
fn a_folder_deleted_by_hand_is_skipped() {
    let dir = Scratch::new("hand-deleted");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    let mesh = mods.join("meshes").join("m").join("x.nif");
    write(&mesh, b"mesh");
    write(&mods.join("textures").join("b.dds"), b"b");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p").join("plugins.txt");
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    std::fs::remove_dir_all(target.join("Data").join("meshes")).unwrap();
    std::fs::remove_file(&mesh).unwrap();
    let built = build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert_eq!(built.removed, 0, "{built:?}");
    assert_eq!(
        // The game's own spelling of the folder wins (Linux's file systems tell case apart).
        std::fs::read(target.join("Data").join("Textures").join("b.dds")).unwrap(),
        b"b"
    );
}

/// How long an unchanged start takes for 100,000 mod files (run by hand: `--ignored`, with
/// NV_BENCH_DIR naming a scratch folder, which it fills and empties).
#[test]
#[ignore]
fn an_unchanged_start_of_100000_files() {
    let Some(dir) = std::env::var_os("NV_BENCH_DIR") else {
        return;
    };
    let dir = PathBuf::from(dir).join("nv-mod-install-bench");
    let _ = std::fs::remove_dir_all(&dir);
    let game = game(&dir);
    let mods = dir.join("mod installs").join("01 Big");
    for folder in 0..100 {
        let at = mods.join("Textures").join(format!("f{folder}"));
        std::fs::create_dir_all(&at).unwrap();
        for file in 0..1000 {
            std::fs::write(at.join(format!("t{file}.dds")), b"x").unwrap();
        }
    }
    let target = dir.join("modgame");
    let plugins = dir.join("p.txt");
    let layers = [mods.clone()];
    let started = std::time::Instant::now();
    let first = build(&game, &layers, &target, &plugins).unwrap();
    let first_time = started.elapsed();
    let started = std::time::Instant::now();
    let again = build(&game, &layers, &target, &plugins).unwrap();
    let again_time = started.elapsed();
    eprintln!(
        "100,000 files: first build {first_time:?} ({} made), unchanged start {again_time:?} ({} made)",
        first.made, again.made
    );
    assert_eq!(again.made, 0);
    let _ = std::fs::remove_dir_all(&dir);
}
