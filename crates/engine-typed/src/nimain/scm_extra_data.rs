//! `NiSCMExtraData`: RTTI and scalar deleting destructor (`00ee89a0`, `00ee89b0`).

use super::helpers::{assign_fixed_string, empty_fixed_string, ni_alloc, ni_free, ni_sized_delete};
use super::{extra_data, object_net};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const SCM_EXTRA_DATA_RTTI: u32 = 0x0127_0908;
const SCM_EXTRA_DATA_VTABLE: u32 = 0x0110_129c;
const SCM_EXTRA_DATA_SIZE: u32 = 0x30;
const FIELD_COUNT_0: u32 = 0x0c;
const FIELD_COUNT_2: u32 = 0x14;
const FIELD_USED_0: u32 = 0x18;
const FIELD_USED_2: u32 = 0x20;
const ENTRY_STRIDE: u32 = 8;

/// Only entry slots 0 (+0x24) and 2 (+0x2c) of `m_apkEntries` are freed in FalloutNV.exe.
const FIELD_ENTRY_0: u32 = 0x24;
const FIELD_ENTRY_2: u32 = 0x2c;

// Typed from 00ee8910
pub fn construct(e: &mut Engine, this: Ptr, name: u32, first: u32, second: u32) -> Ptr {
    let base = this.addr();
    typed_call!(super::FAMILY, 0x00a7_b2e0, extra_data::construct(e, this));
    e.mem.set_u32(base, SCM_EXTRA_DATA_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a5_b950,
        object_net::set_name(e, this.cast(), Ptr::new(name))
    );
    for (count, count_at, used_at, array_at) in [
        (first, FIELD_COUNT_0, FIELD_USED_0, FIELD_ENTRY_0),
        (second, FIELD_COUNT_2, FIELD_USED_2, FIELD_ENTRY_2),
    ] {
        e.mem.set_u32(base + count_at, count);
        e.mem.set_u32(base + used_at, 0);
        let array = if count == 0 {
            0
        } else {
            ni_alloc(e, count.wrapping_mul(ENTRY_STRIDE))
        };
        e.mem.set_u32(base + array_at, array);
    }
    this
}

// Typed from 00ee89f0
pub fn entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let empty = empty_fixed_string(e);
    e.mem.set_u32(base, empty);
    for offset in [4u32, 8, 0xc, 0x10] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00ee8a10
pub fn entry_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let base = this.addr();
    let source = other.addr();
    let handle = e.mem.u32(source);
    assign_fixed_string(e, base, handle);
    for offset in [4u32, 8, 0xc, 0x10] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(base + offset, word);
    }
    this
}

// Typed from 00ee89a0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SCM_EXTRA_DATA_RTTI)
}

// Typed from 00ee89b0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let first = e.mem.u32(this.addr() + FIELD_ENTRY_0);
    e.mem.set_u32(this.addr(), SCM_EXTRA_DATA_VTABLE);
    ni_free(e, first);
    let third = e.mem.u32(this.addr() + FIELD_ENTRY_2);
    ni_free(e, third);
    typed_call!(super::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SCM_EXTRA_DATA_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ee_8910, construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ee_89a0, get_rtti() -> Ptr),
        entry!(0x00ee_89b0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ee_89f0, entry_construct(Ptr) -> Ptr),
        entry!(0x00ee_8a10, entry_assign(Ptr, Ptr) -> Ptr),
    ]
}
