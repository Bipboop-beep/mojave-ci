use super::tests_changed_directories::scratch;
use super::*;

/// `len` bytes that differ along the file and from one `seed` to another.
fn pattern(seed: u8, len: usize) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u8).wrapping_mul(31) ^ ((i >> 8) as u8).wrapping_add(seed))
        .collect()
}

/// The scratch file `name` in `dir` with `bytes`; its full path.
fn file(dir: &str, name: &str, bytes: &[u8]) -> String {
    // This system's path (`dir\name` on Windows, `dir/name` elsewhere, where a `\` would be a
    // name's own character to the system): the tests use it with std as well as with the
    // game's file calls, which take either separator.
    let path = std::path::Path::new(dir).join(name);
    std::fs::write(&path, bytes).unwrap();
    path.to_string_lossy().into_owned()
}

fn open(e: &mut Engine, path: &str, access: u32) -> u32 {
    let name = e.mem.alloc(0x200);
    e.mem.set_cstr(name, path.as_bytes());
    create_file_a(e, Ptr::new(name), access, 1, 0, OPEN_EXISTING, 0x80, 0)
}

/// `ReadFile` of `count` bytes through `h`: what it read (the call itself succeeds).
fn read(e: &mut Engine, h: u32, count: u32) -> Vec<u8> {
    let buffer = e.mem.alloc(count.min(0x1_0000) + 0x10);
    let got = e.mem.alloc(4);
    assert_eq!(
        read_file(e, h, Ptr::new(buffer), count, Ptr::new(got), 0),
        1
    );
    let n = e.mem.u32(got);
    e.mem.bytes(buffer, n)
}

/// The file's size as `GetFileSizeEx` and as `SetFilePointer` from the end answer it through
/// `h` (the same number; the position is put back).
fn size(e: &mut Engine, h: u32) -> u64 {
    let out = e.mem.alloc(8);
    assert_eq!(get_file_size_ex(e, h, Ptr::new(out)), 1);
    let by_call = u64::from(e.mem.u32(out)) | (u64::from(e.mem.u32(out + 4)) << 32);
    let position = set_file_pointer(e, h, 0, Ptr::new(0), 1);
    let from_end = set_file_pointer(e, h, 0, Ptr::new(0), 2);
    assert_eq!(set_file_pointer(e, h, position, Ptr::new(0), 0), position);
    assert_eq!(u64::from(from_end), by_call);
    by_call
}

fn close(e: &mut Engine, h: u32) {
    assert_eq!(super::super::close_handle(e, h), 1);
}

/// An open of `path` that shares nothing: it succeeds only while no handle at all has the
/// file open. Tried for up to 2 s, as a virus scanner may hold a new file for a moment.
#[cfg(windows)]
fn opens_alone(path: &str) -> bool {
    use std::os::windows::fs::OpenOptionsExt;
    (0..200).any(|_| {
        let alone = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .is_ok();
        if !alone {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        alone
    })
}

/// Two handles on one file: each keeps a host file from its open to its close and reads
/// at its own position, in the counts asked (short at the end, nothing past it).
#[test]
fn a_read_only_handle_keeps_its_file_and_reads_the_same_bytes() {
    let dir = scratch("kept-reads", &[]);
    let bytes = pattern(1, 10_437);
    let path = file(&dir, "Archive.bsa", &bytes);
    let mut e = Engine::new();
    #[cfg(windows)]
    assert!(opens_alone(&path));
    let (a, b) = (
        open(&mut e, &path, GENERIC_READ),
        open(&mut e, &path, GENERIC_READ),
    );
    // The host file is opened by the open itself, as Windows' handle is (an open that fails
    // fails there, not at the first read): held from `CreateFileA` on.
    assert!(open_file(&mut e, a).unwrap().kept.0.is_some());
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let alone = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path);
        assert_eq!(alone.unwrap_err().raw_os_error(), Some(32));
    }
    assert_eq!(size(&mut e, a), bytes.len() as u64);
    // Handle a in reads of 1000 (the last one short), b at its own position in between.
    let mut got = Vec::new();
    loop {
        let part = read(&mut e, a, 1000);
        got.extend_from_slice(&part);
        if part.len() < 1000 {
            break;
        }
        assert_eq!(read(&mut e, b, 7).len(), 7);
    }
    assert_eq!(got, bytes);
    assert!(open_file(&mut e, a).unwrap().kept.0.is_some());
    let at = set_file_pointer(&mut e, b, 0, Ptr::new(0), 1) as usize;
    assert_eq!(at, 7 * (bytes.len() / 1000));
    assert_eq!(read(&mut e, b, 7), bytes[at..at + 7].to_vec());
    // A count past the size check from 10 bytes before the end: the 10 bytes; past the end
    // nothing, the position where it was put.
    let back = (-10i32) as u32;
    set_file_pointer(&mut e, a, back, Ptr::new(0), 2);
    assert_eq!(
        read(&mut e, a, READ_SIZE_CHECK + 1),
        bytes[bytes.len() - 10..].to_vec()
    );
    set_file_pointer(&mut e, a, 5, Ptr::new(0), 2);
    assert!(read(&mut e, a, 3).is_empty());
    assert_eq!(
        set_file_pointer(&mut e, a, 0, Ptr::new(0), 1) as usize,
        bytes.len() + 5
    );
    // The host files are held while the handles are open and let go at `CloseHandle`: an
    // open that shares nothing fails with a sharing violation until both are closed.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let alone = || {
            std::fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&path)
        };
        assert_eq!(alone().unwrap_err().raw_os_error(), Some(32));
        close(&mut e, a);
        assert_eq!(alone().unwrap_err().raw_os_error(), Some(32));
        close(&mut e, b);
        assert!(opens_alone(&path), "CloseHandle lets the host file go");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A player's file changed while a read-only handle has it open. Another program (a mod
