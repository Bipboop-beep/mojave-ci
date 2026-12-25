use super::*;

// ------------------------------------------------------------------------------------------------
// Installed mods

#[test]
fn a_record_reads_back_as_written() {
    let record = Record {
        name: "Gun Pack".into(),
        version: "1.2".into(),
        author: "Some\none".into(),
        archive: "Gun Pack 1.2.7z".into(),
        archive_size: 1_048_576,
        choices: vec!["Options / DLC patches / Honest Hearts".into()],
        files: vec!["GunPack.esp".into(), "Meshes/Weapons/gun.nif".into()],
        other: vec![],
    };
    let text = record.text();
    assert!(text.contains("author: Some one\n"));
    let mut back = Record::parse(&text);
    assert_eq!(back.author, "Some one");
    back.author = record.author.clone();
    assert_eq!(back, record);
    // Unknown keys and odd lines are kept.
    let later = Record::parse("name: X\r\nchecksum: abc\r\nodd line\r\n\r\nfile: a.esp\r\n");
    assert_eq!(later.name, "X");
    assert_eq!(later.files, ["a.esp"]);
    assert_eq!(later.other, ["checksum: abc", "odd line"]);
    assert!(later.text().ends_with("checksum: abc\nodd line\n"));
}

#[test]
fn installed_mods_come_in_their_order() {
    let dir = Scratch::new("installed");
    let installs = dir.0.join("mod installs");
    assert!(installed(&installs).unwrap().is_empty());
    assert_eq!(
        next_folder(&installs, "Gun Pack").unwrap(),
        installs.join("01 Gun Pack")
    );
    for name in [
        "10 Ten",
        "2 Two",
        "02 Also two",
        "junk",
        "x Not numbered",
        "+3 Plus",
    ] {
        write(&installs.join(name).join(RECORD), b"name: x\n");
    }
    // No record (a half-finished install), or a staging folder: not a mod, but no number of a
    // numbered folder is given again.
    std::fs::create_dir_all(installs.join("12 Unfinished")).unwrap();
    write(
        &installs.join(format!("{STAGING}13 Big")).join("a.dds"),
        b"x",
    );
    write(&installs.join("3 a file"), b"not a folder");
    let names: Vec<(u32, String)> = installed(&installs)
        .unwrap()
        .into_iter()
        .map(|i| (i.number, i.name))
        .collect();
    assert_eq!(
        names,
        [
            (2, "Also two".to_owned()),
            (2, "Two".to_owned()),
            (10, "Ten".to_owned())
        ]
    );
    assert_eq!(
        next_folder(&installs, "Weapon: Mod?").unwrap(),
        installs.join("13 Weapon Mod")
    );
}

#[test]
fn names_every_system_can_hold() {
    assert_eq!(safe_name("Gun Pack"), "Gun Pack");
    assert_eq!(safe_name("a/b\\c:d*e?f\"g<h>i|j"), "a b c d e f g h i j");
    assert_eq!(safe_name("Ends with dots... "), "Ends with dots");
    assert_eq!(safe_name("  \t "), "Mod");
    assert_eq!(safe_name("CON"), "CON mod");
    assert_eq!(safe_name("com1.txt"), "com1.txt mod");
    assert_eq!(safe_name("Console"), "Console");
    assert_eq!(safe_name(&"x".repeat(100)).len(), 60);
}

#[test]
fn removing_takes_only_a_mods_own_folder() {
    let dir = Scratch::new("remove");
    let installs = dir.0.join("mod installs");
    let one = installs.join("01 One");
    write(&one.join("Textures").join("a.dds"), b"x");
    write(&dir.0.join("keep.txt"), b"keep");
    let game = game(&dir.0);
    assert!(remove(&installs, &installs, &game).is_err());
    assert!(remove(&installs, &dir.0, &game).is_err());
    assert!(remove(&installs, &installs.join("01 One").join("Textures"), &game).is_err());
    assert!(remove(&installs, &installs.join(".."), &game).is_err());
    assert!(one.exists());
    remove(&installs, &one, &game).unwrap();
    assert!(!one.exists());
    assert!(dir.0.join("keep.txt").exists());
}

