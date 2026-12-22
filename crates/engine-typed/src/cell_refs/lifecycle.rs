//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 004354a0
pub fn extradataobjects_destruct(e: &mut Engine, this: Ptr) {
    const EXTRA_EMITTANCE_SOURCE_VTABLE: u32 = 0x0101_5e34;
    e.mem.set_u32(this.addr(), EXTRA_EMITTANCE_SOURCE_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 004355f0
pub fn extradataobjects_destruct_2(e: &mut Engine, this: Ptr) {
    const EXTRA_MULTI_BOUND_DATA_VTABLE: u32 = 0x0101_5e4c;
    const P_BOUND: u32 = 0xc;
    e.mem.set_u32(this.addr(), EXTRA_MULTI_BOUND_DATA_VTABLE);
    let bound = Ptr::<()>::new(e.mem.u32(this.addr() + P_BOUND));
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(bound))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00435b20
pub fn extradataobjects_release(e: &mut Engine, this: Ptr) {
    let buffer = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00435ef0
pub fn extradataobjects_destruct_3(e: &mut Engine, this: Ptr) {
    const EXTRA_HEADING_TARGET_VTABLE: u32 = 0x0101_5968;
    const PHEADINGTARGET: u32 = 0xc;
    e.mem.set_u32(this.addr(), EXTRA_HEADING_TARGET_VTABLE);
    e.mem.set_u32(this.addr() + PHEADINGTARGET, 0);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00435f80
pub fn extradataobjects_destruct_4(e: &mut Engine, this: Ptr) {
    const EXTRA_REFRACTION_PROPERTY_VTABLE: u32 = 0x0101_5ec4;
    e.mem.set_u32(this.addr(), EXTRA_REFRACTION_PROPERTY_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00436bb0
pub fn extradataobjects_destruct_5(e: &mut Engine, this: Ptr) {
    const EXTRA_TALKING_ACTOR_VTABLE: u32 = 0x0101_5f24;
    e.mem.set_u32(this.addr(), EXTRA_TALKING_ACTOR_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 004377f0
pub fn extradataobjects_destruct_6(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8720,
        crate::extra_data::object_templates::fn_00438720(e, crate::word_as(this.addr() + FIELD_C))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00437a90
pub fn extradataobjects_destruct_7(e: &mut Engine, this: Ptr) {
    const EXTRA_PATROL_REF_IN_USE_DATA_VTABLE: u32 = 0x0101_5f70;
    e.mem
        .set_u32(this.addr(), EXTRA_PATROL_REF_IN_USE_DATA_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00438230
pub fn extradataobjects_update_ni_pointer_assign(e: &mut Engine, this: Ptr, texture: u32) {
    const OFFSET_60: u32 = 0x60;
    const OFFSET_38: u32 = 0x38;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + OFFSET_60),
            crate::word_as(texture)
        )
    );
    e.mem.set_u32(this.addr() + OFFSET_38, 0);
}

// Typed from 00439260
pub fn ni_property_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_6374;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c200, crate::nimain::object_net::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00439280
pub fn ni_property_get_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    const RECORD: u32 = 0x011f_4420;
    Ptr::<()>::new(RECORD)
}

// Typed from 004392e0
pub fn ni_alpha_property_get_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    const RECORD: u32 = 0x011f_4408;
    Ptr::<()>::new(RECORD)
}

// Typed from 00439fd0
pub fn ni_property_pointer_list_add_head(e: &mut Engine, this: Ptr, property: Ptr) {
    const OFFSET_8: u32 = 8;
    let node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_fa80,
        crate::dispatch::forward::forward_to_member_allocate_node(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(node.addr() + OFFSET_8),
            crate::word_as(property)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_fa20,
        crate::forms::inventory_updates::initialize_offset(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    );
}

// Typed from 0043aa40
pub fn door_teleport_data_save_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + OFFSET_4),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + OFFSET_10),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + FIELD_1C),
            1u32,
            0u32
        )
    );
    let door = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(door), 0u32)
    );
}

// Typed from 0043aaa0
pub fn door_teleport_data_load_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + OFFSET_4),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + OFFSET_10),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + FIELD_1C),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
    );
}

// Typed from 0043c3d0
pub fn modelloader_test_test_flag_bit_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x34;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae50, crate::cell_refs::methods::modelloader_get_mask(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043c630
pub fn modelloader_test_test_flag_bit_4(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x34;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae90, crate::cell_refs::methods::modelloader_get_mask_2(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043caf0
pub fn modelloader_test_test_flag_bit_4_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae90, crate::cell_refs::methods::modelloader_get_mask_2(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043cf40
pub fn modelloader_test_test_flag_bit_1(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae10, crate::cell_refs::methods::modelloader_get(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043cf90
pub fn modelloader_test_test_flag_bit_10(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_af60, crate::cell_refs::methods::modelloader_get_mask_4(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043cfb0
pub fn modelloader_test_test_flag_bit_20(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_afa0, crate::cell_refs::methods::modelloader_get_mask_5(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043d490
pub fn modelloader_test_test_flag_bit_2_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae50, crate::cell_refs::methods::modelloader_get_mask(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043d4b0
pub fn modelloader_test_test_flag_bit_8(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_af20, crate::cell_refs::methods::modelloader_get_mask_3(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043db30
pub fn modelloader_construct(
    e: &mut Engine,
    this: Ptr,
    magic_item: Ptr,
    effect_setting: Ptr,
    context: u32,
) -> Ptr {
    const QUEUED_MAGIC_ITEM_VTABLE: u32 = 0x0101_6a18;
    const P_MAGIC_ITEM: u32 = 0x28;
    const P_EFFECT_SETTING: u32 = 0x2c;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c590,
        crate::lockfree::queued_files::construct(e, crate::word_as(this), crate::word_as(context))
    );
    e.mem.set_u32(this.addr(), QUEUED_MAGIC_ITEM_VTABLE);
    e.mem.set_u32(this.addr() + P_MAGIC_ITEM, magic_item.addr());
    e.mem
        .set_u32(this.addr() + P_EFFECT_SETTING, effect_setting.addr());
    this
}

// Typed from 0043dc10
pub fn modelloader_query_interlocked_increment(e: &mut Engine, _this: Ptr) -> u32 {
    const KEY_COUNTER_FIRST: u32 = 0x0120_2d9c;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(KEY_COUNTER_FIRST))
    ))
    .u32()
}

// Typed from 0043dc30
pub fn modelloader_query_interlocked_increment_2(e: &mut Engine, _this: Ptr) -> u32 {
    const KEY_COUNTER_SECOND: u32 = 0x0120_2da0;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(KEY_COUNTER_SECOND))
    ))
    .u32()
}

// Typed from 0043e530
pub fn modelloader_test_test_flag_bit_1_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x34;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae10, crate::cell_refs::methods::modelloader_get(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043e990
pub fn modelloader_set_i_post_processing_child_count(e: &mut Engine, this: Ptr) {
    const I_POST_PROCESSING_CHILD_COUNT: u32 = 0x2c;
    const OFFSET_1: u32 = 1;
    let count = e.mem.u32(this.addr() + I_POST_PROCESSING_CHILD_COUNT);
    e.mem.set_u32(
        this.addr() + I_POST_PROCESSING_CHILD_COUNT,
        count.wrapping_add(OFFSET_1),
    );
}

// Typed from 0043eed0
pub fn queued_head_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const P_NPC: u32 = 0x28;
    const FIELD_D0: u32 = 0xd0;
    const QUEUED_HEAD_FORMAT: u32 = 0x0101_6b30;
    let npc = Ptr::<()>::new(e.mem.u32(this.addr() + P_NPC));
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(npc.byte_add(FIELD_D0))
        )
    );
    e.call(0x0040_6d00, &args![buffer, size, QUEUED_HEAD_FORMAT, name]);
    true
}

// Typed from 0043fab0
pub fn modelloader_test_test_flag_bit_1_3(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x120;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae10, crate::cell_refs::methods::modelloader_get(e, crate::word_as(u32::from(flags))); words u32::from(flags))
}

// Typed from 0043fc10
pub fn queued_helmet_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const P_BIPED_ANIM: u32 = 0x28;
    const QUEUED_HELMET_FORMAT: u32 = 0x0101_6b7c;
    let biped = Ptr::<()>::new(e.mem.u32(this.addr() + P_BIPED_ANIM));
    e.call(
        0x0040_6d00,
        &args![buffer, size, QUEUED_HELMET_FORMAT, biped],
    );
    true
}

// Typed from 00440660
pub fn io_task_requeue(e: &mut Engine, this: Ptr, requeue_argument: u32) {
    const TASK_QUEUE: u32 = 0x0120_2d98;
    let manager = e.mem.u32(TASK_QUEUE);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_df40,
        crate::io_tasks::io_manager_requeue_task(
            e,
            crate::word_as(manager),
            crate::word_as(this),
            crate::word_as(requeue_argument)
        )
    );
}

// Typed from 004408d0
pub fn modelloader_invoke_background_clone_queue_add(e: &mut Engine, this: Ptr, task: Ptr) {
    const OFFSET_28: u32 = 0x28;
    let queue = e.mem.u32(this.addr() + OFFSET_28);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2580,
        crate::cell_refs::reference_lifecycle::modelloader_invoke_task_pointer_construct_2(
            e,
            crate::word_as(queue),
            crate::word_as(task)
        )
    );
}

