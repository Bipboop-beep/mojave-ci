use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine, Ptr};

use super::{
    base_form, copy_words, extra_list, form_type, get_3d, is_actor, model_loader, node_of,
    parent_cell, with_frame, CONVERT_ROTATION, CONVERT_VECTOR, GET_PRIMITIVE,
    GLOBAL_LOADING_OBJECT, GLOBAL_TES, HAVOK_ALLOCATE, MATRIX_CONSTRUCTOR, NI_OPERATOR_DELETE,
    NI_OPERATOR_NEW, NODE_ADD_EXTRA_DATA, NODE_UPDATE, OBJECT_PROCESS_LISTS,
    UPDATE_DATA_CONSTRUCTOR,
};

// Typed from 0056ea40
pub fn fn_0056ea40(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e8d0,
        crate::cell_refs::operations::tesobjectrefr_initialize(e, crate::word_as(this))
    );
    this
}

// Typed from 0056ea60
pub fn bhk_sphere_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_0660,
        crate::havok::lifecycle::bhk_sphere_shape_destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        e.call(NI_OPERATOR_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 0056ea90
pub fn fn_0056ea90(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d730,
        crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(this))
    );
}

// Typed from 0056eab0
pub fn fn_0056eab0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let primitive = e.call(GET_PRIMITIVE, &args![extra]).u32();
    let cell = parent_cell(e, me);
    let world = if cell != 0 {
        let cell = parent_cell(e, me);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    if world == 0 || primitive == 0 {
        return;
    }
    with_frame(e, |e, f| {
        let mut shape = 0u32;
        // 0056ded0: constructor of the unused local at ebp-0x70
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_ded0,
            crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(f.at(-0x70)))
        ));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x80)));
        // 00567490(this, 1.0f) and node->00440490(1.0f)
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7490,
            crate::cell_refs::refr_models::fn_00567490(
                e,
                crate::word_as(me),
                crate::word_as(1.0f32)
            )
        );
        let node = node_of(e, me);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(node), 1.0f32)
        );
        e.call(
            UPDATE_DATA_CONSTRUCTOR,
            &args![f.at(-0x8c), 0.0f32, 0u32, 0u32],
        );
        let node = node_of(e, me);
        e.call(NODE_UPDATE, &args![node, f.at(-0x8c)]);
        e.call(MATRIX_CONSTRUCTOR, &args![f.at(-0xc0)]);
        let orientation = typed_call!(
            super::FAMILY,
            0x0056_fa00,
            tes_object_refr_get_orientation(e, Ptr::new(me), Ptr::new(f.at(-0xe4)))
        )
        .addr();
        copy_words(e, f.at(-0xc0), orientation, 9);
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        copy_words(e, f.at(-0x9c), position, 3);
        e.mem.set_f32(f.at(-0x90), 1.0);
        match typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, primitive)) {
            1 => {
                // ExtraPrimitive bounds (00413fc0 copies the three floats at +0x18)
                let half = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3fc0,
                    crate::extra_data::records::primitive_radii(
                        e,
                        crate::word_as(primitive),
                        crate::word_as(f.at(-0x10c))
                    )
                );
                e.call(CONVERT_VECTOR, &args![f.at(-0x80), half]);
                let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
                shape = if object != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_e610,
                        crate::cell_refs::components::bhk_box_shape_bhk_box_shape(
                            e,
                            crate::word_as(object),
                            crate::word_as(f.at(-0x80))
                        )
                    )
                    .addr()
                } else {
                    0
                };
            }
            2 => {
                let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
                shape = if object != 0 {
                    let half = typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3fc0,
                        crate::extra_data::records::primitive_radii(
                            e,
                            crate::word_as(primitive),
                            crate::word_as(f.at(-0x128))
                        )
                    );
                    let x = e.mem.f32(half);
                    // 004a3e90 scales a length into Havok units (cdecl, float in ST0)
                    let radius = typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_3e90,
                        crate::dispatch::math::havok_scale(e, crate::word_as(x))
                    );
                    typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(object), crate::word_as(radius), 0u8); words object, radius, 0u32).addr()
                } else {
                    0
                };
            }
            3 => {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3fc0,
                    crate::extra_data::records::primitive_radii(
                        e,
                        crate::word_as(primitive),
                        crate::word_as(f.at(-0xf4))
                    )
                );
                let fourth: f32 = e.global(0x0101_3ea4);
                e.mem.set_f32(f.at(-0xf0), fourth);
                e.call(CONVERT_VECTOR, &args![f.at(-0x80), f.at(-0xf4)]);
                let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
                shape = if object != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_e610,
                        crate::cell_refs::components::bhk_box_shape_bhk_box_shape(
                            e,
                            crate::word_as(object),
                            crate::word_as(f.at(-0x80))
                        )
                    )
                    .addr()
                } else {
                    0
                };
            }
            _ => {}
        }
        // the bhkRigidBodyCinfo
        let cinfo = f.at(-0x210);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_f510,
            crate::havok::components::bhk_rigid_body_cinfo_construct(e, crate::word_as(cinfo))
        );
        typed_call!(
            super::FAMILY,
            0x0056_f110,
            fn_0056f110(e, Ptr::new(cinfo), shape)
        );
        let extra = extra_list(e, me);
        let collision_data = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_11a0,
            crate::extra_data::rooms::collision_data(e, crate::word_as(extra))
        );
        let layer = if collision_data != 0 {
            typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, collision_data)
            )
        } else {
            3
        };
        typed_call!(
            super::FAMILY,
            0x0056_f0f0,
            fn_0056f0f0(e, Ptr::new(cinfo), 0x3_0000 | layer)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d360,
            crate::cell_refs::havok_members::cinfo_set_byte_d4(e, crate::word_as(cinfo), 5u32)
        );
        // BSXFlags extra on the node
        let object = e.call(NI_OPERATOR_NEW, &args![0x10u32]).u32();
        let flags = if object != 0 {
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00c4_2f70,
                crate::nimain::flags::construct(e, engine_core::Ptr::new(object))
            )
            .addr()
        } else {
            0
        };
        typed_call!(crate::forms::FAMILY, 0x0051_9230, crate::forms::operations::clear_2(e, crate::word_as(flags), 2u32, 1u8); words flags, 2u32, 1u32);
        let node = node_of(e, me);
        e.call(NODE_ADD_EXTRA_DATA, &args![node, flags]);
        // the body
        let object = e.call(NI_OPERATOR_NEW, &args![0x1cu32]).u32();
        let body = if object != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d380,
                crate::cell_refs::havok_members::rigid_body_new(
                    e,
                    crate::word_as(object),
                    crate::word_as(cinfo)
                )
            )
            .addr()
        } else {
            0
        };
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x250)));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_40d0,
            crate::havok::collision_listener::construct_record(e, crate::word_as(f.at(-0x260)))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x270)));
        let node = node_of(e, me);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d230,
            crate::cell_refs::placeable_water::local_rotation_quaternion(
                e,
                crate::word_as(node),
                crate::word_as(f.at(-0x270))
            )
        );
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        e.call(CONVERT_VECTOR, &args![f.at(-0x250), position]);
        e.call(CONVERT_ROTATION, &args![f.at(-0x260), f.at(-0x270)]);
        e.vcall(body, 0xdc, &args![f.at(-0x250)]);
        e.vcall(body, 0xe0, &args![f.at(-0x260)]);
        let node = node_of(e, me);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5c10,
            crate::havok::world_object::set_av_object(
                e,
                crate::word_as(body),
                crate::word_as(node),
                0u32
            )
        );
        e.vcall(body, 0x9c, &args![world]);
        // the collision object tying the body to the node
        let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
        let collision_object = if object != 0 {
            let node = node_of(e, me);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d580,
                crate::cell_refs::havok_members::collision_object_new(
                    e,
                    crate::word_as(object),
                    crate::word_as(node)
                )
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_b980,
            crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(
                e,
                crate::word_as(collision_object),
                crate::word_as(body)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d730,
            crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(cinfo))
        );
    });
}

