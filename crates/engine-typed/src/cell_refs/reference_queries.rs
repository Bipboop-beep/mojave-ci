use super::components;
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_compare_payload_word(e: &mut Engine, this: Ptr, other: Ptr, target_type: u32) -> bool {
    const BS_EXTRA_DATA_TYPE: u32 = 0x0118_3b2c;
    const FIELD_C: u32 = 0xc;
    let cast = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(BS_EXTRA_DATA_TYPE),
            crate::word_as(target_type),
            0u32
        )
    ))
    .ptr::<()>();
    if cast.is_null() {
        return true;
    }
    (e.mem.u32(this.addr() + FIELD_C)) != (e.mem.u32(cast.addr() + FIELD_C))
}

fn component_array_size(e: &mut Engine, array: Ptr) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, array)
    )
}

fn component_array_slot(e: &mut Engine, array: Ptr, index: u32) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
    ))
    .ptr::<()>()
}

fn component_stamp_age(e: &mut Engine, slot: Ptr) -> f32 {
    const FRAME_BYTES: u32 = 4;
    let stamp = e.mem.u32(slot.addr());
    e.with_stack(FRAME_BYTES, |e, holder| {
        e.mem.set_u32(holder.addr(), stamp);
        e.inline_helper().call(0x0043_5e00, &args![holder]).f32()
    })
}

fn component_setting_value(e: &mut Engine, setting: u32) -> f32 {
    let slot = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    ))
    .ptr::<()>();
    f32::from_bits(e.mem.u32(slot.addr()))
}

fn component_record_hit(e: &mut Engine, hits: Ptr) {
    const FRAME_BYTES: u32 = 4;
    let now = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    );
    e.with_stack(FRAME_BYTES, |e, stamp| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp),
                crate::word_as(now)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8610,
            crate::extra_data::object_templates::fn_00438610(
                e,
                crate::word_as(hits),
                crate::word_as(stamp)
            )
        );
    });
}

fn reference_scene_root(e: &mut Engine, this: Ptr) -> Ptr {
    const TLS_REFERENCE: u32 = 0x264;
    const TLS_REFERENCE_3D: u32 = 0x260;
    const FIELD_64: u32 = 0x64;
    const FIELD_14: u32 = 0x14;
    let tls = e.tls();
    if this.addr() == e.mem.u32(tls + TLS_REFERENCE) {
        return Ptr::<()>::new(e.mem.u32(tls + TLS_REFERENCE_3D));
    }
    let data = e.mem.u32(this.addr() + FIELD_64);
    if data == 0 {
        Ptr::<()>::NULL
    } else {
        let data = e.mem.u32(this.addr() + FIELD_64);
        components::component_ni_pointer_get(e, Ptr::<()>::new(data + FIELD_14))
    }
}

pub(super) fn component_map_find(e: &mut Engine, map: Ptr, key: u32, out: Ptr) -> bool {
    const SLOT: u32 = 8;
    e.vcall(map.addr(), SLOT, &args![key, out]).bool()
}

fn component_cancel_mapped_task(e: &mut Engine, map: Ptr, key: u32) {
    const TASK_QUEUE: u32 = 0x0120_2d98;
    super::queue::with_task_pointer(e, 0, |e, guard_cell| {
        if component_map_find(e, map, key, guard_cell) {
            let task = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, guard_cell)
            );
            let manager = e.mem.u32(TASK_QUEUE);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_ac40,
                crate::cell_refs::queue::cancel_task(
                    e,
                    crate::word_as(manager),
                    crate::word_as(task),
                    0
                )
            );
        }
    });
}

fn component_cancel_tasks_in_map(e: &mut Engine, map: u32, iterator: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const TASK_MANAGER: u32 = 0x0120_2d98;
    while !engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x006e_bde0,
        crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
    ) {
        e.with_stack(FRAME_BYTES, |e, key| {
super::queue::with_task_pointer(e, 0, |e, task| {
if engine_core::typed_call!(crate::lockfree::FAMILY, 0x0090_6570, crate::lockfree::map::iterate_lip_task_map(e, crate::word_as(map), crate::word_as(iterator), crate::word_as(key), crate::word_as(task), 1u8); words map, iterator, key, task, 1u32) {
let manager = e.mem.u32(TASK_MANAGER);
let queued = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, task));
engine_core::typed_call!(crate::cell_refs::FAMILY,0x0044_ac40,crate::cell_refs::queue::cancel_task(e,crate::word_as(manager),crate::word_as(queued),0));
}
});
});
    }
}

fn set_bound_sphere(e: &mut Engine, this: Ptr, point: Ptr, value: f32) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let t = this.addr();
    let p = point.addr();
    for word in 0..COUNT {
        let v = e.mem.u32(p + VALUE * word);
        e.mem.set_u32(t + VALUE * word, v);
    }
    e.mem.set_u32(
        t + FIELD_C,
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
}

fn component_build_node(e: &mut Engine, this: Ptr, name: u32) {
    const ARGUMENT: u32 = 0xe4;
    const FIELD_2C: u32 = 0x2c;
    const FRAME_BYTES: u32 = 4;
    let t = this.addr();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let node = if block != 0 {
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00b4_e150,
            crate::culling::fade::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_2C),
            crate::word_as(node)
        )
    );
    e.with_stack(FRAME_BYTES, |e, text| {
        let made = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(text),
                crate::word_as(name)
            )
        )
        .addr();
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, t + FIELD_2C)
        );
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(made)); registers node, made);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(text))
        );
    });
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, t + FIELD_2C)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
}

fn component_player_biped(e: &mut Engine, first: u8) -> u32 {
    const PLAYER: u32 = 0x011d_ea3c;
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), crate::word_as(first)); words player, first)
}

fn component_reload_targets_unless_blocked(
    e: &mut Engine,
    this: Ptr,
    requester: Ptr,
    process: u32,
    flag: u8,
) {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const SAVE_LOAD: u32 = 0x011d_e45c;
    if process == 0 {
        return;
    }
    let handler = e.mem.u32(DATA_HANDLER);
    if (engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
    ) != 0)
    {
        return;
    }
    let save_load = e.mem.u32(SAVE_LOAD);
    if engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
    ) {
        return;
    }
    if this.addr() != component_player_biped(e, 1) {
        engine_core::typed_call!(crate::ai::FAMILY, 0x008b_0b00, crate::ai::actor_reactions::reload_targets(e, crate::word_as(requester), crate::word_as(flag)); words requester, flag);
    }
}

fn component_reference_is_actor(e: &mut Engine, reference: u32) -> bool {
    const SLOT: u32 = 0x100;
    e.vcall(reference, SLOT, &args![]).bool()
}

fn component_list_add_head(e: &mut Engine, list: u32, item: u32) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0076_b660,
            crate::main_unit::methods::ni_t_pointer_list_base_add_head(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

fn component_create_rendered_texture(e: &mut Engine, kind: u32) -> u32 {
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    let manager = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0ea0,
        crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_e110,
        crate::shader::texture_lists::by_kind(
            e,
            crate::word_as(manager),
            crate::word_as(renderer),
            crate::word_as(kind),
            0,
            0,
            0
        )
    )
}

fn component_restore_clear_color(e: &mut Engine, original: u32) {
    const SLOT: u32 = 0xac;
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    e.vcall(renderer, SLOT, &args![original]);
}

fn component_quiet(value: f32) -> f32 {
    const MASK: u32 = 0x0040_0000;
    if value.is_nan() {
        f32::from_bits(value.to_bits() | MASK)
    } else {
        value
    }
}

fn component_list_head(e: &mut Engine) -> u32 {
    const LIST_OWNER: u32 = 0x011d_ea10;
    let owner = e.mem.u32(LIST_OWNER);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b5d0,
        crate::dispatch::scene::loaded_lock(e, crate::word_as(owner))
    )
    .addr()
}

fn component_add_to_list(e: &mut Engine, instance: Ptr) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, pointer| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer),
                crate::word_as(instance)
            )
        );
        let list = component_list_head(e);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_a9b0,
            crate::forms::fallout_shared::append_item(
                e,
                crate::word_as(list),
                crate::word_as(pointer)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer))
        );
    });
}

fn component_layer_array(e: &mut Engine, data: Ptr, quadrant: u32) -> u32 {
    const P_QUAD_TEXTURE_ARRAY: u32 = 0x30;
    const VALUE: u32 = 4;
    e.mem.u32(
        data.addr()
            .wrapping_add(P_QUAD_TEXTURE_ARRAY)
            .wrapping_add(VALUE.wrapping_mul(quadrant)),
    )
}

fn component_write_group_header(e: &mut Engine, header: Ptr, group_type: u32, label: u32) {
    const GROUP_TAG: u32 = 0x0118_7020;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let tag = e.mem.u32(GROUP_TAG);
    let at = header.addr();
    e.mem.set_u32(at, tag);
    e.mem.set_u32(at + FIELD_C, group_type);
    e.mem.set_u32(at + FIELD_8, label);
    e.mem.set_u32(at + FIELD_4, 0);
    e.mem.set_u32(at + FIELD_10, 0);
}

fn component_start_cell_group(e: &mut Engine, this: Ptr, file: Ptr) {
    const FRAME_BYTES: u32 = 0x14;
    const ARGUMENT: u32 = 6;
    const FIELD_8: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, header| {
        component_write_group_header(e, header, ARGUMENT, 0);
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        );
        e.mem.set_u32(header.addr() + FIELD_8, id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3310,
            crate::forms::components::tes_file_start_group(
                e,
                crate::word_as(file),
                crate::word_as(header)
            )
        );
    });
}

fn ensure_bound_sphere(e: &mut Engine, this: Ptr) {
    const FIELD_20: u32 = 0x20;
    const ARGUMENT: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x100;
    const SLOT: u32 = 0x78;
    const ZERO_VECTOR: u32 = 0x011f_426c;
    if (e.mem.u32(this.addr() + FIELD_20)) != 0 {
        return;
    }
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    ))
    .ptr::<()>();
    let bound = if block.is_null() {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6890,
            crate::cell_refs::lifecycle::tesobjectcell_construct(
                e,
                crate::word_as(block),
                crate::word_as(ARGUMENT_2),
                0u32
            )
        ))
        .ptr::<()>()
    };
    e.vcall(this.addr(), SLOT, &args![bound]);
    let bound = e.mem.u32(this.addr() + FIELD_20);
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x004a_51d0,
        crate::culling::update::set_center_and_radius(
            e,
            crate::word_as(bound),
            crate::word_as(ZERO_VECTOR),
            0.0f32
        )
    );
}

fn component_lock_surface(e: &mut Engine, surface_owner: u32, rect: u32) {
    const SLOT: u32 = 0x9c;
    const SLOT_2: u32 = 0x4c;
    let surface = e.vcall(surface_owner, SLOT, &args![]).u32();
    e.vcall(surface, SLOT_2, &args![0u32, rect, 0u32, 0u32]);
}

fn component_lock_texture_rect(e: &mut Engine, texture: u32, rect: u32) {
    let surface_owner = crate::forms::unplaced_a_005::read_word_24(e, texture);
    component_lock_surface(e, surface_owner, rect);
}

pub(super) fn component_base_form(e: &mut Engine, reference: Ptr) -> Ptr {
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    ))
}

fn component_push_reference(e: &mut Engine, cell: Ptr, item: u32) {
    const FRAME_BYTES: u32 = 4;
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(cell))
    ))
    .ptr::<()>();
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn component_data_handler_flag(e: &mut Engine) -> bool {
    const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
    let handler = e.mem.u32(DATA_HANDLER_POINTER);
    (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_16b0,
        crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(handler))
    ) != 0)
}

pub(crate) fn component_reference_extra_list(e: &mut Engine, reference: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
}

fn component_push_front_value(e: &mut Engine, list: u32, value: u32) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

pub(super) fn component_node_is_end(e: &mut Engine, node: u32) -> bool {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, node)
    )
}

pub(super) fn component_form_type(e: &mut Engine, form: Ptr) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32()
}

pub(super) fn component_form_cast(e: &mut Engine, object: u32, to: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(to),
            0u32
        )
    )
}

pub(super) fn component_save_parent_cell(e: &mut Engine, refr: Ptr) -> u32 {
    const CHILD_CELL_OFFSET: u32 = 0x18;
    const SLOT: u32 = 0;
    e.vcall(refr.addr() + CHILD_CELL_OFFSET, SLOT, &args![])
        .u32()
}

pub(super) fn component_sequence_name(e: &mut Engine, sequence: u32) -> u32 {
    let holder = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(sequence))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
    )
}

fn component_face_gen_node(e: &mut Engine, me: u32, name: u32) -> u32 {
    const SLOT: u32 = 0x390;
    if !components::component_is_actor_2(e, me) {
        return 0;
    }
    if e.vcall(me, SLOT, &args![]).u32() == 0 {
        return 0;
    }
    let node = components::component_loaded_3d(e, me);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(node),
            crate::word_as(name)
        )
    )
    .addr()
}

fn component_base_form_type(e: &mut Engine, refr: u32) -> u32 {
    let base = components::component_base_form(e, refr);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32()
}

fn component_base_type_1c_with_flag(e: &mut Engine, me: u32, mask: u32) -> bool {
    const LIMIT: u32 = 0x1c;
    if components::component_base_form(e, me) == 0 {
        return false;
    }
    if component_base_form_type(e, me) != LIMIT {
        return false;
    }
    ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, me)
    )) & mask)
        != 0
}

fn component_thread_safe_file(e: &mut Engine, file: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_39b0,
        crate::forms::file_records::tes_file_get_thread_safe_file(e, crate::word_as(file))
    ))
    .ptr::<()>()
}

// Typed from 004353f0
pub fn extra_x_target_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const EXTRA_X_TARGET_TYPE: u32 = 0x0118_4f10;
    component_compare_payload_word(e, this, other, EXTRA_X_TARGET_TYPE)
}

// Typed from 004354c0
pub fn extra_emittance_source_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const EXTRA_EMITTANCE_SOURCE_TYPE: u32 = 0x0118_4f2c;
    component_compare_payload_word(e, this, other, EXTRA_EMITTANCE_SOURCE_TYPE)
}

// Typed from 00435540
pub fn extra_multi_bound_ref_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const EXTRA_MULTI_BOUND_REF_TYPE: u32 = 0x0118_4f50;
    component_compare_payload_word(e, this, other, EXTRA_MULTI_BOUND_REF_TYPE)
}

