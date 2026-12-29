use super::*;

const SECOND: u64 = 10_000_000;
// Its tests list folders with the file times only Windows provides so far.
#[cfg(windows)]
const SAVE_138: &str = "Save 138   Alexxander  Doc Mitchell s House  02 02 23.fos";

/// A scratch folder of the test's own (under the system's temporary folder) holding `files`
/// (name, size), made one after the other.
pub(super) fn scratch(test: &str, files: &[(&str, usize)]) -> String {
    let dir = std::env::temp_dir().join(format!("nv-rs-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for &(name, size) in files {
        std::fs::write(dir.join(name), vec![b'p'; size]).unwrap();
    }
    dir.to_string_lossy().into_owned()
}

fn text(e: &mut Engine, s: &str) -> Ptr {
    let at = e.mem.alloc(0x200);
    e.mem.set_cstr(at, s.as_bytes());
    Ptr::new(at)
}

fn tick(e: &mut Engine) -> u64 {
    let now = state!(e).disk.clock.unwrap_or(0x01dd_6b85_0000_0000) + SECOND;
    state!(e).disk.clock = Some(now);
    now
}

fn open(e: &mut Engine, path: &str, access: u32, disposition: u32) -> u32 {
    let name = text(e, path);
    create_file_a(e, name, access, 0, 0, disposition, 0x80, 0)
}

fn write(e: &mut Engine, h: u32, n: u32) {
    let buffer = e.mem.alloc(n);
    assert_eq!(write_file(e, h, Ptr::new(buffer), n, Ptr::new(0), 0), 1);
}

fn close(e: &mut Engine, h: u32) {
    assert_eq!(super::super::close_handle(e, h), 1);
}

fn attributes_of(e: &mut Engine, path: &str) -> u32 {
    let name = text(e, path);
    get_file_attributes_a(e, name)
}

fn rename(e: &mut Engine, from: &str, to: &str) -> u32 {
    let (a, b) = (text(e, from), text(e, to));
    move_file_a(e, a, b)
}

fn delete(e: &mut Engine, path: &str) -> u32 {
    let name = text(e, path);
    delete_file_a(e, name)
}

/// One listed entry: name, short name, attributes, size, creation, last access, last write.
type Listed = (String, String, u32, u64, u64, u64, u64);

fn read_entry(e: &Engine, d: u32) -> Listed {
    let time = |at: u32| u64::from(e.mem.u32(at)) | (u64::from(e.mem.u32(at + 4)) << 32);
    (
        String::from_utf8(e.mem.cstr(d + 0x2c).to_vec()).unwrap(),
        String::from_utf8(e.mem.cstr(d + 0x130).to_vec()).unwrap(),
        e.mem.u32(d),
        (u64::from(e.mem.u32(d + 0x1c)) << 32) | u64::from(e.mem.u32(d + 0x20)),
        time(d + 4),
        time(d + 0xc),
        time(d + 0x14),
    )
}

/// Every entry `FindFirstFileA`/`FindNextFileA` answer for `pattern`, then the search runs
/// out with `ERROR_NO_MORE_FILES` and is closed; empty when the first call finds nothing.
fn listed(e: &mut Engine, pattern: &str) -> Vec<Listed> {
    let name = text(e, pattern);
    let data = e.mem.alloc(0x140);
    let h = find_first_file_a(e, name, Ptr::new(data));
    if h == INVALID_HANDLE_VALUE {
        return vec![];
    }
    let mut all = vec![read_entry(e, data)];
    while find_next_file_a(e, h, Ptr::new(data)) == 1 {
        all.push(read_entry(e, data));
    }
    assert_eq!(e.kernel.last_error, ERROR_NO_MORE_FILES);
    assert_eq!(find_close(e, h), 1);
    all
}

/// The calls the game makes to save `name` into `dir` (the port's record of console
/// `save nvfix`, `findfile-2026-11-03.txt`): the temporary file made and closed, opened
/// again, written (`sizes`), a seek, closed; an older `NAME.fos` renamed to `NAME.fos.bak`
/// over the old backup (`CloseSaveFile`), the temporary file renamed to `NAME.fos`. A second
/// passes before each call. Answers the times of the make and of the last write.
fn save(e: &mut Engine, dir: &str, name: &str, sizes: &[u32]) -> (u64, u64) {
    let base = format!("{dir}\\{name}.fos");
    let tmp = format!("{base}.tmp");
    let bak = format!("{base}.bak");
    let rw = GENERIC_READ | GENERIC_WRITE;
    tick(e);
    assert_eq!(attributes_of(e, &tmp), INVALID_FILE_ATTRIBUTES);
    assert_eq!(open(e, &tmp, rw, OPEN_EXISTING), INVALID_HANDLE_VALUE);
    let made = tick(e);
    let h = open(e, &tmp, GENERIC_WRITE, CREATE_ALWAYS);
    close(e, h);
    tick(e);
    let h = open(e, &tmp, rw, OPEN_EXISTING);
    let mut last = 0;
    for &n in sizes {
        last = tick(e);
        write(e, h, n);
    }
    tick(e);
    set_file_pointer(e, h, 0x10, Ptr::new(0), 0);
    tick(e);
    close(e, h);
    tick(e);
    if attributes_of(e, &base) != INVALID_FILE_ATTRIBUTES {
        if attributes_of(e, &bak) != INVALID_FILE_ATTRIBUTES {
            assert_eq!(delete(e, &bak), 1);
        }
        assert_eq!(rename(e, &base, &bak), 1);
    }
    assert_eq!(rename(e, &tmp, &base), 1);
    (made, last)
}

/// The player's file as the disk keeps it: its short name, attributes and three times.
#[cfg(windows)]
fn real_entry(path: &str) -> (String, u32, u64, u64, u64) {
    let h = &host_search(std::path::Path::new(path), path).unwrap()[0];
    (
        h.short.clone(),
        h.listed.attributes,
        h.listed.created,
        h.listed.accessed,
        h.listed.written,
    )
}

/// The alternate name a search writes for an entry of the run, on every system: a known short
/// name as it is (Windows' `QUICKS~1.FOS`, an empty one), an unknown one empty off Windows
/// (no 8.3 names there, every new name gets none), a stop on Windows (unchanged).
#[test]
fn the_alternate_name_of_an_entry_of_the_run() {
    let entry = |short: Option<&str>| Entry {
        name: "quicksave.fos".into(),
        short: short.map(str::to_string),
        attributes: FILE_ATTRIBUTE_ARCHIVE,
        size: 1,
        created: 0,
        accessed: 0,
        written: 0,
    };
    assert_eq!(
        alternate_name(&entry(Some("QUICKS~1.FOS")), "test"),
        "QUICKS~1.FOS"
    );
    assert_eq!(alternate_name(&entry(Some("")), "test"), "");
    assert_eq!(short_name_off_windows(), Some(String::new()));
    // A time the file system does not keep is 0, never a stop; a kept one is its FILETIME.
    let none = std::io::Error::new(std::io::ErrorKind::Unsupported, "no such time");
    assert_eq!(known_or_zero(Err(none)), 0);
    assert_eq!(
        known_or_zero(Ok(std::time::UNIX_EPOCH)),
        filetime(std::time::UNIX_EPOCH)
    );
    let unknown = std::panic::catch_unwind(|| alternate_name(&entry(None), "test"));
    #[cfg(not(windows))]
    assert_eq!(unknown.unwrap(), "");
    #[cfg(windows)]
    assert!(unknown.is_err(), "Windows keeps its stop");
}

/// The `FILETIME` of the last write the disk keeps for the host file `path`.
#[cfg(not(windows))]
fn disk_written(path: &std::path::Path) -> u64 {
    filetime(std::fs::metadata(path).unwrap().modified().unwrap())
}

/// Starts the run's file clock a minute after the disk's newest file in `dir`, so the run's
/// saves are newer than the player's (as in a real run) and the save menu sorts them so.
#[cfg(not(windows))]
fn clock_after_disk(e: &mut Engine, dir: &std::path::Path) {
    let newest = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| disk_written(&entry.path()))
        .max()
        .unwrap_or(0);
    state!(e).disk.clock = Some(newest + 60 * SECOND);
}

