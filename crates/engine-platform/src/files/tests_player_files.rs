use super::*;

/// Linux and macOS: a file the game names on drive Z: in another case than the disk's (as the
/// game, its INI files and mods name files) opens and reads, and is listed by the search under
/// its own name, with this system's times.
#[cfg(not(windows))]
#[test]
fn a_file_named_on_drive_z_in_any_case_opens_and_is_listed() {
    let dir = std::env::temp_dir().join(format!("nv-rs-drive-z-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Data").join("Meshes")).unwrap();
    std::fs::write(dir.join("Data").join("Meshes").join("Armor.NIF"), b"nif").unwrap();
    let game = engine_core::exe::game_view(&dir.to_string_lossy());
    let mut e = Engine::new();
    let name = e.mem.alloc(0x400);
    e.mem
        .set_cstr(name, format!(r"{game}\DATA\meshes\armor.nif").as_bytes());
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        1,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_ne!(h, INVALID_HANDLE_VALUE, "{game}");
    let buf = e.mem.alloc(16);
    let got = e.mem.alloc(4);
    assert_eq!(read_file(&mut e, h, Ptr::new(buf), 16, Ptr::new(got), 0), 1);
    assert_eq!(e.mem.bytes(buf, e.mem.u32(got)), b"nif".to_vec());
    super::super::close_handle(&mut e, h);
    e.mem
        .set_cstr(name, format!(r"{game}\data\MESHES\*.nif").as_bytes());
    let data = e.mem.alloc(0x140);
    let found = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data));
    assert_ne!(found, INVALID_HANDLE_VALUE);
    assert_eq!(e.mem.cstr(data + 0x2c), b"Armor.NIF".to_vec());
    assert_eq!(e.mem.u32(data), FILE_ATTRIBUTE_ARCHIVE);
    let written = u64::from(e.mem.u32(data + 0x14)) | (u64::from(e.mem.u32(data + 0x18)) << 32);
    let now = filetime(std::time::SystemTime::now());
    assert!(
        written <= now && now - written < 600 * 10_000_000,
        "{written} {now}"
    );
    find_close(&mut e, found);
    // Another drive is one this system does not have: what is on it is missing.
    e.mem.set_cstr(name, br"C:\Games\x.esp");
    let none = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        1,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_eq!(none, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_PATH_NOT_FOUND);
    // A file named with a separator after it is not opened (Windows: `ERROR_DIRECTORY`).
    e.mem
        .set_cstr(name, format!(r"{game}\Data\Meshes\Armor.NIF\").as_bytes());
    let none = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        1,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_eq!(none, INVALID_HANDLE_VALUE);
    // Dots and spaces after the last name are not part of it (as on Windows).
    e.mem
        .set_cstr(name, format!(r"{game}\data\meshes\armor.nif. ").as_bytes());
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        1,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_ne!(h, INVALID_HANDLE_VALUE);
    super::super::close_handle(&mut e, h);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The names a wildcard search of `pattern` answers, in order (none when it finds nothing).
#[cfg(not(windows))]
fn listed(e: &mut Engine, pattern: &str) -> Vec<Vec<u8>> {
    let name = e.mem.alloc(0x400);
    e.mem.set_cstr(name, pattern.as_bytes());
    let data = e.mem.alloc(0x140);
    let found = find_first_file_a(e, Ptr::new(name), Ptr::new(data));
    if found == INVALID_HANDLE_VALUE {
        return vec![];
    }
    let mut names = vec![e.mem.cstr(data + 0x2c)];
    while find_next_file_a(e, found, Ptr::new(data)) != 0 {
        names.push(e.mem.cstr(data + 0x2c));
    }
    find_close(e, found);
    names
}

/// Linux and macOS: the root of drive Z: (this system's `/`) is a folder like any other: a
/// missing file there answers file-not-found, and `Z:\*` lists it (on Linux with `/proc`,
/// whose entries keep no creation time).
#[cfg(not(windows))]
#[test]
fn the_root_of_drive_z_is_a_folder() {
    let mut e = Engine::new();
    let name = e.mem.alloc(0x400);
    let missing = format!(r"Z:\nv-rs-missing-{}.ini", std::process::id());
    e.mem.set_cstr(name, missing.as_bytes());
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        1,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_eq!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
    // Every entry of `/`, `/proc` among them on Linux (a file system that keeps no creation
    // time: CI's Linux job once stopped here, run 43920957293).
    let names = listed(&mut e, r"Z:\*");
    assert!(names.contains(&b"tmp".to_vec()), "{names:?}");
    // An entry with no creation time: the last-write time stands for it (as Wine answers).
    #[cfg(target_os = "linux")]
    {
        assert!(std::fs::metadata("/proc/version")
            .unwrap()
            .created()
            .is_err());
        e.mem.set_cstr(name, br"Z:\proc\version");
        let data = e.mem.alloc(0x140);
        let found = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data));
        assert_ne!(found, INVALID_HANDLE_VALUE);
        let time = |at: u32| (e.mem.u32(data + at), e.mem.u32(data + at + 4));
        assert_eq!(time(4), time(0x14), "creation = last write");
        assert_ne!(time(4), (0, 0));
        find_close(&mut e, found);
    }
}

