//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 006286d0
pub fn low_process_get_number_of_items_activated(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_58: u32 = 0x58;
    i32::from_ne_bytes((e.mem.u32(this.addr() + FIELD_58)).to_ne_bytes())
}

// Typed from 006bf8f0
pub fn bs_simple_array_item_change_remove(e: &mut Engine, this: Ptr, index: u32, shrink: bool) {
    const SLOT: u32 = 4;
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 4;
    const I_SIZE: u32 = 8;
    const STEP: u32 = 4;
    const I_RESERVED_SIZE: u32 = 0xc;
    if shrink
        && engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_3170,
            crate::pathing::search::smoother_array_should_shrink(e, crate::word_as(this))
        )
    {
        let new_reserved = engine_core::typed_call!(
            crate::misc_arrays::FAMILY,
            0x0086_9600,
            crate::misc_arrays::arrays::fn_00869600(e, crate::word_as(this))
        );
        let new_buffer = e.vcall(this.addr(), SLOT, &args![new_reserved]).u32();
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer),
                crate::word_as(buffer),
                crate::word_as(index)
            )
        );
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                1u32
            )
        );
        let size = e.mem.u32(this.byte_add(I_SIZE).addr());
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(
                    buffer
                        .wrapping_add(STEP)
                        .wrapping_add(index.wrapping_mul(STRIDE))
                ),
                crate::word_as(size.wrapping_sub(1))
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), new_buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), new_reserved);
    } else {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                1u32
            )
        );
        let size = e.mem.u32(this.byte_add(I_SIZE).addr());
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(this),
                crate::word_as(buffer.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(
                    buffer
                        .wrapping_add(STEP)
                        .wrapping_add(index.wrapping_mul(STRIDE))
                ),
                crate::word_as(size.wrapping_sub(index).wrapping_sub(1))
            )
        );
    }
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    e.mem
        .set_u32(this.byte_add(I_SIZE).addr(), size.wrapping_sub(1));
}

// Typed from 006cfc20
pub fn bs_scrap_array_combat_plan_node_reallocate(
    e: &mut Engine,
    this: Ptr,
    old: u32,
    count: u32,
) -> u32 {
    const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
    const FIELD_10: u32 = 0x10;
    const SHIFT: u32 = 2;
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + FIELD_10);
    let block = e
        .call(0x00aa_54a0, &args![heap, count << SHIFT, alignment])
        .u32();
    let elements = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(block),
            crate::word_as(old),
            crate::word_as(elements << SHIFT)
        )
    );
    let heap = e.mem.u32(this.addr() + FIELD_10);
    e.call(0x00aa_5610, &args![heap, old]);
    block
}

// Typed from 006f2870
pub fn bs_scrap_array_combat_plan_node_allocate(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
    const FIELD_10: u32 = 0x10;
    const SHIFT: u32 = 2;
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let heap = e.mem.u32(this.addr() + FIELD_10);
    e.call(0x00aa_54a0, &args![heap, count << SHIFT, alignment])
        .u32()
}

// Typed from 0087d670
pub fn query_step(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0xa4;
    let actor = this.addr().wrapping_sub(STEP);
    engine_core::typed_call!(
        super::FAMILY,
        0x0087_f9f0,
        super::actor_core_values::base_calculated_level(e, crate::word_as(actor))
    )
}

// Typed from 0087d6d0
pub fn get_step(_e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0xa4;
    this.addr().wrapping_sub(STEP)
}

// Typed from 0087d6f0
pub fn get_offset(_e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_88: u32 = 0x88;
    if this.addr() != 0 {
        this.addr() + FIELD_88
    } else {
        0
    }
}

// Typed from 0087d720
pub fn get_offset_2(_e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_94: u32 = 0x94;
    if this.addr() != 0 {
        this.addr() + FIELD_94
    } else {
        0
    }
}

// Typed from 0087d790
pub fn get_step_2(_e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x88;
    this.addr().wrapping_sub(STEP)
}

// Typed from 0087d7b0
pub fn get_step_3(_e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x94;
    this.addr().wrapping_sub(STEP)
}

// Typed from 0087d830
pub fn actor_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0087_dcb0,
        super::actor_core::destroy(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0087d880
pub fn object_get(_e: &mut Engine, _this: Ptr) -> f32 {
    0.0
}

// Typed from 008a82e0
pub fn invoke_non_player_step(e: &mut Engine, this: Ptr) {
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    if this.addr() != e.mem.u32(PLAYER_CHARACTER) {
        engine_core::typed_call!(
            super::FAMILY,
            0x0087_f800,
            super::actor_core_values::set_editor_location_here(e, crate::word_as(this))
        );
    }
}

// Typed from 008c9d70
pub fn ai_task_thread_on_startup(e: &mut Engine, this: Ptr) {
    const THREAD_ROUTER: u32 = 0x50;
    const SLOT: u32 = 0xc;
    const THREAD_NAME: u32 = 0x0108_5820;
    const SLOT_2: u32 = 4;
    const THREAD_SCRATCH_SIZE: u32 = 0x0001_6800;
    const THREAD_SCRATCH: u32 = 0x74;
    const THREAD_SAFE_FILES_OWNER: u32 = 0x011c_3f2c;
    let router = this.addr() + THREAD_ROUTER;
    let memory_system = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfc0,
        crate::havok::fields::hk_memory_system_get_instance(e)
    );
    e.vcall(memory_system, SLOT, &args![router, THREAD_NAME, 1u32]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_b930,
        crate::havok::lifecycle::hk_base_system_init_thread(e, crate::word_as(router))
    );
    let word = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(router))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(router),
            crate::word_as(word)
        )
    );
    let word = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(router))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(router), crate::word_as(word))
    );
    let allocator = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(router))
    );
    let block = e
        .vcall(allocator, SLOT_2, &args![THREAD_SCRATCH_SIZE])
        .u32();
    e.mem.set_u32(this.addr() + THREAD_SCRATCH, block);
    let router_again = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, router)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_70c0,
        super::lifecycle::ailineartaskthread_invoke_store_word(
            e,
            crate::word_as(router_again),
            crate::word_as(block),
            crate::word_as(THREAD_SCRATCH_SIZE)
        )
    );
    let files = e.mem.u32(THREAD_SAFE_FILES_OWNER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2ee0,
        crate::forms::record_values::tes_data_handler_create_thread_safe_files(
            e,
            crate::word_as(files)
        )
    );
}

// Typed from 008c9e40
pub fn ai_task_thread_on_shutdown(e: &mut Engine, this: Ptr) {
    const THREAD_ROUTER: u32 = 0x50;
    const THREAD_SCRATCH: u32 = 0x74;
    const SLOT: u32 = 8;
    const THREAD_SCRATCH_SIZE: u32 = 0x0001_6800;
    const SLOT_2: u32 = 0x10;
    let router = this.addr() + THREAD_ROUTER;
    let allocator = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(router))
    );
    let block = e.mem.u32(this.addr() + THREAD_SCRATCH);
    e.vcall(allocator, SLOT, &args![block, THREAD_SCRATCH_SIZE]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_b990,
        crate::havok::methods::hk_base_system_quit_thread(e)
    );
    let memory_system = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfc0,
        crate::havok::fields::hk_memory_system_get_instance(e)
    );
    e.vcall(memory_system, SLOT_2, &args![router, 1u32]);
    let router_again = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, router)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_70c0,
        super::lifecycle::ailineartaskthread_invoke_store_word(
            e,
            crate::word_as(router_again),
            0u32,
            0u32
        )
    );
}

// Typed from 008ca3e0
pub fn ai_task_message_pool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a3c0,
        super::fields::ai_task_message_pool_base_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008ca570
pub fn mobile_message_queue_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a520,
        super::fields::message_queue_base_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008ca9e0
pub fn message_construct_copy(e: &mut Engine, this: Ptr, value: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    let place = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_6da0,
        crate::pathing::placement_new::placement_new(
            e,
            crate::word_as(ARGUMENT),
            crate::word_as(this)
        )
    );
    if place == 0 {
        return Ptr::<()>::NULL;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x008c_aa70,
        super::run_008caa70::copy_three_words(e, crate::word_as(place), crate::word_as(value))
    ))
    .ptr::<()>()
}

// Typed from 008d1920
pub fn camerashake_initialize_globals(e: &mut Engine) {
    const SHAKE_MODEL: u32 = 0x011d_fecc;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let model = e.mem.u32(SHAKE_MODEL);
    if model == 0 {
        return;
    }
    let first = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(model))
    );
    let second = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(first))
    );
    let loader = e.mem.u32(MODEL_LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a5e0,
        crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(second))
    );
    e.mem.set_u32(SHAKE_MODEL, 0u32);
}

// Typed from 008d4500
pub fn creature_constructor_ov2(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const MASK: u32 = 0xff;
    const RECORD: u32 = 0x0108_70ac;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0108_70a0;
    const FIELD_88: u32 = 0x88;
    const RECORD_3: u32 = 0x0108_704c;
    const FIELD_94: u32 = 0x94;
    const RECORD_4: u32 = 0x0108_7014;
    const FIELD_A4: u32 = 0xa4;
    const RECORD_5: u32 = 0x0108_6fe4;
    const FIELD_A8: u32 = 0xa8;
    const RECORD_6: u32 = 0x0108_6f9c;
    const ARGUMENT: u32 = 0x3c;
    const FIELD_1B4: u32 = 0x1b4;
    const GLOBAL: u32 = 0x0101_2054;
    const FIELD_1B8: u32 = 0x1b8;
    const FIELD_1BC: u32 = 0x1bc;
    const FIELD_140: u32 = 0x140;
    const FIELD_13C: u32 = 0x13c;
    let base = this.addr();
    engine_core::typed_call!(super::FAMILY, 0x0087_d4a0, super::actor_core::construct(e, crate::word_as(this), crate::word_as(flag & MASK)); words this, flag & MASK);
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    e.mem.set_u32(base + FIELD_88, RECORD_3);
    e.mem.set_u32(base + FIELD_94, RECORD_4);
    e.mem.set_u32(base + FIELD_A4, RECORD_5);
    e.mem.set_u32(base + FIELD_A8, RECORD_6);
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    e.mem.set_u8(base + FIELD_1B4, 0);
    let first = e.mem.f32(GLOBAL);
    e.mem.set_f32(base + FIELD_1B8, first);
    let second = e.mem.f32(GLOBAL);
    e.mem.set_f32(base + FIELD_1BC, second);
    e.mem.set_u32(base + FIELD_140, 0);
    e.mem.set_u32(base + FIELD_13C, 0);
    this
}

// Typed from 008d48d0
pub fn creature_invoke_in_order(e: &mut Engine, this: Ptr, index: u32, value: f32) {
    let value = engine_core::x87::x87_quiet_bits(value.to_bits());
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_0700,
        super::actor_core_values::change_value_490(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value)
        )
    );
}

// Typed from 008d4930
pub fn creature_query_owner_call(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    value: f32,
    extra: u32,
) -> u32 {
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(super::FAMILY, 0x0088_0ad0, super::actor_core_values::change_value(e, crate::word_as(this), crate::word_as(mapped), crate::word_as(engine_core::x87::x87_quiet_bits(value.to_bits())), crate::word_as(extra)); registers this, mapped, engine_core::x87::x87_quiet_bits(value.to_bits()), extra)
    .u32()
}

// Typed from 008d4990
pub fn creature_invoke_in_order_2(e: &mut Engine, this: Ptr, index: u32, value: f32, extra: u32) {
    let value = engine_core::x87::x87_quiet_bits(value.to_bits());
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_0e00,
        super::actor_core_values::change_modifier(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value),
            crate::word_as(extra)
        )
    );
}

// Typed from 008d49f0
pub fn creature_invoke_in_order_3(e: &mut Engine, this: Ptr, index: u32, value: f32, extra: u32) {
    let value = engine_core::x87::x87_quiet_bits(value.to_bits());
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_1130,
        super::actor_core_values::damage_value(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value),
            crate::word_as(extra)
        )
    );
}

// Typed from 008d4a50
pub fn creature_invoke_in_order_4(e: &mut Engine, this: Ptr, index: u32, value: f32) {
    let value = engine_core::x87::x87_quiet_bits(value.to_bits());
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_1360,
        super::actor_core_values::add_value(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value)
        )
    );
}

// Typed from 008d5020
pub fn construct(e: &mut Engine, this: u32) {
    const ARGUMENT: u32 = 0xc;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let held = if block != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_5590,
            super::operations::construct(e, crate::word_as(block))
        )
    } else {
        0u32
    };
    e.mem.set_u32(this, held);
}

// Typed from 008d50a0
pub fn update_free(e: &mut Engine, this: u32) {
    let held = e.mem.u32(this);
    if held != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(held))
        );
        e.mem.set_u32(this, 0);
    }
}

// Typed from 008d50e0
pub fn invoke_held_run(e: &mut Engine, this: u32) {
    let held = e.mem.u32(this);
    if held != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_55b0,
            super::lifecycle::clear(e, crate::word_as(held))
        );
    }
}

// Typed from 008d51f0
pub fn character_progression_q_ready_to_level_up(e: &mut Engine, this: Ptr) -> u8 {
    let address = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    e.mem.u8(address)
}

// Typed from 008d5210
pub fn character_progression_begin_level_up(e: &mut Engine, this: Ptr) {
    const LEVEL_UP_SOUND: u32 = 0x0106_f354;
    const ARGUMENT: u32 = 0x121;
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const FIELD_1: u32 = 1;
    const STEP: u32 = 0x30;
    let address = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    if e.mem.u8(address) == 0 {
        return;
    }
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_7fa0,
        crate::audio::bsaudio::bs_audio_precache(
            e,
            crate::word_as(audio),
            crate::word_as(LEVEL_UP_SOUND),
            crate::word_as(ARGUMENT)
        )
    );
    let player = e.mem.u32(PLAYER_POINTER);
    let level = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0087_f9f0,
        super::actor_core_values::base_calculated_level(e, crate::word_as(player))
    ))
    .u16();
    let next = u32::from(level) + FIELD_1;
    let player = e.mem.u32(PLAYER_POINTER);
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(player))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dfe0, crate::forms::actor_base_data::set_level(e, crate::word_as(base.wrapping_add(STEP)), crate::word_as(next)); words base.wrapping_add(STEP), next);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_6270,
        crate::interface::interface_cpp_p2::interface_create_level_up_menu(e)
    );
}

// Typed from 008d5270
pub fn falloutcharacterprogression_update_player_level(e: &mut Engine, this: Ptr) {
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const FIELD_1: u32 = 1;
    const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
    const PROCESS_LISTS_OBJECT: u32 = 0x011e_0e80;
    const TES_OBJECT: u32 = 0x011e_0a30;
    let player = e.mem.u32(PLAYER_POINTER);
    let level = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0087_f9f0,
        super::actor_core_values::base_calculated_level(e, crate::word_as(player))
    ))
    .u16();
    let next = u32::from(level) + FIELD_1;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_55e0,
        crate::ai::process_actions::test_get_level(e, crate::word_as(data), crate::word_as(next))
    ) {
        return;
    }
    let address = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    e.mem.set_u8(address, 0);
    let handler = e.mem.u32(DATA_HANDLER_POINTER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_14e0,
        crate::forms::record_values::initialize_npc_values(e, crate::word_as(handler))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_5ea0,
        super::process_lists::fn_00975ea0(e, crate::word_as(PROCESS_LISTS_OBJECT))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5920,
        crate::dispatch::operations::initialize_globals_3(e)
    ) != 0
    {
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_0bb0,
            crate::interface::fields::startmenu_write_u8_at_87(e, crate::word_as(menu))
        );
    }
    if (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_4af0,
        crate::cell_refs::tes::fn_00454af0(e, crate::word_as(TES_OBJECT))
    ) != 0)
    {
        let player = e.mem.u32(PLAYER_POINTER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_ed40,
            crate::ai::player_character_p2::player_character_export_progress_data(
                e,
                crate::word_as(player),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 008d5510
pub fn invoke_save_data(e: &mut Engine, this: u32, _unused_1: u32) {
    const OBJECT: u32 = 0x011d_ea3c;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    let player = e.mem.u32(OBJECT);
    let state = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(player),
            crate::word_as(state),
            1u32
        )
    );
    let state = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    let player = e.mem.u32(OBJECT);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(player),
            crate::word_as(state + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 008d5550
pub fn tes_form_load_game_data_old(e: &mut Engine, this: u32, _unused_1: u32, _unused_2: u32) {
    const OBJECT: u32 = 0x011d_ea3c;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    let player = e.mem.u32(OBJECT);
    let state = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(player),
            crate::word_as(state),
            1u32
        )
    );
    let state = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    let player = e.mem.u32(OBJECT);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(player),
            crate::word_as(state + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 008d6000
pub fn followerbarks_update_tick_count(e: &mut Engine, entry: Ptr, speaker: u32, kind: u32) {
    const M_E_BARK_TYPE: u32 = 4;
    const M_T_NO_REPEAT_EXPIRATION: u32 = 8;
    const M_T_NO_OTHER_BARKS_EXPIRATION: u32 = 0xc;
    const STEP: u32 = 0x708;
    e.mem.set_u32(entry.byte_add(M_E_BARK_TYPE).addr(), kind);
    e.mem
        .set_u32(entry.addr(), (Ptr::<()>::new(speaker)).addr());
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    let cooldown = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_5830,
        crate::ai::process_actions::get_u32(e, crate::word_as(kind))
    );
    e.mem.set_u32(
        entry.byte_add(M_T_NO_REPEAT_EXPIRATION).addr(),
        now.wrapping_add(cooldown),
    );
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    e.mem.set_u32(
        entry.byte_add(M_T_NO_OTHER_BARKS_EXPIRATION).addr(),
        now.wrapping_add(STEP),
    );
}

// Typed from 008d6f10
pub fn invoke_mask(e: &mut Engine, this: Ptr, flag: u32) {
    const MASK: u32 = 0xff;
    const ARGUMENT: u32 = 0x0010_0000;
    engine_core::typed_call!(crate::scene::FAMILY, 0x0043_b370, crate::scene::trees::set_flag(e, crate::word_as(this), crate::word_as(flag & MASK), crate::word_as(ARGUMENT)); words this, flag & MASK, ARGUMENT);
}

// Typed from 008d6f50
pub fn invoke_member_test(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_A0: u32 = 0xa0;
    const FIELD_8: u32 = 8;
    const REGISTER_LIST: u32 = 0x011e_0e80;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_2510,
        crate::scene::frame::word_equals(e, crate::word_as(this.addr() + FIELD_A0), 0u32)
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_6bb0,
            crate::ai::run_008d6af0::fn_008d6bb0(e, crate::word_as(this), crate::word_as(object))
        );
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(this.addr() + FIELD_8),
                crate::word_as(object)
            )
        );
        let value = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bbe0,
            crate::draw::packet::camera_port(e, crate::word_as(object))
        );
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00a6_94a0,
            crate::culling::process::set_frustum(
                e,
                crate::word_as(this.addr() + FIELD_8),
                crate::word_as(value)
            )
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_bbc0,
        super::process_lists::visit_level(e, crate::word_as(REGISTER_LIST), crate::word_as(this))
    );
}

// Typed from 008d7de0
pub fn low_process_set_current_action_complete(e: &mut Engine, this: Ptr, on: u8) {
    const FLAG_ACTION_COMPLETE: u32 = 2;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e00, super::actor_update::set_low_process_flag(e, crate::word_as(this), crate::word_as(u32::from(on)), crate::word_as(FLAG_ACTION_COMPLETE)); words this, u32::from(on), FLAG_ACTION_COMPLETE);
}

// Typed from 008d7ea0
pub fn low_process_set_follower(e: &mut Engine, this: Ptr, on: u8) {
    const FLAG_FOLLOWER: u32 = 0x10;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e00, super::actor_update::set_low_process_flag(e, crate::word_as(this), crate::word_as(u32::from(on)), crate::word_as(FLAG_FOLLOWER)); words this, u32::from(on), FLAG_FOLLOWER);
}

// Typed from 008d7f40
pub fn highprocess_update_clock(e: &mut Engine, this: Ptr, delay: f32) {
    const F_DELAY: u32 = 4;
    let now = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    );
    e.mem.set_f32(this.addr(), now);
    e.mem.set_f32(
        this.byte_add(F_DELAY).addr(),
        engine_core::x87::x87_quiet(delay),
    );
}

// Typed from 008d7fe0
pub fn low_process_set_target_activated(e: &mut Engine, this: Ptr, on: u8) {
    engine_core::typed_call!(super::FAMILY, 0x008d_7e00, super::actor_update::set_low_process_flag(e, crate::word_as(this), crate::word_as(u32::from(on)), 1u8); words this, u32::from(on), 1u32);
}

// Typed from 008d8020
pub fn low_process_set_package_done_once(e: &mut Engine, this: Ptr, on: u8) {
    const FLAG_PACKAGE_DONE_ONCE: u32 = 0x20;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e00, super::actor_update::set_low_process_flag(e, crate::word_as(this), crate::word_as(u32::from(on)), crate::word_as(FLAG_PACKAGE_DONE_ONCE)); words this, u32::from(on), FLAG_PACKAGE_DONE_ONCE);
}

// Typed from 008d8080
pub fn low_process_set_locked_location(e: &mut Engine, this: Ptr, on: u8) {
    const FLAG_LOCKED_LOCATION: u32 = 0x80;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e00, super::actor_update::set_low_process_flag(e, crate::word_as(this), crate::word_as(u32::from(on)), crate::word_as(FLAG_LOCKED_LOCATION)); words this, u32::from(on), FLAG_LOCKED_LOCATION);
}

// Typed from 008d80c0
pub fn low_process_set_alert(e: &mut Engine, this: Ptr, on: u8) {
    const FLAG_ALERT: u32 = 8;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e00, super::actor_update::set_low_process_flag(e, crate::word_as(this), crate::word_as(u32::from(on)), crate::word_as(FLAG_ALERT)); words this, u32::from(on), FLAG_ALERT);
}

