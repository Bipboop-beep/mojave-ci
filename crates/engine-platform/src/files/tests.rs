use super::*;

fn engine() -> (Engine, u32) {
    let mut e = Engine::new();
    let name = e.mem.alloc(0x40);
    e.mem.write(name, b"C:\\Some\\RendererInfo.txt\0");
    (e, name)
}

#[test]
fn create_always_makes_then_reports_an_existing_file() {
    let (mut e, name) = engine();
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE,
        0,
        0,
        CREATE_ALWAYS,
        0x80,
        0,
    );
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, 0);
    assert_eq!(get_file_type(&mut e, h), FILE_TYPE_DISK);
    let h2 = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE,
        0,
        0,
        CREATE_ALWAYS,
        0x80,
        0,
    );
    assert_ne!(h2, h);
    assert_eq!(e.kernel.last_error, ERROR_ALREADY_EXISTS);
    assert_eq!(
        create_file_a(
            &mut e,
            Ptr::new(name),
            GENERIC_WRITE,
            0,
            0,
            CREATE_NEW,
            0,
            0
        ),
        INVALID_HANDLE_VALUE
    );
    assert_eq!(e.kernel.last_error, ERROR_FILE_EXISTS);
}

#[test]
fn writes_seeks_and_reads_back() {
    let (mut e, name) = engine();
    let rw = GENERIC_READ | GENERIC_WRITE;
    let h = create_file_a(&mut e, Ptr::new(name), rw, 0, 0, OPEN_ALWAYS, 0, 0);
    let buffer = e.mem.alloc(0x20);
    let count = e.mem.alloc(4);
    e.mem.write(buffer, b"abcdef");
    assert_eq!(
        write_file(&mut e, h, Ptr::new(buffer), 6, Ptr::new(count), 0),
        1
    );
    assert_eq!(e.mem.u32(count), 6);
    // From the end, -2: position 4.
    assert_eq!(
        set_file_pointer(&mut e, h, (-2i32) as u32, Ptr::new(0), 2),
        4
    );
    assert_eq!(
        read_file(&mut e, h, Ptr::new(buffer + 0x10), 8, Ptr::new(count), 0),
        1
    );
    assert_eq!(e.mem.u32(count), 2);
    assert_eq!(e.mem.bytes(buffer + 0x10, 2), b"ef".to_vec());
    // At the end: success, nothing read.
    assert_eq!(
        read_file(&mut e, h, Ptr::new(buffer), 8, Ptr::new(count), 0),
        1
    );
    assert_eq!(e.mem.u32(count), 0);
    // Before the start fails and keeps the position.
    assert_eq!(
        set_file_pointer(&mut e, h, (-100i32) as u32, Ptr::new(0), 1),
        INVALID_SET_FILE_POINTER
    );
    assert_eq!(e.kernel.last_error, ERROR_NEGATIVE_SEEK);
    // A seek past the end leaves a gap of zeros.
    assert_eq!(set_file_pointer(&mut e, h, 8, Ptr::new(0), 0), 8);
    write_file(&mut e, h, Ptr::new(buffer), 1, Ptr::new(count), 0);
    let path = key(b"c:/some/rendererinfo.txt");
    assert_eq!(state!(e).disk.files[&path], b"abcdef\0\0a".to_vec());
    assert_eq!(super::super::close_handle(&mut e, h), 1);
    assert_eq!(get_file_type(&mut e, h), FILE_TYPE_UNKNOWN);
    assert_eq!(e.kernel.last_error, ERROR_INVALID_HANDLE);
}

