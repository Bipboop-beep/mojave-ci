use crate::native::Real;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_object_at_index(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const FIELD_9C: u32 = 0x9c;
    let element = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this.byte_add(FIELD_9C), index)
    ));
    super::components::component_ni_pointer_get(e, element)
}

fn component_new_list(e: &mut Engine) -> u32 {
    const LIST_SIZE: u32 = 8;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(LIST_SIZE))
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    }
}

fn component_at(frame: Ptr, k: u32) -> u32 {
    const FIELD_A0: u32 = 0xa0;
    (frame.addr() + FIELD_A0) - k
}

fn component_requester_npc(e: &mut Engine, requester: Ptr) -> Ptr {
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_TES_NPC: u32 = 0x0118_3a1c;
    let form = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, requester)
    ));
    super::components::component_cast_from(e, form, TYPE_TES_BOUND_OBJECT, TYPE_TES_NPC)
}

fn component_ni_pointer_new(e: &mut Engine, handle: Ptr, value: Ptr) {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(handle), crate::word_as(value))
    );
}

fn component_ni_pointer_release(e: &mut Engine, handle: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(handle))
    );
}

fn component_entity_first_velocity(e: &mut Engine, this: Ptr) -> Ptr {
    let part = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_c650,
        crate::cell_refs::tes_p2::fn_0045c650(e, crate::word_as(part))
    ))
    .ptr::<()>()
}

fn component_body_first_velocity(e: &mut Engine, this: Ptr) -> Ptr {
    let entity = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if entity == 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0045_8b20,
            crate::scene::frame::zero_vector(e)
        ))
        .ptr::<()>()
    } else {
        component_entity_first_velocity(e, Ptr::<()>::new(entity))
    }
}

fn component_entity_second_velocity(e: &mut Engine, this: Ptr) -> Ptr {
    let part = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(part))
    ))
    .ptr::<()>()
}

fn component_body_second_velocity(e: &mut Engine, this: Ptr) -> Ptr {
    let entity = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if entity == 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0045_8b20,
            crate::scene::frame::zero_vector(e)
        ))
        .ptr::<()>()
    } else {
        component_entity_second_velocity(e, Ptr::<()>::new(entity))
    }
}

fn component_extra_data_of(e: &mut Engine, this: u32, kind: u32) -> u32 {
    let list = super::load_3d::extra_list(e, this);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(kind)); words list, kind).addr()
}

fn component_cast_extra(e: &mut Engine, object: u32, to: u32) -> u32 {
    const TYPE_BS_EXTRA_DATA: u32 = 0x0118_3b2c;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_BS_EXTRA_DATA),
            crate::word_as(to),
            0u32
        )
    )
}

fn component_construct_hash_table(e: &mut Engine, this: Ptr, vtable: u32, size: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    let me = this.addr();
    e.mem.set_u32(me, vtable);
    e.mem.set_u32(me + FIELD_4, size);
    e.mem.set_u32(me + FIELD_C, 0);
    let bytes = e.mem.u32(me + FIELD_4) << SHIFT;
    let buckets = e
        .call(0x00aa_1070, &engine_core::args![bytes])
        .ptr::<()>()
        .addr();
    e.mem.set_u32(me + FIELD_8, buckets);
    let bytes = e.mem.u32(me + FIELD_4) << SHIFT;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
}

// Typed from 00440fd0
pub fn queued_tree_use_distant_3d(e: &mut Engine, this: Ptr) {
    const P_REF: u32 = 0x28;
    const ARGUMENT: u32 = 0x4000;
    const ARGUMENT_2: u32 = 0x11;
    const SHADER_PROPERTY_SLOT: u32 = 3;
    const SHADER_PROPERTY_TYPE: u32 = 0xb;
    const ARGUMENT_2_2: u32 = 0xd;
    const ARGUMENT_2_3: u32 = 0x16;
    const SLOT: u32 = 0x34;
    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_cba0,
        crate::forms::distant_trees::build_distant_tree(e, Ptr::new(form), 0u8)
    );
    if node == 0 {
        return;
    }
    let child = component_object_at_index(e, Ptr::<()>::new(node), 0);
    let data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(child))
    )
    .addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7050,
        crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), ARGUMENT)
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_10d0, crate::cell_refs::queue::set_byte_38(e, crate::word_as(data), crate::word_as(ARGUMENT_2)); words data, ARGUMENT_2);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_10f0, crate::cell_refs::queue::set_byte_39(e, crate::word_as(data), 1u8); words data, 1u32);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(child), crate::word_as(0u32), crate::word_as(0u32)); words child, 0u32, 0u32);
    let mut property = 0u32;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(child),
            crate::word_as(SHADER_PROPERTY_SLOT)
        )
    ) != 0
    {
        let candidate = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(child),
                crate::word_as(SHADER_PROPERTY_SLOT)
            )
        );
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(candidate))
        ) == SHADER_PROPERTY_TYPE
        {
            property = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(child),
                    crate::word_as(SHADER_PROPERTY_SLOT)
                )
            );
        }
    }
    if property != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(Ptr::<()>::new(property)), crate::word_as(ARGUMENT_2_2), crate::word_as(1u8)); inline);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1130, crate::cell_refs::model_requests::bs_shader_property_set_flag(e, crate::word_as(Ptr::<()>::new(property)), crate::word_as(ARGUMENT_2_3), crate::word_as(1u8)); inline);
    }
    e.vcall(this.addr(), SLOT, &args![node]);
}

// Typed from 00447850
pub fn model_loader_copy_filename_list(
    e: &mut Engine,
    _this: Ptr,
    source: u32,
    destination: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 4;
    let destination = if destination == 0 {
        component_new_list(e)
    } else {
        destination
    };
    let mut node = source;
    while node != 0 {
        let item = super::components::component_node_item(e, node);
        let size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(item))
        )
        .wrapping_add(1);
        let copy = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        e.with_stack(FRAME_BYTES, |e, holder| {
            e.mem.set_u32(holder.addr(), copy);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(copy),
                    crate::word_as(size),
                    crate::word_as(item)
                )
            );
            crate::forms::unplaced_a_005::prepend(e, destination, holder);
        });
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    destination
}

// Typed from 004a4d40
pub fn bgsprimitive_query_get_size_413_fc0(e: &mut Engine, primitive: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0xa0;
    const FLOAT_TWO: u32 = 0x0101_62c0;
    const LIMIT: u32 = 3;
    const ARGUMENT: u32 = 0x70;
    const ARGUMENT_2: u32 = 0x30;
    const ARGUMENT_3: u32 = 0x24;
    const ARGUMENT_4: u32 = 0x7c;
    const FIELD_8: u32 = 8;
    const ARGUMENT_5: u32 = 0x88;
    const ARGUMENT_6: u32 = 0x38;
    const ARGUMENT_7: u32 = 0x14;
    const ARGUMENT_8: u32 = 0x94;
    const ARGUMENT_9: u32 = 0x54;
    const ARGUMENT_10: u32 = 0x48;
    const LIMIT_2: u32 = 2;
    const ARGUMENT_11: u32 = 0x64;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let mut made = 0u32;
        let two = {
            let bits = e.mem.u32(FLOAT_TWO);
            engine_core::x87::x87_quiet_bits(bits)
        };
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, primitive)
        )) == LIMIT
        {
            let size = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3fc0, crate::extra_data::records::primitive_radii(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT))));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_bb20, crate::dispatch::math::times(e, crate::word_as(size), crate::word_as(component_at(frame, ARGUMENT_2)), crate::word_as(two)));
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f90, crate::extra_data::records::primitive_color(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT_3))));
            let size = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3fc0, crate::extra_data::records::primitive_radii(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT_4))));
            let z = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                e.mem.u32(size + FIELD_8),
            )));
            let z2 = crate::native::to_float(
                (crate::native::Main24::narrow(z) + crate::native::Main24::narrow(z)).wide(),
            )
            .to_bits();
            let size = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3fc0, crate::extra_data::records::primitive_radii(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT_5))));
            let x = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                e.mem.u32(size),
            )));
            let x2 = crate::native::to_float(
                (crate::native::Main24::narrow(x) + crate::native::Main24::narrow(x)).wide(),
            )
            .to_bits();
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_2dc0, crate::dispatch::math::point2_new(e, crate::word_as(component_at(frame, ARGUMENT_6)), crate::word_as(engine_core::x87::x87_quiet_bits(x2)), crate::word_as(engine_core::x87::x87_quiet_bits(z2))));
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f90, crate::extra_data::records::primitive_color(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT_7))));
            made = e.inline_helper().call(
                    0x004a_4f80,
                    &args![
                        Ptr::<()>::new(component_at(frame, ARGUMENT_6)),
                        component_at(frame, ARGUMENT_7)
                    ],
                )
                .u32();
        }
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, primitive)
        )) == 1
        {
            let size = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3fc0, crate::extra_data::records::primitive_radii(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT_8))));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_bb20, crate::dispatch::math::times(e, crate::word_as(size), crate::word_as(component_at(frame, ARGUMENT_9)), crate::word_as(two)));
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f90, crate::extra_data::records::primitive_color(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT_10))));
            made = e.inline_helper().call(
                    0x004a_5040,
                    &args![
                        Ptr::<()>::new(component_at(frame, ARGUMENT_9)),
                        component_at(frame, ARGUMENT_10)
                    ],
                )
                .u32();
        }
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, primitive)
        )) == LIMIT_2
        {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f90, crate::extra_data::records::primitive_color(e, crate::word_as(primitive), crate::word_as(component_at(frame, ARGUMENT_11))));
            let radius = engine_core::typed_call!(crate::ai::FAMILY, 0x004a_7bd0, crate::ai::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(primitive)); registers primitive).f64();
            made = e.inline_helper().call(
                    0x004a_5100,
                    &args![
                        f32::from_bits(crate::native::to_float(radius).to_bits()),
                        component_at(frame, ARGUMENT_11)
                    ],
                )
                .u32();
        }
        made
    })
}

