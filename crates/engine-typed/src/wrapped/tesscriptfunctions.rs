use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// Pointer to the singleton `005b6cd0` calls `004539a0` on.
pub(crate) const TES_SINGLETON: u32 = 0x011d_ea10;

// Typed from 005b6cd0
/// Frees the released objects, at a memory level set for the call.
pub fn fn_005b6cd0(e: &mut Engine) -> bool {
    e.with_stack(12, |e, scope| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8160,
            crate::main_unit::misc_018::fn_00878160(
                e,
                crate::word_as(scope),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
        let singleton = e.global::<u32>(TES_SINGLETON);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_39a0,
            crate::game_update::tes_helpers::reset(
                e,
                crate::word_as(singleton),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let level = e.mem.u8(scope.addr() + 5);
        typed_call!(
            crate::save::FAMILY,
            0x0087_8250,
            crate::save::memory::memory_level_manager_free_released_objects(
                e,
                crate::word_as(level)
            )
        );
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8200,
            crate::main_unit::misc_018::fn_00878200(e, crate::word_as(scope))
        );
    });
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005b_6cd0, fn_005b6cd0() -> bool)]
}
