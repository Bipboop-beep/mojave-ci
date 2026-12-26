use super::tests_changed_directories::scratch;
use super::*;
use std::cell::{Cell, RefCell};

type Hook = Box<dyn FnOnce(&mut Engine)>;

thread_local! {
    /// Whether this thread held the kernel lock while the host was asked (`None`: not asked).
    static HELD: Cell<Option<bool>> = const { Cell::new(None) };
    /// What runs while the host is asked, as another thread's platform calls could.
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
    /// The host's file system asked from [`open_or_make`]'s general path (the player's file, its folder) while
    /// this thread held the kernel lock.
    static ASKED_LOCKED: Cell<u32> = const { Cell::new(0) };
}

/// [`open_or_make`]'s general path asks the host (the player's file's kind, its folder's): counted when this
/// thread holds the kernel lock.
pub(super) fn host_asked(e: &Engine) {
    if engine_core::real_threads::kernel_lock_held(e) {
        ASKED_LOCKED.with(|n| n.set(n.get() + 1));
    }
}

/// [`open_or_make`]'s note, while it asks the host.
pub(super) fn in_window(e: &mut Engine) {
    HELD.with(|h| h.set(Some(engine_core::real_threads::kernel_lock_held(e))));
    if let Some(hook) = HOOK.with(|h| h.borrow_mut().take()) {
        hook(e);
    }
}

/// The file calls at platform functions' addresses (behind the kernel lock with real threads,
/// as the imports are), and one that opens a file inside its own hold.
const OPEN_AT: u32 = 0x7f00_0500;
const READ_AT: u32 = 0x7f00_0510;
const DELETE_AT: u32 = 0x7f00_0520;
const CLOSE_AT: u32 = 0x7f00_0530;
const NESTED_AT: u32 = 0x7f00_0540;

fn engine(threads: bool) -> Engine {
    let mut e = Engine::new();
    e.register(
        OPEN_AT,
        crate::entry!(0, create_file_a(Ptr, u32, u32, u32, u32, u32, u32) -> u32).1,
    );
    e.register(
        READ_AT,
        crate::entry!(0, read_file(u32, Ptr, u32, Ptr, u32) -> i32).1,
    );
    e.register(DELETE_AT, crate::entry!(0, delete_file_a(Ptr) -> u32).1);
    e.register(
        CLOSE_AT,
        crate::entry!(0, super::super::close_handle(u32) -> i32).1,
    );
    e.register(NESTED_AT, opens_nested);
    if threads {
        engine_core::real_threads::start(&mut e).expect("real threads on");
        engine_core::real_threads::end_start_hold_for_tests(&e);
    }
    e
}

fn name(e: &mut Engine, path: &str) -> u32 {
    let at = e.mem.alloc(0x200);
    e.mem.set_cstr(at, path.as_bytes());
    at
}

/// `CreateFileA(path, access, share 1, ..., disposition)` through the import's address: the
/// handle and the last error.
fn open(e: &mut Engine, path: &str, access: u32, disposition: u32) -> (u32, u32) {
    let at = name(e, path);
    HELD.with(|h| h.set(None));
    let h = e
        .call(OPEN_AT, &[at, access, 1, 0, disposition, 0x80, 0])
        .u32();
    (h, e.kernel.last_error)
}

/// Everything `h` reads, through `ReadFile`'s address, then the handle closed.
fn read_all(e: &mut Engine, h: u32) -> Vec<u8> {
    let (buffer, got) = (e.mem.alloc(0x1000), e.mem.alloc(4));
    let mut all = Vec::new();
    loop {
        assert_eq!(e.call(READ_AT, &[h, buffer, 0x1000, got, 0]).u32(), 1);
        let n = e.mem.u32(got);
        if n == 0 {
            break;
        }
        all.extend_from_slice(&e.mem.bytes(buffer, n));
    }
    assert_eq!(e.call(CLOSE_AT, &[h]).u32(), 1);
    all
}

/// A platform function that opens the file named at `a[0]` read-only inside its own hold of
/// the kernel lock; answers the handle.
fn opens_nested(e: &mut Engine, a: &[u32]) -> crate::Ret {
    let h = e
        .call(OPEN_AT, &[a[0], GENERIC_READ, 1, 0, OPEN_EXISTING, 0x80, 0])
        .u32();
    crate::abi::RetVal::into_ret(h)
}

