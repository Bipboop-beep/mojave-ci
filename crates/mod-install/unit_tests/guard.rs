use super::*;

/// The guard itself: no change outside its folder, none inside the game's or a layer's folder,
/// no file written whole but the ones it names.
#[test]
fn the_guard_refuses_changes_outside() {
    use crate::fsops::{act, Guard, Op};
    let dir = Scratch::new("guard");
    let root = dir.0.join("root");
    let game = dir.0.join("game");
    write(&game.join("g.txt"), b"game");
    write(&dir.0.join("outside.txt"), b"out");
    write(&root.join("mine.txt"), b"mine");
    // Inside one another, either way round: no guard.
    assert!(Guard::new(&root, &[root.join("game inside")], &[]).is_err());
    assert!(Guard::new(&root, std::slice::from_ref(&dir.0), &[]).is_err());
    // A file named to be written whole, but inside the game's folder: refused.
    let in_game = game.join("named.txt");
    let guard = Guard::new(
        &root,
        std::slice::from_ref(&game),
        std::slice::from_ref(&in_game),
    )
    .unwrap();
    assert!(act(
        &guard,
        Op::WriteWhole {
            to: &in_game,
            temporary: &game.join("named.part"),
            bytes: b"x"
        }
    )
    .is_err());
    assert!(!in_game.exists() && !game.join("named.part").exists());
    // A copy onto an existing name (here a hard link to the game's file) is refused, never
    // written through.
    let source = dir.0.join("source.txt");
    write(&source, b"new");
    std::fs::hard_link(game.join("g.txt"), root.join("linked.txt")).unwrap();
    assert!(act(
        &guard,
        Op::Copy {
            from: &source,
            to: &root.join("linked.txt")
        }
    )
    .is_err());
    assert_eq!(std::fs::read(game.join("g.txt")).unwrap(), b"game");
    let guard = Guard::new(
        &root,
        std::slice::from_ref(&game),
        &[dir.0.join("allowed.txt")],
    )
    .unwrap();
    assert!(act(&guard, Op::RemoveName(&dir.0.join("outside.txt"))).is_err());
    assert!(act(&guard, Op::RemoveName(&game.join("g.txt"))).is_err());
    assert!(act(&guard, Op::RemoveName(&root.join("..").join("outside.txt"))).is_err());
    assert!(act(&guard, Op::RemoveTree(&dir.0)).is_err());
    assert!(act(
        &guard,
        Op::WriteWhole {
            to: &dir.0.join("outside.txt"),
            temporary: &dir.0.join("outside.part"),
            bytes: b"x"
        }
    )
    .is_err());
    assert_eq!(std::fs::read(dir.0.join("outside.txt")).unwrap(), b"out");
    assert_eq!(std::fs::read(game.join("g.txt")).unwrap(), b"game");
    act(&guard, Op::RemoveName(&root.join("mine.txt"))).unwrap();
    act(
        &guard,
        Op::WriteWhole {
            to: &dir.0.join("allowed.txt"),
            temporary: &dir.0.join("allowed.part"),
            bytes: b"ok",
        },
    )
    .unwrap();
    assert_eq!(std::fs::read(dir.0.join("allowed.txt")).unwrap(), b"ok");
    for bad in ["..", ".", "", "a\\b", "c:d", "a\tb", "a\nb"] {
        assert!(!crate::fsops::valid_part(bad), "{bad:?}");
    }
}