// Typed from 008d8240
pub fn middle_high_process_is_current_weapon_grenade_or_mine(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD_124: u32 = 0x124;
    const FIELD_125: u32 = 0x125;
    const FIELD_126: u32 = 0x126;
    let grenade = e.mem.u8(this.addr() + FIELD_124);
    let mine = e.mem.u8(this.addr() + FIELD_125);
    let thrown = e.mem.u8(this.addr() + FIELD_126);
    (grenade | mine) | thrown
}

// Typed from 008d8460
pub fn middle_high_process_get_run_once_package_instance_data(e: &mut Engine, this: Ptr) -> Ptr {
    const RUN_ONCE_PACKAGE_OFFSET: u32 = 0xe4;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this.addr() + RUN_ONCE_PACKAGE_OFFSET)
    ))
}

// Typed from 008d8740
pub fn middle_high_process_set_3d_update_flag(e: &mut Engine, this: Ptr, mask: u32) {
    const FIELD_18C: u32 = 0x18c;
    let flags = u32::from(e.mem.u8(this.addr() + FIELD_18C));
    e.mem
        .set_u8(this.addr() + FIELD_18C, (flags | mask).to_le_bytes()[0]);
}

// Typed from 008d8770
pub fn middle_high_process_clear_3d_update_flag(e: &mut Engine, this: Ptr, mask: u32) {
    const FIELD_18C: u32 = 0x18c;
    let flags = u32::from(e.mem.u8(this.addr() + FIELD_18C));
    e.mem.set_u8(
        this.addr() + FIELD_18C,
        flags.wrapping_mul(!mask).to_le_bytes()[0],
    );
}

// Typed from 008d87c0
pub fn middle_high_process_get_3d_update_flag(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_18C: u32 = 0x18c;
    ((u32::from(e.mem.u8(this.addr() + FIELD_18C))) & mask) != 0
}

// Typed from 008d8a60
pub fn middle_high_process_get_weapon_condition_stage(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_244: u32 = 0x244;
    i32::from_ne_bytes((e.mem.u32(this.addr() + FIELD_244)).to_ne_bytes())
}

// Typed from 008d8c00
pub fn middle_high_process_get_lighting_shader_property(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_220: u32 = 0x220;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_220))
    ))
}

// Typed from 008d8ca0
pub fn high_process_mod_number_guards_arresting(e: &mut Engine, this: Ptr, delta: u32) {
    const I_NUMBER_GUARDS_PERSUING: u32 = 0x39c;
    let count = e.mem.u32(this.byte_add(I_NUMBER_GUARDS_PERSUING).addr());
    e.mem.set_u32(
        this.byte_add(I_NUMBER_GUARDS_PERSUING).addr(),
        count.wrapping_add(delta),
    );
}

// Typed from 008d8e60
pub fn high_process_get_sound_handle(e: &mut Engine, this: Ptr, result: Ptr, index: u32) -> Ptr {
    const STRIDE: u32 = 0xc;
    const STEP: u32 = 0x314;
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8900,
        crate::extra_data::access::sound_handle_copy(
            e,
            crate::word_as(result),
            crate::word_as(slot)
        )
    );
    result
}

// Typed from 008d9570
pub fn high_process_set_detection_modifier_timer(e: &mut Engine, this: Ptr) {
    const DETECTION_MODIFIER_SETTING: u32 = 0x011c_d4fc;
    const FIELD_3C0: u32 = 0x3c0;
    let setting = e
        .call(0x0040_3e20, &args![DETECTION_MODIFIER_SETTING])
        .u32();
    let value = e.mem.f32(setting);
    e.mem.set_f32(this.addr() + FIELD_3C0, value);
}

// Typed from 008d95d0
pub fn high_process_get_current_process_anim_idle(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_354: u32 = 0x354;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_354))
    ))
}

// Typed from 008d95f0
pub fn high_process_get_current_process_anim_idle_kf(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_35C: u32 = 0x35c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_35C))
    ))
}

// Typed from 008d96d0
pub fn high_process_remove_post_animation_action(e: &mut Engine, this: Ptr, action: u32) {
    const FIELD_424: u32 = 0x424;
    let current = e.mem.u32(this.addr() + FIELD_424);
    e.mem.set_u32(this.addr() + FIELD_424, (!action) & current);
}

// Typed from 008da3d0
pub fn ni_pointer_query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_124: u32 = 0x124;
    let held = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_124)
    );
    if held == 0 {
        return 0;
    }
    let held = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_124)
    );
    engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(held))
    )
}

// Typed from 008da8b0
pub fn high_process_setup_new_package(e: &mut Engine, this: Ptr) {
    const B_ACTIVATE_ANIM: u32 = 0x375;
    const S_SHOTS_FIRED: u32 = 0x2c0;
    const S_SHOTS_TO_FIRE: u32 = 0x2c2;
    const S_BURSTS_FIRED: u32 = 0x2c4;
    const F_HOLD_ATTACK_TIMER: u32 = 0x2bc;
    const F_SCRIPT_PACKAGE_END_TIME: u32 = 0x378;
    const F_USE_ITEM_TIMER: u32 = 0x2b8;
    const B_STOP: u32 = 0x3a0;
    const F_EVALUATE_ACQUIRE_TIMER: u32 = 0x2e0;
    const B_WEAPON_ALERT_DRAWN: u32 = 0x349;
    const FIELD_194: u32 = 0x194;
    const B_FINISHING_COMBAT_PACKAGE: u32 = 0x3e0;
    engine_core::typed_call!(
        super::FAMILY,
        0x0091_5400,
        super::operations::middle_high_process_setup_new_package(e, crate::word_as(this))
    );
    e.mem.set_u8(this.byte_add(B_ACTIVATE_ANIM).addr(), 0);
    e.mem.set_i16(this.byte_add(S_SHOTS_FIRED).addr(), 0);
    e.mem.set_i16(this.byte_add(S_SHOTS_TO_FIRE).addr(), -1);
    e.mem.set_i16(this.byte_add(S_BURSTS_FIRED).addr(), 0);
    e.mem
        .set_f32(this.byte_add(F_HOLD_ATTACK_TIMER).addr(), 0.0);
    e.mem
        .set_f32(this.byte_add(F_SCRIPT_PACKAGE_END_TIME).addr(), 0.0);
    e.mem.set_f32(this.byte_add(F_USE_ITEM_TIMER).addr(), 0.0);
    e.mem.set_u8(this.byte_add(B_STOP).addr(), 0);
    e.mem
        .set_f32(this.byte_add(F_EVALUATE_ACQUIRE_TIMER).addr(), 0.0);
    e.mem.set_u8(this.byte_add(B_WEAPON_ALERT_DRAWN).addr(), 0);
    e.mem.set_u32(this.addr() + FIELD_194, 0);
    e.mem
        .set_u8(this.byte_add(B_FINISHING_COMBAT_PACKAGE).addr(), 0);
}

// Typed from 008da9f0
pub fn high_process_end_move_message(e: &mut Engine, this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x120;
    e.vcall(this.addr(), SLOT, &args![1u32]);
    if !actor.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3ab0,
            super::actor_pathing::stop_moving(e, crate::word_as(actor))
        );
    }
}

// Typed from 008dae00
pub fn high_process_finish_setup_special_idle(e: &mut Engine, this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x1e4;
    const P_IDLE_TO_PLAY: u32 = 0x350;
    const SLOT_2: u32 = 0x614;
    const ARGUMENT: u32 = 0x10;
    const E_SPECIAL_IDLE_TYPE: u32 = 0x430;
    const FIELD_E0: u32 = 0xe0;
    const VALUE: u32 = 2;
    const SLOT_3: u32 = 0x454;
    const SLOT_4: u32 = 0x388;
    let process = this.addr();
    let animation = e.vcall(actor.addr(), SLOT, &args![]).u32();
    if (animation == 0)
        || ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_IDLE_TO_PLAY).addr()))).is_null())
    {
        return;
    }
    if engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_8f80,
        crate::animation::special::special_idle_working_ov3(e, crate::word_as(animation))
    ) {
        e.vcall(process, SLOT_2, &args![ARGUMENT]);
        return;
    }
    let idle = Ptr::<()>::new(e.mem.u32(this.byte_add(P_IDLE_TO_PLAY).addr()));
    let play_type = e.mem.u32(this.byte_add(E_SPECIAL_IDLE_TYPE).addr());
    let section = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_f160,
        crate::forms::methods::tes_idle_form_get_idle_anim_group_section(e, crate::word_as(idle))
    );
    let idle = Ptr::<()>::new(e.mem.u32(this.byte_add(P_IDLE_TO_PLAY).addr()));
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_7f20,
        crate::animation::special::idle_queue_for_process(
            e,
            crate::word_as(animation),
            crate::word_as(idle),
            crate::word_as(actor),
            crate::word_as(section),
            crate::word_as(play_type)
        )
    );
    e.mem.set_u8(process + FIELD_E0, 0);
    e.mem.set_u32(
        this.byte_add(P_IDLE_TO_PLAY).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem
        .set_u32(this.byte_add(E_SPECIAL_IDLE_TYPE).addr(), VALUE);
    if e.vcall(process, SLOT_3, &args![]).bool() && e.vcall(process, SLOT_4, &args![]).bool() {
        engine_core::typed_call!(
            super::FAMILY,
            0x0089_f580,
            super::actor_p3::fn_0089f580(e, crate::word_as(actor))
        );
    }
}

// Typed from 008dbdc0
pub fn high_process_clear_greeting_info_data(e: &mut Engine, this: Ptr) {
    const P_GREET_TOPIC: u32 = 0x368;
    const P_SUBTITLE_VOICE: u32 = 0x454;
    const M_P_SAY_TO_DIALOGUE_TOPIC: u32 = 0x3e4;
    let topic = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GREET_TOPIC).addr()));
    if !topic.is_null() {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005c_90d0,
            crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                e,
                crate::word_as(topic),
                1u32
            )
        );
    }
    e.mem.set_u32(
        this.byte_add(P_GREET_TOPIC).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u32(
        this.byte_add(P_SUBTITLE_VOICE).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u32(
        this.byte_add(M_P_SAY_TO_DIALOGUE_TOPIC).addr(),
        (Ptr::<()>::NULL).addr(),
    );
}

// Typed from 008dd8a0
pub fn middle_high_process_process_notify(e: &mut Engine, this: Ptr, target: u32) {
    const P_TARGET: u32 = 0x40;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 0x288;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET).addr()))).is_null() {
        e.vcall(this.addr(), SLOT, &args![target]);
    }
    e.vcall(this.addr(), SLOT_2, &args![target, 1u32]);
}

// Typed from 008dd8e0
pub fn high_process_process_alert_behavior(e: &mut Engine, this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x27c;
    const LOW_TARGET: u32 = 0x40;
    const SLOT_2: u32 = 0x8c;
    const SLOT_3: u32 = 0x1e4;
    const SLOT_4: u32 = 0x288;
    let process = this.addr();
    let a = actor.addr();
    let package = e.vcall(process, SLOT, &args![]).u32();
    if package == 0 {
        return;
    }
    engine_core::typed_call!(super::FAMILY, 0x008a_5e40, super::actor_alert::set_alert(e, crate::word_as(actor), 1u8); words actor, 1u32);
    if e.mem.u32(process + LOW_TARGET) == 0 {
        e.vcall(process, SLOT_2, &args![actor]);
    }
    let animation = e.vcall(a, SLOT_3, &args![]).u32();
    if (animation != 0)
        && engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_85f0,
            crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
        )
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008f_f0b0,
            crate::ai::combat_behavior::high_process_find_special_idleto_play(
                e,
                crate::word_as(this),
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    e.vcall(process, SLOT_4, &args![actor, 1u32]);
}

// Typed from 008e5670
pub fn highprocess_query_actor_character_controller(e: &mut Engine, this: Ptr) -> u32 {
    let controller = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if controller != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(controller))
        )
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0045_8b20,
            crate::scene::frame::zero_vector(e)
        )
        .addr()
    }
}

// Typed from 008e56b0
pub fn highprocess_invoke_ni_pointer_set(e: &mut Engine, this: Ptr) {
    const SHAPE_PHANTOM: u32 = 0x434;
    const SLOT: u32 = 0xa0;
    let slot = this.addr() + SHAPE_PHANTOM;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    )) != 0
    {
        let phantom = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        );
        e.vcall(phantom, SLOT, &args![]);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(slot),
                engine_core::Ptr::new(0)
            )
        );
    }
}

// Typed from 008e5700
pub fn highprocess_get_shape_phantom(e: &mut Engine, this: Ptr) -> bool {
    const SHAPE_PHANTOM: u32 = 0x434;
    (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + SHAPE_PHANTOM)
    )) != 0
}

// Typed from 008e7c20
pub fn pathing_request_initialize_offset(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD_8C: u32 = 0x8c;
    const FIELD_99: u32 = 0x99;
    e.mem
        .set_f32(this.addr() + FIELD_8C, engine_core::x87::x87_quiet(value));
    e.mem.set_u8(this.addr() + FIELD_99, 1);
}

// Typed from 008ebb50
pub fn high_process_process_steal(e: &mut Engine, this: Ptr, actor: Ptr) {
    const ARGUMENT: u32 = 0x400;
    const SLOT: u32 = 0x7c8;
    let process = this.addr();
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_e9d0, crate::scripts::fields::tesscriptfunctions_write_u8_at_125_2(e, crate::word_as(actor), 1u8); words actor, 1u32);
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(actor))
    ) {
        engine_core::typed_call!(
            super::FAMILY,
            0x0088_4f80,
            super::actor_p2_speed::clear_cached_speeds(e, crate::word_as(actor))
        );
    }
    e.call(0x008b_39f0, &args![actor, ARGUMENT]);
    if e.vcall(process, SLOT, &args![actor, 0u32]).bool() {
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0049_97b0,
            crate::game_update::readers::is_walking(e, crate::word_as(actor))
        ) {
            engine_core::typed_call!(
                super::FAMILY,
                0x0088_4f80,
                super::actor_p2_speed::clear_cached_speeds(e, crate::word_as(actor))
            );
        }
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_e9d0, crate::scripts::fields::tesscriptfunctions_write_u8_at_125_2(e, crate::word_as(actor), 0u8); words actor, 0u32);
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3a80,
            super::actor_steps::mover_slot_8(e, crate::word_as(actor), crate::word_as(ARGUMENT))
        );
    }
}

// Typed from 008ebbe0
pub fn highprocess_set_process_target(e: &mut Engine, this: Ptr, actor: Ptr) {
    const PROCESS_TARGET: u32 = 0x40;
    const SLOT: u32 = 0x22c;
    const SLOT_2: u32 = 0x33c;
    const SLOT_3: u32 = 0x7c8;
    let process = this.addr();
    let target = e.mem.u32(process + PROCESS_TARGET);
    if target != 0 {
        if !e.vcall(target, SLOT, &args![0u32]).bool() {
            let target = e.mem.u32(process + PROCESS_TARGET);
            e.vcall(
                process,
                SLOT_2,
                &args![
                    actor, target, 0u32, 0u32, 0u32, 0u32, 1u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32
                ],
            );
        } else {
            e.vcall(process, SLOT_3, &args![actor, 0u32]);
        }
    }
}

// Typed from 008ff030
pub fn high_process_skip_fade_in(e: &mut Engine, this: Ptr, actor: u32) {
    const FADE_STATE: u32 = 0x3e8;
    const LIMIT: u32 = 3;
    const FADE_ALPHA: u32 = 0x3ec;
    let base = this.addr();
    let state = e.mem.u32(base + FADE_STATE);
    if (state == 1) || (state == LIMIT) {
        e.mem.set_f32(base + FADE_ALPHA, 1.0);
        e.mem.set_u32(base + FADE_STATE, 0);
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_4640,
            super::actor_magic::update_alpha(e, crate::word_as(actor))
        );
    }
}

// Typed from 00900ec0
pub fn high_process_set_default_head_track_target(e: &mut Engine, this: Ptr, target: u32) {
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    let base = this.addr();
    e.mem.set_u32(base + HEAD_TRACKING_TARGETS, target);
    e.mem.set_u8(base + HEAD_TRACKING_TARGET_FLAGS, 1);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_14d0,
        crate::ai::process_actions::high_process_on_new_head_track_target(e, crate::word_as(this))
    );
    if target != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
}

// Typed from 00900f00
pub fn high_process_set_action_head_track_target(e: &mut Engine, this: Ptr, target: u32) {
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const FIELD_4: u32 = 4;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    const FIELD_1: u32 = 1;
    let base = this.addr();
    e.mem
        .set_u32((base + HEAD_TRACKING_TARGETS) + FIELD_4, target);
    if target != 0 {
        e.mem
            .set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + FIELD_1, 1);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_14d0,
            crate::ai::process_actions::high_process_on_new_head_track_target(
                e,
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    } else {
        e.mem
            .set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + FIELD_1, 0);
    }
}

// Typed from 00901360
pub fn high_process_clear_path_look_target(e: &mut Engine, this: Ptr, target: u32) {
    const FIELD_2AC: u32 = 0x2ac;
    if (e.mem.u32(this.addr() + FIELD_2AC)) == target {
        e.mem.set_u32(this.addr() + FIELD_2AC, 0);
    }
}

// Typed from 00901710
pub fn high_process_set_detection_modifier(e: &mut Engine, this: Ptr, modifier: f32) {
    const SLOT: u32 = 0x4a8;
    const FIELD_3BC: u32 = 0x3bc;
    e.vcall(this.addr(), SLOT, &args![]);
    e.mem.set_f32(this.addr() + FIELD_3BC, modifier);
}

// Typed from 00901740
pub fn highprocess_invoke_package_type(e: &mut Engine, _this: Ptr, actor: u32) {
    const ARGUMENT: u32 = 2;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x2a4;
    const SLOT_2: u32 = 0x214;
    const LIMIT: u32 = 6;
    const SLOT_3: u32 = 0x1dc;
    let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_a2d0,
        crate::forms::record_values::tes_topic_get_topic(
            e,
            crate::word_as(1u32),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32();
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_bd60,
        crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
            e,
            crate::word_as(actor),
            crate::word_as(player)
        )
    );
    if item != 0 {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        );
        e.vcall(process, SLOT, &args![actor, item, 0u32, 1u32, 0u32, 0u32]);
    }
    if e.vcall(actor, SLOT_2, &args![]).u32() == 0 {
        let form = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        if (form == 0)
            || (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(form))
            ))
            .u32()
                != LIMIT)
        {
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            e.vcall(process, SLOT_3, &args![actor, 1u32]);
        }
    }
}

// Typed from 00901990
pub fn high_process_compute_can_respond_to_dialogue_from_npc(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    _unused_2: u32,
) -> bool {
    const SLOT: u32 = 0x52c;
    const SLOT_2: u32 = 0x30c;
    const SLOT_3: u32 = 0x22c;
    let base = this.addr();
    if ((e.vcall(base, SLOT, &args![]).u32() != 0) || e.vcall(base, SLOT_2, &args![]).bool())
        || engine_core::typed_call!(
            super::FAMILY,
            0x008a_78f0,
            super::actor_ammo::should_skip_fall_out_behavior(e, crate::word_as(actor), 1u32)
        )
    {
        return false;
    }
    if e.vcall(base, SLOT_3, &args![]).u32() != 0 {
        let object = e.vcall(base, SLOT_3, &args![]).u32();
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_8610,
            crate::forms::package::is_interrupt_package(e, crate::word_as(object))
        ) {
            return false;
        }
    }
    true
}

// Typed from 00902190
pub fn high_process_create_muzzle_flash(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const FIELD_3D4: u32 = 0x3d4;
    const ARGUMENT: u32 = 0x20;
    let base = this.addr();
    if e.mem.u32(base + FIELD_3D4) != 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let flash = if block != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_acb0,
            super::run_009ba550::muzzle_flash_construct(
                e,
                crate::word_as(block),
                crate::word_as(first),
                crate::word_as(second)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(base + FIELD_3D4, flash);
}

// Typed from 00902230
pub fn high_process_clear_muzzle_flash(e: &mut Engine, this: Ptr) {
    const FIELD_3D4: u32 = 0x3d4;
    let base = this.addr();
    let flash = e.mem.u32(base + FIELD_3D4);
    if flash != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_9f70,
            super::destroy::muzzle_flash_scalar_deleting_destructor(e, crate::word_as(flash), 1u32)
        );
    }
    e.mem.set_u32(base + FIELD_3D4, 0);
}

// Typed from 00903600
pub fn highprocess_query_offset(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    let slot = e
        .call(0x006d_ad90, &args![this.addr() + FIELD_18, argument])
        .u32();
    e.mem.u32(slot)
}

// Typed from 00903bb0
pub fn highprocess_get_package_on_begin(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKAGE_ON_BEGIN: u32 = 0x4c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + PACKAGE_ON_BEGIN)
    ))
}

// Typed from 00903bd0
pub fn highprocess_get_package_on_begin_2(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKAGE_ON_BEGIN: u32 = 0x4c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this.addr() + PACKAGE_ON_BEGIN)
    ))
}

// Typed from 00903cd0
pub fn highprocess_get_package_on_change(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKAGE_ON_CHANGE: u32 = 0x6c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + PACKAGE_ON_CHANGE)
    ))
}

// Typed from 00903cf0
pub fn highprocess_get_package_on_change_2(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKAGE_ON_CHANGE: u32 = 0x6c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this.addr() + PACKAGE_ON_CHANGE)
    ))
}

// Typed from 00903de0
pub fn highprocess_get_package_on_end(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKAGE_ON_END: u32 = 0x5c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + PACKAGE_ON_END)
    ))
}

// Typed from 00903e00
pub fn highprocess_get_package_on_end_2(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKAGE_ON_END: u32 = 0x5c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + PACKAGE_ON_END)
    ))
}

// Typed from 00903e20
pub fn highprocess_get_package_on_end_3(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKAGE_ON_END: u32 = 0x5c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this.addr() + PACKAGE_ON_END)
    ))
}