// Typed from 004abfe0
pub fn bipedanim_invoke_body_mod_texture_name(
    e: &mut Engine,
    this: Ptr,
    mask: u32,
    first: u32,
    second: u32,
) {
    const M_P_REQUESTER: u32 = 0x2b0;
    const MASK: u32 = 2;
    const ARGUMENT_3: u32 = 2;
    const MASK_2: u32 = 4;
    const ARGUMENT_3_2: u32 = 4;
    const MASK_3: u32 = 8;
    const ARGUMENT_3_3: u32 = 3;
    const ARGUMENT: u32 = 0x104;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    if mask == 0 {
        return;
    }
    let requester = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_REQUESTER).addr()));
    let npc = component_requester_npc(e, requester);
    if npc.is_null() {
        return;
    }
    if (mask & MASK) != 0 {
        e.inline_helper()
            .call(0x004a_c130, &args![this, npc, ARGUMENT_3, first, second]);
    }
    if (mask & MASK_2) != 0 {
        e.inline_helper()
            .call(0x004a_c130, &args![this, npc, ARGUMENT_3_2, first, second]);
    }
    if (mask & MASK_3) != 0 {
        e.inline_helper()
            .call(0x004a_c130, &args![this, npc, ARGUMENT_3_3, first, second]);
    }
    let name = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
    let file = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
    let race = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_47e0,
        crate::forms::impact_records::tes_race_get_body_mod_texture_name(
            e,
            crate::word_as(race),
            crate::word_as(npc),
            crate::word_as(name)
        )
    );
    let race = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_48f0,
        crate::forms::component_queries::tes_race_get_body_mod_texture_file_name(
            e,
            crate::word_as(race),
            crate::word_as(npc),
            crate::word_as(name),
            crate::word_as(file)
        )
    ) {
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_36c0,
            crate::cell_refs::model_requests::model_loader_queue_texture(
                e,
                crate::word_as(loader),
                crate::word_as(file),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
    e.mem.free(file.addr());
    e.mem.free(name.addr());
}

// Typed from 004ae790
pub fn biped_anim_load_face_gen_model(e: &mut Engine, this: Ptr, slot: u32) -> Ptr {
    const PART_LOCK: u32 = 0x011c_5cf0;
    const P_PART: u32 = 4;
    const STRING_SIZE: u32 = 8;
    const PATH_CAPACITY: u32 = 0x104;
    const MESHES_PREFIX: u32 = 0x0101_6fac;
    const GET_MODEL_PATH: u32 = 0x14;
    let leave_part = |e: &mut Engine| {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(PART_LOCK))
        );
    };
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(PART_LOCK), 0u32)
    );
    let part = Ptr::<()>::new(
        e.mem.u32(
            super::components::component_object(this, slot)
                .byte_add(P_PART)
                .addr(),
        ),
    );
    let leave_early = !part.is_null()
        && e.ext_get::<engine_core::extend::PartLockBeforeFaceGen>()
            .is_some();
    let mut result = Ptr::<()>::NULL;
    if !part.is_null() {
        let text = Ptr::<()>::new(e.mem.alloc(STRING_SIZE));
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        let buffer = Ptr::<()>::new(e.mem.alloc(PATH_CAPACITY));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                crate::word_as(PATH_CAPACITY),
                crate::word_as(MESHES_PREFIX)
            )
        );
        let path = e.vcall(part.addr(), GET_MODEL_PATH, &args![]).u32();
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(buffer),
                crate::word_as(PATH_CAPACITY),
                crate::word_as(path)
            )
        );
        // The path now belongs to this call. Holding the part lock into FaceGen would
        // close the cycle with the head loader and the background clone thread.
        if leave_early {
            leave_part(e);
        }
        let file = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_3520,
            crate::facegen::model_files::egm_file(
                e,
                crate::word_as(text),
                crate::word_as(buffer),
                crate::word_as(u32::MAX)
            )
        );
        result = e
            .call(
                0x0065_1b50,
                &args![file, 0u32, 0u32, 0u32, 1u32, u32::MAX, 0u32],
            )
            .ptr::<()>();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
        e.mem.free(buffer.addr());
        e.mem.free(text.addr());
    }
    if !leave_early {
        leave_part(e);
    }
    result
}

// Typed from 004ae910
pub fn biped_anim_clone_helmet(
    e: &mut Engine,
    this: Ptr,
    face_model: Ptr,
    file: Ptr,
    slot: u32,
) -> Ptr {
    const P_PART_CLONE: u32 = 8;
    const ARGUMENT: u32 = 0x1c;
    const ARGUMENT_2: u32 = 4;
    const TES_GLOBAL: u32 = 0x011d_ea10;
    const SKINNED_CLASS: u32 = 0x011f_9140;
    const ARGUMENT_3: u32 = 7;
    const ZERO_TRANSLATION: u32 = 0x011f_426c;
    const IDENTITY_ROTATION: u32 = 0x011a_9448;
    const P_PART: u32 = 4;
    const SLOT: u32 = 0x1c;
    const SLOT_2: u32 = 0xac;
    let current = super::components::component_object(this, slot);
    if !((Ptr::<()>::new(e.mem.u32(current.byte_add(P_PART_CLONE).addr()))).is_null()) {
        return Ptr::<()>::NULL;
    }
    if face_model.is_null() || file.is_null() {
        return Ptr::<()>::NULL;
    }
    let cloning = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d050,
        crate::cell_refs::operations::bipedanim_query_argument(e, crate::word_as(cloning), 1.0f32)
    );
    let handle = Ptr::<()>::new(e.mem.alloc(ARGUMENT_2));
    component_ni_pointer_new(e, handle, Ptr::<()>::NULL);
    let copy = if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5bf0,
        crate::forms::impact_records::has_morpher_controller(e, crate::word_as(file))
    ))
    .bool()
    {
        let tes = e.mem.u32(TES_GLOBAL);
        let deep = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7ba0,
            crate::cell_refs::tes_p2::tes_create_deep_copy_same_textures(
                e,
                crate::word_as(tes),
                crate::word_as(file),
                crate::word_as(cloning)
            )
        ))
        .ptr::<()>();
        super::components::component_ni_pointer_assign(e, handle, deep);
        super::components::component_ni_pointer_get_2(e, handle)
    } else {
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(file), crate::word_as(cloning)); registers file, cloning).ptr::<()>()
    };
    let mut result = Ptr::<()>::NULL;
    if !copy.is_null() {
        if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(SKINNED_CLASS),
                crate::word_as(copy)
            )
        ) {
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00b4_dec0,
                crate::culling::fade::set_lod_type(e, crate::word_as(copy), ARGUMENT_3)
            );
        }
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(copy),
                crate::word_as(ZERO_TRANSLATION)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(copy),
                crate::word_as(IDENTITY_ROTATION)
            )
        );
        let part = Ptr::<()>::new(e.mem.u32(current.byte_add(P_PART).addr()));
        if !part.is_null() {
            let swap = e.vcall(part.addr(), SLOT, &args![]).u32();
            if swap != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_afe0,
                    crate::forms::texture_swaps::apply(
                        e,
                        crate::word_as(swap),
                        crate::word_as(copy)
                    )
                );
            }
        }
        let form = Ptr::<()>::new(e.mem.u32(current.addr()));
        if (!form.is_null()) && e.vcall(form.addr(), SLOT_2, &args![]).bool() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_7660,
                crate::forms::impact_records::swap_platform_language_textures(
                    e,
                    crate::word_as(copy)
                )
            );
        }
        result = copy;
    }
    component_ni_pointer_release(e, handle);
    e.mem.free(handle.addr());
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d270,
        crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(cloning))
    );
    e.mem.free(cloning.addr());
    result
}

// Typed from 004aede0
pub fn bipedanim_invoke_queue_object_init(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    slot: u32,
) {
    const ARGUMENT: u32 = 4;
    let handle = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(e, crate::word_as(handle), 0u32)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_ee60,
        crate::cell_refs::components::ni_pointer_invoke_queued_file_assign(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(handle),
            crate::word_as(slot)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(e, crate::word_as(handle))
    );
    e.mem.free(handle.addr());
}

// Typed from 004af8a0
pub fn ni_pointer_read_global(e: &mut Engine) -> u32 {
    const TEXTURE_OWNER: u32 = 0x011d_59e8;
    const STEP: u32 = 0x11a0;
    const ARGUMENT: u32 = 4;
    let owner = e.mem.u32(TEXTURE_OWNER);
    if owner != 0 {
        return engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, owner.wrapping_add(STEP))
        );
    }
    let handle = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
    component_ni_pointer_new(e, handle, Ptr::<()>::NULL);
    let value = super::components::component_ni_pointer_get_2(e, handle);
    component_ni_pointer_release(e, handle);
    e.mem.free(handle.addr());
    value.addr()
}