fn held() -> Option<bool> {
    HELD.with(Cell::get)
}

/// With real threads, the host is asked with the kernel lock given back when the game called
/// `CreateFileA` itself, and with it held inside a platform function's own hold; either way the
/// game gets the same handles, bytes and last errors as without real threads: an existing file
/// (`OPEN_EXISTING`: 0; `OPEN_ALWAYS`: `ERROR_ALREADY_EXISTS`), a missing one in a folder that
/// is there (2) and in one that is not (3), and on Windows a file another program holds
/// without sharing (32).
#[test]
fn the_host_is_asked_with_the_kernel_lock_given_back_only_when_outermost() {
    let dir = scratch("open-outside-lock", &[]);
    let path = std::path::Path::new(&dir).join("Track.mp3");
    let bytes: Vec<u8> = (0..9_000u32).map(|i| (i * 7 + i / 255) as u8).collect();
    std::fs::write(&path, &bytes).unwrap();
    let file = path.to_string_lossy().into_owned();
    let in_dir = |parts: &[&str]| {
        let mut p = std::path::PathBuf::from(&dir);
        p.extend(parts);
        p.to_string_lossy().into_owned()
    };
    let (missing, no_folder) = (in_dir(&["None.mp3"]), in_dir(&["Gone", "None.mp3"]));
    for threads in [false, true] {
        let mut e = engine(threads);
        // Without real threads one game thread runs at a time and the lock is never given
        // back (`kernel_lock_held` answers true throughout).
        let held_when_asked = Some(!threads);
        let (h, error) = open(&mut e, &file, GENERIC_READ, OPEN_EXISTING);
        assert_ne!(h, INVALID_HANDLE_VALUE, "threads {threads}");
        assert_eq!(error, ERROR_SUCCESS, "threads {threads}");
        assert_eq!(held(), held_when_asked, "threads {threads}: open");
        assert_eq!(read_all(&mut e, h), bytes, "threads {threads}");
        let (h, error) = open(&mut e, &file, GENERIC_READ, OPEN_ALWAYS);
        assert_ne!(h, INVALID_HANDLE_VALUE, "threads {threads}");
        assert_eq!(error, ERROR_ALREADY_EXISTS, "threads {threads}");
        assert_eq!(read_all(&mut e, h), bytes, "threads {threads}");
        assert_eq!(
            open(&mut e, &missing, GENERIC_READ, OPEN_EXISTING),
            (INVALID_HANDLE_VALUE, ERROR_FILE_NOT_FOUND),
            "threads {threads}"
        );
        assert_eq!(held(), held_when_asked, "threads {threads}: missing");
        assert_eq!(
            open(&mut e, &no_folder, GENERIC_READ, OPEN_EXISTING),
            (INVALID_HANDLE_VALUE, ERROR_PATH_NOT_FOUND),
            "threads {threads}"
        );
        // Nested: asked with the lock held; the same handle and bytes.
        let at = name(&mut e, &file);
        HELD.with(|h| h.set(None));
        let h = e.call(NESTED_AT, &[at]).u32();
        assert_ne!(h, INVALID_HANDLE_VALUE, "threads {threads}: nested");
        assert_eq!(held(), Some(true), "threads {threads}: nested");
        assert_eq!(read_all(&mut e, h), bytes, "threads {threads}: nested");
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // Tried for up to 2 s, as a virus scanner may hold a new file for a moment.
            let holder = (0..200).find_map(|_| {
                let alone = std::fs::OpenOptions::new()
                    .read(true)
                    .share_mode(0)
                    .open(&path)
                    .ok();
                if alone.is_none() {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                alone
            });
            let holder = holder.expect("the scratch file opened alone");
            assert_eq!(
                open(&mut e, &file, GENERIC_READ, OPEN_EXISTING),
                (INVALID_HANDLE_VALUE, ERROR_SHARING_VIOLATION),
                "threads {threads}: held by another program"
            );
            assert_eq!(held(), held_when_asked, "threads {threads}: held");
            drop(holder);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Another thread's platform call while the lock is given back (here: run while the host is
/// asked) that deletes the file in the run, or makes it the run's: the run's copy decides, as
/// when that call came first: the open answers `ERROR_FILE_NOT_FOUND`, or reads the run's
/// (emptied) copy, not the player's file on disk.
/// With real threads, an outermost read-only open of a file that is not there (`OPEN_EXISTING` in a folder that
/// is there and in one that is not; `OPEN_ALWAYS`, which makes it in the run) asks the host's file system nothing
/// while the kernel lock is held: its window's answers (the file's kind, the folder's) are used (review of #968).
#[test]
fn a_missing_file_s_outermost_read_only_open_asks_the_host_nothing_under_the_lock() {
    let dir = scratch("open-outside-lock-missing", &[]);
    let in_dir = |parts: &[&str]| {
        let mut p = std::path::PathBuf::from(&dir);
        p.extend(parts);
        p.to_string_lossy().into_owned()
    };
    let mut e = engine(true);
    ASKED_LOCKED.with(|n| n.set(0));
    assert_eq!(
        open(&mut e, &in_dir(&["None.ogg"]), GENERIC_READ, OPEN_EXISTING),
        (INVALID_HANDLE_VALUE, ERROR_FILE_NOT_FOUND)
    );
    assert_eq!(
        open(
            &mut e,
            &in_dir(&["Gone", "None.ogg"]),
            GENERIC_READ,
            OPEN_EXISTING
        ),
        (INVALID_HANDLE_VALUE, ERROR_PATH_NOT_FOUND)
    );
    let (h, error) = open(&mut e, &in_dir(&["Made.ini"]), GENERIC_READ, OPEN_ALWAYS);
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(error, ERROR_SUCCESS);
    assert_eq!(read_all(&mut e, h), b"", "made empty in the run");
    assert_eq!(ASKED_LOCKED.with(Cell::get), 0, "asked under the lock");
    // A write open still asks under the lock (the counter counts).
    assert_eq!(
        open(
            &mut e,
            &in_dir(&["Other.ini"]),
            GENERIC_WRITE,
            OPEN_EXISTING
        ),
        (INVALID_HANDLE_VALUE, ERROR_FILE_NOT_FOUND)
    );
    assert_eq!(ASKED_LOCKED.with(Cell::get), 2, "the file and its folder");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_change_in_the_run_while_the_host_is_asked_comes_first() {
    let dir = scratch("open-outside-lock-race", &[]);
    let path = std::path::Path::new(&dir).join("Voice.ogg");
    std::fs::write(&path, b"the player's bytes").unwrap();
    let file = path.to_string_lossy().into_owned();

    let mut e = engine(true);
    let gone = file.clone();
    HOOK.with(|h| {
        *h.borrow_mut() = Some(Box::new(move |e: &mut Engine| {
            assert!(!engine_core::real_threads::kernel_lock_held(e));
            let at = name(e, &gone);
            assert_eq!(e.call(DELETE_AT, &[at]).u32(), 1, "deleted in the run");
        }));
    });
    assert_eq!(
        open(&mut e, &file, GENERIC_READ, OPEN_EXISTING),
        (INVALID_HANDLE_VALUE, ERROR_FILE_NOT_FOUND)
    );
    assert_eq!(held(), Some(false));
    assert!(HOOK.with(|h| h.borrow().is_none()), "the hook ran");

    let mut e = engine(true);
    let made = file.clone();
    HOOK.with(|h| {
        *h.borrow_mut() = Some(Box::new(move |e: &mut Engine| {
            let (w, _) = open(e, &made, GENERIC_READ | GENERIC_WRITE, CREATE_ALWAYS);
            assert_ne!(w, INVALID_HANDLE_VALUE, "made the run's");
            assert_eq!(e.call(CLOSE_AT, &[w]).u32(), 1);
        }));
    });
    let (h, error) = open(&mut e, &file, GENERIC_READ, OPEN_EXISTING);
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(error, ERROR_SUCCESS);
    assert!(HOOK.with(|h| h.borrow().is_none()), "the hook ran");
    assert_eq!(read_all(&mut e, h), b"", "the run's emptied copy");
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"the player's bytes",
        "the player's file as it was"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