// Typed from 0056f0f0
pub fn fn_0056f0f0(e: &mut Engine, this: Ptr, filter_info: u32) {
    e.mem.set_u32(this.addr(), filter_info);
    e.mem.set_u32(this.addr() + 0x20, filter_info);
}

// Typed from 0056f110
pub fn fn_0056f110(e: &mut Engine, this: Ptr, shape: u32) {
    let havok_shape = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(shape))
    );
    e.mem.set_u32(this.addr() + 4, havok_shape);
    let copy = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr() + 0x24, copy);
}

// Typed from 0056f140
pub fn fn_0056f140(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let primitive = e.call(GET_PRIMITIVE, &args![extra]).u32();
    let cell = parent_cell(e, me);
    let world = if cell != 0 {
        let cell = parent_cell(e, me);
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    if world == 0 {
        return;
    }
    with_frame(e, |e, f| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_ded0,
            crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(f.at(-0x70)))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x80)));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7490,
            crate::cell_refs::refr_models::fn_00567490(
                e,
                crate::word_as(me),
                crate::word_as(1.0f32)
            )
        );
        let node = node_of(e, me);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(node), 1.0f32)
        );
        e.call(
            UPDATE_DATA_CONSTRUCTOR,
            &args![f.at(-0x8c), 0.0f32, 0u32, 0u32],
        );
        let node = node_of(e, me);
        e.call(NODE_UPDATE, &args![node, f.at(-0x8c)]);
        e.call(MATRIX_CONSTRUCTOR, &args![f.at(-0xc0)]);
        let orientation = typed_call!(
            super::FAMILY,
            0x0056_fa00,
            tes_object_refr_get_orientation(e, Ptr::new(me), Ptr::new(f.at(-0xe4)))
        )
        .addr();
        copy_words(e, f.at(-0xc0), orientation, 9);
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        copy_words(e, f.at(-0x9c), position, 3);
        e.mem.set_f32(f.at(-0x90), 1.0);
        // the dead store of 0x15 at ebp-0xe8 is not kept
        let half = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3fc0,
            crate::extra_data::records::primitive_radii(
                e,
                crate::word_as(primitive),
                crate::word_as(f.at(-0xf4))
            )
        );
        e.call(CONVERT_VECTOR, &args![f.at(-0x80), half]);
        // the box
        let object = e.call(HAVOK_ALLOCATE, &args![0x30u32]).u32();
        let box_shape = if object != 0 {
            let radius: f32 = e.global(0x011b_153c);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_ddb0,
                crate::havok::inertia_vectors::hkp_box_shape_construct(
                    e,
                    crate::word_as(object),
                    crate::word_as(f.at(-0x80)),
                    radius
                )
            )
            .addr()
        } else {
            0
        };
        // its 0x10-byte companion
        let object = e.call(HAVOK_ALLOCATE, &args![0x10u32]).u32();
        let companion = if object != 0 {
            typed_call!(super::FAMILY, 0x0056_f690, fn_0056f690(e, Ptr::new(object))).addr()
        } else {
            0
        };
        // the wrapping shape
        let object = e.call(HAVOK_ALLOCATE, &args![0x1cu32]).u32();
        let wrapped = if object != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_d990,
                crate::havok::bv_shape::construct(
                    e,
                    crate::word_as(object),
                    crate::word_as(box_shape),
                    crate::word_as(companion)
                )
            )
            .addr()
        } else {
            0
        };
        let cinfo = f.at(-0x200);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_f510,
            crate::havok::components::bhk_rigid_body_cinfo_construct(e, crate::word_as(cinfo))
        );
        e.mem.set_u32(cinfo + 4, wrapped);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d360,
            crate::cell_refs::havok_members::cinfo_set_byte_d4(e, crate::word_as(cinfo), 5u32)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x210)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x220)));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_40d0,
            crate::havok::collision_listener::construct_record(e, crate::word_as(f.at(-0x230)))
        );
        let node = node_of(e, me);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d230,
            crate::cell_refs::placeable_water::local_rotation_quaternion(
                e,
                crate::word_as(node),
                crate::word_as(f.at(-0x220))
            )
        );
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        e.call(CONVERT_VECTOR, &args![f.at(-0x210), position]);
        e.call(CONVERT_ROTATION, &args![f.at(-0x230), f.at(-0x220)]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d300,
            crate::cell_refs::havok_members::cinfo_set_position(
                e,
                crate::word_as(cinfo),
                crate::word_as(f.at(-0x210))
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d320,
            crate::cell_refs::havok_members::cinfo_set_rotation(
                e,
                crate::word_as(cinfo),
                crate::word_as(f.at(-0x230))
            )
        );
        // the collision filter info 0x50000 | 0x15
        e.mem.set_u32(cinfo, 0x5_0000 | 0x15);
        // the body
        let object = e.call(NI_OPERATOR_NEW, &args![0x1cu32]).u32();
        let body = if object != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d380,
                crate::cell_refs::havok_members::rigid_body_new(
                    e,
                    crate::word_as(object),
                    crate::word_as(cinfo)
                )
            )
            .addr()
        } else {
            0
        };
        // the collision object
        let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
        let collision_object = if object != 0 {
            let node = node_of(e, me);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d580,
                crate::cell_refs::havok_members::collision_object_new(
                    e,
                    crate::word_as(object),
                    crate::word_as(node)
                )
            )
            .addr()
        } else {
            0
        };
        // BSXFlags on the node
        let object = e.call(NI_OPERATOR_NEW, &args![0x10u32]).u32();
        let flags = if object != 0 {
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00c4_2f70,
                crate::nimain::flags::construct(e, engine_core::Ptr::new(object))
            )
            .addr()
        } else {
            0
        };
        typed_call!(crate::forms::FAMILY, 0x0051_9230, crate::forms::operations::clear_2(e, crate::word_as(flags), 2u32, 1u8); words flags, 2u32, 1u32);
        let node = node_of(e, me);
        e.call(NODE_ADD_EXTRA_DATA, &args![node, flags]);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_b980,
            crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(
                e,
                crate::word_as(collision_object),
                crate::word_as(body)
            )
        );
        let node = node_of(e, me);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5c10,
            crate::havok::world_object::set_av_object(
                e,
                crate::word_as(body),
                crate::word_as(node),
                0u32
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d2c0,
            crate::cell_refs::havok_members::world_add(
                e,
                crate::word_as(world),
                crate::word_as(body)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d730,
            crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(cinfo))
        );
    });
}

