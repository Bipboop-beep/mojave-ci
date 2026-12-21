use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
const SET_MOVEMENT_PROCEDURE: u32 = 0x0098_01b0;
const PROCEDURE_009D5AD0: u32 = 0x009d_5ad0;
const PROCEDURE_009D69F0: u32 = 0x009d_69f0;

/// A procedure: `size` bytes from `operator new`, then `construct` with the
/// block and `words` (null when the allocation fails, and the constructor
/// does not run).
fn new_procedure(e: &mut Engine, size: u32, construct: u32, words: &[u32]) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    let mut call = vec![block];
    call.extend_from_slice(words);
    e.call(construct, &call).u32()
}

/// The controller's +0x9C object.
fn controller_state(e: &mut Engine, controller: u32) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller))
    )
    .addr()
}

// Typed from 0097bed0
/// `CombatActionMove::StartMovementProcedure` (Xbox PDB;
/// `cdecl(controller, word)`): with flag 1 of the controller object's move
/// target set ([`fn_0097be60`]), the movement procedure `009d5ad0` (0x18
/// bytes, `word`); otherwise `009d69f0` (0x7C bytes) with the target, its
/// `004a7bd0` value (as a `float`) and `word`. Null when the allocation
/// fails.
pub fn combat_action_move_start_movement_procedure(e: &mut Engine, controller: u32, word: u32) {
    let state = controller_state(e, controller);
    let target = typed_call!(
        crate::interface::FAMILY,
        0x0077_8970,
        crate::interface::fields::hudmainmenu_read_u32_at_18c(e, crate::word_as(state))
    )
    .into_ret()
    .u32();
    let procedure = if typed_call!(
        crate::ai::FAMILY,
        0x0097_be60,
        crate::ai::methods::combatactions_get_offset(
            e,
            crate::word_as(Ptr::<()>::new(target)),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .bool()
    {
        new_procedure(e, 0x18, PROCEDURE_009D5AD0, &[word])
    } else {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x7cu32))
        )
        .into_ret()
        .u32();
        if block != 0 {
            let value = x87_store32(
                typed_call!(
                    crate::ai::FAMILY,
                    0x004a_7bd0,
                    crate::ai::records::virtual_actor_path_handler_get_distance_traveled(
                        e,
                        crate::word_as(target)
                    )
                )
                .into_ret()
                .f64(),
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009d_69f0,
                crate::ai::run_009d69f0::fn_009d69f0(
                    e,
                    crate::word_as(block),
                    crate::word_as(target),
                    crate::word_as(value),
                    crate::word_as(word)
                )
            )
            .addr()
        } else {
            0
        }
    };
    e.call(SET_MOVEMENT_PROCEDURE, &args![controller, procedure]);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0097_bed0,
        combat_action_move_start_movement_procedure(u32, u32)
    )]
}
