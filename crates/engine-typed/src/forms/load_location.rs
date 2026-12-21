//! Restore the saved transform of a loaded reference and its physics objects.
use super::ammunition::cast_form;
use crate::{
    ai, animation, cell_refs, crt, dispatch, extra_data, game_update, havok, refr_3d, save, scene,
    scripts,
};
use engine_core::prelude::*;

pub(super) fn loading(e: &mut Engine, buffer: Ptr, on: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_34f0,
        dispatch::refs::nothing_2(e, buffer.addr(), on)
    );
}

fn actor_location(e: &mut Engine, buffer: Ptr, actor: Ptr, teleport: bool) -> bool {
    let cell = e.vcall(actor.addr(), 0x298, &args![]).u32();
    let world = e.vcall(actor.addr(), 0x294, &args![]).u32();
    if cell == 0 && world == 0 {
        return false;
    }
    super::save_maps::temporary(e, 24, |e, out| {
        let position = e.vcall(actor.addr(), 0x170, &args![out]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(actor),
                crate::word_as(position)
            )
        );
        let rotation = e.vcall(actor.addr(), 0x16c, &args![out.byte_add(12)]).u32();
        let yaw = e.mem.f32(rotation.wrapping_add(8));
        typed_call!(
            cell_refs::FAMILY,
            0x0057_57d0,
            cell_refs::components::z_angle(e, actor, yaw)
        );
    });
    if teleport {
        loading(e, buffer, 1);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_3800,
        crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
            e,
            crate::word_as(actor),
            crate::word_as(cell),
            crate::word_as(world)
        )
    );
    if teleport {
        loading(e, buffer, 0);
    }
    true
}

pub(super) fn extra_list(e: &mut Engine, reference: Ptr) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, reference.addr())
    )
}

fn starting_location(e: &mut Engine, reference: Ptr) -> bool {
    if extra_list(e, reference) == 0 {
        return false;
    }
    let list = extra_list(e, reference);
    let data = typed_call!(
        dispatch::FAMILY,
        0x0041_0220,
        dispatch::extra::get_extra_data(e, Ptr::new(list), 0xfu8)
    );
    let has_transform = !data.is_null();
    if has_transform {
        // This path uses the output slots directly, ignoring the getter return values.
        super::save_maps::temporary(e, 24, |e, out| {
            e.vcall(reference.addr(), 0x170, &args![out]);
            e.vcall(reference.addr(), 0x16c, &args![out.byte_add(12)]);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5830,
                crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                    e,
                    crate::word_as(reference),
                    crate::word_as(out)
                )
            );
            let [x, y, z] = [12, 16, 20].map(|offset| e.mem.u32(out.addr() + offset));
            typed_call!(
                cell_refs::FAMILY,
                0x0057_5700,
                cell_refs::components::tesobjectrefr_angle(e, reference, x, y, z)
            );
        });
    }
    let list = extra_list(e, reference);
    let space = typed_call!(
        extra_data::FAMILY,
        0x0041_b320,
        extra_data::setters::starting_world_or_cell(e, list)
    );
    if space != 0 {
        let cell = cast_form(e, space, 0x0118_3fb4);
        let world = cast_form(e, space, 0x0118_3fd0);
        if cell != 0 || world != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3800,
                crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                    e,
                    crate::word_as(reference),
                    crate::word_as(cell),
                    crate::word_as(world)
                )
            );
            return true;
        }
    }
    has_transform
}

fn move_controller(e: &mut Engine, reference: Ptr, position: Ptr) {
    let mobile = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(
            e,
            reference.addr(),
            0u32,
            0x0118_41ccu32,
            0x0118_4920u32,
            0u32
        )
    );
    if mobile == 0 {
        return;
    }
    let controller = typed_call!(
        ai::FAMILY,
        0x0093_06d0,
        ai::mobile_object::char_controller(e, Ptr::new(mobile))
    );
    if controller != 0
        && !typed_call!(
            scripts::FAMILY,
            0x005c_0860,
            scripts::operations::tesscriptfunctions_test_limit(e, Ptr::new(controller))
        )
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(position)
            )
        );
    }
}
fn sync_node(e: &mut Engine, reference: Ptr, node: Ptr) {
    let source = e.vcall(reference.addr(), 0x1f4, &args![]).u32();
    super::save_maps::temporary(e, 12, |e, position| {
        let xyz = e.mem.bytes(source, 12);
        e.mem.write(position.addr(), &xyz);
        move_controller(e, reference, position);
        typed_call!(
            animation::FAMILY,
            0x0044_0460,
            animation::bone::set_translate(e, node, position)
        );
        super::save_maps::temporary(e, 36, |e, matrix| {
            let orientation = typed_call!(
                refr_3d::FAMILY,
                0x0056_fa00,
                refr_3d::collision::tes_object_refr_get_orientation(e, reference, matrix)
            );
            typed_call!(
                cell_refs::FAMILY,
                0x0043_fa80,
                cell_refs::reference_lifecycle::modelloader_initialize_count(e, node, orientation)
            );
            typed_call!(
                havok::FAMILY,
                0x00c6_bd00,
                havok::shape_resources::bhk_ni_collision_object_reset_sim(e, node, 1u8)
            );
            super::save_maps::temporary(e, 12, |e, update| {
                typed_call!(
                    game_update::FAMILY,
                    0x0043_d410,
                    game_update::frame::update_data_new(e, update.addr(), 0.0f32, 0u8, 0u8)
                );
                typed_call!(
                    scene::FAMILY,
                    0x00a5_9c60,
                    scene::walk::update(e, node, update.addr())
                );
            });
        });
    });
}

// Typed from 00857d10
pub fn restore_location(e: &mut Engine, buffer: Ptr, reference: Ptr, teleport: bool) -> bool {
    let version = typed_call!(
        save::FAMILY,
        0x008a_81c0,
        save::load_form_buffer::get_version(e, buffer)
    );
    typed_call!(
        dispatch::FAMILY,
        0x008a_8150,
        dispatch::lifecycle::set_field_1c(e, buffer, 0u8)
    );
    let actor = e.vcall(reference.addr(), 0x100, &args![]).bool() && !reference.is_null();
    let moved = if actor && e.vcall(reference.addr(), 0x290, &args![]).bool() {
        actor_location(e, buffer, reference, teleport)
    } else {
        starting_location(e, reference)
    };
    if moved {
        let node = typed_call!(
            dispatch::FAMILY,
            0x0043_fcd0,
            dispatch::scene::reference_3d(e, reference)
        );
        if !node.is_null() {
            sync_node(e, reference, node);
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x008a_8150,
        dispatch::lifecycle::set_field_1c(e, buffer, version)
    );
    moved
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0085_7d10,restore_location(Ptr,Ptr,bool)->bool)]
}
