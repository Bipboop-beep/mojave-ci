use super::*;

/// A scratch folder of the test's own under the system's temporary folder.
fn scratch(test: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("nv-rs-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A junction at `link` to `target` (`mklink /J`, which needs no privilege).
fn junction(link: &std::path::Path, target: &std::path::Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The measurement's code page, 1252, in place of the system's on this thread (so the tests
/// run the same on a machine of any code page).
fn code_page_1252() -> super::tests_code_pages::Page {
    super::tests_code_pages::Page::new(&super::tests_code_pages::CP1252)
}

/// Every entry a wildcard search answers: its name's bytes, attributes and `dwReserved0`.
fn search(e: &mut Engine, pattern: &[u8]) -> Vec<(Vec<u8>, u32, u32)> {
    let name = e.mem.alloc(0x200);
    e.mem.set_cstr(name, pattern);
    let data = e.mem.alloc(0x140);
    let h = find_first_file_a(e, Ptr::new(name), Ptr::new(data));
    let mut out = Vec::new();
    if h == INVALID_HANDLE_VALUE {
        return out;
    }
    loop {
        out.push((
            e.mem.cstr(data + 0x2c),
            e.mem.u32(data),
            e.mem.u32(data + 0x24),
        ));
        if find_next_file_a(e, h, Ptr::new(data)) == 0 {
            break;
        }
    }
    find_close(e, h);
    out
}

/// A name outside ASCII comes back in the ANSI code page (an e acute as `E9`, a character the
/// page cannot hold as `?`, best fit where it has a near one) and opens again by those bytes
/// (the `?` form does not); a junction comes back as the link it is (directory, reparse
/// point, its tag); a link whose target is gone is listed and found by name without a stop.
#[test]
fn names_outside_ascii_and_links_are_answered_as_windows_answers_them() {
    let _page = code_page_1252();
    let dir = scratch("ansi");
    std::fs::write(dir.join("\u{e9}t\u{e9}.txt"), b"a").unwrap();
    std::fs::write(dir.join("\u{416}uk.txt"), b"a").unwrap();
    std::fs::write(dir.join("\u{142}odz.txt"), b"a").unwrap();
    std::fs::create_dir(dir.join("target")).unwrap();
    let joined = junction(&dir.join("junction"), &dir.join("target"));
    std::fs::write(dir.join("gone.txt"), b"a").unwrap();
    let linked =
        std::os::windows::fs::symlink_file(dir.join("gone.txt"), dir.join("dangling.txt")).is_ok();
    if !linked {
        eprintln!("SKIPPED (not a pass): no symbolic link could be made here (no Developer Mode or privilege): the dangling-link half did not run");
    }
    std::fs::remove_file(dir.join("gone.txt")).unwrap();
    let mut e = Engine::new();
    let shown = dir.to_string_lossy().into_owned();
    let mut all = shown.clone().into_bytes();
    all.extend_from_slice(b"\\*");
    let found = search(&mut e, &all);
    let names: Vec<&[u8]> = found.iter().map(|f| f.0.as_slice()).collect();
    assert!(names.contains(&&b"\xe9t\xe9.txt"[..]), "{names:?}");
    assert!(names.contains(&&b"?uk.txt"[..]));
    assert!(names.contains(&&b"lodz.txt"[..]));
    assert!(joined, "a junction needs no privilege");
    let j = found.iter().find(|f| f.0 == b"junction").unwrap();
    assert_eq!(j.1 & 0x410, 0x410);
    assert_eq!(j.2, 0xa000_0003);
    let plain = found.iter().find(|f| f.0 == b"target").unwrap();
    assert_eq!(plain.2, 0, "no tag on an ordinary entry");
    if linked {
        let l = found.iter().find(|f| f.0 == b"dangling.txt").unwrap();
        assert_ne!(l.1 & FILE_ATTRIBUTE_REPARSE_POINT, 0);
        assert_eq!(l.2, 0xa000_000c);
        let mut one = shown.clone().into_bytes();
        one.extend_from_slice(b"\\dangling.txt");
        assert_eq!(search(&mut e, &one).len(), 1);
    }
    // Opened by the bytes the search gave; the `?` form opens nothing.
    let open = |e: &mut Engine, name: &[u8]| {
        let at = e.mem.alloc(0x200);
        let mut full = shown.clone().into_bytes();
        full.push(b'\\');
        full.extend_from_slice(name);
        e.mem.set_cstr(at, &full);
        let h = create_file_a(e, Ptr::new(at), GENERIC_READ, 3, 0, OPEN_EXISTING, 0x80, 0);
        h != INVALID_HANDLE_VALUE
    };
    assert!(open(&mut e, b"\xe9t\xe9.txt"));
    assert!(!open(&mut e, b"?uk.txt"));
    assert_eq!(
        e.kernel.last_error, ERROR_INVALID_NAME,
        "the ? form: an invalid name"
    );
    // The single name, by its ANSI bytes (no wildcard).
    let mut one = shown.clone().into_bytes();
    one.extend_from_slice(b"\\\xe9t\xe9.txt");
    let single = search(&mut e, &one);
    assert_eq!(single.len(), 1);
    assert_eq!(single[0].0, b"\xe9t\xe9.txt");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A folder below the run's own, walked by a relative path through the import slots, as the
/// game's code calls them: each file is opened and read by the name the search gave. A name
/// outside ASCII opens by its ANSI bytes, one the code page cannot hold (`?`) does not; a
/// junction and (where links can be made) a link whose target is gone are listed as reparse
/// points and stop nothing.
#[test]
fn a_folder_is_walked_and_read_through_the_import_slots() {
    const CREATE_FILE: u32 = 0x00fd_f088;
    const READ_FILE: u32 = 0x00fd_f080;
    const CLOSE_HANDLE: u32 = 0x00fd_f07c;
    const FIND_FIRST_FILE: u32 = 0x00fd_f070;
    const FIND_NEXT_FILE: u32 = 0x00fd_f068;
    const FIND_CLOSE: u32 = 0x00fd_f064;
    let _page = code_page_1252();
    let dir = scratch("folder-walk");
    let folder = dir.join("data").join("texts");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("plain.txt"), b"plain").unwrap();
    std::fs::write(folder.join("\u{e9}t\u{e9}.txt"), b"accents").unwrap();
    std::fs::write(folder.join("\u{416}uk.txt"), b"x").unwrap();
    let outside = dir.join("outside");
    std::fs::create_dir(&outside).unwrap();
    assert!(junction(&folder.join("Junction"), &outside));
    std::fs::write(dir.join("gone.txt"), b"x").unwrap();
    let linked =
        std::os::windows::fs::symlink_file(dir.join("gone.txt"), folder.join("dangling.txt"))
            .is_ok();
    if !linked {
        eprintln!("SKIPPED (not a pass): no symbolic link could be made here: the walk ran without the dangling link");
    }
    std::fs::remove_file(dir.join("gone.txt")).unwrap();
    crate::imports();
    let mut e = Engine::new();
    e.kernel.current_directory = dir.to_string_lossy().into_owned().into_bytes();
    let imports: Vec<engine_core::exe::Import> = [
        (CREATE_FILE, "CreateFileA"),
        (READ_FILE, "ReadFile"),
        (CLOSE_HANDLE, "CloseHandle"),
        (FIND_FIRST_FILE, "FindFirstFileA"),
        (FIND_NEXT_FILE, "FindNextFileA"),
        (FIND_CLOSE, "FindClose"),
    ]
    .iter()
    .map(|&(slot, name)| engine_core::exe::Import {
        slot,
        dll: "KERNEL32.dll".into(),
        name: name.into(),
    })
    .collect();
    assert_eq!(e.register_imports(&imports), imports.len());
    let path = e.mem.alloc(0x200);
    let data = e.mem.alloc(0x140);
    let buffer = e.mem.alloc(0x20);
    let got = e.mem.alloc(4);
    let (mut read, mut refused, mut links) = (Vec::new(), Vec::new(), Vec::new());
    e.mem.set_cstr(path, b"data/texts/*");
    let search = e.call(FIND_FIRST_FILE, &[path, data]).u32();
    assert_ne!(search, INVALID_HANDLE_VALUE);
    loop {
        let (name, attributes) = (e.mem.cstr(data + 0x2c), e.mem.u32(data));
        if attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            links.push(name);
        } else if name != b"." && name != b".." {
            e.mem.set_cstr(path, &[&b"data/texts/"[..], &name].concat());
            let words = [path, GENERIC_READ, 1, 0, OPEN_EXISTING, 0x80, 0];
            let file = e.call(CREATE_FILE, &words).u32();
            if file == INVALID_HANDLE_VALUE {
                refused.push(name);
            } else {
                assert_ne!(e.call(READ_FILE, &[file, buffer, 0x20, got, 0]).u32(), 0);
                read.push((name, e.mem.bytes(buffer, e.mem.u32(got))));
                e.call(CLOSE_HANDLE, &[file]);
            }
        }
        if e.call(FIND_NEXT_FILE, &[search, data]).u32() == 0 {
            break;
        }
    }
    e.call(FIND_CLOSE, &[search]);
    read.sort();
    links.sort();
    assert_eq!(
        read,
        [
            (b"plain.txt".to_vec(), b"plain".to_vec()),
            (b"\xe9t\xe9.txt".to_vec(), b"accents".to_vec())
        ]
    );
    assert_eq!(refused, [b"?uk.txt".to_vec()]);
    let mut want = vec![b"Junction".to_vec()];
    if linked {
        want.push(b"dangling.txt".to_vec());
    }
    assert_eq!(links, want);
    let _ = std::fs::remove_dir_all(&dir);
}
