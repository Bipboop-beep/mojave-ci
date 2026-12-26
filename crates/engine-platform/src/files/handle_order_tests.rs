use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// A pause inside the next disk reads outside the kernel lock (ms; 0 none), and that one began: so a test can
/// race a call against a read in flight.
static PAUSE_MS: AtomicU64 = AtomicU64::new(0);
static PAUSED: AtomicBool = AtomicBool::new(false);
/// This module's tests one at a time (the pause above is shared).
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Called by [`super::read_range`] in the disk read outside the kernel lock (`key`: the file's guest path key).
pub(super) fn while_reading(key: &[u8]) {
    let ms = PAUSE_MS.load(Ordering::SeqCst);
    // Only this module's seek test's file: other tests read at the same time.
    if ms > 0 && key.windows(20).any(|w| w == b"nv-handle-order-seek") {
        PAUSED.store(true, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

/// The test's game threads: `ReadFile(p[0], ...)` through the slot `p[1]`, `p[3]` times 256 bytes into the
/// buffer at `p[2]` (one after another).
fn reads_chunks(e: &mut Engine, a: &[u32]) -> Ret {
    let p = a[0];
    let (handle, read, buffer, count) = (
        e.mem.u32(p),
        e.mem.u32(p + 4),
        e.mem.u32(p + 8),
        e.mem.u32(p + 0xc),
    );
    let got = e.mem.alloc(4);
    for i in 0..count {
        e.call(read, &args![handle, buffer + 256 * i, 256u32, got, 0u32]);
    }
    Ret::default()
}

/// A real-threads engine with the file imports, a player's file of `pieces` 256-byte pieces (piece n holds the byte
/// n throughout) opened for reading; its handle and the folder (deleted by the caller).
fn pieces_file(tag: &str, pieces: u32) -> (Engine, u32, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("nv-handle-order-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bytes: Vec<u8> = (0..pieces * 256).map(|i| (i / 256) as u8).collect();
    std::fs::write(dir.join("pieces.bin"), &bytes).unwrap();
    crate::imports();
    let mut e = Engine::new();
    e.kernel.current_directory = dir.to_string_lossy().into_owned().into_bytes();
    let slots = [
        (0x00fd_f088, "CreateFileA"),
        (0x00fd_f080, "ReadFile"),
        (0x00fd_f07c, "CloseHandle"),
        (0x00fd_f090, "CreateThread"),
        (0x00fd_f094, "WaitForSingleObject"),
        (0x00fd_f240, "SetFilePointer"),
    ];
    let imports: Vec<engine_core::exe::Import> = slots
        .iter()
        .map(|&(slot, name)| engine_core::exe::Import {
            slot,
            dll: "KERNEL32.dll".into(),
            name: name.into(),
        })
        .collect();
    assert_eq!(e.register_imports(&imports), slots.len());
    e.start_real_clock();
    e.register(0x0040_f200, reads_chunks);
    let name = e.mem.alloc(16);
    e.mem.set_cstr(name, b"pieces.bin");
    // GENERIC_READ, share read, OPEN_EXISTING.
    let handle = e
        .call(
            0x00fd_f088,
            &args![name, 0x8000_0000u32, 1u32, 0u32, 3u32, 0x80u32, 0u32],
        )
        .eax;
    assert_ne!(handle, u32::MAX, "the file opened");
    engine_core::real_threads::start(&mut e).expect("real threads on");
    (e, handle, dir)
}

/// A seek racing a read in flight on the same handle is not lost: a game thread's read of piece 0 is paused
/// outside the kernel lock; main's `SetFilePointer` to piece 4 meanwhile waits for it and then moves the position,
/// so main's next read gets piece 4 (not piece 1, where the read would have left the position had it moved it on
/// after the seek).
#[test]
fn a_seek_racing_a_read_is_not_lost() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (mut e, handle, dir) = pieces_file("seek", 8);
    let buffer = e.mem.alloc(256);
    let p = e.mem.alloc(0x10);
    for (i, w) in [handle, 0x00fd_f080, buffer, 1].into_iter().enumerate() {
        e.mem.set_u32(p + 4 * i as u32, w);
    }
    PAUSED.store(false, Ordering::SeqCst);
    PAUSE_MS.store(300, Ordering::SeqCst);
    let h = e
        .call(
            0x00fd_f090,
            &args![0u32, 0u32, 0x0040_f200u32, p, 0u32, 0u32],
        )
        .eax;
    // The test's main holds the kernel lock outside its waits (as the host does between frames), so it waits
    // in 1 ms waits on the thread until the read is in flight; its calls below are then nested ones, which wait
    // for the read with the kernel lock kept and apply its handed-over position.
    while !PAUSED.load(Ordering::SeqCst) {
        e.call(0x00fd_f094, &args![h, 1u32]);
    }
    PAUSE_MS.store(0, Ordering::SeqCst);
    // FILE_BEGIN.
    assert_eq!(
        e.call(0x00fd_f240, &args![handle, 1024u32, 0u32, 0u32]).eax,
        1024
    );
    let mine = e.mem.alloc(256);
    let got = e.mem.alloc(4);
    e.call(0x00fd_f080, &args![handle, mine, 256u32, got, 0u32]);
    assert_eq!(
        e.call(0x00fd_f094, &args![h, 60_000u32]).eax,
        0,
        "the reader ended"
    );
    assert_eq!(
        e.mem.bytes(buffer, 256),
        vec![0u8; 256],
        "the thread's read: piece 0"
    );
    assert_eq!(
        e.mem.bytes(mine, 256),
        vec![4u8; 256],
        "after the seek: piece 4"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two game threads reading one handle of a player's file at once, each read with the kernel lock given back
/// for the disk read: the handle's reads stay in order as Windows keeps synchronous calls on one handle, so the
/// two get disjoint consecutive 256-byte pieces that together are the whole file, none read twice.
#[test]
fn two_threads_reading_one_handle_get_disjoint_pieces() {
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    const PIECES: u32 = 64;
    let (mut e, handle, dir) = pieces_file("two", 2 * PIECES);
    let mut threads = Vec::new();
    for _ in 0..2 {
        let buffer = e.mem.alloc(256 * PIECES);
        let p = e.mem.alloc(0x10);
        for (i, w) in [handle, 0x00fd_f080, buffer, PIECES]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(p + 4 * i as u32, w);
        }
        let h = e
            .call(
                0x00fd_f090,
                &args![0u32, 0u32, 0x0040_f200u32, p, 0u32, 0u32],
            )
            .eax;
        threads.push((h, buffer));
    }
    let mut seen = Vec::new();
    for (h, buffer) in threads {
        assert_eq!(
            e.call(0x00fd_f094, &args![h, 60_000u32]).eax,
            0,
            "a reader ended"
        );
        for i in 0..PIECES {
            let piece = e.mem.bytes(buffer + 256 * i, 256);
            assert!(
                piece.iter().all(|&b| b == piece[0]),
                "a whole piece, not two halves"
            );
            seen.push(piece[0]);
        }
    }
    seen.sort_unstable();
    let want: Vec<u8> = (0..2 * PIECES).map(|n| n as u8).collect();
    assert_eq!(seen, want, "every piece once, none twice");
    let _ = std::fs::remove_dir_all(&dir);
}
