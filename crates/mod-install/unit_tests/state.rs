use super::*;

// ------------------------------------------------------------------------------------------------
// Second review of #725: nothing outside the folder, by construction

/// A record line inserted before its `end` line, the count raised to match.
fn forge_record(target: &Path, line: &str) {
    let state = state_path(target);
    let text = std::fs::read_to_string(&state).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let end = lines.pop().unwrap();
    let count: usize = end.split('\t').nth(1).unwrap().parse().unwrap();
    lines.push(line.to_owned());
    lines.push(format!("end\t{}", count + 1));
    std::fs::write(&state, lines.join("\n") + "\n").unwrap();
}

/// Records naming something outside the folder (`..`, a full path, a drive) are not trusted:
/// the folder is made again from nothing and the file outside is untouched.
#[test]
fn a_record_naming_outside_is_not_trusted() {
    let dir = Scratch::new("bad-record");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    write(&mods.join("Textures").join("a.dds"), b"mod's");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p.txt");
    let outside = dir.0.join("outside.txt");
    write(&outside, b"keep");
    let full = outside.to_string_lossy().into_owned();
    for name in [
        "../outside.txt".to_owned(),
        "Data/../../outside.txt".to_owned(),
        full.clone(),
        full.replace('\\', "/"),
        "Data/Textures/a.dds/../../../../outside.txt".to_owned(),
    ] {
        build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
        forge_record(&target, &format!("m\t4\t0\t{full}\t{name}"));
        // The mod's file is gone: the record would have the build remove the forged name.
        std::fs::remove_file(mods.join("Textures").join("a.dds")).unwrap();
        let built = build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
        assert!(built.made > 0, "{name}: made again from nothing");
        assert_eq!(std::fs::read(&outside).unwrap(), b"keep", "{name}");
        write(&mods.join("Textures").join("a.dds"), b"mod's");
    }
    // A record cut short (its end line and the line for a mod's own file lost) is not trusted:
    // made again from nothing, the mod's file, gone since, does not stay in the folder.
    write(&mods.join("Meshes").join("only.nif"), b"only the mod's");
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    let state = state_path(&target);
    let text = std::fs::read_to_string(&state).unwrap();
    let cut: String = text
        .lines()
        .filter(|l| !l.contains("only.nif") && !l.starts_with("end"))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(&state, cut).unwrap();
    std::fs::remove_file(mods.join("Meshes").join("only.nif")).unwrap();
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert!(!target.join("Data").join("Meshes").join("only.nif").exists());
}

/// An unchanged start leaves the record as it is (not rewritten).
#[test]
fn an_unchanged_start_leaves_the_record_alone() {
    let dir = Scratch::new("record-kept");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    write(&mods.join("x.dds"), b"x");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p.txt");
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    let state = state_path(&target);
    let before = std::fs::metadata(&state).unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert_eq!(
        std::fs::metadata(&state).unwrap().modified().unwrap(),
        before
    );
    assert!(std::fs::read_to_string(&state)
        .unwrap()
        .ends_with("end\t4\n"));
}

/// Linux and macOS: a hand-placed name with a tab and a line break cannot forge a record line:
/// it is left out (said in `skipped`), and the file outside is untouched.
#[cfg(unix)]
#[test]
fn a_name_cannot_forge_a_record_line() {
    let dir = Scratch::new("forge-name");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    let outside = dir.0.join("outside.txt");
    write(&outside, b"keep");
    let forged = format!("a\tb\nm\t4\t0\t{}\t../outside.txt", outside.display());
    write(&mods.join(&forged), b"x");
    let target = dir.0.join("modgame");
    let plugins = dir.0.join("p.txt");
    let built = build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert_eq!(built.skipped.len(), 1, "{built:?}");
    assert!(!std::fs::read_to_string(state_path(&target))
        .unwrap()
        .contains("outside"));
    std::fs::remove_file(mods.join(&forged)).unwrap();
    build(&game, std::slice::from_ref(&mods), &target, &plugins).unwrap();
    assert_eq!(std::fs::read(&outside).unwrap(), b"keep");
}