// Typed from 00435d40
pub fn extra_friend_hits_add_hit(e: &mut Engine, this: Ptr) {
    const HITS: u32 = 0xc;
    const HIT_SETTING_ADD: u32 = 0x011c_d78c;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5e40, crate::cell_refs::scene_effects::extra_friend_hits_remove_old_hits(e, crate::word_as(this)); inline);
    let hits = this.byte_add(HITS);
    let count = i32::from_ne_bytes(component_array_size(e, hits).to_ne_bytes());
    if count > 0 {
        let slot = component_array_slot(e, hits, u32::from_ne_bytes((count - 1).to_ne_bytes()));
        let age = component_stamp_age(e, slot);
        let setting = component_setting_value(e, HIT_SETTING_ADD);
        if f64::from(setting) > f64::from(age) {
            return;
        }
    }
    component_record_hit(e, hits);
}

// Typed from 00437370
pub fn extra_primitive_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const EXTRA_PRIMITIVE_TYPE: u32 = 0x0118_42b0;
    component_compare_payload_word(e, this, other, EXTRA_PRIMITIVE_TYPE)
}

// Typed from 0043fc40
pub fn attach_distant_3d_task_post_process(e: &mut Engine, this: Ptr) {
    const SP_NODE: u32 = 0x1c;
    const P_REF: u32 = 0x18;
    const TES_GLOBAL: u32 = 0x011d_ea10;
    let node_slot = this.byte_add(SP_NODE);
    if (!engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9130,
        crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
    )) && (!((Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()))).is_null()))
    {
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        if reference_scene_root(e, reference).is_null() {
            let node = components::component_ni_pointer_get(e, node_slot);
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_0f70,
                crate::refr_3d::set_3d::fn_00570f70(
                    e,
                    crate::word_as(reference),
                    crate::word_as(node)
                )
            );
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            );
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            let tes = e.mem.u32(TES_GLOBAL);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1ef0, crate::cell_refs::scene::load_reference(e, crate::word_as(tes), crate::word_as(reference), crate::word_as(cell), 0u32, 0u8); words tes, reference, cell, 0u32, 0u32);
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0056_5210, crate::forms::actor_base::set_starts_dead(e, crate::word_as(reference), 1u8); words reference, 1u32);
            return;
        }
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(node_slot),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 004412e0
pub fn queued_actor_queue_models(e: &mut Engine, this: Ptr) {
    const E_CONTEXT: u32 = 0x18;
    const ACTOR_QUEUE_MODELS_SOURCE_LINE: u32 = 0x8a2;
    const P_REF: u32 = 0x28;
    const FIELD_20: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const FIELD_1: u32 = 1;
    let context = e.mem.u32(this.byte_add(E_CONTEXT).addr());
    super::queue::in_context(e, context, ACTOR_QUEUE_MODELS_SOURCE_LINE, |e| {
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_2e50,
            crate::ai::actor_magic::preload_permanent_magic(e, crate::word_as(reference))
        );
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        let dismember = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e8c0,
            crate::extra_data::more_setters::dismemberment(e, crate::word_as(extra))
        );
        if dismember != 0 {
            let priority = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
            let mut index = 0u32;
            while index
                < (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_ddc0,
                    engine_core::typed::leaf::word_at_8(e, dismember + FIELD_20)
                ))
            {
                let entry = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_1420,
                    crate::cell_refs::methods::modelloader_query_array_element_address(
                        e,
                        crate::word_as(Ptr::<()>::new(dismember)),
                        crate::word_as(index)
                    )
                );
                let mut inner = 0u32;
                while inner
                    < (engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0044_ddc0,
                        engine_core::typed::leaf::word_at_8(e, entry + FIELD_4)
                    ))
                {
                    let slot = engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x006a_7ad0,
                        crate::pathing::search::element(
                            e,
                            crate::word_as(entry + FIELD_4),
                            crate::word_as(inner)
                        )
                    );
                    let element = e.mem.u32(slot);
                    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
                    let loader = e.mem.u32(MODEL_LOADER);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_4d40,
                        crate::cell_refs::reference_queries::modelloader_invoke_frame_bytes_3(
                            e,
                            crate::word_as(loader),
                            crate::word_as(element),
                            crate::word_as(priority),
                            crate::word_as(this),
                            crate::word_as(reference)
                        )
                    );
                    inner += FIELD_1;
                }
                index += FIELD_1;
            }
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_0050, crate::cell_refs::model_requests::queued_reference_queue_models(e, crate::word_as(this)); inline);
    });
}

// Typed from 00441560
pub fn queued_character_queue_models(e: &mut Engine, this: Ptr) {
    const E_CONTEXT: u32 = 0x18;
    const CHARACTER_QUEUE_MODELS_SOURCE_LINE: u32 = 0x8ca;
    const P_REF: u32 = 0x28;
    const SLOT: u32 = 0x1e8;
    const SP_QUEUED_HELMET: u32 = 0x44;
    const SP_QUEUED_HEAD: u32 = 0x40;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const FIELD_DC: u32 = 0xdc;
    let context = e.mem.u32(this.byte_add(E_CONTEXT).addr());
    super::queue::in_context(e, context, CHARACTER_QUEUE_MODELS_SOURCE_LINE, |e| {
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let base_form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        let mut biped = e.vcall(reference.addr(), SLOT, &args![]).u32();
        if biped == 0 {
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            biped = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_55f0,
                crate::forms::actor_forms::tesnpc_create_biped_anim(
                    e,
                    crate::word_as(base_form),
                    crate::word_as(reference)
                )
            ))
            .u32();
        }
        if biped != 0 {
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_6540,
                crate::forms::npc::fn_00606540(
                    e,
                    crate::word_as(base_form),
                    crate::word_as(reference),
                    crate::word_as(biped),
                    crate::word_as(0u32)
                )
            );
            let priority = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
            let helmet_slot = this.byte_add(SP_QUEUED_HELMET);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_bd30,
                crate::cell_refs::biped_anim::fn_004abd30(
                    e,
                    crate::word_as(biped),
                    crate::word_as(priority),
                    crate::word_as(helmet_slot),
                    crate::word_as(this)
                )
            );
            let priority = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
            let head_slot = this.byte_add(SP_QUEUED_HEAD);
            let loader = e.mem.u32(MODEL_LOADER);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_4fe0,
                crate::cell_refs::model_requests::queue_child_task(
                    e,
                    crate::word_as(loader),
                    crate::word_as(base_form),
                    crate::word_as(head_slot),
                    crate::word_as(priority),
                    crate::word_as(this)
                )
            );
        }
        let animation_data = if base_form != 0 {
            base_form + FIELD_DC
        } else {
            0u32
        };
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let priority = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5a10,
            crate::cell_refs::model_requests::model_loader_queue_animations(
                e,
                crate::word_as(loader),
                crate::word_as(animation_data),
                crate::word_as(priority),
                crate::word_as(this),
                crate::word_as(reference),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words loader, animation_data, priority, this, reference, 0u32, 0u32);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_12e0, crate::cell_refs::reference_queries::queued_actor_queue_models(e, crate::word_as(this)); inline);
    });
}

// Typed from 004416c0
pub fn queued_character_background_clone(e: &mut Engine, this: Ptr) -> bool {
    const E_CONTEXT: u32 = 0x18;
    const CHARACTER_BACKGROUND_CLONE_SOURCE_LINE: u32 = 0x8e4;
    const P_REF: u32 = 0x28;
    let context = e.mem.u32(this.byte_add(E_CONTEXT).addr());
    super::queue::in_context(e, context, CHARACTER_BACKGROUND_CLONE_SOURCE_LINE, |e| {
        let cloned = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_0a90, crate::cell_refs::model_requests::queued_reference_background_clone(e, crate::word_as(this)); inline)).bool();
        if cloned
            && (engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_8710,
                crate::scripts::methods::tesscriptfunctions_get_offset_3(e, crate::word_as(this))
            ) != 0)
        {
            let node = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_8710,
                crate::scripts::methods::tesscriptfunctions_get_offset_3(e, crate::word_as(this))
            );
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            e.inline_helper().call(0x0044_1780, &args![reference, node]);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_18b0,
                crate::cell_refs::operations::modelloader_call_member_reference_query(
                    e,
                    crate::word_as(this)
                )
            );
            e.inline_helper().call(0x0044_17c0, &args![]);
        }
        cloned
    })
}

// Typed from 00441820
pub fn queued_character_finish_attach(e: &mut Engine, this: Ptr) {
    const E_CONTEXT: u32 = 0x18;
    const CHARACTER_FINISH_ATTACH_SOURCE_LINE: u32 = 0x8ff;
    let context = e.mem.u32(this.byte_add(E_CONTEXT).addr());
    super::queue::in_context(e, context, CHARACTER_FINISH_ATTACH_SOURCE_LINE, |e| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this))
        );
        if engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_8710,
            crate::scripts::methods::tesscriptfunctions_get_offset_3(e, crate::word_as(this))
        ) == 0
        {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_18b0,
                crate::cell_refs::operations::modelloader_call_member_reference_query(
                    e,
                    crate::word_as(this)
                )
            );
        }
    });
}

// Typed from 004419a0
pub fn queued_creature_queue_models(e: &mut Engine, this: Ptr) {
    const E_CONTEXT: u32 = 0x18;
    const CREATURE_QUEUE_MODELS_SOURCE_LINE: u32 = 0x925;
    const P_REF: u32 = 0x28;
    const FIELD_DC: u32 = 0xdc;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let context = e.mem.u32(this.byte_add(E_CONTEXT).addr());
    super::queue::in_context(e, context, CREATURE_QUEUE_MODELS_SOURCE_LINE, |e| {
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let base_form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let mut flag = 1u32;
        let package = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(reference))
        );
        if (package != 0)
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1b00,
                crate::cell_refs::fields::modelloader_test_bit_21_at_1c(
                    e,
                    crate::word_as(Ptr::<()>::new(package))
                )
            )
        {
            flag = 0;
        }
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_1590,
            crate::forms::actor_base::should_run_init_default_worn(
                e,
                crate::word_as(base_form),
                crate::word_as(reference)
            )
        ) {
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_a0a0,
                crate::forms::methods::tes_creature_init_worn(
                    e,
                    crate::word_as(base_form),
                    crate::word_as(reference)
                )
            );
        } else {
            let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_9e00,
                crate::forms::creature::init_default_worn(
                    e,
                    crate::word_as(base_form),
                    crate::word_as(reference),
                    crate::word_as(1u32),
                    crate::word_as(flag),
                    crate::word_as(0u32)
                )
            );
        }
        let animation_data = if base_form != 0 {
            base_form + FIELD_DC
        } else {
            0u32
        };
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let priority = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5a10,
            crate::cell_refs::model_requests::model_loader_queue_animations(
                e,
                crate::word_as(loader),
                crate::word_as(animation_data),
                crate::word_as(priority),
                crate::word_as(this),
                crate::word_as(reference),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        ; words loader, animation_data, priority, this, reference, 1u32, 0u32);
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let priority = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_57d0,
            crate::cell_refs::reference_updates::model_loader_queue_creature_parts(
                e,
                crate::word_as(loader),
                crate::word_as(animation_data),
                crate::word_as(priority),
                crate::word_as(this),
                crate::word_as(reference)
            )
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_12e0, crate::cell_refs::reference_queries::queued_actor_queue_models(e, crate::word_as(this)); inline);
    });
}

// Typed from 00441ba0
pub fn queued_player_queue_models(e: &mut Engine, this: Ptr) {
    const E_CONTEXT: u32 = 0x18;
    const PLAYER_QUEUE_MODELS_SOURCE_LINE: u32 = 0x94e;
    const SPECIAL_REFERENCE: u32 = 0x011d_ea3c;
    let context = e.mem.u32(this.byte_add(E_CONTEXT).addr());
    super::queue::in_context(e, context, PLAYER_QUEUE_MODELS_SOURCE_LINE, |e| {
        let priority = u32::from(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, crate::word_as(this)); inline)).u8());
        let player = e.mem.u32(SPECIAL_REFERENCE);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_f210,
            crate::ai::combat_behavior::playercharacter_invoke_scope_guard_new(
                e,
                crate::word_as(player),
                crate::word_as(priority),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1560, crate::cell_refs::reference_queries::queued_character_queue_models(e, crate::word_as(this)); inline);
    });
}

// Typed from 00443d30
#[allow(clippy::too_many_arguments)]
pub fn model_loader_queue_model(
    e: &mut Engine,
    this: Ptr,
    tes_model: Ptr,
    priority: u32,
    parent: Ptr,
    lod_fade_mult: u32,
    flag_first: u8,
    flag_second: u8,
    flag_third: u8,
) {
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3dc0, crate::cell_refs::model_requests::queue_form_model(e, crate::word_as(this), crate::word_as(tes_model), crate::word_as(holder), crate::word_as(priority), crate::word_as(parent), crate::word_as(lod_fade_mult), crate::word_as(flag_first), crate::word_as(flag_second), crate::word_as(flag_third), crate::word_as(0.0f32)); inline);
    });
}

// Typed from 00444040
#[allow(clippy::too_many_arguments)]
pub fn model_loader_queue_model_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    priority: u32,
    parent: Ptr,
    lod_fade_mult: u32,
    flag_first: u8,
    flag_second: u8,
    flag_third: u8,
) {
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_40d0, crate::cell_refs::model_requests::queue_named_model(e, crate::word_as(this), crate::word_as(name), crate::word_as(holder), crate::word_as(priority), crate::word_as(parent), crate::word_as(lod_fade_mult), crate::word_as(flag_first), crate::word_as(flag_second), crate::word_as(flag_third)); inline);
    });
}

// Typed from 004442c0
#[allow(clippy::too_many_arguments)]
pub fn modelloader_invoke_frame_bytes(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    extra: u32,
    priority: u32,
    parent: Ptr,
    lod_fade_mult: u32,
    flag_first: u8,
    flag_second: u8,
    flag_third: u8,
) {
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4350, crate::cell_refs::model_requests::queue_model_with_context(e, crate::word_as(this), crate::word_as(name), crate::word_as(extra), crate::word_as(holder), crate::word_as(priority), crate::word_as(parent), crate::word_as(lod_fade_mult), crate::word_as(flag_first), crate::word_as(flag_second), crate::word_as(flag_third)); inline);
    });
}

