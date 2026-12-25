//! Direct file access (`NV_DIRECT_FILES`), a row of the `fixes` preset ([`crate::fixes`],
//! docs/FIXES.md, "Direct file access"): the file layer of Mod Limit Fix 7 and Cell Offset
//! Generator 1.08 (WallSoGB, GPL-3.0), their hook set built here from the exe; no code is taken
//! from them. In the `vanilla` preset nothing here runs.
//!
//! **The original.** The game reads its plugins, archives and loose files through `NiFile` (its
//! open `00aa14d0` and the functions after it) and `NiFile`'s subclass `BSFile` (`BSFile::Open`
//! `00aff300`, its size `00b004e0`). Both keep a C runtime `FILE` at `NiFile`'s +0x24 and reach
//! it with `fopen_s`, `fseek`, `ftell`, `fread`, `fwrite` and `fclose`, and every read, write and
//! seek goes through Obsidian's "Serialized IO Thread" (`OEI::IO`, started by `00aa7eb0`; the
//! wrappers `00aa85c0`, `00aa8610`, `00aa8660`): the caller queues a request, wakes that one
//! thread and waits on a semaphore until it has run the C function. So:
//! - the C runtime's 512 streams (`__initstdio`, `00ecdf4a`) are every file the game can hold
//!   open; the game keeps one on each plugin for each of its form-loading threads, and about 140
//!   plugins fill the table (Mod Limit Fix's author);
//! - every read, on any thread, waits for that one thread: two wake-ups a read, one at a time;
//! - `fseek`'s offset is a signed 32-bit number and `ftell` refuses a position past 2 GB, so a
//!   file larger than 2 GB is not read past that point and its size reads 0.
//!
//! **The row.**
//! - `NiFile`'s open and `BSFile::Open` (its binary modes) open the file with the platform's
//!   `CreateFileA` as the C runtime's `fopen` of the same mode opens it (`__tsopen_nolock`,
//!   `00ee311d`: the same access and creation; `BSFile`'s mode 1 makes a missing file first, as
//!   the original does), and keep the platform's handle in `m_pFile`, tagged (below). No C
//!   runtime stream is taken.
//! - The IO thread's three wrappers run on the calling thread: a tagged handle is read, written
//!   and moved with `ReadFile`, `WriteFile` and `SetFilePointer`; a C runtime `FILE` goes straight
//!   to `fread`, `fwrite` and `fseek`, the calls the IO thread made for it. The IO thread is not
//!   started (`00aa7eb0`), and the game's stop of it at its end (`00aa81d0`) has nothing to stop.
//!   Nothing else waits on that thread: its semaphores, lock and lists (`011f6bf0`..`011f6c08`)
//!   are used by these wrappers and that stop only (the exe's references to them).
//! - `NiFile`'s seek (`00aa16d0`) moves a tagged handle with 64-bit positions and keeps the new
//!   one (its low 32 bits: the game's fields are 32-bit). A relative seek by 2 GB or more lands
//!   where the game's own 32-bit sum puts it (`seek_relative`): an archive's reads (`00afb7a0`)
//!   move by the difference of two 32-bit positions, so they reach every position of an archive
//!   of up to 4 GB. `NiFile`'s size
//!   (`00aa15f0`) and `BSFile`'s (`00b004e0`) come from `GetFileSizeEx`; `fclose` (`00ec9907`)
//!   closes a tagged handle with `CloseHandle`.
//! - An archive's file entries are read as the original reads them: the file's offset is the low
//!   31 bits of the entry's word +0xc and bit 31 a mark (the check that a file has data,
//!   `00afb2a0`), so a file stored at 2 GB or more in an archive has no data, with the row as
//!   without it. A file that starts below 2 GB is read to its end, also across that mark.
//!
//! The platform's calls go through the exe's import slots, as the C runtime's own file layer
//! makes them, so with real threads they run under the kernel lock as before; each thread now
//! makes its own instead of handing it to the IO thread. An archive read by several threads takes
//! the archive's own lock around its seek and read (`00afb7a0`, the archive's +0x19c), as before.
//!
//! **The tag.** The platform's handles are multiples of 4, as Windows' are, and a C runtime
//! `FILE` is 4-aligned (an `_iob` entry or a heap block), so bit 0 of `m_pFile` tells them apart:
//! set, the rest is the platform's handle; bit 1 set too, every write goes to the file's end (the
//! append modes, the C runtime's `FAPPEND`). A `BSFile` opened in text mode (the game's own dumps:
//! the C runtime turns their line ends) and a `FILE` handed to a `BSFile` (its vtable +0x24) keep
//! the C runtime, through the same functions.
//!
//! **What differs from the original**, besides the time a read takes and the IO thread:
//! - no cap on the files the game holds open;
//! - a seek from the start reads its 32-bit position as unsigned (0 to 4 GB), where the
//!   original's `fseek` refuses one past 2 GB; positions and sizes past 2 GB are kept (the
//!   original's `ftell` answers -1 and its size 0); a file of 4 GB or more answers size 0, as the
//!   original answers for any file past 2 GB;
//! - a relative seek of 2 GB or more lands at the game's 32-bit sum (`seek_relative`), where the
//!   original's went the other way or was refused; one before the start of a file under 2 GB is
//!   refused as before (its sum is past the end), and in a file of 2 GB or more it lands at the
//!   sum even past the end;
//! - the C runtime's 4 KB buffer between `NiFile`'s own buffer and the file is gone: the same bytes
//!   reach the file and the reads, `NiFile`'s writes reach the platform at each of its flushes
//!   instead of every 4 KB;
//! - the C runtime's undefined cases come out as Windows' calls answer them, as with Mod Limit
//!   Fix 7: a read of a file opened only for writing answers 0 (the C runtime answered 0, or copied
//!   bytes out of its own write buffer), and a write right after a read through one file opened for
//!   update is written (the C runtime kept it in its read buffer and dropped it, or refused it).

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::bscore::oei_io_thread::{self, IO_THREAD};
use engine::units::bssystem::bsfile::{self, BSFile};
use engine::units::crt;
use engine::units::nisystem::run_00aa1380::{self as ni_file, NiFile};

