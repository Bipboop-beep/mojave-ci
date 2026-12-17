use super::hkpcharactermotion_state::write_diagonal;
use super::HkpCharacterMotion;
use engine_core::prelude::*;
fn reciprocal_of_first_lane(e: &Engine, this: Ptr<HkpCharacterMotion>) -> f32 {
    let m = x87_quiet(e.mem.f32(this.addr() + INERTIA_AND_MASS_INV));
    crate::native::to_float(1.0f64 / m as f64)
}

const INERTIA_AND_MASS_INV: u32 = 0xc0;

// Typed from 00d1ecc0
pub fn hkp_character_motion_get_inertia_local(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    out: Ptr,
) {
    let inverse = reciprocal_of_first_lane(e, this);
    write_diagonal(e, out, x87_quiet(inverse));
}

// Typed from 00d1ed00
pub fn hkp_character_motion_get_inertia_world(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    out: Ptr,
) {
    let inverse = reciprocal_of_first_lane(e, this);
    write_diagonal(e, out, x87_quiet(inverse));
}

// Typed from 00d1ee80
pub fn hkp_character_motion_get_inertia_inv_world(
    e: &mut Engine,
    this: Ptr<HkpCharacterMotion>,
    out: Ptr,
) {
    let value = x87_quiet(e.mem.f32(this.addr() + INERTIA_AND_MASS_INV));
    write_diagonal(e, out, value);
}