// Typed from 004af950
pub fn bipedanim_test_string_copy(e: &mut Engine, _this: Ptr, item: Ptr, buffer: Ptr) -> bool {
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 0x104;
    const ARGUMENT_2: u32 = 0x2e;
    const VALUE: u32 = 0x104;
    const FIRST_PERSON_SUFFIX: u32 = 0x0101_fb80;
    const DATA_PATH_FORMAT: u32 = 0x0101_fb74;
    const MESHES_FOLDER: u32 = 0x0101_dccc;
    const ARGUMENT_3: u32 = 6;
    let path = e.vcall(item.addr(), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(ARGUMENT),
            crate::word_as(path)
        )
    );
    let dot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_ab30,
        crate::dispatch::forward::magicitem_forward_crt_strrchr(
            e,
            crate::word_as(buffer),
            crate::word_as(ARGUMENT_2)
        )
    )
    .addr();
    if dot == 0 {
        return false;
    }
    e.mem.set_u8(dot, 0);
    let room = VALUE.wrapping_sub(dot.wrapping_sub(buffer.addr()));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(dot),
            crate::word_as(room),
            crate::word_as(FIRST_PERSON_SUFFIX)
        )
    );
    let full = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
    e.call(
        0x0040_6d00,
        &args![full, ARGUMENT, DATA_PATH_FORMAT, MESHES_FOLDER, buffer],
    );
    let exists = e
        .call(0x0045_6a20, &args![full, 0u32, ARGUMENT_3, 1u32])
        .u32()
        != 0;
    e.mem.free(full.addr());
    exists
}

// Typed from 004afa50
pub fn bipedanim_query_path_table(e: &mut Engine, this: Ptr, slot: u32, part: Ptr) -> u32 {
    const PATH_TABLE: u32 = 0x011c_5d10;
    const STRIDE: u32 = 0x18;
    const ARGUMENT: u32 = 0x104;
    let entry = PATH_TABLE.wrapping_add(slot.wrapping_mul(STRIDE));
    if part.addr() == entry {
        return part.addr();
    }
    let buffer = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
    let result = if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f950,
        crate::cell_refs::reference_streams::bipedanim_test_string_copy(
            e,
            crate::word_as(this),
            crate::word_as(part),
            crate::word_as(buffer)
        ); inline)
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_fa20,
            crate::cell_refs::methods::bipedanim_query_set_path_entry(
                e,
                crate::word_as(this),
                crate::word_as(slot),
                crate::word_as(buffer)
            )
        )
    } else {
        part.addr()
    };
    e.mem.free(buffer.addr());
    result
}

// Typed from 004afe50
pub fn bipedanim_update_ni_pointer_differs(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0xa;
    const STEP_2: u32 = 4;
    const ARGUMENT: u32 = 4;
    let size_at = this.addr().wrapping_add(STEP);
    while e.mem.u16(size_at) != 0 {
        let size = u32::from(e.mem.u16(size_at));
        let base = e.mem.u32(this.addr().wrapping_add(STEP_2));
        let last = base.wrapping_add(size * STEP_2).wrapping_sub(STEP_2);
        let null_handle = Ptr::<()>::new(e.mem.alloc(ARGUMENT));
        component_ni_pointer_new(e, null_handle, Ptr::<()>::new(0));
        let present = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1820,
            crate::env::water_listener::first_words_differ(e, Ptr::new(last), null_handle)
        ) & 0xff
            != 0;
        component_ni_pointer_release(e, null_handle);
        e.mem.free(null_handle.addr());
        if present {
            break;
        }
        e.mem.set_u16(
            size_at,
            (u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]])).wrapping_sub(1),
        );
    }
}

// Typed from 005453b0
pub fn tesobjectcell_invoke_form_type(e: &mut Engine, this: Ptr, reference: Ptr) {
    const P_LOADED_DATA: u32 = 0xc4;
    const SLOT: u32 = 0x1d0;
    const FORM_TYPE_LIGHT: u32 = 0x1e;
    const SLOT_2: u32 = 0xc;
    const EMITTANCE_LIGHT_REF_MAP: u32 = 0x2c;
    const EMITTANCE_FALLBACK_OWNER_POINTER: u32 = 0x011d_ea3c;
    const SLOT_3: u32 = 0xc0;
    const ARGUMENT: u32 = 2;
    const EMITTANCE_SOURCE_REF_MAP: u32 = 0x1c;
    let loaded = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if loaded.is_null() || reference.is_null() {
        return;
    }
    if e.vcall(reference.addr(), SLOT, &args![]).u32() == 0 {
        return;
    }
    let node = e.vcall(reference.addr(), SLOT, &args![]).ptr::<()>();
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == FORM_TYPE_LIGHT {
        let value = e.vcall(node.addr(), SLOT_2, &args![]).u32();
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_4700, crate::save::refs::set_at(e, crate::word_as(loaded.byte_add(EMITTANCE_LIGHT_REF_MAP)), crate::word_as(reference), crate::word_as(value)));
        return;
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_7c60,
        crate::shader::manager::clone_material_recurse(e, crate::word_as(node))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    let mut source = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0056_9580,
        crate::game_update::cell_frame::reference_emittance_source(e, crate::word_as(reference))
    ))
    .ptr::<()>();
    if source.is_null() {
        let owner = Ptr::<()>::new(e.mem.u32(EMITTANCE_FALLBACK_OWNER_POINTER));
        source = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_54d0,
            crate::cell_refs::fields::tesobjectcell_read_u32_at_760(e, crate::word_as(owner))
        ))
        .ptr::<()>();
    }
    if source.is_null() {
        return;
    }
    let value = e.vcall(source.addr(), SLOT_3, &args![]).u32();
    if value == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(node),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_5480,
        crate::shader::manager::update_material_recurse(
            e,
            crate::word_as(node),
            crate::word_as(value)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(loaded.byte_add(EMITTANCE_SOURCE_REF_MAP)),
            crate::word_as(source),
            crate::word_as(reference)
        )
    );
}

// Typed from 005454f0
pub fn tesobjectcell_invoke_form_type_2(e: &mut Engine, this: Ptr, reference: Ptr) {
    const P_LOADED_DATA: u32 = 0xc4;
    const FORM_TYPE_LIGHT: u32 = 0x1e;
    const EMITTANCE_LIGHT_REF_MAP: u32 = 0x2c;
    const EMITTANCE_SOURCE_REF_MAP: u32 = 0x1c;
    let loaded = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if loaded.is_null() {
        return;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == FORM_TYPE_LIGHT {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0040_5430, crate::ai::combat_threat_map::remove_at(e, crate::word_as(loaded.byte_add(EMITTANCE_LIGHT_REF_MAP)), crate::word_as(reference)));
    } else {
        let source = engine_core::typed_call!(crate::game_update::FAMILY, 0x0056_9580, crate::game_update::cell_frame::reference_emittance_source(e, crate::word_as(reference)));
        if source != 0 {
            engine_core::typed_call!(crate::ai::FAMILY, 0x0040_5430, crate::ai::combat_threat_map::remove_at(e, crate::word_as(loaded.byte_add(EMITTANCE_SOURCE_REF_MAP)), crate::word_as(source)));
        }
    }
}

// Typed from 00545710
pub fn tesobjectcell_get_p_loaded_data(e: &mut Engine, this: Ptr) -> Ptr {
    const P_LOADED_DATA: u32 = 0xc4;
    const WATER_REFS: u32 = 0x5c;
    let loaded = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if loaded.is_null() {
        Ptr::<()>::NULL
    } else {
        loaded.byte_add(WATER_REFS)
    }
}

// Typed from 00555570
pub fn tesobjectcell_update_cell_empty_call(e: &mut Engine, this: Ptr, flags: u32) {
    const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
    const C_CELL_GAME_FLAGS: u32 = 0x25;
    const MASK: u32 = 0x8000_0000;
    const MASK_2: u32 = 0x4000_0000;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(flags))
    );
    let buffer = e.mem.u32(SAVE_GAME_POINTER);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_f5b0,
        crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(e, crate::word_as(buffer))
    ) {
        e.mem.set_u8(this.byte_add(C_CELL_GAME_FLAGS).addr(), 0);
    }
    if (flags & MASK) != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0055_5be0,
            crate::forms::fallout_shared::clear_seen_data(e, crate::word_as(this))
        );
    }
    if (flags & MASK_2) != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_6b10, crate::cell_refs::reference_queries::tes_object_cell_set_detach_time(e, crate::word_as(this), crate::word_as(0u32), crate::word_as(0u32)); words this, 0u32, 0u32);
    }
}

// Typed from 005555d0
pub fn tesobjectcell_invoke_cell_call_with_two_words(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
    extra: u32,
) {
    const MASK: u32 = 8;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(this),
            crate::word_as(flags),
            crate::word_as(extra)
        )
    );
    if (flags & MASK) != 0 {
        let owner = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(this))
        );
        if owner != 0 {
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(owner))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6bf0,
                crate::cell_refs::methods::tesobjectcell_invoke_cell_extra_data_list(
                    e,
                    crate::word_as(this),
                    crate::word_as(form)
                )
            );
        }
    }
}

// Typed from 00555ad0
pub fn tesobjectcell_query_cell_is_interior(e: &mut Engine, this: Ptr) -> f32 {
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
    ) {
        let list = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_10d0,
            crate::forms::unplaced_members::member_28(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_1a40,
            crate::extra_data::followers::north_rotation(e, crate::word_as(list))
        )
    } else {
        0.0f32
    }
}