// Typed from 00905280
pub fn high_process_set_animation(e: &mut Engine, this: Ptr, animation: Ptr) {
    const SLOT: u32 = 0x3ec;
    if (engine_core::typed_call!(
        super::FAMILY,
        0x0060_2150,
        super::actor_frame::process_animation(e, crate::word_as(this))
    ) != 0)
        && animation.is_null()
    {
        e.vcall(this.addr(), SLOT, &args![-1, 0u32]);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0091_fe80,
        super::operations::middle_high_process_set_animation(
            e,
            crate::word_as(this),
            crate::word_as(animation)
        )
    );
}

// Typed from 009052c0
pub fn highprocess_get_offset(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0x54;
    let buffer = e.mem.u32(this.addr() + FIELD_4);
    Ptr::<()>::new(buffer.wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 009052e0
pub fn highprocess_initialize(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let old = e.mem.u32(this.addr());
    let new = e.mem.u32(source.addr());
    if old != new {
        if old != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b050,
                crate::cell_refs::lifecycle::modelloader_call_member_interlocked_decrement(
                    e,
                    crate::word_as(old)
                )
            );
        }
        e.mem.set_u32(this.addr(), new);
        if new != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b010,
                crate::cell_refs::lifecycle::modelloader_call_member_interlocked_increment(
                    e,
                    crate::word_as(new)
                )
            );
        }
    }
    this
}

// Typed from 009056c0
pub fn bst_message_queue_actor_pathing_message_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_5670,
        super::fields::highprocess_write_queue_base_vtable_1(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009057d0
pub fn highprocess_initialize_2(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    const FIELD_14: u32 = 0x14;
    let old = e.mem.u32(this.addr());
    if old != object {
        if old != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(old + FIELD_14))
            );
        }
        e.mem.set_u32(this.addr(), object);
        if object != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_f6e0,
                crate::dispatch::refs::add_reference(e, crate::word_as(object + FIELD_14))
            );
        }
    }
    this
}

// Typed from 00905a10
pub fn highprocess_update_array_is_full(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 4;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, crate::word_as(this))
    ) {
        if e.mem.u32(base + FIELD_C) == 0 {
            let capacity = VALUE;
            let buffer = e.vcall(base, SLOT, &args![capacity]).u32();
            e.mem.set_u32(base + FIELD_4, buffer);
            e.mem.set_u32(base + FIELD_C, capacity);
        } else {
            let capacity = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x009a_3910,
                crate::scene::helpers::array_next_capacity(e, crate::word_as(this))
            );
            let count = e.mem.u32(base + FIELD_8);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_3d30,
                crate::pathing::search::array_grow_3d30(
                    e,
                    crate::word_as(this),
                    crate::word_as(capacity),
                    crate::word_as(count)
                )
            );
            e.mem.set_u32(base + FIELD_C, capacity);
        }
    }
    let count = e.mem.u32(base + FIELD_8).wrapping_add(1);
    e.mem.set_u32(base + FIELD_8, count);
    count.wrapping_sub(1)
}

// Typed from 00905aa0
pub fn highprocess_test_free_list_take(
    e: &mut Engine,
    this: Ptr,
    out_node: Ptr,
    message: Ptr,
) -> bool {
    if !engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cd60,
        crate::pathing::unplaced_a_012::free_list_pop(e, this, out_node)
    ) {
        return false;
    }
    let node = e.mem.u32(out_node.addr());
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_5b00,
        construct_2(e, crate::word_as(node), crate::word_as(message))
    );
    true
}

// Typed from 00905b00
pub fn construct_2(e: &mut Engine, this: Ptr, argument: u32) {
    const ARGUMENT: u32 = 8;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    let place = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_6da0,
        crate::pathing::placement_new::placement_new(
            e,
            crate::word_as(ARGUMENT),
            crate::word_as(this)
        )
    );
    if place != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_9c30,
            crate::pathing::task_messages::message_copy(
                e,
                crate::word_as(place),
                crate::word_as(argument)
            )
        );
    }
}

// Typed from 00906130
pub fn lip_task_map_iterator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6110,
        super::fields::lipsyncbackgroundmanager_write_lip_task_map_iterator_vtable(
            e,
            crate::word_as(this)
        )
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009063b0
pub fn lock_free_map_query_lock(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    third: u32,
    flag: u32,
) -> u8 {
    const LOCK_OFFSET: u32 = 0x20;
    const MASK: u32 = 0xff;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(this + LOCK_OFFSET), 0u32)
    );
    let inner = engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_9f80,
        crate::lockfree::map::interface_of(e, crate::word_as(this))
    )
    .addr();
    let answer = e
        .call(
            0x0044_d070,
            &args![inner, first, second, third, flag & MASK],
        )
        .u8();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(this + LOCK_OFFSET))
    );
    answer
}

// Typed from 009067f0
pub fn lock_free_map_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0090_64e0,
        crate::lockfree::map::destroy_lip_task_map(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00914be0
pub fn middle_high_process_handle_deleted_reference(e: &mut Engine, this: Ptr, reference: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    const FIELD_E4: u32 = 0xe4;
    const SLOT_2: u32 = 0x270;
    let process = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_5ec0,
        super::actor_package::handle_deleted_reference(
            e,
            crate::word_as(process + FIELD_4),
            crate::word_as(reference)
        )
    );
    let package = engine_core::typed_call!(
        super::FAMILY,
        0x008d_0430,
        super::base_process::running_package_word(e, crate::word_as(process))
    );
    if package != 0 {
        e.vcall(package, SLOT, &args![reference]);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_5ec0,
        super::actor_package::handle_deleted_reference(
            e,
            crate::word_as(process + FIELD_E4),
            crate::word_as(reference)
        )
    );
    let data = e.vcall(process, SLOT_2, &args![]).u32();
    if data != 0 {
        e.vcall(data, SLOT, &args![reference]);
    }
}

// Typed from 0091ebb0
pub fn middle_high_process_set_run_once_package(
    e: &mut Engine,
    this: Ptr,
    package: u32,
    source: u32,
) {
    const SLOT: u32 = 0x214;
    const SLOT_2: u32 = 0x12c;
    const FIELD_E4: u32 = 0xe4;
    const SLOT_3: u32 = 0x4a0;
    let p = this.addr();
    if package == 0 {
        e.vcall(p, SLOT, &args![]);
        e.vcall(p, SLOT_2, &args![0u32]);
    } else {
        let initial = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_59e0,
            crate::forms::package_place::compute_initial_target(
                e,
                crate::word_as(package),
                crate::word_as(source)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_6080,
            super::actor_package::init_from_package(
                e,
                crate::word_as(p + FIELD_E4),
                crate::word_as(package),
                crate::word_as(initial)
            )
        );
    }
    e.vcall(p, SLOT_3, &args![]);
}

// Typed from 0091ec70
pub fn middle_high_process_get_instance_data_that_is_running(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x20c;
    const SLOT_2: u32 = 0x270;
    let p = this.addr();
    if e.vcall(p, SLOT, &args![]).u32() != 0 {
        e.vcall(p, SLOT_2, &args![]).u32()
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_0430,
            super::base_process::running_package_word(e, crate::word_as(p))
        )
    }
}

// Typed from 0091ecb0
pub fn middle_high_process_get_actor_package_that_is_running(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x20c;
    const FIELD_E4: u32 = 0xe4;
    const FIELD_4: u32 = 4;
    let p = this.addr();
    if e.vcall(p, SLOT, &args![]).u32() != 0 {
        p + FIELD_E4
    } else {
        p + FIELD_4
    }
}

// Typed from 0091ee70
pub fn middle_high_process_clear_run_once_package(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x20c;
    const FIELD_E4: u32 = 0xe4;
    const SLOT_2: u32 = 0x244;
    let p = this.addr();
    let running = e.vcall(p, SLOT, &args![]).u32() != 0;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_5ef0,
        super::actor_package::clear(e, crate::word_as(p + FIELD_E4))
    );
    if running {
        e.vcall(p, SLOT_2, &args![]);
    }
}

// Typed from 0091ef10
pub fn middle_high_process_set_procedure_index_running(e: &mut Engine, this: Ptr, index: u32) {
    const SLOT: u32 = 0x27c;
    const SLOT_2: u32 = 0x20c;
    const SLOT_3: u32 = 0x218;
    const SLOT_4: u32 = 0x238;
    const SLOT_5: u32 = 0x280;
    const SLOT_6: u32 = 0x284;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    if e.vcall(p, SLOT_2, &args![]).u32() != 0 {
        e.vcall(p, SLOT_3, &args![index]);
    } else {
        e.vcall(p, SLOT_4, &args![index]);
    }
    if package != 0 {
        let kind = engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(package))
        );
        let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a820,
            crate::ai::combat_behavior::procedure_get_procedure_count(e, crate::word_as(kind))
        ))
        .i32();
        if (i32::from_ne_bytes(e.vcall(p, SLOT_5, &args![]).u32().to_ne_bytes())) >= count {
            e.vcall(
                p,
                SLOT_6,
                &args![u32::from_ne_bytes(count.wrapping_sub(1).to_ne_bytes())],
            );
        }
    }
}

// Typed from 0091efc0
pub fn middle_high_process_end_move_message(e: &mut Engine, _this: Ptr, actor: u32) {
    if actor != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3ab0,
            super::actor_pathing::stop_moving(e, crate::word_as(actor))
        );
    }
}

// Typed from 00921e30
pub fn middlehighprocess_query_animation_call(e: &mut Engine, this: u32) -> u32 {
    const FIELD_124: u32 = 0x124;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this + FIELD_124)
    )) == 0
    {
        return 0;
    }
    let first = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this + FIELD_124)
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_0e40,
        crate::animation::anim_object::idle_sequence(e, crate::word_as(first))
    )
    .addr()
}

// Typed from 00924080
pub fn middlehighprocess_get_slot(e: &mut Engine, this: Ptr, first: u32, second: u8) -> u32 {
    const SLOT: u32 = 0x22c;
    const SLOT_2: u32 = 0x814;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    if package == 0 {
        return 0;
    }
    let result = e
        .vcall(p, SLOT_2, &args![first, package, u32::from(second)])
        .u32();
    if second == 0 {
        e.mem.set_u32(p + FIELD_44, result);
    } else {
        e.mem.set_u32(p + FIELD_48, result);
    }
    result
}

// Typed from 00928d20
pub fn middle_high_process_set_should_refresh_magic_shaders_effects(
    e: &mut Engine,
    this: Ptr,
    a: u8,
    b: u8,
    c: u8,
) {
    const FIELD_17C: u32 = 0x17c;
    const FIELD_17D: u32 = 0x17d;
    const FIELD_17E: u32 = 0x17e;
    const FIELD_17F: u32 = 0x17f;
    let p = this.addr();
    e.mem.set_u8(p + FIELD_17C, 1);
    let value = e.mem.u8(p + FIELD_17D) | b;
    e.mem.set_u8(p + FIELD_17D, value);
    let value = e.mem.u8(p + FIELD_17E) | a;
    e.mem.set_u8(p + FIELD_17E, value);
    let value = e.mem.u8(p + FIELD_17F) | c;
    e.mem.set_u8(p + FIELD_17F, value);
}

// Typed from 00929280
pub fn middle_high_process_get_face_animation_data(e: &mut Engine, this: Ptr, actor: u32) -> u32 {
    const SLOT: u32 = 0x1d0;
    const FIELD_178: u32 = 0x178;
    let p = this.addr();
    if e.vcall(actor, SLOT, &args![]).u32() == 0 {
        e.mem.set_u32(p + FIELD_178, 0);
        return 0;
    }
    if e.mem.u32(p + FIELD_178) == 0 {
        let data = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_6420,
            crate::cell_refs::methods::tes_object_refr_get_face_animation_data(
                e,
                crate::word_as(actor),
                0u32
            )
        );
        e.mem.set_u32(p + FIELD_178, data);
    }
    e.mem.u32(p + FIELD_178)
}

// Typed from 00929390
pub fn middlehighprocess_get(_e: &mut Engine, a: u32, b: u32) -> bool {
    (a & b) != 0
}

// Typed from 0092adb0
pub fn middle_high_process_process_patrol_init(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    data: u32,
) -> bool {
    const SLOT: u32 = 0x22c;
    const SLOT_2: u32 = 0x284;
    const SLOT_3: u32 = 0x858;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    if !(engine_core::typed_call!(
        super::FAMILY,
        0x009f_2ba0,
        super::operations::patrol_actor_package_data_init(
            e,
            crate::word_as(data),
            crate::word_as(actor),
            crate::word_as(package)
        )
    ) != 0)
    {
        e.vcall(p, SLOT_2, &args![u32::MAX]);
        return false;
    }
    e.vcall(p, SLOT_3, &args![actor, data]);
    true
}

// Typed from 0092b440
pub fn middlehighprocess_get_offset(e: &mut Engine, this: u32) -> u32 {
    const FIELD_5: u32 = 5;
    u32::from(e.mem.u8(this + FIELD_5))
}

// Typed from 0092b550
pub fn middlehighprocess_get_offset_2(e: &mut Engine, this: u32) -> u32 {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this + FIELD_4)
    )
}

// Typed from 0092c890
pub fn middlehighprocess_invoke_cell_release(e: &mut Engine, this: u32) {
    let held = e.mem.u32(this);
    if held != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_0ef0,
            crate::forms::operations::interlocked_decrement_invoke_step(e, crate::word_as(held))
        );
    }
}

// Typed from 0092c8b0
pub fn middlehighprocess_update_cell_release(e: &mut Engine, this: u32, value: u32) -> u32 {
    if e.mem.u32(this) != value {
        let held = e.mem.u32(this);
        if held != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_0ef0,
                crate::forms::operations::interlocked_decrement_invoke_step(
                    e,
                    crate::word_as(held)
                )
            );
        }
        e.mem.set_u32(this, value);
        let held = e.mem.u32(this);
        if held != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0092_c870,
                crate::cell_refs::queue::add_ref(e, crate::word_as(held))
            );
        }
    }
    this
}

// Typed from 0092c900
pub fn middlehighprocess_update_cell_release_2(e: &mut Engine, this: u32, source: u32) -> u32 {
    if e.mem.u32(this) != e.mem.u32(source) {
        let held = e.mem.u32(this);
        if held != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_0ef0,
                crate::forms::operations::interlocked_decrement_invoke_step(
                    e,
                    crate::word_as(held)
                )
            );
        }
        let value = e.mem.u32(source);
        e.mem.set_u32(this, value);
        let held = e.mem.u32(this);
        if held != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0092_c870,
                crate::cell_refs::queue::add_ref(e, crate::word_as(held))
            );
        }
    }
    this
}

// Typed from 0093a5a0
pub fn camera_caster_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_08d0,
        crate::havok::camera_caster::camera_caster_release(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0093a660
pub fn player_character_remove_actor_from_playercombat_list(e: &mut Engine, this: Ptr, actor: Ptr) {
    const P_COMBAT_GROUP: u32 = 0xd64;
    let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
    if !group.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_6500,
            super::combat_roster::remove_target(e, crate::word_as(group), actor)
        );
    }
}

// Typed from 0093a690
pub fn player_character_add_actor_to_player_combat_list(e: &mut Engine, this: Ptr, actor: Ptr) {
    const P_COMBAT_GROUP: u32 = 0xd64;
    const COMBAT_MANAGER: u32 = 0x011f_1958;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()))).is_null() {
        let manager = e.mem.u32(COMBAT_MANAGER);
        let group = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_1e80,
            crate::ai::combat_behavior::combat_manager_create_combat_group(
                e,
                crate::word_as(manager)
            )
        ))
        .ptr::<()>();
        e.mem
            .set_u32(this.byte_add(P_COMBAT_GROUP).addr(), group.addr());
        let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_67d0,
            super::group::add_member(e, crate::word_as(group), crate::word_as(this))
        );
    }
    let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_6410,
        super::combat_roster::add_target(e, crate::word_as(group), actor)
    );
}

// Typed from 0093ab30
pub fn playercharacter_invoke_record(e: &mut Engine, this: Ptr, actor_value: u32) {
    const RECORD: u32 = 0x011f_2250;
    const SLOT: u32 = 0x33c;
    let flag = engine_core::typed_call!(crate::game_update::FAMILY, 0x0052_5430, crate::game_update::readers::word_8_set(e, crate::word_as(RECORD)); registers RECORD).u8();
    let cost = e
        .call(0x0066_dca0, &args![actor_value, flag, 0.0f32, 0u32])
        .f32();
    e.vcall(this.addr(), SLOT, &args![cost]);
}

// Typed from 0093dd20
pub fn playercharacter_invoke_mask(e: &mut Engine, this: Ptr) {
    const MASK: u16 = 0xcc00;
    const MASK_2: u16 = 0x400;
    const P_ACTOR_MOVER: u32 = 0x190;
    const SLOT: u32 = 0xc;
    let flags = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0088_46e0,
        super::actor_frame::mover_flags(e, crate::word_as(this))
    ))
    .u16();
    let value = (flags & MASK) | MASK_2;
    let mover = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTOR_MOVER).addr()))).addr();
    e.vcall(mover, SLOT, &args![u32::from(value)]);
}

// Typed from 0093e750
pub fn playercharacter_initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x011a_c3a4;
    const GLOBAL_2: u32 = 0x011a_c3a8;
    let value = e.mem.f32(GLOBAL);
    e.mem.set_f32(GLOBAL_2, value);
}

// Typed from 0093e840
pub fn playercharacter_invoke_global(e: &mut Engine, this: Ptr) {
    const GLOBAL: u32 = 0x011a_c3a8;
    let multiplier = e.mem.f32(GLOBAL);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4db0,
        crate::bs_core::bstimer::bs_timer_set_global_time_multiplier(
            e,
            crate::word_as(this),
            crate::word_as(multiplier),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00944270
pub fn playercharacter_read_global(e: &mut Engine) -> u8 {
    const GLOBAL: u32 = 0x011d_8a80;
    const FIELD_4CD: u32 = 0x4cd;
    let object = e.mem.u32(GLOBAL);
    if object == 0 {
        0
    } else {
        e.mem.u8(object + FIELD_4CD)
    }
}

// Typed from 009442e0
pub fn playercharacter_set_f_time_since_last_ammo_regen_tick(
    e: &mut Engine,
    this: Ptr,
    value: f32,
) {
    const F_TIME_SINCE_LAST_AMMO_REGEN_TICK: u32 = 0x1f4;
    e.mem.set_f32(
        this.byte_add(F_TIME_SINCE_LAST_AMMO_REGEN_TICK).addr(),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 009443c0
pub fn playercharacter_get_bool(e: &mut Engine, _this: Ptr) -> bool {
    const GLOBAL: u32 = 0x011d_ea2b;
    const GLOBAL_2: u32 = 0x011d_ea29;
    (e.mem.u8(GLOBAL) != 0) || (e.mem.u8(GLOBAL_2) != 0)
}

// Typed from 00944480
pub fn playercharacter_unsigned_int(e: &mut Engine, this: Ptr, low: i32, high: i32) -> i32 {
    let span = high.wrapping_sub(low);
    let drawn = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_5230, crate::bs_core::bsrandom::bs_random_unsigned_int(e,crate::word_as(this),crate::word_as(span)); registers this, span).i32();
    drawn.wrapping_add(low)
}

// Typed from 009444a0
pub fn playercharacter_read_global_2(e: &mut Engine) -> u8 {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_204: u32 = 0x204;
    let object = e.mem.u32(GLOBAL);
    if object == 0 {
        0
    } else {
        e.mem.u8(object + FIELD_204)
    }
}

// Typed from 00948000
pub fn playercharacter_construct(e: &mut Engine, this: Ptr, reference: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), reference);
    if reference != 0 {
        let value = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9080,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_unnamed_b(
                e,
                crate::word_as(reference)
            )
        );
        e.mem.set_u32(this.addr() + FIELD_4, value);
    }
    this
}

// Typed from 0094c490
pub fn actor_value_owner_query_get_modifier(e: &mut Engine, this: Ptr, actor_value: u32) -> f32 {
    const ACTOR_VALUE_OWNER: u32 = 0xa4;
    const ARGUMENT: u32 = 2;
    let player = this.addr().wrapping_sub(ACTOR_VALUE_OWNER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_c3d0,
        crate::ai::player_character::fn_0094c3d0(
            e,
            crate::word_as(player),
            crate::word_as(ARGUMENT),
            crate::word_as(actor_value)
        )
    )
}

// Typed from 0094c4c0
pub fn actor_value_owner_query_get_modifier_2(e: &mut Engine, this: Ptr, actor_value: u32) -> f32 {
    const ACTOR_VALUE_OWNER: u32 = 0xa4;
    let player = this.addr().wrapping_sub(ACTOR_VALUE_OWNER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_c3d0,
        crate::ai::player_character::fn_0094c3d0(
            e,
            crate::word_as(player),
            crate::word_as(1u32),
            crate::word_as(actor_value)
        )
    )
}

// Typed from 0094c8e0
pub fn player_character_set_selected_spell(e: &mut Engine, this: Ptr, spell: u32) {
    const P_SELECTED_SPELL: u32 = 0x6ec;
    let current = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SELECTED_SPELL).addr()));
    if current.addr() == spell {
        return;
    }
    if !current.is_null() {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040b800, crate::magic::effect_updates::magic_item_unload(e, crate::word_as(current), crate::word_as(1u32)); registers current, 1u32);
    }
    e.mem.set_u32(
        this.byte_add(P_SELECTED_SPELL).addr(),
        (Ptr::<()>::new(spell)).addr(),
    );
    let selected = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SELECTED_SPELL).addr()));
    if !selected.is_null() {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040a420, crate::magic::effect_updates::magic_item_preload(e, crate::word_as(selected), crate::word_as(0u32)); registers selected, 0u32);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_1f90,
        crate::ai::process_tasks::player_character_reset_magic_cast_sound(e, crate::word_as(this))
    );
}