/// Linux and macOS (the first Linux save menu's stop, 2026-11-17): a quick save, a named save
/// and the same quick save again (its backup made: `CloseSaveFile`'s rename to `.bak`), all
/// with names that need an 8.3 name on Windows, beside a save of the player's from before the
/// run; then the save menu's `Saves\*.fos` listing (`00851330`) and the save list's look at
/// one save by name (`00846a20`). Every save is found, the player's and the run's, with an
/// empty `cAlternateFileName` (no 8.3 names on this file system), `ARCHIVE`, its size and
/// the times the save menu sorts by (the run's saves later than the player's), and nothing
/// stops; the whole folder lists `.` with its times on the disk; deleting a save from the
/// menu takes it out of the next listing.
#[cfg(not(windows))]
#[test]
fn saves_made_in_the_run_are_listed_without_short_names_here() {
    let player = "Save 1   Courier  Goodsprings.fos";
    let named = "Save 2   Courier  Doc Mitchell s House";
    let dir = scratch("saves-here", &[(player, 300)]);
    let host = std::path::PathBuf::from(&dir);
    let saves = engine_core::exe::game_view(&dir);
    let mut e = Engine::new();
    clock_after_disk(&mut e, &host);
    let (quick_made, _) = save(&mut e, &saves, "quicksave", &[100, 20]);
    let (named_made, named_last) = save(&mut e, &saves, named, &[200]);
    let (_, quick_last) = save(&mut e, &saves, "quicksave", &[150]);
    let all = listed(&mut e, &format!(r"{saves}\*.fos"));
    let player_written = disk_written(&host.join(player));
    let expected: Vec<Listed> = vec![
        // The second quick save takes the first one's creation time (tunnelling: the
        // name was renamed away to `.bak` and made again within 15 s).
        (
            "quicksave.fos".into(),
            String::new(),
            FILE_ATTRIBUTE_ARCHIVE,
            150,
            quick_made,
            quick_last,
            quick_last,
        ),
        (
            player.into(),
            String::new(),
            FILE_ATTRIBUTE_ARCHIVE,
            300,
            all[1].4,
            all[1].5,
            player_written,
        ),
        (
            format!("{named}.fos"),
            String::new(),
            FILE_ATTRIBUTE_ARCHIVE,
            200,
            named_made,
            named_last,
            named_last,
        ),
    ];
    assert_eq!(all, expected);
    assert!(quick_last > player_written && named_last > player_written);
    // The backup is there too, under its own name, with no short name: the first quick
    // save's bytes and times.
    let backups = listed(&mut e, &format!(r"{saves}\*.bak"));
    assert_eq!(backups.len(), 1);
    assert_eq!(
        (backups[0].0.as_str(), backups[0].1.as_str(), backups[0].3),
        ("quicksave.fos.bak", "", 120)
    );
    // The save list's look at one save by name: the same entry.
    assert_eq!(
        listed(&mut e, &format!(r"{saves}\quicksave.fos")),
        [all[0].clone()]
    );
    // The whole folder (`*`): its `.` too, though the game changed the folder in this run
    // (on Windows a stop: NTFS moves the folder's times; here the disk's times, no stop).
    let every = listed(&mut e, &format!(r"{saves}\*"));
    let named_fos = format!("{named}.fos");
    let names: Vec<&str> = every.iter().map(|l| l.0.as_str()).collect();
    assert_eq!(
        names,
        [
            ".",
            "..",
            "quicksave.fos",
            "quicksave.fos.bak",
            player,
            named_fos.as_str()
        ]
    );
    assert_eq!(every[0].2, FILE_ATTRIBUTE_DIRECTORY);
    assert_eq!(
        every[0].6,
        disk_written(&host),
        "`.` has the folder's own times"
    );
    // Deleting a save from the menu: gone from the next listing.
    assert_eq!(delete(&mut e, &format!(r"{saves}\quicksave.fos")), 1);
    let left: Vec<String> = listed(&mut e, &format!(r"{saves}\*.fos"))
        .into_iter()
        .map(|l| l.0)
        .collect();
    assert_eq!(left, [player.to_string(), format!("{named}.fos")]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Linux and macOS: a quick save over a quick save and its backup from an earlier session
/// (both on the disk): `CloseSaveFile` deletes the old backup, renames the old quick save to
/// the backup and the new one into place. `*.fos` and `*.bak` then list one entry each,
/// with no short names: the new save's size, and the backup with the old quick save's size
/// and its last-write time as the disk keeps it (never 0).
#[cfg(not(windows))]
#[test]
fn a_quick_save_over_saves_from_the_disk_keeps_their_times() {
    let dir = scratch(
        "quick-over-disk",
        &[("quicksave.fos", 500), ("quicksave.fos.bak", 400)],
    );
    let host = std::path::PathBuf::from(&dir);
    let old_written = disk_written(&host.join("quicksave.fos"));
    let saves = engine_core::exe::game_view(&dir);
    let mut e = Engine::new();
    clock_after_disk(&mut e, &host);
    let (_, last) = save(&mut e, &saves, "quicksave", &[150]);
    let fos = listed(&mut e, &format!(r"{saves}\*.fos"));
    assert_eq!(fos.len(), 1);
    assert_eq!(
        (
            fos[0].0.as_str(),
            fos[0].1.as_str(),
            fos[0].2,
            fos[0].3,
            fos[0].6
        ),
        ("quicksave.fos", "", FILE_ATTRIBUTE_ARCHIVE, 150, last)
    );
    let bak = listed(&mut e, &format!(r"{saves}\*.bak"));
    assert_eq!(bak.len(), 1);
    assert_eq!(
        (bak[0].0.as_str(), bak[0].1.as_str(), bak[0].3, bak[0].6),
        ("quicksave.fos.bak", "", 500, old_written)
    );
    assert_ne!(bak[0].6, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The console's `save nvfix` beside a save of the player's, then the pause menu's
/// `Saves\*.fos` (`007cbaf0`) and the save list's look at the new file (`00846a20`): the new
/// save is listed first (upper-case order), `ARCHIVE`, no short name (a valid 8.3 name), its
/// size, made at the `CREATE_ALWAYS`, last written (and accessed) at its last `WriteFile`;
/// the temporary file is gone. Before, the search stopped the run ("a directory the game
/// changed in this run is not provided").
#[cfg(windows)]
#[test]
fn a_save_made_in_the_run_is_listed_in_order_with_its_size_and_times() {
    let dir = scratch("listed", &[(SAVE_138, 300)]);
    let mut e = Engine::new();
    let (made, last) = save(&mut e, &dir, "nvfix", &[0x10000, 0x5c000]);
    let list = listed(&mut e, &format!("{dir}\\*.fos"));
    let names: Vec<&str> = list.iter().map(|l| l.0.as_str()).collect();
    assert_eq!(names, ["nvfix.fos", SAVE_138]);
    assert_eq!(
        list[0],
        (
            "nvfix.fos".into(),
            String::new(),
            FILE_ATTRIBUTE_ARCHIVE,
            0x6c000,
            made,
            last,
            last
        )
    );
    assert_eq!(list[1].3, 300, "the player's save as on disk");
    // The file by its name, as 00846a20 reads its last-write time.
    assert_eq!(
        listed(&mut e, &format!("{dir}\\nvfix.fos")),
        [list[0].clone()]
    );
    assert!(listed(&mut e, &format!("{dir}\\*.tmp")).is_empty());
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
    // A save by a name that needs a short name gets the one Windows makes.
    save(&mut e, &dir, "Quicksave", &[0x100]);
    let list = listed(&mut e, &format!("{dir}\\*.fos"));
    let names: Vec<&str> = list.iter().map(|l| l.0.as_str()).collect();
    assert_eq!(names, ["nvfix.fos", "Quicksave.fos", SAVE_138]);
    #[cfg(windows)]
    assert_eq!(list[1].1, "QUICKS~1.FOS");
    let _ = std::fs::remove_dir_all(&dir);
}

/// While the handle that writes is open a search shows the file as made (size 0, the
/// make's times); a rewrite (`CREATE_ALWAYS`, fewer bytes) shows its new size and write
/// time with the creation time kept; an open for writing with no write and a read change
/// nothing (measured, `findfile-2026-11-03.txt` 2).
#[test]
fn a_rewritten_file_is_listed_with_its_new_size_after_the_close() {
    let dir = scratch("rewritten", &[]);
    let mut e = Engine::new();
    let path = format!("{dir}\\nvfix.fos");
    let made = tick(&mut e);
    let h = open(&mut e, &path, GENERIC_WRITE, CREATE_ALWAYS);
    tick(&mut e);
    write(&mut e, h, 0x400);
    let open_list = listed(&mut e, &path);
    assert_eq!((open_list[0].3, open_list[0].6), (0, made));
    let first = tick(&mut e);
    write(&mut e, h, 0x400);
    close(&mut e, h);
    let before = listed(&mut e, &path);
    assert_eq!(
        (before[0].3, before[0].4, before[0].5, before[0].6),
        (0x800, made, first, first)
    );
    tick(&mut e);
    let h = open(&mut e, &path, GENERIC_READ | GENERIC_WRITE, OPEN_EXISTING);
    let buffer = e.mem.alloc(0x10);
    read_file(&mut e, h, Ptr::new(buffer), 0x10, Ptr::new(0), 0);
    close(&mut e, h);
    assert_eq!(listed(&mut e, &path), before, "no write: nothing changes");
    let emptied_at = tick(&mut e);
    let h = open(&mut e, &path, GENERIC_WRITE, CREATE_ALWAYS);
    assert_eq!(e.kernel.last_error, ERROR_ALREADY_EXISTS);
    let rewritten = tick(&mut e);
    write(&mut e, h, 0x30);
    let during = listed(&mut e, &path);
    assert_eq!((during[0].3, during[0].6), (0, emptied_at));
    close(&mut e, h);
    let after = listed(&mut e, &path);
    assert_eq!(
        (after[0].3, after[0].4, after[0].5, after[0].6),
        (0x30, made, rewritten, rewritten)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A deleted file of the player's is not listed (`*.fos` after DeleteFileA); one renamed
/// away is listed by its new name only.
#[cfg(windows)]
#[test]
fn a_deleted_file_is_not_listed() {
    let dir = scratch("deleted", &[(SAVE_138, 300), ("Old.fos", 10)]);
    let mut e = Engine::new();
    tick(&mut e);
    save(&mut e, &dir, "nvfix", &[0x100]);
    assert_eq!(delete(&mut e, &format!("{dir}\\{SAVE_138}")), 1);
    let names: Vec<String> = listed(&mut e, &format!("{dir}\\*.fos"))
        .into_iter()
        .map(|l| l.0)
        .collect();
    assert_eq!(names, ["nvfix.fos", "Old.fos"]);
    tick(&mut e);
    assert_eq!(
        rename(
            &mut e,
            &format!("{dir}\\Old.fos"),
            &format!("{dir}\\Older.fos")
        ),
        1
    );
    let names: Vec<String> = listed(&mut e, &format!("{dir}\\*.fos"))
        .into_iter()
        .map(|l| l.0)
        .collect();
    assert_eq!(names, ["nvfix.fos", "Older.fos"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// An autosave over an older one: `Autosave.fos.bak` deleted, `Autosave.fos` renamed to
/// it, the new file renamed to `Autosave.fos`. Tunnelling gives the new `Autosave.fos` the
/// old one's creation time and the renamed backup the deleted backup's (measured,
/// `findfile-2026-11-03.txt` 3); the backup keeps the old file's size and write time.
#[cfg(windows)]
#[test]
fn an_autosave_over_an_older_one_takes_the_old_creation_times() {
    let dir = scratch("autosave", &[("Autosave.fos.bak", 100)]);
    std::thread::sleep(std::time::Duration::from_millis(50));
    std::fs::write(format!("{dir}\\Autosave.fos"), vec![b'o'; 200]).unwrap();
    let old_backup = real_entry(&format!("{dir}\\Autosave.fos.bak"));
    let old = real_entry(&format!("{dir}\\Autosave.fos"));
    assert_ne!(old.2, old_backup.2, "two creation times to tell apart");
    let mut e = Engine::new();
    let (_, last) = save(&mut e, &dir, "Autosave", &[0x1000]);
    let list = listed(&mut e, &format!("{dir}\\Autosave.fos*"));
    assert_eq!(
        list,
        [
            (
                "Autosave.fos".into(),
                String::new(),
                FILE_ATTRIBUTE_ARCHIVE,
                0x1000,
                old.2,
                last,
                last
            ),
            (
                "Autosave.fos.bak".into(),
                old_backup.0.clone(),
                old.1,
                200,
                old_backup.2,
                old.3,
                old.4
            ),
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Issue #634: where ntdll makes no 8.3 names (Wine's lists `RtlGenerate8dot3Name` but ends
/// the process when it is called), a new long name gets none, as on a drive with short names
/// turned off, and ntdll is not asked; Windows' own ntdll makes them.
#[cfg(windows)]
#[test]
fn without_ntdlls_name_maker_a_new_name_gets_none() {
    let e = Engine::new();
    assert!(ntdll::makes_names(), "Windows' own ntdll makes names");
    for path in [
        &br"Q:\nv-rs-no-maker\Save 140 x.fos"[..],
        br"Q:\nv-rs-no-maker\quicksave.fos",
    ] {
        assert_eq!(short_name_made(&e, path, false), Some(String::new()));
    }
    // A name that needs no short name needs none either way.
    assert_eq!(
        short_name_made(&e, br"Q:\nv-rs-no-maker\NVFIX.FOS", true),
        Some(String::new())
    );
}

/// Short names as NTFS makes them (`NAME~1` to `~4`, then the checksum name; measured
/// `S1`), a short name and creation time tunnelled to the same name made again within
/// 15 s, and neither after 16 s (`U`, `W`).
#[cfg(windows)]
#[test]
fn new_names_get_windows_short_names_and_tunnelling() {
    let mut e = Engine::new();
    let dir = r"Q:\nv-rs-made-dir";
    let name = text(&mut e, dir);
    assert_eq!(create_directory_a(&mut e, name, 0), 1);
    let make = |e: &mut Engine, name: &str| {
        let h = open(e, &format!("{dir}\\{name}"), GENERIC_WRITE, CREATE_NEW);
        assert_ne!(h, INVALID_HANDLE_VALUE);
        close(e, h);
    };
    for n in 140..=144 {
        tick(&mut e);
        make(&mut e, &format!("Save {n} x.fos"));
    }
    let shorts = |e: &mut Engine| -> Vec<(String, String, u64)> {
        listed(e, &format!("{dir}\\*.fos"))
            .into_iter()
            .map(|l| (l.0, l.1, l.4))
            .collect()
    };
    let before = shorts(&mut e);
    let names: Vec<&str> = before.iter().map(|l| l.1.as_str()).collect();
    assert_eq!(
        names,
        [
            "SAVE14~1.FOS",
            "SAVE14~2.FOS",
            "SAVE14~3.FOS",
            "SAVE14~4.FOS",
            "SAEB56~1.FOS"
        ]
    );
    // Renamed away, made again 1 s later: the old creation time and SAVE14~2.
    tick(&mut e);
    rename(
        &mut e,
        &format!("{dir}\\Save 141 x.fos"),
        &format!("{dir}\\x.tmp"),
    );
    tick(&mut e);
    make(&mut e, "Save 141 x.fos");
    // Renamed away, made again 16 s later: a new creation time, the free SAVE14~3.
    rename(
        &mut e,
        &format!("{dir}\\Save 142 x.fos"),
        &format!("{dir}\\y.tmp"),
    );
    let later = state!(e).disk.clock.unwrap() + 16 * SECOND;
    state!(e).disk.clock = Some(later);
    make(&mut e, "Save 142 x.fos");
    let after = shorts(&mut e);
    assert_eq!(after[1], before[1], "tunnelled within 15 s");
    assert_eq!(
        after[2],
        ("Save 142 x.fos".into(), "SAVE14~3.FOS".into(), later)
    );
    assert_eq!(listed(&mut e, &format!("{dir}\\*.tmp")).len(), 2);
}

/// A write of no bytes, then the close: the size and the three times stay as they were
/// (measured, `review-findfile/run1.txt` `zero:`).
#[test]
fn a_write_of_no_bytes_changes_no_time() {
    let dir = scratch("zero", &[]);
    let mut e = Engine::new();
    let path = format!("{dir}\\z.bin");
    tick(&mut e);
    let h = open(&mut e, &path, GENERIC_WRITE, CREATE_ALWAYS);
    write(&mut e, h, 10);
    close(&mut e, h);
    let before = listed(&mut e, &path);
    assert_eq!(before[0].3, 10);
    tick(&mut e);
    let h = open(&mut e, &path, GENERIC_WRITE, OPEN_EXISTING);
    tick(&mut e);
    write(&mut e, h, 0);
    close(&mut e, h);
    assert_eq!(listed(&mut e, &path), before);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file made in the folder between `FindFirstFileA` and `FindNextFileA`: Windows answers
/// from the folder as it is now or from what it read before, depending on how far the search
/// got (measured, `review-findfile/run1.txt`); not modelled, the run stops.
#[test]
#[should_panic(expected = "since FindFirstFileA; not provided")]
fn a_search_whose_folder_changed_since_it_began_stops() {
    let dir = scratch("midsearch", &[("a.fos", 5), ("b.fos", 5)]);
    let mut e = Engine::new();
    let name = text(&mut e, &format!("{dir}\\*.fos"));
    let data = e.mem.alloc(0x140);
    let h = find_first_file_a(&mut e, name, Ptr::new(data));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    tick(&mut e);
    let made = open(
        &mut e,
        &format!("{dir}\\zz-late.fos"),
        GENERIC_WRITE,
        CREATE_NEW,
    );
    close(&mut e, made);
    let _ = std::fs::remove_dir_all(&dir);
    find_next_file_a(&mut e, h, Ptr::new(data));
}

/// The search of three files `a.ini`, `b.ini` and `c.ini`, the first answered: the engine, the
/// folder, the search's handle and its data.
fn begun(test: &str) -> (Engine, String, u32, u32) {
    let dir = scratch(test, &[("a.ini", 5), ("b.ini", 5), ("c.ini", 5)]);
    let mut e = Engine::new();
    let name = text(&mut e, &format!("{dir}\\*.ini"));
    let data = e.mem.alloc(0x140);
    let h = find_first_file_a(&mut e, name, Ptr::new(data));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(read_entry(&e, data).0, "a.ini");
    (e, dir, h, data)
}

/// Removes the folder at the end of a test that stops. A search asks the disk what was there, so
/// it stays until then.
struct Remove(String);
impl Drop for Remove {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn rewrite(e: &mut Engine, path: &str) {
    tick(e);
    let h = open(e, path, GENERIC_WRITE, CREATE_ALWAYS);
    write(e, h, 9);
    tick(e);
    close(e, h);
}

/// A caller that writes each file back before it asks for the next gets every name, also when it
/// writes one a second time.
#[test]
fn a_search_goes_on_when_answered_files_are_rewritten() {
    let (mut e, dir, h, data) = begun("rewritten");
    let mut names = vec![];
    loop {
        let name = read_entry(&e, data).0;
        rewrite(&mut e, &format!("{dir}\\{name}"));
        rewrite(&mut e, &format!("{dir}\\a.ini"));
        names.push(name);
        if find_next_file_a(&mut e, h, Ptr::new(data)) == 0 {
            break;
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(names, ["a.ini", "b.ini", "c.ini"]);
    assert_eq!(e.kernel.last_error, ERROR_NO_MORE_FILES);
}

/// A file that is still to come would be answered with its old size or its new one: a stop.
#[test]
#[should_panic(expected = "since FindFirstFileA; not provided")]
fn a_search_stops_when_a_file_still_to_come_is_rewritten() {
    let (mut e, dir, h, data) = begun("rewritten-early");
    rewrite(&mut e, &format!("{dir}\\c.ini"));
    let _remove = Remove(dir);
    find_next_file_a(&mut e, h, Ptr::new(data));
}

/// An answered file deleted: names went, a stop as for one that came.
#[test]
#[should_panic(expected = "since FindFirstFileA; not provided")]
fn a_search_stops_when_an_answered_file_is_deleted() {
    let (mut e, dir, h, data) = begun("deleted");
    assert_eq!(delete(&mut e, &format!("{dir}\\a.ini")), 1);
    let _remove = Remove(dir);
    find_next_file_a(&mut e, h, Ptr::new(data));
}

/// `.` of a directory the game changed is not listed as Windows would (its times move with
/// the changes, not modelled): the run stops. Windows only: elsewhere the folder's times
/// on the disk are answered (`saves_made_in_the_run_are_listed_without_short_names_here`).
#[cfg(windows)]
#[test]
#[should_panic(expected = "of a directory the game changed in this run")]
fn a_search_that_finds_dot_in_a_changed_directory_stops() {
    let dir = scratch("dot", &[]);
    let mut e = Engine::new();
    save(&mut e, &dir, "nvfix", &[0x10]);
    listed(&mut e, &format!("{dir}\\*"));
}
