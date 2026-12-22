use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `Archive` (Xbox PDB), 0x1d0 bytes on PC: a `BSFile`, an `NiRefObject`
    /// at +0x158 and the `BSArchive` header at +0x160 (PC offsets; the PDB's
    /// are 0x48 higher up to the critical section and 0x58 higher after it).
    pub struct Archive: 0x1d0 {
        /// The vtable of the `NiRefObject` part (`010a459c`).
        0x158 ref_object_vtable: u32,
        /// `NiRefObject::m_uiRefCount` (Xbox PDB).
        0x15C m_uiRefCount: u32,
        /// `BSArchiveHeader::iTag` (Xbox PDB).
        0x160 iTag: u32,
        /// `BSArchiveHeader::iVersion` (Xbox PDB).
        0x164 iVersion: u32,
        /// `BSArchiveHeader::iHeaderSize` (Xbox PDB).
        0x168 iHeaderSize: u32,
        /// `BSArchiveHeader::oFlags` (Xbox PDB).
        0x16C oFlags: u32,
        /// `BSArchiveHeader::iDirectories` (Xbox PDB).
        0x170 iDirectories: u32,
        /// `BSArchiveHeader::iFiles` (Xbox PDB).
        0x174 iFiles: u32,
        /// `BSArchiveHeader::iDirectoryNamesLength` (Xbox PDB).
        0x178 iDirectoryNamesLength: u32,
        /// `BSArchiveHeader::iFileNamesLength` (Xbox PDB).
        0x17C iFileNamesLength: u32,
        /// `BSArchiveHeader::iArchiveType` (Xbox PDB).
        0x180 iArchiveType: u16,
        /// `BSArchive::pDirectories` (Xbox PDB): 16-byte directory entries,
        /// each with its file entries' array at +0xc.
        0x184 pDirectories: u32,
        /// `ArchiveFileTime` (Xbox PDB).
        0x188 ArchiveFileTime: u64,
        /// `iFileNameArrayOffset` (Xbox PDB).
        0x190 iFileNameArrayOffset: u32,
        /// `iLastDirectoryIndex` (Xbox PDB).
        0x194 iLastDirectoryIndex: u32,
        /// `iLastFileIndex` (Xbox PDB).
        0x198 iLastFileIndex: u32,
        /// `ArchiveCriticalSection` (Xbox PDB): a Windows critical section here.
        0x19C ArchiveCriticalSection: u32,
        /// `cArchiveFlags` (Xbox PDB).
        0x1B4 cArchiveFlags: u8,
        /// `pDirectoryStringArray` (Xbox PDB).
        0x1B8 pDirectoryStringArray: u32,
        /// `pDirectoryStringOffsets` (Xbox PDB).
        0x1BC pDirectoryStringOffsets: u32,
        /// `pFileNameStringArray` (Xbox PDB).
        0x1C0 pFileNameStringArray: u32,
        /// `pFileNameStringOffsets` (Xbox PDB): one array per directory.
        0x1C4 pFileNameStringOffsets: u32,
        /// `m_iRuntimeID` (Xbox PDB).
        0x1C8 m_iRuntimeID: u32,
    }
}

/// The memory manager (`011f6238`) and its allocate (`00aa3e40`, thiscall:
/// size) and deallocate (`00aa4060`, thiscall: block).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// A byte `00af4490` sets; `FileFinder` and `00afb190` read it too.
const SEARCH_PATHS_DISABLED: u32 = 0x011a_cdf9;
/// A `char[0x104]` path `00af43a0` fills.
const ARCHIVE_PATH: u32 = 0x011f_8050;
const TEXT_DATA_CAPITAL: u32 = 0x010a_4588;

fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32()
}

/// `00afb2a0`, `00afb190`, `00afa550`, `00afa750` and `00afad00` (this file; `00afac20` is
/// `ARCHIVE_PER_FILE`), called by their addresses: the direct file access row (`crates/host`)
/// replaces them with their full-offset forms.
const VALID_FILE: u32 = 0x00af_b2a0;

// Typed from 00afb2a0
/// Whether a file's entry has data, and is stored the way the archive's flag says unless `any` is set.
pub fn fn_00afb2a0(e: &mut Engine, this: Ptr<Archive>, entry: Ptr, any: bool) -> bool {
    let word = e.mem.u32(entry.addr() + 0xc);
    if !any {
        let entry_bit = word & 0x8000_0000 != 0;
        let archive_bit = e.get(this, Archive::cArchiveFlags) & 8 != 0;
        if entry_bit != archive_bit {
            return false;
        }
    }
    e.mem.u32(entry.addr() + 0xc) & 0x7fff_ffff != 0
}

