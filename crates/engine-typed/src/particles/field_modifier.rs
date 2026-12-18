//! `NiPSysFieldModifier` base constructor and member copy (`gamebryo-048`: 2 functions).

use super::{modifier_base, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

/// `NiPSysFieldModifier` vtable and field offsets.
const VTABLE: u32 = 0x010c_0b5c;
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE: u32 = 0x28;
const MAX_DISTANCE_SQR: u32 = 0x2c;

// Typed from 00c31ff0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, this.cast())
    );
    let base = this.addr();
    let zero = 0.0f32.to_bits();
    e.mem.set_u32(base.wrapping_add(MAGNITUDE), zero);
    e.mem.set_u32(base.wrapping_add(ATTENUATION), zero);
    e.mem.set_u32(base.wrapping_add(FIELD_OBJECT), 0);
    e.mem.set_u32(base.wrapping_add(MAX_DISTANCE), zero);
    e.mem.set_u8(base.wrapping_add(USE_MAX_DISTANCE), 0);
    e.mem.set_u32(base.wrapping_add(MAX_DISTANCE_SQR), zero);
    e.mem.set_u32(base, VTABLE);
    this
}

// Typed from 00c32020
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    let (from, to) = (this.addr(), clone.addr());
    let field_object = e.mem.u32(from.wrapping_add(FIELD_OBJECT));
    e.mem.set_u32(to.wrapping_add(FIELD_OBJECT), field_object);
    for off in [MAGNITUDE, ATTENUATION] {
        let value = x87_quiet_bits(e.mem.u32(from.wrapping_add(off)));
        e.mem.set_u32(to.wrapping_add(off), value);
    }
    let flag = e.mem.u8(from.wrapping_add(USE_MAX_DISTANCE));
    e.mem.set_u8(to.wrapping_add(USE_MAX_DISTANCE), flag);
    for off in [MAX_DISTANCE, MAX_DISTANCE_SQR] {
        let value = x87_quiet_bits(e.mem.u32(from.wrapping_add(off)));
        e.mem.set_u32(to.wrapping_add(off), value);
    }
}