// Typed from 00556ef0
pub fn tes_object_cell_get_int_seen_section(
    e: &mut Engine,
    this: Ptr,
    x: i32,
    y: i32,
    create: u8,
) -> Ptr {
    const SEEN_DATA_CAST_SOURCE: u32 = 0x0118_b794;
    const SEEN_DATA_CAST_TARGET: u32 = 0x0118_b7ac;
    const FIELD_24: u32 = 0x24;
    const FIELD_25: u32 = 0x25;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 0x2c;
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
    ) {
        return Ptr::<()>::NULL;
    }
    let seen = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0055_5bc0,
        crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(this))
    );
    let mut section = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(seen),
            0u32,
            crate::word_as(SEEN_DATA_CAST_SOURCE),
            crate::word_as(SEEN_DATA_CAST_TARGET),
            0u32
        )
    );
    let mut previous = 0u32;
    while section != 0 {
        let section_x = i32::from(e.mem.i8(section + FIELD_24));
        let section_y = i32::from(e.mem.i8(section + FIELD_25));
        if (section_x == x) && (section_y == y) {
            break;
        }
        previous = section;
        section = e.mem.u32(section + FIELD_28);
    }
    if (section == 0) && (create != 0) {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let created = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0087_a100, crate::dispatch::misc_018::fn_0087a100(e, crate::word_as(block), crate::word_as(u32::from(x.to_le_bytes()[0])), crate::word_as(u32::from(y.to_le_bytes()[0]))); words block, u32::from(x.to_le_bytes()[0]), u32::from(y.to_le_bytes()[0])).addr()
        };
        if previous != 0 {
            e.mem.set_u32(previous + FIELD_28, created);
            section = e.mem.u32(previous + FIELD_28);
        } else {
            section = created;
            let list = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_10d0,
                crate::forms::unplaced_members::member_28(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_1940,
                crate::extra_data::followers::set_seen_data(
                    e,
                    crate::word_as(list),
                    crate::word_as(section)
                )
            );
            e.vcall(this.addr(), SLOT, &args![RECORD]);
        }
    }
    Ptr::<()>::new(section)
}

// Typed from 00560d50
pub fn tesobjectrefr_invoke_vector_to_ni(e: &mut Engine, this: Ptr, dest: Ptr) {
    let vector = component_body_first_velocity(e, this);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(dest), crate::word_as(vector))
    );
}

// Typed from 00560de0
pub fn tesobjectrefr_invoke_vector_to_ni_velocity(e: &mut Engine, this: Ptr, dest: Ptr) {
    let vector = component_body_second_velocity(e, this);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3970,
        crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(
            e,
            crate::word_as(dest),
            crate::word_as(vector)
        )
    ))
    .ptr::<()>();
}

// Typed from 00568150
pub fn tes_object_refr_set_marker_reserved(e: &mut Engine, this: Ptr, index: u32, reserved: u8) {
    const EXTRA_KIND_RESERVED_MARKERS: u32 = 0x82;
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    const MARKERS_EXTRA_SIZE: u32 = 0x10;
    {
        let update_marker_extra_this = this.addr();
        e.vcall(update_marker_extra_this, SLOT, &args![RECORD]);
        let extra =
            component_extra_data_of(e, update_marker_extra_this, EXTRA_KIND_RESERVED_MARKERS);
        if extra != 0 {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_2fc0, crate::extra_data::object_refs::set_marker_used(e, crate::word_as(extra), crate::word_as(index), crate::word_as(reserved)); words extra, index, reserved);
            if e.mem.u32(extra + FIELD_C) == 0 {
                let list = super::load_3d::extra_list(e, update_marker_extra_this);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0020, crate::cell_refs::extra_list::remove_extra(e, crate::word_as(list), crate::word_as(extra), true); words list, extra, 1u32);
            }
        } else {
            if reserved != 0 {
                let block = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(MARKERS_EXTRA_SIZE))
                )
                .addr();
                let created = if block == 0 {
                    0u32
                } else {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0043_2f50,
                        crate::extra_data::object_refs::reserved_markers_new(
                            e,
                            crate::word_as(block)
                        )
                    )
                };
                let list = super::load_3d::extra_list(e, update_marker_extra_this);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_ff60,
                    crate::cell_refs::extra_list::add_extra(
                        e,
                        crate::word_as(list),
                        crate::word_as(created)
                    )
                );
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_2fc0, crate::extra_data::object_refs::set_marker_used(e, crate::word_as(created), crate::word_as(index), crate::word_as(reserved)); words created, index, reserved);
            }
        }
    };
}

// Typed from 00568ad0
pub fn tesobjectrefr_query_actor_field_108(e: &mut Engine, this: Ptr) -> f32 {
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const SLOT: u32 = 0x100;
    const LIMIT: i32 = 6;
    const TABLE_FULL: u32 = 0x0101_6410;
    const FIELD_A4: u32 = 0xa4;
    const SLOT_2: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_HEALTH_FORM: u32 = 0x0118_6c3c;
    const EXTRA_KIND_HEALTH: u32 = 0x25;
    const FIELD_C: u32 = 0xc;
    const SLOT_3: u32 = 0x10;
    let me = this.addr();
    let mut result = e.mem.f32(MINUS_ONE_FLOAT);
    if e.vcall(me, SLOT, &args![]).bool() {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(me))
        ))
        .i32()
            == LIMIT
        {
            result = e.mem.f32(TABLE_FULL);
        } else {
            let value = e.vcall(me + FIELD_A4, SLOT_2, &args![ARGUMENT]).i32();
            result = crate::native::to_float(f64::from(value));
        }
    } else {
        let base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, me)
        );
        let health_form = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(base),
                0u32,
                crate::word_as(TYPE_BOUND_OBJECT),
                crate::word_as(TYPE_HEALTH_FORM),
                0u32
            )
        );
        if health_form != 0 {
            let extra = component_extra_data_of(e, me, EXTRA_KIND_HEALTH);
            if extra != 0 {
                result = e.mem.f32(extra + FIELD_C);
            } else {
                let value = e.vcall(health_form, SLOT_3, &args![]).u32();
                result = crate::native::to_float(f64::from(value));
            }
        }
    }
    result
}

// Typed from 00568bb0
pub fn tes_object_refr_set_extra(e: &mut Engine, this: Ptr, source: Ptr) {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_1ec0,
        crate::extra_data::copy::copy_list(e, crate::word_as(list), crate::word_as(source))
    );
}

// Typed from 00568bd0
pub fn set_reference_health(e: &mut Engine, this: Ptr, value: f32) {
    const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_HEALTH_FORM: u32 = 0x0118_6c3c;
    const EXTRA_KIND_HEALTH: u32 = 0x25;
    const SLOT: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, me)
    );
    let health_form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            0u32,
            crate::word_as(TYPE_BOUND_OBJECT),
            crate::word_as(TYPE_HEALTH_FORM),
            0u32
        )
    );
    if health_form == 0 {
        return;
    }
    let extra = component_extra_data_of(e, me, EXTRA_KIND_HEALTH);
    let own = f64::from(e.vcall(health_form, SLOT, &args![]).u32());
    if extra != 0 {
        if own == f64::from(value) {
            let list = super::load_3d::extra_list(e, me);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0020, crate::cell_refs::extra_list::remove_extra(e, crate::word_as(list), crate::word_as(extra), true); words list, extra, 1u32);
        } else {
            e.mem.set_f32(extra + FIELD_C, value);
        }
    } else {
        if own != f64::from(value) {
            let list = super::load_3d::extra_list(e, me);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9970,
                crate::extra_data::access::set_health(
                    e,
                    crate::word_as(list),
                    crate::word_as(value)
                )
            );
        }
    }
}

// Typed from 00568cb0
pub fn tes_object_refr_get_radius(e: &mut Engine, this: Ptr) -> f32 {
    const P_LOADED_DATA: u32 = 0x64;
    const F_CACHED_RADIUS: u32 = 0xc;
    const LIMIT: u32 = 0x1e;
    const LIMIT_2: u32 = 0x20;
    const RADIUS_EPSILON: u32 = 0x0101_7d00;
    const GLOBAL_RADIUS_FORM_A: u32 = 0x011c_a264;
    const GLOBAL_RADIUS_FORM_B: u32 = 0x011c_a224;
    const RADIUS_SETTING: u32 = 0x011d_0bd8;
    const GLOBAL_RADIUS_FORM_C: u32 = 0x011c_a228;
    const RADIUS_FAR: u32 = 0x0103_0020;
    let me = this.addr();
    let loaded = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()))).addr();
    if loaded != 0 {
        let cached = e
            .mem
            .f32(((Ptr::<()>::new(loaded)).byte_add(F_CACHED_RADIUS)).addr());
        if cached >= 0.0f32 {
            return cached;
        }
    }
    let mut radius = 0.0f32;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, me)
    )) == 0
    {
        return radius;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, me)
    );
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32();
    if kind == LIMIT {
        let base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, me)
        );
        radius = crate::native::to_float(f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(base))
        )));
        let list = super::load_3d::extra_list(e, me);
        let extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2320,
            crate::extra_data::followers::radius(e, crate::word_as(list))
        );
        radius = crate::native::to_float(f64::from(extra) + f64::from(radius));
    } else {
        if kind == LIMIT_2 {
            let epsilon = e.mem.f32(RADIUS_EPSILON);
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, me)
            )) == e.mem.u32(GLOBAL_RADIUS_FORM_A)
            {
                let list = super::load_3d::extra_list(e, me);
                radius = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_2320,
                    crate::extra_data::followers::radius(e, crate::word_as(list))
                );
            } else {
                if (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x007a_f430,
                    engine_core::typed::leaf::word_at_20(e, me)
                )) == e.mem.u32(GLOBAL_RADIUS_FORM_B)
                {
                    let list = super::load_3d::extra_list(e, me);
                    radius = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_2320,
                        crate::extra_data::followers::radius(e, crate::word_as(list))
                    );
                    if engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0040_eb10,
                        engine_core::typed::shared::approx_equal(
                            e,
                            crate::word_as(radius),
                            crate::word_as(0.0f32),
                            crate::word_as(epsilon)
                        )
                    ) {
                        let setting = engine_core::typed_call!(
                            crate::multibound::FAMILY,
                            0x0043_d4d0,
                            crate::multibound::getters::setting_value(
                                e,
                                crate::word_as(RADIUS_SETTING)
                            )
                        );
                        radius = crate::native::to_float(f64::from(e.mem.i32(setting)));
                    }
                } else {
                    if (engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x007a_f430,
                        engine_core::typed::leaf::word_at_20(e, me)
                    )) == e.mem.u32(GLOBAL_RADIUS_FORM_C)
                    {
                        let list = super::load_3d::extra_list(e, me);
                        radius = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_2320,
                            crate::extra_data::followers::radius(e, crate::word_as(list))
                        );
                        if engine_core::typed_call!(
                            engine_core::typed::shared::FAMILY,
                            0x0040_eb10,
                            engine_core::typed::shared::approx_equal(
                                e,
                                crate::word_as(radius),
                                crate::word_as(0.0f32),
                                crate::word_as(epsilon)
                            )
                        ) {
                            radius = e.mem.f32(RADIUS_FAR);
                        }
                    }
                }
            }
        }
    }
    let loaded = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()))).addr();
    if loaded != 0 {
        e.mem.set_f32(
            ((Ptr::<()>::new(loaded)).byte_add(F_CACHED_RADIUS)).addr(),
            radius,
        );
    }
    radius
}

