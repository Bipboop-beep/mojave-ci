use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// `IsActor` (virtual at +0x100).
const SLOT_IS_ACTOR: u32 = 0x100;
/// The player character (global `011dea3c`).
const GLOBAL_PLAYER: u32 = 0x011d_ea3c;

fn base_form_of(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, refr))
}

fn base_form_type(e: &mut Engine, refr: u32) -> u32 {
    let base = base_form_of(e, refr);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )
    .into_ret()
    .u32()
}

fn is_actor_ref(e: &mut Engine, refr: u32) -> bool {
    e.vcall(refr, SLOT_IS_ACTOR, &args![]).bool()
}

// Typed from 00579280
/// `TESObjectREFR::GetTargetType` (Xbox PDB): the crosshair target category
/// of the reference by its base form's type (0 for none). The numbers are
/// the ones the code returns; their meaning is not named here.
///
/// Actors (`0x16`, `0x2a`) and creatures (`0x2b`) answer by state:
/// 2 when the virtual at `+0x22c` says so, `0xb`/`0xa`/`1`/`7` otherwise.
pub fn tes_object_refr_get_target_type(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    if !is_actor_ref(e, me)
        && typed_call!(
            crate::forms::FAMILY,
            0x0047_7ba0,
            crate::forms::fields::test_bit_23_at_8(e, crate::word_as(me))
        )
        .into_ret()
        .bool()
    {
        return 0;
    }
    let player = e.global::<u32>(GLOBAL_PLAYER);
    let base_type = base_form_type(e, me);
    // OBJ_REFR::pObjectReference (this + 0x20)
    let object = e.mem.u32(me + 0x20);
    match base_type {
        0x15 => {
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9620,
                crate::cell_refs::methods::tesobjectrefr_query_cast(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
                != 0
            {
                4
            } else {
                0
            }
        }
        0x16 | 0x2a => {
            let actor = if is_actor_ref(e, me) { me } else { 0 };
            if actor == player {
                return 0;
            }
            if e.vcall(me, 0x22c, &args![0u32]).bool()
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x004f_8960,
                    crate::dispatch::refs::word_108(e, crate::word_as(actor))
                )
                .into_ret()
                .u32()
                    != 6
            {
                return 2;
            }
            if actor != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_9670,
                    crate::cell_refs::methods::tesobjectrefr_get_offset_3(
                        e,
                        crate::word_as(Ptr::<()>::new(actor))
                    )
                )
                .into_ret()
                .bool()
                && typed_call!(
                    crate::draw::FAMILY,
                    0x0047_c850,
                    crate::draw::shapes::answers_false(e, crate::word_as(player))
                )
                .into_ret()
                .bool()
            {
                return 0xb;
            }
            if actor != 0
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0087_f3d0,
                    crate::ai::actor_core_values::get_essential(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
            {
                return 0xa;
            }
            if typed_call!(
                crate::game_update::FAMILY,
                0x0049_97b0,
                crate::game_update::readers::is_walking(e, crate::word_as(player))
            )
            .into_ret()
            .bool()
                && base_form_type(e, me) != 0x16
            {
                return 1;
            }
            7
        }
        0x18 | 0x1a | 0x1d | 0x1f | 0x28 | 0x29 | 0x2e | 0x2f | 0x31 | 0x32 | 0x34 | 0x3e
        | 0x67 | 0x6c | 0x73 | 0x74 | 0x26 => 1,
        0x19 => 6,
        0x1b => 2,
        0x1c => {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(me))
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(name))
            )
            .into_ret()
            .u32()
                != 0
            {
                8
            } else {
                0
            }
        }
        0x1e => {
            if typed_call!(
                crate::forms::FAMILY,
                0x0046_f070,
                crate::forms::fields::tesdatahandler_test_bit_1_at_a8(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
            {
                1
            } else {
                4
            }
        }
        0x17 => 4,
        0x23 => 0xe,
        0x27 => {
            if typed_call!(
                crate::forms::FAMILY,
                0x0050_93f0,
                crate::forms::records::tes_furniture_can_sit_on(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
            {
                3
            } else if typed_call!(
                crate::forms::FAMILY,
                0x0050_9420,
                crate::forms::records::tes_furniture_can_sleep_on(e, crate::word_as(object))
            )
            .into_ret()
            .bool()
            {
                5
            } else {
                0
            }
        }
        0x2b => {
            let actor = if is_actor_ref(e, me) { me } else { 0 };
            if actor == 0 {
                return 0;
            }
            if e.vcall(me, 0x22c, &args![0u32]).bool()
                && (!typed_call!(
                    crate::ai::FAMILY,
                    0x0056_6950,
                    crate::ai::movement::force_next_update(e, crate::word_as(actor))
                )
                .into_ret()
                .bool()
                    || typed_call!(
                        crate::dispatch::FAMILY,
                        0x004f_8960,
                        crate::dispatch::refs::word_108(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .u32()
                        != 6)
            {
                return 2;
            }
            let process = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            if !e.vcall(process + 0x30, 0x18, &args![]).bool() {
                return 0;
            }
            if typed_call!(
                crate::ai::FAMILY,
                0x0087_f3d0,
                crate::ai::actor_core_values::get_essential(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
            {
                return 0xa;
            }
            if typed_call!(
                crate::game_update::FAMILY,
                0x0049_97b0,
                crate::game_update::readers::is_walking(e, crate::word_as(player))
            )
            .into_ret()
            .bool()
            {
                1
            } else {
                7
            }
        }
        _ => 0,
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0057_9280, tes_object_refr_get_target_type(Ptr) -> u32)]
}