/// A file entry's offset: the low 31 bits of its word at +0xc, where bit 31 is a mark
/// ([`fn_00afb2a0`]).
fn entry_offset(e: &Engine, entry: u32) -> u32 {
    e.mem.u32(entry.wrapping_add(0xc)) & 0x7fff_ffff
}

/// An invalidated file: its entry's offset (+0xc) cleared, which leaves it no data. Bit 31 (its
/// mark) stays.
fn clear_offset(e: &mut Engine, entry: u32) {
    let word = e.mem.u32(entry.wrapping_add(0xc));
    e.mem.set_u32(entry.wrapping_add(0xc), word & 0x8000_0000);
}

// Typed from 00afb190
/// Unnamed in the engine map (thiscall on an `Archive`, unused; two words):
/// while the byte `011acdf9` is set and bit 31 of the `entry`'s word at +8
/// is clear, looks for `"Data\" + name` on disk (`_access`). Found: the low
/// 31 bits of the entry's word at +0xc are cleared and the answer is true.
/// Otherwise (also for a null `name`) bit 31 of the word at +8 is set and
/// the answer is false.
pub fn fn_00afb190(e: &mut Engine, _unused_0: Ptr<Archive>, entry: Ptr, name: Ptr) -> bool {
    if e.global::<u8>(SEARCH_PATHS_DISABLED) == 0 || e.mem.u32(entry.addr() + 8) & 0x8000_0000 != 0
    {
        return false;
    }
    if !name.is_null() {
        let found = e.with_stack(0x104, |e, local| {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    crate::word_as(local),
                    crate::word_as(0x104u32),
                    crate::word_as(TEXT_DATA_CAPITAL)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(
                    e,
                    crate::word_as(local),
                    crate::word_as(0x104u32),
                    crate::word_as(name)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_bf05,
                crate::crt::stdio::access(e, crate::word_as(local), crate::word_as(0u32))
            )
            .into_ret()
            .i32()
                != -1
        });
        if found {
            clear_offset(e, entry.addr());
            return true;
        }
    }
    let word = e.mem.u32(entry.addr() + 8);
    e.mem.set_u32(entry.addr() + 8, word | 0x8000_0000);
    false
}

/// The `ArchiveFile` and `CompressedArchiveFile` allocation sizes.
const ARCHIVE_FILE_SIZE: u32 = 0x160;
const COMPRESSED_ARCHIVE_FILE_SIZE: u32 = 0x178;

/// Makes the file object for the 16-byte file `entry` of `archive` (shared
/// by `00afa550` and `00afa750`, inlined in both): an `ArchiveFile` when
/// bit 2 of the archive's `oFlags` equals bit 30 of the entry's size word
/// (+8), a `CompressedArchiveFile` otherwise, each constructed with
/// `(path, archive, offset ([`entry_offset`]), size (+8, low 30 bits), passed)`; null when the
/// allocation fails.
fn make_file(
    e: &mut Engine,
    archive: Ptr<Archive>,
    entry: u32,
    offset: impl FnOnce(&Engine) -> u32,
    passed: u32,
    path: u32,
) -> u32 {
    let archive_bit = e.get(archive, Archive::oFlags) & 4 != 0;
    let entry_bit = e.mem.u32(entry + 8) & 0x4000_0000 != 0;
    if archive_bit == entry_bit {
        let block = allocate(e, ARCHIVE_FILE_SIZE);
        if block == 0 {
            return 0;
        }
        let size = e.mem.u32(entry + 8) & 0x3fff_ffff;
        let offset = offset(e);
        typed_call!(
            crate::archives::FAMILY,
            0x00af_b300,
            crate::archives::member::construct(
                e,
                crate::word_as(block),
                crate::word_as(path),
                crate::word_as(archive),
                crate::word_as(offset),
                crate::word_as(size),
                crate::word_as(passed)
            )
        )
        .addr()
    } else {
        let block = allocate(e, COMPRESSED_ARCHIVE_FILE_SIZE);
        if block == 0 {
            return 0;
        }
        let size = e.mem.u32(entry + 8) & 0x3fff_ffff;
        let offset = offset(e);
        typed_call!(
            crate::archives::FAMILY,
            0x00af_c430,
            crate::archives::member::construct_compressed(
                e,
                crate::word_as(block),
                crate::word_as(path),
                crate::word_as(archive),
                crate::word_as(offset),
                crate::word_as(size),
                crate::word_as(passed)
            )
        )
        .addr()
    }
}

