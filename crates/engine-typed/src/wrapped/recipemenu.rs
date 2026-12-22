use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The category filter's index into the category array (-1: all categories).
const FILTER_INDEX: u32 = 0x0119_fbf4;

// Typed from 00728d60
/// Whether the recipe menu's filter hides this recipe.
pub fn fn_00728d60(e: &mut Engine, recipe: u32) -> bool {
    if e.global::<u32>(FILTER_INDEX) == 0xffff_ffff {
        return false;
    }
    let word = typed_call!(
        crate::ai::FAMILY,
        0x0062_86d0,
        crate::ai::methods::low_process_get_number_of_items_activated(e, crate::word_as(recipe))
    )
    .into_ret()
    .u32();
    let index = e.global::<u32>(FILTER_INDEX);
    let array = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6f10,
        crate::interface::fields::recipemenu_return_constant_1(e)
    );
    let entry = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
    )
    .into_ret()
    .u32();
    word != e.mem.u32(entry)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0072_8d60, fn_00728d60(u32) -> bool)]
}