/// The mod installs folder swapped for a link: no mod folder is removed through it.
#[test]
fn removing_needs_a_plain_installs_folder() {
    let dir = Scratch::new("installs-link");
    let real_installs = dir.0.join("elsewhere");
    write(&real_installs.join("01 Mod").join("a.txt"), b"keep");
    let installs = dir.0.join("mod installs");
    folder_link(&real_installs, &installs);
    let game = game(&dir.0);
    assert!(crate::fsops::remove_mod_folder(&installs, &installs.join("01 Mod"), &game).is_err());
    assert_eq!(
        std::fs::read(real_installs.join("01 Mod").join("a.txt")).unwrap(),
        b"keep"
    );
}

// ------------------------------------------------------------------------------------------------
// Review of #750: the chooser's changes, guarded here

/// A killed install's staging folder (part of its files, no record) is neither listed nor laid
/// over the game, and the next start clears it; a link at a staging name is removed itself, never
/// followed.
#[test]
fn a_leftover_staging_folder_is_not_a_mod_and_is_cleared() {
    let dir = Scratch::new("staging-left");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let loose = dir.0.join("mods");
    let folder = next_folder(&installs, "Big Mod").unwrap();
    let staging = make_staging(&installs, &folder, &game).unwrap();
    assert_eq!(staging, installs.join(".staging-01 Big Mod"));
    write(&staging.join("Textures").join("half.dds"), b"half");
    // An older leftover named like a mod but without its record: not a mod either.
    write(&installs.join("02 Old.part").join("x.esp"), b"x");
    assert!(installed(&installs).unwrap().is_empty());
    assert_eq!(
        layers(&installs, &loose).unwrap(),
        std::slice::from_ref(&loose)
    );
    let outside = dir.0.join("outside");
    write(&outside.join("keep.txt"), b"keep");
    folder_link(&outside, &installs.join(".staging-09 Link"));
    assert_eq!(clear_staging(&installs, &game).unwrap().cleared, 2);
    assert!(!staging.exists());
    assert!(std::fs::symlink_metadata(installs.join(".staging-09 Link")).is_err());
    assert_eq!(std::fs::read(outside.join("keep.txt")).unwrap(), b"keep");
    let again = clear_staging(&installs, &game).unwrap();
    assert_eq!((again.cleared, again.left.len()), (0, 0));
    // The next install never takes the leftover's number.
    assert_eq!(
        next_folder(&installs, "New").unwrap(),
        installs.join("03 New")
    );
}

/// The whole guarded install: staging made, the record written whole, the folder renamed into
/// place (never over a folder there), then listed; the archive kept under a free name.
#[test]
fn an_install_finishes_through_the_guard() {
    let dir = Scratch::new("finish");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let loose = dir.0.join("mods");
    let folder = next_folder(&installs, "Gun Pack").unwrap();
    let staging = make_staging(&installs, &folder, &game).unwrap();
    write(&staging.join("GunPack.esp"), b"TES4");
    let record = Record {
        name: "Gun Pack".into(),
        files: vec!["GunPack.esp".into()],
        ..Record::default()
    };
    // A folder already at the final name: refused, nothing replaced.
    std::fs::create_dir_all(&folder).unwrap();
    assert!(finish(&installs, &staging, &folder, &record, &game).is_err());
    std::fs::remove_dir(&folder).unwrap();
    finish(&installs, &staging, &folder, &record, &game).unwrap();
    assert!(!staging.exists());
    let listed = installed(&installs).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(
        Record::parse(&std::fs::read_to_string(folder.join(RECORD)).unwrap()),
        record
    );
    // No temporary name left.
    let names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    write(&loose.join("Gun Pack.7z"), b"first");
    write(&loose.join(KEPT).join("Gun Pack.7z"), b"older");
    let kept = keep_archive(&loose, &loose.join("Gun Pack.7z"), &game).unwrap();
    assert_eq!(kept, loose.join(KEPT).join("Gun Pack (2).7z"));
    assert_eq!(std::fs::read(&kept).unwrap(), b"first");
    assert_eq!(
        std::fs::read(loose.join(KEPT).join("Gun Pack.7z")).unwrap(),
        b"older"
    );
    assert!(!loose.join("Gun Pack.7z").exists());
    // Only an archive directly in the mods folder.
    write(&dir.0.join("elsewhere.7z"), b"x");
    assert!(keep_archive(&loose, &dir.0.join("elsewhere.7z"), &game).is_err());
}