// Typed from 00568e50
pub fn tesobjectrefr_query_extra_get_link(e: &mut Engine, this: Ptr) -> u32 {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8460,
        crate::extra_data::access::teleport(e, crate::word_as(list))
    )
}

// Typed from 00568e70
pub fn tes_object_refr_add_teleport(e: &mut Engine, this: Ptr) -> u32 {
    const DOOR_TELEPORT_DATA_SIZE: u32 = 0x20;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 0x0002_0000;
    let me = this.addr();
    let mut teleport = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(e, crate::word_as(this)); inline);
    if teleport == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(DOOR_TELEPORT_DATA_SIZE))
        )
        .addr();
        teleport = if block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_a160,
                crate::cell_refs::teleport_data::door_teleport_data_door_teleport_data(
                    e,
                    crate::word_as(block)
                )
            )
            .addr()
        };
        let list = super::load_3d::extra_list(e, me);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9120,
            crate::extra_data::access::set_teleport(
                e,
                crate::word_as(list),
                crate::word_as(teleport)
            )
        );
        e.vcall(me, SLOT, &args![ARGUMENT]);
    }
    teleport
}

// Typed from 00568f30
pub fn tes_object_refr_remove_teleport(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x4c;
    const ARGUMENT: u32 = 0x0002_0000;
    let me = this.addr();
    let list = super::load_3d::extra_list(e, me);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_ae90,
        crate::extra_data::setters::remove_teleport_ptr(e, crate::word_as(list))
    );
    let list = super::load_3d::extra_list(e, me);
    let portal = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e2a0,
        crate::extra_data::more_setters::navmesh_portal(e, crate::word_as(list))
    );
    if portal != 0 {
        let target = e.mem.u32(portal + FIELD_C);
        if target != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(e, crate::word_as(target), crate::word_as(me))
            );
        }
        let list = super::load_3d::extra_list(e, me);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e730,
            crate::extra_data::more_setters::remove_navmesh_portal(e, crate::word_as(list))
        );
    }
    e.vcall(me, SLOT, &args![ARGUMENT]);
}

// Typed from 00569000
pub fn tes_object_refr_get_linked_door_teleport_rotation(e: &mut Engine, this: Ptr) -> u32 {
    const ZERO_VECTOR: u32 = 0x011f_426c;
    let link = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(e, crate::word_as(this)); inline);
    if link != 0 {
        let door = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, link)
        );
        if door != 0 {
            let door_link = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(Ptr::<()>::new(door))
                ); inline);
            if door_link != 0 {
                return engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(door_link))
                )
                .addr();
            }
        }
    }
    ZERO_VECTOR
}

// Typed from 00569060
pub fn tes_object_refr_get_map_marker_data(e: &mut Engine, this: Ptr) -> u32 {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8490,
        crate::extra_data::access::map_marker(e, crate::word_as(list))
    )
}

// Typed from 00569080
pub fn tesobjectrefr_query_extra_get_unnamed_b(e: &mut Engine, this: Ptr) -> u32 {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_84c0,
        crate::extra_data::access::audio_marker(e, crate::word_as(list))
    )
}

// Typed from 005690a0
pub fn tes_object_refr_add_lock(e: &mut Engine, this: Ptr) -> u32 {
    const LOCK_EXTRA_SIZE: u32 = 0x14;
    let me = this.addr();
    let mut lock = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0056_9140,
        crate::extra_data::more_setters::lock_data_at_44(e, crate::word_as(me))
    );
    if lock == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(LOCK_EXTRA_SIZE))
        )
        .addr();
        lock = if block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_1b00,
                crate::cell_refs::extra_list::lock_data_new(e, crate::word_as(block))
            )
        };
        let list = super::load_3d::extra_list(e, me);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9050,
            crate::extra_data::access::set_lock_ptr(e, crate::word_as(list), crate::word_as(lock))
        );
    }
    lock
}

// Typed from 005693d0
pub fn tesobjectrefr_query_extra_get_x_target(e: &mut Engine, this: Ptr) -> u32 {
    const GLOBAL_TARGET_FORM_A: u32 = 0x011c_a244;
    const GLOBAL_TARGET_FORM_B: u32 = 0x011c_a248;
    let me = this.addr();
    let first = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, me)
    );
    if first != e.mem.u32(GLOBAL_TARGET_FORM_A) {
        let second = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, me)
        );
        if second != e.mem.u32(GLOBAL_TARGET_FORM_B) {
            return 0;
        }
    }
    let list = super::load_3d::extra_list(e, me);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1b40,
        crate::extra_data::followers::x_target(e, crate::word_as(list))
    )
}

// Typed from 00569840
pub fn tesobjectrefr_query_has_multi_bound_data(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f90,
        crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(e, crate::word_as(me))
    ) {
        return 0;
    }
    let list = super::load_3d::extra_list(e, me);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1f00,
        crate::extra_data::followers::multibound_data(e, crate::word_as(list))
    )
}

// Typed from 00569880
pub fn tes_object_refr_get_multi_bound_half_extent(e: &mut Engine, this: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    let bound = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9840,
        crate::cell_refs::reference_streams::tesobjectrefr_query_has_multi_bound_data(
            e,
            crate::word_as(this)
        ); inline);
    let list = super::load_3d::extra_list(e, me);
    let primitive = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(list))
    );
    if primitive == 0 {
        if bound != 0 {
            return engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, bound)
            );
        }
        return engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9910,
            crate::cell_refs::fields::tesobjectrefr_return_constant_1(e)
        );
    }
    if bound != 0 {
        e.with_stack(FRAME_BYTES, |e, buffers| {
            let first = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3fc0,
                crate::extra_data::records::primitive_radii(
                    e,
                    crate::word_as(primitive),
                    buffers.addr()
                )
            );
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, bound)
            );
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9090,
                crate::cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    crate::word_as(slot),
                    crate::word_as(first)
                )
            ) {
                let second = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3fc0,
                    crate::extra_data::records::primitive_radii(
                        e,
                        crate::word_as(primitive),
                        crate::word_as(buffers.addr() + FIELD_C)
                    )
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0098_ddd0,
                    crate::ai::combat_behavior::combatgroup_initialize(
                        e,
                        crate::word_as(bound),
                        crate::word_as(second)
                    )
                );
            }
        });
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(primitive))
    )
}

// Typed from 00569920
pub fn tes_object_refr_get_multi_bound(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f90,
        crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(e, crate::word_as(me))
    ) {
        return 0;
    }
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, me)
    ) {
        return 0;
    }
    let list = super::load_3d::extra_list(e, me);
    let mut bound = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_2020,
        crate::extra_data::followers::multi_bound(e, crate::word_as(list))
    );
    if bound == 0 {
        bound = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9490,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_create_for_ref(
                e,
                crate::word_as(me)
            )
        )
        .addr();
        let list = super::load_3d::extra_list(e, me);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2050,
            crate::extra_data::followers::set_multi_bound(
                e,
                crate::word_as(list),
                crate::word_as(bound)
            )
        );
    }
    bound
}

// Typed from 00569990
pub fn tesobjectrefr_invoke_extra_set_multi_bound(e: &mut Engine, this: Ptr) {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_2050,
        crate::extra_data::followers::set_multi_bound(e, crate::word_as(list), 0u32)
    );
}

