//! `NiSCMExtraData`: RTTI and scalar deleting destructor (`00ee89a0`, `00ee89b0`).

use super::extra_data;
use super::helpers::{ni_free, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const SCM_EXTRA_DATA_RTTI: u32 = 0x0127_0908;
const SCM_EXTRA_DATA_VTABLE: u32 = 0x0110_129c;
const SCM_EXTRA_DATA_SIZE: u32 = 0x30;

/// Only entry slots 0 (+0x24) and 2 (+0x2c) of `m_apkEntries` are freed in FalloutNV.exe.
const FIELD_ENTRY_0: u32 = 0x24;
const FIELD_ENTRY_2: u32 = 0x2c;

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
        entry!(0x00ee_89a0, get_rtti() -> Ptr),
        entry!(0x00ee_89b0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