// Typed from 004469c0
pub fn modelloader_construct_2(e: &mut Engine, this: Ptr, animation: Ptr, context: u32) -> Ptr {
    const QUEUED_REPLACEMENT_KF_LIST_VTABLE: u32 = 0x0101_6fc0;
    const P_ANIM: u32 = 0x28;
    const I_POST_PROCESSING_CHILD_COUNT: u32 = 0x2c;
    const I_POST_PROCESSED_CHILD_COUNT: u32 = 0x30;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c590,
        crate::lockfree::queued_files::construct(e, crate::word_as(this), crate::word_as(context))
    );
    e.mem
        .set_u32(this.addr(), QUEUED_REPLACEMENT_KF_LIST_VTABLE);
    e.mem.set_u32(this.addr() + P_ANIM, animation.addr());
    e.mem
        .set_u32(this.addr() + I_POST_PROCESSING_CHILD_COUNT, 0);
    e.mem.set_u32(this.addr() + I_POST_PROCESSED_CHILD_COUNT, 0);
    this
}

// Typed from 00446f70
pub fn modelloader_invoke_clone_thread_call_first(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2600,
        crate::cell_refs::queue::release_first_when_clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2510,
        crate::cell_refs::queue::wait_second(e, crate::word_as(this))
    );
}

// Typed from 00446ff0
pub fn modelloader_invoke_clone_thread_call_first_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2600,
        crate::cell_refs::queue::release_first_when_clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2530,
        crate::cell_refs::queue::release_second(e, crate::word_as(this))
    );
}

// Typed from 00449f50
pub fn modelloader_construct_3(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    const LOCK_FREE_MAP_VTABLE: u32 = 0x0101_72dc;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_c040,
        crate::lockfree::map::construct_model_map(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
    e.mem.set_u32(this.addr(), LOCK_FREE_MAP_VTABLE);
    this
}

// Typed from 00449fa0
pub fn modelloader_construct_4(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    const LOCK_FREE_MAP_VTABLE: u32 = 0x0101_732c;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_c270,
        crate::lockfree::map::construct_kf_model_map(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
    e.mem.set_u32(this.addr(), LOCK_FREE_MAP_VTABLE);
    this
}

// Typed from 0044a100
pub fn modelloader_construct_5(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    const LOCK_FREE_MAP_VTABLE: u32 = 0x0101_737c;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_c920,
        crate::lockfree::map::construct_loaded_file_map(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
    e.mem.set_u32(this.addr(), LOCK_FREE_MAP_VTABLE);
    this
}

// Typed from 0044adf0
pub fn ni_stream_save_binary_u32(e: &mut Engine, stream: Ptr, value: Ptr) {
    let output = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_8b00,
        crate::ai::fields::middle_high_process_get_head_anims(e, crate::word_as(stream))
    )
    .addr();
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_e0f0,
        crate::lockfree::library::write_words(
            e,
            crate::word_as(output),
            crate::word_as(value),
            1u32
        )
    );
}

// Typed from 0044b010
pub fn modelloader_call_member_interlocked_increment(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(this.byte_add(FIELD_C)))
    );
}

// Typed from 0044b050
pub fn modelloader_call_member_interlocked_decrement(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(this.byte_add(FIELD_C)))
    );
}

// Typed from 0044b2a0
pub fn modelloader_call_member_interlocked_increment_2(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(this.byte_add(OFFSET_20)))
    );
}

// Typed from 0044b2e0
pub fn modelloader_call_member_interlocked_decrement_2(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(this.byte_add(OFFSET_20)))
    );
}

// Typed from 0044f650
pub fn modelloader_destruct(e: &mut Engine, this: Ptr) {
    const SETTINGS_VTABLE: u32 = 0x0101_7758;
    const SETTINGS_LIST_OFFSET: u32 = 0x10c;
    e.mem.set_u32(this.addr(), SETTINGS_VTABLE);
    let list = this.byte_add(SETTINGS_LIST_OFFSET);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4c80,
        crate::magic::lifecycle::effectitem_destruct(e, crate::word_as(this))
    );
}

// Typed from 0044f700
pub fn modelloader_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const SETTINGS_VTABLE: u32 = 0x0101_7758;
    const SETTINGS_LIST_OFFSET: u32 = 0x10c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4d00,
        crate::magic::lifecycle::effectitem_construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SETTINGS_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.byte_add(SETTINGS_LIST_OFFSET))
        )
    );
    this
}