// Typed from 005699b0
pub fn tes_object_refr_get_multi_bound_room(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    let me = this.addr();
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f90,
        crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(e, crate::word_as(me))
    ) {
        return 0;
    }
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, me)
    ) {
        return 0;
    }
    let list = super::load_3d::extra_list(e, me);
    if !engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0810,
        crate::extra_data::rooms::room_is_master(e, crate::word_as(list))
    ) {
        return 0;
    }
    let list = super::load_3d::extra_list(e, me);
    let mut room = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0ed0,
        crate::extra_data::rooms::room(e, crate::word_as(list))
    );
    if room == 0 {
        room = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_96e0,
            crate::multibound::getters::make_room(e, crate::word_as(me))
        );
        let list = super::load_3d::extra_list(e, me);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0f00,
            crate::extra_data::rooms::set_room(e, crate::word_as(list), crate::word_as(room))
        );
        let list = super::load_3d::extra_list(e, me);
        let linked = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_07e0,
            crate::extra_data::rooms::room_ref_data(e, crate::word_as(list))
        );
        if linked != 0 {
            let mut node = linked.wrapping_add(FIELD_8);
            while node != 0 {
                let slot = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                let other = e.mem.u32(slot);
                let other_list = super::load_3d::extra_list(e, other);
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0c10,
                    crate::extra_data::rooms::add_room(
                        e,
                        crate::word_as(other_list),
                        crate::word_as(me)
                    )
                );
                let own_list = super::load_3d::extra_list(e, me);
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0c10,
                    crate::extra_data::rooms::add_room(
                        e,
                        crate::word_as(own_list),
                        crate::word_as(other)
                    )
                );
                node = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, node)
                );
            }
        }
    }
    room
}

// Typed from 00569ac0
pub fn tesobjectrefr_query_extra_get_link_a(e: &mut Engine, this: Ptr) -> u32 {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1e10,
        crate::extra_data::followers::multibound_ref(e, crate::word_as(list))
    )
}

// Typed from 00569ae0
pub fn tesobjectrefr_invoke_has_multi_bound_data(e: &mut Engine, this: Ptr, other: Ptr) {
    let (me, other) = (this.addr(), other.addr());
    if (other != 0)
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f90,
            crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(
                e,
                crate::word_as(other)
            )
        ))
    {
        return;
    }
    if me != other {
        let list = super::load_3d::extra_list(e, me);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_1e40,
            crate::extra_data::followers::set_multibound_ref(
                e,
                crate::word_as(list),
                crate::word_as(other)
            )
        );
    }
}

// Typed from 00569b20
pub fn tesobjectrefr_query_extra_get_link_b(e: &mut Engine, this: Ptr) -> u32 {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e220,
        crate::extra_data::links::teleport_marker(e, crate::word_as(list))
    )
}

// Typed from 00569b40
pub fn tesobjectrefr_invoke_extra_set_link_b(e: &mut Engine, this: Ptr, other: Ptr) {
    if (other.addr() != 0)
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(other))
        ))
    {
        return;
    }
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e250,
        crate::extra_data::links::set_teleport_marker(e, crate::word_as(list), other.addr())
    );
}

// Typed from 00569b80
pub fn tesobjectrefr_query_extra_get_link_c(e: &mut Engine, this: Ptr) -> u32 {
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e410,
        crate::extra_data::links::linked_ref(e, crate::word_as(list))
    )
}

// Typed from 00569ba0
pub fn tesobjectrefr_invoke_extra_set_link_c(e: &mut Engine, this: Ptr, other: Ptr) {
    if (other.addr() != 0)
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(other))
        ))
    {
        return;
    }
    let list = super::load_3d::extra_list(e, this.addr());
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e440,
        crate::extra_data::links::set_linked_ref(e, crate::word_as(list), other.addr())
    );
}

// Typed from 0056a1e0
pub fn tes_object_refr_redraw_activate_ref_links(e: &mut Engine, this: Ptr, draw: u8) {
    e.inline_helper().call(0x0056_9df0, &args![this, draw]);
    let list = super::load_3d::extra_list(e, this.addr());
    let mut node = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_eda0,
        crate::extra_data::links::activate_children(e, crate::word_as(list))
    );
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let record = e.mem.u32(slot);
        let child = e.mem.u32(record);
        e.inline_helper()
            .call(0x0056_9df0, &args![Ptr::<()>::new(child), draw]);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 0056a250
pub fn tes_object_refr_is_activating_children(e: &mut Engine, this: Ptr) -> bool {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let list = super::load_3d::extra_list(e, this.addr());
    let timer = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_f020,
        crate::extra_data::links::activate_children_timer(e, crate::word_as(list))
    );
    let zero = e.mem.f64(ZERO_DOUBLE);
    f64::from(timer) > zero
}

// Typed from 0056a470
pub fn tesobjectrefr_invoke_extra_set_three_words(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) {
    if first != 0 {
        let list = super::load_3d::extra_list(e, this.addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_f080,
            crate::extra_data::rooms::add_decal(
                e,
                crate::word_as(list),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third)
            )
        );
    }
}

// Typed from 0056df20
pub fn bhk_shape_phantom_set_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    const BLOCK_BYTES: u32 = 0x40;
    let converted = e.mem.alloc(BLOCK_BYTES);
    e.inline_helper()
        .call(0x0056_ded0, &args![Ptr::<()>::new(converted)]);
    let result = e
        .inline_helper()
        .call(0x0056_df80, &args![Ptr::<()>::new(converted), transform])
        .ptr::<()>();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e050,
        crate::cell_refs::methods::tesobjectrefr_invoke_in_order(
            e,
            crate::word_as(this),
            crate::word_as(result)
        )
    );
    e.mem.free(converted);
}

// Typed from 00575bb0
pub fn tes_object_refr_set_parent_cell(e: &mut Engine, this: Ptr, cell: u32) {
    const FIELD_40: u32 = 0x40;
    const FIELD_64: u32 = 0x64;
    const LOADED_DATA_DEFAULT_HEIGHT: u32 = 0x0101_5f5c;
    const FIELD_8: u32 = 8;
    const GLOBAL_PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x6ac;
    const SLOT_2: u32 = 0x240;
    let me = this.addr();
    e.mem.set_u32(me + FIELD_40, cell);
    let list = super::load_3d::extra_list(e, me);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f1d0,
        crate::extra_data::more_setters::water_zone_map(e, crate::word_as(list))
    ) == 0
    {
        let loaded = e.mem.u32(me + FIELD_64);
        if loaded != 0 {
            let height = if (cell != 0)
                && engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0045_18e0,
                    crate::scene::frame::cell_has_water(e, crate::word_as(cell))
                ) {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_71e0,
                    crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                        e,
                        crate::word_as(cell)
                    )
                )
            } else {
                e.mem.f32(LOADED_DATA_DEFAULT_HEIGHT)
            };
            let loaded = e.mem.u32(me + FIELD_64);
            e.mem.set_f32(loaded + FIELD_8, height);
        }
        if me == e.mem.u32(GLOBAL_PLAYER) {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5c90, crate::cell_refs::fields::tesobjectrefr_write_global_u8_2(e, crate::word_as(0u8)); words 0u8);
        }
    }
    if super::components::component_is_actor_2(e, me)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, me)
        )) != 0)
    {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, me)
        );
        e.vcall(process, SLOT, &args![me]);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_1850,
            crate::ai::mobile_object::current_process_type(e, crate::word_as(me))
        ))
        .u32()
            == 0
        {
            e.vcall(me, SLOT_2, &args![]);
        }
    }
}

// Typed from 00575d10
pub fn tes_object_refr_get_interior(e: &mut Engine, this: Ptr) -> u8 {
    const CHILD_CELL_OFFSET: u32 = 0x18;
    const SLOT: u32 = 0;
    let me = this.addr();
    let mut interior = 1u8;
    let cell = super::components::component_parent_cell(e, me);
    if cell != 0 {
        interior = engine_core::typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(cell)); registers cell).u32().to_le_bytes()[0];
    } else {
        let child_cell = e.vcall(me + CHILD_CELL_OFFSET, SLOT, &args![]).u32();
        if (child_cell != 0)
            && (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, crate::word_as(child_cell))
            ) != 0)
        {
            interior = 0;
        }
    }
    interior
}

// Typed from 00575d70
pub fn tes_object_refr_get_world_space(e: &mut Engine, this: Ptr) -> u32 {
    const CHILD_CELL_OFFSET: u32 = 0x18;
    const SLOT: u32 = 0;
    let me = this.addr();
    let mut cell = super::components::component_parent_cell(e, me);
    if cell == 0 {
        cell = e.vcall(me + CHILD_CELL_OFFSET, SLOT, &args![]).u32();
    }
    if cell != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        )
    } else {
        0
    }
}

// Typed from 00575dc0
pub fn tes_child_cell_query_get_ref_persists(e: &mut Engine, child_cell: Ptr) -> u32 {
    const CHILD_CELL_OFFSET: u32 = 0x18;
    let refr = child_cell.addr() - CHILD_CELL_OFFSET;
    let cell = super::components::component_parent_cell(e, refr);
    if (!engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_53d0,
        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(refr))
    )) && (!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(refr))
    )) {
        return cell;
    }
    if (cell != 0)
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
    {
        return cell;
    }
    let list = super::load_3d::extra_list(e, refr);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_d460,
        crate::extra_data::packages::persistent_cell(e, crate::word_as(list))
    )
}

// Typed from 00575e30
pub fn non_actor_magic_caster_query_argument(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x32;
    const TYPE_NON_ACTOR_MAGIC_CASTER: u32 = 0x0118_4638;
    const ARGUMENT_2: u32 = 0x24;
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    let list = super::load_3d::extra_list(e, me);
    let extra = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(ARGUMENT)); words list, ARGUMENT).addr();
    let mut caster = component_cast_extra(e, extra, TYPE_NON_ACTOR_MAGIC_CASTER);
    if caster == 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
        )
        .addr();
        caster = if memory != 0 {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0082_5ad0,
                crate::magic::non_actor_magic::non_actor_magic_caster_construct(
                    e,
                    crate::word_as(memory),
                    crate::word_as(me)
                )
            )
            .addr()
        } else {
            0
        };
        let list = super::load_3d::extra_list(e, me);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_ff60,
            crate::cell_refs::extra_list::add_extra(
                e,
                crate::word_as(list),
                crate::word_as(caster)
            )
        );
        e.vcall(me, SLOT, &args![RECORD]);
    }
    if caster != 0 {
        caster + FIELD_C
    } else {
        0
    }
}