// Typed from 00444540
pub fn modelloader_invoke_frame_bytes_2(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    form: Ptr,
    priority: u32,
    parent: Ptr,
    lod_mult: u32,
) {
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_45c0, crate::cell_refs::model_requests::queue_tree_model(e, crate::word_as(this), crate::word_as(reference), crate::word_as(form), crate::word_as(holder), crate::word_as(priority), crate::word_as(parent), crate::word_as(lod_mult)); inline);
    });
}

// Typed from 00444d40
pub fn modelloader_invoke_frame_bytes_3(
    e: &mut Engine,
    this: Ptr,
    form: Ptr,
    priority: u32,
    parent: Ptr,
    reference: Ptr,
) {
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4dc0, crate::cell_refs::reference_queries::ni_pointer_invoke_loader_get_tes_model(e, crate::word_as(this), crate::word_as(form), crate::word_as(holder), crate::word_as(priority), crate::word_as(parent), crate::word_as(reference)); inline);
    });
}

// Typed from 00444dc0
pub fn ni_pointer_invoke_loader_get_tes_model(
    e: &mut Engine,
    this: Ptr,
    form: Ptr,
    out: Ptr,
    priority: u32,
    parent: Ptr,
    reference: Ptr,
) {
    const VALUE: u32 = 6;
    const VISUAL_DISTANCE_LIMIT: u32 = 0x0101_6970;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let model = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6a60,
        crate::cell_refs::components::modelloader_query_reference_get_tes_model(
            e,
            crate::word_as(this),
            crate::word_as(form),
            crate::word_as(reference)
        )
    )
    .addr();
    let mut lod_mult = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_c6b0,
        crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(form))
    );
    if (!reference.is_null())
        && (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0056_4e60,
            crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(reference))
        ) || (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4ed0,
            crate::cell_refs::methods::modelloader_query_reference_process_slot(
                e,
                crate::word_as(reference)
            )
        ) != 0))
    {
        lod_mult = VALUE;
    }
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        let mut distance = 0.0f32;
        if (!reference.is_null())
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0056_4f00,
                crate::forms::fallout_shared::extra_flag_2(e, crate::word_as(reference))
            )
        {
            distance = e.mem.f32(VISUAL_DISTANCE_LIMIT);
        }
        let loader = Ptr::<()>::new(e.mem.u32(MODEL_LOADER));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3dc0, crate::cell_refs::model_requests::queue_form_model(e, crate::word_as(loader), crate::word_as(Ptr::<()>::new(model)), crate::word_as(holder), crate::word_as(priority), crate::word_as(parent), crate::word_as(lod_mult), crate::word_as(1u8), crate::word_as(0u8), crate::word_as(0u8), crate::word_as(distance)); inline);
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0092_c820,
            crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder))
        );
    });
}

// Typed from 00445430
pub fn model_loader_cancel_replacement_kf_list(e: &mut Engine, this: Ptr, animation: u32) {
    const P_QUEUED_REPLACEMENT_KF_LIST_MAP: u32 = 0x14;
    let map = Ptr::<()>::new(
        e.mem
            .u32(this.byte_add(P_QUEUED_REPLACEMENT_KF_LIST_MAP).addr()),
    );
    component_cancel_mapped_task(e, map, animation);
}

// Typed from 004454d0
pub fn modelloader_invoke_p_queued_anim_idle_map(e: &mut Engine, this: Ptr, idle: u32) {
    const P_QUEUED_ANIM_IDLE_MAP: u32 = 0x10;
    let map = Ptr::<()>::new(e.mem.u32(this.byte_add(P_QUEUED_ANIM_IDLE_MAP).addr()));
    component_cancel_mapped_task(e, map, idle);
}

// Typed from 00445570
pub fn model_loader_cancel_reference(e: &mut Engine, this: Ptr, reference: Ptr) {
    const P_QUEUED_REFERENCES_MAP: u32 = 8;
    const TASK_QUEUE: u32 = 0x0120_2d98;
    const P_REFERENCES_TO_QUEUE_MAP: u32 = 0xc;
    const SLOT: u32 = 0x14;
    const P_QUEUED_HELMET_MAP: u32 = 0x18;
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        let queued_map = Ptr::<()>::new(e.mem.u32(this.byte_add(P_QUEUED_REFERENCES_MAP).addr()));
        if component_map_find(e, queued_map, reference.addr(), holder) {
            let task = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, holder)
            );
            let manager = e.mem.u32(TASK_QUEUE);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_ac40,
                crate::cell_refs::queue::cancel_task(
                    e,
                    crate::word_as(manager),
                    crate::word_as(task),
                    0
                )
            );
            let later_map =
                Ptr::<()>::new(e.mem.u32(this.byte_add(P_REFERENCES_TO_QUEUE_MAP).addr()));
            e.vcall(later_map.addr(), SLOT, &args![reference]);
        }
        let helmet_map = Ptr::<()>::new(e.mem.u32(this.byte_add(P_QUEUED_HELMET_MAP).addr()));
        component_cancel_mapped_task(e, helmet_map, reference.addr());
    });
}

// Typed from 00445670
pub fn model_loader_cancel_references_for_cell(e: &mut Engine, this: Ptr, cell: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    const FRAME_BYTES_2: u32 = 4;
    const P_QUEUED_REFERENCES_MAP: u32 = 8;
    if cell.is_null()
        || (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_3fc0,
            crate::forms::run_005e::impact_set_id(e, crate::word_as(cell))
        ) == 0)
    {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, iterator| {
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cc10, crate::cell_refs::components::modelloader_construct_4(e, crate::word_as(iterator)));
while !engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_bde0, crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))) {
e.with_stack(FRAME_BYTES_2, |e, reference| {
e.mem.set_u32(reference.addr(), 0);
super::queue::with_task_pointer(e, 0u32, |e, holder| {
let queued_map = Ptr::<()>::new(e.mem.u32(this.byte_add(P_QUEUED_REFERENCES_MAP).addr()));
let found = engine_core::typed_call!(crate::lockfree::FAMILY, 0x0090_6570, crate::lockfree::map::iterate_lip_task_map(e, crate::word_as(queued_map), crate::word_as(iterator), crate::word_as(reference), crate::word_as(holder), 1u8); words queued_map, iterator, reference, holder, 1u32);
if found {
let found_reference = e.mem.u32(reference.addr());
if engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(found_reference))) == cell.addr() {
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_5570, crate::cell_refs::reference_queries::model_loader_cancel_reference(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(found_reference))); inline);
}
}
});
});
};
engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_99c0, crate::lockfree::instances::reference_iterator_drop(e, crate::word_as(iterator)));
});
}

// Typed from 00445750
pub fn model_loader_has_queued_reference(e: &mut Engine, this: Ptr, reference: Ptr) -> u8 {
    const QUEUED_REFERENCES: u32 = 8;
    const FIND: u32 = 8;
    super::queue::with_task_pointer(e, 0u32, |e, holder| {
        let queued_map = Ptr::<()>::new(e.mem.u32(this.byte_add(QUEUED_REFERENCES).addr()));
        e.vcall(queued_map.addr(), FIND, &args![reference.addr(), holder])
            .u8()
    })
}

// Typed from 00448420
pub fn modelloader_invoke_task_manager_before_cancel(e: &mut Engine, this: Ptr) {
    const TASK_MANAGER: u32 = 0x0120_2d98;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x54;
    let manager = e.mem.u32(TASK_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e310,
        crate::io_tasks::fn_00c3e310(e, crate::word_as(manager))
    );
    e.with_stack(FRAME_BYTES, |e, first| {
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cc10, crate::cell_refs::components::modelloader_construct_4(e, crate::word_as(first)));
let map = e.mem.u32(this.addr() + FIELD_8);
component_cancel_tasks_in_map(e, map, first);
let cleared = e.mem.u32(this.addr() + FIELD_C);
engine_core::typed_call!(crate::lockfree::FAMILY, 0x0052_8e40, crate::lockfree::map::clear_counted(e, crate::word_as(cleared), 0u8); words cleared, 0u32);
e.with_stack(FRAME_BYTES, |e, second| {
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cc50, crate::cell_refs::components::modelloader_construct_5(e, crate::word_as(second)));
let map = e.mem.u32(this.addr() + FIELD_10);
component_cancel_tasks_in_map(e, map, second);
e.with_stack(FRAME_BYTES, |e, third| {
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cc90, crate::cell_refs::components::modelloader_construct_6(e, crate::word_as(third)));
let map = e.mem.u32(this.addr() + FIELD_18);
component_cancel_tasks_in_map(e, map, third);
let manager = e.mem.u32(TASK_MANAGER);
e.vcall(manager, SLOT, &args![]);
let manager = e.mem.u32(TASK_MANAGER);
engine_core::typed_call!(crate::io_tasks::FAMILY, 0x00c3_e340, crate::io_tasks::fn_00c3e340(e,crate::word_as(manager)));
engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_9a00, crate::lockfree::instances::map_18_iterator_drop(e, crate::word_as(third)));
});
engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_99e0, crate::lockfree::instances::anim_idle_iterator_drop(e, crate::word_as(second)));
});
engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_99c0, crate::lockfree::instances::reference_iterator_drop(e, crate::word_as(first)));
});
}

// Typed from 0049f270
pub fn ni_point3_array_insert(e: &mut Engine, this: Ptr, index: u32, point: Ptr) {
    const STEP: u32 = 8;
    const FIELD_4: u32 = 4;
    const STEP_2: u32 = 4;
    const STRIDE: u32 = 0xc;
    const STEP_3: u32 = 0xc;
    const FIELD_0: u32 = 0;
    const FIELD_8: u32 = 8;
    let size = e.mem.u32(this.addr().wrapping_add(STEP));
    if index == size {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0049_f210,
            crate::pathing::pathfind_array_entries::parent_space_node_add(
                e,
                crate::word_as(this),
                crate::word_as(point)
            )
        );
        return;
    }
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, crate::word_as(this))
    ) {
        let growth = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x009a_3910,
            crate::scene::helpers::array_next_capacity(e, crate::word_as(this))
        );
        let new_buffer = e.vcall(this.addr(), FIELD_4, &args![growth]).u32();
        let old_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_c6e0,
            crate::pathing::arrays::move_dc6e0(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer),
                crate::word_as(old_buffer),
                crate::word_as(index)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_f8f0,
            crate::forms::file_records::construct(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(1u32)
            )
        );
        let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        let trailing_count = current_size.wrapping_sub(index);
        let old_tail = current_buffer.wrapping_add(index.wrapping_mul(STRIDE));
        let new_tail = new_buffer.wrapping_add(index.wrapping_mul(STRIDE).wrapping_add(STEP_3));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_c6e0,
            crate::pathing::arrays::move_dc6e0(
                e,
                crate::word_as(this),
                crate::word_as(new_tail),
                crate::word_as(old_tail),
                crate::word_as(trailing_count)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(this.addr().wrapping_add(STEP_2), new_buffer);
        e.mem.set_u32(this.addr().wrapping_add(STEP_3), growth);
    } else {
        let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        let tail = current_buffer.wrapping_add(index.wrapping_mul(STRIDE));
        let trailing_count = current_size.wrapping_sub(index);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_c6e0,
            crate::pathing::arrays::move_dc6e0(
                e,
                crate::word_as(this),
                crate::word_as(tail.wrapping_add(STEP_3)),
                crate::word_as(tail),
                crate::word_as(trailing_count)
            )
        );
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_f8f0,
            crate::forms::file_records::construct(
                e,
                crate::word_as(this),
                crate::word_as(current_buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(1u32)
            )
        );
    }
    let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
    e.mem
        .set_u32(this.addr().wrapping_add(STEP), current_size.wrapping_add(1));
    let destination = e
        .mem
        .u32(this.addr().wrapping_add(STEP_2))
        .wrapping_add(index.wrapping_mul(STRIDE));
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let word = e.mem.u32(point.addr().wrapping_add(offset));
        e.mem.set_u32(destination.wrapping_add(offset), word);
    }
}

// Typed from 0049f3c0
pub fn bgsautowater_update_step(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    count: u32,
    allow_relocation: u8,
) {
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    const STRIDE: u32 = 0xc;
    const STEP_3: u32 = 0xc;
    if count >= e.mem.u32(this.addr().wrapping_add(STEP)) {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), crate::word_as(allow_relocation)); words this, allow_relocation);
        return;
    }
    let capacity = (allow_relocation != 0)
        && engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_3170,
            crate::pathing::search::smoother_array_should_shrink(e, crate::word_as(this))
        );
    if capacity {
        let growth = engine_core::typed_call!(
            crate::misc_arrays::FAMILY,
            0x0086_9600,
            crate::misc_arrays::arrays::fn_00869600(e, crate::word_as(this))
        );
        let new_buffer = e.vcall(this.addr(), STEP_2, &args![growth]).u32();
        let old_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_c6e0,
            crate::pathing::arrays::move_dc6e0(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer),
                crate::word_as(old_buffer),
                crate::word_as(index)
            )
        );
        let buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(count)
            )
        );
        let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        let destination = new_buffer.wrapping_add(index.wrapping_mul(STRIDE));
        let source = current_buffer
            .wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(count.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_c6e0,
            crate::pathing::arrays::move_dc6e0(
                e,
                crate::word_as(this),
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(current_size.wrapping_sub(count))
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(this.addr().wrapping_add(STEP_2), new_buffer);
        e.mem.set_u32(this.addr().wrapping_add(STEP_3), growth);
    } else {
        let buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(count)
            )
        );
        let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        let destination = current_buffer.wrapping_add(index.wrapping_mul(STRIDE));
        let source = destination.wrapping_add(count.wrapping_mul(STRIDE));
        let trailing_count = current_size.wrapping_sub(index).wrapping_sub(count);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_c6e0,
            crate::pathing::arrays::move_dc6e0(
                e,
                crate::word_as(this),
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(trailing_count)
            )
        );
    }
    let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
    e.mem.set_u32(
        this.addr().wrapping_add(STEP),
        current_size.wrapping_sub(count),
    );
}