// Typed from 0094dbb0
pub fn playercharacter_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0103_0cdc;
    const GLOBAL: u32 = 0x0126_8280;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0056_e690,
        crate::forms::unplaced_a_005::creature_notes_misc::bhk_convex_shape_construct(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    let count = e.mem.u32(GLOBAL);
    e.mem.set_u32(GLOBAL, count.wrapping_add(1));
    this
}

// Typed from 0094eaf0
pub fn playercharacter_update_slot(e: &mut Engine, _this: Ptr, object: Ptr, flag: bool) {
    const SLOT: u32 = 0x9c;
    const NODE_CAMERA_3RD_SLOT: u32 = 0x011e_07d4;
    if flag {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), 1u8); words object, 1u32);
    }
    let name = engine_core::typed_call!(
        super::FAMILY,
        0x0094_eb30,
        super::fields::playercharacter_read_node_name_eb30(e)
    );
    let found = e.vcall(object.addr(), SLOT, &args![name]).u32();
    e.mem.set_u32(NODE_CAMERA_3RD_SLOT, found);
}

// Typed from 009508f0
pub fn playercharacter_invoke_slot(e: &mut Engine, this: Ptr, first: u32, amount: f32) {
    const SLOT: u32 = 0x22c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0089_8650,
        super::actor_p3::fn_00898650(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(amount)
        )
    );
    e.vcall(this.addr(), SLOT, &args![0u32]);
}

// Typed from 00950a10
pub fn playercharacter_query_p_inventory_animation(e: &mut Engine, this: Ptr) -> u32 {
    const P_INVENTORY_ANIMATION: u32 = 0x6a0;
    const P1ST_PERSON_ANIMATION: u32 = 0x690;
    const FIELD_64A: u32 = 0x64a;
    let player = this.addr();
    let inventory = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_INVENTORY_ANIMATION).addr()))).addr();
    if inventory != 0 {
        return inventory;
    }
    let first_person =
        (Ptr::<()>::new(e.mem.u32(this.byte_add(P1ST_PERSON_ANIMATION).addr()))).addr();
    if (e.mem.u8(player + FIELD_64A) == 0) && (first_person != 0) {
        return first_person;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_70d0,
        super::actor_frame::actor_animation(e, crate::word_as(player))
    )
}

// Typed from 00950a90
pub fn playercharacter_query_p1st_person_biped_anim(e: &mut Engine, this: Ptr) -> u32 {
    const P1ST_PERSON_BIPED_ANIM: u32 = 0x68c;
    const FIELD_64A: u32 = 0x64a;
    let player = this.addr();
    let biped = (Ptr::<()>::new(e.mem.u32(this.byte_add(P1ST_PERSON_BIPED_ANIM).addr()))).addr();
    if (e.mem.u8(player + FIELD_64A) == 0) && (biped != 0) {
        biped
    } else {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9f90,
            crate::scripts::fields::tesscriptfunctions_read_u32_at_1b4(e, crate::word_as(player))
        )
    }
}

// Typed from 00950b00
pub fn player_character_get_biped(e: &mut Engine, this: Ptr, first_person: u8) -> u32 {
    const P1ST_PERSON_BIPED_ANIM: u32 = 0x68c;
    if first_person != 0 {
        (Ptr::<()>::new(e.mem.u32(this.byte_add(P1ST_PERSON_BIPED_ANIM).addr()))).addr()
    } else {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9f90,
            crate::scripts::fields::tesscriptfunctions_read_u32_at_1b4(e, crate::word_as(this))
        )
    }
}

// Typed from 00950b30
pub fn player_character_is_1st_person_biped(e: &mut Engine, this: Ptr, biped: u32) -> bool {
    const P1ST_PERSON_BIPED_ANIM: u32 = 0x68c;
    let own = (Ptr::<()>::new(e.mem.u32(this.byte_add(P1ST_PERSON_BIPED_ANIM).addr()))).addr();
    (own != 0) && (own == biped)
}

// Typed from 009526b0
pub fn player_character_is_god_mode(e: &mut Engine) -> u8 {
    const GOD_MODE_SETTING: u32 = 0x011e_0894;
    const GOD_MODE_BYTE: u32 = 0x011e_07ba;
    let at = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(GOD_MODE_SETTING))
    );
    if e.mem.u8(at) != 0 {
        1
    } else {
        e.mem.u8(GOD_MODE_BYTE)
    }
}

// Typed from 009526f0
pub fn player_character_is_demigod_mode(e: &mut Engine) -> u8 {
    const GOD_MODE_SETTING: u32 = 0x011e_0894;
    const DEMIGOD_MODE_BYTE: u32 = 0x011e_07bb;
    let at = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(GOD_MODE_SETTING))
    );
    if e.mem.u8(at) != 0 {
        1
    } else {
        e.mem.u8(DEMIGOD_MODE_BYTE)
    }
}

// Typed from 009529d0
pub fn player_character_set_active_quest(e: &mut Engine, this: Ptr, quest: u32) {
    const P_ACTIVE_QUEST: u32 = 0x6b8;
    const QUEST_TARGET_LIST: u32 = 0x6c4;
    let player = this.addr();
    if quest != ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTIVE_QUEST).addr()))).addr()) {
        e.mem.set_u32(
            this.byte_add(P_ACTIVE_QUEST).addr(),
            (Ptr::<()>::new(quest)).addr(),
        );
        if quest == 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(player + QUEST_TARGET_LIST))
            );
        }
    }
}

// Typed from 00952ba0
pub fn player_character_get_current_target_list(e: &mut Engine, this: Ptr) -> u32 {
    const P_ACTIVE_QUEST: u32 = 0x6b8;
    const FIELD_206: u32 = 0x206;
    const FIELD_6C4: u32 = 0x6c4;
    const FIELD_6BC: u32 = 0x6bc;
    let player = this.addr();
    let quest = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTIVE_QUEST).addr()))).addr();
    if quest == 0 {
        return 0;
    }
    let dirty = e.mem.u8(player + FIELD_206) != 0;
    if dirty
        || !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_efd0,
            crate::forms::quest_log::targets_match(
                e,
                Ptr::new(quest),
                player + FIELD_6C4,
                player + FIELD_6BC
            )
        )
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_f110,
            crate::forms::quest_log::set_quest_targets(
                e,
                Ptr::new(quest),
                player + FIELD_6C4,
                player + FIELD_6BC
            )
        );
        e.mem.set_u8(player + FIELD_206, 0);
    }
    player + FIELD_6C4
}

// Typed from 00952f90
pub fn player_character_remove_player_map_marker(e: &mut Engine, this: Ptr) {
    const FIELD_6F4: u32 = 0x6f4;
    const SLOT: u32 = 0x10;
    const FIELD_6F8: u32 = 0x6f8;
    let player = this.addr();
    let marker = e.mem.u32(player + FIELD_6F4);
    if marker != 0 {
        e.vcall(marker, SLOT, &args![1u32]);
    }
    e.mem.set_u32(player + FIELD_6F4, 0);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006f_4990,
        crate::pathing::teleport::teleport_path_clear(e, crate::word_as(player + FIELD_6F8))
    );
}

// Typed from 00953c20
pub fn player_character_get_number_actors_in_combat(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_D64: u32 = 0xd64;
    let group = e.mem.u32(this.addr() + FIELD_D64);
    if group == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_4320,
            crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(group))
        )
    }
}

// Typed from 00953c80
pub fn process_lists_test_process_lists(e: &mut Engine, this: Ptr) -> bool {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const ARGUMENT: u32 = 0x15;
    let found = e
        .call(0x0097_1c30, &args![PROCESS_LISTS, this, ARGUMENT, 0u32])
        .u32();
    if found != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(found), 1u32)
        );
    }
    found != 0
}

// Typed from 00954960
pub fn playercharacter_query_is_god_mode(
    e: &mut Engine,
    this: Ptr,
    flag: u8,
    _unused_2: u32,
) -> f32 {
    if (engine_core::typed_call!(super::FAMILY, 0x0095_26b0, player_character_is_god_mode(e)) != 0)
    {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x008c_4610, super::actor_magic::caster_effectiveness(e, crate::word_as(this), crate::word_as(u32::from(flag)), 0.0f32); words this, u32::from(flag), 0.0f32))
            .f32()
    } else {
        1.0
    }
}

// Typed from 0095e670
pub fn playercharacter_invoke_function(e: &mut Engine, this: Ptr, a: Ptr, b: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_1d20,
        crate::ai::ai_059::fn_008c1d20(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
    let extra = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, a)
    );
    let found = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6260,
        crate::cell_refs::components::tes_object_refr_get_inventory_item(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(extra)
        )
    );
    if found != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(found),
                1u32
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_c950,
            crate::ai::player_character_p2::fn_0094c950(e, crate::word_as(this), crate::word_as(a))
        );
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_c950,
            crate::ai::player_character_p2::fn_0094c950(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 0095edf0
pub fn player_character_setup_3rd_person_camera_caster(e: &mut Engine, this: Ptr) {
    const P_CAMERA_CASTER: u32 = 0x21c;
    let caster = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CAMERA_CASTER).addr()));
    if caster.is_null()
        || (engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        ) == 0)
    {
        return;
    }
    let current = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_1440,
        crate::env::cast::caster_world(e, crate::word_as(caster))
    );
    let object = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let wanted = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(object))
    );
    if current != wanted {
        let object = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        let wanted = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(object))
        );
        let caster = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CAMERA_CASTER).addr()));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1370,
            crate::havok::cell_mopp::set_caster_world(e, caster, crate::word_as(wanted))
        );
    }
}

// Typed from 0095f590
pub fn player_character_set_controls_disabled(e: &mut Engine, this: Ptr, disabled: u8) {
    const UC_CONTROLS_DISABLED: u32 = 0x680;
    const MASK: u8 = 0x7f;
    const ARGUMENT: u32 = 0xc;
    const MASK_2: u8 = 8;
    const MASK_3: u8 = 0x10;
    const B_WANT3RD_PERSON: u32 = 0x64c;
    const FIELD_694: u32 = 0x694;
    const GLOBAL: u32 = 0x011e_0768;
    const MASK_4: u8 = 0x40;
    const MASK_5: u16 = 0xfbff;
    const P_ACTOR_MOVER: u32 = 0x190;
    const SLOT: u32 = 0xc;
    e.mem
        .set_u8(this.byte_add(UC_CONTROLS_DISABLED).addr(), disabled);
    if disabled != u8::MAX {
        e.mem
            .set_u8(this.byte_add(UC_CONTROLS_DISABLED).addr(), disabled & MASK);
    }
    let bits = e.mem.u8(this.byte_add(UC_CONTROLS_DISABLED).addr());
    if (bits & 1) != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(
                e,
                crate::word_as(ARGUMENT)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(1u32))
        );
    }
    if (e.mem.u8(this.byte_add(UC_CONTROLS_DISABLED).addr()) & MASK_2) != 0 {
        engine_core::typed_call!(super::FAMILY, 0x008a_6840, super::actor_packages::set_weapon_out(e, crate::word_as(this), 0u8); words this, 0u32);
    }
    if (e.mem.u8(this.byte_add(UC_CONTROLS_DISABLED).addr()) & MASK_3) != 0 {
        e.mem.set_u8(this.byte_add(B_WANT3RD_PERSON).addr(), 0);
        let pointer = this.byte_add(FIELD_694);
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, pointer)
        )) != 0
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0094_ae40,
                crate::ai::player_character::player_character_update_camera(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        } else {
            e.mem.set_f32(GLOBAL, 0.0f32);
        }
    }
    if (e.mem.u8(this.byte_add(UC_CONTROLS_DISABLED).addr()) & MASK_4) != 0 {
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0088_46e0,
            super::actor_frame::mover_flags(e, crate::word_as(this))
        ))
        .u16()
            & MASK_5;
        let mover = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTOR_MOVER).addr()));
        e.vcall(mover.addr(), SLOT, &args![u32::from(value)]);
    }
}

// Typed from 00961200
pub fn playercharacter_invoke_body_lookup(e: &mut Engine, this: Ptr, target: Ptr) {
    const FIELD_30: u32 = 0x30;
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if found != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(target),
                crate::word_as(found + FIELD_30)
            )
        );
    }
}

// Typed from 00961230
pub fn playercharacter_invoke_body_lookup_2(e: &mut Engine, this: Ptr, target: Ptr) {
    const FIELD_20: u32 = 0x20;
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if found != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(target),
                crate::word_as(found + FIELD_20)
            )
        );
    }
}

// Typed from 00961280
pub fn playercharacter_release(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_634: u32 = 0x634;
    const SLOT: u32 = 0xa0;
    const ARGUMENT: u32 = 5;
    const E_GRAB_TYPE: u32 = 0x63c;
    const F_GRAB_OBJECT_WEIGHT: u32 = 0x640;
    const P_GRABBED_OBJECT: u32 = 0x638;
    const SLOT_2: u32 = 0xf0;
    const ARGUMENT_2: u32 = 0x0010_0000;
    let spring_slot = this.byte_add(FIELD_634);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, spring_slot)
    )) != 0
    {
        let loaded = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        let cell = if loaded != 0 {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(loaded))
            )
        } else {
            0u32
        };
        let spring = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, spring_slot)
        );
        e.vcall(spring, SLOT, &args![]);
        if cell != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_33c0,
                crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                    e,
                    crate::word_as(cell)
                )
            );
        }
        let spring = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, spring_slot)
        );
        let entity = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_aee0,
            crate::magic::telekinesis_effect::tk_object_word_18(e, crate::word_as(spring))
        );
        if entity != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, crate::word_as(entity))
            );
        }
        if cell != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_33c0,
                crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                    e,
                    crate::word_as(cell)
                )
            );
        }
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0096_3e00,
        crate::game_update::player_steps::remove_player_action(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(spring_slot),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this.byte_add(E_GRAB_TYPE).addr(), 0);
    e.mem
        .set_f32(this.byte_add(F_GRAB_OBJECT_WEIGHT).addr(), 0.0);
    let grabbed = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GRABBED_OBJECT).addr()));
    if !grabbed.is_null() {
        let grabbed = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GRABBED_OBJECT).addr()));
        if e.vcall(grabbed.addr(), SLOT_2, &args![]).bool() {
            let grabbed = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GRABBED_OBJECT).addr()));
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(grabbed)
                )
            );
            e.call(0x005a_c750, &args![0u32, extra, ARGUMENT_2]);
        }
    }
    e.mem.set_u32(
        this.byte_add(P_GRABBED_OBJECT).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    this
}

// Typed from 00961d90
pub fn playercharacter_update_player_stop_vanity_mode(e: &mut Engine, this: Ptr, save: u8) {
    const F_SIT_HEADING_DELTA: u32 = 0x6e4;
    const F32_CONSTANT: u32 = 0x011e_0d60;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_00a0,
        crate::ai::process_tasks::player_character_stop_vanity_mode(e, crate::word_as(this))
    );
    if save != 0 {
        let value = e.mem.f32(this.byte_add(F_SIT_HEADING_DELTA).addr());
        e.mem.set_f32(F32_CONSTANT, value);
    } else {
        let value = e.mem.f32(F32_CONSTANT);
        e.mem
            .set_f32(this.byte_add(F_SIT_HEADING_DELTA).addr(), value);
    }
    engine_core::typed_call!(super::FAMILY, 0x0093_3890, super::mobile_object::dialogue_changed(e, crate::word_as(this), crate::word_as(u32::from(save))); words this, u32::from(save));
}

// Typed from 00961de0
pub fn playercharacter_invoke_function_2(e: &mut Engine, this: Ptr, alpha: f32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_4790,
        super::actor_magic::set_process_alpha(e, crate::word_as(this), crate::word_as(alpha))
    );
    let root = engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 1u8); words this, 1u32);
    if root != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_bb30,
            crate::shader::shader_util::fade_alpha(e, crate::word_as(root), crate::word_as(alpha))
        );
    }
}

// Typed from 00962450
pub fn playercharacter_invoke_get_char_controller(e: &mut Engine, this: Ptr) {
    const P_CAMERA_CASTER: u32 = 0x21c;
    let controller = engine_core::typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(this))
    );
    if controller != 0 {
        let value = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_9250,
            crate::magic::projectiles::member_high_half(e, crate::word_as(controller))
        );
        let caster = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CAMERA_CASTER).addr()));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_0ba0,
            crate::havok::camera_caster::world_object_value(
                e,
                crate::word_as(caster),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 00962590
pub fn playercharacter_invoke_function_3(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x14c;
    const RECORD: u32 = 0x7fff_ffff;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_0f60,
        crate::refr_3d::set_3d::fn_00570f60(e)
    ))
    .i32()
        <= 0
    {
        return;
    }
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, this)
    );
    if (process == 0) || (e.vcall(process, SLOT, &args![]).u32() == 0) {
        return;
    }
    let object = e.vcall(process, SLOT, &args![]).u32();
    let form_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, object)
    );
    if form_id != 0 {
        engine_core::typed_call!(super::FAMILY, 0x008c_e180, super::run_008ce180::remove_arrows(e, crate::word_as(form_id), crate::word_as(RECORD), crate::word_as(this), true, true); words form_id, RECORD, this, 1u32, 1u32);
    }
}

// Typed from 009627a0
pub fn playercharacter_update_setting_string(e: &mut Engine, this: Ptr) {
    const B_INSUFFICIENT_CHARGE_MESSAGE_SHOWN: u32 = 0x86c;
    const SETTING: u32 = 0x011d_3048;
    const MESSAGE_DURATION: u32 = 0x0101_62c0;
    if e.mem
        .u8(this.byte_add(B_INSUFFICIENT_CHARGE_MESSAGE_SHOWN).addr())
        == 0
    {
        e.mem
            .set_u8(this.byte_add(B_INSUFFICIENT_CHARGE_MESSAGE_SHOWN).addr(), 1);
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING))
        );
        let duration = e.mem.f32(MESSAGE_DURATION);
        e.call(0x0070_52f0, &args![text, 0u32, 0u32, 0u32, duration, 0u32]);
    }
}

// Typed from 0096afe0
pub fn construct_3(e: &mut Engine, this: Ptr, capacity: u32, second_word: u32) -> Ptr {
    const RECORD: u32 = 0x0108_c0c8;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FIELD_A: u32 = 0xa;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u16(
        base + FIELD_8,
        u16::from_le_bytes([capacity.to_le_bytes()[0], capacity.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        base + FIELD_E,
        u16::from_le_bytes([second_word.to_le_bytes()[0], second_word.to_le_bytes()[1]]),
    );
    e.mem.set_u16(base + FIELD_A, 0);
    e.mem.set_u16(base + FIELD_C, 0);
    let words = u32::from(e.mem.u16(base + FIELD_8));
    if words > 0 {
        let block = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(words))
        )
        .addr();
        e.mem.set_u32(base + FIELD_4, block);
    } else {
        e.mem.set_u32(base + FIELD_4, 0);
    }
    this
}

// Typed from 00978ef0
pub fn address_of_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_120: u32 = 0x120;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_120))
    )
}

// Typed from 009795c0
pub fn set_offset(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD_D4: u32 = 0xd4;
    e.mem.set_u32(
        this.addr() + FIELD_D4,
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 0097b940
pub fn combatactions_get(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    ))
}

// Typed from 0097be60
pub fn combatactions_get_offset(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_1C: u32 = 0x1c;
    ((e.mem.u32(this.addr() + FIELD_1C)) & mask) != 0
}

// Typed from 0097e310
pub fn combatcontroller_get_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(STEP)) == 1
}

// Typed from 0097ee20
pub fn bgs_world_location_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const P_REF: u32 = 0x10;
    const I_LOCATION: u32 = 0x14;
    const F_RADIUS: u32 = 0x18;
    const I_FLAGS: u32 = 0x1c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(e, crate::word_as(this))
    );
    e.mem.set_u32(this.byte_add(P_REF).addr(), 0);
    e.mem.set_i32(this.byte_add(I_LOCATION).addr(), -1);
    e.mem.set_f32(this.byte_add(F_RADIUS).addr(), 0.0);
    e.mem.set_u32(this.byte_add(I_FLAGS).addr(), 0);
    this
}

// Typed from 0097ef30
pub fn get_offset_3(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_D0: u32 = 0xd0;
    u32::from((e.mem.u32(this.addr() + FIELD_D0)) != 0)
}

// Typed from 0097f220
pub fn set_float_minus_one(e: &mut Engine, this: Ptr) {
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const FIELD_4: u32 = 4;
    let minus_one = engine_core::x87::x87_quiet_bits(e.mem.u32(FLOAT_MINUS_ONE));
    e.mem.set_u32(this.addr() + FIELD_4, minus_one);
}

// Typed from 0097f3f0
pub fn combatcontroller_update_after_target_change(e: &mut Engine, this: Ptr) {
    const P_CURRENT_COMBAT_STYLE: u32 = 0xf4;
    const P_ATTACKER: u32 = 0xbc;
    const P_COMBAT_STATE: u32 = 0x9c;
    let previous = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_COMBAT_STYLE).addr()));
    let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
    let style = engine_core::typed_call!(
        super::FAMILY,
        0x008a_7f80,
        super::actor_ammo::combat_style(e, crate::word_as(attacker))
    );
    e.mem.set_u32(
        this.byte_add(P_CURRENT_COMBAT_STYLE).addr(),
        (Ptr::<()>::new(style)).addr(),
    );
    if (!previous.is_null())
        && (previous != (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_COMBAT_STYLE).addr()))))
    {
        let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
        engine_core::typed_call!(super::FAMILY, 0x0097_f450, super::fields::combatcontroller_write_u8_at_77(e, crate::word_as(state), crate::word_as(1u8)); words state, 1u8);
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_f200,
            super::operations::call_member_offset(e, crate::word_as(this))
        );
    }
}

