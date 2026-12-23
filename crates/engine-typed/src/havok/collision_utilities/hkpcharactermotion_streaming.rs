use super::hkpcharactermotion_state::write_diagonal;
use super::HkpCharacterMotion;
use engine_core::prelude::*;
use engine_core::x87::{x87_div, x87_load32, x87_store32};
fn reciprocal_of_first_lane(e: &Engine, this: Ptr<HkpCharacterMotion>) -> f32 {
    let m = e.mem.u32(this.addr() + INERTIA_AND_MASS_INV);
    f32::from_bits(x87_store32(x87_div(1.0, x87_load32(m))))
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