// Typed from 0049f690
pub fn bgsautowater_update_array_set_size(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    const STRIDE: u32 = 0x10;
    const STEP_3: u32 = 0x10;
    const STEP_4: u32 = 0xc;
    let size = e.mem.u32(this.addr().wrapping_add(STEP));
    if index == size {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_faa0,
            crate::cell_refs::methods::bgsautowater_query_array_set_size(
                e,
                crate::word_as(this),
                crate::word_as(value)
            )
        );
        return;
    }
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, crate::word_as(this))
    ) {
        let growth = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x009a_3910,
            crate::scene::helpers::array_next_capacity(e, crate::word_as(this))
        );
        let new_buffer = e.vcall(this.addr(), STEP_2, &args![growth]).u32();
        let old_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_8bd0,
            crate::pathing::arrays::move_8bd0(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer),
                crate::word_as(old_buffer),
                crate::word_as(index)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_fb50,
            crate::forms::file_records::invoke_placement_new_2(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(1u32)
            )
        );
        let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_8bd0,
            crate::pathing::arrays::move_8bd0(
                e,
                crate::word_as(this),
                crate::word_as(
                    new_buffer
                        .wrapping_add(index.wrapping_mul(STRIDE))
                        .wrapping_add(STEP_3)
                ),
                crate::word_as(current_buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(current_size.wrapping_sub(index))
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(this.addr().wrapping_add(STEP_2), new_buffer);
        e.mem.set_u32(this.addr().wrapping_add(STEP_4), growth);
    } else {
        let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        let tail = current_buffer.wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006c_8bd0,
            crate::pathing::arrays::move_8bd0(
                e,
                crate::word_as(this),
                crate::word_as(tail.wrapping_add(STEP_3)),
                crate::word_as(tail),
                crate::word_as(current_size.wrapping_sub(index))
            )
        );
        let current_buffer = e.mem.u32(this.addr().wrapping_add(STEP_2));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_fb50,
            crate::forms::file_records::invoke_placement_new_2(
                e,
                crate::word_as(this),
                crate::word_as(current_buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(1u32)
            )
        );
    }
    let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
    e.mem
        .set_u32(this.addr().wrapping_add(STEP), current_size.wrapping_add(1));
    let destination = e
        .mem
        .u32(this.addr().wrapping_add(STEP_2))
        .wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_f8b0,
        crate::forms::file_records::initialize_offset(
            e,
            crate::word_as(destination),
            crate::word_as(value)
        )
    );
}

// Typed from 0049fbf0
pub fn bgsautowater_update_array_set_size_2(e: &mut Engine, this: Ptr, capacity: u32, size: u32) {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr().wrapping_add(STEP), 0);
    e.mem.set_u32(this.addr().wrapping_add(STEP_2), 0);
    e.mem.set_u32(this.addr().wrapping_add(STEP_3), 0);
    let capacity = capacity.max(size);
    if capacity != 0 {
        let buffer = e.vcall(this.addr(), FIELD_4, &args![capacity]).u32();
        e.mem.set_u32(this.addr().wrapping_add(STEP), buffer);
        e.mem.set_u32(this.addr().wrapping_add(STEP_3), capacity);
    }
    if size != 0 {
        let buffer = e.mem.u32(this.addr().wrapping_add(STEP));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0049_fb50,
            crate::forms::file_records::invoke_placement_new_2(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this.addr().wrapping_add(STEP_2), size);
    }
}

// Typed from 004a2c20
pub fn bgsdecalmanager_get_worldspace(e: &mut Engine, object: u32) -> bool {
    const LIMIT: i32 = 0xc;
    if object == 0 {
        return false;
    }
    let worldspace = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(object))
    ))
    .i32();
    (1..=LIMIT).contains(&worldspace)
}

// Typed from 004a5250
pub fn bgsprimitive_initialize_offset(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(other.addr() + FIELD_C));
    set_bound_sphere(e, this, other, f32::from_bits(value));
    this
}

// Typed from 004a5300
pub fn bgs_primitive_plane_build(e: &mut Engine, this: Ptr) {
    const PLANE_NAME: u32 = 0x0101_e77c;
    component_build_node(e, this, PLANE_NAME);
}

// Typed from 004a63f0
pub fn bgsprimitive_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const BOX_NAME: u32 = 0x0101_e8dc;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_2C)
    )) == 0
    {
        component_build_node(e, this, BOX_NAME);
    }
}

// Typed from 004a6d90
pub fn bgs_primitive_plane_is_inside(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    const AXES: u32 = 3;
    const FLOAT_BYTES: u32 = 4;
    const HALF_EXTENTS: u32 = 0x18;
    for axis in 0..AXES {
        let offset = axis * FLOAT_BYTES;
        let low = -engine_core::x87::x87_m32(e.mem.u32(this.addr() + HALF_EXTENTS + offset));
        let value = engine_core::x87::x87_m32(e.mem.u32(point.addr() + offset));
        if value < low {
            return false;
        }
    }
    // The upper comparisons load the point before the extent.
    for axis in 0..AXES {
        let offset = axis * FLOAT_BYTES;
        let value = engine_core::x87::x87_m32(e.mem.u32(point.addr() + offset));
        let high = engine_core::x87::x87_m32(e.mem.u32(this.addr() + HALF_EXTENTS + offset));
        if high < value {
            return false;
        }
    }
    true
}

// Typed from 004aae70
pub fn biped_anim_remove_all_parts(e: &mut Engine, this: Ptr) {
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const PART_LOCK: u32 = 0x011c_5cf0;
    const SLOT_COUNT: u32 = 0x14;
    let loader = e.mem.u32(MODEL_LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_aef0,
        crate::cell_refs::lifecycle::model_loader_invoke(e, crate::word_as(Ptr::<()>::new(loader)))
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(PART_LOCK), 0u32)
    );
    for slot in 0..SLOT_COUNT {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_aff0, crate::cell_refs::operations::bipedanim_invoke_objects_offset(e, crate::word_as(this), crate::word_as(slot), crate::word_as(1u8), crate::word_as(Ptr::<()>::NULL)); words this, slot, 1u8, Ptr::<()>::NULL);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_b020, crate::cell_refs::operations::bipedanim_update_must_defer(e, crate::word_as(this), crate::word_as(components::component_buffered(this, slot)), crate::word_as(1u8), crate::word_as(Ptr::<()>::NULL)); words this, components::component_buffered(this, slot), 1u8, Ptr::<()>::NULL);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(PART_LOCK))
    );
    let loader = e.mem.u32(MODEL_LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_af10,
        crate::cell_refs::lifecycle::model_loader_invoke_2(
            e,
            crate::word_as(Ptr::<()>::new(loader))
        )
    );
}

// Typed from 004ab5b0
pub fn biped_anim_remove_biped_weapon(e: &mut Engine, this: Ptr) {
    const WEAPON_SLOT: u32 = 5;
    const ARGUMENT: u32 = 7;
    const P_PART_CLONE: u32 = 8;
    const SLOT_COUNT: u32 = 0x14;
    const M_P_REQUESTER: u32 = 0x2b0;
    const SLOT: u32 = 0x100;
    const BACKPACK_NAME: u32 = 0x0101_f5cc;
    const SLOT_2: u32 = 0xe8;
    let weapon_form = Ptr::<()>::new(
        e.mem
            .u32(components::component_object(this, WEAPON_SLOT).addr()),
    );
    if (!weapon_form.is_null())
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b730,
            crate::cell_refs::fields::bipedanim_test_bit_4_at_100(e, crate::word_as(weapon_form))
        )
    {
        let clone = Ptr::<()>::new(
            e.mem.u32(
                components::component_object(this, ARGUMENT)
                    .byte_add(P_PART_CLONE)
                    .addr(),
            ),
        );
        if !clone.is_null() {
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(clone), 0u8); words clone, 0u32);
        }
    }
    let buffered_form = Ptr::<()>::new(
        e.mem
            .u32(components::component_buffered(this, WEAPON_SLOT).addr()),
    );
    if !buffered_form.is_null() {
        for slot in 0..SLOT_COUNT {
            if (Ptr::<()>::new(e.mem.u32(components::component_buffered(this, slot).addr())))
                == buffered_form
            {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_b020, crate::cell_refs::operations::bipedanim_update_must_defer(e, crate::word_as(this), crate::word_as(components::component_buffered(this, slot)), crate::word_as(1u8), crate::word_as(Ptr::<()>::NULL)); words this, components::component_buffered(this, slot), 1u8, Ptr::<()>::NULL);
            }
        }
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_aff0, crate::cell_refs::operations::bipedanim_invoke_objects_offset(e, crate::word_as(this), crate::word_as(WEAPON_SLOT), crate::word_as(1u8), crate::word_as(Ptr::<()>::NULL)); words this, WEAPON_SLOT, 1u8, Ptr::<()>::NULL);
    let requester = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_REQUESTER).addr()));
    if e.vcall(requester.addr(), SLOT, &args![]).bool() {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, requester)
        );
        component_reload_targets_unless_blocked(e, this, requester, process, 0);
        let root = Ptr::<()>::new(e.mem.u32(this.addr()));
        let backpack = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(Ptr::<()>::new(BACKPACK_NAME))
            )
        ))
        .ptr::<()>();
        if !backpack.is_null() {
            let parent = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(backpack))
            );
            e.vcall(parent, SLOT_2, &args![backpack]);
        }
    }
}

// Typed from 004d5930
pub fn test_combine(e: &mut Engine, this: Ptr, target: u32, blend: f32) -> bool {
    const ARGUMENT: u32 = 0x0101_df44;
    const SLOT: u32 = 0xb8;
    const FRAME_BYTES: u32 = 0x88;
    const FIELD_48: u32 = 0x48;
    const PP_PHONEMES: u32 = 8;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0x40;
    const PP_MODIFIERS: u32 = 0xc;
    const ARGUMENT_3: u32 = 0x44;
    const FRAME_TIME_FLOAT: u32 = 0x0102_09a0;
    const SLOT_2: u32 = 0xec;
    const SLOT_3: u32 = 0xf0;
    const ZERO: u32 = 0x0101_2060;
    const SLOT_4: u32 = 0xf4;
    const ARGUMENT_4: u32 = 2;
    if target == 0 {
        return false;
    }
    let start = e.inline_helper().call(0x004d_5a90, &args![this]).f32();
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(ARGUMENT));
    let start_bits = engine_core::x87::x87_quiet_bits(start.to_bits());
    let r = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(first), crate::word_as(start_bits)); registers first, start_bits).f64();
    let value = crate::native::to_float(r).to_bits();
    e.vcall(target, SLOT, &args![value, 0u32, 1u32, 1u32, 1u32, 0u32]);
    e.with_stack(FRAME_BYTES, |e, frame| {
        let modifiers = frame.addr();
        let phonemes = frame.addr() + FIELD_48;
        let mut index = 0u32;
        while index < e.mem.u32(this.addr()) {
            let rows = e.mem.u32(this.byte_add(PP_PHONEMES).addr());
            let row = e.mem.u32(rows.wrapping_add(index * STEP));
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(phonemes),
                    crate::word_as(row),
                    crate::word_as(ARGUMENT_2)
                )
            );
            let rows = e.mem.u32(this.byte_add(PP_MODIFIERS).addr());
            let row = e.mem.u32(rows.wrapping_add(index * STEP));
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(modifiers),
                    crate::word_as(row),
                    crate::word_as(ARGUMENT_3)
                )
            );
            let step = engine_core::x87::x87_quiet_bits(e.mem.u32(FRAME_TIME_FLOAT));
            e.vcall(target, SLOT_2, &args![phonemes, step]);
            let step = engine_core::x87::x87_quiet_bits(e.mem.u32(FRAME_TIME_FLOAT));
            e.vcall(target, SLOT_3, &args![modifiers, step]);
            index = index.wrapping_add(1);
        }
    });
    let zero = e.mem.f64(ZERO);
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        blend.to_bits(),
    ))) > zero
    {
        let bits = engine_core::x87::x87_quiet_bits(blend.to_bits());
        e.vcall(target, SLOT_4, &args![0u32, bits, 1u32]);
        e.vcall(target, SLOT_4, &args![ARGUMENT_4, bits, 1u32]);
    }
    true
}

// Typed from 004dc160
pub fn renderer_query_adapter_hal_info_offset(e: &mut Engine, this: Ptr, selector: u32) -> Ptr {
    const ADAPTER_HAL_INFO_OFFSET: u32 = 0x460;
    const ADAPTER_REF_INFO_OFFSET: u32 = 0x464;
    let offset = if selector == 1 {
        ADAPTER_HAL_INFO_OFFSET
    } else {
        ADAPTER_REF_INFO_OFFSET
    };
    let info = Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(offset)));
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c1c0,
        crate::cell_refs::fields::renderer_read_u32_at_4(e, crate::word_as(info))
    ) {
        info
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 004e5c80
pub fn tes_water_system_add_tes_object_to_water_group(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    object: u32,
    height: f32,
) {
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 2;
    const SLOT: u32 = 0xc;
    if (reference == 0)
        && (engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(object))
        ) == 0)
    {
        return;
    }
    let group = e
        .inline_helper()
        .call(0x004e_59f0, &args![this, reference, object, height])
        .u32();
    if group == 0 {
        return;
    }
    let objects = group + FIELD_30;
    let mut cursor = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, objects)
    );
    let mut already_in = false;
    while (cursor != 0) && (!already_in) {
        let next = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(objects),
                crate::word_as(cursor)
            )
        );
        let slot = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(objects),
                crate::word_as(cursor)
            )
        );
        if e.mem.u32(slot) == object {
            already_in = true;
        }
        cursor = next;
    }
    if already_in {
        return;
    }
    if component_reference_is_actor(e, object) {
        let actors = group + FIELD_3C;
        let found = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), object);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0049_c680,
                crate::dispatch::refs::list_find(
                    e,
                    crate::word_as(actors),
                    crate::word_as(slot),
                    0u32
                )
            )
        });
        if found == 0 {
            component_list_add_head(e, actors, object);
        }
    } else {
        component_list_add_head(e, objects, object);
    }
    if (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_2370,
        crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(object))
    ) && (components::component_reference_node(e, object) != 0))
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_23e0,
            crate::game_update::tes_cells::reference_has_flags(
                e,
                crate::word_as(object),
                crate::word_as(ARGUMENT)
            )
        )
    {
        let node = components::component_reference_node(e, object);
        let as_node = e.vcall(node, SLOT, &args![]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8170,
            crate::cell_refs::scene_effects::tes_object_refr_remove_master_particle_addon_nodes(
                e,
                crate::word_as(as_node)
            )
        );
    }
}

