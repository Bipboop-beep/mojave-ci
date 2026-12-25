//! Disk sync policies for extracted mod files.

use std::fs::File;
use std::path::{Path, PathBuf};

use crate::progress::Tracker;
use crate::{io, ArchiveError};

/// How the unpacked files are put on the disk before [`crate::extract_with`] returns, so a power cut
/// right after never leaves a mod's file empty under its name (the record that makes the mod real
/// comes after). [`SyncMode::USED`] is what runs; the others are kept for the measurement of what
/// each costs (`syncing_cost` in the tests).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// The modes not used on this system stay for the measurement.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum SyncMode {
    /// Nothing synced (the measurement's baseline).
    Off,
    /// Each file synced as it is written, one after another.
    EachFile,
    /// One pass at the end: every file, the syncs overlapped from several threads.
    PassAll,
    /// One pass at the end, overlapped: only files of [`SYNC_BIG`] and more, and every plugin and
    /// archive (.esp, .esm, .bsa) whatever its size.
    PassBigAndPlugins,
}

impl SyncMode {
    /// Measured on Windows (2,003 files, 208 MB: 2,000 small textures and three 64 MB archives;
    /// the mean of six runs each): nothing synced 4.18 s, each file as written 8.10 s (+94%), the
    /// pass over every file 7.64 s (+83%), the pass over big files and plugins 6.04 s (+44%).
    /// Every file costs too much on Windows, so there a power cut right after an install can still
    /// leave a small loose file (a texture, a mesh) empty, never a plugin or an archive; on Linux
    /// and macOS, where delayed allocation makes that far likelier, every file is synced.
    pub(crate) const USED: SyncMode = if cfg!(windows) {
        SyncMode::PassBigAndPlugins
    } else {
        SyncMode::PassAll
    };
}

/// Files this big and bigger are synced by [`SyncMode::PassBigAndPlugins`].
pub(crate) const SYNC_BIG: u64 = 1 << 20;

#[cfg(test)]
thread_local! {
    pub(crate) static SYNC_MODE: std::cell::Cell<SyncMode> = const { std::cell::Cell::new(SyncMode::USED) };
}

pub(crate) fn sync_mode() -> SyncMode {
    #[cfg(test)]
    {
        SYNC_MODE.with(|s| s.get())
    }
    #[cfg(not(test))]
    {
        SyncMode::USED
    }
}

/// Whether the end-of-unpacking pass syncs the file `path`.
pub(crate) fn pass_syncs(mode: SyncMode, path: &Path) -> bool {
    match mode {
        SyncMode::PassAll => true,
        SyncMode::PassBigAndPlugins => {
            let plugin = path.extension().is_some_and(|e| {
                let e = e.to_string_lossy().to_ascii_lowercase();
                e == "esp" || e == "esm" || e == "bsa"
            });
            plugin || std::fs::metadata(path).is_ok_and(|m| m.len() >= SYNC_BIG)
        }
        SyncMode::Off | SyncMode::EachFile => false,
    }
}

/// The most threads the end-of-unpacking pass syncs from.
const SYNC_THREADS: usize = 8;

/// One written file's data put on the disk (Windows wants it opened for writing to flush it; it is
/// the file just written, and nothing is written to it).
fn sync_one(path: &Path) -> Result<(), ArchiveError> {
    let file = if cfg!(windows) {
        std::fs::OpenOptions::new().write(true).open(path)
    } else {
        File::open(path)
    };
    file.and_then(|f| f.sync_all()).map_err(|e| io(path, e))
}

/// The end-of-unpacking pass: the files of `written` that the mode syncs, the syncs overlapped
/// from up to [`SYNC_THREADS`] threads; progress reported as each is done and about four times a
/// second while one takes long.
pub(crate) fn sync_pass(written: &[PathBuf], tracker: &mut Tracker) -> Result<(), ArchiveError> {
    let mode = sync_mode();
    let chosen: Vec<&PathBuf> = written.iter().filter(|p| pass_syncs(mode, p)).collect();
    if chosen.is_empty() {
        return Ok(());
    }
    tracker.now.saving = chosen.len();
    (tracker.report)(tracker.now);
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .clamp(1, SYNC_THREADS)
        .min(chosen.len());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let (sender, done) = std::sync::mpsc::channel::<Result<(), ArchiveError>>();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let (next, chosen, sender) = (&next, &chosen, sender.clone());
            scope.spawn(move || loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(path) = chosen.get(i) else { break };
                if sender.send(sync_one(path)).is_err() {
                    break;
                }
            });
        }
        drop(sender);
        let mut failure = None;
        loop {
            match done.recv_timeout(std::time::Duration::from_millis(250)) {
                Ok(Ok(())) => {
                    tracker.now.saved += 1;
                    (tracker.report)(tracker.now);
                }
                Ok(Err(e)) => {
                    failure.get_or_insert(e);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => (tracker.report)(tracker.now),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        failure.map_or(Ok(()), Err)
    })
}

/// Syncs a folder's own list of names to the disk (Linux and macOS: a file's new name is only
/// safe after a power cut once its folder is synced; Windows' file system keeps names in its
/// journal, so nothing is done there).
pub(crate) fn sync_folder(folder: &Path) -> Result<(), ArchiveError> {
    #[cfg(unix)]
    {
        if sync_mode() != SyncMode::Off {
            File::open(folder)
                .and_then(|f| f.sync_all())
                .map_err(|e| io(folder, e))?;
        }
    }
    let _ = folder;
    Ok(())
}
