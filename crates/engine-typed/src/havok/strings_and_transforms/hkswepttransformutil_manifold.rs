use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::strings_and_transforms::hkswepttransformutil_link::interpolate;
use engine_core::prelude::*;

// Typed from 00cf1710
pub fn hk_swept_transform_util_lerp2_ha(
    e: &mut Engine,
    swept: Ptr,
    time: f32,
    extra: f32,
    out: Ptr,
) {
    let start = e.mem.u32(swept.addr() + 0xc);
    let inverse_step = e.mem.u32(swept.addr() + 0x1c);
    let elapsed = store_float(rounded(x87_load32(time.to_bits()) - x87_m32(start)));
    let shifted = store_float(rounded(x87_load32(elapsed) + x87_m32(extra.to_bits())));
    let t = rounded(x87_load32(shifted) * x87_m32(inverse_step));
    interpolate(e, swept.addr(), store_float(t), out.addr());
}

// Typed from 00cf1920
pub fn interpolate_by_fraction(e: &mut Engine, swept: Ptr, factor: f32, out: Ptr) {
    interpolate(e, swept.addr(), factor.to_bits(), out.addr());
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