// Typed from 00afa550
/// Opens a file of the archive by its directory and file index, or gives null when its entry has no data.
pub fn fn_00afa550(
    e: &mut Engine,
    this: Ptr<Archive>,
    directory: u32,
    file: u32,
    passed: u32,
    path: u32,
) -> u32 {
    let directories = e.get(this, Archive::pDirectories);
    let files = e
        .mem
        .u32(directories.wrapping_add(directory << 4).wrapping_add(0xc));
    let entry = (file << 4).wrapping_add(files);
    if entry == 0 || !e.call(VALID_FILE, &args![this, entry, false]).bool() {
        return 0;
    }
    let offset = entry_offset(e, entry);
    make_file(e, this, entry, |_| offset, passed, path)
}

// Typed from 00afa750
/// As [`fn_00afa550`], for an entry the caller already has.
pub fn fn_00afa750(e: &mut Engine, this: Ptr<Archive>, entry: Ptr, passed: u32, path: u32) -> u32 {
    if entry.is_null() || !e.call(VALID_FILE, &args![this, entry, false]).bool() {
        return 0;
    }
    let entry = entry.addr();
    make_file(e, this, entry, |e| entry_offset(e, entry), passed, path)
}

/// Two `BSSimpleArray`s of allocated blocks `00af5820` empties and deletes
/// (each a pointer to the array object: buffer at +4, size at +8).
const FILE_HASHES: u32 = 0x011f_8168;
const DIRECTORY_HASHES: u32 = 0x011f_816c;
const TEXT_DATA_INVALIDATION: u32 = 0x010a_4580;
const TEXT_EMPTY_SECOND: u32 = 0x010a_4346;

/// The hash at `index` of the array object the global `array` holds (buffer at +4, size at +8;
/// the global is read again at each step), `None` past its end.
fn listed_hash(e: &Engine, array: u32, index: u32) -> Option<u32> {
    if index >= e.mem.u32(e.global::<u32>(array) + 8) {
        return None;
    }
    let buffer = e.mem.u32(e.global::<u32>(array) + 4);
    Some(e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4))))
}

/// Whether the directory hashes, if there are any, hold the 8-byte hash at `directory`
/// (`00afce90` with the listed hash as `this`).
fn directory_listed(e: &mut Engine, directory: u32) -> bool {
    if e.global::<u32>(DIRECTORY_HASHES) == 0 {
        return false;
    }
    let mut index = 0u32;
    while let Some(hash) = listed_hash(e, DIRECTORY_HASHES, index) {
        if typed_call!(
            crate::archives::FAMILY,
            0x00af_ce90,
            crate::archives::records::compare(e, crate::word_as(hash), crate::word_as(directory))
        )
        .into_ret()
        .i32()
            == 0
        {
            return true;
        }
        index += 1;
    }
    false
}

/// Whether the file hashes, if there are any, hold the 8-byte hash at `file`. The exe has the
/// comparison inlined here.
fn file_listed(e: &Engine, file: u32) -> bool {
    if e.global::<u32>(FILE_HASHES) == 0 {
        return false;
    }
    let mut index = 0u32;
    while let Some(hash) = listed_hash(e, FILE_HASHES, index) {
        if e.mem.u32(hash + 4) == e.mem.u32(file + 4) && e.mem.u32(hash) == e.mem.u32(file) {
            return true;
        }
        index += 1;
    }
    false
}