/// The hitch log's counts (`engine_core::hitch`): a file opened, and the bytes a read gave, on main's side (this
/// thread is no other game thread). (Other tests open files meanwhile: at least.)
#[test]
fn opens_and_reads_count_for_the_hitch_log() {
    use engine_core::hitch::{since, snapshot, Count};
    let (mut e, name) = engine();
    let rw = GENERIC_READ | GENERIC_WRITE;
    let before = snapshot();
    let h = create_file_a(&mut e, Ptr::new(name), rw, 0, 0, OPEN_ALWAYS, 0, 0);
    let buffer = e.mem.alloc(0x2000);
    let count = e.mem.alloc(4);
    write_file(&mut e, h, Ptr::new(buffer), 0x1800, Ptr::new(count), 0);
    set_file_pointer(&mut e, h, 0, Ptr::new(0), 0);
    assert_eq!(
        read_file(&mut e, h, Ptr::new(buffer), 0x1000, Ptr::new(count), 0),
        1
    );
    let d = since(&snapshot(), &before);
    assert!(d[Count::FilesOpenedMain as usize] >= 1);
    assert!(d[Count::BytesReadMain as usize] >= 0x1000);
    super::super::close_handle(&mut e, h);
}

#[test]
fn a_read_only_handle_refuses_writes() {
    let (mut e, name) = engine();
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE,
        0,
        0,
        CREATE_NEW,
        0,
        0,
    );
    super::super::close_handle(&mut e, h);
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        0,
        0,
        OPEN_EXISTING,
        0,
        0,
    );
    let buffer = e.mem.alloc(4);
    assert_eq!(
        write_file(&mut e, h, Ptr::new(buffer), 1, Ptr::new(0), 0),
        0
    );
    assert_eq!(e.kernel.last_error, ERROR_ACCESS_DENIED);
}

/// Was `opening_a_file_the_game_did_not_make_stops` (the open stopped the run); a missing
/// file now fails as Windows answers it (measured).
#[test]
fn opening_a_missing_file_fails_as_windows_does() {
    let (mut e, name) = engine();
    // `C:\Some` is not there: the path is missing.
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        0,
        0,
        OPEN_EXISTING,
        0,
        0,
    );
    assert_eq!(
        (h, e.kernel.last_error),
        (INVALID_HANDLE_VALUE, ERROR_PATH_NOT_FOUND)
    );
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_READ,
        0,
        0,
        TRUNCATE_EXISTING,
        0,
        0,
    );
    assert_eq!(
        (h, e.kernel.last_error),
        (INVALID_HANDLE_VALUE, ERROR_INVALID_PARAMETER)
    );
    // In a directory that exists (the crate's own): the file is missing.
    let missing = e.mem.alloc(0x200);
    let text = concat!(env!("CARGO_MANIFEST_DIR"), "/NoSuch.txt");
    e.mem.set_cstr(missing, text.as_bytes());
    let h = create_file_a(
        &mut e,
        Ptr::new(missing),
        GENERIC_READ,
        0,
        0,
        OPEN_EXISTING,
        0,
        0,
    );
    assert_eq!(
        (h, e.kernel.last_error),
        (INVALID_HANDLE_VALUE, ERROR_FILE_NOT_FOUND)
    );
}

#[test]
fn directories_copies_and_deletes_stay_in_the_run() {
    let (mut e, name) = engine();
    let dir = e.mem.alloc(0x40);
    e.mem.set_cstr(dir, br"Q:\nv-rs-test-dir");
    assert_eq!(
        get_file_attributes_a(&mut e, Ptr::new(dir)),
        INVALID_FILE_ATTRIBUTES
    );
    assert_eq!(create_directory_a(&mut e, Ptr::new(dir), 0), 1);
    assert_eq!(
        get_file_attributes_a(&mut e, Ptr::new(dir)),
        FILE_ATTRIBUTE_DIRECTORY
    );
    assert_eq!(create_directory_a(&mut e, Ptr::new(dir), 0), 0);
    assert_eq!(e.kernel.last_error, ERROR_ALREADY_EXISTS);
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE,
        0,
        0,
        CREATE_NEW,
        0,
        0,
    );
    let buffer = e.mem.alloc(4);
    e.mem.write(buffer, b"ab");
    write_file(&mut e, h, Ptr::new(buffer), 2, Ptr::new(0), 0);
    let copy = e.mem.alloc(0x40);
    e.mem.set_cstr(copy, br"Q:\nv-rs-test-dir\copy.txt");
    assert_eq!(copy_file_a(&mut e, Ptr::new(name), Ptr::new(copy), 1), 1);
    assert_eq!(copy_file_a(&mut e, Ptr::new(name), Ptr::new(copy), 1), 0);
    assert_eq!(e.kernel.last_error, ERROR_FILE_EXISTS);
    assert_eq!(
        read_whole(&e, br"q:\NV-RS-TEST-DIR\copy.txt"),
        Some(b"ab".to_vec())
    );
    assert_eq!(delete_file_a(&mut e, Ptr::new(copy)), 1);
    assert_eq!(delete_file_a(&mut e, Ptr::new(copy)), 0);
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
    assert_eq!(delete_file_a(&mut e, Ptr::new(dir)), 0);
    assert_eq!(e.kernel.last_error, ERROR_ACCESS_DENIED);
}