// Typed from 004505f0
pub fn ni_node_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BS_TEMP_NODE_MANAGER_VTABLE: u32 = 0x0101_78bc;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(this.addr(), BS_TEMP_NODE_MANAGER_VTABLE);
    this
}

// Typed from 00450620
pub fn bs_temp_node_manager_get_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    const BS_TEMP_NODE_MANAGER_RTTI: u32 = 0x0120_2df8;
    Ptr::<()>::new(BS_TEMP_NODE_MANAGER_RTTI)
}

// Typed from 00450b60
pub fn tes_invoke_listof_beds_and_chairs(e: &mut Engine, this: Ptr) {
    const LISTOF_BEDS_AND_CHAIRS: u32 = 0x94;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(this.addr() + LISTOF_BEDS_AND_CHAIRS)
        )
    );
}

// Typed from 0049ed30
pub fn ni_stencil_property_get_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    const RECORD: u32 = 0x011f_4a0c;
    Ptr::<()>::new(RECORD)
}

// Typed from 0049ed70
pub fn ni_stencil_property_destroy(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_e07c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_92c0,
        crate::dispatch::forward::ni_property_destruct(e, crate::word_as(this))
    );
}

// Typed from 0049f560
pub fn bgsautowater_invoke_field_4(e: &mut Engine, this: Ptr, compare: u32) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const ARGUMENT_3: u32 = 0xc;
    let buffer = e.mem.u32(this.addr().wrapping_add(OFFSET_4));
    let size = e.mem.u32(this.addr().wrapping_add(OFFSET_8));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6f20,
        crate::crt::sort::qsort(
            e,
            crate::word_as(buffer),
            crate::word_as(size),
            crate::word_as(ARGUMENT_3),
            crate::word_as(compare)
        )
    );
}

// Typed from 0049f670
pub fn bgsautowater_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_e128;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_faf0,
        crate::forms::methods::update_release_elements(e, crate::word_as(this), 1u32)
    );
}

// Typed from 004a0eb0
/// Constructs a culling process: the base, its vtable, then its own fields cleared.
pub fn culling_process_construct(e: &mut Engine, this: Ptr, base_argument: u32) -> Ptr {
    const CULLING_PROCESS_VTABLE: u32 = 0x0101_e2ec;
    const OFFSET_90: u32 = 0x90;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_9400,
        crate::culling::process::process_new(
            e,
            crate::word_as(this),
            crate::word_as(base_argument)
        )
    );
    let at = this.addr();
    e.mem.set_u32(at, CULLING_PROCESS_VTABLE);
    e.mem.set_u32(at + OFFSET_90, 0);
    e.mem.set_u32(at + FIELD_BC, 0);
    e.mem.set_u32(at + FIELD_C0, 0);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(at + FIELD_C4),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 004a2cf0
pub fn bgsdecalmanager_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    let slot = this.addr() + FIELD_C;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(slot))
    );
}

// Typed from 004a3b50
pub fn bgsdecalmanager_set_field_4(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    e.mem.set_f32(this.addr() + OFFSET_4, 1.0);
}

// Typed from 004a3fb0
pub fn clear_p_all_collector(e: &mut Engine, this: Ptr, collector: Ptr) {
    const P_ALL_COLLECTOR: u32 = 0xa8;
    const P_CLOSE_COLLECTOR: u32 = 0xa4;
    e.mem
        .set_u32(this.addr() + P_ALL_COLLECTOR, collector.addr());
    e.mem.set_u32(this.addr() + P_CLOSE_COLLECTOR, 0);
}

// Typed from 004a4730
pub fn bgsdecalmanager_construct(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_4: u32 = 8;
    const ARGUMENT_2: u32 = 0x60;
    const ARGUMENT_3: u32 = 8;
    const HIT_CONSTRUCTOR: u32 = 0x004a_3d00;
    let storage = this.addr() + OFFSET_10;
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_e230,
        crate::env::trap::borrow_hit_storage(e, this, storage, argument, ARGUMENT_4)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(storage),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(HIT_CONSTRUCTOR)
        )
    );
    this
}

// Typed from 004a47b0
pub fn bgsdecalmanager_destruct_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 004aaef0
pub fn model_loader_invoke(e: &mut Engine, this: Ptr) {
    let first = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fb80,
        crate::cell_refs::lifecycle::bipedanim_call_member_recursive_lock_enter(
            e,
            crate::word_as(first)
        )
    );
}

// Typed from 004aaf10
pub fn model_loader_invoke_2(e: &mut Engine, this: Ptr) {
    let first = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fba0,
        crate::cell_refs::lifecycle::bipedanim_release(e, crate::word_as(first))
    );
}

// Typed from 004add70
pub fn bipedanim_call_member_field_9c(e: &mut Engine, node: Ptr) {
    const FIELD_9C: u32 = 0x9c;
    let array = node.byte_add(FIELD_9C);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fc80,
        crate::cell_refs::biped_anim::fn_004afc80(e, crate::word_as(array))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fe50,
        crate::cell_refs::reference_streams::bipedanim_update_ni_pointer_differs(
            e,
            crate::word_as(array)
        )
    );
}

// Typed from 004af880
pub fn bipedanim_set_field_43(e: &mut Engine, this: Ptr) {
    const OFFSET_43: u32 = 0x43;
    let address = this.addr().wrapping_add(OFFSET_43);
    let value = e.mem.u8(address);
    e.mem.set_u8(address, value);
}

// Typed from 004afb20
/// Constructs a clone map with `hash_size` buckets: the base, then its vtable.
pub fn clone_map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const CLONE_MAP_VTABLE: u32 = 0x0101_fb8c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_ff30,
        crate::cell_refs::components::bipedanim_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), CLONE_MAP_VTABLE);
    this
}

// Typed from 004afb50
pub fn bipedanim_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const PROCESS_MAP_VTABLE: u32 = 0x0101_fbac;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004b_0030,
        crate::cell_refs::components::bipedanim_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), PROCESS_MAP_VTABLE);
    this
}

// Typed from 004afb80
pub fn bipedanim_call_member_recursive_lock_enter(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(this.byte_add(OFFSET_20)), 0u32)
    );
}

// Typed from 004afba0
pub fn bipedanim_release(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(this.byte_add(OFFSET_20)))
    );
}

// Typed from 004afc20
pub fn bipedanim_destruct_2(e: &mut Engine, this: Ptr) {
    const NODE_ARRAY_VTABLE: u32 = 0x0101_fbcc;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    let block = e.mem.u32(this.addr().wrapping_add(OFFSET_4));
    engine_core::typed_call!(
        crate::garbage::FAMILY,
        0x004b_0220,
        crate::garbage::collector::fn_004b0220(e, crate::word_as(block))
    );
}

// Typed from 004affa0
pub fn bipedanim_destruct_3(e: &mut Engine, this: Ptr) {
    const CLONE_MAP_VTABLE: u32 = 0x0101_fb8c;
    e.mem.set_u32(this.addr(), CLONE_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_0000,
        crate::forms::lifecycle::ni_t_map_base_destruct(e, crate::word_as(this))
    );
}