// Typed from 004ed290
pub fn tes_water_system_initialize_grey_texture(e: &mut Engine, _unused_0: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x1d;
    const RECORD: u32 = 0x0102_301c;
    const SCOPE_LINE_GREY_TEXTURE: u32 = 0x138a;
    const FRAME_BYTES_2: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT_2: u32 = 8;
    const SLOT: u32 = 0xb4;
    const GREY_VALUE: u32 = 0x0101_6248;
    const SLOT_2: u32 = 0xac;
    const ARGUMENT_3: u32 = 7;
    let mut texture = 0u32;
    e.with_stack(FRAME_BYTES, |e, guard_cell| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard_cell), crate::word_as(ARGUMENT), 1u8, crate::word_as(RECORD), crate::word_as(SCOPE_LINE_GREY_TEXTURE)); words guard_cell, ARGUMENT, 1u32, RECORD, SCOPE_LINE_GREY_TEXTURE);
e.with_stack(FRAME_BYTES_2, |e, colors| {
let original = colors.addr();
let grey = original + FIELD_10;
engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_4430, crate::extra_data::records::color_new(e, crate::word_as(original), 0.0f32, 0.0f32, 0.0f32, 0.0f32));
texture = component_create_rendered_texture(e, ARGUMENT_2);
let renderer = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0e90, crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e));
e.vcall(renderer, SLOT, &args![original]);
let renderer = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0e90, crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e));
let half = e.mem.f32(GREY_VALUE);
let color = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_4430, crate::extra_data::records::color_new(e, crate::word_as(grey), crate::word_as(half), crate::word_as(half), crate::word_as(half), crate::word_as(half)));
e.vcall(renderer, SLOT_2, &args![color]);
let stopped = engine_core::typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(texture)));
engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_b8d0, crate::shader::render_targets::begin_default(e, crate::word_as(ARGUMENT_3), crate::word_as(stopped)));
engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_b790, crate::shader::render_targets::leave_mode(e));
component_restore_clear_color(e, original);
});
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard_cell)));
});
    texture
}

// Typed from 0052a150
pub fn dof_trigger(
    e: &mut Engine,
    distance: f32,
    range: f32,
    mode: u32,
    strength: f32,
    mask_constant: f32,
    duration: f32,
) -> Ptr {
    const ARGUMENT: u32 = 0x30;
    const NOT_STARTED: u32 = 0x0102_d270;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let instance = if memory != 0 {
        let not_started = component_quiet(e.mem.f32(NOT_STARTED));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_9fb0, crate::cell_refs::scene_effects::construct_depth_of_field(e, crate::word_as(Ptr::<()>::new(memory)), crate::word_as(strength), crate::word_as(not_started), crate::word_as(mode), crate::word_as(distance), crate::word_as(range), crate::word_as(mask_constant), crate::word_as(Ptr::<()>::NULL), crate::word_as(duration)); inline))
            .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    component_add_to_list(e, instance);
    instance
}

// Typed from 0052a440
#[allow(clippy::too_many_arguments)]
pub fn rb_trigger(
    e: &mut Engine,
    strength: f32,
    rampup: f32,
    start: f32,
    rampdown: f32,
    down_start: f32,
    center: Ptr,
    duration: f32,
) -> Ptr {
    const ARGUMENT: u32 = 0x38;
    const NOT_STARTED: u32 = 0x0102_d270;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let instance = if memory != 0 {
        let not_started = component_quiet(e.mem.f32(NOT_STARTED));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_a290, crate::cell_refs::scene_effects::construct_radial_blur(e, crate::word_as(Ptr::<()>::new(memory)), crate::word_as(strength), crate::word_as(not_started), crate::word_as(Ptr::<()>::NULL), crate::word_as(duration), crate::word_as(rampup), crate::word_as(start), crate::word_as(rampdown), crate::word_as(down_start), crate::word_as(center)); inline))
            .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    component_add_to_list(e, instance);
    instance
}

// Typed from 0052a780
#[allow(clippy::too_many_arguments)]
pub fn drb_trigger(
    e: &mut Engine,
    distance: f32,
    range: f32,
    mode: u32,
    strength: f32,
    rampup: f32,
    start: f32,
    rampdown: f32,
    down_start: f32,
    center: Ptr,
    duration: f32,
) -> Ptr {
    const ARGUMENT: u32 = 0x44;
    const NOT_STARTED: u32 = 0x0102_d270;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let instance = if memory != 0 {
        let not_started = component_quiet(e.mem.f32(NOT_STARTED));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_a590, crate::cell_refs::scene_effects::construct_depth_radial_blur(e, crate::word_as(Ptr::<()>::new(memory)), crate::word_as(strength), crate::word_as(not_started), crate::word_as(Ptr::<()>::NULL), crate::word_as(duration), crate::word_as(mode), crate::word_as(distance), crate::word_as(range), crate::word_as(rampup), crate::word_as(start), crate::word_as(rampdown), crate::word_as(down_start), crate::word_as(center)); inline))
            .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    component_add_to_list(e, instance);
    instance
}

// Typed from 0053a5a0
pub fn tesland_get_p_loaded_data(e: &mut Engine, this: Ptr, quadrant: u8) -> u32 {
    const P_LOADED_DATA: u32 = 0x28;
    const LIMIT: u8 = 4;
    const P_DEF_QUAD_TEXTURE: u32 = 0x20;
    const VALUE: u32 = 4;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if (quadrant < LIMIT) && (!data.is_null()) {
        return e
            .mem
            .u32((data.addr() + P_DEF_QUAD_TEXTURE) + (VALUE * u32::from(quadrant)));
    }
    0
}

// Typed from 0053a700
pub fn tesland_get_p_loaded_data_2(e: &mut Engine, this: Ptr, quadrant: u8, layer: u16) -> u32 {
    const P_LOADED_DATA: u32 = 0x28;
    const LIMIT: u8 = 4;
    const LIMIT_2: u16 = 6;
    const VALUE: u32 = 4;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if ((quadrant < LIMIT) && (layer < LIMIT_2)) && (!data.is_null()) {
        let layers = component_layer_array(e, data, u32::from(quadrant));
        if layers != 0 {
            return e.mem.u32(layers + (VALUE * u32::from(layer)));
        }
    }
    0
}

// Typed from 0053a760
pub fn tesland_set_p_loaded_data(
    e: &mut Engine,
    this: Ptr,
    quadrant: u8,
    layer: u16,
    texture: u32,
) {
    const P_LOADED_DATA: u32 = 0x28;
    const LIMIT: u8 = 4;
    const LIMIT_2: u16 = 6;
    const VALUE: u32 = 4;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if ((quadrant < LIMIT) && (layer < LIMIT_2)) && (!data.is_null()) {
        let layers = component_layer_array(e, data, u32::from(quadrant));
        e.mem.set_u32(layers + (VALUE * u32::from(layer)), texture);
    }
}

// Typed from 00541fd0
pub fn tes_object_cell_save_edit(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    const SLOT: u32 = 0x2c;
    e.vcall(this.addr(), SLOT, &args![]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2fe0,
        crate::forms::components::tes_file_add_tes_form(
            e,
            crate::word_as(file),
            crate::word_as(this)
        )
    );
    component_start_cell_group(e, this, file);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_2040, crate::cell_refs::cell_state::tes_object_cell_save_references(e, crate::word_as(this), crate::word_as(file)); inline);
    true
}

// Typed from 00546780
pub fn tesobjectcell_invoke_node_set_flag_bits(e: &mut Engine, this: Ptr, set: u8) {
    const ARGUMENT: u32 = 0x800;
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(crate::scene::FAMILY, 0x0043_b370, crate::scene::trees::set_flag(e, crate::word_as(this), crate::word_as(set), crate::word_as(ARGUMENT)); words this, set, ARGUMENT);
    ensure_bound_sphere(e, this);
    if set != 0 {
        let bound = e.mem.u32(this.addr() + FIELD_20);
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f790,
            crate::sky::runs::store_float_at_0c(e, crate::word_as(bound), 1.0f32)
        );
    }
}

// Typed from 00546b10
pub fn tes_object_cell_set_detach_time(e: &mut Engine, this: Ptr, time: u32, keep: bool) {
    const GAME_LOADER_POINTER: u32 = 0x011d_df38;
    const SLOT: u32 = 0x4c;
    const RECORD: u32 = 0x7000_0000;
    const SLOT_2: u32 = 0x48;
    const RECORD_2: u32 = 0x4000_0000;
    const VALUE: i32 = -128;
    const LIMIT: i32 = 0x7f;
    const RECORD_3: u32 = 0x2000_0000;
    const RECORD_4: u32 = 0x1000_0000;
    let loader = e.mem.u32(GAME_LOADER_POINTER);
    if ((!engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loader))
    )) || (time == 0))
        || keep
    {
        let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_10d0,
            crate::forms::unplaced_members::member_28(e, crate::word_as(this))
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_1850,
            crate::extra_data::followers::set_detach_time(
                e,
                crate::word_as(list),
                crate::word_as(time)
            )
        );
    }
    if time == 0 {
        e.vcall(this.addr(), SLOT, &args![RECORD]);
        return;
    }
    e.vcall(this.addr(), SLOT_2, &args![RECORD_2]);
    if !components::component_is_interior(e, this) {
        let x = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, crate::word_as(this))
        );
        let y = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, crate::word_as(this))
        );
        let bit = if ((VALUE..=LIMIT).contains(&x)) && ((VALUE..=LIMIT).contains(&y)) {
            RECORD_3
        } else {
            RECORD_4
        };
        e.vcall(this.addr(), SLOT_2, &args![bit]);
    }
}

// Typed from 00547830
pub fn tes_object_cell_create_canopy_shadow_mask_for_cell(
    e: &mut Engine,
    cell: Ptr,
    texture_out: Ptr,
    rect_out: Ptr,
) -> bool {
    const RENDER_TARGET_BUSY_FLAG: u32 = 0x011f_4ac0;
    const MASK_FORMAT_WORD: u32 = 0x011a_b3c8;
    const VALUE: u32 = 0x32;
    const MASK_FORMAT_FLAG: u32 = 0x011a_b3c4;
    const FRAME_BYTES: u32 = 4;
    const CANOPY_MASK_NAME: u32 = 0x0102_edac;
    const ARGUMENT: u32 = 0x40;
    const MASK_FORMAT: u32 = 0x011a_b3cc;
    const SLOT: u32 = 0x98;
    const FIELD_4: u32 = 4;
    const FIELD_1: i32 = 1;
    e.mem.set_u32(texture_out.addr(), 0);
    if (cell.is_null() || components::component_is_interior(e, cell))
        || (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_c3f0,
            crate::forms::methods::read_global_global_pointer_slot(e)
        ) == 0)
    {
        return false;
    }
    e.mem.set_u8(RENDER_TARGET_BUSY_FLAG, 1u8);
    e.mem.set_u32(MASK_FORMAT_WORD, VALUE);
    e.mem.set_u8(MASK_FORMAT_FLAG, 0u8);
    let renderer = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let texture = e.with_stack(FRAME_BYTES, |e, name| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(CANOPY_MASK_NAME)
            )
        );
        let texture = engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a7_fc00,
            crate::nimain::rendered_texture::create(
                e,
                name.addr(),
                ARGUMENT,
                ARGUMENT,
                Ptr::new(renderer),
                Ptr::new(MASK_FORMAT),
                0,
                0,
                0
            )
        )
        .addr();
        e.mem.set_u32(texture_out.addr(), texture);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        texture
    });
    e.mem.set_u8(RENDER_TARGET_BUSY_FLAG, 0u8);
    e.mem.set_u8(MASK_FORMAT_FLAG, 1u8);
    let list = components::component_extra_list_2(e, cell);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_c490,
        crate::extra_data::cell_data::set_canopy_shadow_mask(
            e,
            crate::word_as(list),
            1u32,
            crate::word_as(e.mem.u32(texture_out.addr())),
            crate::word_as(rect_out)
        )
    );
    let rect = e.mem.u32(rect_out.addr());
    component_lock_texture_rect(e, texture, rect);
    let rect = e.mem.u32(rect_out.addr());
    let texture = e.mem.u32(texture_out.addr());
    let rows = e.vcall(texture, SLOT, &args![]).i32();
    let pitch = e.mem.i32(rect);
    let count = rows.wrapping_mul(pitch);
    let bits = e.mem.u32(rect + FIELD_4);
    let mut i = 0i32;
    while i < count {
        e.mem
            .set_u8(bits.wrapping_add(u32::from_ne_bytes(i.to_ne_bytes())), 0);
        i += FIELD_1;
    }
    true
}

// Typed from 00548740
pub fn tesobjectcell_update_cell_persistent_flag(e: &mut Engine, this: Ptr, reference: Ptr) {
    const SLOT: u32 = 0xc8;
    const SLOT_2: u32 = 0x228;
    if reference.is_null() || component_base_form(e, reference).is_null() {
        return;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_16c0,
        crate::cell_refs::cell_members::is_persistent(e, crate::word_as(this))
    ) {
        components::component_lock_enter(e, this);
        component_push_reference(e, this, reference.addr());
        components::component_lock_leave(e, this);
        let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d390,
            crate::extra_data::packages::set_persistent_cell(
                e,
                crate::word_as(list),
                crate::word_as(this)
            )
        );
        if !component_data_handler_flag(e) {
            e.vcall(this.addr(), SLOT, &args![1u32]);
        }
        return;
    }
    let previous = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    ))
    .ptr::<()>();
    if !previous.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(previous),
                crate::word_as(reference)
            )
        );
    }
    components::component_lock_enter(e, this);
    component_push_reference(e, this, reference.addr());
    e.vcall(reference.addr(), SLOT_2, &args![this]);
    components::component_lock_leave(e, this);
    if ((!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(reference))
    )) && (!engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_53d0,
        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference))
    ))) && (!component_data_handler_flag(e))
    {
        e.vcall(this.addr(), SLOT, &args![1u32]);
    }
    engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_28c0, crate::refr_3d::queries::fn_005728c0(e, crate::word_as(reference), 0u8); words reference, 0u32);
}

