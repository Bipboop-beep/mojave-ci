//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 0082ea80
pub fn falloutaudio_write_u32_at_7dc(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x7dc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 0082eac0
pub fn falloutaudio_read_u8_at_5f9(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x5f9;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0082f140
pub fn write_global_u32_2(e: &mut Engine, this: Ptr) {
    const BASE_VTABLE: u32 = 0x0107_cb6c;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 0082f240
pub fn write_global_u32_3(e: &mut Engine, this: Ptr) -> Ptr {
    const BASE_VTABLE: u32 = 0x0107_cb6c;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    this
}

// Typed from 00831f70
pub fn return_zero_2(_e: &mut Engine, _interface: Ptr) -> u32 {
    0
}

// Typed from 008397d0
pub fn impactmixer_read_u8_at_7c6(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x7c6;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00839da0
pub fn impactmixer_read_mixer_flags(e: &mut Engine) -> bool {
    const MIXER_FLAGS: u32 = 0x011d_d878;
    const MASK: u32 = 2;
    e.mem.u32(MIXER_FLAGS) & MASK != 0
}

// Typed from 00843150
pub fn bgsreconstructformsinallfilesmap_read_u8_at_14(e: &mut Engine, this: Ptr) -> u8 {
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
        entry!(0x0082_ea80, falloutaudio_write_u32_at_7dc(Ptr)),
        entry!(0x0082_eac0, falloutaudio_read_u8_at_5f9(Ptr) -> u8),
        entry!(0x0082_f140, write_global_u32_2(Ptr)),
        entry!(0x0082_f240, write_global_u32_3(Ptr) -> Ptr),
        entry!(0x0083_1f70, return_zero_2(Ptr) -> u32),
        entry!(0x0083_97d0, impactmixer_read_u8_at_7c6(Ptr) -> u8),
        entry!(0x0083_9da0, impactmixer_read_mixer_flags() -> bool),
        entry!(0x0084_3150, bgsreconstructformsinallfilesmap_read_u8_at_14(Ptr) -> u8),
        entry!(0x00c9_8250, bs_send_debug_page_get_responce_buffer(Ptr, u32, u32, u32) -> u32),
    ]
}