// Typed from 004b00a0
pub fn bipedanim_destruct_4(e: &mut Engine, this: Ptr) {
    const PROCESS_MAP_VTABLE: u32 = 0x0101_fbac;
    e.mem.set_u32(this.addr(), PROCESS_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_0100,
        crate::forms::lifecycle::ni_t_map_base_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004b0130
pub fn ni_t_pointer_map_tes_object_refr_p_bool_delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u8(item.addr() + OFFSET_8, 0);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cee0,
        crate::game_update::tes_settings::free_node(
            e,
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(item)
        )
    );
}

// Typed from 004d9380
pub fn ragdolldata_clear(e: &mut Engine, this: Ptr) {
    const P_BONE_ARRAY: u32 = 4;
    let bones = e.mem.u32(this.addr() + P_BONE_ARRAY);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(bones))
    );
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u32(this.addr() + P_BONE_ARRAY, 0);
}

// Typed from 004dcce0
pub fn renderer_query_callee(e: &mut Engine, this: Ptr) -> u16 {
    const OFFSET_450: u32 = 0x450;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(this.byte_add(OFFSET_450)))
    )
}

// Typed from 004dd2a0
pub fn renderer_query_adl_free_slot(e: &mut Engine, slot: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_d270,
        crate::cell_refs::methods::renderer_update_free(e, crate::word_as(slot))
    );
    1u32
}

// Typed from 004eba20
pub fn image_space_effect_param_image_space_effect_param(e: &mut Engine, this: u32) -> u32 {
    const IMAGE_SPACE_EFFECT_PARAM_VTABLE: u32 = 0x0102_31cc;
    const OFFSET_4: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    e.mem.set_u32(this, IMAGE_SPACE_EFFECT_PARAM_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_dc90,
        crate::cell_refs::lifecycle::teswater_construct_2(
            e,
            crate::word_as(this + OFFSET_4),
            0u32,
            1u32
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_dcf0,
        crate::cell_refs::lifecycle::teswater_install_table_and_call(
            e,
            crate::word_as(this + OFFSET_14),
            0u32,
            1u32
        )
    );
    this
}

// Typed from 004ebb70
pub fn ni_pointer_update_pointer_temp_construct(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_1: u32 = 1;
    const OFFSET_2: u32 = 2;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u8(this, 0);
    e.mem.set_u8(this + OFFSET_1, 0);
    e.mem.set_u8(this + OFFSET_2, 0);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this + OFFSET_4),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this + OFFSET_8, 0);
    e.mem.set_u32(this + FIELD_C, 0);
    this
}

// Typed from 004ed110
pub fn teswater_query_memory_copy(e: &mut Engine, this: u32, source: u32) -> u32 {
    const ARGUMENT_3: u32 = 0x40;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(this),
            crate::word_as(source),
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 004ed780
pub fn teswater_query_setting_store_float(e: &mut Engine, this: u32, value: f32) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_e290,
        crate::cell_refs::methods::renderer_initialize_step(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    this
}

// Typed from 004ed800
pub fn teswater_construct(e: &mut Engine, this: u32, size: u32) -> u32 {
    const WADING_MAP_VTABLE: u32 = 0x0102_3234;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_db60,
        crate::cell_refs::components::teswater_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this, WADING_MAP_VTABLE);
    this
}

// Typed from 004edc90
pub fn teswater_construct_2(e: &mut Engine, this: u32, first: u32, second: u32) -> u32 {
    const VTABLE: u32 = 0x0102_32bc;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004e_df70, crate::forms::components::construct_2(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); words this, first, second);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 004edcf0
pub fn teswater_install_table_and_call(e: &mut Engine, this: u32, first: u32, second: u32) -> u32 {
    const VTABLE: u32 = 0x0102_32cc;
    engine_core::typed_call!(crate::forms::FAMILY, 0x004e_dfe0, crate::forms::components::construct_3(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); words this, first, second);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00527c00
pub fn exteriorcellloader_construct(e: &mut Engine, this: Ptr, loader: Ptr, data: Ptr) -> Ptr {
    const TASK_VTABLE: u32 = 0x0102_d028;
    const OFFSET_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_0540,
        crate::cell_refs::operations::io_task_construct(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(this.addr(), TASK_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_18, loader.addr());
    e.mem.set_u32(this.addr() + FIELD_1C, data.addr());
    this
}

// Typed from 00527c70
pub fn exteriorcellloader_destruct(e: &mut Engine, this: Ptr) {
    const TASK_VTABLE: u32 = 0x0102_d028;
    const FIELD_1C: u32 = 0x1c;
    e.mem.set_u32(this.addr(), TASK_VTABLE);
    let data = e.mem.u32(this.addr() + FIELD_1C);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(data))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0044_0640,
        crate::dispatch::forward::modelloader_forward_io_task_base_destruct(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00528c70
pub fn exteriorcellloader_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_d078;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u8(this.addr() + FIELD_C, 0);
    this
}

// Typed from 005295c0
pub fn ni_object_destruct(e: &mut Engine, this: Ptr) {
    const BASE_VTABLE: u32 = 0x0102_d1cc;
    const OFFSET_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET_10)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(OFFSET_10)))
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00539fc0
pub fn ni_binary_extra_data_get_rtti(_e: &mut Engine) -> Ptr {
    const BINARY_EXTRA_DATA_RTTI: u32 = 0x011f_4ab8;
    Ptr::<()>::new(BINARY_EXTRA_DATA_RTTI)
}

// Typed from 0053a000
pub fn tesland_destruct(e: &mut Engine, this: Ptr) {
    const BINARY_EXTRA_DATA_VTABLE: u32 = 0x0102_e394;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), BINARY_EXTRA_DATA_VTABLE);
    let data = e.mem.u32(this.addr() + FIELD_C);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(data))
    );
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, this)
    );
}

// Typed from 0053a070
pub fn tesland_initialize_field_10(e: &mut Engine, this: Ptr, size: u32, data: u32) {
    const OFFSET_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr() + OFFSET_10, size);
    e.mem.set_u32(this.addr() + FIELD_C, data);
}

// Typed from 0053ca60
pub fn tesland_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_00e0,
        crate::shader::grass::init_record(e, this)
    );
    this
}

// Typed from 00540720
pub fn tesland_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u8(this.addr() + OFFSET_8, 0);
    this
}

// Typed from 00540800
pub fn tesland_destruct_2(e: &mut Engine, this: Ptr) {
    const BLOCK_ARRAY_VTABLE: u32 = 0x0102_e46c;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), BLOCK_ARRAY_VTABLE);
    let table = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(table))
    );
}

// Typed from 00540a10
pub fn tesland_destruct_3(e: &mut Engine, this: Ptr) {
    const MAP_BASE_VTABLE: u32 = 0x0102_e47c;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 00541a60
pub fn nav_mesh_array_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_bca0,
        crate::pathing::navmesh_arrays::clear(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f830,
        crate::extra_data::arrays::navmesh_array_drop(e, crate::word_as(this))
    );
}