/// manager; the "Play with mods" folder is hard links) may replace or delete it on disk: both
/// succeed, the kept host file sharing read, write and delete, and the handle goes on reading
/// the file it opened, its bytes and its size, until it is closed, while a handle opened
/// afterwards sees the disk as it is. (Before the kept file every read opened the path again:
/// the new file's bytes at the old position, or a stop when the file was gone.) The game's
/// own `DeleteFileA` and its own write open act on the run's side, as before.
#[test]
fn a_file_changed_while_a_handle_has_it_open() {
    let dir = scratch("kept-changed", &[]);
    let (old, new) = (pattern(1, 6000), pattern(2, 3500));
    let mut e = Engine::new();

    // Replaced on disk: another file renamed over it.
    let path = file(&dir, "Replaced.bsa", &old);
    let incoming = file(&dir, "Incoming.bsa", &new);
    let h = open(&mut e, &path, GENERIC_READ);
    assert_eq!(read(&mut e, h, 100), old[..100].to_vec());
    std::fs::rename(&incoming, &path).expect("a rename over a file the game has open");
    assert_eq!(std::fs::read(&path).unwrap(), new);
    assert_eq!(read(&mut e, h, 100), old[100..200].to_vec());
    assert_eq!(size(&mut e, h), 6000);
    set_file_pointer(&mut e, h, (-50i32) as u32, Ptr::new(0), 2);
    assert_eq!(read(&mut e, h, 100), old[5950..].to_vec());
    let after = open(&mut e, &path, GENERIC_READ);
    assert_eq!(size(&mut e, after), 3500);
    assert_eq!(read(&mut e, after, 100), new[..100].to_vec());
    assert_eq!(size(&mut e, after), 3500);
    assert_eq!(size(&mut e, h), 6000);
    close(&mut e, h);
    close(&mut e, after);

    // Deleted on disk: the handle reads on; for a new open there is no such file.
    let path = file(&dir, "Deleted.bsa", &old);
    let h = open(&mut e, &path, GENERIC_READ);
    assert_eq!(read(&mut e, h, 100), old[..100].to_vec());
    std::fs::remove_file(&path).expect("deleting a file the game has open");
    assert_eq!(read(&mut e, h, 100), old[100..200].to_vec());
    assert_eq!(size(&mut e, h), 6000);
    assert_eq!(open(&mut e, &path, GENERIC_READ), INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_FILE_NOT_FOUND);
    assert_eq!(read(&mut e, h, 100), old[200..300].to_vec());
    close(&mut e, h);

    // The game's own DeleteFileA: gone for the game, so the handle reads nothing more and
    // the size is 0; the player's file stays on disk.
    let path = file(&dir, "GameDeleted.bsa", &old);
    let h = open(&mut e, &path, GENERIC_READ);
    assert_eq!(read(&mut e, h, 100), old[..100].to_vec());
    let name = e.mem.alloc(0x200);
    e.mem.set_cstr(name, path.as_bytes());
    assert_eq!(delete_file_a(&mut e, Ptr::new(name)), 1);
    assert!(read(&mut e, h, 100).is_empty());
    assert_eq!(size(&mut e, h), 0);
    assert_eq!(std::fs::read(&path).unwrap(), old);
    close(&mut e, h);

    // The game's own write open takes the file into the run: the earlier read handle then
    // reads the run's copy (what the write handle wrote, and its size), not the disk.
    let path = file(&dir, "Written.bsa", &old);
    let r = open(&mut e, &path, GENERIC_READ);
    assert_eq!(read(&mut e, r, 100), old[..100].to_vec());
    let w = open(&mut e, &path, GENERIC_WRITE);
    assert_ne!(w, INVALID_HANDLE_VALUE);
    let words = e.mem.alloc(8);
    e.mem.write(words, b"THE RUN!");
    set_file_pointer(&mut e, w, 100, Ptr::new(0), 0);
    assert_eq!(write_file(&mut e, w, Ptr::new(words), 8, Ptr::new(0), 0), 1);
    set_file_pointer(&mut e, w, 0, Ptr::new(0), 2);
    assert_eq!(write_file(&mut e, w, Ptr::new(words), 8, Ptr::new(0), 0), 1);
    assert_eq!(
        read(&mut e, r, 10),
        [&b"THE RUN!"[..], &old[108..110]].concat()
    );
    assert_eq!(size(&mut e, r), 6008);
    assert_eq!(std::fs::read(&path).unwrap(), old);
    close(&mut e, r);
    close(&mut e, w);
    let _ = std::fs::remove_dir_all(&dir);
}