// Typed from 0097f470
pub fn combat_controller_check_current_weapon(e: &mut Engine, this: Ptr) {
    const P_CURRENT_WEAPON: u32 = 0xf0;
    const P_COMBAT_STATE: u32 = 0x9c;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_WEAPON).addr()))).is_null() {
        return;
    }
    let weapon = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_WEAPON).addr()));
    let weapon_type = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_2c80,
        crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(
            e,
            crate::word_as(weapon)
        )
    );
    let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
    let found = engine_core::typed_call!(
        super::FAMILY,
        0x0097_c150,
        super::components::combatactions_get_stride_2(
            e,
            crate::word_as(state),
            crate::word_as(weapon_type)
        )
    );
    if found != ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_WEAPON).addr()))).addr()) {
        e.mem.set_u32(
            this.byte_add(P_CURRENT_WEAPON).addr(),
            (Ptr::<()>::NULL).addr(),
        );
    }
}

// Typed from 0097f7f0
pub fn combatcontroller_invoke_p_combat_state(e: &mut Engine, this: Ptr, value: u32, amount: f32) {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_a6b0,
        crate::ai::combat_behavior::combatstate_update_time_stamp_elapsed(
            e,
            crate::word_as(state),
            crate::word_as(value),
            crate::word_as(engine_core::x87::x87_quiet(amount))
        )
    );
}

// Typed from 0097f930
pub fn combat_controller_add_target(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: f32,
    _unused_5: f32,
) {
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    const P_ATTACKER: u32 = 0xbc;
    const SLOT: u32 = 0x3f8;
    const P_COMBAT_GROUP: u32 = 0x80;
    const COMBAT_MANAGER: u32 = 0x011f_1958;
    if target.is_null() {
        return;
    }
    if target.addr() == e.mem.u32(PLAYER_CHARACTER) {
        let player = e.mem.u32(PLAYER_CHARACTER);
        let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
        engine_core::typed_call!(super::FAMILY, 0x0096_7220, super::playercharacter_p3::player_character_change_perceived_actor_hostile_status(e, crate::word_as(player), crate::word_as(attacker), 1u8); words player, attacker, 1u32);
        let player = e.mem.u32(PLAYER_CHARACTER);
        let player_group = e.vcall(player, SLOT, &args![]).u32();
        if ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()))).addr())
            == player_group
        {
            let manager = e.mem.u32(COMBAT_MANAGER);
            let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
            let group = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_1f80,
                crate::ai::combat_behavior::combat_manager_split_player_combat_group(
                    e,
                    crate::word_as(manager),
                    crate::word_as(attacker)
                )
            ))
            .u32();
            e.mem.set_u32(
                this.byte_add(P_COMBAT_GROUP).addr(),
                (Ptr::<()>::new(group)).addr(),
            );
        }
    }
    let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_6410,
        super::combat_roster::add_target(e, crate::word_as(group), target)
    );
}

// Typed from 0097f9c0
pub fn combat_controller_remove_target(e: &mut Engine, this: Ptr, target: Ptr) {
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    const P_ATTACKER: u32 = 0xbc;
    const P_COMBAT_GROUP: u32 = 0x80;
    if target.addr() == e.mem.u32(PLAYER_CHARACTER) {
        let player = e.mem.u32(PLAYER_CHARACTER);
        let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
        engine_core::typed_call!(super::FAMILY, 0x0096_7220, super::playercharacter_p3::player_character_change_perceived_actor_hostile_status(e, crate::word_as(player), crate::word_as(attacker), 0u8); words player, attacker, 0u32);
    }
    if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()))).is_null()) {
        let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_6500,
            super::combat_roster::remove_target(e, crate::word_as(group), target)
        );
    }
}

// Typed from 0097fa10
pub fn combat_controller_is_actora_combat_target(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    const P_COMBAT_GROUP: u32 = 0x80;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()))).is_null() {
        return false;
    }
    let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_65b0,
        super::operations::combat_group_is_target(e, crate::word_as(group), crate::word_as(actor))
    )
}

// Typed from 009804d0
pub fn combatcontroller_test_p_action_procedure(e: &mut Engine, this: Ptr) -> bool {
    const P_ACTION_PROCEDURE: u32 = 0x84;
    const P_MOVEMENT_PROCEDURE: u32 = 0x88;
    let action = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTION_PROCEDURE).addr()));
    if (!action.is_null())
        && engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_6f00,
            crate::scene::tree_model::is_instance(e, crate::word_as(action))
        )
    {
        return true;
    }
    let movement = Ptr::<()>::new(e.mem.u32(this.byte_add(P_MOVEMENT_PROCEDURE).addr()));
    if (!movement.is_null())
        && engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_6f00,
            crate::scene::tree_model::is_instance(e, crate::word_as(movement))
        )
    {
        return true;
    }
    ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTION_PROCEDURE).addr()))).is_null())
        && ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_MOVEMENT_PROCEDURE).addr()))).is_null())
}

// Typed from 009807f0
pub fn combatcontroller_get_p_action_procedure(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> bool {
    const P_ACTION_PROCEDURE: u32 = 0x84;
    const SLOT: u32 = 0x18;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTION_PROCEDURE).addr()))).is_null() {
        return false;
    }
    let procedure = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTION_PROCEDURE).addr()));
    e.vcall(procedure.addr(), SLOT, &args![first, second])
        .bool()
}

// Typed from 00981420
pub fn combatcontroller_test_p_combat_group(e: &mut Engine, this: Ptr) -> bool {
    const P_COMBAT_GROUP: u32 = 0x80;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()))).is_null() {
        return false;
    }
    let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0097_ef30,
        get_offset_3(e, crate::word_as(group))
    ))
    .bool()
}

// Typed from 00981690
pub fn combat_controller_get_look_at_target_index(
    e: &mut Engine,
    this: Ptr,
    procedure: Ptr,
) -> u32 {
    const P_ACTION_PROCEDURE: u32 = 0x84;
    const P_MOVEMENT_PROCEDURE: u32 = 0x88;
    if procedure == (Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTION_PROCEDURE).addr()))) {
        return 1;
    }
    if procedure == (Ptr::<()>::new(e.mem.u32(this.byte_add(P_MOVEMENT_PROCEDURE).addr()))) {
        return 0;
    }
    1
}

// Typed from 009818b0
pub fn combatcontroller_test_p_combat_state(e: &mut Engine, this: Ptr) -> bool {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
    !engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_ee90,
        crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(state))
    )
}

// Typed from 00981990
pub fn combat_controller_is_fleeing(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x15;
    const E_LOW_STATE: u32 = 0x144;
    const LIMIT: u32 = 5;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_1940,
        super::operations::combat_plan_contains_action(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    ) || (e.mem.u32(this.byte_add(E_LOW_STATE).addr()) == LIMIT)
}

// Typed from 00982b20
pub fn object_get_2(_e: &mut Engine, first: u32, second: u32) -> u8 {
    let first = first.to_le_bytes()[0];
    let second = second.to_le_bytes()[0];
    if first < second {
        first
    } else {
        second
    }
}

// Typed from 00982b90
pub fn get_offset_4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_2: u32 = 2;
    const FIELD_3: u32 = 3;
    const VALUE: u32 = 2;
    let width = (u32::from(e.mem.u8(this.addr() + FIELD_2))).wrapping_sub(1);
    let shift = u32::from(e.mem.u8(this.addr() + FIELD_3));
    VALUE
        .wrapping_shl(width)
        .wrapping_sub(1)
        .wrapping_shl(shift)
}

// Typed from 00982be0
pub fn test_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_4E: u32 = 0x4e;
    ((e.mem.u8(this.addr() + FIELD_4E)) != 0)
        && (!engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4820,
            crate::pathing::cover_request::cover_height_is_2(e, crate::word_as(this))
        ))
}

// Typed from 00983720
pub fn combatcovermap_update_offset(e: &mut Engine, this: Ptr, index: u32, count: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    let base = this.addr();
    let size = e.mem.u32(base + FIELD_8);
    let moved = e
        .call(
            0x0042_f5a0,
            &args![size.wrapping_sub(index).wrapping_sub(count), count],
        )
        .u32();
    let gap = e
        .mem
        .u32(base + FIELD_4)
        .wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_ba80,
        crate::interface::fields::recipemenu_empty_callback(
            e,
            crate::word_as(this),
            crate::word_as(gap),
            crate::word_as(count)
        )
    );
    let buffer = e.mem.u32(base + FIELD_4);
    let size = e.mem.u32(base + FIELD_8);
    let tail = buffer
        .wrapping_add(size.wrapping_mul(STRIDE))
        .wrapping_sub(moved.wrapping_mul(STRIDE));
    let gap = buffer.wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_2480,
        crate::pathing::arrays::move_2480(
            e,
            crate::word_as(this),
            crate::word_as(gap),
            crate::word_as(tail),
            crate::word_as(moved)
        )
    );
    let size = e.mem.u32(base + FIELD_8).wrapping_sub(count);
    e.mem.set_u32(base + FIELD_8, size);
}

// Typed from 009837b0
pub fn combatcovermap_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_TMAP_BASE_VTABLE: u32 = 0x0108_d138;
    const HASH_SIZE: u32 = 4;
    const MAP_COUNT: u32 = 0xc;
    const SHIFT: u32 = 2;
    const HASH_TABLE: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, NI_TMAP_BASE_VTABLE);
    e.mem.set_u32(base + HASH_SIZE, hash_size);
    e.mem.set_u32(base + MAP_COUNT, 0);
    let bytes = e.mem.u32(base + HASH_SIZE) << SHIFT;
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(base + HASH_TABLE, table);
    let bytes = e.mem.u32(base + HASH_SIZE) << SHIFT;
    let table = e.mem.u32(base + HASH_TABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 00983910
pub fn initialize_globals(e: &mut Engine) {
    const BLOCK: u32 = 0x011f_1708;
    if e.mem.u32(BLOCK) != 0 {
        return;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 1u32)
    )
    .addr();
    e.mem.set_u32(BLOCK, block);
}

// Typed from 00984210
pub fn combatdialoguemanager_get_stride(_e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 8;
    const STEP: u32 = 0x58;
    this.addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

// Typed from 00986950
pub fn combatgroup_construct(e: &mut Engine, this: Ptr, actor: Ptr) -> Ptr {
    const I_GROUP_STRATEGY_ASSIGNMENT: u32 = 4;
    const MINUS_ONE: u32 = 0x0101_2054;
    const F_DAMAGE_PER_SECOND: u32 = 8;
    const F_COMBAT_STRENGTH: u32 = 0xc;
    const P_CLUSTER: u32 = 0x10;
    e.mem.set_u32(this.addr(), actor.addr());
    e.mem
        .set_u32(this.byte_add(I_GROUP_STRATEGY_ASSIGNMENT).addr(), 0);
    let unset = e.mem.f32(MINUS_ONE);
    e.mem
        .set_f32(this.byte_add(F_DAMAGE_PER_SECOND).addr(), unset);
    e.mem
        .set_f32(this.byte_add(F_COMBAT_STRENGTH).addr(), unset);
    e.mem
        .set_u32(this.byte_add(P_CLUSTER).addr(), (Ptr::<()>::NULL).addr());
    this
}

// Typed from 0098a2e0
pub fn combatgroup_address_of_i_non_fleeing_member_count(e: &mut Engine, this: Ptr) -> bool {
    const I_NON_FLEEING_MEMBER_COUNT: u32 = 0x150;
    const I_FLEEING_MEMBER_COUNT: u32 = 0x14c;
    (e.mem.u32(this.byte_add(I_NON_FLEEING_MEMBER_COUNT).addr()) == 0)
        && (e.mem.u32(this.byte_add(I_FLEEING_MEMBER_COUNT).addr()) != 0)
}

// Typed from 0098ad70
pub fn combatgroup_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    ((e.mem.u32(this.addr() + FIELD_10)) != 0) || ((e.mem.u32(this.addr() + FIELD_14)) != 0)
}

// Typed from 009904c0
pub fn combat_group_data_get_members_targets_intersecting(e: &mut Engine, this: Ptr) -> bool {
    const DATA_TARGETS_INTERSECTING: u32 = 8;
    let field = this.addr() + DATA_TARGETS_INTERSECTING;
    if e.mem.u32(field) == u32::MAX {
        let group = Ptr::<()>::new(e.mem.u32(this.addr()));
        let intersecting = engine_core::typed_call!(
            super::FAMILY,
            0x0098_99a0,
            super::group::intersect(e, group)
        );
        e.mem.set_u32(field, u32::from(intersecting));
    }
    e.mem.u32(field) == 1
}

// Typed from 00990890
pub fn bs_simple_array_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_18: u32 = 0x18;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + FIELD_18)
    )
}

// Typed from 00990a60
pub fn combatgroupstrategy_melee_members(e: &mut Engine, this: Ptr) -> u32 {
    const DATA_MELEE_MEMBERS: u32 = 0x28;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + DATA_MELEE_MEMBERS)
    )
}

// Typed from 00990c10
pub fn combat_group_strategy_fall_back_update(e: &mut Engine, _this: Ptr, group: Ptr) -> bool {
    const ARGUMENT: u32 = 2;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_a410,
        super::combat_groups::combat_group_find_member_with_strategy_assignment(
            e,
            crate::word_as(group),
            crate::word_as(ARGUMENT)
        )
    )
    .addr()
        != 0
}

// Typed from 00990d30
pub fn combat_group_strategy_ambush_update(e: &mut Engine, _this: Ptr, group: Ptr) -> bool {
    const ARGUMENT: u32 = 3;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_a410,
        super::combat_groups::combat_group_find_member_with_strategy_assignment(
            e,
            crate::word_as(group),
            crate::word_as(ARGUMENT)
        )
    )
    .addr()
        != 0
}

// Typed from 00990ec0
pub fn combat_group_strategy_advance_update(e: &mut Engine, _this: Ptr, group: Ptr) -> bool {
    const ARGUMENT: u32 = 4;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_a410,
        super::combat_groups::combat_group_find_member_with_strategy_assignment(
            e,
            crate::word_as(group),
            crate::word_as(ARGUMENT)
        )
    )
    .addr()
        != 0
}

// Typed from 009928c0
pub fn combatmanager_get_step(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const STEP: u32 = 0xa8;
    (e.mem.u32(this.addr().wrapping_add(STEP)) & mask) != 0
}

// Typed from 009931a0
pub fn combatmanager_get_step_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x154;
    u32::from(i8::from_ne_bytes(e.mem.u8(this.addr().wrapping_add(STEP)).to_ne_bytes()) == 1)
}

// Typed from 00993990
pub fn combatmanager_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const ACTOR_MAP_BASE_VTABLE: u32 = 0x0108_db5c;
    const STEP: u32 = 4;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 2;
    const STEP_4: u32 = 8;
    let me = this.addr();
    e.mem.set_u32(me, ACTOR_MAP_BASE_VTABLE);
    e.mem.set_u32(me.wrapping_add(STEP), hash_size);
    e.mem.set_u32(me.wrapping_add(STEP_2), 0);
    let bytes = e.mem.u32(me.wrapping_add(STEP)).wrapping_shl(STEP_3);
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(me.wrapping_add(STEP_4), buckets);
    let bytes = e.mem.u32(me.wrapping_add(STEP)).wrapping_shl(STEP_3);
    let buckets = e.mem.u32(me.wrapping_add(STEP_4));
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
    this
}

// Typed from 00993cf0
pub fn combatmanager_construct_2(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const COMBAT_GROUP_ARRAY_VTABLE: u32 = 0x0108_db4c;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), COMBAT_GROUP_ARRAY_VTABLE);
    e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    let max_size = e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr());
    let base = if max_size > 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, u32::from(max_size))
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(M_P_BASE).addr(), base);
    this
}

// Typed from 00994250
pub fn get_offset_5(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_28: u32 = 0x28;
    ((e.mem.u32(this.addr() + FIELD_28)) & mask) != 0
}

// Typed from 00994bb0
pub fn get_stride(_e: &mut Engine, value: u32, hash: u32) -> u32 {
    const STRIDE: u32 = 0x0100_0193;
    hash.wrapping_mul(STRIDE) ^ value
}

// Typed from 009957c0
pub fn combatplanner_query_offset(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    const FIELD_14: u32 = 0x14;
    let value = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, item)
    );
    let kind = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, item)
    );
    let list = this.byte_add(FIELD_14);
    engine_core::typed_call!(crate::ai::FAMILY, 0x009a_a3b0, super::actor_state::test_node_next(e, list, kind, value); registers list, kind, value).u32()
}

// Typed from 00995800
pub fn combat_planner_is_goal_node(e: &mut Engine, _this: Ptr, node: Ptr) -> bool {
    const STEP: u32 = 8;
    const STEP_2: u32 = 0xdc;
    let state = e.mem.u32(node.addr().wrapping_add(STEP));
    e.mem.u32(state.wrapping_add(STEP_2)) == 0
}

// Typed from 009962f0
pub fn combatplanner_test_find_index(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const COMPARE: u32 = 0x009a_3830;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0071_9b20,
        crate::dispatch::refs::array_find(
            e,
            crate::word_as(this),
            crate::word_as(key),
            0u32,
            crate::word_as(COMPARE)
        )
    ))
    .u32()
        != u32::MAX
}

// Typed from 00996800
pub fn combatplanner_update_fill_bytes(e: &mut Engine, this: Ptr) {
    const FIELD_1FDC: u32 = 0x1fdc;
    const ARGUMENT: u32 = 0x1fdc;
    if (e.mem.u32(this.addr() + FIELD_1FDC)) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        e.mem.set_u32(this.addr() + FIELD_1FDC, 0);
    }
}

// Typed from 0099a3e0
pub fn combatstate_get_step(e: &mut Engine, this: u32) -> bool {
    const STEP: u32 = 0x10;
    const LIMIT: u32 = 3;
    const LIMIT_2: u32 = 4;
    let value = e.mem.u32(this.wrapping_add(STEP));
    (value != LIMIT) && (value != LIMIT_2)
}

// Typed from 0099a9a0
pub fn combatstate_invoke_clear_cover_location(e: &mut Engine, this: Ptr) {
    const P_COVER_LOCATION: u32 = 0xe4;
    const P_SECONDARY_COVER_LOCATION: u32 = 0xe8;
    let cover = e.mem.u32(this.byte_add(P_COVER_LOCATION).addr());
    if (cover != 0)
        && (!(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(cover))
        ) != 0))
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_03d0,
            crate::ai::combat_decisions::combat_state_clear_cover_location(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    let cover = e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr());
    if (cover != 0)
        && (!(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(cover))
        ) != 0))
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_0470,
            crate::ai::combat_decisions::combat_state_clear_secondary_cover_location(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 0099b540
pub fn combatstate_clear_i_flags(e: &mut Engine, this: Ptr, flags: u32, set: u8) {
    const I_FLAGS: u32 = 0x1c;
    let current = e.mem.u32(this.byte_add(I_FLAGS).addr());
    if set != 0 {
        e.mem
            .set_u32(this.byte_add(I_FLAGS).addr(), current | flags);
    } else {
        e.mem
            .set_u32(this.byte_add(I_FLAGS).addr(), (!flags) & current);
    }
}

// Typed from 0099b580
pub fn combatstate_get(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    )
}

// Typed from 009a0600
pub fn combat_state_is_cover_location_valid(e: &mut Engine, this: Ptr, cover: u32) -> bool {
    const P_COVER_LOCATION: u32 = 0xe4;
    const P_SECONDARY_COVER_LOCATION: u32 = 0xe8;
    if cover == 0 {
        return false;
    }
    (cover == e.mem.u32(this.byte_add(P_COVER_LOCATION).addr()))
        || (cover == e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr()))
}

// Typed from 009a3830
/// Whether the words at `left` and `right` are equal.
pub fn combatstate_get_2(e: &mut Engine, left: Ptr, right: Ptr) -> bool {
    e.mem.u32(left.addr()) == e.mem.u32(right.addr())
}

// Typed from 009a3d00
pub fn update_construct_items(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    let room = if size > reserve { size } else { reserve };
    if room != 0 {
        let buffer = e.vcall(this.addr(), SLOT, &args![room]).u32();
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), room);
    }
    if size != 0 {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8a30,
            crate::pathing::search::construct_20s(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 009a3db0
pub fn combat_target_data_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xe8;
    let geometry = this.addr() + FIELD_10;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, geometry)
    )) != 0
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, geometry)
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(node))
        ) != 0
        {
            if !engine_core::typed_call!(
                super::FAMILY,
                0x008c_7aa0,
                super::actor_update::thread_is_special(e)
            ) {
                let node = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, geometry)
                );
                let parent = engine_core::typed_call!(
                    super::FAMILY,
                    0x0096_11e0,
                    super::actor_frame::word_at_18(e, crate::word_as(node))
                );
                let child = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, geometry)
                );
                e.vcall(parent, SLOT, &args![child]);
            } else {
                let child = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, geometry)
                );
                let owner = engine_core::typed_call!(
                    super::FAMILY,
                    0x0045_37b0,
                    super::actor_update::current_object(e)
                );
                engine_core::typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ac60,
                    crate::task_queue::interface::fn_0087ac60(
                        e,
                        crate::word_as(owner),
                        crate::word_as(child)
                    )
                );
            }
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(geometry))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_1cb0,
        super::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 009a4320
pub fn bs_simple_array_body_part_move_items(e: &mut Engine, this: Ptr, index: u32, count: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    const STEP: u32 = 2;
    let base = this.addr();
    let size = e.mem.u32(base + FIELD_8);
    let moved = e
        .call(
            0x0042_f5a0,
            &args![size.wrapping_sub(index).wrapping_sub(count), count],
        )
        .u32();
    let buffer = e.mem.u32(base + FIELD_4);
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
    let size = e.mem.u32(base + FIELD_8);
    let buffer = e.mem.u32(base + FIELD_4);
    let source = buffer
        .wrapping_add(size.wrapping_mul(STRIDE))
        .wrapping_sub(moved.wrapping_shl(STEP));
    let destination = buffer.wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fb60,
        crate::extra_data::arrays::move_words(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(moved)
        )
    );
    let size = e.mem.u32(base + FIELD_8);
    e.mem.set_u32(base + FIELD_8, size.wrapping_sub(count));
}

