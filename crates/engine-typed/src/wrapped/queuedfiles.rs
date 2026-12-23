use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The imported `InterlockedIncrement`, `InterlockedDecrement` and
/// `InterlockedCompareExchange` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const KEY_COUNTER: u32 = 0x0120_2d9c;
const KEY: u32 = 0x10;
const CHILDREN: u32 = 0x20;
/// `QueuedFileEntry::pFileName` and `pFileEntry` (Xbox PDB).
const FILE_NAME: u32 = 0x28;
const FILE_ENTRY: u32 = 0x2c;
/// `BSSimpleArray::pBuffer`, `iSize`, `iReservedSize` and `QueuedChildren::iNumChildrenFinished`.
const BUFFER: u32 = 0x4;
const SIZE: u32 = 0x8;

/// The offset bits of an archive file entry's word +0xc in the original (bit 31 is a mark;
/// `engine-bs`'s `bssystem::archive`).
const OFFSET_BITS: u32 = 0x7fff_ffff;

// Typed from 00c3d440
/// `QueuedFileEntry::GenerateKey`: the task's key from its archive, its offset there and a running count.
pub fn queued_file_entry_generate_key(e: &mut Engine, this: u32) {
    let entry = e.mem.u32(this + FILE_ENTRY);
    if entry == 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_db70,
            crate::cell_refs::model_requests::io_task_generate_key(e, crate::word_as(this))
        );
        return;
    }
    let counter = e.call(INTERLOCKED_INCREMENT, &args![KEY_COUNTER]).u16();
    let key = e.mem.u64(this + KEY);
    let shifted = typed_call!(
        crate::crt::FAMILY,
        0x00ec_77e0,
        crate::crt::unplaced_b_g5::allshr(e, key, crate::word_as(0x10u8))
    )
    .into_ret()
    .u8();
    let entry = e.mem.u32(this + FILE_ENTRY);
    let index = e.mem.u32(entry + 0xc) & OFFSET_BITS;
    let file_index = e.vcall(this, 0x2c, &[]).u8() as i8;
    let high = typed_call!(
        crate::crt::FAMILY,
        0x00ec_7810,
        crate::crt::unplaced_b_g5::allshl(e, i64::from(file_index) as u64, crate::word_as(0x38u8))
    );
    let middle = typed_call!(
        crate::crt::FAMILY,
        0x00ec_7810,
        crate::crt::unplaced_b_g5::allshl(e, u64::from(index), crate::word_as(0x18u8))
    );
    let low = typed_call!(
        crate::crt::FAMILY,
        0x00ec_7810,
        crate::crt::unplaced_b_g5::allshl(e, u64::from(shifted), crate::word_as(0x10u8))
    );
    let key = high | middle | low | u64::from(counter);
    e.mem.set_u32(this + KEY, crate::crt::low_word(key));
    e.mem
        .set_u32(this + KEY + 4, crate::crt::low_word(key >> 32));
}

/// `sprintf_s` (`00406d00`, `cdecl`: buffer, size, format, arguments) and `strcat_s`
/// (`00ec6bd2`, `cdecl`: destination, size, source).
const SPRINTF_S: u32 = 0x0040_6d00;
/// The description formats: `"Queued %s %s with file entry offset %i and size %i"`
/// (`010c15cc`), `"Queued %s with file entry offset %i and size %i"` (`010c159c`) and
/// `"Queued %s %s"` (`010c158c`), and the separator before a child's description
/// (`010c1584`, a line break then `" * "`).
const DESCRIPTION_WITH_NAME: u32 = 0x010c_15cc;
const DESCRIPTION_WITHOUT_NAME: u32 = 0x010c_159c;
const DESCRIPTION_NAME_ONLY: u32 = 0x010c_158c;
const CHILD_SEPARATOR: u32 = 0x010c_1584;
/// The size of the stack buffer a child's description is written into.
const CHILD_DESCRIPTION_SIZE: u32 = 0x32c8;
/// The archive entry's words the description prints: the offset (+0xC, low 31 bits) and the size (+8, low 30 bits).
const ENTRY_OFFSET: u32 = 0xc;
const ENTRY_SIZE: u32 = 0x8;

// Typed from 00c3d0e0
/// `QueuedFileEntry::GetDescription`: the task's file, offset and size as text, then its children's.
pub fn queued_file_entry_get_description(
    e: &mut Engine,
    this: u32,
    buffer: u32,
    size: u32,
    text: u32,
) -> bool {
    let entry = e.mem.u32(this + FILE_ENTRY);
    let name = e.mem.u32(this + FILE_NAME);
    if entry != 0 && name != 0 {
        let offset = e.mem.u32(entry + ENTRY_OFFSET) & OFFSET_BITS;
        let length = e.mem.u32(entry + ENTRY_SIZE) & 0x3fff_ffff;
        e.call(
            SPRINTF_S,
            &args![
                buffer,
                size,
                DESCRIPTION_WITH_NAME,
                text,
                name,
                offset,
                length
            ],
        );
    } else if entry != 0 {
        let length = e.mem.u32(entry + ENTRY_SIZE) & 0x3fff_ffff;
        let offset = e.mem.u32(entry + ENTRY_OFFSET) & OFFSET_BITS;
        e.call(
            SPRINTF_S,
            &args![buffer, size, DESCRIPTION_WITHOUT_NAME, text, offset, length],
        );
    } else {
        e.call(
            SPRINTF_S,
            &args![buffer, size, DESCRIPTION_NAME_ONLY, text, name],
        );
    }
    if e.mem.u32(this + CHILDREN) == 0 {
        return true;
    }
    e.with_stack(CHILD_DESCRIPTION_SIZE, |e, child_text| {
        let mut index = 0u32;
        while index < e.mem.u32(e.mem.u32(this + CHILDREN) + SIZE) {
            let children = e.mem.u32(this + CHILDREN);
            let slot = e
                .mem
                .u32(children + BUFFER)
                .wrapping_add(index.wrapping_mul(4));
            let child = e.mem.u32(slot);
            if child != 0
                && e.vcall(child, 0x10, &args![child_text, CHILD_DESCRIPTION_SIZE])
                    .u8()
                    != 0
            {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6bd2,
                    crate::crt::string::strcat_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(size),
                        crate::word_as(CHILD_SEPARATOR)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6bd2,
                    crate::crt::string::strcat_s(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(size),
                        crate::word_as(child_text)
                    )
                );
            }
            index = index.wrapping_add(1);
        }
    });
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c3_d0e0, queued_file_entry_get_description(u32, u32, u32, u32) -> bool),
        entry!(0x00c3_d440, queued_file_entry_generate_key(u32)),
    ]
}