// Typed from 00546890
pub fn tesobjectcell_construct(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(e, crate::word_as(this))
    );
    this
}

// Typed from 0054aa80
pub fn check_within_multi_bound_task_check_within_multi_bound_task(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    node: u32,
) -> Ptr {
    const ARGUMENT_2: u32 = 4;
    const CHECK_WITHIN_MULTI_BOUND_TASK_VTABLE: u32 = 0x0102_ee48;
    const OFFSET_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_24: u32 = 0x24;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_0540,
        crate::cell_refs::operations::io_task_construct(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    e.mem
        .set_u32(this.addr(), CHECK_WITHIN_MULTI_BOUND_TASK_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_18, reference.addr());
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(FIELD_1C)),
            crate::word_as(node)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(OFFSET_20)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.addr() + OFFSET_24, 0);
    let multi_bound = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9920,
        crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound(
            e,
            crate::word_as(reference)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET_20)),
            crate::word_as(multi_bound)
        )
    );
    this
}

// Typed from 0054ab60
pub fn tesobjectcell_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(OFFSET_20)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(FIELD_1C)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0044_0640,
        crate::dispatch::forward::modelloader_forward_io_task_base_destruct(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 0054acf0
pub fn tesobjectcell_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(this), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(OFFSET_4)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.addr() + OFFSET_8, 1);
    this
}

// Typed from 0054ad60
pub fn tesobjectcell_initialize_2(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    const OFFSET_8: u32 = 8;
    const OFFSET_1: u32 = 1;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), count);
    e.mem
        .set_u32(this.addr() + OFFSET_8, count.wrapping_add(OFFSET_1));
    let initial = e.mem.u32(this.addr());
    let maximum = e.mem.u32(this.addr() + OFFSET_8);
    let handle = e
        .call(0x00fd_f0b4, &args![0u32, initial, maximum, 0u32])
        .u32();
    e.mem.set_u32(this.addr() + OFFSET_4, handle);
    this
}

// Typed from 0054adb0
pub fn tesobjectcell_copy_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_9a40,
        crate::scene::helpers::pointer_copy(e, crate::word_as(this), crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_9a40,
        crate::scene::helpers::pointer_copy(
            e,
            crate::word_as(this.byte_add(OFFSET_4)),
            crate::word_as(source.byte_add(OFFSET_4))
        )
    );
    let flag = e.mem.u8(source.addr() + OFFSET_8);
    e.mem.set_u8(this.addr() + OFFSET_8, flag);
    this
}

// Typed from 0054b800
pub fn tesobjectcell_clear(e: &mut Engine, this: Ptr) {
    const FIELD_B8: u32 = 0xb8;
    const FIELD_B4: u32 = 0xb4;
    e.mem.set_f32(this.addr() + FIELD_B8, 0.0);
    e.mem.set_f32(this.addr() + FIELD_B4, 0.0);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ae0, crate::forms::operations::bgsdestructibleobjectform_invoke(e, crate::word_as(this), 0u8); words this, 0u32);
}

// Typed from 00554590
pub fn tesobjectcell_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const WIND_LISTENER_VTABLE: u32 = 0x0102_f10c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_4760,
        crate::havok::wind_listener::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), WIND_LISTENER_VTABLE);
    this
}

// Typed from 005545f0
pub fn tesobjectcell_destruct_2(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e840,
        crate::dispatch::decal_node::destroy_list(e, crate::word_as(this.byte_add(FIELD_C)))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_4650,
        crate::cell_refs::fields::tesobjectcell_write_entity_listener_vtable(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00558d40
pub fn tesobjectcell_construct_3(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const SMALL_CLASS_VTABLE_A: u32 = 0x0102_f2f8;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8eb0,
        crate::cell_refs::components::tesobjectcell_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), SMALL_CLASS_VTABLE_A);
    this
}

// Typed from 00558d70
pub fn tesobjectcell_construct_4(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const SMALL_CLASS_VTABLE_B: u32 = 0x0102_f318;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_8fb0,
        crate::cell_refs::components::tesobjectcell_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), SMALL_CLASS_VTABLE_B);
    this
}

// Typed from 00558da0
pub fn tesobjectcell_construct_5(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const SMALL_CLASS_VTABLE_C: u32 = 0x0102_f338;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_90b0,
        crate::cell_refs::components::tesobjectcell_construct_3(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), SMALL_CLASS_VTABLE_C);
    this
}

// Typed from 00559460
pub fn tesobjectcell_destruct_3(e: &mut Engine, this: Ptr) {
    const NI_T_ARRAY_VTABLE: u32 = 0x0102_f3b8;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), NI_T_ARRAY_VTABLE);
    let buffer = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(buffer))
    );
}

// Typed from 00559780
pub fn bs_scrap_map_new_item(e: &mut Engine, this: Ptr) -> Ptr {
    const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
    const MAP_HEAP: u32 = 0x14;
    const ARGUMENT_2: u32 = 0xc;
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    e.call(
        0x00aa_54a0,
        &args![this.byte_add(MAP_HEAP), ARGUMENT_2, alignment],
    )
    .ptr::<()>()
}

// Typed from 005597a0
pub fn bs_scrap_map_delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    const OFFSET_8: u32 = 8;
    const MAP_HEAP: u32 = 0x14;
    e.mem.set_u8(item.addr() + OFFSET_8, 0);
    e.call(0x00aa_5610, &args![this.byte_add(MAP_HEAP), item]);
}

// Typed from 00559900
pub fn tesobjectcell_initialize_3(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const B_FIRST_AVAIL: u32 = 8;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, crate::word_as(this), crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(this.byte_add(OFFSET_4)),
            crate::word_as(other.byte_add(OFFSET_4))
        )
    );
    let flag = e.mem.u8(other.addr() + B_FIRST_AVAIL);
    e.mem.set_u8(this.addr() + B_FIRST_AVAIL, flag);
    this
}

// Typed from 00559c90
pub fn tesobjectcell_release(e: &mut Engine, this: Ptr, node: Ptr) {
    const M_ELEMENT: u32 = 8;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(node.addr() + M_ELEMENT, 0);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_8310,
        crate::pathing::search::free_item(
            e,
            crate::word_as(this.byte_add(OFFSET_8)),
            crate::word_as(node)
        )
    );
}

