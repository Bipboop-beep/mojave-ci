//! Drive free-space checks and extraction room limits.

use std::path::{Path, PathBuf};

use mod_archive::Limits;

use crate::ui::size_text;

/// Room kept free on the drive beyond what a mod unpacks to: the record, the folders, and some
/// for the system. Plus [`ROOM_PER_FILE`] a file, for the part of the last block each file fills.
pub(crate) const ROOM_SPARE: u64 = 256 << 20;
pub(crate) const ROOM_PER_FILE: u64 = 4096;

/// The bytes free for this user on the drive holding `path` (or its nearest folder that exists);
/// `None` when the system does not say.
pub fn room_on_drive(path: &Path) -> Option<u64> {
    let mut at = path;
    while std::fs::metadata(at).is_err() {
        at = at.parent().filter(|p| !p.as_os_str().is_empty())?;
    }
    free_bytes(at)
}

#[cfg(windows)]
fn free_bytes(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            directory: *const u16,
            free_to_caller: *mut u64,
            total: *mut u64,
            total_free: *mut u64,
        ) -> i32;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = 0u64;
    // SAFETY: `wide` is a NUL-ended UTF-16 path that lives through the call; `free` is a valid
    // u64 to write; the two totals are optional and passed as null.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(free)
}

#[cfg(unix)]
#[allow(clippy::useless_conversion)] // the field types differ between Linux and macOS
fn free_bytes(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs is plain data, valid when zeroed; `name` is a NUL-ended path that lives
    // through the call, and `stats` a valid statvfs to fill.
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(name.as_ptr(), &mut stats) } != 0 {
        return None;
    }
    Some(u64::from(stats.f_bavail).saturating_mul(u64::from(stats.f_frsize)))
}

#[cfg(not(any(windows, unix)))]
fn free_bytes(_: &Path) -> Option<u64> {
    None
}

/// `path` as a full path (joined to the current folder when it is relative), to show the player.
pub(crate) fn full_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    std::env::current_dir().map_or_else(|_| path.to_path_buf(), |here| here.join(path))
}

/// "Not enough room on the drive": the mod's unpacked size, the room nv-rs keeps free beyond it,
/// what is free, and how much more is needed.
pub(crate) fn no_room(bytes: u64, spare: u64, free: u64) -> String {
    let needed = bytes.saturating_add(spare);
    format!(
        "Not enough room on the drive: the mod unpacks to {}, and nv-rs keeps {} more free for the system and the folders. {} is free: {} more is needed.",
        size_text(bytes),
        size_text(spare),
        size_text(free),
        size_text(needed.saturating_sub(free))
    )
}

/// The room to keep beyond what `files` files unpack to.
pub(crate) fn spare_for(files: usize) -> u64 {
    ROOM_SPARE.saturating_add(ROOM_PER_FILE.saturating_mul(files as u64))
}

/// The limits to unpack `bytes` in `files` files with `free` bytes on the drive: the written
/// total lowered to the room on the drive less the spare room (what a 7z may decode is never
/// lowered: decoding writes nothing); `Err` ([`no_room`]) when it does not fit.
pub(crate) fn room_limits(bytes: u64, files: usize, free: Option<u64>) -> Result<Limits, String> {
    let default = Limits::default();
    let Some(free) = free else {
        return Ok(default);
    };
    let spare = spare_for(files);
    if bytes.saturating_add(spare) > free {
        return Err(no_room(bytes, spare, free));
    }
    Ok(Limits {
        total: default.total.min(free - spare),
        ..default
    })
}
