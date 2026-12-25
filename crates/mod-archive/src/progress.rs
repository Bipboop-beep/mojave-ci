//! Progress tracking for archive extraction.

use std::io::Read;

/// How far an [`crate::extract_with`] has got: files written of all the files it writes, and bytes
/// written of all their bytes (one archive file going to two places counts twice); and the bytes
/// of files not chosen that a solid 7z decodes on the way to the chosen ones (`read`). Once every
/// file is written, the files being made sure of on the disk: `saved` of `saving` (0 until then).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub files: usize,
    pub files_total: usize,
    pub bytes: u64,
    pub bytes_total: u64,
    pub read: u64,
    pub saved: usize,
    pub saving: usize,
}

/// Bytes between two progress reports inside one file, so a large file reports as it goes.
pub(crate) const PROGRESS_STEP: u64 = 1 << 20;

/// Counts what is written and hands [`Progress`] to the caller's closure: once at the start,
/// after every file, and every [`PROGRESS_STEP`] bytes inside one or read past.
pub(crate) struct Tracker<'p> {
    pub(crate) now: Progress,
    pub(crate) reported: u64,
    pub(crate) reported_read: u64,
    pub(crate) report: &'p mut dyn FnMut(Progress),
}

impl Tracker<'_> {
    fn bytes(&mut self, n: u64) {
        self.now.bytes = self.now.bytes.saturating_add(n);
        if self.now.bytes - self.reported >= PROGRESS_STEP {
            self.reported = self.now.bytes;
            (self.report)(self.now);
        }
    }

    fn read_past(&mut self, n: u64) {
        self.now.read = self.now.read.saturating_add(n);
        if self.now.read - self.reported_read >= PROGRESS_STEP {
            self.reported_read = self.now.read;
            (self.report)(self.now);
        }
    }

    pub(crate) fn file_done(&mut self) {
        self.now.files += 1;
        self.reported = self.now.bytes;
        (self.report)(self.now);
    }
}

/// Reads `data` (a file not chosen, decoded on the way to a chosen one) to its end, counted as
/// read past.
pub(crate) fn read_through(data: &mut dyn Read, tracker: &mut Tracker) -> std::io::Result<()> {
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match data.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(n) => tracker.read_past(n as u64),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// A reader that counts what passes through it into a [`Tracker`].
pub(crate) struct Counted<'a, 'p> {
    pub(crate) inner: &'a mut dyn Read,
    pub(crate) tracker: &'a mut Tracker<'p>,
}

impl Read for Counted<'_, '_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.tracker.bytes(n as u64);
        Ok(n)
    }
}