/// `NiFile`'s open (its constructor with a path), size and seek (`NiSystem/run_00aa1380`).
pub const NI_FILE_OPEN: u32 = 0x00aa_14d0;
pub const NI_FILE_SIZE: u32 = 0x00aa_15f0;
pub const NI_FILE_SEEK: u32 = 0x00aa_16d0;
/// The IO thread's seek, read and write (`OEI::IO`, `BSCore/oei_io_thread`).
pub const IO_SEEK: u32 = 0x00aa_85c0;
pub const IO_READ: u32 = 0x00aa_8610;
pub const IO_WRITE: u32 = 0x00aa_8660;
/// The IO thread's start (`OEI::IO::initialize`) and stop.
pub const IO_START: u32 = 0x00aa_7eb0;
pub const IO_STOP: u32 = 0x00aa_81d0;
/// The C runtime's `fclose`.
pub const FCLOSE: u32 = 0x00ec_9907;
/// `BSFile::Open` and `BSFile`'s size (its vtable's +0x20 and +0x28).
pub const BS_FILE_OPEN: u32 = 0x00af_f300;
pub const BS_FILE_SIZE: u32 = 0x00b0_04e0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "direct file access",
    env: "NV_DIRECT_FILES",
    addresses: &[
        NI_FILE_OPEN,
        NI_FILE_SIZE,
        NI_FILE_SEEK,
        IO_SEEK,
        IO_READ,
        IO_WRITE,
        IO_START,
        IO_STOP,
        FCLOSE,
        BS_FILE_OPEN,
        BS_FILE_SIZE,
    ],
    summary: "the game's files are opened, read and written by the thread that asks, without the \
              file thread, the limit of 512 open files (about 140 plugins) or the 2 GB limit on a \
              file",
    install,
};

/// Registers the row's eleven functions.
pub fn install(e: &mut Engine) {
    let entries = [
        engine::entry!(
            0x00aa_14d0,
            ni_file_open(Ptr<NiFile>, Ptr, u32, u32) -> Ptr<NiFile>
        ),
        engine::entry!(0x00aa_15f0, ni_file_size(Ptr<NiFile>) -> u32),
        engine::entry!(0x00aa_16d0, ni_file_seek(Ptr<NiFile>, i32, i32)),
        engine::entry!(0x00aa_85c0, file_seek(u32, u32, u32) -> u32),
        engine::entry!(0x00aa_8610, file_read(u32, u32, u32, u32) -> u32),
        engine::entry!(0x00aa_8660, file_write(u32, u32, u32, u32) -> u32),
        engine::entry!(0x00aa_7eb0, io_start_skipped()),
        engine::entry!(0x00aa_81d0, io_stop_skipped()),
        engine::entry!(0x00ec_9907, fclose_direct(Ptr) -> i32),
        engine::entry!(
            0x00af_f300,
            bs_file_open_direct(Ptr<BSFile>, u32, bool) -> bool
        ),
        engine::entry!(0x00b0_04e0, bs_file_size_direct(Ptr<BSFile>) -> u32),
    ];
    for (at, f) in entries {
        e.register(at, f);
    }
}