// Typed from 00575f30
pub fn non_actor_magic_target_query_argument(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x33;
    const TYPE_NON_ACTOR_MAGIC_TARGET: u32 = 0x0118_444c;
    const ARGUMENT_2: u32 = 0x28;
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    let mut target = 0u32;
    let base = super::components::component_base_form(e, me);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6040,
        crate::cell_refs::reference_streams::is_magic_target_form(e, crate::word_as(base)); inline)
    {
        let list = super::load_3d::extra_list(e, me);
        let extra = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(ARGUMENT)); words list, ARGUMENT).addr();
        target = component_cast_extra(e, extra, TYPE_NON_ACTOR_MAGIC_TARGET);
        if target == 0 {
            let memory = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
            )
            .addr();
            target = if memory != 0 {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0082_5fd0,
                    crate::magic::non_actor_magic::non_actor_magic_target_construct(
                        e,
                        crate::word_as(memory),
                        crate::word_as(me)
                    )
                )
                .addr()
            } else {
                0
            };
            let list = super::load_3d::extra_list(e, me);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_ff60,
                crate::cell_refs::extra_list::add_extra(
                    e,
                    crate::word_as(list),
                    crate::word_as(target)
                )
            );
            e.vcall(me, SLOT, &args![RECORD]);
        }
    }
    if target != 0 {
        target + FIELD_C
    } else {
        0
    }
}

// Typed from 00576040
pub fn is_magic_target_form(e: &mut Engine, form: u32) -> bool {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_MAGIC_TARGET_FORM: u32 = 0x0118_9e4c;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_MAGIC_TARGET_FORM),
            0u32
        )
    ) != 0
}

// Typed from 00577110
pub fn tesobjectrefr_invoke_block_bytes(e: &mut Engine, this: Ptr) {
    const BLOCK_BYTES: u32 = 0x10;
    const COUNT: u32 = 3;
    let zero = e.mem.alloc(BLOCK_BYTES);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, zero)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8f40,
        crate::cell_refs::tesland::fn_00538f40(e, crate::word_as(zero))
    );
    for row in 0..COUNT {
        let row_address = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4cf0,
            crate::dispatch::scene::plane(e, crate::word_as(this), crate::word_as(row))
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(row_address),
                crate::word_as(zero)
            )
        );
    }
    e.mem.free(zero);
}

// Typed from 00577390
pub fn tesobjectrefr_update_get_extra_list(e: &mut Engine, this: Ptr, enable: u8) {
    const BLOCK_BYTES: u32 = 0x10;
    const GLOBAL: u32 = 0x0101_df44;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 8;
    const GLOBAL_BASE_FORM_A: u32 = 0x011c_a240;
    const SLOT_2: u32 = 0x1d0;
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    let primitive = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(extra))
    );
    if (primitive == 0)
        || (engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(primitive))
        ) == 0)
    {
        return;
    }
    let class_id = e.mem.alloc(BLOCK_BYTES);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f90,
        crate::extra_data::records::primitive_color(
            e,
            crate::word_as(primitive),
            crate::word_as(class_id)
        )
    );
    let value = if enable != 0 {
        e.mem.f32(GLOBAL)
    } else {
        0.0f32
    };
    e.mem.set_f32(class_id + FIELD_C, value);
    e.vcall(primitive, SLOT, &args![class_id]);
    e.mem.free(class_id);
    if ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, this)
    )) != e.mem.u32(GLOBAL_BASE_FORM_A))
        && (e.vcall(this.addr(), SLOT_2, &args![]).u32() != 0)
    {
        let model = e.vcall(this.addr(), SLOT_2, &args![]).u32();
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(model), crate::word_as(u32::from(enable == 0))); words model, u32::from(enable == 0));
    }
}

// Typed from 00577b50
pub fn bhk_rigid_body_gethk_max_linear_velocity(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_AC: u32 = 0xac;
    const BLOCK_BYTES: u32 = 4;
    let object = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if object == 0 {
        return 0.0f32;
    }
    let info = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_86c0,
        crate::havok::bodies::keyframed_word(e, crate::word_as(object))
    );
    if info != 0 {
        let rigid = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(info))
        )
        .addr();
        e.inline_helper()
            .call(
                0x0057_7bf0,
                &engine_core::args![Ptr::<()>::new(rigid + FIELD_AC)],
            )
            .f32()
    } else {
        let velocity = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7c10,
            crate::cell_refs::operations::hk_u_float8_query_offset(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        );
        let temporary = e.mem.alloc(BLOCK_BYTES);
        let byte_cell = engine_core::typed_call!(super::FAMILY, 0x0057_7bd0, hk_u_float8_update_block_bytes(e, Ptr::new(temporary), velocity); inline);
        let result = e
            .inline_helper()
            .call(0x0057_7bf0, &engine_core::args![Ptr::<()>::new(byte_cell)])
            .f32();
        e.mem.free(temporary);
        result
    }
}

// Typed from 00577bd0
pub fn hk_u_float8_update_block_bytes(e: &mut Engine, this: Ptr, value: f32) -> u32 {
    const BLOCK_BYTES: u32 = 4;
    let argument = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_f32(argument, value);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_9360,
        crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    e.mem.free(argument);
    this.addr()
}

// Typed from 00577c70
pub fn hk_u_float8_update_block_bytes_2(e: &mut Engine, this: Ptr, value: f32) {
    const BLOCK_BYTES: u32 = 4;
    const FIELD_AC: u32 = 0xac;
    let body = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    let info = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(body))
    )
    .addr();
    let argument = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_f32(argument, value);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_9360,
        crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
            e,
            crate::word_as(info + FIELD_AC),
            crate::word_as(argument)
        )
    );
    e.mem.free(argument);
}

// Typed from 0057a9f0
pub fn check_within_multi_bound_task_run(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const BLOCK_BYTES: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    let me = this.addr();
    if super::reference_lifecycle::component_first_dword(e, me + FIELD_1C) == 0 {
        return;
    }
    let target = super::reference_lifecycle::component_first_dword(e, me + FIELD_1C);
    let bound = e.vcall(target, SLOT, &args![]).u32();
    if (bound == 0)
        || (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009a_d610,
            crate::dispatch::refs::word_cc(e, crate::word_as(bound))
        )
        .addr()
            == 0)
    {
        return;
    }
    let reference = e.mem.u32(me + FIELD_18);
    if super::components::component_node_of(e, reference) == 0 {
        return;
    }
    let flag = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_u8(flag, 1);
    let other = super::reference_lifecycle::component_first_dword(e, me + FIELD_20);
    let target = super::reference_lifecycle::component_first_dword(e, me + FIELD_1C);
    let result = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9670,
        crate::cell_refs::object_refr_p2::fn_00569670(
            e,
            crate::word_as(target),
            crate::word_as(other),
            crate::word_as(flag),
            crate::word_as(1u32)
        )
    );
    e.mem.set_u8(me + FIELD_24, result);
    e.mem.free(flag);
}

// Typed from 0057ab50
pub fn tesobjectrefr_test_block_bytes(e: &mut Engine, key: u32) -> bool {
    const BLOCK_BYTES: u32 = 4;
    const OBJECT_REFERENCE_LOOKUP: u32 = 0x011c_a0e0;
    let value = e.mem.alloc(BLOCK_BYTES);
    let found = e
        .call(0x0085_3130, &args![OBJECT_REFERENCE_LOOKUP, key, value])
        .bool();
    e.mem.free(value);
    found
}

// Typed from 0057b0a0
pub fn tes_object_refr_get_relevant_water_height(e: &mut Engine, this: Ptr) -> f32 {
    const P_LOADED_DATA: u32 = 0x64;
    const LOADED_DATA_DEFAULT_HEIGHT: u32 = 0x0101_5f5c;
    const F_RELEVANT_WATER_HEIGHT: u32 = 8;
    let loaded = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if loaded.is_null() {
        e.mem.f32(LOADED_DATA_DEFAULT_HEIGHT)
    } else {
        e.mem.f32(loaded.byte_add(F_RELEVANT_WATER_HEIGHT).addr())
    }
}