// Typed from 00549630
pub fn tesobjectcell_test_in_order(e: &mut Engine, this: Ptr) -> bool {
    {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_d1d0,
            crate::forms::fields::teslight_test_bit_3_at_a8(e, crate::word_as(this))
        ) {
            return false;
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_d1f0,
            crate::forms::fields::teslight_test_bit_6_at_a8(e, crate::word_as(this))
        ) {
            return false;
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_d210,
            crate::forms::fields::teslight_test_bit_7_at_a8(e, crate::word_as(this))
        ) {
            return false;
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_d230,
            crate::forms::fields::teslight_test_bit_8_at_a8(e, crate::word_as(this))
        ) {
            return false;
        }
    };
    true
}

// Typed from 0054b5b0
pub fn tes_object_cell_save_game_test(e: &mut Engine, this: Ptr) {
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const RTTI_REFERENCE: u32 = 0x0118_41cc;
    const RTTI_ACTOR_LIKE: u32 = 0x0118_46d4;
    const SAVE_TEST_CONSTANT: u32 = 0x0101_7b78;
    const SLOT: u32 = 0x460;
    const SLOT_2: u32 = 0x22c;
    const SLOT_3: u32 = 0x424;
    components::component_lock_enter(e, this);
    let mut cursor = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_04f0,
        crate::ai::fields::playercharacter_member_address_at_ac(e, crate::word_as(this))
    )
    .addr();
    while cursor != 0 {
        let item_address = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, cursor)
        );
        let current = Ptr::<()>::new(e.mem.u32(item_address));
        let player = e.mem.u32(PLAYER_POINTER);
        if (!current.is_null()) && (current.addr() != player) {
            let actor = components::component_cast_between_types(
                e,
                current,
                RTTI_REFERENCE,
                RTTI_ACTOR_LIKE,
            );
            let list = component_reference_extra_list(e, current);
            let changes = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8520,
                crate::extra_data::access::container_changes(e, crate::word_as(list))
            );
            if changes != 0 {
                let player = e.mem.u32(PLAYER_POINTER);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004c_e380,
                    crate::forms::inventorychanges::fn_004ce380(
                        e,
                        crate::word_as(changes),
                        crate::word_as(current),
                        crate::word_as(player),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(u32::MAX),
                        crate::word_as(0u32)
                    )
                );
            }
            if ((!actor.is_null())
                && (!(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_0da0,
                    engine_core::typed::leaf::form_flag_800(e, actor)
                ))))
                && (!(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_0d80,
                    engine_core::typed::leaf::form_flag_20(e, actor)
                )))
            {
                let constant = e.mem.f32(SAVE_TEST_CONSTANT);
                let player = e.mem.u32(PLAYER_POINTER);
                e.vcall(actor.addr(), SLOT, &args![player, constant]);
            }
            if ((((!actor.is_null())
                && (!engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0087_f3d0,
                    crate::ai::actor_core_values::get_essential(e, crate::word_as(actor))
                )))
                && (!(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_0da0,
                    engine_core::typed::leaf::form_flag_800(e, actor)
                ))))
                && (!(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_0d80,
                    engine_core::typed::leaf::form_flag_20(e, actor)
                ))))
                && (!e.vcall(actor.addr(), SLOT_2, &args![0u32]).bool())
            {
                let player = e.mem.u32(PLAYER_POINTER);
                e.vcall(
                    actor.addr(),
                    SLOT_3,
                    &args![player, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0089_d900,
                    crate::ai::actor_p3::actor_kill(
                        e,
                        crate::word_as(actor),
                        engine_core::Ptr::new(0),
                        0.0f32
                    )
                );
            }
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9160,
                crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(current))
            ) != 0
            {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_92a0,
                    crate::cell_refs::operations::tes_object_refr_un_lock(
                        e,
                        crate::word_as(current)
                    )
                );
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0055_5c20,
                crate::forms::local_map_seen::fn_00555c20(e)
            );
        }
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
    }
    components::component_lock_leave(e, this);
}

// Typed from 0054b830
pub fn tesobjectcell_update_reference_get_map_marker_data(e: &mut Engine, this: Ptr, list: Ptr) {
    const MARKER_FORM_224: u32 = 0x011c_a224;
    if list.is_null() {
        return;
    }
    components::component_lock_enter(e, this);
    let mut cursor = components::component_first_node(e, this);
    while cursor != 0 {
        let item = components::component_node_item_2(e, cursor);
        if ((!item.is_null())
            && (component_base_form(e, item).addr() == e.mem.u32(MARKER_FORM_224)))
            && (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9060,
                crate::cell_refs::reference_streams::tes_object_refr_get_map_marker_data(
                    e,
                    crate::word_as(item)
                )
            ) != 0)
        {
            component_push_front_value(e, list.addr(), item.addr());
        }
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
    }
    components::component_lock_leave(e, this);
}

// Typed from 0054b8c0
pub fn tesobjectcell_update_reference_get_marker_data_228(e: &mut Engine, this: Ptr, list: Ptr) {
    const MARKER_FORM_228: u32 = 0x011c_a228;
    if list.is_null() {
        return;
    }
    components::component_lock_enter(e, this);
    let mut cursor = components::component_first_node(e, this);
    while cursor != 0 {
        let item = components::component_node_item_2(e, cursor);
        if ((!item.is_null())
            && (component_base_form(e, item).addr() == e.mem.u32(MARKER_FORM_228)))
            && (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9080,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_unnamed_b(
                    e,
                    crate::word_as(item)
                )
            ) != 0)
        {
            component_push_front_value(e, list.addr(), item.addr());
        }
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
    }
    components::component_lock_leave(e, this);
}

// Typed from 0054bc10
pub fn tesobjectcell_invoke_reference_prepare_56_f700(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1d0;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_af40, crate::cell_refs::components::tesobjectcell_invoke_cell_reference_list(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
    components::component_lock_enter(e, this);
    let mut cursor = components::component_first_node(e, this);
    while cursor != 0 {
        let item = components::component_node_item_2(e, cursor);
        if !item.is_null() {
            engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_f700,
                crate::refr_3d::collision::fn_0056f700(e, crate::word_as(item))
            );
            let base = component_base_form(e, item);
            if (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_9580,
                crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
            ) && (e.vcall(item.addr(), SLOT, &args![]).u32() != 0))
                && (!engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(this))
                ))
                .ptr::<()>()
                .is_null())
            {
                let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(this))
                ))
                .ptr::<()>();
                let manager = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6170,
                    crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
                );
                engine_core::typed_call!(crate::distant_terrain::FAMILY, 0x006f_cfa0, crate::distant_terrain::terrain_manager::hide_tree(e, crate::word_as(manager), crate::word_as(item), 1u8); words manager, item, 1u32);
                let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(this))
                ))
                .ptr::<()>();
                let manager = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6170,
                    crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
                );
                engine_core::typed_call!(crate::game_update::FAMILY, 0x0092_9260, crate::game_update::cell_frame::terrain_set_flag(e, crate::word_as(manager), 1u8); words manager, 1u32);
            }
        }
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
    }
    components::component_lock_leave(e, this);
}

// Typed from 0054ca00
pub fn tes_object_cell_add_furniture_to_list(e: &mut Engine, this: Ptr, list: Ptr) {
    if list.is_null() {
        return;
    }
    components::component_lock_enter(e, this);
    let mut cursor = components::component_first_node(e, this);
    while cursor != 0 {
        let item = components::component_node_item_2(e, cursor);
        if (((!item.is_null())
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8680,
                crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(item))
            ))
            && (!(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_0d80,
                engine_core::typed::leaf::form_flag_20(e, item)
            ))))
            && (!(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_0da0,
                engine_core::typed::leaf::form_flag_800(e, item)
            )))
        {
            component_push_front_value(e, list.addr(), item.addr());
        }
        cursor = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cursor)
        );
    }
    components::component_lock_leave(e, this);
}

// Typed from 0054cd20
pub fn tesobjectcell_update_cell_fn_5576_c0(e: &mut Engine, this: Ptr) {
    const S_NUM_REFS_WITH_VISIBLE_DISTANT: u32 = 0xa8;
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x228;
    const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
    const SLOT_2: u32 = 0x10;
    const FORM_TYPE_23: u32 = 0x23;
    components::component_lock_enter(e, this);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_76c0,
        crate::cell_refs::cell_state::remove_reference_obstacles(e, crate::word_as(this))
    );
    e.mem
        .set_i16(this.byte_add(S_NUM_REFS_WITH_VISIBLE_DISTANT).addr(), 0);
    let mut cursor = components::component_first_node(e, this);
    while (cursor != 0) && (!component_node_is_end(e, cursor)) {
        let item = components::component_node_item_2(e, cursor);
        if item.addr() == e.mem.u32(PLAYER_POINTER) {
            let head = components::component_first_node(e, this);
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(head))
            );
            e.vcall(item.addr(), SLOT, &args![0u32]);
        } else {
            let mut keep = false;
            let handler = e.mem.u32(DATA_HANDLER_POINTER);
            if (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_16c0,
                crate::cell_refs::cell_members::is_persistent(e, crate::word_as(this))
            ) && (handler != 0))
                && (!(engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_26e0,
                    crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
                ) != 0))
            {
                keep = true;
            }
            if (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(item))
            ) && (!components::component_is_interior(e, this)))
                && (!keep)
            {
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_16c0,
                    crate::cell_refs::cell_members::is_persistent(e, crate::word_as(this))
                ) {
                    e.vcall(item.addr(), SLOT_2, &args![1u32]);
                } else {
                    e.vcall(item.addr(), SLOT, &args![0u32]);
                }
            } else {
                if !component_base_form(e, item).is_null() {
                    let base = component_base_form(e, item);
                    if component_form_type(e, base) == FORM_TYPE_23 {
                        let base = component_base_form(e, item);
                        if engine_core::typed_call!(
                            crate::game_update::FAMILY,
                            0x0045_2440,
                            crate::game_update::tes_cells::is_cell_water(e, crate::word_as(base))
                        ) {
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_8ba0, crate::cell_refs::reference_updates::tesobjectcell_invoke_cell_references(e, crate::word_as(this), crate::word_as(item)));
                        }
                    }
                }
                engine_core::typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_7f90,
                    crate::garbage::collect::garbage_collector_add(e, crate::word_as(item))
                );
            }
            let head = components::component_first_node(e, this);
            engine_core::typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(head))
            );
        }
        cursor = components::component_first_node(e, this);
    }
    components::component_lock_leave(e, this);
}

// Typed from 005535f0
pub fn tesobjectcell_update_cell_havok_world(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const RECORD: u32 = 0x0102_ed68;
    const ARGUMENT_2: u32 = 0x3aa6;
    const FRAME_BYTES_2: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const COUNT: u32 = 9;
    const IDENTITY_ROTATION: u32 = 0x011a_9448;
    const VALUE: u32 = 4;
    const HALF_CELL_SIZE: u32 = 0x0101_6968;
    const FIELD_24: u32 = 0x24;
    const SHIFT: i32 = 0xc;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const TERRAIN_FLAGS: u32 = 0x011a_9ea4;
    let world = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
    );
    let cell_x = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c30,
        crate::game_update::frame::cell_grid_x(e, crate::word_as(this))
    );
    let cell_y = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c60,
        crate::game_update::frame::cell_grid_y(e, crate::word_as(this))
    );
    let collision = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7b30,
        crate::cell_refs::tesland::fn_00537b30(e, crate::word_as(this))
    );
    if (world != 0) && (collision != 0) {
        e.with_stack(FRAME_BYTES, |e, guard_cell| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard_cell), crate::word_as(ARGUMENT), 1u8, crate::word_as(RECORD), crate::word_as(ARGUMENT_2)); words guard_cell, ARGUMENT, 1u32, RECORD, ARGUMENT_2);
e.with_stack(FRAME_BYTES_2, |e, transform| {
let at = transform.addr();
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0047_6a80, crate::dispatch::math::transform_new(e, crate::word_as(transform)));
e.mem.set_f32(at + FIELD_30, 1.0f32);
for index in 0..COUNT {
let word = e.mem.u32(IDENTITY_ROTATION + VALUE * index);
e.mem.set_u32(at + VALUE * index, word);
};
let half = e.mem.f64(HALF_CELL_SIZE);
e.mem.set_f32(at + FIELD_24, (x87_step(f64::from(cell_x << SHIFT)) + half).single());
e.mem.set_f32(at + FIELD_28, (x87_step(f64::from(cell_y << SHIFT)) + half).single());
e.mem.set_f32(at + FIELD_2C, 0.0f32);
engine_core::typed_call!(crate::havok::FAMILY,0x0062_2590,crate::havok::cell_mopp::place_grid(e,crate::word_as(collision),crate::word_as(world),crate::word_as(at+FIELD_24),crate::word_as(TERRAIN_FLAGS)));
});
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard_cell)));
});
    }
}

// Typed from 005546a0
pub fn tes_object_cell_move_exterior_world(e: &mut Engine, shift: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const RECORD: u32 = 0x0102_ed68;
    const ARGUMENT_2: u32 = 0x3c5b;
    const EXTERIOR_WORLD_SLOT: u32 = 0x011c_a0d8;
    e.with_stack(FRAME_BYTES, |e, guard_cell| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard_cell), crate::word_as(ARGUMENT), 1u8, crate::word_as(RECORD), crate::word_as(ARGUMENT_2)); words guard_cell, ARGUMENT, 1u32, RECORD, ARGUMENT_2);
let world = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, EXTERIOR_WORLD_SLOT));
e.inline_helper().call(0x0055_4720, &args![Ptr::<()>::new(world), shift]);
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard_cell)));
});
}

// Typed from 00554a20
pub fn tesobjectcell_invoke_cell_node_b(e: &mut Engine, this: Ptr, flag: u8) {
    const SLOT: u32 = 0x2f0;
    const ARGUMENT: u32 = 7;
    const FIELD_1: u32 = 1;
    const SLOT_2: u32 = 0x14;
    const NODE_TABLE: u32 = 0x0120_2828;
    const SLOT_3: u32 = 0x100;
    let node = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_a050,
        crate::cell_refs::components::tesobjectcell_query(e, crate::word_as(this))
    )
    .addr();
    let mut remaining = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32();
    while remaining != 0 {
        remaining -= 1;
        let child = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(remaining))
        )
        .addr();
        let reference = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_f930,
            crate::scene::helpers::reference_for_3d(e, crate::word_as(child))
        );
        if reference != 0 {
            e.vcall(reference, SLOT, &args![flag]);
        }
    }
    let group = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_6fc0,
        crate::multibound::getters::cell_child(e, crate::word_as(this), crate::word_as(ARGUMENT))
    );
    let mut index = 0u32;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(group)); registers group).u32() {
let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(group), crate::word_as(index))).addr();
index += FIELD_1;
if child == 0 {
continue;
}
let qualifies = (e.vcall(child, SLOT_2, &args![]).u32() != 0) || engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_bad0, crate::multibound::getters::is_exactly(e, crate::word_as(NODE_TABLE), crate::word_as(child)));
if !qualifies {
continue;
}
let mut inner = 0u32;
while inner < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(child)); registers child).u32() {
let grandchild = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(child), crate::word_as(inner))).addr();
inner += FIELD_1;
if grandchild != 0 {
let reference = engine_core::typed_call!(crate::scene::FAMILY, 0x0056_f930, crate::scene::helpers::reference_for_3d(e, crate::word_as(grandchild)));
if e.vcall(reference, SLOT_3, &args![]).bool() {
e.vcall(reference, SLOT, &args![flag]);
}
}
};
};
}