// Typed from 009a43b0
pub fn combattargetmap_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_TMAP_BASE_VTABLE: u32 = 0x0108_e278;
    const HASH_SIZE: u32 = 4;
    const MAP_COUNT: u32 = 0xc;
    const SHIFT: u32 = 2;
    const HASH_TABLE: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, NI_TMAP_BASE_VTABLE);
    e.mem.set_u32(base + HASH_SIZE, hash_size);
    e.mem.set_u32(base + MAP_COUNT, 0);
    let bytes = e.mem.u32(base + HASH_SIZE) << SHIFT;
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem.set_u32(base + HASH_TABLE, table);
    let bytes = e.mem.u32(base + HASH_SIZE) << SHIFT;
    let table = e.mem.u32(base + HASH_TABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 009a6080
pub fn query_called_around(e: &mut Engine, this: u32) -> u32 {
    const SLOT: u32 = 0x94;
    let object = e.vcall(this, SLOT, &args![]).u32();
    engine_core::typed_call!(crate::havok::FAMILY, 0x0062_19c0, crate::havok::unplaced_a_006::proxy_touch_world_slot(e, crate::word_as(this)); registers this);
    let result = if object != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(object))
        )
        .addr()
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0045_8b20,
            crate::scene::frame::zero_vector(e)
        )
        .addr()
    };
    engine_core::typed_call!(crate::havok::FAMILY, 0x0062_19c0, crate::havok::unplaced_a_006::proxy_touch_world_slot(e, crate::word_as(this)); registers this);
    result
}

// Typed from 009aa280
pub fn get_offset_6(e: &mut Engine, this: Ptr, value: u32) -> bool {
    const FIELD_4: u32 = 4;
    let own = e.mem.u32(this.addr() + FIELD_4);
    ((value == own) || (value == u32::MAX)) || (own == u32::MAX)
}

// Typed from 009aad60
pub fn combatworldstate_get_stride(_e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 8;
    const STEP: u32 = 0x1ac;
    this.addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

// Typed from 009ac190
pub fn explosion_get_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_DC: u32 = 0xdc;
    const FIELD_C: u32 = 0xc;
    let pointer = e.mem.u32(this.addr() + FIELD_DC);
    Ptr::<()>::new(if pointer == 0 { 0 } else { pointer + FIELD_C })
}

// Typed from 009acd00
pub fn explosion_attach_distant(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1d0;
    const GLOBAL: u32 = 0x011d_ea10;
    const SLOT_2: u32 = 0xdc;
    let target = e.vcall(this.addr(), SLOT, &args![]).u32();
    if target == 0 {
        return;
    }
    let tes_object = e.mem.u32(GLOBAL);
    let tes = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(tes_object))
    );
    let world = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6170,
        crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(tes))
    );
    let terrain = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(world))
    );
    if terrain != 0 {
        e.vcall(terrain, SLOT_2, &args![target, 1u32]);
    }
}

// Typed from 009ad630
pub fn tes_image_space_modifier_get_explosion_in_face(e: &mut Engine) -> Ptr {
    const GLOBAL: u32 = 0x011c_9708;
    const ARGUMENT: u32 = 0x166;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_62b8;
    if e.mem.u32(GLOBAL) == 0 {
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(ARGUMENT))
        );
        let modifier = e
            .call(0x00ec_43fb, &args![form, 0u32, RECORD, RECORD_2, 0u32])
            .u32();
        e.mem.set_u32(GLOBAL, modifier);
    }
    Ptr::<()>::new(e.mem.u32(GLOBAL))
}

// Typed from 009afbb0
pub fn explosion_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009a_fc10,
        crate::dispatch::forward::explosion_forward(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_fbe0,
            explosion_invoke_slot(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009afbe0
pub fn explosion_invoke_slot(e: &mut Engine, allocation: Ptr) {
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x18;
    if !allocation.is_null() {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(router))
        );
        e.vcall(allocator, SLOT, &args![allocation, ARGUMENT]);
    }
}

// Typed from 009afc70
pub fn explosion_query_offset(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8b50,
        crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(this.addr() + FIELD_14))
    ))
    .i32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(
            e,
            crate::word_as(value),
            crate::word_as(u32::from(count > 0))
        )
    );
    value
}

// Typed from 009b0c50
pub fn explosion_invoke_in_order(e: &mut Engine, this: Ptr, impulse: Ptr) {
    let body = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if body != 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_82d0,
            crate::magic::magic_caster::hkp_rigid_body_apply_linear_impulse(
                e,
                crate::word_as(body),
                crate::word_as(impulse)
            )
        );
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    }
}

// Typed from 009b0d30
pub fn explosion_invoke_slot_2(e: &mut Engine, this: Ptr, impulse: Ptr) {
    const SLOT: u32 = 0x54;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, crate::word_as(this))
    );
    let motion = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    e.vcall(motion, SLOT, &args![impulse]);
}

// Typed from 009b1260
pub fn explosion_attach_light(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1d0;
    const FIELD_C4: u32 = 0xc4;
    if e.vcall(this.addr(), SLOT, &args![]).u32() == 0 {
        return;
    }
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(base))
    ) == 0
    {
        return;
    }
    let node = e.vcall(this.addr(), SLOT, &args![]).u32();
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(base))
    );
    let light = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_d810,
        crate::forms::lights::generate(e, Ptr::new(form), this.addr(), node, false)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_C4),
            crate::word_as(light)
        )
    );
}

// Typed from 009b12d0
pub fn explosion_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_C4: u32 = 0xc4;
    let member = this.addr() + FIELD_C4;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, member)
    )) != 0
    {
        let light = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, member)
        );
        let scene = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        engine_core::typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_eed0,
            crate::scene_node::lists::remove_light(e, crate::word_as(scene), crate::word_as(light))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member),
                engine_core::Ptr::new(0)
            )
        );
    }
}

// Typed from 009b2c90
pub fn explosion_get_offset_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_5: u32 = 5;
    Ptr::<()>::new(
        this.addr().wrapping_add(u32::from_ne_bytes(
            (i32::from(i8::from_ne_bytes(
                (e.mem.u8(this.addr() + FIELD_5)).to_ne_bytes(),
            )))
            .to_ne_bytes(),
        )),
    )
}

// Typed from 009b2dd0
pub fn explosion_query_offset_2(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    let changed = (e.mem.u32(this.addr() + FIELD_C)) != e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(e, crate::word_as(result), crate::word_as(changed))
    );
    result
}

// Typed from 009b2e60
pub fn explosion_query_stride(e: &mut Engine, count: u32, flags: u32) -> Ptr {
    const STRIDE: u32 = 0x70;
    const STEP: u32 = 0x7f;
    const MASK: u32 = 0xffff_ff80;
    let allocator = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let bytes = count.wrapping_mul(STRIDE).wrapping_add(STEP) & MASK;
    let allocator = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, allocator)
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_0ad0,
        crate::forms::run_005e::store_value_plus_size(
            e,
            crate::word_as(allocator),
            crate::word_as(bytes),
            crate::word_as(flags)
        )
    ))
    .ptr::<()>()
}

// Typed from 009b65d0
pub fn hitdata_get(_e: &mut Engine, value: u16, minimum: i32) -> i32 {
    if i32::from(value) > minimum {
        i32::from(value)
    } else {
        minimum
    }
}

// Typed from 009b7040
pub fn hitdata_get_step(e: &mut Engine, this: Ptr) -> f32 {
    const STEP: u32 = 0x168;
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr().wrapping_add(STEP)),
    ))
}

// Typed from 009ba4e0
pub fn bhk_constraint_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 009c8640
pub fn vats_get_step(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x60;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(STEP))
    )
}

// Typed from 009c8660
pub fn vats_get_step_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x64;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(STEP))
    )
}

// Typed from 009c8680
pub fn vats_get_step_3(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x70;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(STEP))
    )
}

// Typed from 009c8870
pub fn vats_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a4c0,
        super::run_009ca4a0::destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009c9a50
pub fn vats_set_vats_light(e: &mut Engine, this: Ptr, light: u32, clear: u8) {
    const STEP: u32 = 0x34;
    const SLOT: u32 = 0xdc;
    let slot = this.addr().wrapping_add(STEP);
    if (clear != 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_aa80,
            crate::forms::fallout_shared::word_differs(e, crate::word_as(slot), 0u32)
        )
    {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(slot),
                engine_core::Ptr::new(0)
            )
        );
    }
    if light != 0 {
        let node = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        let held = engine_core::typed_call!(crate::scene_node::FAMILY, 0x00b5_c940, crate::scene_node::lists::add_light(e, crate::word_as(node), crate::word_as(light), 1u8); words node, light, 1u32);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(held))
        );
        let node = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        e.vcall(node, SLOT, &args![light, 1u32]);
    }
}

// Typed from 009ca6e0
pub fn combat_procedure_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009cc490
pub fn combatprocedureattackmelee_set_offset(e: &mut Engine, this: u32, mask: u32) {
    const FIELD_4: u32 = 4;
    let word = e.mem.u32(this + FIELD_4);
    e.mem.set_u32(this + FIELD_4, word | mask);
}

// Typed from 009cf400
pub fn combatprocedureattackmelee_get_offset(e: &mut Engine, this: u32) -> i8 {
    const FIELD_AD: u32 = 0xad;
    i8::from_ne_bytes(e.mem.u8(this + FIELD_AD).to_ne_bytes())
}

// Typed from 009d0530
pub fn combatprocedureattackmelee_clear_s_restricted_moves(
    e: &mut Engine,
    this: Ptr,
    moves: u16,
    allowed: bool,
) -> u16 {
    const S_RESTRICTED_MOVES: u32 = 8;
    let current = e.mem.u16(this.byte_add(S_RESTRICTED_MOVES).addr());
    let new = if allowed {
        current & (!moves)
    } else {
        current | moves
    };
    e.mem.set_u16(this.byte_add(S_RESTRICTED_MOVES).addr(), new);
    new
}

// Typed from 009d1b10
pub fn combatprocedureattackranged_get_step(e: &mut Engine, this: u32) -> f32 {
    const STEP: u32 = 0x158;
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.wrapping_add(STEP)),
    ))
}

// Typed from 009d1b30
pub fn combatprocedureattackranged_get_step_2(e: &mut Engine, this: u32) -> f32 {
    const STEP: u32 = 0x50;
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.wrapping_add(STEP)),
    ))
}

// Typed from 009d1b50
pub fn combatprocedureattackranged_get_step_3(e: &mut Engine, this: Ptr) -> f32 {
    const STEP: u32 = 0x54;
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr().wrapping_add(STEP)),
    ))
}

// Typed from 009d3390
pub fn combatprocedurebeincover_test_cover_test_2_be0(e: &mut Engine, this: u32) -> bool {
    const FIELD_14: u32 = 0x14;
    const FIELD_74: u32 = 0x74;
    (engine_core::typed_call!(
        super::FAMILY,
        0x0098_2be0,
        test_offset(e, crate::word_as(this + FIELD_14))
    ) || engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4820,
        crate::pathing::cover_request::cover_height_is_2(e, crate::word_as(this + FIELD_14))
    )) || (e.mem.u8(this + FIELD_74) != 0)
}

// Typed from 009d6030
pub fn construct_4(
    e: &mut Engine,
    this: Ptr,
    cover_location: u32,
    seconds: f32,
    ignore_los: u8,
    clear_cover_when_finished: u8,
) -> Ptr {
    const VTABLE: u32 = 0x0109_1a64;
    const E_STATE: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const HIDING_TIMER: u32 = 0x18;
    const HIDE_POSITION: u32 = 0x20;
    const LOOK_AT_POSITION: u32 = 0x2c;
    const FIELD_38: u32 = 0x38;
    const B_IGNORE_LOS: u32 = 0x3c;
    const B_CLEAR_COVER_WHEN_FINISHED: u32 = 0x3d;
    let t = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        super::lifecycle::combat_procedure_construct(e, crate::word_as(t))
    );
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(this.byte_add(E_STATE).addr(), 0);
    e.mem.set_u32(
        t + FIELD_14,
        engine_core::x87::x87_quiet_bits(seconds.to_bits()),
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(t + HIDING_TIMER))
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, t + HIDE_POSITION)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, t + LOOK_AT_POSITION)
    );
    e.mem.set_u32(t + FIELD_38, cover_location);
    e.mem.set_u8(t + B_IGNORE_LOS, ignore_los);
    e.mem
        .set_u8(t + B_CLEAR_COVER_WHEN_FINISHED, clear_cover_when_finished);
    this
}

// Typed from 009d8440
pub fn combatproceduremove_get_i_location(e: &mut Engine, this: Ptr) -> f32 {
    const I_LOCATION: u32 = 0x3c;
    const LIMIT: i32 = 6;
    const LIMIT_2: i32 = 7;
    const TWO: u32 = 0x0101_62c0;
    const LIMIT_3: i32 = 8;
    const HALF: u32 = 0x0101_6248;
    let kind = e.mem.i32(this.byte_add(I_LOCATION).addr());
    if kind >= LIMIT {
        if kind <= LIMIT_2 {
            return e.mem.f32(TWO);
        }
        if kind == LIMIT_3 {
            return e.mem.f32(HALF);
        }
    }
    1.0
}

// Typed from 009d8480
pub fn clear_reference_pointers(e: &mut Engine, this: Ptr, reference: Ptr) {
    const P_TARGET_REF: u32 = 0x38;
    const TARGET_CLEARED_MESSAGE: u32 = 0x0109_08e4;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_REF).addr()))) == reference {
        e.mem
            .set_u32(this.byte_add(P_TARGET_REF).addr(), (Ptr::<()>::NULL).addr());
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_aac0,
            super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                e,
                crate::word_as(this.addr()),
                crate::word_as(TARGET_CLEARED_MESSAGE)
            )
        );
    }
}

// Typed from 009d89a0
pub fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const DESTINATION: u32 = 0x14;
    const CURRENT_DESTINATION: u32 = 0x24;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_60: u32 = 0x60;
    const COVERED_MOVE_SEARCH_TIMER: u32 = 0x64;
    const HIDING_TIMER: u32 = 0x40;
    const CHECK_COVER_TIMER: u32 = 0x6c;
    const SLOT: u32 = 0;
    const LIMIT: u8 = 8;
    const CHECK_DESTINATION_TIMER: u32 = 0x74;
    const LOOK_AT_POSITION: u32 = 0x48;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_54: u32 = 0x54;
    const LIMIT_2: u8 = 0xc;
    const FIELD_5C: u32 = 0x5c;
    let t = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ef0,
        crate::dispatch::forward::combat_procedure_load_game(
            e,
            crate::word_as(t),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_10),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(t + DESTINATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(t + CURRENT_DESTINATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_34),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_38)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_3C),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_60),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(t + COVERED_MOVE_SEARCH_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(t + HIDING_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(t + CHECK_COVER_TIMER),
            crate::word_as(buffer)
        )
    );
    let version = e.vcall(buffer, SLOT, &args![]).u8();
    if version >= LIMIT {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f20,
            crate::ai::combat_procedures::combat_timer_load_game(
                e,
                crate::word_as(t + CHECK_DESTINATION_TIMER),
                crate::word_as(buffer)
            )
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + LOOK_AT_POSITION),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_54),
            1u32
        )
    );
    let version = e.vcall(buffer, SLOT, &args![]).u8();
    if version >= LIMIT_2 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(t + FIELD_5C),
                1u32
            )
        );
    }
}

// Typed from 009d8c60
pub fn combat_procedure_search_shutdown(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const SEARCH_STATE: u32 = 0x10;
    const LIMIT: u32 = 5;
    const LIMIT_2: u32 = 4;
    const LIMIT_3: u32 = 2;
    const SEARCH_DOOR: u32 = 0x3c;
    let me = this.addr();
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    let controller = e.mem.u32(me + FIELD_4);
    let group = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b070,
        crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
    );
    if (group != 0)
        && (engine_core::typed_call!(
            super::FAMILY,
            0x009d_8d20,
            super::fields::combatproceduresearch_read_u32_at_ec(
                e,
                crate::word_as(Ptr::<()>::new(group))
            )
        ) == attacker)
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009d_8d00,
            super::fields::combatproceduresearch_write_u32_at_ec(
                e,
                crate::word_as(Ptr::<()>::new(group)),
                0u32
            )
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(attacker))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e40,
        super::operations::combat_procedure_clear_move_mode(e, crate::word_as(this))
    );
    let state = e.mem.u32(me + SEARCH_STATE);
    if (state == LIMIT) || (e.mem.u32(me + SEARCH_STATE) == LIMIT_2) {
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_cd20,
            super::actor_p6b::fade_in(e, crate::word_as(attacker))
        );
    }
    if ((e.mem.u32(me + SEARCH_STATE) == LIMIT_3) && (group != 0))
        && (e.mem.u32(me + SEARCH_DOOR) != 0)
    {
        let door = e.mem.u32(me + SEARCH_DOOR);
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_c780,
            super::operations::combat_group_unreserve_search_door(
                e,
                crate::word_as(group),
                crate::word_as(door)
            )
        );
    }
}

// Typed from 009d9fa0
pub fn combat_procedure_search_activated_reference(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    const SEARCH_DOOR: u32 = 0x3c;
    let me = this.addr();
    if e.mem.u32(me + SEARCH_DOOR) == reference {
        e.mem.set_u32(me + SEARCH_DOOR, 0);
    }
}

// Typed from 009daab0
pub fn combat_procedure_use_combat_item_update(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x1e4;
    const USE_ANIMATING: u32 = 0x14;
    const USE_ITEM: u32 = 0x10;
    const LIMIT: u32 = 0x2f;
    const UNHANDLED_FORM_TYPE_FORMAT: u32 = 0x0109_2190;
    let me = this.addr();
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    let controller = e.mem.u32(me + FIELD_4);
    let state = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller))
    )
    .addr();
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, attacker)
    );
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, process)
    )) == 0
    {
        let animation = e.vcall(attacker, SLOT, &args![]).u32();
        if animation != 0 {
            if !engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_85f0,
                crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
            ) {
                return;
            }
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_8d30,
                crate::animation::special::special_idle_working(
                    e,
                    crate::word_as(animation),
                    engine_core::Ptr::new(0)
                )
            ) {
                return;
            }
        }
        if e.mem.u8(me + USE_ANIMATING) == 0 {
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, attacker)
            );
            let item = e.mem.u32(me + USE_ITEM);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008f_f0b0,
                crate::ai::combat_behavior::high_process_find_special_idleto_play(
                    e,
                    crate::word_as(process),
                    crate::word_as(attacker),
                    crate::word_as(item),
                    crate::word_as(0u32)
                )
            );
            e.mem.set_u8(me + USE_ANIMATING, 1);
            return;
        }
    }
    let item = e.mem.u32(me + USE_ITEM);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_a840,
        super::combat_decisions::restart_item_timer(e, crate::word_as(state), item)
    );
    let item = e.mem.u32(me + USE_ITEM);
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(item)); registers item).u32() == LIMIT {
        let item = e.mem.u32(me + USE_ITEM);
        e.call(0x008c_1f80, &args![attacker, item, 0u32, 1u32]);
        engine_core::typed_call!(super::FAMILY, 0x0097_f450, super::fields::combatcontroller_write_u8_at_77(e, crate::word_as(state), 1u8); words state, 1u32);
    } else {
        let item = e.mem.u32(me + USE_ITEM);
        let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_0e30, crate::cell_refs::reference_updates::modelloader_get_c_form_type(e, crate::word_as(item)));
        e.call(0x005b_5e40, &args![UNHANDLED_FORM_TYPE_FORMAT, name]);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_aae0,
        super::fields::combatprocedureactivateobject_write_u32_at_8(e, crate::word_as(this))
    );
}

// Typed from 009e5ab0
pub fn detailedactorpathhandler_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    value: f32,
) -> Ptr {
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), actor);
    e.mem
        .set_f32(this.addr() + FIELD_4, engine_core::x87::x87_quiet(value));
    this
}

// Typed from 009e99f0
pub fn detailedactorpathhandler_actor_avoidance_data(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    let actor = e.mem.u32(other.addr());
    e.mem.set_u32(this.addr(), actor);
    let detection = engine_core::x87::x87_quiet_bits(e.mem.u32(other.addr() + FIELD_4));
    e.mem.set_u32(this.addr() + FIELD_4, detection);
    this
}

// Typed from 009e9af0
pub fn construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    const LOWEST_FLOAT: u32 = 0x0101_5f5c;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), 0);
    let lowest = engine_core::x87::x87_quiet_bits(e.mem.u32(LOWEST_FLOAT));
    e.mem.set_u32(this.addr() + FIELD_4, lowest);
    this
}