// Typed from 00afad00
/// Clears the offsets of the files that archive invalidation lists, and counts them.
pub fn fn_00afad00(e: &mut Engine, this: Ptr<Archive>) -> u32 {
    let mut invalidated = 0u32;
    if e.global::<u32>(DIRECTORY_HASHES) == 0 && e.global::<u32>(FILE_HASHES) == 0 {
        return 0;
    }
    let flags = e.get(this, Archive::oFlags);
    if flags & 1 == 0 || flags & 2 == 0 {
        return e.with_stack(8, |e, local| {
            typed_call!(
                crate::archives::FAMILY,
                0x00b0_1510,
                crate::archives::loose::object_exists(
                    e,
                    crate::word_as(this),
                    crate::word_as(local)
                )
            );
            typed_call!(
                crate::archives::FAMILY,
                0x00b0_1590,
                crate::archives::loose::count_newer(
                    e,
                    crate::word_as(this),
                    crate::word_as(ARCHIVE_PATH),
                    crate::word_as(TEXT_EMPTY_SECOND),
                    crate::word_as(local)
                )
            )
            .into_ret()
            .u32()
        });
    }
    let mut index = 0u32;
    while index < e.get(this, Archive::iDirectories) {
        let directory = (index << 4).wrapping_add(e.get(this, Archive::pDirectories));
        if directory_listed(e, directory) {
            let mut file = 0u32;
            while file < e.mem.u32(directory + 8) {
                let entry = (file << 4).wrapping_add(e.mem.u32(directory + 0xc));
                clear_offset(e, entry);
                file += 1;
            }
            invalidated = invalidated.wrapping_add(e.mem.u32(directory + 8));
            index += 1;
            continue;
        }
        let on_disk = e.with_stack(0x104, |e, local| {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_65a6,
                crate::crt::string_b::strcpy_s(
                    e,
                    crate::word_as(local),
                    crate::word_as(0x104u32),
                    crate::word_as(TEXT_DATA_INVALIDATION)
                )
            );
            let name = typed_call!(
                crate::archives::FAMILY,
                0x00af_94c0,
                crate::archives::tables::directory_name(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6bd2,
                crate::crt::string::strcat_s(
                    e,
                    crate::word_as(local),
                    crate::word_as(0x104u32),
                    crate::word_as(name)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_bf05,
                crate::crt::stdio::access(e, crate::word_as(local), crate::word_as(0u32))
            )
            .into_ret()
            .i32()
                != -1
        });
        if on_disk {
            let mut file = 0u32;
            while file < e.mem.u32(directory + 8) {
                let entry = (file << 4).wrapping_add(e.mem.u32(directory + 0xc));
                if file_listed(e, entry) {
                    clear_offset(e, entry);
                    invalidated = invalidated.wrapping_add(1);
                }
                file += 1;
            }
        }
        index += 1;
    }
    invalidated
}

// Typed from 00afac20
/// Clears the offset of the file with these two hashes. True when the archive has it.
pub fn fn_00afac20(
    e: &mut Engine,
    this: Ptr<Archive>,
    directory: Ptr,
    file: Ptr,
    _unused_3: u32,
) -> bool {
    e.with_stack(8, |e, indices| {
        let directory_index = indices.addr();
        let file_index = directory_index + 4;
        if !typed_call!(
            crate::archives::FAMILY,
            0x00af_9bf0,
            crate::archives::find::find(
                e,
                crate::word_as(this),
                crate::word_as(directory),
                crate::word_as(file),
                crate::word_as(directory_index),
                crate::word_as(file_index),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
        let record =
            (e.mem.u32(directory_index) << 4).wrapping_add(e.get(this, Archive::pDirectories));
        let entry = (e.mem.u32(file_index) << 4).wrapping_add(e.mem.u32(record.wrapping_add(0xc)));
        clear_offset(e, entry);
        true
    })
}

// Typed from 00afac90
/// Clears the offset of a file of a known directory. True when the directory has it.
pub fn fn_00afac90(
    e: &mut Engine,
    this: Ptr<Archive>,
    directory: u32,
    file: Ptr,
    _unused_3: u32,
) -> bool {
    e.with_stack(4, |e, index| {
        if !typed_call!(
            crate::archives::FAMILY,
            0x00af_a120,
            crate::archives::find::find_file(
                e,
                crate::word_as(this),
                crate::word_as(directory),
                crate::word_as(file),
                crate::word_as(index),
                crate::word_as(0u32),
                crate::word_as(false)
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
        let record = (directory << 4).wrapping_add(e.get(this, Archive::pDirectories));
        let entry =
            (e.mem.u32(index.addr()) << 4).wrapping_add(e.mem.u32(record.wrapping_add(0xc)));
        clear_offset(e, entry);
        true
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00af_a550,
            fn_00afa550(Ptr<Archive>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00af_a750, fn_00afa750(Ptr<Archive>, Ptr, u32, u32) -> u32),
        entry!(
            0x00af_ac20,
            fn_00afac20(Ptr<Archive>, Ptr, Ptr, u32) -> bool
        ),
        entry!(
            0x00af_ac90,
            fn_00afac90(Ptr<Archive>, u32, Ptr, u32) -> bool
        ),
        entry!(0x00af_ad00, fn_00afad00(Ptr<Archive>) -> u32),
        entry!(0x00af_b190, fn_00afb190(Ptr<Archive>, Ptr, Ptr) -> bool),
        entry!(0x00af_b2a0, fn_00afb2a0(Ptr<Archive>, Ptr, bool) -> bool),
    ]
}