// Typed from 00555b10
pub fn tes_object_cell_adjust_coord_for_north_rotation(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    destination: Ptr,
    reverse: u8,
) {
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const ROTATION_EPSILON: u32 = 0x0101_2060;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 0x24;
    const FIELD_C: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const COUNT_2: u32 = 9;
    const IDENTITY_ROTATION: u32 = 0x011a_9448;
    let sign = if reverse != 0 {
        e.mem.f32(MINUS_ONE_FLOAT)
    } else {
        1.0f32
    };
    let rotation = e.inline_helper().call(0x0055_5ad0, &args![this]).f32();
    let angle = crate::native::to_float(f64::from(rotation) * f64::from(sign));
    let epsilon = e.mem.f64(ROTATION_EPSILON);
    if f64::from(angle) == epsilon {
        for index in 0..COUNT {
            let value = e.mem.u32(source.addr() + VALUE * index);
            e.mem.set_u32(destination.addr() + VALUE * index, value);
        }
    } else {
        e.with_stack(VALUE_2 + FIELD_C, |e, block| {
            let matrix = block;
            let rotated = block.byte_add(FIELD_24);
            for index in 0..COUNT_2 {
                let word = e.mem.u32(IDENTITY_ROTATION + VALUE * index);
                e.mem.set_u32(matrix.addr() + VALUE * index, word);
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0c90,
                crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(angle)
                )
            );
            let result = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_3ae0,
                crate::scene::maths::row_times(
                    e,
                    crate::word_as(rotated),
                    crate::word_as(source),
                    crate::word_as(matrix)
                )
            )
            .addr();
            for index in 0..COUNT {
                let value = e.mem.u32(result + VALUE * index);
                e.mem.set_u32(destination.addr() + VALUE * index, value);
            }
        });
    }
}

// Typed from 00557990
pub fn tesobjectcell_invoke_cell_child_node(e: &mut Engine, this: Ptr, flag: u8, mode: u32) {
    const ARGUMENT: u32 = 7;
    const LIMIT: u32 = 4;
    const SKIPPED_FORM: u32 = 0x011c_a234;
    const SKIPPED_FORM_TYPE: u32 = 0x1e;
    const SLOT: u32 = 0x1d0;
    const FIELD_1: u32 = 1;
    let root = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_6fc0,
        crate::multibound::getters::cell_child(e, crate::word_as(this), crate::word_as(ARGUMENT))
    );
    if root == 0 {
        return;
    }
    let mut outer = 0u32;
    while outer < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(root)); registers root).u32() {
let group = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(root), crate::word_as(outer))).addr();
if group != 0 {
let mut inner = 0u32;
while inner < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(group)); registers group).u32() {
let leaf = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(group), crate::word_as(inner))).addr();
if leaf != 0 {
let reference = engine_core::typed_call!(crate::scene::FAMILY, 0x0056_f930, crate::scene::helpers::reference_for_3d(e, crate::word_as(leaf)));
if (reference != 0) && (mode == LIMIT) {
let base = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x007a_f430, engine_core::typed::leaf::word_at_20(e, reference));
let skipped = e.mem.u32(SKIPPED_FORM);
if (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() != SKIPPED_FORM_TYPE) && (base != skipped) {
let node = e.vcall(reference, SLOT, &args![]).u32();
engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(u32::from(flag))); words node, u32::from(flag));
}
}
}
inner += FIELD_1;
};
}
outer += FIELD_1;
};
}

// Typed from 005593a0
pub fn tesobjectcell_update_offset(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    key_out: Ptr,
    value_out: Ptr,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 4;
    const M_UI_HASH_SIZE: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    let item = e.mem.u32(position.addr());
    let key = e.mem.u32(item + FIELD_4);
    e.mem.set_u32(key_out.addr(), key);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9900,
        crate::cell_refs::lifecycle::tesobjectcell_initialize_3(
            e,
            crate::word_as(value_out),
            crate::word_as(Ptr::<()>::new(item + FIELD_8))
        )
    );
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let item_key = e.mem.u32(item + FIELD_4);
    let mut index = e
        .vcall(this.addr(), SLOT, &args![item_key])
        .u32()
        .wrapping_add(1);
    while index < e.mem.u32(this.byte_add(M_UI_HASH_SIZE).addr()) {
        let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
        let candidate = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
        if candidate != 0 {
            e.mem.set_u32(position.addr(), candidate);
            return;
        }
        index = index.wrapping_add(1);
    }
    e.mem.set_u32(position.addr(), 0);
}

// Typed from 00559a00
pub fn tesobjectcell_initialize_stride(e: &mut Engine, destination: Ptr, count: i32, value: Ptr) {
    const STRIDE: u32 = 4;
    const FIELD_1: i32 = 1;
    let mut index = 0i32;
    while index < count {
        let word = e.mem.u32(value.addr());
        let slot = destination
            .addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
        e.mem.set_u32(slot, word);
        index += FIELD_1;
    }
}

// Typed from 0055e3f0
pub fn tesobjectrefr_query_get_ref_persists(e: &mut Engine, this: Ptr, group: Ptr) -> u8 {
    const GROUP_DATA_VTABLE_PTR: u32 = 0x0118_7020;
    const FIELD_C: u32 = 0xc;
    const FIRST: u32 = 8;
    const LIMIT: u32 = 9;
    const FIELD_8: u32 = 8;
    const TYPE_TES_OBJECT_CELL: u32 = 0x0118_3fb4;
    const SLOT: u32 = 0x38;
    if group.is_null() || e.mem.u32(group.addr()) != e.mem.u32(GROUP_DATA_VTABLE_PTR) {
        return 0;
    }
    let kind = e.mem.u32(group.addr() + FIELD_C);
    if (FIRST..=LIMIT).contains(&kind) {
        let form_id = e.mem.u32(group.addr() + FIELD_8);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        );
        let cell = component_form_cast(e, form, TYPE_TES_OBJECT_CELL);
        if cell == 0 {
            return 0;
        }
        if component_save_parent_cell(e, this) != cell {
            return 0;
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
        ) {
            return u8::from((e.mem.u32(group.addr() + FIELD_C)) == LIMIT);
        }
        0
    } else {
        let cell = component_save_parent_cell(e, this);
        e.vcall(cell, SLOT, &args![group]).u8()
    }
}

// Typed from 0055fe70
pub fn tesobjectrefr_update_save_position(e: &mut Engine, manager: Ptr, blend: f32) {
    const GLOBAL_SAVE_LOAD: u32 = 0x011d_e45c;
    const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
    const DEFAULT_BLEND_TIME: u32 = 0x011c_3c08;
    const FRAME_BYTES: u32 = 4;
    const FIELD_2: u32 = 2;
    const ARGUMENT: u32 = 2;
    const FIELD_1: u32 = 1;
    let manager = manager.addr();
    let save_load = e.mem.u32(GLOBAL_SAVE_LOAD);
    let mut blend = blend;
    let marker = e.mem.f64(MINUS_ONE_DOUBLE);
    if f64::from(blend) == marker {
        blend = e.mem.f32(DEFAULT_BLEND_TIME);
    }
    e.with_stack(FRAME_BYTES, |e, slots| {
        let count_slot = slots.addr();
        let length_slot = slots.addr() + FIELD_2;
        e.mem.set_u16(count_slot, 0);
        let count_field = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save_load))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save_load),
                crate::word_as(count_slot),
                crate::word_as(ARGUMENT)
            )
        );
        if (manager != 0)
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x004f_05a0,
                crate::animation::bip::controller_active(e, crate::word_as(manager))
            ))
            .bool()
        {
            let mut index = 0u32;
            while index
                < engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_5d00,
                    crate::animation::controllers::sequence_count(e, crate::word_as(manager))
                )
            {
                let sequence = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_5d20,
                    crate::game_update::cell_frame::manager_sequence_at(
                        e,
                        crate::word_as(manager),
                        crate::word_as(index)
                    )
                );
                if (sequence != 0)
                    && (engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0080_41a0,
                        crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                    ) != 0)
                {
                    let name = component_sequence_name(e, sequence);
                    let length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0044_a670,
                        crate::forms::debug_string::text_length(e, crate::word_as(name))
                    ))
                    .u8();
                    e.mem.set_u8(length_slot, length);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0085_79b0,
                        crate::forms::operations::tessaveloadgame_invoke_memcpy(
                            e,
                            crate::word_as(save_load),
                            crate::word_as(length_slot),
                            1u32
                        )
                    );
                    let name = component_sequence_name(e, sequence);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0085_79b0,
                        crate::forms::operations::tessaveloadgame_invoke_memcpy(
                            e,
                            crate::word_as(save_load),
                            crate::word_as(name),
                            u32::from(length)
                        )
                    );
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x004e_fb20,
                        crate::animation::anim_group_sequence::save(
                            e,
                            crate::word_as(sequence),
                            crate::word_as(blend)
                        )
                    );
                    let count = e.mem.u16(count_slot);
                    e.mem.set_u16(count_slot, count.wrapping_add(1));
                }
                index += FIELD_1;
            }
        }
        let count = e.mem.u16(count_slot);
        e.mem.set_u16(count_field, count);
    });
}

// Typed from 00572e50
pub fn tes_object_refr_set_animation(e: &mut Engine, this: Ptr, animation: u32) -> u32 {
    const IS_ACTOR: u32 = 0xfc;
    const ANIMATION_CHANGED: u32 = 0x1000_0000;
    const CLEAR_FLAG: u32 = 0x4c;
    const SET_ANIMATION: u32 = 0x820;
    const GLOBAL_DATA_HANDLER: u32 = 0x011c_3f2c;
    let me = this.addr();
    let mut actor = 0u32;
    if e.vcall(me, IS_ACTOR, &args![]).bool() {
        actor = me;
    }
    if actor != 0 {
        if animation != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4b90,
                crate::forms::tesform::force_change(
                    e,
                    crate::word_as(me),
                    crate::word_as(ANIMATION_CHANGED)
                )
            );
        } else {
            e.vcall(me, CLEAR_FLAG, &args![ANIMATION_CHANGED]);
        }
    }
    if actor != 0 {
        let mut process = 0u32;
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        )) != 0
        {
            let current = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            let level = i32::from_ne_bytes(
                (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0045_cd60,
                    engine_core::typed::leaf::word_at_28(e, current)
                ))
                .to_ne_bytes(),
            );
            if ((level != 1) && (level != 0)) && (animation != 0) {
                engine_core::typed_call!(crate::ai::FAMILY, 0x0093_1920, crate::ai::mobile_object::change_process_level(e, crate::word_as(actor), 0u8); words actor, 0u32);
            }
            let current = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            let level = i32::from_ne_bytes(
                (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0045_cd60,
                    engine_core::typed::leaf::word_at_28(e, current)
                ))
                .to_ne_bytes(),
            );
            if (0..=1).contains(&level) {
                process = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x008d_8520,
                    engine_core::typed::leaf::word_at_68(e, actor)
                );
            }
        }
        if process != 0 {
            e.vcall(process, SET_ANIMATION, &args![animation]);
            return animation;
        }
    }
    let handler = e.mem.u32(GLOBAL_DATA_HANDLER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2fa0,
        crate::cell_refs::fields::tes_data_handler_read_u8_at_61f(
            e,
            crate::word_as(Ptr::<()>::new(handler))
        )
    );
    let extra = super::load_3d::extra_list(e, me);
    let current = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8220,
        crate::extra_data::access::animation(e, crate::word_as(extra))
    );
    if current == animation {
        return animation;
    }
    let extra = super::load_3d::extra_list(e, me);
    if animation != 0 {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8c40,
            crate::extra_data::access::set_anim_ptr(
                e,
                crate::word_as(extra),
                crate::word_as(animation)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_adf0,
            crate::extra_data::setters::remove_anim_ptr(e, crate::word_as(extra))
        );
    }
    animation
}

// Typed from 00576330
pub fn tesobjectrefr_query_record(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const RECORD: u32 = 0x0102_0408;
    component_face_gen_node(e, this.addr(), RECORD)
}

// Typed from 00576390
pub fn tesobjectrefr_query_record_2(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const RECORD: u32 = 0x0102_03f0;
    component_face_gen_node(e, this.addr(), RECORD)
}

// Typed from 0057b460
pub fn tesobjectrefr_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x100;
    component_base_type_1c_with_flag(e, this.addr(), ARGUMENT)
}

// Typed from 0057b4b0
pub fn tesobjectrefr_test_argument_2(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x40;
    component_base_type_1c_with_flag(e, this.addr(), ARGUMENT)
}

// Typed from 0057cf00
pub fn tes_terrain_lod_manager_init_grass(e: &mut Engine) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const SOURCE_FILE: u32 = 0x0103_10d8;
    const ARGUMENT_2: u32 = 0x90;
    const SETTING: u32 = 0x011c_a450;
    const SETTING_2: u32 = 0x011c_a4ac;
    const MARGIN: u32 = 0x0101_1588;
    const SETTING_3: u32 = 0x011c_a498;
    const SETTING_4: u32 = 0x011c_63cc;
    const STEP: u32 = 0xc;
    const GRASS_DISTANCE: u32 = 0x011c_a434;
    const ARGUMENT_3: u32 = 0xac;
    const GRASS_NODE: u32 = 0x011c_a438;
    const SLOT: u32 = 0xf8;
    const ARGUMENT_4: u32 = 6;
    const GRASS_READY: u32 = 0x011c_a430;
    e.with_stack(FRAME_BYTES, |e, guard| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SOURCE_FILE, ARGUMENT_2);
