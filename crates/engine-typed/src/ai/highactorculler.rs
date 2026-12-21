use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The callees of `HighActorCuller::Operate`, all `thiscall` unless noted:
/// the object's node (`0043fcd0`), the actor test (`00552470`, `bool` in
/// `AL`), `NiAVObject::GetWorldBound` (`0043d450`, answers the 4-word
/// bound), the bound's centre (`006815c0`, answers `this`) and radius
/// (`0084d030`, the `float` at +0xC in ST0), the pointer getter
/// (`00559450`), the sphere's radius setter (`00819a50`, one `float`), the
/// game's interior cell (`005f36f0` on the global at `011dea10`) and its
/// list (`009d9f20`), the worldspace (`004fd3e0`) and its list
/// (`006698d0`), the list's first node (`00413f40`), the iterator step
/// (`0057cbe0`, `thiscall (list, &node)`, answers the address of the
/// node's item and moves to the next node), the item's word at +0x40
/// (`008d6f30`), the culling member's camera (`0084e3a0`) and its position
/// (`0045bb80`, answers 3 words), the occlusion test
/// (`BSMultiBoundNode::VisibleAgainstActiveOccluders`, `00c47150`, five
/// words: the position by value, the culling member, the item; `bool` in
/// `AL`) and the cull (`008d6f10`, with 1).
const OBJECT_NODE: u32 = 0x0043_fcd0;
const IS_SKIPPED: u32 = 0x0055_2470;
const BOUND_RADIUS: u32 = 0x0084_d030;
const SET_SPHERE_RADIUS: u32 = 0x0081_9a50;
const GAME: u32 = 0x011d_ea10;
const INTERIOR_CELL: u32 = 0x005f_36f0;
const CELL_LIST: u32 = 0x009d_9f20;
const WORLDSPACE: u32 = 0x004f_d3e0;
const WORLDSPACE_LIST: u32 = 0x0066_98d0;
const LIST_FIRST: u32 = 0x0041_3f40;
const ITERATOR_STEP: u32 = 0x0057_cbe0;
const ITEM_KIND: u32 = 0x008d_6f30;
const CAMERA_POSITION: u32 = 0x0045_bb80;
const VISIBLE_AGAINST_OCCLUDERS: u32 = 0x00c4_7150;
const CULL: u32 = 0x008d_6f10;

// Typed from 008d6d40
/// `HighActorCuller::Operate` (Xbox PDB; `thiscall (object)`, `RET 4`):
/// with the object's node, the culling member at +8 is told of it (its
/// vtable +0x44); the node's vtable +0x10 answers the actor, which must
/// pass `00552470` as false. The sphere at +0xA0 is moved to the actor's
/// world bound (centre through its vtable +0xB8, radius through
/// `00819a50`). The list of the interior cell, or else of the worldspace,
/// is walked: every item whose word at +0x40 is 1 and against which the
/// node at +0x98 is not visible from the culling member's camera position
/// gets the actor culled (`008d6f10` with 1).
pub fn high_actor_culler_operate(e: &mut Engine, this: Ptr, object: Ptr) {
    let culler = this.addr();
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(object))
    )
    .addr();
    if node == 0 {
        return;
    }
    e.vcall(culler + 8, 0x44, &args![node]);
    let actor = e.vcall(node, 0x10, &args![]).u32();
    if actor == 0
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2470,
            crate::cell_refs::cell_state::has_cell_world_flag(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
    {
        return;
    }
    e.with_stack(0x10, |e, bound| {
        let bound = bound.addr();
        let world = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, actor));
        for i in 0..4 {
            let value = e.mem.u32(world + 4 * i);
            e.mem.set_u32(bound + 4 * i, value);
        }
        let sphere = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, culler + 0xa0));
        let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
        e.vcall(sphere, 0xb8, &args![center]);
        let radius = x87_store32(
            typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(bound))
            )
            .into_ret()
            .f64(),
        );
        let sphere = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, culler + 0xa0));
        typed_call!(
            crate::magic::FAMILY,
            0x0081_9a50,
            crate::magic::magic_fog_projectile::fn_00819a50(
                e,
                crate::word_as(sphere),
                crate::word_as(radius)
            )
        );
    });
    let game = e.global::<u32>(GAME);
    let list = if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(game))
    )
    .into_ret()
    .u32()
        != 0
    {
        let game = e.global::<u32>(GAME);
        let cell = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(game))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f20,
            crate::dispatch::methods::address_of_offset(e, crate::word_as(cell))
        )
        .into_ret()
        .u32()
    } else {
        let game = e.global::<u32>(GAME);
        if typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(game))
        )
        .into_ret()
        .u32()
            != 0
        {
            let game = e.global::<u32>(GAME);
            let worldspace = typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(game))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_98d0,
                crate::scene::tree_geometry::shader_declaration(e, crate::word_as(worldspace))
            )
            .into_ret()
            .u32()
        } else {
            0
        }
    };
    if list == 0 {
        return;
    }
    let first = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    e.with_stack(4, |e, cursor| {
        let cursor = cursor.addr();
        let start = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first));
        e.mem.set_u32(cursor, start);
        while e.mem.u32(cursor) != 0 {
            let slot = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(first), crate::word_as(cursor))
            )
            .into_ret()
            .u32();
            let item = e.mem.u32(slot);
            if item == 0
                || typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(item))
                )
                .into_ret()
                .u32()
                    != 1
            {
                continue;
            }
            let camera = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, culler + 8));
            let position = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(camera))
            )
            .into_ret()
            .u32();
            let point = [
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            ];
            let bound_node =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, culler + 0x98));
            let visible = typed_call!(
                crate::multibound::FAMILY,
                0x00c4_7150,
                crate::multibound::node::visible_against_active_occluders(
                    e,
                    crate::word_as(bound_node),
                    crate::word_as(point[0]),
                    crate::word_as(point[1]),
                    crate::word_as(point[2]),
                    crate::word_as(culler + 8),
                    crate::word_as(item)
                )
            )
            .into_ret()
            .bool();
            if !visible {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_6f10,
                    crate::ai::methods::invoke_mask(e, crate::word_as(actor), crate::word_as(1u32))
                );
            }
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x008d_6d40, high_actor_culler_operate(Ptr, Ptr))]
}
