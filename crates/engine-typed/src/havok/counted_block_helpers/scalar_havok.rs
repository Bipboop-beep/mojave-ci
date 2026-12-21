use engine_core::prelude::*;
// Typed from 00d9e2b0
pub fn equal_triplet(e: &mut Engine, this: Ptr, out: u32, other: u32) -> u32 {
    let this = this.addr();
    let equal = (0..3u32).all(|word| e.mem.u32(other + 4 * word) == e.mem.u32(this + 4 * word));
    e.mem.set_u8(out, u8::from(equal));
    out
}

// Typed from 00da08e0
pub fn hkp_keyframed_rigid_motion_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x010c_59f4);
    if flag != 0 {
        // FLD1; FSTP: the float 1.0 (exact), then its bits shifted right 16, arithmetic.

        e.mem.set_u16(base + 0x11e, 0x3f80);
    }
    e.mem.set_u32(base, 0x010c_6bec);
}

// Typed from 00da0920
pub fn hkp_max_size_motion_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x010c_59f4);
    if flag != 0 {
        // FLD1; FSTP: the float 1.0 (exact), then its bits shifted right 16, arithmetic.

        e.mem.set_u16(base + 0x11e, 0x3f80);
    }
    e.mem.set_u32(base, 0x010c_6c64);
}
