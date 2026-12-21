use super::impact_records::{
    BGSDestructibleObjectForm, DestructibleObjectData, DestructibleObjectStage,
};
use crate::forms::impact_records::stage_at;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `double 100.0`.
pub(crate) const HUNDRED: u32 = 0x0101_7a40;
/// `float -1.0`.
pub(crate) const MINUS_ONE: u32 = 0x0101_2054;

// Typed from 00477970
/// First stage whose health percentage is below `percentage` and whose explosion has a radius of at
/// least `radius_limit` and a value from `006a78f0` of at least `other_limit`.
pub fn fn_00477970(
    e: &mut Engine,
    this: Ptr<BGSDestructibleObjectForm>,
    percentage: u8,
    radius_limit: f32,
    other_limit: f32,
    out: Ptr,
) -> f32 {
    let mut index = 0u32;
    loop {
        let data = e.get(this, BGSDestructibleObjectForm::pData);
        if index >= e.get(data, DestructibleObjectData::cNumStages) as u32 {
            return e.global(MINUS_ONE);
        }
        let stage = stage_at(e, data, index);
        let stage_percentage = e.get(stage, DestructibleObjectStage::cHealthPercentage);
        let explosion = e.get(stage, DestructibleObjectStage::pExplosion);
        if stage_percentage < percentage && !explosion.is_null() {
            let radius = e.inline_helper().call(0x0047_7900, &args![explosion]).f32() as f64;
            if radius_limit as f64 <= radius {
                let other = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_78f0,
                    crate::pathing::navmesh_search::center_radius(e, crate::word_as(explosion))
                )
                .into_ret()
                .f32() as f64;
                if other_limit as f64 <= other {
                    let hundred: f64 = e.global(HUNDRED);
                    let data = e.get(this, BGSDestructibleObjectForm::pData);
                    let health = e.get(data, DestructibleObjectData::iHealth);
                    let value =
                        ((x87_step(stage_percentage as f64) / hundred) * health as f64).single();
                    if !out.is_null() {
                        e.mem.set_u32(out.addr(), explosion.addr());
                    }
                    return value;
                }
            }
        }
        index += 1;
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0047_7970,
        fn_00477970(Ptr<BGSDestructibleObjectForm>, u8, f32, f32, Ptr) -> f32
    )]
}
