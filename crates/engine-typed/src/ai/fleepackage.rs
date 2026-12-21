use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The teleport-door search's globals: the fleeing actor (`011f2f1c`) and
/// the door found (`011f2f10`).
const DOOR_SEARCH_ACTOR: u32 = 0x011f_2f1c;
const DOOR_FOUND: u32 = 0x011f_2f10;
const DISTANCE_TO: u32 = 0x0057_23b0;

// Typed from 009f1600
/// The teleport-door search's callback (cdecl(`reference`, `actor`), a
/// byte; no Xbox PDB name): false for no reference, one that fails
/// `00440d80`, `004077c0` or passes `00440da0`, no actor, a reference
/// whose base (`007af430`) is the form at `011ca258`, or one without a
/// linked door (`00568e50`). A door within the radius (the `float` at
/// `0101e704` for an interior searcher `011f2f1c` (`GetInterior`), else
/// `01022454`) of the searcher, or closer to the actor than the searcher
/// is, qualifies unless it is locked (`GetLock`, `005021a0`) for a
/// non-owner (`IsAnOwner(actor, 1)`) without its key (`Actor::HasObjects`);
/// then it is found (`011f2f10`) when a path leads from the actor to its
/// teleport position (`006dcd70`, `006dce10`, `006d62c0`; the pathing
/// locations destroyed by `004ff7e0`).
pub fn fn_009f1600(e: &mut Engine, reference: u32, actor: u32) -> bool {
    if reference == 0
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference))
        || typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(reference))
        )
        .into_ret()
        .bool()
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
    {
        return false;
    }
    if actor == 0 {
        return false;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
        == e.global::<u32>(0x011c_a258)
    {
        return false;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32()
        == 0
    {
        return false;
    }
    let searcher = e.global::<u32>(DOOR_SEARCH_ACTOR);
    let radius = if searcher != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d10,
            crate::cell_refs::reference_streams::tes_object_refr_get_interior(
                e,
                crate::word_as(searcher)
            )
        )
        .into_ret()
        .bool()
    {
        x87_quiet_bits(e.global::<u32>(0x0101_e704))
    } else {
        x87_quiet_bits(e.global::<u32>(0x0102_2454))
    };
    let radius = x87_quiet_bits(radius);
    let to_actor = x87_store32(
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(reference),
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64(),
    );
    let searcher = e.global::<u32>(DOOR_SEARCH_ACTOR);
    let to_searcher = x87_store32(
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(reference),
                crate::word_as(searcher),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64(),
    );
    // Two `FCOMPP`/`TEST AH,5` tests: the radius below the searcher's
    // distance (`JNP`), else the actor's distance below it (`JP` out).
    let near = x87_load32(radius) < x87_load32(to_searcher)
        || x87_load32(to_actor) < x87_load32(to_searcher);
    if !near {
        return false;
    }
    e.with_stack(0x80, |e, frame| {
        let ebp = frame.addr() + 0x80;
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        if lock != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0050_21a0,
                crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
            )
            .into_ret()
            .bool()
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_85e0,
                crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                    e,
                    crate::word_as(reference),
                    crate::word_as(actor),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool()
        {
            let key = e.mem.u32(lock.wrapping_add(4));
            let count = ebp - 0x20;
            e.mem.set_u32(count, 0);
            if key == 0
                || !typed_call!(
                    crate::ai::FAMILY,
                    0x0089_1db0,
                    crate::ai::actor_p3::actor_has_objects(
                        e,
                        crate::word_as(actor),
                        crate::word_as(key),
                        crate::word_as(0u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(count)
                    )
                )
                .into_ret()
                .bool()
            {
                return false;
            }
        }
        let from = ebp - 0x48;
        let to = ebp - 0x74;
        e.call(0x006d_cd70, &args![from, actor]);
        let position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8fa0,
            crate::cell_refs::operations::tes_object_refr_get_linked_door_teleport_position(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        e.call(0x006d_ce10, &args![to, position, reference]);
        let found = typed_call!(
            crate::pathing::FAMILY,
            0x006d_62c0,
            crate::pathing::pathfind_request_fields::compute_path(
                e,
                crate::word_as(from),
                crate::word_as(to),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool();
        if found {
            e.set_global(DOOR_FOUND, reference);
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(to))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(from))
        );
        found
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009f_1600, fn_009f1600(u32, u32) -> bool)]
}