/// Nothing in the crate changes the disk except through `fsops`: the source is read and every
/// call that removes, renames, copies or links a file is looked for outside it.
#[test]
fn only_fsops_changes_the_disk() {
    // Anywhere in the code.
    let banned = [
        "remove_file(",
        "remove_dir",
        "fs::copy(",
        "io::copy(",
        "symlink_file(",
        "symlink_dir(",
        "File::create",
        "File::options",
        "OpenOptions",
        "create_dir",
        "set_permissions(",
        "set_len(",
        "set_times(",
        "set_modified(",
        "set_readonly(",
        "process::Command",
        "Command::new",
        "unix::fs",
        "windows::fs",
    ];
    // Called as functions (not a method, not part of a longer name, not a `fn` of its own): with
    // or without a path before them.
    let calls = ["hard_link(", "symlink(", "copy(", "write(", "rename("];
    let called = |code: &str, name: &str| {
        code.match_indices(name).any(|(at, _)| {
            let before = &code[..at];
            let joined = before
                .chars()
                .last()
                .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
            !joined && !before.trim_end().ends_with("fn")
        })
    };
    // The code of a line: up to a `//` outside a string literal.
    fn code_of(line: &str) -> &str {
        let bytes = line.as_bytes();
        let mut in_string = false;
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' if in_string => i += 1,
                b'\'' if !in_string && bytes.get(i + 2) == Some(&b'\'') => i += 2,
                b'"' => in_string = !in_string,
                b'/' if !in_string && bytes.get(i + 1) == Some(&b'/') => return &line[..i],
                _ => {}
            }
            i += 1;
        }
        line
    }
    fn walk(folder: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    // This crate's code, and the mod chooser's (crates/mod-chooser: every change it makes goes
    // through this crate's guarded functions); its tests make their own scratch folders.
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    walk(&crate_dir.join("src"), &mut files);
    assert!(files.len() >= 4, "{files:?}");
    let mut chooser = Vec::new();
    walk(
        &crate_dir.join("..").join("mod-chooser").join("src"),
        &mut chooser,
    );
    assert!(!chooser.is_empty());
    let mut sources: Vec<(String, String, &[&str])> = Vec::new();
    for path in files.into_iter().chain(chooser) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == "fsops.rs" || name == "tests.rs" {
            continue;
        }
        sources.push((name, std::fs::read_to_string(&path).unwrap(), &[]));
    }
    // The `--install-mods` code of MCI's program and of Play.exe (Windows; the launcher's
    // play/mod.rs): only the function that starts the chooser. Play.exe's starts MCI's
    // program, so it may name `Command::new`.
    let root = crate_dir.join("..").join("..");
    for (file, allowed) in [
        (root.join("viewer").join("src").join("main.rs"), &[][..]),
        (
            root.join("crates")
                .join("nv-launcher")
                .join("src")
                .join("play")
                .join("mod.rs"),
            &["Command::new"][..],
        ),
    ] {
        let text = std::fs::read_to_string(&file).unwrap();
        let at = text
            .find("\nfn install_mods(")
            .unwrap_or_else(|| panic!("{}: no fn install_mods", file.display()));
        let end = at + text[at..].find("\n}\n").expect("the function's end");
        sources.push((
            format!("{} install_mods", file.display()),
            text[at..end].to_owned(),
            allowed,
        ));
    }
    for (name, text, allowed) in &sources {
        let code: Vec<&str> = text.lines().map(code_of).collect();
        for (n, line) in code.iter().enumerate() {
            for b in banned.iter().filter(|b| !allowed.contains(b)) {
                assert!(!line.contains(b), "{name}:{}: {b} outside fsops", n + 1);
            }
            for c in calls {
                assert!(!called(line, c), "{name}:{}: {c} outside fsops", n + 1);
            }
        }
        // `use std::...;` statements (over lines too): none names `fs`, so no alias can hide a
        // banned call.
        let all = code.join("\n");
        for (at, _) in all.match_indices("use ") {
            if at > 0 && all[..at].chars().last().is_some_and(char::is_alphanumeric) {
                continue;
            }
            let statement = &all[at..at + all[at..].find(';').unwrap_or(all.len() - at)];
            let words: Vec<&str> = statement
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .filter(|w| !w.is_empty())
                .collect();
            if words.get(1) == Some(&"std") {
                assert!(
                    !words.contains(&"fs"),
                    "{name}: {statement:?} imports from std::fs"
                );
            }
        }
    }
}