/// Bit 0 of `m_pFile`: the rest is the platform's handle of a file the row opened.
const HOST: u32 = 1;
/// Bit 1: every write goes to the file's end (`"ab"`, `"a+b"`).
const APPEND: u32 = 2;

/// The platform's handle in `m_pFile`, and whether its writes append; `None` for a C runtime
/// `FILE`, or none.
fn tagged(file: u32) -> Option<(u32, bool)> {
    (file & HOST != 0).then_some((file & !3, file & APPEND != 0))
}

/// The exe's import slots of the KERNEL32 calls the row makes (`stdcall`), as the C runtime's
/// file layer calls them.
const CREATE_FILE_A: u32 = 0x00fd_f088;
const READ_FILE: u32 = 0x00fd_f080;
const WRITE_FILE: u32 = 0x00fd_f0dc;
const SET_FILE_POINTER: u32 = 0x00fd_f240;
const GET_FILE_SIZE_EX: u32 = 0x00fd_f13c;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
/// `GENERIC_READ`, `GENERIC_WRITE` and both; the creations; `FILE_SHARE_READ`;
/// `FILE_ATTRIBUTE_NORMAL`; `INVALID_HANDLE_VALUE` and `INVALID_SET_FILE_POINTER`; the seek
/// origins.
const GENERIC_READ: u32 = 0x8000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;
const READ_WRITE: u32 = GENERIC_READ | GENERIC_WRITE;
const CREATE_ALWAYS: u32 = 2;
const OPEN_EXISTING: u32 = 3;
const OPEN_ALWAYS: u32 = 4;
const FILE_SHARE_READ: u32 = 1;
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
const INVALID_HANDLE_VALUE: u32 = 0xffff_ffff;
const INVALID_SET_FILE_POINTER: u32 = 0xffff_ffff;
const FILE_BEGIN: u32 = 0;
const FILE_CURRENT: u32 = 1;
const FILE_END: u32 = 2;

/// The C runtime's `fseek`, `fread`, `fwrite` and `ftell` (`cdecl`), the calls the IO thread made.
const FSEEK: u32 = 0x00ec_b65a;
const FREAD: u32 = 0x00ec_b3a8;
const FWRITE: u32 = 0x00ec_b086;
const FTELL: u32 = 0x00ec_b562;
/// What `NiFile`'s open calls around its `fopen_s` (`00aa14d0`): the base constructor
/// (`00aa1d10`), the `NiFile` vtable, the stream functions' setter (`00aa1b30`) and the buffer's
/// allocation (`00aa1070`).
const BINARY_STREAM_CONSTRUCTOR: u32 = 0x00aa_1d10;
const NI_FILE_VTABLE: u32 = 0x010a_2490;
const BINARY_STREAM_SET_FUNCTIONS: u32 = 0x00aa_1b30;
const ALLOCATE_BUFFER: u32 = 0x00aa_1070;
/// `NiFile`'s buffer flush (`00aa15a0`, `thiscall`).
const NI_FILE_FLUSH: u32 = 0x00aa_15a0;
/// `BSFile::CheckIsGood` (`00aff490`), which `BSFile::Open` ends with, and the `Open` slot.
const CHECK_IS_GOOD: u32 = 0x00af_f490;
const OPEN_SLOT: u32 = 0x20;