/// Linux and macOS: names Windows cannot hold in a folder (a `:`, a `\`, a dot or space at
/// the end, `NUL`) are not shown to the game, and naming them opens nothing else and stops
/// nothing.
#[cfg(not(windows))]
#[test]
fn names_windows_cannot_hold_are_not_shown_or_opened() {
    let dir = std::env::temp_dir().join(format!("nv-rs-unholdable-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for held in [
        "Mod: Part 2.esp",
        r"a\b.esp",
        "c.esp.",
        "d.esp ",
        "NUL",
        "a?b.esp",
        "a*b.esp",
        "g.esp",
    ] {
        std::fs::write(dir.join(held), held.as_bytes()).unwrap();
    }
    let game = engine_core::exe::game_view(&dir.to_string_lossy());
    let mut e = Engine::new();
    let names = listed(&mut e, &format!(r"{game}\*"));
    assert_eq!(names, [b".".to_vec(), b"..".to_vec(), b"g.esp".to_vec()]);
    let name = e.mem.alloc(0x400);
    for spelled in ["Mod: Part 2.esp", "c.esp.", "d.esp ", "a?b.esp"] {
        e.mem
            .set_cstr(name, format!(r"{game}\{spelled}").as_bytes());
        let h = create_file_a(
            &mut e,
            Ptr::new(name),
            GENERIC_READ,
            1,
            0,
            OPEN_EXISTING,
            0x80,
            0,
        );
        assert_eq!(h, INVALID_HANDLE_VALUE, "{spelled:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Linux and macOS: a name outside ASCII (UTF-8 on the disk) is listed in code page 1252's
/// bytes, and those bytes open it, as on Windows.
#[cfg(not(windows))]
#[test]
fn a_name_outside_ascii_is_listed_and_opened_by_its_code_page_bytes() {
    let dir = std::env::temp_dir().join(format!("nv-rs-cp1252-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Caf\u{e9}.esp"), b"cafe").unwrap();
    let game = engine_core::exe::game_view(&dir.to_string_lossy());
    let mut e = Engine::new();
    let names = listed(&mut e, &format!(r"{game}\*.esp"));
    assert_eq!(names, [b"Caf\xe9.esp".to_vec()]);
    let name = e.mem.alloc(0x400);
    let mut path = format!(r"{game}\").into_bytes();
    path.extend_from_slice(&names[0]);
    e.mem.set_cstr(name, &path);
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        1,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_ne!(h, INVALID_HANDLE_VALUE);
    let buf = e.mem.alloc(16);
    let got = e.mem.alloc(4);
    assert_eq!(read_file(&mut e, h, Ptr::new(buf), 16, Ptr::new(got), 0), 1);
    assert_eq!(e.mem.bytes(buf, e.mem.u32(got)), b"cafe".to_vec());
    super::super::close_handle(&mut e, h);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Linux and macOS: a symbolic link is described by what it links to, as Wine does: a link
/// to a file with the file's size and times, a link to a folder as a folder (and a reparse
/// point); a link whose target is gone is left out. The listing, the one-name search and the
/// run's record of the file agree.
#[cfg(unix)]
#[test]
fn links_are_described_by_what_they_link_to() {
    let dir = std::env::temp_dir().join(format!("nv-rs-links-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Mods").join("sub")).unwrap();
    let data = dir.join("Data");
    std::fs::create_dir_all(&data).unwrap();
    let plugin = dir.join("Mods").join("real.esp");
    std::fs::write(&plugin, b"plugin").unwrap();
    let then = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
    std::fs::File::options()
        .write(true)
        .open(&plugin)
        .unwrap()
        .set_modified(then)
        .unwrap();
    std::os::unix::fs::symlink(&plugin, data.join("linked.esp")).unwrap();
    std::os::unix::fs::symlink(dir.join("Mods").join("sub"), data.join("Textures")).unwrap();
    std::os::unix::fs::symlink(dir.join("gone.esp"), data.join("dangling.esp")).unwrap();
    let game = engine_core::exe::game_view(&dir.to_string_lossy());
    let mut e = Engine::new();
    let pattern = e.mem.alloc(0x400);
    e.mem
        .set_cstr(pattern, format!(r"{game}\Data\*").as_bytes());
    let found_at = e.mem.alloc(0x140);
    let h = find_first_file_a(&mut e, Ptr::new(pattern), Ptr::new(found_at));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    let mut entries = Vec::new();
    loop {
        entries.push((
            e.mem.cstr(found_at + 0x2c),
            e.mem.u32(found_at),
            e.mem.u32(found_at + 0x20),
            u64::from(e.mem.u32(found_at + 0x14)) | (u64::from(e.mem.u32(found_at + 0x18)) << 32),
        ));
        if find_next_file_a(&mut e, h, Ptr::new(found_at)) == 0 {
            break;
        }
    }
    find_close(&mut e, h);
    let names: Vec<&[u8]> = entries.iter().map(|x| x.0.as_slice()).collect();
    assert_eq!(names, [b".".as_slice(), b"..", b"linked.esp", b"Textures"]);
    let then_ticks = filetime(then);
    assert_eq!(
        entries[2].1, FILE_ATTRIBUTE_ARCHIVE,
        "a link to a file is the file"
    );
    assert_eq!((entries[2].2, entries[2].3), (6, then_ticks));
    assert_eq!(
        entries[3].1,
        FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT
    );
    // The one-name search answers the same; a link whose target is gone is not found.
    e.mem
        .set_cstr(pattern, format!(r"{game}\Data\LINKED.ESP").as_bytes());
    let h = find_first_file_a(&mut e, Ptr::new(pattern), Ptr::new(found_at));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.mem.u32(found_at + 0x20), 6);
    find_close(&mut e, h);
    e.mem
        .set_cstr(pattern, format!(r"{game}\Data\textures").as_bytes());
    let h = find_first_file_a(&mut e, Ptr::new(pattern), Ptr::new(found_at));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(
        e.mem.u32(found_at),
        FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT
    );
    find_close(&mut e, h);
    e.mem
        .set_cstr(pattern, format!(r"{game}\Data\dangling.esp").as_bytes());
    let h = find_first_file_a(&mut e, Ptr::new(pattern), Ptr::new(found_at));
    assert_eq!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
    // The run's record of a player's file agrees with the listing.
    let entry = player_entry(format!(r"{game}\Data\linked.esp").as_bytes()).unwrap();
    assert_eq!(
        (entry.attributes, entry.size, entry.written),
        (FILE_ATTRIBUTE_ARCHIVE, 6, then_ticks)
    );
    let folder = player_entry(format!(r"{game}\Data\Textures").as_bytes()).unwrap();
    assert_eq!(
        folder.attributes,
        FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Linux and macOS: two folders whose names differ only in case (`Textures` and `textures`,
/// one folder to Windows) give their files from either, the listing shows them as one folder
/// with a name in both once, and the search of one name answers the file the open takes. On a
/// file system that ignores case (macOS's by default, where there is one such folder), every
/// spelling of the folder is that one folder: listed once, its stored names answered.
#[cfg(not(windows))]
#[test]
fn twin_folders_are_one_folder_to_the_game() {
    let dir = std::env::temp_dir().join(format!("nv-rs-twins-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let upper = dir.join("Data").join("Textures");
    let lower = dir.join("Data").join("textures");
    std::fs::create_dir_all(&upper).unwrap();
    let game = engine_core::exe::game_view(&dir.to_string_lossy());
    let mut e = Engine::new();
    if std::fs::create_dir(&lower).is_err() {
        // A file system that ignores case: `textures` is `Textures`.
        std::fs::write(upper.join("a.dds"), b"upper a").unwrap();
        let names = listed(&mut e, &format!(r"{game}\data\TEXTURES\*"));
        assert_eq!(names, [b".".to_vec(), b"..".to_vec(), b"a.dds".to_vec()]);
        let names = listed(&mut e, &format!(r"{game}\DATA\textures\A.DDS"));
        assert_eq!(names, [b"a.dds".to_vec()]);
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    std::fs::write(upper.join("a.dds"), b"upper a").unwrap();
    std::fs::write(lower.join("A.DDS"), b"lower a").unwrap();
    std::fs::write(lower.join("b.dds"), b"lower b").unwrap();
    // `.` and `..` once, from the first folder.
    let names = listed(&mut e, &format!(r"{game}\Data\Textures\*"));
    assert_eq!(
        names,
        [
            b".".to_vec(),
            b"..".to_vec(),
            b"a.dds".to_vec(),
            b"b.dds".to_vec()
        ]
    );
    let name = e.mem.alloc(0x400);
    let read = |e: &mut Engine, path: String| -> Option<Vec<u8>> {
        e.mem.set_cstr(name, path.as_bytes());
        let h = create_file_a(
            e,
            Ptr::new(name),
            GENERIC_READ,
            1,
            0,
            OPEN_EXISTING,
            0x80,
            0,
        );
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let buf = e.mem.alloc(16);
        let got = e.mem.alloc(4);
        read_file(e, h, Ptr::new(buf), 16, Ptr::new(got), 0);
        super::super::close_handle(e, h);
        Some(e.mem.bytes(buf, e.mem.u32(got)))
    };
    // Only in the second folder: found by any spelling, also one naming the first exactly.
    for spelled in [
        r"Data\Textures\b.dds",
        r"DATA\TEXTURES\B.DDS",
        r"data\textures\b.dds",
    ] {
        assert_eq!(
            read(&mut e, format!(r"{game}\{spelled}")),
            Some(b"lower b".to_vec()),
            "{spelled}"
        );
    }
    // In both: the first folder the open tries holds it.
    assert_eq!(
        read(&mut e, format!(r"{game}\Data\Textures\A.dds")),
        Some(b"upper a".to_vec())
    );
    // The listing: one folder, `a.dds` once (the first folder's, which that open took).
    e.mem
        .set_cstr(name, format!(r"{game}\Data\Textures\*.dds").as_bytes());
    let data = e.mem.alloc(0x140);
    let found = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data));
    assert_ne!(found, INVALID_HANDLE_VALUE);
    let mut names = vec![e.mem.cstr(data + 0x2c)];
    let mut sizes = vec![e.mem.u32(data + 0x20)];
    while find_next_file_a(&mut e, found, Ptr::new(data)) != 0 {
        names.push(e.mem.cstr(data + 0x2c));
        sizes.push(e.mem.u32(data + 0x20));
    }
    find_close(&mut e, found);
    assert_eq!(names, [b"a.dds".to_vec(), b"b.dds".to_vec()]);
    assert_eq!(sizes, [7, 7]);
    // The search of one name answers the name of the file the open takes.
    e.mem
        .set_cstr(name, format!(r"{game}\Data\Textures\A.DDS").as_bytes());
    let found = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data));
    assert_ne!(found, INVALID_HANDLE_VALUE);
    assert_eq!(e.mem.cstr(data + 0x2c), b"a.dds".to_vec());
    find_close(&mut e, found);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file of the player's opened for reading only is read where the reads ask, not copied:
/// the crate's own manifest stands in for one.
#[test]
fn searches_match_and_order_as_measured() {
    // The measured directory (findfile-2026-10-23.txt) by its names.
    let names = [
        "A.esm",
        "b.ESM",
        "c.esm.bak",
        "d.esmx",
        "Z_long_name_file.esm",
        "e.es",
        "f.esp",
        "_under.esm",
        "10.esm",
        "2.esm",
        "aa.esm",
        "Ab.esm",
        "a b.esm",
        "g.esm",
    ];
    let found = |pattern: &[u8]| {
        let mut v: Vec<&str> = names
            .iter()
            .copied()
            .filter(|n| search_finds_with_short_names(pattern, n, "test"))
            .collect();
        v.sort_by_key(|n| n.to_ascii_uppercase());
        v
    };
    let search_finds = search_finds_with_short_names;
    assert_eq!(
        found(b"*.esm"),
        [
            "10.esm",
            "2.esm",
            "a b.esm",
            "A.esm",
            "aa.esm",
            "Ab.esm",
            "b.ESM",
            "d.esmx",
            "g.esm",
            "Z_long_name_file.esm",
            "_under.esm"
        ]
    );
    assert_eq!(found(b"*.esp"), ["f.esp"]);
    assert_eq!(
        found(b"*.ES?").len(),
        13,
        "e.es and f.esp too, not c.esm.bak"
    );
    assert!(found(b"x*.esm").is_empty());
    assert_eq!(found(b"?.esm"), ["2.esm", "A.esm", "b.ESM", "g.esm"]);
    assert!(search_finds(b"*", ".", "test") && search_finds(b"*", "..", "test"));
    assert!(!search_finds(b"*.esm", "..", "test"));
    assert_eq!(short_extension("d.esmx").as_deref(), Some("ESM"));
    assert_eq!(short_extension("A.esm"), None);
    assert_eq!(short_extension("c.esm.bak").as_deref(), Some("BAK"));
}

/// The measured directory again, on a volume without short names (Linux and macOS, or a
/// Windows volume with 8.3 name creation off): only the long names match, so `*.esm` no
/// longer finds `d.esmx` (its `D6104~1.ESM` does not exist) and nothing stops the run.
#[test]
fn searches_without_short_names_match_long_names_only() {
    let names = [
        "A.esm",
        "b.ESM",
        "c.esm.bak",
        "d.esmx",
        "Z_long_name_file.esm",
        "e.es",
        "f.esp",
        "a b.esm",
        "g.esm",
    ];
    let found = |pattern: &[u8]| -> Vec<&str> {
        names
            .iter()
            .copied()
            .filter(|n| search_finds_long_names(pattern, n))
            .collect()
    };
    assert_eq!(
        found(b"*.esm"),
        ["A.esm", "b.ESM", "Z_long_name_file.esm", "a b.esm", "g.esm"]
    );
    assert_eq!(
        found(b"*.ES?"),
        [
            "A.esm",
            "b.ESM",
            "Z_long_name_file.esm",
            "e.es",
            "f.esp",
            "a b.esm",
            "g.esm"
        ]
    );
    assert_eq!(found(b"?.esm"), ["A.esm", "b.ESM", "g.esm"]);
    assert!(search_finds_long_names(b"*", "."));
    assert!(!search_finds_long_names(b"*.esm", ".."));
    // Windows' rewrites: `*.*` is `*`; a trailing dot finds a name with no extension.
    assert!(search_finds_long_names(b"*.*", "README"));
    assert!(search_finds_long_names(b"*.*", "A.esm"));
    assert!(search_finds_long_names(b"README.", "readme"));
    assert!(search_finds_long_names(b"*.", "README"));
    assert!(!search_finds_long_names(b"*.", "A.esm"));
    assert!(search_finds_long_names(b"A.esm.", "A.esm"));
    // Off Windows the search is this one.
    #[cfg(not(windows))]
    for pattern in [&b"*.esm"[..], b"*.ES?", b"?.esm", b"x*.esm", b"*"] {
        for name in names {
            assert_eq!(
                search_finds(pattern, name, "test"),
                search_finds_long_names(pattern, name)
            );
        }
    }
}

/// The game's Data folder of a default Steam install searched with the pre-order pack and
/// add-on archive patterns the game builds (`ClassicPack*.bsa` and the like, the first Linux
/// start's stop, 2026-11-17): exactly the long-name matches, never a stop. On a volume with
/// short names the same patterns stop the run (the measured matcher cannot tell
/// `CARAVA~1.BSA` from what `ClassicPack*` asks), so Windows lists the player's folder with
/// Windows' own search.
#[test]
fn the_data_folder_pack_searches_find_long_names_only() {
    let data = [
        "CaravanPack - Main.bsa",
        "ClassicPack - Main.bsa",
        "MercenaryPack - Main.bsa",
        "TribalPack - Main.bsa",
        "DeadMoney - Main.bsa",
        "DeadMoney - Sounds.bsa",
        "HonestHearts - Main.bsa",
        "Fallout - Meshes.bsa",
        "Fallout - Textures.bsa",
        "Update.bsa",
        "FalloutNV.esm",
        "CaravanPack.esm",
        "ClassicPack.esm",
        "DeadMoney.esm",
    ];
    let found = |pattern: &[u8]| -> Vec<&str> {
        data.iter()
            .copied()
            .filter(|n| search_finds_long_names(pattern, n))
            .collect()
    };
    assert_eq!(found(b"ClassicPack*.bsa"), ["ClassicPack - Main.bsa"]);
    assert_eq!(found(b"CaravanPack*.bsa"), ["CaravanPack - Main.bsa"]);
    assert_eq!(found(b"MercenaryPack*.bsa"), ["MercenaryPack - Main.bsa"]);
    assert_eq!(found(b"TribalPack*.bsa"), ["TribalPack - Main.bsa"]);
    assert_eq!(
        found(b"DeadMoney*.bsa"),
        ["DeadMoney - Main.bsa", "DeadMoney - Sounds.bsa"]
    );
    assert_eq!(found(b"GunRunnersArsenal*.bsa"), Vec::<&str>::new());
    assert_eq!(found(b"*.esm").len(), 4);
    // The volume with short names: the case the first start stopped on.
    let stopped = std::panic::catch_unwind(|| {
        search_finds_with_short_names(b"ClassicPack*.bsa", "CaravanPack - Main.bsa", "test")
    });
    assert!(stopped.is_err());
}

/// Linux and macOS: the same Data folder on the disk, searched through `FindFirstFileA` as
/// the game searches it: each pattern lists exactly its long-name matches, in NTFS's order.
#[cfg(not(windows))]
#[test]
fn the_data_folder_pack_searches_list_on_this_system() {
    let dir = std::env::temp_dir().join(format!("nv-rs-packs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let data = dir.join("Data");
    std::fs::create_dir_all(&data).unwrap();
    for name in [
        "CaravanPack - Main.bsa",
        "ClassicPack - Main.bsa",
        "MercenaryPack - Main.bsa",
        "TribalPack - Main.bsa",
        "DeadMoney - Main.bsa",
        "DeadMoney - Sounds.bsa",
        "Fallout - Meshes.bsa",
    ] {
        std::fs::write(data.join(name), b"bsa").unwrap();
    }
    let game = engine_core::exe::game_view(&dir.to_string_lossy());
    let mut e = Engine::new();
    let mut list = |pattern: &str| listed(&mut e, &format!(r"{game}\Data\{pattern}"));
    assert_eq!(
        list("ClassicPack*.bsa"),
        [b"ClassicPack - Main.bsa".to_vec()]
    );
    assert_eq!(
        list("CaravanPack*.bsa"),
        [b"CaravanPack - Main.bsa".to_vec()]
    );
    assert_eq!(
        list("MercenaryPack*.bsa"),
        [b"MercenaryPack - Main.bsa".to_vec()]
    );
    assert_eq!(list("TribalPack*.bsa"), [b"TribalPack - Main.bsa".to_vec()]);
    assert_eq!(
        list("DeadMoney*.bsa"),
        [
            b"DeadMoney - Main.bsa".to_vec(),
            b"DeadMoney - Sounds.bsa".to_vec()
        ]
    );
    assert!(list("OldWorldBlues*.bsa").is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Linux and macOS: Windows' two pattern rewrites, through `FindFirstFileA` over a folder
/// with a dotless file and a dotless folder: `*.*` lists everything as `*` does, and a
/// pattern ending in a dot finds the names with no extension.
#[cfg(not(windows))]
#[test]
fn star_dot_star_and_a_trailing_dot_find_dotless_names() {
    let dir = std::env::temp_dir().join(format!("nv-rs-dotless-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Menus")).unwrap();
    std::fs::write(dir.join("README"), b"r").unwrap();
    std::fs::write(dir.join("a.txt"), b"a").unwrap();
    let game = engine_core::exe::game_view(&dir.to_string_lossy());
    let mut e = Engine::new();
    let mut list = |pattern: &str| listed(&mut e, &format!(r"{game}\{pattern}"));
    let all: Vec<Vec<u8>> = [".", "..", "a.txt", "Menus", "README"]
        .iter()
        .map(|n| n.as_bytes().to_vec())
        .collect();
    assert_eq!(list("*"), all);
    assert_eq!(list("*.*"), all);
    assert_eq!(list("README."), [b"README".to_vec()]);
    assert_eq!(list("menus."), [b"Menus".to_vec()]);
    assert_eq!(
        list("*."),
        [
            b".".to_vec(),
            b"..".to_vec(),
            b"Menus".to_vec(),
            b"README".to_vec()
        ]
    );
    assert!(list("a.txt.").len() == 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_wildcard_search_lists_then_runs_out() {
    let mut e = Engine::new();
    let name = e.mem.alloc(0x200);
    let pattern = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.*");
    e.mem.set_cstr(name, pattern.as_bytes());
    let data = e.mem.alloc(0x140);
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.mem.cstr(data + 0x2c), b"Cargo.toml".to_vec());
    e.kernel.last_error = 0;
    assert_eq!(find_next_file_a(&mut e, h, Ptr::new(data)), 0);
    assert_eq!(e.kernel.last_error, ERROR_NO_MORE_FILES);
    assert_eq!(find_close(&mut e, h), 1);
    let none = concat!(env!("CARGO_MANIFEST_DIR"), "/NoSuch*.x");
    e.mem.set_cstr(name, none.as_bytes());
    assert_eq!(
        find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data)),
        INVALID_HANDLE_VALUE
    );
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
}

/// The game closes a search whether or not `FindFirstFileA` found anything (`007cbd62` in
/// the start menu's `007cbaf0`, also `00846ab0`, `00b00461`, `0085fd34`, `0085fdc4`,
/// `00da2805`): on a PC with no saves the start menu's check passes `INVALID_HANDLE_VALUE`.
/// Windows answers FALSE with `ERROR_INVALID_HANDLE` and raises nothing; on a search handle
/// TRUE, the last error left as it was (measured, 32-bit,
/// `build43-scratch/measure/small-fixes/findclose-2026-11-02.tsv`).
#[test]
fn find_close_after_a_search_that_found_nothing_answers_false() {
    let mut e = Engine::new();
    let name = e.mem.alloc(0x200);
    let data = e.mem.alloc(0x140);
    let none = concat!(env!("CARGO_MANIFEST_DIR"), "/NoSuch*.x");
    e.mem.set_cstr(name, none.as_bytes());
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data));
    assert_eq!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
    assert_eq!(find_close(&mut e, h), 0);
    assert_eq!(e.kernel.last_error, ERROR_INVALID_HANDLE);
    let pattern = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.*");
    e.mem.set_cstr(name, pattern.as_bytes());
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(data));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    e.kernel.last_error = 0x1234_5678;
    assert_eq!(find_close(&mut e, h), 1);
    assert_eq!(e.kernel.last_error, 0x1234_5678);
    assert!(!e.kernel.objects.contains_key(&h));
}

/// Any other number (0, a closed search, a file handle) stops the run: Windows reads it as
/// its own search record, so the answer depends on memory this layer does not model (on
/// this machine FALSE with `ERROR_NOACCESS` after an access violation it handles itself).
/// No call of the game's passes one.
#[test]
#[should_panic(expected = "not a search handle")]
fn find_close_on_a_handle_that_is_no_search_stops() {
    let mut e = Engine::new();
    find_close(&mut e, 0);
}

#[test]
fn compare_file_time_orders_the_64_bit_times() {
    let mut e = Engine::new();
    let a = e.mem.alloc(8);
    let b = e.mem.alloc(8);
    e.mem.set_u32(a + 4, 1);
    e.mem.set_u32(b, 0xffff_ffff);
    assert_eq!(compare_file_time(&mut e, Ptr::new(a), Ptr::new(b)), 1);
    assert_eq!(compare_file_time(&mut e, Ptr::new(b), Ptr::new(a)), -1);
    assert_eq!(compare_file_time(&mut e, Ptr::new(a), Ptr::new(a)), 0);
}

#[test]
fn a_read_only_open_reads_the_players_file_in_place() {
    let mut e = Engine::new();
    let real = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let bytes = std::fs::read(real).unwrap();
    let name = e.mem.alloc(0x200);
    e.mem.set_cstr(name, real.as_bytes());
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        1,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_SUCCESS);
    assert!(state!(e).disk.files.is_empty());
    assert_eq!(state!(e).disk.player.len(), 1);
    let end = set_file_pointer(&mut e, h, 0, Ptr::new(0), 2);
    assert_eq!(end as usize, bytes.len());
    assert_eq!(set_file_pointer(&mut e, h, 2, Ptr::new(0), 0), 2);
    let buffer = e.mem.alloc(0x10);
    let count = e.mem.alloc(4);
    assert_eq!(
        read_file(&mut e, h, Ptr::new(buffer), 5, Ptr::new(count), 0),
        1
    );
    assert_eq!(e.mem.u32(count), 5);
    assert_eq!(e.mem.bytes(buffer, 5), bytes[2..7].to_vec());
    // Past the end: success, nothing read.
    set_file_pointer(&mut e, h, 0, Ptr::new(0), 2);
    assert_eq!(
        read_file(&mut e, h, Ptr::new(buffer), 5, Ptr::new(count), 0),
        1
    );
    assert_eq!(e.mem.u32(count), 0);
    // FindFirstFileA describes it, in the case the directory keeps (asked in upper case).
    let upper = e.mem.alloc(0x200);
    let shouted = real.replace("Cargo.toml", "CARGO.TOML");
    e.mem.set_cstr(upper, shouted.as_bytes());
    let data = e.mem.alloc(0x140);
    e.mem.write(data, &[0xaa; 0x140]);
    e.kernel.last_error = 203;
    let find = find_first_file_a(&mut e, Ptr::new(upper), Ptr::new(data));
    assert_ne!(find, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, 203);
    assert_eq!(e.mem.u32(data + 0x20) as usize, bytes.len());
    assert_eq!(e.mem.u32(data + 0x1c), 0);
    assert_eq!(e.mem.u32(data) & FILE_ATTRIBUTE_DIRECTORY, 0);
    assert_ne!(e.mem.u32(data + 0x18), 0);
    assert_eq!(e.mem.cstr(data + 0x2c), b"Cargo.toml".to_vec());
    assert_eq!(e.mem.u8(data + 0x2c + 11), 0xaa);
    assert_eq!(find_close(&mut e, find), 1);
    // A missing file, and a file in a missing directory.
    let missing = e.mem.alloc(0x200);
    e.mem.set_cstr(
        missing,
        real.replace("Cargo.toml", "NoSuch.toml").as_bytes(),
    );
    let none = find_first_file_a(&mut e, Ptr::new(missing), Ptr::new(data));
    assert_eq!(
        (none, e.kernel.last_error),
        (INVALID_HANDLE_VALUE, ERROR_FILE_NOT_FOUND)
    );
    e.mem.set_cstr(
        missing,
        real.replace("Cargo.toml", "NoDir/x.toml").as_bytes(),
    );
    let none = find_first_file_a(&mut e, Ptr::new(missing), Ptr::new(data));
    assert_eq!(
        (none, e.kernel.last_error),
        (INVALID_HANDLE_VALUE, ERROR_PATH_NOT_FOUND)
    );
    // A write open still copies it into the run.
    let w = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE,
        0,
        0,
        OPEN_EXISTING,
        0x80,
        0,
    );
    assert_ne!(w, INVALID_HANDLE_VALUE);
    assert_eq!(state!(e).disk.files.len(), 1);
}