/// Folders made with their way (the plugin list's, a missing layer) are never made inside the
/// game's folder; a forbidden folder itself may be made when missing.
#[test]
fn makes_no_folder_in_the_game() {
    use crate::fsops::{act, Guard, Op};
    let dir = Scratch::new("make-all");
    let game = game(&dir.0);
    let layer = dir.0.join("mods");
    let guard = Guard::new(&dir.0.join("modgame"), &[game.clone(), layer.clone()], &[]).unwrap();
    assert!(act(&guard, Op::MakeDirAll(&game.join("Data").join("new"))).is_err());
    assert!(!game.join("Data").join("new").exists());
    act(&guard, Op::MakeDirAll(&layer)).unwrap();
    act(&guard, Op::MakeDirAll(&dir.0.join("p").join("q"))).unwrap();
    assert!(layer.is_dir() && dir.0.join("p").join("q").is_dir());
}

/// A layer that lies inside the game's folder (a package unpacked there) is never made, though
/// a forbidden folder itself may be; and a whole build with such a layer writes nothing there.
#[test]
fn a_layer_inside_the_game_folder_is_never_made() {
    use crate::fsops::{act, Guard, Op};
    let dir = Scratch::new("layer-in-game");
    let game = game(&dir.0);
    let layer = game.join("mojave-ci").join("mods");
    let guard = Guard::new(&dir.0.join("modgame"), &[game.clone(), layer.clone()], &[]).unwrap();
    assert!(act(&guard, Op::MakeDirAll(&layer)).is_err());
    assert!(!game.join("mojave-ci").exists());
    let plugins = dir.0.join("p.txt");
    assert!(build(
        &game,
        std::slice::from_ref(&layer),
        &dir.0.join("modgame"),
        &plugins
    )
    .is_err());
    assert!(!game.join("mojave-ci").exists());
}

/// The real location of a path not there yet: its nearest existing folder's, with the rest after.
#[test]
fn a_missing_paths_real_location_starts_at_its_nearest_folder() {
    let dir = Scratch::new("real");
    let real = crate::fsops::real(&dir.0.join("missing").join("x")).unwrap();
    assert_eq!(
        real,
        std::fs::canonicalize(&dir.0)
            .unwrap()
            .join("missing")
            .join("x")
    );
}

/// A link leading nowhere on the way is not walked past: no real location, the change refused.
#[cfg(unix)]
#[test]
fn a_link_leading_nowhere_has_no_real_location() {
    use crate::fsops::{act, Guard, Op};
    let dir = Scratch::new("dangling");
    let root = dir.0.join("root");
    std::fs::create_dir_all(&root).unwrap();
    std::os::unix::fs::symlink(dir.0.join("nowhere"), root.join("gone")).unwrap();
    assert!(crate::fsops::real(&root.join("gone").join("x")).is_err());
    let guard = Guard::new(&root, &[], &[]).unwrap();
    assert!(act(&guard, Op::MakeDirAll(&root.join("gone").join("x"))).is_err());
    assert!(!dir.0.join("nowhere").exists());
}

/// The built folder inside the game's folder, the game's folder inside it, or a layer inside it:
/// refused before anything is changed.
#[test]
fn folders_inside_one_another_are_refused() {
    let dir = Scratch::new("nested");
    let game = game(&dir.0);
    let mods = dir.0.join("mods");
    let plugins = dir.0.join("p").join("plugins.txt");
    for (target, layer) in [
        (game.join("modgame"), mods.clone()),
        (dir.0.clone(), mods.clone()),
        (dir.0.join("modgame"), dir.0.join("modgame").join("mods")),
    ] {
        let error = build(&game, std::slice::from_ref(&layer), &target, &plugins).unwrap_err();
        assert!(
            error.step.contains("inside one another"),
            "{}: {error:?}",
            target.display()
        );
    }
    assert!(!game.join("modgame").exists());
    assert!(!plugins.exists());
    assert_eq!(
        std::fs::read(game.join("Data").join("FalloutNV.esm")).unwrap(),
        b"esm"
    );
}
