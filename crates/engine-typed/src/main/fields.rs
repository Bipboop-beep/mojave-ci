//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 0082ea80
pub fn write_u32_0082ea80(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x7dc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 0082eac0
pub fn read_u8_0082eac0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x5f9;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0082f140
pub fn write_u32_0082f140(e: &mut Engine, this: Ptr) {
    const BASE_VTABLE_0107CB6C: u32 = 0x0107_cb6c;
    e.mem.set_u32(this.addr(), BASE_VTABLE_0107CB6C);
}

// Typed from 0082f240
pub fn write_u32_0082f240(e: &mut Engine, this: Ptr) -> Ptr {
    const BASE_VTABLE_0107CB6C: u32 = 0x0107_cb6c;
    e.mem.set_u32(this.addr(), BASE_VTABLE_0107CB6C);
    this
}

// Typed from 00831f70
pub fn constant_00831f70(_e: &mut Engine, _interface: Ptr) -> u32 {
    0
}

// Typed from 008397d0
pub fn read_u8_008397d0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x7c6;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00839da0
pub fn read_u32_00839da0(e: &mut Engine) -> bool {
    const MIXER_FLAGS: u32 = 0x011d_d878;
    const MASK: u32 = 2;
    e.mem.u32(MIXER_FLAGS) & MASK != 0
}

// Typed from 00843150
pub fn read_u8_00843150(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x14;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00c98250
pub fn bs_send_debug_page_get_responce_buffer(
    _e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    const OFFSET: u32 = 8;
    this.addr().wrapping_add(OFFSET)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_ea80, write_u32_0082ea80(Ptr)),
        entry!(0x0082_eac0, read_u8_0082eac0(Ptr) -> u8),
        entry!(0x0082_f140, write_u32_0082f140(Ptr)),
        entry!(0x0082_f240, write_u32_0082f240(Ptr) -> Ptr),
        entry!(0x0083_1f70, constant_00831f70(Ptr) -> u32),
        entry!(0x0083_97d0, read_u8_008397d0(Ptr) -> u8),
        entry!(0x0083_9da0, read_u32_00839da0() -> bool),
        entry!(0x0084_3150, read_u8_00843150(Ptr) -> u8),
        entry!(0x00c9_8250, bs_send_debug_page_get_responce_buffer(Ptr, u32, u32, u32) -> u32),
    ]
}