/// Opens the file at `path` (a C string) as the C runtime's `fopen` in a binary mode opens it
/// (`__tsopen_nolock`: `access` and `disposition`; reading alone shares reading, as `fopen_s`'s
/// `_SH_SECURE` asks; `FILE_ATTRIBUTE_NORMAL`). Answers `m_pFile`'s tagged handle, or 0 when the
/// file can't be opened (`fopen_s` leaves a null `FILE` then).
fn open(e: &mut Engine, path: u32, access: u32, disposition: u32, append: bool) -> u32 {
    let share = if access == GENERIC_READ {
        FILE_SHARE_READ
    } else {
        0
    };
    let handle = e
        .call(
            CREATE_FILE_A,
            &args![
                path,
                access,
                share,
                0u32,
                disposition,
                FILE_ATTRIBUTE_NORMAL,
                0u32
            ],
        )
        .u32();
    if handle == INVALID_HANDLE_VALUE || handle == 0 {
        return 0;
    }
    assert_eq!(
        handle & 3,
        0,
        "the platform's file handle {handle:#x} is not a multiple of 4: m_pFile's tag needs its low bits"
    );
    handle | HOST | if append { APPEND } else { 0 }
}

/// Moves `handle` by `offset` from the start (`origin` 0: the game's 32-bit position, read as
/// unsigned), the position (1: [`seek_relative`]) or the end (2: a signed distance). Answers the
/// new position, or `None` when the move is refused (a position before the start, an origin that
/// is none of the three).
fn host_seek(e: &mut Engine, handle: u32, offset: u32, origin: u32) -> Option<u64> {
    match origin {
        FILE_BEGIN => set_pointer(e, handle, i64::from(offset), FILE_BEGIN),
        FILE_CURRENT => seek_relative(e, handle, offset),
        _ => set_pointer(e, handle, i64::from(offset as i32), origin),
    }
}

/// `SetFilePointer`'s 64-bit form: `handle` moved by `distance` from `origin`. The new position,
/// or `None` when refused (the position then stays where it was).
fn set_pointer(e: &mut Engine, handle: u32, distance: i64, origin: u32) -> Option<u64> {
    e.with_stack(4, |e, high| {
        e.mem.set_u32(high.addr(), (distance >> 32) as u32);
        let low = e
            .call(
                SET_FILE_POINTER,
                &args![handle, distance as u32, high, origin],
            )
            .u32();
        if low == INVALID_SET_FILE_POINTER && e.call(GET_LAST_ERROR, &args![]).u32() != 0 {
            return None;
        }
        Some((u64::from(e.mem.u32(high.addr())) << 32) | u64::from(low))
    })
}

/// A move from the position by the game's 32-bit distance `offset`. The game's positions are
/// 32-bit and it works a relative seek out as a 32-bit difference (an archive's read, `00afb7a0`:
/// the position it wants less the one its file is at), so a distance of 2 GB or more one way is
/// the same word as one of under 2 GB the other way. The word is moved by as signed, as the C
/// runtime's `fseek` reads it, and where that leaves 0..4 GB the game's own 32-bit sum is the
/// target: past 4 GB, the sum less 4 GB (a move back); before the start, the sum, a move on of 2 GB
/// or more. In a file of 2 GB or more that sum is taken even past the end, as a move on lands past
/// the end (`SetFilePointer` allows it), so an archive's bad entry reads no bytes and the archive,
/// which every one of its files reads through, stays good. In a file of under 2 GB every such sum
/// is past the end, and the move is refused, as the C runtime refuses it.
fn seek_relative(e: &mut Engine, handle: u32, offset: u32) -> Option<u64> {
    let distance = i64::from(offset as i32);
    match set_pointer(e, handle, distance, FILE_CURRENT) {
        Some(position) if position >> 32 == 0 => Some(position),
        Some(position) => {
            let from = position.wrapping_sub(distance as u64);
            if from >> 32 != 0 {
                // From past 4 GB, where the game's fields hold no position: as asked.
                return Some(position);
            }
            set_pointer(e, handle, (position - (1 << 32)) as i64, FILE_BEGIN)
        }
        None => {
            let from = set_pointer(e, handle, 0, FILE_CURRENT)?;
            let target = from.checked_add(u64::from(offset))?;
            if target >> 32 != 0 || host_size_64(e, handle)? < 1 << 31 {
                return None;
            }
            set_pointer(e, handle, target as i64, FILE_BEGIN)
        }
    }
}

