//! Door transitions and destination selection.
use super::{
    actor_base_data::node_next,
    door_records::destinations,
    factions::occupied,
    models,
    object::copy_three_words,
    unplaced_members::{self, item},
    FAMILY,
};
use crate::{ai, ai_queries, cell_refs, dispatch, game_update, save};
use engine_core::prelude::*;
use engine_core::typed::leaf;
const PLAYER: u32 = 0x011d_ea3c;
pub(crate) fn parent(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, reference)
    )
}
pub(super) fn interior(e: &mut Engine, cell: u32) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0042_5fd0,
        game_update::frame::cell_is_interior(e, cell)
    )
}
pub(super) fn teleport_link(e: &mut Engine, reference: Ptr) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0056_8e50,
        cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(e, reference)
    )
}
// Typed from 00518b70
pub fn request_door_travel(e: &mut Engine, door: Ptr, reference: Ptr) {
    if reference.is_null()
        || typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) != door.addr()
    {
        return;
    }
    let data = teleport_link(e, reference);
    if data == 0 {
        return;
    }
    let cell = typed_call!(
        cell_refs::FAMILY,
        0x0043_a2b0,
        cell_refs::methods::door_teleport_data_get_teleport_cell(e, Ptr::new(data))
    );
    let world = typed_call!(
        cell_refs::FAMILY,
        0x0043_a320,
        cell_refs::reference_updates::door_teleport_data_get_teleport_world_space(
            e,
            Ptr::new(data)
        )
    );
    let block = models::allocate(e, 0x34);
    let request = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0045_6540,
            unplaced_members::construct_record(e, block)
        )
    };
    let position = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(data))
    );
    copy_three_words(e, position, request.wrapping_add(8));
    let rotation = typed_call!(
        dispatch::FAMILY,
        0x0046_0140,
        dispatch::refs::at_10(e, Ptr::new(data))
    );
    copy_three_words(e, rotation.addr(), request.wrapping_add(0x14));
    e.mem.set_u8(request.wrapping_add(0x20), 0);
    e.mem.set_u32(request.wrapping_add(0x24), 0x0051_8cf0);
    e.mem.set_u32(request.wrapping_add(0x28), reference.addr());
    if cell != 0 && interior(e, cell) {
        e.mem.set_u32(request.wrapping_add(4), cell);
    } else {
        e.mem.set_u32(request, world);
    }
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        ai::FAMILY,
        0x0093_be30,
        ai::operations::player_character_request_position_player(
            e,
            Ptr::new(player),
            Ptr::new(request)
        )
    );
    let player = e.global::<u32>(PLAYER);
    let current = parent(e, player);
    let inside = current != 0 && interior(e, current);
    e.set_global(0x011c_9354, u8::from(inside));
}
fn destination_world(e: &mut Engine, reference: u32) -> u32 {
    let world = typed_call!(
        cell_refs::FAMILY,
        0x0057_5d70,
        cell_refs::reference_streams::tes_object_refr_get_world_space(e, Ptr::new(reference))
    );
    if world != 0 || parent(e, reference) == 0 {
        return world;
    }
    let cell = parent(e, reference);
    if interior(e, cell) {
        parent(e, reference)
    } else {
        0
    }
}
fn unvisited(e: &mut Engine, map: Ptr, count: u32) -> u32 {
    let marked = map.addr() + 0x14;
    loop {
        let index = typed_call!(FAMILY, 0x0048_7f50, super::leveled_list::random_number(e)) % count;
        e.mem.set_u8(marked, 0);
        if !typed_call!(
            cell_refs::FAMILY,
            0x0057_c850,
            cell_refs::reference_updates::tesobjectrefr_get_slot_2(e, map, index, marked)
        ) || e.mem.u8(marked) == 0
        {
            return index;
        }
    }
}
fn destination_at(e: &mut Engine, door: Ptr, index: u32) -> (u32, u32) {
    let mut node = destinations(e, door);
    let mut position = 0;
    while occupied(e, node) {
        if position == index {
            return (item(e, node), position);
        }
        position += 1;
        node = node_next(e, node);
    }
    (0, position)
}
// Typed from 005195e0
pub fn choose_destination(e: &mut Engine, door: Ptr, reference: u32, _unused: u32) -> u32 {
    if reference == 0 {
        return 0;
    }
    let world = destination_world(e, reference);
    if world == 0 {
        return 0;
    }
    e.with_stack(0x18, |e, map| {
        let alternative = map.byte_add(0x10);
        typed_call!(
            FAMILY,
            0x0051_9b20,
            super::lifecycle::construct_10(e, map, 0x25u32)
        );
        let list = destinations(e, door);
        let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        ))
        .u32();
        let player = e.global::<u32>(PLAYER);
        let preferred = typed_call!(
            ai::FAMILY,
            0x0096_2810,
            ai::playercharacter_p3::fn_00962810(e, Ptr::new(player), door)
        );
        let mut last = None;
        let mut found = 0;
        for _ in 0..count {
            let index = unvisited(e, map, count);
            last = Some(index);
            let (candidate, position) = destination_at(e, door, index);
            found = typed_call!(
                cell_refs::FAMILY,
                0x0054_afb0,
                cell_refs::scene_effects::pick_cell_reference(
                    e,
                    Ptr::new(candidate),
                    Ptr::new(world),
                    alternative
                )
            )
            .addr();
            // The preferred door is retained as an alternative but is not returned directly.
            if found != 0 && index == u32::from(preferred) {
                e.mem.set_u32(alternative.addr(), found);
                found = 0;
            }
            typed_call!(
                save::FAMILY,
                0x0084_d310,
                save::global_data::fn_0084d310(e, map, position, 1u8)
            );
            if found != 0 {
                break;
            }
        }
        if let Some(index) = last {
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                ai::FAMILY,
                0x0096_2850,
                ai::playercharacter_p3::fn_00962850(
                    e,
                    Ptr::new(player),
                    door,
                    index.to_le_bytes()[0]
                )
            );
        }
        typed_call!(
            FAMILY,
            0x0051_9bf0,
            super::operations::tesobjectdoor_destruct(e, map)
        );
        found
    })
}