// Typed from 00559df0
pub fn tesobjectcell_destruct_4(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_BASE_REFERENCE_REFERENCE_VTABLE: u32 = 0x0102_f428;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem
        .set_u32(this.addr(), NI_T_MAP_BASE_REFERENCE_REFERENCE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 00559ff0
pub fn tesobjectcell_destruct_5(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_BASE_QUEUED_ATTACH_VTABLE: u32 = 0x0102_f468;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem
        .set_u32(this.addr(), NI_T_MAP_BASE_QUEUED_ATTACH_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 0055a0c0
pub fn tesobjectcell_construct_6(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    const B_FIRST_AVAIL: u32 = 8;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(this), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(OFFSET_4)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.addr() + B_FIRST_AVAIL, 0);
    this
}

// Typed from 0055a220
pub fn tesobjectcell_construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0055_a270,
        crate::forms::fallout_shared::construct_member(e, crate::word_as(this))
    );
    this
}

// Typed from 0055e1d0
pub fn tesobjectrefr_set_field_a8(e: &mut Engine, this: Ptr) {
    const FIELD_A8: u32 = 0xa8;
    let count = e.mem.u16(this.addr() + FIELD_A8);
    e.mem.set_u16(this.addr() + FIELD_A8, count.wrapping_sub(1));
}

// Typed from 0055ebf0
pub fn tesobjectrefr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const S_ACTIVE_BONE_COUNT: u32 = 2;
    const S_INACTIVE_BONE_COUNT: u32 = 4;
    const P_REF: u32 = 8;
    const P_OBJ3_D: u32 = 0xc;
    const P_COLLISION_ROOT: u32 = 0x10;
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u16(this.addr() + S_ACTIVE_BONE_COUNT, 0);
    e.mem.set_u16(this.addr() + S_INACTIVE_BONE_COUNT, 0);
    e.mem.set_u32(this.addr() + P_REF, 0);
    e.mem.set_u32(this.addr() + P_OBJ3_D, 0);
    e.mem.set_u32(this.addr() + P_COLLISION_ROOT, 0);
    this
}

// Typed from 00569280
pub fn tesobjectrefr_invoke_lock_set_locked(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    let record = e.mem.u32(this.addr() + FIELD_C);
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_0a90, crate::extra_data::objects::lock_set_locked(e, crate::word_as(record), true); words record, 1u32);
}

// Typed from 0056df00
pub fn tesobjectrefr_query(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x0062_1990, crate::havok::unplaced_a_006::vector_triple_construct(e, crate::word_as(this)); registers this);
    this
}

// Typed from 0056e090
pub fn tesobjectrefr_query_2(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e0b0,
        crate::cell_refs::operations::tesobjectrefr_query_offset(e, crate::word_as(this))
    );
    this
}

// Typed from 0056e140
pub fn tesobjectrefr_update_field_10(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_28: u32 = 0x28;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fc0,
        crate::scene::unplaced_a_004::vec4_zero_fill(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fc0,
        crate::scene::unplaced_a_004::vec4_zero_fill(e, crate::word_as(this.addr() + OFFSET_10))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fc0,
        crate::scene::unplaced_a_004::vec4_zero_fill(e, crate::word_as(this.addr() + OFFSET_20))
    );
    e.mem.set_f32(this.addr(), 1.0);
    e.mem.set_f32(this.addr() + OFFSET_14, 1.0);
    e.mem.set_f32(this.addr() + OFFSET_28, 1.0);
}

// Typed from 0056e2a0
pub fn tesobjectrefr_query_field_10(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_10: u32 = 0x10;
    const OFFSET_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fa0,
        crate::scene::unplaced_a_004::vec4_default_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fa0,
        crate::scene::unplaced_a_004::vec4_default_construct(
            e,
            crate::word_as(this.addr() + OFFSET_10)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fa0,
        crate::scene::unplaced_a_004::vec4_default_construct(
            e,
            crate::word_as(this.addr() + OFFSET_20)
        )
    );
    this
}

// Typed from 0056e900
pub fn tesobjectrefr_query_3(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_5020,
        crate::scene::unplaced_a_004::clear_first_word_after_self(e, crate::word_as(this))
    );
    this
}

// Typed from 005770e0
pub fn tesobjectrefr_query_in_order(e: &mut Engine, this: Ptr, column: u32, row: u32) -> u32 {
    let row_address = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4cf0,
        crate::dispatch::scene::plane(e, crate::word_as(this), crate::word_as(row))
    )
    .addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(row_address), crate::word_as(column))
    )
    .addr()
}

// Typed from 0057a870
pub fn tesobjectrefr_construct_2(e: &mut Engine, this: Ptr, wrapped: u32) -> Ptr {
    const RECORD_TYPE_0X6D: u32 = 0x6d;
    const VTABLE_SAY_TO_RECORD: u32 = 0x0103_0f14;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_ec80, crate::cell_refs::extra_list::extra_data_new(e, crate::word_as(this), crate::word_as(RECORD_TYPE_0X6D)); words this, RECORD_TYPE_0X6D);
    e.mem.set_u32(this.addr(), VTABLE_SAY_TO_RECORD);
    e.mem.set_u32(this.addr() + FIELD_C, wrapped);
    this
}

// Typed from 0057a960
pub fn tesobjectrefr_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_ANIM_NOTE_RECEIVER: u32 = 0x0101_fc74;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_a9d0,
        crate::cell_refs::fields::tesobjectrefr_write_vtable_anim_note_receiver_base(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_ANIM_NOTE_RECEIVER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c700,
        crate::cell_refs::lifecycle::ni_t_primitive_array_construct(
            e,
            crate::word_as(this.addr() + OFFSET_8),
            0u32,
            1u32
        )
    );
    this
}

// Typed from 0057b1d0
pub fn tesobjectrefr_update_field_53c(e: &mut Engine, this: Ptr, height: f32) {
    let height = engine_core::x87::x87_quiet(height);
    const FIELD_53C: u32 = 0x53c;
    let converted = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e90,
        crate::dispatch::math::havok_scale(e, crate::word_as(height))
    );
    e.mem.set_f32(this.addr() + FIELD_53C, converted);
}

// Typed from 0057bd10
pub fn tesobjectrefr_initialize_field_4(e: &mut Engine, this: Ptr, first: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    let at = this.addr();
    e.mem.set_u32(at, first);
    e.mem.set_u8(at + OFFSET_4, 0);
    e.mem.set_u32(at + OFFSET_8, 0);
    this
}

// Typed from 0057c2a0
pub fn tesobjectrefr_query_field_14(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + OFFSET_14),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + OFFSET_18),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 0057c3a0
pub fn ni_pointer_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + OFFSET_14))
    );
}

// Typed from 0057c440
pub fn tesobjectrefr_construct_4(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const VTABLE_BS_MAP_REFR_BOOL: u32 = 0x0103_0f4c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9b40,
        crate::cell_refs::methods::tesobjectcell_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_BS_MAP_REFR_BOOL);
    this
}

// Typed from 0057c530
pub fn tesobjectrefr_invoke_in_order(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_caf0,
        crate::cell_refs::reference_lifecycle::tesobjectrefr_release(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 0057c590
pub fn ni_t_pointer_list_base_add_tail(e: &mut Engine, this: Ptr, item: u32) {
    const OFFSET_8: u32 = 8;
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_fa80,
        crate::dispatch::forward::forward_to_member_allocate_node(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(node + OFFSET_8),
            crate::word_as(item)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9a70,
        crate::cell_refs::cell_queries::fn_00559a70(e, crate::word_as(this), crate::word_as(node))
    );
}

// Typed from 0057c700
pub fn ni_t_primitive_array_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const VTABLE_NI_PRIMITIVE_ARRAY_NOTE_TYPE: u32 = 0x0103_0fac;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_cb70, crate::cell_refs::methods::ni_t_array_construct(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); words this, first, second);
    e.mem
        .set_u32(this.addr(), VTABLE_NI_PRIMITIVE_ARRAY_NOTE_TYPE);
    this
}