// Typed from 009e9b20
pub fn detailedactorpathhandler_update_avoid_data_construct_range(
    e: &mut Engine,
    array: Ptr,
    reserve: u32,
    size: u32,
) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.mem.set_u32(array.byte_add(P_BUFFER).addr(), 0);
    e.mem.set_u32(array.byte_add(I_SIZE).addr(), 0);
    e.mem.set_u32(array.byte_add(I_RESERVED_SIZE).addr(), 0);
    let capacity = reserve.max(size);
    if capacity != 0 {
        let buffer = e.vcall(array.addr(), SLOT, &args![capacity]).u32();
        e.mem.set_u32(array.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(array.byte_add(I_RESERVED_SIZE).addr(), capacity);
    }
    if size != 0 {
        let buffer = e.mem.u32(array.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            super::FAMILY,
            0x009e_9a50,
            super::combat_groups::invoke_placement_new_2(
                e,
                crate::word_as(array),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(array.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 009e9c90
pub fn ni_t_array_actor_constructor(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const VTABLE_TARRAY_ACTOR: u32 = 0x0109_2930;
    const FIELD_8: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const FIELD_A: u32 = 0xa;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_TARRAY_ACTOR);
    e.mem.set_u16(base + FIELD_8, max_size);
    e.mem.set_u16(base + FIELD_E, grow_by);
    e.mem.set_u16(base + FIELD_A, 0);
    e.mem.set_u16(base + FIELD_C, 0);
    let count = u32::from(e.mem.u16(base + FIELD_8));
    if count == 0 {
        e.mem.set_u32(base + FIELD_4, 0);
    } else {
        let block = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(count))
        )
        .addr();
        e.mem.set_u32(base + FIELD_4, block);
    }
    this
}

// Typed from 009ea360
pub fn playermover_clear_move_mode(e: &mut Engine, this: Ptr, mode: u32, set: bool) {
    const MOVE_MODE: u32 = 0x94;
    let current = e.mem.u32(this.byte_add(MOVE_MODE).addr());
    let value = if set {
        current | mode
    } else {
        (!mode) & current
    };
    e.mem.set_u32(this.byte_add(MOVE_MODE).addr(), value);
}

// Typed from 009ea3b0
pub fn playermover_clear_move_mode_2(e: &mut Engine, this: Ptr, mode: u32) {
    const MOVE_MODE: u32 = 0x94;
    let current = e.mem.u32(this.byte_add(MOVE_MODE).addr());
    e.mem
        .set_u32(this.byte_add(MOVE_MODE).addr(), (!mode) & current);
}

// Typed from 009ead60
pub fn virtual_actor_path_handler_update_while_player_waits(
    e: &mut Engine,
    this: Ptr,
    time: f32,
) -> u32 {
    const SLOT: u32 = 0xc;
    e.vcall(
        this.addr(),
        SLOT,
        &args![engine_core::x87::x87_quiet_bits(time.to_bits())],
    )
    .u32()
}

// Typed from 009ebab0
pub fn alarmpackage_query_list_count(e: &mut Engine, this: Ptr) -> u32 {
    const KNOWN_ACTORS: u32 = 0x1c;
    let list = this.addr() + KNOWN_ACTORS;
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, list)
    ) {
        return 0;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32()
}

// Typed from 009ed030
pub fn back_up_package_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BACK_UP_PACKAGE_VTABLE: u32 = 0x0109_2d84;
    const FIELD_80: u32 = 0x80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BACK_UP_PACKAGE_VTABLE);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_80)
    );
    this
}

// Typed from 009edbc0
pub fn dialogue_package_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const DIALOGUE_PACKAGE_VTABLE: u32 = 0x0109_2f6c;
    const FIELD_80: u32 = 0x80;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_AC: u32 = 0xac;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_90: u32 = 0x90;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_94: u32 = 0x94;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_98: u32 = 0x98;
    const FIELD_BD: u32 = 0xbd;
    const FIELD_BE: u32 = 0xbe;
    const FIELD_BF: u32 = 0xbf;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_C1: u32 = 0xc1;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_C8: u32 = 0xc8;
    const VALUE: u32 = 0x32;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_C2: u32 = 0xc2;
    const FIELD_CC: u32 = 0xcc;
    let p = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(p, DIALOGUE_PACKAGE_VTABLE);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(p + FIELD_80))
    );
    e.mem.set_u32(p + FIELD_A8, 0);
    e.mem.set_u32(p + FIELD_AC, 0);
    e.mem.set_u32(p + FIELD_A4, 0);
    e.mem.set_u32(p + FIELD_90, 0.0f32.to_bits());
    e.mem.set_u32(p + FIELD_8C, 0);
    e.mem.set_u32(p + FIELD_94, 0);
    e.mem.set_u32(p + FIELD_B0, 0);
    e.mem.set_u32(p + FIELD_B8, 0);
    e.mem.set_u8(p + FIELD_98, 0);
    e.mem.set_u8(p + FIELD_BD, 0);
    e.mem.set_u8(p + FIELD_BE, 0);
    e.mem.set_u8(p + FIELD_BF, 0);
    e.mem.set_u8(p + FIELD_C0, 0);
    e.mem.set_u8(p + FIELD_BC, 1);
    e.mem.set_u8(p + FIELD_C1, 0);
    e.mem.set_u32(p + FIELD_9C, 0);
    e.mem.set_u32(p + FIELD_B4, 0);
    e.mem.set_u32(p + FIELD_C4, 0);
    e.mem.set_u32(p + FIELD_C8, VALUE);
    e.mem.set_u8(p + FIELD_A0, 0);
    e.mem.set_u32(p + FIELD_B8, 0);
    e.mem.set_u8(p + FIELD_C2, 0);
    e.mem.set_u8(p + FIELD_CC, 1);
    this
}

// Typed from 009edd30
pub fn get_compared_word(e: &mut Engine, this: Ptr, value: u32) -> bool {
    const COMPARED_WORD: u32 = 0xb0;
    value == (e.mem.u32(this.addr() + COMPARED_WORD))
}

// Typed from 009edf40
pub fn dialogue_package_destruct(e: &mut Engine, this: Ptr) {
    const DIALOGUE_PACKAGE_VTABLE: u32 = 0x0109_2f6c;
    const OWNER_SINGLETON: u32 = 0x011d_ea3c;
    const OWNER_PACKAGE: u32 = 0x208;
    const HELD_OBJECT: u32 = 0xa4;
    const MEMBER_80: u32 = 0x80;
    let base = this.addr();
    e.mem.set_u32(base, DIALOGUE_PACKAGE_VTABLE);
    let owner = e.mem.u32(OWNER_SINGLETON);
    if base == e.mem.u32(owner.wrapping_add(OWNER_PACKAGE)) {
        let owner = e.mem.u32(OWNER_SINGLETON);
        e.mem.set_u32(owner.wrapping_add(OWNER_PACKAGE), 0);
    }
    let owner = e.mem.u32(OWNER_SINGLETON);
    if base
        == engine_core::typed_call!(
            super::FAMILY,
            0x009e_e020,
            super::fields::middle_high_process_get_bs_bound(e, crate::word_as(owner))
        )
        .addr()
    {
        let owner = e.mem.u32(OWNER_SINGLETON);
        engine_core::typed_call!(
            super::FAMILY,
            0x005c_8a30,
            super::fields::middle_high_process_set_bs_bound(
                e,
                crate::word_as(owner),
                engine_core::Ptr::new(0)
            )
        );
    }
    let held = e.mem.u32(base + HELD_OBJECT);
    if held != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_8450,
            crate::interface::map_menu_p2::fn_00798450(e, crate::word_as(held), 1u32)
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(base + MEMBER_80))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 009f3800
pub fn sand_box_choice_list_item_construct(
    e: &mut Engine,
    this: Ptr,
    target: Ptr,
    procedure: u32,
    base_score: u32,
) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u32(base, target.addr());
    e.mem.set_u32(base + FIELD_4, procedure);
    e.mem.set_u32(base + FIELD_8, base_score);
    e.mem.set_u32(base + FIELD_C, 0);
    if e.mem.u32(base) != 0 {
        let target = e.mem.u32(base);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
    this
}

// Typed from 009f4060
pub fn sandboxpackage_update_data_handler_test(e: &mut Engine, this: Ptr) {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const CURRENT_TARGET_OBJECT: u32 = 0x3c;
    const CURRENT_TARGET_MARKER: u32 = 0x40;
    const VALUE: u8 = 0x7f;
    let base = this.addr();
    let handler = e.mem.u32(DATA_HANDLER);
    let keep = (handler != 0)
        && (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
        ) != 0);
    if (!keep) && (e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0) {
        let marker = u32::from(e.mem.u8(base + CURRENT_TARGET_MARKER));
        let object = e.mem.u32(base + CURRENT_TARGET_OBJECT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8150,
            crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                e,
                crate::word_as(object),
                crate::word_as(marker),
                crate::word_as(0u32)
            )
        );
    }
    e.mem.set_u32(base + CURRENT_TARGET_OBJECT, 0);
    e.mem.set_u8(base + CURRENT_TARGET_MARKER, VALUE);
}

// Typed from 009f63a0
pub fn sandboxpackage_update_move_count(e: &mut Engine, this: Ptr, start: u32, count: u32) {
    const ARRAY_SIZE: u32 = 8;
    const SHIFT: u32 = 4;
    const ARRAY_BUFFER: u32 = 4;
    let base = this.addr();
    let size = e.mem.u32(base + ARRAY_SIZE);
    let moved = e
        .call(
            0x0042_f5a0,
            &args![size.wrapping_sub(start).wrapping_sub(count), count],
        )
        .u32();
    let gap = (start << SHIFT).wrapping_add(e.mem.u32(base + ARRAY_BUFFER));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_ba80,
        crate::interface::fields::recipemenu_empty_callback(
            e,
            crate::word_as(this),
            crate::word_as(gap),
            crate::word_as(count)
        )
    );
    let size = e.mem.u32(base + ARRAY_SIZE);
    let source = e
        .mem
        .u32(base + ARRAY_BUFFER)
        .wrapping_add(size << SHIFT)
        .wrapping_sub(moved << SHIFT);
    let gap = (start << SHIFT).wrapping_add(e.mem.u32(base + ARRAY_BUFFER));
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_8bd0,
        crate::pathing::arrays::move_8bd0(
            e,
            crate::word_as(this),
            crate::word_as(gap),
            crate::word_as(source),
            crate::word_as(moved)
        )
    );
    let size = e.mem.u32(base + ARRAY_SIZE);
    e.mem.set_u32(base + ARRAY_SIZE, size.wrapping_sub(count));
}

// Typed from 009f6c20
pub fn spectatorpackage_update_set_targeted(e: &mut Engine, this: Ptr, source: Ptr) {
    const THREAT_SOURCE: u32 = 0;
    const SLOT: u32 = 0x42c;
    const THREAT_TARGET: u32 = 4;
    const THREAT_HAS_SOURCE: u32 = 0x2c;
    const THREAT_HAS_TARGET: u32 = 0x2d;
    let base = this.addr();
    e.mem.set_u32(base + THREAT_SOURCE, source.addr());
    let target = e.vcall(source.addr(), SLOT, &args![]).u32();
    e.mem.set_u32(base + THREAT_TARGET, target);
    e.mem.set_u8(base + THREAT_HAS_SOURCE, 1);
    let has_target = u8::from(e.mem.u32(base + THREAT_TARGET) != 0);
    e.mem.set_u8(base + THREAT_HAS_TARGET, has_target);
    let source = e.mem.u32(base + THREAT_SOURCE);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(source), 1u8); words source, 1u32);
    if e.mem.u32(base + THREAT_TARGET) != 0 {
        let target = e.mem.u32(base + THREAT_TARGET);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009f_6d50,
        crate::ai::run_009f6c90::fn_009f6d50(e, crate::word_as(this))
    );
}

// Typed from 009f6c90
pub fn destruct(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0xe8;
    let member = this.addr() + FIELD_30;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, member)
    )) != 0
    {
        let pointer = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, member)
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(pointer))
        ) != 0
        {
            let pointer = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, member)
            );
            let owner = engine_core::typed_call!(
                super::FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, crate::word_as(pointer))
            );
            let pointer = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, member)
            );
            e.vcall(owner, SLOT, &args![pointer]);
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(member),
                engine_core::Ptr::new(0)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(member))
    );
}

// Typed from 009f7fe0
pub fn spectatorpackage_get_threat_info_list(e: &mut Engine, this: Ptr) -> bool {
    const THREAT_INFO_LIST: u32 = 0xa0;
    const FLAG_COMPLETED: u32 = 0x90;
    let base = this.addr();
    ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, base + THREAT_INFO_LIST)
    )) == 0)
        || (e.mem.u8(base + FLAG_COMPLETED) != 0)
}

// Typed from 009f8ac0
pub fn spectatorpackage_get_array_buffer(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const ARRAY_BUFFER: u32 = 4;
    const THREAT_SIZE: u32 = 0x34;
    let buffer = e.mem.u32(this.addr() + ARRAY_BUFFER);
    Ptr::<()>::new(index.wrapping_mul(THREAT_SIZE).wrapping_add(buffer))
}

// Typed from 009f9040
pub fn spectatorpackage_update_threats_move(
    e: &mut Engine,
    this: Ptr,
    alloc_size: u32,
    count: u32,
) {
    const ARRAY_BUFFER: u32 = 4;
    const SLOT: u32 = 4;
    const ARRAY_ALLOC_SIZE: u32 = 0xc;
    const SLOT_2: u32 = 0xc;
    let base = this.addr();
    if e.mem.u32(base + ARRAY_BUFFER) == 0 {
        let buffer = e.vcall(base, SLOT, &args![alloc_size]).u32();
        e.mem.set_u32(base + ARRAY_BUFFER, buffer);
        e.mem.set_u32(base + ARRAY_ALLOC_SIZE, alloc_size);
        return;
    }
    if count == e.mem.u32(base + ARRAY_ALLOC_SIZE) {
        let buffer = e.mem.u32(base + ARRAY_BUFFER);
        let buffer = e.vcall(base, SLOT_2, &args![buffer, alloc_size]).u32();
        e.mem.set_u32(base + ARRAY_BUFFER, buffer);
    } else {
        let fresh = e.vcall(base, SLOT, &args![alloc_size]).u32();
        let buffer = e.mem.u32(base + ARRAY_BUFFER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_8fa0,
            crate::ai::run_009f8fa0::fn_009f8fa0(
                e,
                crate::word_as(this),
                crate::word_as(fresh),
                crate::word_as(buffer),
                crate::word_as(count)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(base + ARRAY_BUFFER, fresh);
    }
}

// Typed from 009f9250
pub fn trespass_package_construct(
    e: &mut Engine,
    this: Ptr,
    location: Ptr,
    owner: Ptr,
    object_owned: Ptr,
    warning_level: i32,
) -> Ptr {
    const TRESPASS_PACKAGE_VTABLE: u32 = 0x0109_39ec;
    const FWARNINGTIMER: u32 = 0x80;
    const IWARNING: u32 = 0x84;
    const P_OWNER: u32 = 0x88;
    const P_OBJECT_OWNED: u32 = 0x8c;
    const ARGUMENT: u32 = 0x17;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 0x10;
    const ARGUMENT_4: u32 = 0x14;
    const ARGUMENT_5: u32 = 0x80;
    const I_CRIME_NUMBER: u32 = 0x90;
    const IWARNINGLEVEL: u32 = 0x94;
    const I_NUMBER_ACTORS: u32 = 0x98;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TRESPASS_PACKAGE_VTABLE);
    e.mem.set_f32(this.byte_add(FWARNINGTIMER).addr(), 0.0);
    e.mem.set_i32(this.byte_add(IWARNING).addr(), 0);
    e.mem.set_u32(this.byte_add(P_OWNER).addr(), owner.addr());
    e.mem
        .set_u32(this.byte_add(P_OBJECT_OWNED).addr(), object_owned.addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0fc0,
        crate::forms::package::set_pack_type(e, crate::word_as(this), crate::word_as(ARGUMENT))
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b40, crate::magic::components::reanimateeffect_set(e, crate::word_as(this), true); words this, 1u32);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(this), true); words this, 1u32);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    let package_location = if block == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f030,
            crate::forms::lifecycle::package_location_package_location(e, crate::word_as(block))
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_f3c0,
        crate::forms::lifecycle::package_location_set_loc_reference(
            e,
            crate::word_as(package_location),
            crate::word_as(location)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_1d30,
        crate::forms::package::set_location(
            e,
            crate::word_as(this),
            crate::word_as(package_location)
        )
    );
    if package_location != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(
                e,
                crate::word_as(package_location),
                1u32
            )
        );
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))
    )
    .addr();
    let target = if block == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_ff70,
            crate::forms::package_target::construct(e, crate::word_as(block))
        )
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_2fc0,
        crate::forms::package::set_target(e, crate::word_as(this), crate::word_as(target))
    );
    if target != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(e, crate::word_as(target), 1u32)
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(this), crate::word_as(ARGUMENT_4))
    );
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_00b0,
        crate::forms::package_target::set_targ_type(e, crate::word_as(target), 0u32)
    );
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0110,
        crate::forms::package_target::set_targ_reference(
            e,
            crate::word_as(target),
            crate::word_as(location)
        )
    );
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, this)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(
            e,
            crate::word_as(target),
            crate::word_as(ARGUMENT_5)
        )
    );
    e.mem.set_i32(this.byte_add(I_CRIME_NUMBER).addr(), -1);
    e.mem
        .set_i32(this.byte_add(IWARNINGLEVEL).addr(), warning_level);
    e.mem.set_i32(this.byte_add(I_NUMBER_ACTORS).addr(), 0);
    this
}