/// `ReadFile` or `WriteFile` (the import slot `call`) of `count` bytes at `buffer` on `handle`:
/// the bytes moved, 0 when the call fails. No bytes asked, or no buffer, makes no call and answers
/// 0, as `fread` and `fwrite` answer them.
fn host_transfer(e: &mut Engine, call: u32, handle: u32, buffer: u32, count: u32) -> u32 {
    if count == 0 || buffer == 0 {
        return 0;
    }
    e.with_stack(4, |e, done| {
        let moved = e
            .call(call, &args![handle, buffer, count, done, 0u32])
            .u32();
        if moved == 0 {
            0
        } else {
            e.mem.u32(done.addr())
        }
    })
}

/// The size of the file behind `handle` (`GetFileSizeEx`) as the game's 32-bit sizes hold it: 0
/// when it can't be read, or for 4 GB or more (the original answers 0 for any size past 2 GB).
fn host_size(e: &mut Engine, handle: u32) -> u32 {
    match host_size_64(e, handle) {
        Some(size) if size >> 32 == 0 => size as u32,
        _ => 0,
    }
}

/// The size of the file behind `handle` (`GetFileSizeEx`), `None` when it can't be read.
fn host_size_64(e: &mut Engine, handle: u32) -> Option<u64> {
    e.with_stack(8, |e, size| {
        if e.call(GET_FILE_SIZE_EX, &args![handle, size]).u32() == 0 {
            return None;
        }
        Some(e.mem.u64(size.addr()))
    })
}

/// `NiFile`'s open (`00aa14d0`, `thiscall`: the path, the mode, the buffer size; translated as
/// `fn_00aa14d0`) with the file opened by [`open`] instead of `fopen_s`: mode 0 reads an existing
/// file (`"rb"`), mode 1 empties or makes it to write (`"wb"`), any other writes at its end, made
/// when missing (`"ab"`). The rest as the original: the base constructor, the vtable, the stream
/// functions, the fields, `m_bGood` for an open file and its buffer. Answers `this`.
pub fn ni_file_open(
    e: &mut Engine,
    this: Ptr<NiFile>,
    path: Ptr,
    mode: u32,
    buffer_size: u32,
) -> Ptr<NiFile> {
    e.call(BINARY_STREAM_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), NI_FILE_VTABLE);
    e.call(BINARY_STREAM_SET_FUNCTIONS, &args![this, 0u32]);
    e.set(this, NiFile::m_uiCurrentFilePos, 0);
    e.set(this, NiFile::m_eMode, mode);
    let file = match mode {
        0 => open(e, path.addr(), GENERIC_READ, OPEN_EXISTING, false),
        1 => open(e, path.addr(), GENERIC_WRITE, CREATE_ALWAYS, false),
        _ => open(e, path.addr(), GENERIC_WRITE, OPEN_ALWAYS, true),
    };
    e.set(this, NiFile::m_pFile, file);
    let good = file != 0;
    e.set(this, NiFile::m_bGood, u8::from(good));
    e.set(this, NiFile::m_uiBufferAllocSize, buffer_size);
    e.set(this, NiFile::m_uiBufferReadSize, 0);
    e.set(this, NiFile::m_uiPos, 0);
    let buffer = if good && buffer_size != 0 {
        e.call(ALLOCATE_BUFFER, &args![buffer_size]).u32()
    } else {
        0
    };
    e.set(this, NiFile::m_pBuffer, buffer);
    this
}

/// `NiFile`'s size (`00aa15f0`): [`host_size`] for a tagged handle; the original's (`ftell`,
/// `fseek` to the end and back) for a C runtime `FILE`.
pub fn ni_file_size(e: &mut Engine, this: Ptr<NiFile>) -> u32 {
    match tagged(e.get(this, NiFile::m_pFile)) {
        Some((handle, _)) => host_size(e, handle),
        None => ni_file::fn_00aa15f0(e, this),
    }
}