/// Every change to the run's files in the platform's code stamps them (`Disk::changed`,
/// `Disk::gone`): the host's copy-out of saves looks only at the stamps, so a path that
/// changed a file without one would leave that save uncopied, silently. Each line outside the
/// tests that inserts into, removes from or writes through `disk.files` or `disk.deleted`
/// must have a `changed(` or `gone(` within five lines; and no other file of the crate
/// changes them outside its tests. A tripwire, not a guard: a local alias of the map or a
/// `mem::take` of it defeats this scan. The real guard would be private fields changed only
/// through methods that stamp.
#[test]
fn every_path_that_changes_the_runs_files_stamps_them() {
    let mutation = |line: &str| {
        [".files.", ".deleted."].iter().any(|field| {
            line.split(field).skip(1).any(|rest| {
                [
                    "insert(", "remove(", "entry(", "get_mut(", "clear(", "retain(", "append(",
                    "extend(",
                ]
                .iter()
                .any(|op| rest.starts_with(op))
            })
        })
    };
    let code: Vec<&str> = include_str!("../files.rs").lines().collect();
    let mut unstamped = Vec::new();
    for (i, line) in code.iter().enumerate() {
        if line.trim_start().starts_with("//") || !mutation(line) {
            continue;
        }
        let near = code[i.saturating_sub(5)..(i + 6).min(code.len())]
            .iter()
            .any(|l| l.contains("changed(") || l.contains("gone("));
        if !near {
            unstamped.push(format!("files.rs:{}: {}", i + 1, line.trim()));
        }
    }
    assert!(
        unstamped.is_empty(),
        "changes without a stamp: {unstamped:#?}"
    );
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == "files.rs" || !name.ends_with(".rs") || name.ends_with("_tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let code = text.split("#[cfg(test)]").next().unwrap_or("");
        for line in code.lines() {
            assert!(
                !(line.contains("disk") && mutation(line)),
                "{name} changes the run's files outside files.rs: {line}"
            );
        }
    }
}