use crate::{crt, draw_f, extra_data, pathing, refr_3d, scene, scripts};
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
fn player_extra(e: &mut Engine) -> u32 {
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, player)
    )
}
fn actor_list(e: &mut Engine) -> u32 {
    let block = models::allocate(e, 8);
    if block == 0 {
        0
    } else {
        typed_call!(
            ai::FAMILY,
            0x0096_a2d0,
            ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(block))
        )
        .addr()
    }
}
fn visit_actors(e: &mut Engine, mut node: u32, mut on_actor: impl FnMut(&mut Engine, u32)) {
    while node != 0 && item(e, node) != 0 {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        on_actor(e, at);
        node = node_next(e, node);
    }
}
fn stop_follower(e: &mut Engine, actor: u32) {
    typed_call!(
        ai::FAMILY,
        0x008b_3ad0,
        ai::actor_pathing::force_stop_moving(e, Ptr::new(actor))
    );
    let hour=typed_call!(save::FAMILY,0x0086_7da0,save::calendar::calendar_get_hour(e,Ptr::new(0x011d_e7b8));registers 0x011d_e7b8u32).f64();
    let delay = x87_store32(x87_sub(hour, e.global::<f64>(0x0101_2070)));
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    typed_call!(
        dispatch::FAMILY,
        0x0069_3d50,
        dispatch::refs::set_hour(e, Ptr::new(process), f32::from_bits(x87_quiet_bits(delay)))
    );
}
// Typed from 00519290
pub fn update_door_followers(e: &mut Engine) {
    let extra = player_extra(e);
    let followers = typed_call!(
        dispatch::FAMILY,
        0x0042_2700,
        dispatch::extra::followers(e, Ptr::new(extra))
    );
    if followers.is_null() {
        return;
    }
    let leaving = actor_list(e);
    let snapshot = actor_list(e);
    let original = e.mem.u32(followers.addr() + 12);
    visit_actors(e, original, |e, at| {
        typed_call!(
            ai::FAMILY,
            0x0090_5820,
            ai::actor_state::highprocess_update_operator_new(e, Ptr::new(snapshot), Ptr::new(at))
        );
    });
    visit_actors(e, snapshot, |e, at| {
        let actor = e.mem.u32(at);
        if actor == 0 {
            return;
        }
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            ai::FAMILY,
            0x008b_c860,
            ai::actor_p6b::could_be_following(e, Ptr::new(actor), player)
        ) {
            stop_follower(e, actor);
        } else {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), actor);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(leaving),
                        crate::word_as(slot)
                    )
                );
            });
        }
    });
    visit_actors(e, leaving, |e, at| {
        let actor = e.mem.u32(at);
        let extra = player_extra(e);
        typed_call!(
            extra_data::FAMILY,
            0x0042_2690,
            extra_data::followers::remove_follower(e, extra, actor)
        );
    });
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(leaving))
    );
    if leaving != 0 {
        typed_call!(
            scene::FAMILY,
            0x0047_02f0,
            scene::containers::list_delete(e, Ptr::new(leaving), 1u32)
        );
    }
    let head = e.mem.u32(followers.addr() + 12);
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
        let extra = player_extra(e);
        typed_call!(
            extra_data::FAMILY,
            0x0042_2720,
            extra_data::followers::remove_follower_extra(e, extra)
        );
    }
}
fn door_base(e: &mut Engine, reference: u32) -> u32 {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, base, 0u32, 0x0118_3108u32, 0x0118_6530u32, 0u32)
    )
}
fn add_link(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0056_8e70,
        cell_refs::reference_streams::tes_object_refr_add_teleport(e, Ptr::new(reference))
    )
}
fn set_position(e: &mut Engine, data: u32, position: u32) {
    typed_call!(
        pathing::FAMILY,
        0x006f_4ed0,
        pathing::virtual_node::copy_point_to_location(e, Ptr::new(data), position)
    );
}
fn set_rotation(e: &mut Engine, data: u32, rotation: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_a280,
        cell_refs::reference_updates::teleportdata_initialize_offset(
            e,
            Ptr::new(data),
            Ptr::new(rotation)
        )
    );
}
fn angles(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, reference)
    )
}
struct Placement {
    distance: f32,
    load_distance: f32,
    angle: u32,
}
fn place_link(e: &mut Engine, data: u32, target: u32, door: u32, placement: &Placement) {
    typed_call!(
        save::FAMILY,
        0x0053_7e90,
        save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            Ptr::new(data),
            target
        )
    );
    let marker = typed_call!(
        cell_refs::FAMILY,
        0x0056_9b20,
        cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_b(e, Ptr::new(target))
    );
    if marker != 0 {
        let pos = e.vcall(marker, 0x1f4, &[]).u32();
        set_position(e, data, pos);
        let rotation = angles(e, marker);
        set_rotation(e, data, rotation);
        return;
    }
    e.with_stack(0x24, |e, delta| {
        let sum = delta.addr() + 12;
        let rotation = delta.addr() + 24;
        typed_call!(
            refr_3d::FAMILY,
            0x0057_2500,
            refr_3d::queries::tes_object_refr_get_delta_for_angle(
                e,
                Ptr::new(target),
                delta,
                f32::from_bits(placement.angle)
            )
        );
        let scale = if typed_call!(
            FAMILY,
            0x0051_7fa0,
            super::operations::tesobjectdoor_get_bool(e, Ptr::new(door))
        ) {
            placement.load_distance
        } else {
            placement.distance
        };
        typed_call!(
            pathing::FAMILY,
            0x0043_9180,
            pathing::point::scale_by(e, delta.cast(), scale)
        );
        let position = e.vcall(target, 0x1f4, &[]).u32();
        let moved = typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, Ptr::new(position), Ptr::new(sum), delta.cast())
        );
        set_position(e, data, moved.addr());
        let facing = angles(e, target);
        let z = x87_store32(x87_add(
            x87_load32(e.mem.u32(facing + 8)),
            x87_m32(placement.angle),
        ));
        let set = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, rotation, 0u32, 0u32, z)
        );
        set_rotation(e, data, set);
    });
}
fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.u32(at)
}
// Typed from 00519810
pub fn link_doors(e: &mut Engine, first: u32, second: u32) {
    if first == 0 || second == 0 || first == second {
        return;
    }
    let a = door_base(e, first);
    let b = door_base(e, second);
    if a == 0
        || b == 0
        || teleport_link(e, Ptr::new(first)) != 0
        || teleport_link(e, Ptr::new(second)) != 0
    {
        return;
    }
    let left = add_link(e, first);
    let right = add_link(e, second);
    if left == 0 || right == 0 {
        return;
    }
    let distance = x87_quiet_bits(setting_bits(e, 0x011c_9398));
    let load = x87_load32(setting_bits(e, 0x011c_93c4));
    let widened = x87_quiet_bits(x87_store32(x87_add(load, e.global::<f64>(0x0101_7a40))));
    let pair = typed_call!(draw_f::FAMILY, 0x0040_4010, draw_f::helpers::float_max(e, crate::word_as(distance), crate::word_as(widened)); registers distance, widened).f64();
    let placement = Placement {
        distance: f32::from_bits(distance),
        load_distance: f32::from_bits(x87_store32(pair)),
        angle: x87_quiet_bits(e.global(0x0102_b3c8)),
    };
    place_link(e, left, second, b, &placement);
    place_link(e, right, first, a, &placement);
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_8b70, request_door_travel(Ptr, Ptr)),
        entry!(0x0051_9290, update_door_followers()),
        entry!(0x0051_95e0,choose_destination(Ptr,u32,u32)->u32),
        entry!(0x0051_9810, link_doors(u32, u32)),
    ]
}
