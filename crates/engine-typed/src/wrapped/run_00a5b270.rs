use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NiGlobalStringTable` (Xbox PDB, 0x2100 bytes): `m_kHashArray`, 0x201
    /// `NiTPrimitiveArray<char *>` of 0x10 bytes at +0, and
    /// `m_kCriticalSection` at +0x2080 (see [`CRITICAL_SECTION`]).
    pub struct NiGlobalStringTable: 0x2100 {}
}

/// Offset of `m_kCriticalSection` (Xbox PDB) in the table.
const CRITICAL_SECTION: u32 = 0x2080;
/// Size the table is allocated with.
const TABLE_SIZE: u32 = 0x2100;

/// The word holding the table (null before `00a5b630` and after
/// `00a5b660`).
pub const STRING_TABLE: u32 = 0x011f_42c0;

/// `MemoryManager` singleton and its `Allocate` / `Deallocate` (Xbox PDB).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

/// Import slots (KERNEL32).
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

/// The per-thread word at `TLS + 0x2b4` that insertions set to 8 for their
/// duration (the allocation context), restoring the old value after.
const TLS_CONTEXT: u32 = 0x2b4;
const STRING_CONTEXT: u32 = 8;

// Typed from 00a5b460
/// Frees the strings of the string table that nothing uses.
pub fn fn_00a5b460(e: &mut Engine) {
    let table = Ptr::<NiGlobalStringTable>::new(e.mem.u32(STRING_TABLE));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_b3c0,
        crate::dispatch::unplaced_b_g2::global_string_table_free_unused(e, crate::word_as(table))
    );
}

// Typed from 00a5b630
/// Makes the string table.
pub fn fn_00a5b630(e: &mut Engine) {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, TABLE_SIZE])
        .u32();
    let table = if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_b530,
            crate::dispatch::unplaced_b_g2::global_string_table_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(STRING_TABLE, table);
}

// Typed from 00a5b690
/// The string table's copy of a string, with one more reference to it.
pub fn fn_00a5b690(e: &mut Engine, string: Ptr) -> Ptr {
    if string.is_null() {
        return Ptr::new(0);
    }
    let mut length = 0u32;
    while e.mem.u8(string.addr().wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    let section = e.mem.u32(STRING_TABLE).wrapping_add(CRITICAL_SECTION);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let table = Ptr::<NiGlobalStringTable>::new(e.mem.u32(STRING_TABLE));
    let found = typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_b300,
        crate::dispatch::unplaced_b_g2::global_string_table_find(
            e,
            crate::word_as(table),
            crate::word_as(string),
            crate::word_as(length)
        )
    )
    .into_ret()
    .ptr();
    if !found.is_null() {
        e.call(INTERLOCKED_INCREMENT, &args![found.addr().wrapping_sub(8)]);
        let section = e.mem.u32(STRING_TABLE).wrapping_add(CRITICAL_SECTION);
        e.call(LEAVE_CRITICAL_SECTION, &args![section]);
        return found;
    }
    let context = e.tls().wrapping_add(TLS_CONTEXT);
    let saved = e.mem.u32(context);
    let mut size = length.wrapping_add(9);
    e.mem.set_u32(context, STRING_CONTEXT);
    if size & 3 != 0 {
        size = size.wrapping_add(4 - (size & 3));
    }
    let block = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size))
    )
    .addr();
    let handle = block.wrapping_add(8);
    e.mem.set_u32(block, 1);
    e.mem.set_u32(block.wrapping_add(4), length);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(handle),
            crate::word_as(string),
            crate::word_as(length.wrapping_add(1))
        )
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        let table = e.mem.u32(STRING_TABLE);
        typed_call!(crate::dispatch::FAMILY, 0x00a5_b5a0, crate::dispatch::runtime_objects::update_enter_critical_section(e, crate::word_as(table), crate::word_as(slot), crate::word_as(length)); inline);
    });
    let section = e.mem.u32(STRING_TABLE).wrapping_add(CRITICAL_SECTION);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    e.mem.set_u32(context, saved);
    Ptr::new(handle)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_b460, fn_00a5b460()),
        entry!(0x00a5_b630, fn_00a5b630()),
        entry!(0x00a5_b690, fn_00a5b690(Ptr) -> Ptr),
    ]
}