let mut distance = 0.0f32.to_bits();
let first = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING)));
let second = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_2)));
let margin = e.mem.f64(MARGIN);
let threshold = (crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(second))))) + crate::native::Main24::narrow(margin)).wide();
let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(first))));
if value >= threshold {
let first = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING)));
let third = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(SETTING_3)));
let sum = (crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(first))))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(third)))).wide();
distance = crate::native::to_float(sum).to_bits();
}
let cap = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(SETTING_4)));
let cap = f64::from(e.mem.u32(cap).wrapping_shl(STEP));
if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(distance))) > cap {
let cap = engine_core::typed_call!(crate::multibound::FAMILY, 0x0043_d4d0, crate::multibound::getters::setting_value(e, crate::word_as(SETTING_4)));
let cap = f64::from(e.mem.u32(cap).wrapping_shl(STEP));
distance = crate::native::to_float(cap).to_bits();
}
e.mem.set_u32(GRASS_DISTANCE, engine_core::x87::x87_quiet_bits(distance));
let target = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT_3)));
let node = if memory != 0 { engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_ecb0, crate::scene::node::node_new(e, crate::word_as(memory), 0u32)).addr() } else { 0u32 };
e.mem.set_u32(GRASS_NODE, node);
let argument = engine_core::typed_call!(crate::forms::FAMILY, 0x0057_d090, crate::forms::fallout_shared::word_source(e));
let node = e.mem.u32(GRASS_NODE);
engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(argument)); registers node, argument);
let node = e.mem.u32(GRASS_NODE);
e.vcall(target, SLOT, &args![ARGUMENT_4, node]);
let node = e.mem.u32(GRASS_NODE);
engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(node)));
e.mem.set_u8(GRASS_READY, 1u8);
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
});
}

// Typed from 00585b30
pub fn tes_world_space_load_cell(e: &mut Engine, this: Ptr, x: i32, y: i32) -> Ptr {
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT: u32 = 0x1a;
    const WORLD_SPACE_SOURCE: u32 = 0x0103_1f18;
    const ARGUMENT_2: u32 = 0x796;
    const CURRENT_WORLD_SPACE: u32 = 0x011c_3f34;
    const CELL_SIZE: u32 = 0xe0;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const SLOT: u32 = 0x128;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x4000;
    const SLOT_2: u32 = 0x88;
    const SLOT_3: u32 = 0x130;
    const MSG_CELL_LOAD_FAILED: u32 = 0x0103_1ec0;
    e.with_stack(FRAME_BYTES, |e, guard| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(WORLD_SPACE_SOURCE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, WORLD_SPACE_SOURCE, ARGUMENT_2);
let mut loaded = true;
let mut cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_75a0, crate::cell_refs::world_terrain::get_cell_from_cell_coord(e, crate::word_as(this), crate::word_as(x), crate::word_as(y)))).u32();
e.mem.set_u32(CURRENT_WORLD_SPACE, this.addr());
let already_loaded = (cell != 0) && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_1420, crate::cell_refs::cell_members::has_temp_data(e, crate::word_as(cell)));
if !already_loaded {
let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_04e0, crate::cell_refs::cell_file::file_count(e, crate::word_as(this)))).u32();
for index in 0..count {
let file = components::component_form_get_file(e, this.addr(), index);
let file = component_thread_safe_file(e, file);
let found = (!file.is_null()) && e.call(0x0058_54f0, &args![this, file, x, y]).bool();
if !found {
continue;
}
if cell == 0 {
let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(CELL_SIZE))).addr();
cell = if block == 0 { 0 } else { engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_15b0, crate::cell_refs::cell_state::tes_object_cell_tes_object_cell(e, crate::word_as(block)))).u32() };
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4300, crate::cell_refs::methods::tes_object_cell_set_interior(e, crate::word_as(cell), false); words cell, 0u32);
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4630, crate::cell_refs::cell_state::tes_object_cell_create_cell_data(e, crate::word_as(cell)));
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4c90, crate::cell_refs::components::tes_object_cell_set_data_coord(e, crate::word_as(cell), crate::word_as(x), crate::word_as(y)));
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7670, crate::cell_refs::world_terrain::add_cell(e, crate::word_as(this), crate::word_as(cell)));
let world_id = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0084_e3a0, engine_core::typed::leaf::word_at_c(e, this));
let save_load = e.mem.u32(SAVE_LOAD_GAME);
let created_id = engine_core::typed_call!(crate::forms::FAMILY,0x0086_1640,crate::forms::save_records::take_exterior_id(e,Ptr::new(save_load),world_id,x,y));
if created_id != 0 {
e.vcall(cell, SLOT, &args![created_id, 1u32]);
}
loaded = (engine_core::typed_call!(crate::forms::FAMILY, 0x0046_01d0, crate::forms::methods::tes_data_handler_load_form(e, crate::word_as(cell), crate::word_as(file))) != 0);
} else {
let record = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2270, crate::forms::fields::tesdatahandler_member_address_at_240(e, crate::word_as(file))).addr();
if (e.mem.u32(record + FIELD_8) & MASK) == 0 {
engine_core::typed_call!(crate::forms::FAMILY, 0x0046_01d0, crate::forms::methods::tes_data_handler_load_form(e, crate::word_as(cell), crate::word_as(file)));
}
}
if !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_0500, crate::cell_refs::cell_file::load_temp_data_from_file(e, crate::word_as(cell), crate::word_as(file))) {
loaded = false;
}
};
if cell != 0 {
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_1440, crate::cell_refs::cell_members::set_has_temp_data(e, crate::word_as(cell), 1u8); words cell, 1u32);
let save_load = e.mem.u32(SAVE_LOAD_GAME);
let state = engine_core::typed_call!(crate::draw::FAMILY, 0x0047_c850, crate::draw::shapes::answers_false(e, crate::word_as(save_load)); registers save_load).u8();
let save_load = e.mem.u32(SAVE_LOAD_GAME);
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_34f0, crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), u32::from(state == 0)));
e.vcall(cell, SLOT_2, &args![]);
let save_load = e.mem.u32(SAVE_LOAD_GAME);
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_34f0, crate::dispatch::refs::nothing_2(e, crate::word_as(save_load), u32::from(state)));
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_8150, crate::cell_refs::world_terrain::assign_persistent_refs_to_cell(e, crate::word_as(this), crate::word_as(cell)));
}
}
if !loaded {
let world_id = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0084_e3a0, engine_core::typed::leaf::word_at_c(e, this));
let name = e.vcall(this.addr(), SLOT_3, &args![]).u32();
e.call(0x005b_5e40, &args![MSG_CELL_LOAD_FAILED, x, y, name, world_id]);
}
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
Ptr::<()>::new(cell)
})
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_53f0, extra_x_target_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_54c0, extra_emittance_source_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_5540, extra_multi_bound_ref_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_5d40, extra_friend_hits_add_hit(Ptr)),
        entry!(0x0043_7370, extra_primitive_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_fc40, attach_distant_3d_task_post_process(Ptr)),
        entry!(0x0044_12e0, queued_actor_queue_models(Ptr)),
        entry!(0x0044_1560, queued_character_queue_models(Ptr)),
        entry!(0x0044_16c0, queued_character_background_clone(Ptr) -> bool),
        entry!(0x0044_1820, queued_character_finish_attach(Ptr)),
        entry!(0x0044_19a0, queued_creature_queue_models(Ptr)),
        entry!(0x0044_1ba0, queued_player_queue_models(Ptr)),
        entry!(
            0x0044_3d30,
            model_loader_queue_model(Ptr, Ptr, u32, Ptr, u32, u8, u8, u8)
        ),
        entry!(
            0x0044_4040,
            model_loader_queue_model_by_name(Ptr, u32, u32, Ptr, u32, u8, u8, u8)
        ),
        entry!(
            0x0044_42c0,
            modelloader_invoke_frame_bytes(Ptr, u32, u32, u32, Ptr, u32, u8, u8, u8)
        ),
        entry!(
            0x0044_4540,
            modelloader_invoke_frame_bytes_2(Ptr, Ptr, Ptr, u32, Ptr, u32)
        ),
        entry!(
            0x0044_4d40,
            modelloader_invoke_frame_bytes_3(Ptr, Ptr, u32, Ptr, Ptr)
        ),
        entry!(
            0x0044_4dc0,
            ni_pointer_invoke_loader_get_tes_model(Ptr, Ptr, Ptr, u32, Ptr, Ptr)
        ),
        entry!(
            0x0044_5430,
            model_loader_cancel_replacement_kf_list(Ptr, u32)
        ),
        entry!(
            0x0044_54d0,
            modelloader_invoke_p_queued_anim_idle_map(Ptr, u32)
        ),
        entry!(0x0044_5570, model_loader_cancel_reference(Ptr, Ptr)),
        entry!(
            0x0044_5670,
            model_loader_cancel_references_for_cell(Ptr, Ptr)
        ),
        entry!(0x0044_5750, model_loader_has_queued_reference(Ptr, Ptr) -> u8),
        entry!(
            0x0044_8420,
            modelloader_invoke_task_manager_before_cancel(Ptr)
        ),
        entry!(0x0049_f270, ni_point3_array_insert(Ptr, u32, Ptr)),
        entry!(0x0049_f3c0, bgsautowater_update_step(Ptr, u32, u32, u8)),
        entry!(
            0x0049_f690,
            bgsautowater_update_array_set_size(Ptr, u32, u32)
        ),
        entry!(
            0x0049_fbf0,
            bgsautowater_update_array_set_size_2(Ptr, u32, u32)
        ),
        entry!(0x004a_2c20, bgsdecalmanager_get_worldspace(u32) -> bool),
        entry!(0x004a_5250, bgsprimitive_initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(0x004a_5300, bgs_primitive_plane_build(Ptr)),
        entry!(0x004a_63f0, bgsprimitive_invoke_offset(Ptr)),
        entry!(0x004a_6d90, bgs_primitive_plane_is_inside(Ptr, Ptr) -> bool),
        entry!(0x004a_ae70, biped_anim_remove_all_parts(Ptr)),
        entry!(0x004a_b5b0, biped_anim_remove_biped_weapon(Ptr)),
        entry!(0x004d_5930, test_combine(Ptr, u32, f32) -> bool),
        entry!(0x004d_c160, renderer_query_adapter_hal_info_offset(Ptr, u32) -> Ptr),
        entry!(
            0x004e_5c80,
            tes_water_system_add_tes_object_to_water_group(Ptr, u32, u32, f32)
        ),
        entry!(0x004e_d290, tes_water_system_initialize_grey_texture(Ptr) -> u32),
        entry!(0x0052_a150, dof_trigger(f32, f32, u32, f32, f32, f32) -> Ptr),
        entry!(0x0052_a440, rb_trigger(f32, f32, f32, f32, f32, Ptr, f32) -> Ptr),
        entry!(0x0052_a780, drb_trigger(f32, f32, u32, f32, f32, f32, f32, f32, Ptr, f32) -> Ptr),
        entry!(0x0053_a5a0, tesland_get_p_loaded_data(Ptr, u8) -> u32),
        entry!(0x0053_a700, tesland_get_p_loaded_data_2(Ptr, u8, u16) -> u32),
        entry!(0x0053_a760, tesland_set_p_loaded_data(Ptr, u8, u16, u32)),
        entry!(0x0054_1fd0, tes_object_cell_save_edit(Ptr, Ptr) -> bool),
        entry!(
            0x0054_6780,
            tesobjectcell_invoke_node_set_flag_bits(Ptr, u8)
        ),
        entry!(0x0054_6b10, tes_object_cell_set_detach_time(Ptr, u32, bool)),
        entry!(0x0054_7830, tes_object_cell_create_canopy_shadow_mask_for_cell(Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x0054_8740,
            tesobjectcell_update_cell_persistent_flag(Ptr, Ptr)
        ),
        entry!(0x0054_9630, tesobjectcell_test_in_order(Ptr) -> bool),
        entry!(0x0054_b5b0, tes_object_cell_save_game_test(Ptr)),
        entry!(
            0x0054_b830,
            tesobjectcell_update_reference_get_map_marker_data(Ptr, Ptr)
        ),
        entry!(
            0x0054_b8c0,
            tesobjectcell_update_reference_get_marker_data_228(Ptr, Ptr)
        ),
        entry!(
            0x0054_bc10,
            tesobjectcell_invoke_reference_prepare_56_f700(Ptr)
        ),
        entry!(0x0054_ca00, tes_object_cell_add_furniture_to_list(Ptr, Ptr)),
        entry!(0x0054_cd20, tesobjectcell_update_cell_fn_5576_c0(Ptr)),
        entry!(0x0055_35f0, tesobjectcell_update_cell_havok_world(Ptr)),
        entry!(0x0055_46a0, tes_object_cell_move_exterior_world(Ptr)),
        entry!(0x0055_4a20, tesobjectcell_invoke_cell_node_b(Ptr, u8)),
        entry!(
            0x0055_5b10,
            tes_object_cell_adjust_coord_for_north_rotation(Ptr, Ptr, Ptr, u8)
        ),
        entry!(
            0x0055_7990,
            tesobjectcell_invoke_cell_child_node(Ptr, u8, u32)
        ),
        entry!(0x0055_93a0, tesobjectcell_update_offset(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x0055_9a00, tesobjectcell_initialize_stride(Ptr, i32, Ptr)),
        entry!(0x0055_e3f0, tesobjectrefr_query_get_ref_persists(Ptr, Ptr) -> u8),
        entry!(0x0055_fe70, tesobjectrefr_update_save_position(Ptr, f32)),
        entry!(0x0057_2e50, tes_object_refr_set_animation(Ptr, u32) -> u32),
        entry!(0x0057_6330, tesobjectrefr_query_record(Ptr, u32) -> u32),
        entry!(0x0057_6390, tesobjectrefr_query_record_2(Ptr, u32) -> u32),
        entry!(0x0057_b460, tesobjectrefr_test_argument(Ptr) -> bool),
        entry!(0x0057_b4b0, tesobjectrefr_test_argument_2(Ptr) -> bool),
        entry!(0x0057_cf00, tes_terrain_lod_manager_init_grass()),
        entry!(0x0058_5b30, tes_world_space_load_cell(Ptr, i32, i32) -> Ptr),
    ]
}