/// Every change to the run's files moves the change count and stamps the file
/// (`Disk::changes`, `Disk::stamps`, what the host's copy-out of saves looks at each frame);
/// reading changes nothing; a file renamed away or deleted has no stamp.
#[test]
fn every_change_to_the_runs_files_is_counted_and_stamped() {
    let (mut e, name) = engine();
    let path = |e: &mut Engine, p: &[u8]| {
        let at = e.mem.alloc(0x40);
        e.mem.set_cstr(at, p);
        Ptr::new(at)
    };
    let dir = path(&mut e, br"Q:\nv-rs-stamp-dir");
    create_directory_a(&mut e, dir, 0);
    let changes = |e: &Engine| state_ref!(e).disk.changes;
    let stamp = |e: &Engine, k: &[u8]| state_ref!(e).disk.stamps.get(k).copied();
    let k = key(&full_path(&e, &e.mem.cstr(name)));
    let before = changes(&e);
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE | GENERIC_READ,
        0,
        0,
        CREATE_NEW,
        0,
        0,
    );
    let made = changes(&e);
    assert!(made > before, "made");
    assert_eq!(stamp(&e, &k), Some(made));
    let buffer = e.mem.alloc(4);
    e.mem.write(buffer, b"ab");
    write_file(&mut e, h, Ptr::new(buffer), 2, Ptr::new(0), 0);
    let written = changes(&e);
    assert!(written > made, "written");
    assert_eq!(stamp(&e, &k), Some(written));
    set_file_pointer(&mut e, h, 0, Ptr::new(0), 0);
    read_file(&mut e, h, Ptr::new(buffer), 2, Ptr::new(0), 0);
    assert_eq!(changes(&e), written, "a read changes nothing");
    let copy = path(&mut e, br"Q:\nv-rs-stamp-dir\copy.txt");
    copy_file_a(&mut e, Ptr::new(name), copy, 0);
    let kc = key(br"q:\nv-rs-stamp-dir\copy.txt");
    assert_eq!(stamp(&e, &kc), Some(changes(&e)), "copied in");
    let copied = changes(&e);
    let moved = path(&mut e, br"Q:\nv-rs-stamp-dir\moved.txt");
    move_file_a(&mut e, copy, moved);
    let km = key(br"q:\nv-rs-stamp-dir\moved.txt");
    assert_eq!(stamp(&e, &kc), None, "renamed away");
    assert!(stamp(&e, &km).is_some_and(|s| s > copied), "renamed in");
    let at = changes(&e);
    delete_file_a(&mut e, moved);
    assert!(changes(&e) > at, "deleted");
    assert_eq!(stamp(&e, &km), None);
    assert_eq!(
        state_ref!(e).disk.stamps.keys().collect::<Vec<_>>(),
        state_ref!(e).disk.files.keys().collect::<Vec<_>>(),
        "a stamp for every file of the run and none other"
    );
}

#[test]
fn move_file_follows_the_measured_answers() {
    let (mut e, name) = engine();
    let dir = e.mem.alloc(0x40);
    e.mem.set_cstr(dir, br"Q:\nv-rs-move-dir");
    create_directory_a(&mut e, Ptr::new(dir), 0);
    let h = create_file_a(
        &mut e,
        Ptr::new(name),
        GENERIC_WRITE,
        0,
        0,
        CREATE_NEW,
        0,
        0,
    );
    let buffer = e.mem.alloc(4);
    e.mem.write(buffer, b"ab");
    write_file(&mut e, h, Ptr::new(buffer), 2, Ptr::new(0), 0);
    let path = |e: &mut Engine, p: &[u8]| {
        let at = e.mem.alloc(0x40);
        e.mem.set_cstr(at, p);
        Ptr::new(at)
    };
    let moved = path(&mut e, br"Q:\nv-rs-move-dir\moved.txt");
    let nowhere = path(&mut e, br"Q:\nv-rs-no-dir\moved.txt");
    assert_eq!(move_file_a(&mut e, Ptr::new(name), nowhere), 0);
    assert_eq!(e.kernel.last_error, ERROR_PATH_NOT_FOUND);
    assert_eq!(move_file_a(&mut e, Ptr::new(name), moved), 1);
    assert_eq!(
        read_whole(&e, br"q:\nv-rs-move-dir\MOVED.txt"),
        Some(b"ab".to_vec())
    );
    assert_eq!(move_file_a(&mut e, Ptr::new(name), moved), 0);
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
    let upper = path(&mut e, br"Q:\NV-RS-MOVE-DIR\MOVED.TXT");
    assert_eq!(
        move_file_a(&mut e, moved, upper),
        1,
        "the same file in another case"
    );
    let other = path(&mut e, br"Q:\nv-rs-move-dir\other.txt");
    copy_file_a(&mut e, moved, other, 0);
    assert_eq!(move_file_a(&mut e, moved, other), 0);
    assert_eq!(e.kernel.last_error, ERROR_ALREADY_EXISTS);
}

#[test]
fn relative_names_are_in_the_current_directory() {
    let mut e = Engine::new();
    e.kernel.current_directory = br"C:\Games\FNV".to_vec();
    assert_eq!(
        full_path(&e, b"Warnings.txt"),
        br"C:\Games\FNV\Warnings.txt".to_vec()
    );
    assert_eq!(full_path(&e, br"D:\x"), br"D:\x".to_vec());
    assert!(is_full_path(br"\\server\share"));
}