// Typed from 0056f690
pub fn fn_0056f690(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d610,
        crate::cell_refs::operations::tesobjectrefr_construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), 0x0103_0dc0);
    this
}

// Typed from 0056f6b0
pub fn fn_0056f6b0(e: &mut Engine, this: Ptr) -> bool {
    if base_form(e, this.addr()) == 0 {
        return false;
    }
    let base = base_form(e, this.addr());
    e.vcall(base, 0xa0, &args![]).bool()
}

// Typed from 0056f700
pub fn fn_0056f700(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut saving_other = false;
    if (typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4ed0,
        crate::cell_refs::methods::modelloader_query_reference_process_slot(e, crate::word_as(me))
    ) != 0)
        && base_form(e, me) != 0
    {
        let base = base_form(e, me);
        if form_type(e, base) != 0x1e {
            saving_other = true;
        }
    }
    let node = get_3d(e, me);
    if (node == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x0056_51e0,
            crate::forms::fallout_shared::form_flag_80000(e, crate::word_as(me))
        ))
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5750,
            crate::cell_refs::reference_queries::model_loader_has_queued_reference(
                e,
                crate::word_as(model_loader(e)),
                crate::word_as(me)
            )
        ) == 0
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, me))
        && !saving_other
    {
        if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, me)) {
            if is_actor(e, me) {
                let actor = me;
                if actor != 0 {
                    e.vcall(actor, 0x240, &args![]);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0096_f400,
                        crate::ai::process_lists::remove_actor_from_temp_change_list(
                            e,
                            crate::word_as(OBJECT_PROCESS_LISTS),
                            crate::word_as(actor)
                        )
                    );
                }
            }
            let cell = parent_cell(e, me);
            let tes = e.global::<u32>(GLOBAL_TES);
            let priority = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8be0,
                crate::cell_refs::tes_p2::tes_get_cell_priority(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_4850,
                crate::cell_refs::queue::queue_reference(
                    e,
                    crate::word_as(model_loader(e)),
                    crate::word_as(me),
                    crate::word_as(priority),
                    1u8
                )
            );
        } else {
            let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
            if !typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loading))
            ) {
                let extra = extra_list(e, me);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x005a_c190,
                    crate::cell_refs::init_action_list(
                        e,
                        crate::word_as(me),
                        crate::word_as(extra)
                    )
                );
                let extra = extra_list(e, me);
                e.call(0x005a_c750, &args![me, extra, 0x1000u32]);
            }
        }
    }
    if get_3d(e, me) != 0 {
        // the NiUpdateData local at ebp-0x18 (time 0.0)
        e.with_stack(0xc, |e, point| {
            e.call(UPDATE_DATA_CONSTRUCTOR, &args![point, 0.0f32, 0u32, 0u32]);
            let node = get_3d(e, me);
            e.call(NODE_UPDATE, &args![node, point]);
            let actor = is_actor(e, me);
            if actor {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_6ae0,
                    crate::ai::actor_limbs::create_dismembered_limbs(e, crate::word_as(me))
                );
                let extra = extra_list(e, me);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_2bc0,
                    crate::extra_data::followers::restore_saved_havok_data(
                        e,
                        crate::word_as(extra),
                        crate::word_as(me)
                    )
                );
            }
            e.vcall(me, 0x1c4, &args![]);
            if actor {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1a70,
                    crate::ai::actor_p3::actor_apply_critical_stage(e, crate::word_as(me))
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_65f0,
                    crate::ai::actor_limbs::update_dismembered_limb_vel(e, crate::word_as(me))
                );
            } else {
                let extra = extra_list(e, me);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_2bc0,
                    crate::extra_data::followers::restore_saved_havok_data(
                        e,
                        crate::word_as(extra),
                        crate::word_as(me)
                    )
                );
            }
        });
    } else {
        let extra = extra_list(e, me);
        if e.call(GET_PRIMITIVE, &args![extra]).u32() != 0 {
            e.vcall(me, 0x1c4, &args![]);
        }
    }
}