/// `NiFile`'s seek (`00aa16d0`, `thiscall`: offset, origin) for a tagged handle: as the
/// original (nothing unless the file is good; a relative seek inside the read buffer only moves
/// `m_uiPos` and `m_uiAbsoluteCurrentPos`; in read mode one outside it is made relative to the
/// file's position; the buffer flushed), then [`host_seek`] in place of the IO thread's `fseek`
/// and `ftell`: `m_bGood` is whether it moved, and the new position's low 32 bits go to
/// `m_uiCurrentFilePos` and `m_uiAbsoluteCurrentPos`. A C runtime `FILE` takes the original.
pub fn ni_file_seek(e: &mut Engine, this: Ptr<NiFile>, offset: i32, origin: i32) {
    let Some((handle, _)) = tagged(e.get(this, NiFile::m_pFile)) else {
        return ni_file::fn_00aa16d0(e, this, offset, origin);
    };
    if e.get(this, NiFile::m_bGood) == 0 {
        return;
    }
    let mut offset = offset;
    if origin == 1 {
        let position = e.get(this, NiFile::m_uiPos);
        let target = position.wrapping_add(offset as u32) as i32;
        if target >= 0 && target < e.get(this, NiFile::m_uiBufferReadSize) as i32 {
            let absolute = e.get(this, NiFile::m_uiAbsoluteCurrentPos);
            e.set(
                this,
                NiFile::m_uiAbsoluteCurrentPos,
                absolute.wrapping_add(offset as u32),
            );
            e.set(this, NiFile::m_uiPos, target as u32);
            return;
        }
        if e.get(this, NiFile::m_eMode) == 0 {
            let read_size = e.get(this, NiFile::m_uiBufferReadSize);
            offset = offset.wrapping_add(position.wrapping_sub(read_size) as i32);
        }
    }
    e.call(NI_FILE_FLUSH, &args![this]);
    match host_seek(e, handle, offset as u32, origin as u32) {
        Some(position) => {
            e.set(this, NiFile::m_bGood, 1);
            e.set(this, NiFile::m_uiCurrentFilePos, position as u32);
            e.set(this, NiFile::m_uiAbsoluteCurrentPos, position as u32);
        }
        None => e.set(this, NiFile::m_bGood, 0),
    }
}

/// The IO thread's seek (`00aa85c0`, `cdecl`: the file, offset, origin) on the calling thread:
/// [`host_seek`] for a tagged handle (0, or -1 when refused, as `fseek` answers); `fseek` for a C
/// runtime `FILE`.
pub fn file_seek(e: &mut Engine, file: u32, offset: u32, origin: u32) -> u32 {
    match tagged(file) {
        Some((handle, _)) => match host_seek(e, handle, offset, origin) {
            Some(_) => 0,
            None => u32::MAX,
        },
        None => e.call(FSEEK, &args![file, offset, origin]).u32(),
    }
}

/// The IO thread's read (`00aa8610`, `cdecl`: the buffer, a word it does not read, the count,
/// the file) on the calling thread: `ReadFile` for a tagged handle ([`host_transfer`]: the bytes
/// read); `fread(buffer, 1, count, file)` for a C runtime `FILE`, as the IO thread called it.
pub fn file_read(e: &mut Engine, buffer: u32, _unused: u32, count: u32, file: u32) -> u32 {
    match tagged(file) {
        Some((handle, _)) => host_transfer(e, READ_FILE, handle, buffer, count),
        None => e.call(FREAD, &args![buffer, 1u32, count, file]).u32(),
    }
}

/// The IO thread's write (`00aa8660`, the read's words) on the calling thread: `WriteFile` for a
/// tagged handle, at the file's end first when it appends (as the C runtime's `_write` does for
/// `FAPPEND`); `fwrite(buffer, 1, count, file)` for a C runtime `FILE`.
pub fn file_write(e: &mut Engine, buffer: u32, _unused: u32, count: u32, file: u32) -> u32 {
    match tagged(file) {
        Some((handle, append)) => {
            if append && count != 0 {
                host_seek(e, handle, 0, FILE_END);
            }
            host_transfer(e, WRITE_FILE, handle, buffer, count)
        }
        None => e.call(FWRITE, &args![buffer, 1u32, count, file]).u32(),
    }
}

/// `OEI::IO::initialize` (`00aa7eb0`, run once by the Gamebryo start-up `00aa3050`): the IO thread
/// is not made or started, and its globals stay null; the wrappers above do its work.
pub fn io_start_skipped(_e: &mut Engine) {}

/// The IO thread's stop (`00aa81d0`, run by the Gamebryo shutdown `00aa3070`): nothing to stop
/// when the thread was never started. One started before the row was installed is stopped as the
/// original stops it.
pub fn io_stop_skipped(e: &mut Engine) {
    if e.global::<u32>(IO_THREAD) != 0 {
        oei_io_thread::fn_00aa81d0(e);
    }
}

