use super::*;

// ------------------------------------------------------------------------------------------------
// Caps and indexes (review of #720, applied here)

/// A folder deeper than the cap in a layer stops the build in words, as does a folder link that
/// loops back (Linux and macOS); nothing runs away.
#[test]
fn deep_folders_stop_the_build_and_layer_links_are_not_followed() {
    let dir = Scratch::new("deep");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    let mut deep = mods.clone();
    for _ in 0..=MAX_DEPTH {
        deep.push("d");
    }
    write(&deep.join("x.dds"), b"x");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("plugins.txt");
    let error = build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap_err();
    assert!(error.step.contains("folders deep"), "{}", error.step);
    #[cfg(unix)]
    {
        std::fs::remove_dir_all(&mods).unwrap();
        std::fs::create_dir_all(mods.join("a")).unwrap();
        std::os::unix::fs::symlink(&mods, mods.join("a").join("loop")).unwrap();
        // A folder link in a layer is never followed: the build goes on, the link left out.
        build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
        assert!(!target.join("Data").join("a").join("loop").exists());
        assert_eq!(
            std::fs::read(game.join("Data").join("FalloutNV.esm")).unwrap(),
            b"esm"
        );
    }
}

/// 5,000 files into one folder of the game's: each placed with one look in that folder's names,
/// not a reading of the folder per file.
#[test]
fn many_files_in_one_folder_are_placed_by_index() {
    let dir = Scratch::new("many");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    let tex = mods.join("TEXTURES");
    std::fs::create_dir_all(&tex).unwrap();
    for i in 0..5_000 {
        std::fs::write(tex.join(format!("t{i}.dds")), b"x").unwrap();
    }
    let started = std::time::Instant::now();
    let built = build(
        &game,
        std::slice::from_ref(&mods),
        &dir.0.join("modgame"),
        &dir.0.join("plugins.txt"),
    )
    .unwrap();
    assert_eq!(built.mod_files, 5_000);
    let folders: Vec<String> = std::fs::read_dir(dir.0.join("modgame").join("Data"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.eq_ignore_ascii_case("textures"))
        .collect();
    assert_eq!(folders, ["Textures"]);
    assert!(
        started.elapsed().as_secs() < 60,
        "took {:?}",
        started.elapsed()
    );
}

/// More installed mods than the cap is refused in words.
#[test]
fn installed_mods_are_capped() {
    let dir = Scratch::new("cap");
    let installs = dir.0.join("mod installs");
    for i in 0..=MAX_INSTALLS {
        std::fs::create_dir_all(installs.join(format!("{i} m"))).unwrap();
    }
    let error = installed(&installs).unwrap_err();
    assert!(error.to_string().contains("more than"), "{error}");
}

/// The caps, lowered: too many files and too deep stop the build in words; the plugin header is
/// read only so far (a header cut before its masters names none).
#[test]
fn the_caps_hold() {
    let dir = Scratch::new("caps");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    for i in 0..5 {
        write(&mods.join(format!("f{i}.dds")), b"x");
    }
    write(&mods.join("a").join("b").join("c").join("d.dds"), b"x");
    write(
        &mods.join("Mine.esp"),
        &plugin(&["FalloutNV.esm", "DeadMoney.esm"]),
    );
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p.txt");
    let caps = |depth, files, header_bytes| Caps {
        depth,
        files,
        header_bytes,
    };
    let few = build_with(
        &game,
        std::slice::from_ref(&mods),
        &target,
        &plugins,
        caps(64, 4, 1 << 20),
        &System,
    );
    assert!(few.unwrap_err().step.contains("more than 4 files"));
    let shallow = build_with(
        &game,
        std::slice::from_ref(&mods),
        &target,
        &plugins,
        caps(2, 100, 1 << 20),
        &System,
    );
    assert!(shallow.unwrap_err().step.contains("folders deep"));
    build_with(
        &game,
        std::slice::from_ref(&mods),
        &target,
        &plugins,
        caps(64, 100, 20),
        &System,
    )
    .unwrap();
    assert_eq!(std::fs::read_to_string(&plugins).unwrap(), "Mine.esp\r\n");
    build_with(
        &game,
        std::slice::from_ref(&mods),
        &target,
        &plugins,
        caps(64, 100, 1 << 20),
        &System,
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(&plugins).unwrap(),
        "DeadMoney.esm\r\nMine.esp\r\n"
    );
}