// Typed from 0056fa00
pub fn tes_object_refr_get_orientation(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    e.with_stack(0x24, |e, matrix| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        const PITCH: u32 = 0x24;
        const ROLL: u32 = 0x28;
        const HEADING: u32 = 0x2c;
        let actor = is_actor(e, me);
        let angle = |offset| f32::from_bits(x87_quiet_bits(e.mem.u32(me + offset)));
        let angle_z = angle(HEADING);
        if actor {
            e.call(
                super::MATRIX_FROM_EULER,
                &args![matrix, 0.0f32, 0.0f32, angle_z],
            );
        } else {
            let angle_y = angle(ROLL);
            let angle_x = angle(PITCH);
            e.call(
                super::MATRIX_FROM_EULER,
                &args![matrix, angle_x, angle_y, angle_z],
            );
        }
        copy_words(e, out.addr(), matrix.addr(), 9);
    });
    out
}

// Typed from 0056fa90
#[allow(clippy::too_many_arguments)]
pub fn tes_object_refr_set_orientation(
    e: &mut Engine,
    this: Ptr,
    m0: u32,
    m1: u32,
    m2: u32,
    m3: u32,
    m4: u32,
    m5: u32,
    m6: u32,
    m7: u32,
    m8: u32,
) {
    let me = this.addr();
    e.with_stack(0x24, |e, matrix| {
        for (i, word) in [m0, m1, m2, m3, m4, m5, m6, m7, m8].into_iter().enumerate() {
            #[allow(clippy::cast_possible_truncation)] // Index times 4 bytes, fits in u32.
            let offset = 4 * i as u32;
            e.mem.set_u32(matrix.addr() + offset, word);
        }
        e.call(
            super::MATRIX_TO_EULER,
            &args![matrix, me + 0x24, me + 0x28, me + 0x2c],
        );
    });
}

// Typed from 0056fac0
pub fn tes_object_refr_multiple_matrix_by_race(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    matrix: Ptr,
) -> Ptr {
    // OBJ_REFR::pObjectReference (Xbox PDB) +0x20
    let base = e.mem.u32(this.addr() + 0x20);
    form_type(e, base);
    copy_words(e, out.addr(), matrix.addr(), 9);
    out
}

// Typed from 0056fb10
pub fn fn_0056fb10(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let node = get_3d(e, this.addr());
    Ptr::new(super::bound_corner(
        e,
        out.addr(),
        node,
        0x0050_ea10,
        super::SCRATCH_BOUND_MIN,
    ))
}

// Typed from 0056fba0
pub fn fn_0056fba0(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let node = get_3d(e, this.addr());
    Ptr::new(super::bound_corner(
        e,
        out.addr(),
        node,
        0x0050_ea50,
        super::SCRATCH_BOUND_MAX,
    ))
}

// Typed from 0056fc30
pub fn tes_object_refr_get_bound_max(e: &mut Engine, out: Ptr, node: u32) -> Ptr {
    Ptr::new(super::bound_corner(
        e,
        out.addr(),
        node,
        0x0050_ea50,
        super::SCRATCH_BOUND_MAX,
    ))
}