/// `fclose` (`00ec9907`, `cdecl`: the file): `CloseHandle` for a tagged handle (0; -1 when the
/// handle was not open, as `fclose` answers a failure); the C runtime's `fclose` for any other.
pub fn fclose_direct(e: &mut Engine, file: Ptr) -> i32 {
    match tagged(file.addr()) {
        Some((handle, _)) => {
            if e.call(CLOSE_HANDLE, &args![handle]).u32() != 0 {
                0
            } else {
                -1
            }
        }
        None => crt::fclose(e, file),
    }
}

/// `BSFile::Open` (`00aff300`, `thiscall`: a word it does not read, the text flag; translated as
/// `bs_file_open`) with the binary modes opened by [`open`]: true at once when a file is open;
/// otherwise `m_uiPos`, `m_uiBufferReadSize` and `m_pBuffer` cleared and `pFileName` opened by
/// `m_eMode`: 0 reads an existing file (`"rb"`), 1 reads and writes an existing one (`"r+b"`; a
/// missing one is made first, `"wb"` closed at once, and opened again, as the original does), any
/// other reads and writes at its end, made when missing (`"a+b"`). Ends with
/// `BSFile::CheckIsGood` and answers `m_bGood`. The text modes keep the C runtime (the original).
pub fn bs_file_open_direct(e: &mut Engine, this: Ptr<BSFile>, unused: u32, text: bool) -> bool {
    if text {
        return bsfile::bs_file_open(e, this, unused, text);
    }
    let file: Ptr<NiFile> = this.cast();
    if e.get(file, NiFile::m_pFile) != 0 {
        return true;
    }
    e.set(file, NiFile::m_uiPos, 0);
    e.set(file, NiFile::m_uiBufferReadSize, 0);
    e.set(file, NiFile::m_pBuffer, 0);
    let name = this.addr() + BSFile::pFileName.off;
    e.set(file, NiFile::m_pFile, 0);
    let opened = match e.get(file, NiFile::m_eMode) {
        0 => open(e, name, GENERIC_READ, OPEN_EXISTING, false),
        1 => match open(e, name, READ_WRITE, OPEN_EXISTING, false) {
            0 => {
                if let Some((made, _)) = tagged(open(e, name, GENERIC_WRITE, CREATE_ALWAYS, false))
                {
                    e.call(CLOSE_HANDLE, &args![made]);
                }
                open(e, name, READ_WRITE, OPEN_EXISTING, false)
            }
            opened => opened,
        },
        _ => open(e, name, READ_WRITE, OPEN_ALWAYS, true),
    };
    e.set(file, NiFile::m_pFile, opened);
    e.call(CHECK_IS_GOOD, &args![this]);
    e.get(file, NiFile::m_bGood) != 0
}

/// `BSFile`'s size (`00b004e0`; translated as `fn_00b004e0`): for a file open through the C
/// runtime, the original. Otherwise as the original (`iFileSize` cleared, the buffer flushed in
/// mode 1, the file opened through the vtable's `Open` with `(0, 0)`), then [`host_size`] into
/// `iFileSize` for a tagged handle, or the original's measure (`ftell`, `fseek` to the end,
/// `ftell`, `fseek` back) for a C runtime `FILE` its class's `Open` gave. Answers `iFileSize`.
pub fn bs_file_size_direct(e: &mut Engine, this: Ptr<BSFile>) -> u32 {
    let file: Ptr<NiFile> = this.cast();
    let held = e.get(file, NiFile::m_pFile);
    if held != 0 && tagged(held).is_none() {
        return bsfile::fn_00b004e0(e, this);
    }
    e.set(this, BSFile::iFileSize, 0);
    if e.get(file, NiFile::m_eMode) == 1 {
        e.call(NI_FILE_FLUSH, &args![this]);
    }
    e.vcall(this.addr(), OPEN_SLOT, &args![0u32, 0u32]);
    let opened = e.get(file, NiFile::m_pFile);
    if let Some((handle, _)) = tagged(opened) {
        let size = host_size(e, handle);
        e.set(this, BSFile::iFileSize, size);
    } else if opened != 0 {
        let here = e.call(FTELL, &args![opened]).u32();
        e.call(FSEEK, &args![opened, 0u32, FILE_END]);
        let size = e.call(FTELL, &args![opened]).u32();
        e.set(this, BSFile::iFileSize, size);
        e.call(FSEEK, &args![opened, here, 0u32]);
    }
    e.get(this, BSFile::iFileSize)
}

#[cfg(test)]
mod tests;
