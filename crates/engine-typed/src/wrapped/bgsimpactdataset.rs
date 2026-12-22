use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The impact data set override (`011ca834`), or null: `0058eeb0` sets it.
const OVERRIDE_SET: u32 = 0x011c_a834;
/// The impact data set's twelve material slots, from +0x1c.
const SLOTS: u32 = 0x1c;

// Typed from 0058e9d0
/// The impact data for a material, through the override when one is set.
pub fn fn_0058e9d0(e: &mut Engine, this: Ptr, material: u32) -> u32 {
    let slot = this
        .addr()
        .wrapping_add(material.wrapping_mul(4))
        .wrapping_add(SLOTS);
    let set = e.global::<u32>(OVERRIDE_SET);
    if set != 0 {
        let data = e.mem.u32(slot);
        typed_call!(
            crate::forms::FAMILY,
            0x0058_f6f0,
            crate::forms::actor_forms::bgsimpactdataset_query_map_lookup(
                e,
                crate::word_as(set),
                crate::word_as(material),
                crate::word_as(data)
            )
        )
        .into_ret()
        .u32()
    } else {
        e.mem.u32(slot)
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0058_e9d0, fn_0058e9d0(Ptr, u32) -> u32)]
}