/// The installs folder or the mods folder inside the game's folder (a junction or symbolic link
/// to it): every change is refused and nothing is written in the game's folder.
#[test]
fn nothing_is_changed_inside_the_game() {
    let dir = Scratch::new("in-game");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let loose = dir.0.join("mods");
    folder_link(&game.join("Data"), &installs);
    folder_link(&game.join("Data"), &loose);
    let folder = installs.join("01 Mod");
    assert!(make_staging(&installs, &folder, &game).is_err());
    write(
        &game.join("Data").join(".staging-01 Mod").join("a"),
        b"game's own",
    );
    let refused = clear_staging(&installs, &game).unwrap();
    assert_eq!((refused.cleared, refused.left.len()), (0, 1), "{refused:?}");
    assert!(game.join("Data").join(".staging-01 Mod").join("a").exists());
    write(
        &game.join("Data").join("01 Mod").join(RECORD),
        b"name: Mod\n",
    );
    assert!(remove(&installs, &folder, &game).is_err());
    assert!(game.join("Data").join("01 Mod").join(RECORD).exists());
    assert!(finish(
        &installs,
        &installs.join(".staging-01 Mod"),
        &installs.join("02 Mod"),
        &Record::default(),
        &game
    )
    .is_err());
    assert!(!game.join("Data").join("02 Mod").exists());
    write(&game.join("Data").join("a.7z"), b"x");
    assert!(keep_archive(&loose, &loose.join("a.7z"), &game).is_err());
    assert!(game.join("Data").join("a.7z").exists());
    assert!(!game.join("Data").join(KEPT).exists());
}

/// A rename never lands on a name that is there, not even a link leading nowhere, and never
/// leaves the guard's folder.
#[test]
fn a_rename_needs_a_free_name_inside() {
    use crate::fsops::{act, Guard, Op};
    let dir = Scratch::new("rename");
    let root = dir.0.join("root");
    write(&root.join("a.txt"), b"a");
    write(&root.join("b.txt"), b"b");
    let guard = Guard::new(&root, &[dir.0.join("game")], &[]).unwrap();
    assert!(act(
        &guard,
        Op::Rename {
            from: &root.join("a.txt"),
            to: &root.join("b.txt")
        }
    )
    .is_err());
    assert!(act(
        &guard,
        Op::Rename {
            from: &root.join("a.txt"),
            to: &dir.0.join("out.txt")
        }
    )
    .is_err());
    assert_eq!(std::fs::read(root.join("b.txt")).unwrap(), b"b");
    act(
        &guard,
        Op::Rename {
            from: &root.join("a.txt"),
            to: &root.join("c.txt"),
        },
    )
    .unwrap();
    assert_eq!(std::fs::read(root.join("c.txt")).unwrap(), b"a");
}

/// One installer at a time: while one holds the lock a second is refused, and once it lets go (as
/// when its program ends, however it ends) the next takes it. The lock file is never a mod, never
/// a layer, never cleared as a leftover; it can't be taken in the game's folder.
#[test]
fn one_installer_holds_the_lock() {
    let dir = Scratch::new("installer-lock");
    let game = game(&dir.0);
    let installs = dir.0.join("mod installs");
    let loose = dir.0.join("mods");
    let first = hold_installer(&installs, &game).unwrap();
    assert!(first.is_some());
    assert!(hold_installer(&installs, &game).unwrap().is_none());
    drop(first);
    let again = hold_installer(&installs, &game).unwrap();
    assert!(again.is_some());
    assert!(installs.join(LOCK).is_file());
    assert!(installed(&installs).unwrap().is_empty());
    assert_eq!(
        layers(&installs, &loose).unwrap(),
        std::slice::from_ref(&loose)
    );
    assert_eq!(clear_staging(&installs, &game).unwrap().cleared, 0);
    assert!(installs.join(LOCK).is_file());
    assert_eq!(next_folder(&installs, "A").unwrap(), installs.join("01 A"));
    drop(again);
    // Inside the game's folder: refused, nothing made there.
    assert!(hold_installer(&game.join("Data").join("x"), &game).is_err());
    assert!(!game.join("Data").join("x").exists());
}