// Typed from 0057b0d0
pub fn tesobjectrefr_update_p_loaded_data(e: &mut Engine, this: Ptr, water_arg: u32, flag: u8) {
    const P_LOADED_DATA: u32 = 0x64;
    const SLOT: u32 = 0x1f4;
    const FIELD_8: u32 = 8;
    const LOADED_DATA_DEFAULT_HEIGHT: u32 = 0x0101_5f5c;
    let me = this.addr();
    let refr = this;
    if !((Ptr::<()>::new(e.mem.u32(refr.byte_add(P_LOADED_DATA).addr()))).is_null()) {
        let list = super::components::component_extra_list(e, me);
        let found = e
            .call(0x0042_f030, &args![list, water_arg, u32::from(flag)])
            .u32();
        let loaded = Ptr::<()>::new(e.mem.u32(refr.byte_add(P_LOADED_DATA).addr()));
        e.mem.set_u32(loaded.addr(), found);
        let loaded = Ptr::<()>::new(e.mem.u32(refr.byte_add(P_LOADED_DATA).addr()));
        let water = e.mem.u32(loaded.addr());
        if water != 0 {
            let position = e.vcall(water, SLOT, &args![]).u32();
            let z = e.mem.f32(position + FIELD_8);
            let loaded = Ptr::<()>::new(e.mem.u32(refr.byte_add(P_LOADED_DATA).addr()));
            e.mem.set_f32(loaded.addr() + FIELD_8, z);
        } else {
            let height = if (super::components::component_parent_cell(e, me) != 0)
                && ({
                    let cell = super::components::component_parent_cell(e, me);
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0045_18e0,
                        crate::scene::frame::cell_has_water(e, crate::word_as(cell))
                    )
                }) {
                let cell = super::components::component_parent_cell(e, me);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_71e0,
                    crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
                        e,
                        crate::word_as(cell)
                    )
                )
            } else {
                e.mem.f32(LOADED_DATA_DEFAULT_HEIGHT)
            };
            let loaded = Ptr::<()>::new(e.mem.u32(refr.byte_add(P_LOADED_DATA).addr()));
            e.mem.set_f32(loaded.addr() + FIELD_8, height);
        }
    }
    if super::components::component_is_actor_2(e, me) {
        let process = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(me))
        );
        if process != 0 {
            let height = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_b0a0,
                crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(
                    e,
                    crate::word_as(this)
                ); inline);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_b1d0,
                crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                    e,
                    crate::word_as(Ptr::<()>::new(process)),
                    crate::word_as(height)
                )
            );
        }
    }
}

// Typed from 0057c7e0
pub fn tesobjectrefr_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const VTABLE_NI_MAP_BASE_REFR_BOOL: u32 = 0x0103_0fb4;
    component_construct_hash_table(e, this, VTABLE_NI_MAP_BASE_REFR_BOOL, size);
    this
}

// Typed from 0057c960
pub fn tesobjectrefr_construct_2(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const VTABLE_NI_MAP_BASE_UINT_BOOL: u32 = 0x0103_0fd4;
    component_construct_hash_table(e, this, VTABLE_NI_MAP_BASE_UINT_BOOL, size);
    this
}

// Typed from 00588a60
pub fn tesworldspace_test_record_type_check(e: &mut Engine, record_type: u8) -> bool {
    const LIMIT: u8 = 0x39;
    const LIMIT_2: u8 = 0x44;
    if (record_type == LIMIT) || (record_type == LIMIT_2) {
        true
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_48a0,
            crate::cell_refs::cell_flags::fn_005548a0(e, crate::word_as(record_type))
        )
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0044_0fd0, queued_tree_use_distant_3d(Ptr)),
        entry!(0x0044_7850, model_loader_copy_filename_list(Ptr, u32, u32) -> u32),
        entry!(0x004a_4d40, bgsprimitive_query_get_size_413_fc0(Ptr) -> u32),
        entry!(
            0x004a_bfe0,
            bipedanim_invoke_body_mod_texture_name(Ptr, u32, u32, u32)
        ),
        entry!(0x004a_e790, biped_anim_load_face_gen_model(Ptr, u32) -> Ptr),
        entry!(0x004a_e910, biped_anim_clone_helmet(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x004a_ede0,
            bipedanim_invoke_queue_object_init(Ptr, u32, u32, u32)
        ),
        entry!(0x004a_f8a0, ni_pointer_read_global() -> u32),
        entry!(0x004a_f950, bipedanim_test_string_copy(Ptr, Ptr, Ptr) -> bool),
        entry!(0x004a_fa50, bipedanim_query_path_table(Ptr, u32, Ptr) -> u32),
        entry!(0x004a_fe50, bipedanim_update_ni_pointer_differs(Ptr)),
        entry!(0x0054_53b0, tesobjectcell_invoke_form_type(Ptr, Ptr)),
        entry!(0x0054_54f0, tesobjectcell_invoke_form_type_2(Ptr, Ptr)),
        entry!(0x0054_5710, tesobjectcell_get_p_loaded_data(Ptr) -> Ptr),
        entry!(0x0055_5570, tesobjectcell_update_cell_empty_call(Ptr, u32)),
        entry!(
            0x0055_55d0,
            tesobjectcell_invoke_cell_call_with_two_words(Ptr, u32, u32)
        ),
        entry!(0x0055_5ad0, tesobjectcell_query_cell_is_interior(Ptr) -> f32),
        entry!(0x0055_6ef0, tes_object_cell_get_int_seen_section(Ptr, i32, i32, u8) -> Ptr),
        entry!(0x0056_0d50, tesobjectrefr_invoke_vector_to_ni(Ptr, Ptr)),
        entry!(
            0x0056_0de0,
            tesobjectrefr_invoke_vector_to_ni_velocity(Ptr, Ptr)
        ),
        entry!(
            0x0056_8150,
            tes_object_refr_set_marker_reserved(Ptr, u32, u8)
        ),
        entry!(0x0056_8ad0, tesobjectrefr_query_actor_field_108(Ptr) -> f32),
        entry!(0x0056_8bb0, tes_object_refr_set_extra(Ptr, Ptr)),
        entry!(0x0056_8bd0, set_reference_health(Ptr, f32)),
        entry!(0x0056_8cb0, tes_object_refr_get_radius(Ptr) -> f32),
        entry!(0x0056_8e50, tesobjectrefr_query_extra_get_link(Ptr) -> u32),
        entry!(0x0056_8e70, tes_object_refr_add_teleport(Ptr) -> u32),
        entry!(0x0056_8f30, tes_object_refr_remove_teleport(Ptr)),
        entry!(0x0056_9000, tes_object_refr_get_linked_door_teleport_rotation(Ptr) -> u32),
        entry!(0x0056_9060, tes_object_refr_get_map_marker_data(Ptr) -> u32),
        entry!(0x0056_9080, tesobjectrefr_query_extra_get_unnamed_b(Ptr) -> u32),
        entry!(0x0056_90a0, tes_object_refr_add_lock(Ptr) -> u32),
        entry!(0x0056_93d0, tesobjectrefr_query_extra_get_x_target(Ptr) -> u32),
        entry!(0x0056_9840, tesobjectrefr_query_has_multi_bound_data(Ptr) -> u32),
        entry!(0x0056_9880, tes_object_refr_get_multi_bound_half_extent(Ptr) -> u32),
        entry!(0x0056_9920, tes_object_refr_get_multi_bound(Ptr) -> u32),
        entry!(0x0056_9990, tesobjectrefr_invoke_extra_set_multi_bound(Ptr)),
        entry!(0x0056_99b0, tes_object_refr_get_multi_bound_room(Ptr) -> u32),
        entry!(0x0056_9ac0, tesobjectrefr_query_extra_get_link_a(Ptr) -> u32),
        entry!(
            0x0056_9ae0,
            tesobjectrefr_invoke_has_multi_bound_data(Ptr, Ptr)
        ),
        entry!(0x0056_9b20, tesobjectrefr_query_extra_get_link_b(Ptr) -> u32),
        entry!(0x0056_9b40, tesobjectrefr_invoke_extra_set_link_b(Ptr, Ptr)),
        entry!(0x0056_9b80, tesobjectrefr_query_extra_get_link_c(Ptr) -> u32),
        entry!(0x0056_9ba0, tesobjectrefr_invoke_extra_set_link_c(Ptr, Ptr)),
        entry!(
            0x0056_a1e0,
            tes_object_refr_redraw_activate_ref_links(Ptr, u8)
        ),
        entry!(0x0056_a250, tes_object_refr_is_activating_children(Ptr) -> bool),
        entry!(
            0x0056_a470,
            tesobjectrefr_invoke_extra_set_three_words(Ptr, u32, u32, u32)
        ),
        entry!(0x0056_df20, bhk_shape_phantom_set_transform(Ptr, Ptr)),
        entry!(0x0057_5bb0, tes_object_refr_set_parent_cell(Ptr, u32)),
        entry!(0x0057_5d10, tes_object_refr_get_interior(Ptr) -> u8),
        entry!(0x0057_5d70, tes_object_refr_get_world_space(Ptr) -> u32),
        entry!(0x0057_5dc0, tes_child_cell_query_get_ref_persists(Ptr) -> u32),
        entry!(0x0057_5e30, non_actor_magic_caster_query_argument(Ptr) -> u32),
        entry!(0x0057_5f30, non_actor_magic_target_query_argument(Ptr) -> u32),
        entry!(0x0057_6040, is_magic_target_form(u32) -> bool),
        entry!(0x0057_7110, tesobjectrefr_invoke_block_bytes(Ptr)),
        entry!(0x0057_7390, tesobjectrefr_update_get_extra_list(Ptr, u8)),
        entry!(0x0057_7b50, bhk_rigid_body_gethk_max_linear_velocity(Ptr) -> f32),
        entry!(0x0057_7bd0, hk_u_float8_update_block_bytes(Ptr, f32) -> u32),
        entry!(0x0057_7c70, hk_u_float8_update_block_bytes_2(Ptr, f32)),
        entry!(0x0057_a9f0, check_within_multi_bound_task_run(Ptr)),
        entry!(0x0057_ab50, tesobjectrefr_test_block_bytes(u32) -> bool),
        entry!(0x0057_b0a0, tes_object_refr_get_relevant_water_height(Ptr) -> f32),
        entry!(
            0x0057_b0d0,
            tesobjectrefr_update_p_loaded_data(Ptr, u32, u8)
        ),
        entry!(0x0057_c7e0, tesobjectrefr_construct(Ptr, u32) -> Ptr),
        entry!(0x0057_c960, tesobjectrefr_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0058_8a60, tesworldspace_test_record_type_check(u8) -> bool),
    ]
}
