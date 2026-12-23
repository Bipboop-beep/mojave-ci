use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `TESModel`.
pub(crate) const COMPONENT_MODEL: u32 = 0xdc;

// Typed from 00601c30
/// The model of an NPC's sex.
pub fn fn_00601c30(e: &mut Engine, this: Ptr) -> Ptr {
    let npc = this.addr().wrapping_sub(COMPONENT_MODEL);
    let sex = typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(npc))
    )
    .into_ret()
    .i32();
    let string = if sex == 1 {
        0x011d_2718u32
    } else {
        0x011d_3e44
    };
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(string))
    )
    .into_ret()
    .ptr()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0060_1c30, fn_00601c30(Ptr) -> Ptr)]
}