// Typed from 0057c780
pub fn tesobjectrefr_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_BS_MAP_REFR_BOOL: u32 = 0x0103_0f4c;
    e.mem.set_u32(this.addr(), VTABLE_BS_MAP_REFR_BOOL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_96a0,
        crate::cell_refs::methods::tesobjectcell_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0057c930
pub fn tesobjectrefr_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_NI_MAP_BASE_REFR_BOOL: u32 = 0x0103_0fb4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_NI_MAP_BASE_REFR_BOOL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 0057ca30
pub fn tesobjectrefr_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE_NI_MAP_BASE_UINT_BOOL: u32 = 0x0103_0fd4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_NI_MAP_BASE_UINT_BOOL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 0086d490
pub fn tes_object_refr_set_angle_on_reference(e: &mut Engine, this: Ptr, angle: Ptr) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    let base = angle.addr();
    let x = e.mem.u32(base);
    let y = e.mem.u32(base + OFFSET_4);
    let z = e.mem.u32(base + OFFSET_8);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5700,
        crate::cell_refs::components::tesobjectrefr_angle(
            e,
            crate::word_as(this),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_54a0, extradataobjects_destruct(Ptr)),
        entry!(0x0043_55f0, extradataobjects_destruct_2(Ptr)),
        entry!(0x0043_5b20, extradataobjects_release(Ptr)),
        entry!(0x0043_5ef0, extradataobjects_destruct_3(Ptr)),
        entry!(0x0043_5f80, extradataobjects_destruct_4(Ptr)),
        entry!(0x0043_6bb0, extradataobjects_destruct_5(Ptr)),
        entry!(0x0043_77f0, extradataobjects_destruct_6(Ptr)),
        entry!(0x0043_7a90, extradataobjects_destruct_7(Ptr)),
        entry!(
            0x0043_8230,
            extradataobjects_update_ni_pointer_assign(Ptr, u32)
        ),
        entry!(0x0043_9260, ni_property_construct(Ptr) -> Ptr),
        entry!(0x0043_9280, ni_property_get_rtti(Ptr) -> Ptr),
        entry!(0x0043_92e0, ni_alpha_property_get_rtti(Ptr) -> Ptr),
        entry!(0x0043_9fd0, ni_property_pointer_list_add_head(Ptr, Ptr)),
        entry!(0x0043_aa40, door_teleport_data_save_game_ov2(Ptr, Ptr)),
        entry!(0x0043_aaa0, door_teleport_data_load_game_ov2(Ptr, Ptr)),
        entry!(0x0043_c3d0, modelloader_test_test_flag_bit_2(Ptr) -> bool),
        entry!(0x0043_c630, modelloader_test_test_flag_bit_4(Ptr) -> bool),
        entry!(0x0043_caf0, modelloader_test_test_flag_bit_4_2(Ptr) -> bool),
        entry!(0x0043_cf40, modelloader_test_test_flag_bit_1(Ptr) -> bool),
        entry!(0x0043_cf90, modelloader_test_test_flag_bit_10(Ptr) -> bool),
        entry!(0x0043_cfb0, modelloader_test_test_flag_bit_20(Ptr) -> bool),
        entry!(0x0043_d490, modelloader_test_test_flag_bit_2_2(Ptr) -> bool),
        entry!(0x0043_d4b0, modelloader_test_test_flag_bit_8(Ptr) -> bool),
        entry!(0x0043_db30, modelloader_construct(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_dc10, modelloader_query_interlocked_increment(Ptr) -> u32),
        entry!(0x0043_dc30, modelloader_query_interlocked_increment_2(Ptr) -> u32),
        entry!(0x0043_e530, modelloader_test_test_flag_bit_1_2(Ptr) -> bool),
        entry!(
            0x0043_e990,
            modelloader_set_i_post_processing_child_count(Ptr)
        ),
        entry!(0x0043_eed0, queued_head_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0043_fab0, modelloader_test_test_flag_bit_1_3(Ptr) -> bool),
        entry!(0x0043_fc10, queued_helmet_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0044_0660, io_task_requeue(Ptr, u32)),
        entry!(
            0x0044_08d0,
            modelloader_invoke_background_clone_queue_add(Ptr, Ptr)
        ),
        entry!(0x0044_69c0, modelloader_construct_2(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0044_6f70, modelloader_invoke_clone_thread_call_first(Ptr)),
        entry!(
            0x0044_6ff0,
            modelloader_invoke_clone_thread_call_first_2(Ptr)
        ),
        entry!(0x0044_9f50, modelloader_construct_3(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0044_9fa0, modelloader_construct_4(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0044_a100, modelloader_construct_5(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0044_adf0, ni_stream_save_binary_u32(Ptr, Ptr)),
        entry!(
            0x0044_b010,
            modelloader_call_member_interlocked_increment(Ptr)
        ),
        entry!(
            0x0044_b050,
            modelloader_call_member_interlocked_decrement(Ptr)
        ),
        entry!(
            0x0044_b2a0,
            modelloader_call_member_interlocked_increment_2(Ptr)
        ),
        entry!(
            0x0044_b2e0,
            modelloader_call_member_interlocked_decrement_2(Ptr)
        ),
        entry!(0x0044_f650, modelloader_destruct(Ptr)),
        entry!(0x0044_f700, modelloader_construct_6(Ptr) -> Ptr),
        entry!(0x0045_05f0, ni_node_construct(Ptr) -> Ptr),
        entry!(0x0045_0620, bs_temp_node_manager_get_rtti(Ptr) -> Ptr),
        entry!(0x0045_0b60, tes_invoke_listof_beds_and_chairs(Ptr)),
        entry!(0x0049_ed30, ni_stencil_property_get_rtti(Ptr) -> Ptr),
        entry!(0x0049_ed70, ni_stencil_property_destroy(Ptr)),
        entry!(0x0049_f560, bgsautowater_invoke_field_4(Ptr, u32)),
        entry!(0x0049_f670, bgsautowater_destruct(Ptr)),
        entry!(0x004a_0eb0, culling_process_construct(Ptr, u32) -> Ptr),
        entry!(0x004a_2cf0, bgsdecalmanager_destruct(Ptr)),
        entry!(0x004a_3b50, bgsdecalmanager_set_field_4(Ptr)),
        entry!(0x004a_3fb0, clear_p_all_collector(Ptr, Ptr)),
        entry!(0x004a_4730, bgsdecalmanager_construct(Ptr, u32) -> Ptr),
        entry!(0x004a_47b0, bgsdecalmanager_destruct_2(Ptr)),
        entry!(0x004a_aef0, model_loader_invoke(Ptr)),
        entry!(0x004a_af10, model_loader_invoke_2(Ptr)),
        entry!(0x004a_dd70, bipedanim_call_member_field_9c(Ptr)),
        entry!(0x004a_f880, bipedanim_set_field_43(Ptr)),
        entry!(0x004a_fb20, clone_map_construct(Ptr, u32) -> Ptr),
        entry!(0x004a_fb50, bipedanim_construct(Ptr, u32) -> Ptr),
        entry!(0x004a_fb80, bipedanim_call_member_recursive_lock_enter(Ptr)),
        entry!(0x004a_fba0, bipedanim_release(Ptr)),
        entry!(0x004a_fc20, bipedanim_destruct_2(Ptr)),
        entry!(0x004a_ffa0, bipedanim_destruct_3(Ptr)),
        entry!(0x004b_00a0, bipedanim_destruct_4(Ptr)),
        entry!(
            0x004b_0130,
            ni_t_pointer_map_tes_object_refr_p_bool_delete_item(Ptr, Ptr)
        ),
        entry!(0x004d_9380, ragdolldata_clear(Ptr)),
        entry!(0x004d_cce0, renderer_query_callee(Ptr) -> u16),
        entry!(0x004d_d2a0, renderer_query_adl_free_slot(Ptr) -> u32),
        entry!(0x004e_ba20, image_space_effect_param_image_space_effect_param(u32) -> u32),
        entry!(0x004e_bb70, ni_pointer_update_pointer_temp_construct(u32) -> u32),
        entry!(0x004e_d110, teswater_query_memory_copy(u32, u32) -> u32),
        entry!(0x004e_d780, teswater_query_setting_store_float(u32, f32) -> u32),
        entry!(0x004e_d800, teswater_construct(u32, u32) -> u32),
        entry!(0x004e_dc90, teswater_construct_2(u32, u32, u32) -> u32),
        entry!(0x004e_dcf0, teswater_install_table_and_call(u32, u32, u32) -> u32),
        entry!(0x0052_7c00, exteriorcellloader_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0052_7c70, exteriorcellloader_destruct(Ptr)),
        entry!(0x0052_8c70, exteriorcellloader_construct_2(Ptr) -> Ptr),
        entry!(0x0052_95c0, ni_object_destruct(Ptr)),
        entry!(0x0053_9fc0, ni_binary_extra_data_get_rtti() -> Ptr),
        entry!(0x0053_a000, tesland_destruct(Ptr)),
        entry!(0x0053_a070, tesland_initialize_field_10(Ptr, u32, u32)),
        entry!(0x0053_ca60, tesland_construct(Ptr) -> Ptr),
        entry!(0x0054_0720, tesland_construct_2(Ptr) -> Ptr),
        entry!(0x0054_0800, tesland_destruct_2(Ptr)),
        entry!(0x0054_0a10, tesland_destruct_3(Ptr)),
        entry!(0x0054_1a60, nav_mesh_array_destruct(Ptr)),
        entry!(0x0054_6890, tesobjectcell_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0054_aa80, check_within_multi_bound_task_check_within_multi_bound_task(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0054_ab60, tesobjectcell_destruct(Ptr)),
        entry!(0x0054_acf0, tesobjectcell_initialize(Ptr) -> Ptr),
        entry!(0x0054_ad60, tesobjectcell_initialize_2(Ptr, u32) -> Ptr),
        entry!(0x0054_adb0, tesobjectcell_copy_construct(Ptr, Ptr) -> Ptr),
        entry!(0x0054_b800, tesobjectcell_clear(Ptr)),
        entry!(0x0055_4590, tesobjectcell_construct_2(Ptr) -> Ptr),
        entry!(0x0055_45f0, tesobjectcell_destruct_2(Ptr)),
        entry!(0x0055_8d40, tesobjectcell_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0055_8d70, tesobjectcell_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0055_8da0, tesobjectcell_construct_5(Ptr, u32) -> Ptr),
        entry!(0x0055_9460, tesobjectcell_destruct_3(Ptr)),
        entry!(0x0055_9780, bs_scrap_map_new_item(Ptr) -> Ptr),
        entry!(0x0055_97a0, bs_scrap_map_delete_item(Ptr, Ptr)),
        entry!(0x0055_9900, tesobjectcell_initialize_3(Ptr, Ptr) -> Ptr),
        entry!(0x0055_9c90, tesobjectcell_release(Ptr, Ptr)),
        entry!(0x0055_9df0, tesobjectcell_destruct_4(Ptr)),
        entry!(0x0055_9ff0, tesobjectcell_destruct_5(Ptr)),
        entry!(0x0055_a0c0, tesobjectcell_construct_6(Ptr, u32) -> Ptr),
        entry!(0x0055_a220, tesobjectcell_construct_7(Ptr) -> Ptr),
        entry!(0x0055_e1d0, tesobjectrefr_set_field_a8(Ptr)),
        entry!(0x0055_ebf0, tesobjectrefr_construct(Ptr) -> Ptr),
        entry!(0x0056_9280, tesobjectrefr_invoke_lock_set_locked(Ptr)),
        entry!(0x0056_df00, tesobjectrefr_query(Ptr) -> Ptr),
        entry!(0x0056_e090, tesobjectrefr_query_2(Ptr) -> Ptr),
        entry!(0x0056_e140, tesobjectrefr_update_field_10(Ptr)),
        entry!(0x0056_e2a0, tesobjectrefr_query_field_10(Ptr) -> Ptr),
        entry!(0x0056_e900, tesobjectrefr_query_3(Ptr) -> Ptr),
        entry!(0x0057_70e0, tesobjectrefr_query_in_order(Ptr, u32, u32) -> u32),
        entry!(0x0057_a870, tesobjectrefr_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0057_a960, tesobjectrefr_construct_3(Ptr) -> Ptr),
        entry!(0x0057_b1d0, tesobjectrefr_update_field_53c(Ptr, f32)),
        entry!(0x0057_bd10, tesobjectrefr_initialize_field_4(Ptr, u32) -> Ptr),
        entry!(0x0057_c2a0, tesobjectrefr_query_field_14(Ptr) -> Ptr),
        entry!(0x0057_c3a0, ni_pointer_destruct(Ptr)),
        entry!(0x0057_c440, tesobjectrefr_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0057_c530, tesobjectrefr_invoke_in_order(Ptr)),
        entry!(0x0057_c590, ni_t_pointer_list_base_add_tail(Ptr, u32)),
        entry!(0x0057_c700, ni_t_primitive_array_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0057_c780, tesobjectrefr_destruct(Ptr)),
        entry!(0x0057_c930, tesobjectrefr_destruct_2(Ptr)),
        entry!(0x0057_ca30, tesobjectrefr_destruct_3(Ptr)),
        entry!(
            0x0086_d490,
            tes_object_refr_set_angle_on_reference(Ptr, Ptr)
        ),
    ]
}