// Typed from 009f9450
pub fn trespass_package_destruct(e: &mut Engine, this: Ptr) {
    const TRESPASS_PACKAGE_VTABLE: u32 = 0x0109_39ec;
    const PLAYER: u32 = 0x011d_ea3c;
    e.mem.set_u32(this.addr(), TRESPASS_PACKAGE_VTABLE);
    let player = e.mem.u32(PLAYER);
    if player != 0 {
        let holder = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(player)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_ce10,
            crate::extra_data::packages::forget_trespass_package(
                e,
                crate::word_as(holder),
                crate::word_as(this)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 009f94d0
pub fn trespasspackage_set_iwarning(e: &mut Engine, this: Ptr, count: i32) {
    const IWARNING: u32 = 0x84;
    let warning = e.mem.i32(this.byte_add(IWARNING).addr());
    e.mem
        .set_i32(this.byte_add(IWARNING).addr(), warning.wrapping_add(count));
}

// Typed from 009f9720
pub fn trespasspackage_update_tes_package_form_init_load(e: &mut Engine, this: Ptr) {
    const P_OWNER: u32 = 0x88;
    const P_OBJECT_OWNED: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_96c0,
        crate::forms::package_save::after_load(e, crate::word_as(this))
    );
    let owner = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OWNER).addr()));
    if !owner.is_null() {
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(owner))
        );
        e.mem
            .set_u32(this.byte_add(P_OWNER).addr(), (Ptr::<()>::new(form)).addr());
    }
    let object_owned = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OBJECT_OWNED).addr()));
    if !object_owned.is_null() {
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(object_owned))
        );
        e.mem.set_u32(
            this.byte_add(P_OBJECT_OWNED).addr(),
            (Ptr::<()>::new(form)).addr(),
        );
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_86d0, low_process_get_number_of_items_activated(Ptr) -> i32),
        entry!(
            0x006b_f8f0,
            bs_simple_array_item_change_remove(Ptr, u32, bool)
        ),
        entry!(0x006c_fc20, bs_scrap_array_combat_plan_node_reallocate(Ptr, u32, u32) -> u32),
        entry!(0x006f_2870, bs_scrap_array_combat_plan_node_allocate(Ptr, u32) -> u32),
        entry!(0x0087_d670, query_step(Ptr) -> u32),
        entry!(0x0087_d6d0, get_step(Ptr) -> u32),
        entry!(0x0087_d6f0, get_offset(Ptr) -> u32),
        entry!(0x0087_d720, get_offset_2(Ptr) -> u32),
        entry!(0x0087_d790, get_step_2(Ptr) -> u32),
        entry!(0x0087_d7b0, get_step_3(Ptr) -> u32),
        entry!(0x0087_d830, actor_destruct(Ptr, u32) -> Ptr),
        entry!(0x0087_d880, object_get(Ptr) -> f32),
        entry!(0x008a_82e0, invoke_non_player_step(Ptr)),
        entry!(0x008c_9d70, ai_task_thread_on_startup(Ptr)),
        entry!(0x008c_9e40, ai_task_thread_on_shutdown(Ptr)),
        entry!(0x008c_a3e0, ai_task_message_pool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_a570, mobile_message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_a9e0, message_construct_copy(Ptr, Ptr) -> Ptr),
        entry!(0x008d_1920, camerashake_initialize_globals()),
        entry!(0x008d_4500, creature_constructor_ov2(Ptr, u32) -> Ptr),
        entry!(0x008d_48d0, creature_invoke_in_order(Ptr, u32, f32)),
        entry!(0x008d_4930, creature_query_owner_call(Ptr, u32, f32, u32) -> u32),
        entry!(0x008d_4990, creature_invoke_in_order_2(Ptr, u32, f32, u32)),
        entry!(0x008d_49f0, creature_invoke_in_order_3(Ptr, u32, f32, u32)),
        entry!(0x008d_4a50, creature_invoke_in_order_4(Ptr, u32, f32)),
        entry!(0x008d_5020, construct(u32)),
        entry!(0x008d_50a0, update_free(u32)),
        entry!(0x008d_50e0, invoke_held_run(u32)),
        entry!(0x008d_51f0, character_progression_q_ready_to_level_up(Ptr) -> u8),
        entry!(0x008d_5210, character_progression_begin_level_up(Ptr)),
        entry!(
            0x008d_5270,
            falloutcharacterprogression_update_player_level(Ptr)
        ),
        entry!(0x008d_5510, invoke_save_data(u32, u32)),
        entry!(0x008d_5550, tes_form_load_game_data_old(u32, u32, u32)),
        entry!(0x008d_6000, followerbarks_update_tick_count(Ptr, u32, u32)),
        entry!(0x008d_6f10, invoke_mask(Ptr, u32)),
        entry!(0x008d_6f50, invoke_member_test(Ptr, u32)),
        entry!(
            0x008d_7de0,
            low_process_set_current_action_complete(Ptr, u8)
        ),
        entry!(0x008d_7ea0, low_process_set_follower(Ptr, u8)),
        entry!(0x008d_7f40, highprocess_update_clock(Ptr, f32)),
        entry!(0x008d_7fe0, low_process_set_target_activated(Ptr, u8)),
        entry!(0x008d_8020, low_process_set_package_done_once(Ptr, u8)),
        entry!(0x008d_8080, low_process_set_locked_location(Ptr, u8)),
        entry!(0x008d_80c0, low_process_set_alert(Ptr, u8)),
        entry!(0x008d_8240, middle_high_process_is_current_weapon_grenade_or_mine(Ptr) -> u8),
        entry!(0x008d_8460, middle_high_process_get_run_once_package_instance_data(Ptr) -> Ptr),
        entry!(
            0x008d_8740,
            middle_high_process_set_3d_update_flag(Ptr, u32)
        ),
        entry!(
            0x008d_8770,
            middle_high_process_clear_3d_update_flag(Ptr, u32)
        ),
        entry!(0x008d_87c0, middle_high_process_get_3d_update_flag(Ptr, u32) -> bool),
        entry!(0x008d_8a60, middle_high_process_get_weapon_condition_stage(Ptr) -> i32),
        entry!(0x008d_8c00, middle_high_process_get_lighting_shader_property(Ptr) -> Ptr),
        entry!(
            0x008d_8ca0,
            high_process_mod_number_guards_arresting(Ptr, u32)
        ),
        entry!(0x008d_8e60, high_process_get_sound_handle(Ptr, Ptr, u32) -> Ptr),
        entry!(0x008d_9570, high_process_set_detection_modifier_timer(Ptr)),
        entry!(0x008d_95d0, high_process_get_current_process_anim_idle(Ptr) -> Ptr),
        entry!(0x008d_95f0, high_process_get_current_process_anim_idle_kf(Ptr) -> Ptr),
        entry!(
            0x008d_96d0,
            high_process_remove_post_animation_action(Ptr, u32)
        ),
        entry!(0x008d_a3d0, ni_pointer_query_offset(Ptr) -> u32),
        entry!(0x008d_a8b0, high_process_setup_new_package(Ptr)),
        entry!(0x008d_a9f0, high_process_end_move_message(Ptr, Ptr)),
        entry!(
            0x008d_ae00,
            high_process_finish_setup_special_idle(Ptr, Ptr)
        ),
        entry!(0x008d_bdc0, high_process_clear_greeting_info_data(Ptr)),
        entry!(0x008d_d8a0, middle_high_process_process_notify(Ptr, u32)),
        entry!(0x008d_d8e0, high_process_process_alert_behavior(Ptr, Ptr)),
        entry!(0x008e_5670, highprocess_query_actor_character_controller(Ptr) -> u32),
        entry!(0x008e_56b0, highprocess_invoke_ni_pointer_set(Ptr)),
        entry!(0x008e_5700, highprocess_get_shape_phantom(Ptr) -> bool),
        entry!(0x008e_7c20, pathing_request_initialize_offset(Ptr, f32)),
        entry!(0x008e_bb50, high_process_process_steal(Ptr, Ptr)),
        entry!(0x008e_bbe0, highprocess_set_process_target(Ptr, Ptr)),
        entry!(0x008f_f030, high_process_skip_fade_in(Ptr, u32)),
        entry!(
            0x0090_0ec0,
            high_process_set_default_head_track_target(Ptr, u32)
        ),
        entry!(
            0x0090_0f00,
            high_process_set_action_head_track_target(Ptr, u32)
        ),
        entry!(0x0090_1360, high_process_clear_path_look_target(Ptr, u32)),
        entry!(0x0090_1710, high_process_set_detection_modifier(Ptr, f32)),
        entry!(0x0090_1740, highprocess_invoke_package_type(Ptr, u32)),
        entry!(0x0090_1990, high_process_compute_can_respond_to_dialogue_from_npc(Ptr, u32, u32) -> bool),
        entry!(0x0090_2190, high_process_create_muzzle_flash(Ptr, u32, u32)),
        entry!(0x0090_2230, high_process_clear_muzzle_flash(Ptr)),
        entry!(0x0090_3600, highprocess_query_offset(Ptr, u32) -> u32),
        entry!(0x0090_3bb0, highprocess_get_package_on_begin(Ptr) -> Ptr),
        entry!(0x0090_3bd0, highprocess_get_package_on_begin_2(Ptr) -> Ptr),
        entry!(0x0090_3cd0, highprocess_get_package_on_change(Ptr) -> Ptr),
        entry!(0x0090_3cf0, highprocess_get_package_on_change_2(Ptr) -> Ptr),
        entry!(0x0090_3de0, highprocess_get_package_on_end(Ptr) -> Ptr),
        entry!(0x0090_3e00, highprocess_get_package_on_end_2(Ptr) -> Ptr),
        entry!(0x0090_3e20, highprocess_get_package_on_end_3(Ptr) -> Ptr),
        entry!(0x0090_5280, high_process_set_animation(Ptr, Ptr)),
        entry!(0x0090_52c0, highprocess_get_offset(Ptr, u32) -> Ptr),
        entry!(0x0090_52e0, highprocess_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x0090_56c0, bst_message_queue_actor_pathing_message_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0090_57d0, highprocess_initialize_2(Ptr, u32) -> Ptr),
        entry!(0x0090_5a10, highprocess_update_array_is_full(Ptr) -> u32),
        entry!(0x0090_5aa0, highprocess_test_free_list_take(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0090_5b00, construct_2(Ptr, u32)),
        entry!(0x0090_6130, lip_task_map_iterator_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0090_63b0, lock_free_map_query_lock(u32, u32, u32, u32, u32) -> u8),
        entry!(0x0090_67f0, lock_free_map_destruct(Ptr, u32) -> Ptr),
        entry!(
            0x0091_4be0,
            middle_high_process_handle_deleted_reference(Ptr, u32)
        ),
        entry!(
            0x0091_ebb0,
            middle_high_process_set_run_once_package(Ptr, u32, u32)
        ),
        entry!(0x0091_ec70, middle_high_process_get_instance_data_that_is_running(Ptr) -> u32),
        entry!(0x0091_ecb0, middle_high_process_get_actor_package_that_is_running(Ptr) -> u32),
        entry!(0x0091_ee70, middle_high_process_clear_run_once_package(Ptr)),
        entry!(
            0x0091_ef10,
            middle_high_process_set_procedure_index_running(Ptr, u32)
        ),
        entry!(0x0091_efc0, middle_high_process_end_move_message(Ptr, u32)),
        entry!(0x0092_1e30, middlehighprocess_query_animation_call(u32) -> u32),
        entry!(0x0092_4080, middlehighprocess_get_slot(Ptr, u32, u8) -> u32),
        entry!(
            0x0092_8d20,
            middle_high_process_set_should_refresh_magic_shaders_effects(Ptr, u8, u8, u8)
        ),
        entry!(0x0092_9280, middle_high_process_get_face_animation_data(Ptr, u32) -> u32),
        entry!(0x0092_9390, middlehighprocess_get(u32, u32) -> bool),
        entry!(0x0092_adb0, middle_high_process_process_patrol_init(Ptr, u32, u32) -> bool),
        entry!(0x0092_b440, middlehighprocess_get_offset(u32) -> u32),
        entry!(0x0092_b550, middlehighprocess_get_offset_2(u32) -> u32),
        entry!(0x0092_c890, middlehighprocess_invoke_cell_release(u32)),
        entry!(0x0092_c8b0, middlehighprocess_update_cell_release(u32, u32) -> u32),
        entry!(0x0092_c900, middlehighprocess_update_cell_release_2(u32, u32) -> u32),
        entry!(0x0093_a5a0, camera_caster_vector_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x0093_a660,
            player_character_remove_actor_from_playercombat_list(Ptr, Ptr)
        ),
        entry!(
            0x0093_a690,
            player_character_add_actor_to_player_combat_list(Ptr, Ptr)
        ),
        entry!(0x0093_ab30, playercharacter_invoke_record(Ptr, u32)),
        entry!(0x0093_dd20, playercharacter_invoke_mask(Ptr)),
        entry!(0x0093_e750, playercharacter_initialize_globals()),
        entry!(0x0093_e840, playercharacter_invoke_global(Ptr)),
        entry!(0x0094_4270, playercharacter_read_global() -> u8),
        entry!(
            0x0094_42e0,
            playercharacter_set_f_time_since_last_ammo_regen_tick(Ptr, f32)
        ),
        entry!(0x0094_43c0, playercharacter_get_bool(Ptr) -> bool),
        entry!(0x0094_4480, playercharacter_unsigned_int(Ptr, i32, i32) -> i32),
        entry!(0x0094_44a0, playercharacter_read_global_2() -> u8),
        entry!(0x0094_8000, playercharacter_construct(Ptr, u32) -> Ptr),
        entry!(0x0094_c490, actor_value_owner_query_get_modifier(Ptr, u32) -> f32),
        entry!(0x0094_c4c0, actor_value_owner_query_get_modifier_2(Ptr, u32) -> f32),
        entry!(0x0094_c8e0, player_character_set_selected_spell(Ptr, u32)),
        entry!(0x0094_dbb0, playercharacter_construct_2(Ptr) -> Ptr),
        entry!(0x0094_eaf0, playercharacter_update_slot(Ptr, Ptr, bool)),
        entry!(0x0095_08f0, playercharacter_invoke_slot(Ptr, u32, f32)),
        entry!(0x0095_0a10, playercharacter_query_p_inventory_animation(Ptr) -> u32),
        entry!(0x0095_0a90, playercharacter_query_p1st_person_biped_anim(Ptr) -> u32),
        entry!(0x0095_0b00, player_character_get_biped(Ptr, u8) -> u32),
        entry!(0x0095_0b30, player_character_is_1st_person_biped(Ptr, u32) -> bool),
        entry!(0x0095_26b0, player_character_is_god_mode() -> u8),
        entry!(0x0095_26f0, player_character_is_demigod_mode() -> u8),
        entry!(0x0095_29d0, player_character_set_active_quest(Ptr, u32)),
        entry!(0x0095_2ba0, player_character_get_current_target_list(Ptr) -> u32),
        entry!(0x0095_2f90, player_character_remove_player_map_marker(Ptr)),
        entry!(0x0095_3c20, player_character_get_number_actors_in_combat(Ptr) -> u32),
        entry!(0x0095_3c80, process_lists_test_process_lists(Ptr) -> bool),
        entry!(0x0095_4960, playercharacter_query_is_god_mode(Ptr, u8, u32) -> f32),
        entry!(0x0095_e670, playercharacter_invoke_function(Ptr, Ptr, u32)),
        entry!(
            0x0095_edf0,
            player_character_setup_3rd_person_camera_caster(Ptr)
        ),
        entry!(0x0095_f590, player_character_set_controls_disabled(Ptr, u8)),
        entry!(0x0096_1200, playercharacter_invoke_body_lookup(Ptr, Ptr)),
        entry!(0x0096_1230, playercharacter_invoke_body_lookup_2(Ptr, Ptr)),
        entry!(0x0096_1280, playercharacter_release(Ptr) -> Ptr),
        entry!(
            0x0096_1d90,
            playercharacter_update_player_stop_vanity_mode(Ptr, u8)
        ),
        entry!(0x0096_1de0, playercharacter_invoke_function_2(Ptr, f32)),
        entry!(0x0096_2450, playercharacter_invoke_get_char_controller(Ptr)),
        entry!(0x0096_2590, playercharacter_invoke_function_3(Ptr)),
        entry!(0x0096_27a0, playercharacter_update_setting_string(Ptr)),
        entry!(0x0096_afe0, construct_3(Ptr, u32, u32) -> Ptr),
        entry!(0x0097_8ef0, address_of_offset(Ptr) -> u32),
        entry!(0x0097_95c0, set_offset(Ptr, f32)),
        entry!(0x0097_b940, combatactions_get(Ptr) -> Ptr),
        entry!(0x0097_be60, combatactions_get_offset(Ptr, u32) -> bool),
        entry!(0x0097_e310, combatcontroller_get_step(Ptr) -> bool),
        entry!(0x0097_ee20, bgs_world_location_initialize(Ptr) -> Ptr),
        entry!(0x0097_ef30, get_offset_3(Ptr) -> u32),
        entry!(0x0097_f220, set_float_minus_one(Ptr)),
        entry!(
            0x0097_f3f0,
            combatcontroller_update_after_target_change(Ptr)
        ),
        entry!(0x0097_f470, combat_controller_check_current_weapon(Ptr)),
        entry!(
            0x0097_f7f0,
            combatcontroller_invoke_p_combat_state(Ptr, u32, f32)
        ),
        entry!(
            0x0097_f930,
            combat_controller_add_target(Ptr, Ptr, u32, u32, f32, f32)
        ),
        entry!(0x0097_f9c0, combat_controller_remove_target(Ptr, Ptr)),
        entry!(0x0097_fa10, combat_controller_is_actora_combat_target(Ptr, Ptr) -> bool),
        entry!(0x0098_04d0, combatcontroller_test_p_action_procedure(Ptr) -> bool),
        entry!(0x0098_07f0, combatcontroller_get_p_action_procedure(Ptr, u32, u32) -> bool),
        entry!(0x0098_1420, combatcontroller_test_p_combat_group(Ptr) -> bool),
        entry!(0x0098_1690, combat_controller_get_look_at_target_index(Ptr, Ptr) -> u32),
        entry!(0x0098_18b0, combatcontroller_test_p_combat_state(Ptr) -> bool),
        entry!(0x0098_1990, combat_controller_is_fleeing(Ptr) -> bool),
        entry!(0x0098_2b20, object_get_2(u32, u32) -> u8),
        entry!(0x0098_2b90, get_offset_4(Ptr) -> u32),
        entry!(0x0098_2be0, test_offset(Ptr) -> bool),
        entry!(0x0098_3720, combatcovermap_update_offset(Ptr, u32, u32)),
        entry!(0x0098_37b0, combatcovermap_construct(Ptr, u32) -> Ptr),
        entry!(0x0098_3910, initialize_globals()),
        entry!(0x0098_4210, combatdialoguemanager_get_stride(Ptr, u32) -> u32),
        entry!(0x0098_6950, combatgroup_construct(Ptr, Ptr) -> Ptr),
        entry!(0x0098_a2e0, combatgroup_address_of_i_non_fleeing_member_count(Ptr) -> bool),
        entry!(0x0098_ad70, combatgroup_get_offset(Ptr) -> bool),
        entry!(0x0099_04c0, combat_group_data_get_members_targets_intersecting(Ptr) -> bool),
        entry!(0x0099_0890, bs_simple_array_get_offset(Ptr) -> u32),
        entry!(0x0099_0a60, combatgroupstrategy_melee_members(Ptr) -> u32),
        entry!(0x0099_0c10, combat_group_strategy_fall_back_update(Ptr, Ptr) -> bool),
        entry!(0x0099_0d30, combat_group_strategy_ambush_update(Ptr, Ptr) -> bool),
        entry!(0x0099_0ec0, combat_group_strategy_advance_update(Ptr, Ptr) -> bool),
        entry!(0x0099_28c0, combatmanager_get_step(Ptr, u32) -> bool),
        entry!(0x0099_31a0, combatmanager_get_step_2(Ptr) -> u32),
        entry!(0x0099_3990, combatmanager_construct(Ptr, u32) -> Ptr),
        entry!(0x0099_3cf0, combatmanager_construct_2(Ptr, u16, u16) -> Ptr),
        entry!(0x0099_4250, get_offset_5(Ptr, u32) -> bool),
        entry!(0x0099_4bb0, get_stride(u32, u32) -> u32),
        entry!(0x0099_57c0, combatplanner_query_offset(Ptr, Ptr) -> u32),
        entry!(0x0099_5800, combat_planner_is_goal_node(Ptr, Ptr) -> bool),
        entry!(0x0099_62f0, combatplanner_test_find_index(Ptr, u32) -> bool),
        entry!(0x0099_6800, combatplanner_update_fill_bytes(Ptr)),
        entry!(0x0099_a3e0, combatstate_get_step(u32) -> bool),
        entry!(0x0099_a9a0, combatstate_invoke_clear_cover_location(Ptr)),
        entry!(0x0099_b540, combatstate_clear_i_flags(Ptr, u32, u8)),
        entry!(0x0099_b580, combatstate_get(Ptr) -> u32),
        entry!(0x009a_0600, combat_state_is_cover_location_valid(Ptr, u32) -> bool),
        entry!(0x009a_3830, combatstate_get_2(Ptr, Ptr) -> bool),
        entry!(0x009a_3d00, update_construct_items(Ptr, u32, u32)),
        entry!(0x009a_3db0, combat_target_data_destruct(Ptr)),
        entry!(
            0x009a_4320,
            bs_simple_array_body_part_move_items(Ptr, u32, u32)
        ),
        entry!(0x009a_43b0, combattargetmap_construct(Ptr, u32) -> Ptr),
        entry!(0x009a_6080, query_called_around(u32) -> u32),
        entry!(0x009a_a280, get_offset_6(Ptr, u32) -> bool),
        entry!(0x009a_ad60, combatworldstate_get_stride(Ptr, u32) -> u32),
        entry!(0x009a_c190, explosion_get_offset(Ptr) -> Ptr),
        entry!(0x009a_cd00, explosion_attach_distant(Ptr)),
        entry!(0x009a_d630, tes_image_space_modifier_get_explosion_in_face() -> Ptr),
        entry!(0x009a_fbb0, explosion_destruct(Ptr, u32) -> Ptr),
        entry!(0x009a_fbe0, explosion_invoke_slot(Ptr)),
        entry!(0x009a_fc70, explosion_query_offset(Ptr, u32) -> u32),
        entry!(0x009b_0c50, explosion_invoke_in_order(Ptr, Ptr)),
        entry!(0x009b_0d30, explosion_invoke_slot_2(Ptr, Ptr)),
        entry!(0x009b_1260, explosion_attach_light(Ptr)),
        entry!(0x009b_12d0, explosion_invoke_offset(Ptr)),
        entry!(0x009b_2c90, explosion_get_offset_2(Ptr) -> Ptr),
        entry!(0x009b_2dd0, explosion_query_offset_2(Ptr, Ptr) -> Ptr),
        entry!(0x009b_2e60, explosion_query_stride(u32, u32) -> Ptr),
        entry!(0x009b_65d0, hitdata_get(u16, i32) -> i32),
        entry!(0x009b_7040, hitdata_get_step(Ptr) -> f32),
        entry!(0x009b_a4e0, bhk_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009c_8640, vats_get_step(Ptr) -> u32),
        entry!(0x009c_8660, vats_get_step_2(Ptr) -> u32),
        entry!(0x009c_8680, vats_get_step_3(Ptr) -> u32),
        entry!(0x009c_8870, vats_destruct(Ptr, u32) -> Ptr),
        entry!(0x009c_9a50, vats_set_vats_light(Ptr, u32, u8)),
        entry!(0x009c_a6e0, combat_procedure_destruct(Ptr, u32) -> Ptr),
        entry!(0x009c_c490, combatprocedureattackmelee_set_offset(u32, u32)),
        entry!(0x009c_f400, combatprocedureattackmelee_get_offset(u32) -> i8),
        entry!(0x009d_0530, combatprocedureattackmelee_clear_s_restricted_moves(Ptr, u16, bool) -> u16),
        entry!(0x009d_1b10, combatprocedureattackranged_get_step(u32) -> f32),
        entry!(0x009d_1b30, combatprocedureattackranged_get_step_2(u32) -> f32),
        entry!(0x009d_1b50, combatprocedureattackranged_get_step_3(Ptr) -> f32),
        entry!(0x009d_3390, combatprocedurebeincover_test_cover_test_2_be0(u32) -> bool),
        entry!(0x009d_6030, construct_4(Ptr, u32, f32, u8, u8) -> Ptr),
        entry!(0x009d_8440, combatproceduremove_get_i_location(Ptr) -> f32),
        entry!(0x009d_8480, clear_reference_pointers(Ptr, Ptr)),
        entry!(0x009d_89a0, load_game(Ptr, u32)),
        entry!(0x009d_8c60, combat_procedure_search_shutdown(Ptr)),
        entry!(
            0x009d_9fa0,
            combat_procedure_search_activated_reference(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x009d_aab0, combat_procedure_use_combat_item_update(Ptr)),
        entry!(0x009e_5ab0, detailedactorpathhandler_initialize_offset(Ptr, u32, f32) -> Ptr),
        entry!(0x009e_99f0, detailedactorpathhandler_actor_avoidance_data(Ptr, Ptr) -> Ptr),
        entry!(0x009e_9af0, construct_5(Ptr) -> Ptr),
        entry!(
            0x009e_9b20,
            detailedactorpathhandler_update_avoid_data_construct_range(Ptr, u32, u32)
        ),
        entry!(0x009e_9c90, ni_t_array_actor_constructor(Ptr, u16, u16) -> Ptr),
        entry!(0x009e_a360, playermover_clear_move_mode(Ptr, u32, bool)),
        entry!(0x009e_a3b0, playermover_clear_move_mode_2(Ptr, u32)),
        entry!(0x009e_ad60, virtual_actor_path_handler_update_while_player_waits(Ptr, f32) -> u32),
        entry!(0x009e_bab0, alarmpackage_query_list_count(Ptr) -> u32),
        entry!(0x009e_d030, back_up_package_construct(Ptr) -> Ptr),
        entry!(0x009e_dbc0, dialogue_package_construct(Ptr) -> Ptr),
        entry!(0x009e_dd30, get_compared_word(Ptr, u32) -> bool),
        entry!(0x009e_df40, dialogue_package_destruct(Ptr)),
        entry!(0x009f_3800, sand_box_choice_list_item_construct(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x009f_4060, sandboxpackage_update_data_handler_test(Ptr)),
        entry!(0x009f_63a0, sandboxpackage_update_move_count(Ptr, u32, u32)),
        entry!(0x009f_6c20, spectatorpackage_update_set_targeted(Ptr, Ptr)),
        entry!(0x009f_6c90, destruct(Ptr)),
        entry!(0x009f_7fe0, spectatorpackage_get_threat_info_list(Ptr) -> bool),
        entry!(0x009f_8ac0, spectatorpackage_get_array_buffer(Ptr, u32) -> Ptr),
        entry!(
            0x009f_9040,
            spectatorpackage_update_threats_move(Ptr, u32, u32)
        ),
        entry!(0x009f_9250, trespass_package_construct(Ptr, Ptr, Ptr, Ptr, i32) -> Ptr),
        entry!(0x009f_9450, trespass_package_destruct(Ptr)),
        entry!(0x009f_94d0, trespasspackage_set_iwarning(Ptr, i32)),
        entry!(
            0x009f_9720,
            trespasspackage_update_tes_package_form_init_load(Ptr)
        ),
    ]
}
