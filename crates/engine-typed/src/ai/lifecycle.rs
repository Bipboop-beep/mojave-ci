//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 0044b730
pub fn lock_free_map_decrement_count(e: &mut Engine, this: Ptr) {
    const OFFSET_18: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(this.addr().wrapping_add(OFFSET_18)))
    );
}

// Typed from 0044bb90
pub fn lipsyncbackgroundmanager_test_in_order(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> bool {
    let buckets = engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_9f80,
        crate::lockfree::map::interface_of(e, crate::word_as(this))
    )
    .addr();
    (engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_c8e0,
        crate::lockfree::iface::find(
            e,
            crate::word_as(buckets),
            crate::word_as(first),
            crate::word_as(second)
        )
    ) != 0)
}

// Typed from 0044bbc0
pub fn lock_free_map_increment_count(e: &mut Engine, this: Ptr) {
    const OFFSET_18: u32 = 0x18;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(this.addr().wrapping_add(OFFSET_18)))
    );
}

// Typed from 004a9950
pub fn ni_tmap_base_set_value(e: &mut Engine, _this: Ptr, item: Ptr, key: u32, value: u8) {
    const M_KEY: u32 = 4;
    const M_VAL: u32 = 8;
    e.mem.set_u32(item.addr() + M_KEY, key);
    e.mem.set_u8(item.addr() + M_VAL, value);
}

// Typed from 00502c90
pub fn middle_low_process_set_package_evaluate_hour(e: &mut Engine, this: Ptr, value: i32) {
    const FIELD_B4: u32 = 0xb4;
    e.mem.set_u32(
        this.addr() + FIELD_B4,
        u32::from_ne_bytes(value.to_ne_bytes()),
    );
}

// Typed from 005a8060
pub fn low_process_set_number_of_items_activated(e: &mut Engine, this: Ptr, value: i32) {
    const OFFSET_58: u32 = 0x58;
    e.mem.set_u32(
        this.addr() + OFFSET_58,
        u32::from_ne_bytes(value.to_ne_bytes()),
    );
}

// Typed from 006cf4a0
pub fn bs_scrap_array_combat_plan_node_deallocate(e: &mut Engine, this: Ptr, block: u32) {
    const OFFSET_10: u32 = 0x10;
    let heap = e.mem.u32(this.addr() + OFFSET_10);
    e.call(0x00aa_5610, &args![heap, block]);
}

// Typed from 006f25b0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0106_d800;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 006f26d0
pub fn bs_simple_array_destruct_2(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0106_d828;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 006f27f0
pub fn bs_simple_array_destruct_3(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0106_d850;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00844560
pub fn construct(e: &mut Engine, this: Ptr, second: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, second);
    this
}

// Typed from 008c1cb0
pub fn destruct(e: &mut Engine, this: Ptr) -> u32 {
    const VTABLE: u32 = 0x0108_4fec;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); registers this, 1u32).u32()
}

// Typed from 008c70c0
pub fn ailineartaskthread_invoke_store_word(e: &mut Engine, this: Ptr, base: u32, size: u32) {
    const RANGE_CURRENT: u32 = 4;
    const RANGE_END: u32 = 8;
    let range = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(range.wrapping_add(RANGE_CURRENT)),
            crate::word_as(base)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(range),
            crate::word_as(base)
        )
    );
    let end = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_0b50,
        crate::forms::run_005e::add(e, crate::word_as(base), crate::word_as(size))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(range.wrapping_add(RANGE_END)),
            crate::word_as(end)
        )
    );
}

// Typed from 008c8190
pub fn aitaskmanager_initialize(e: &mut Engine, msg: Ptr) -> Ptr {
    const VALUE: u32 = 2;
    const UI_COUNT: u32 = 4;
    const P_MOB: u32 = 8;
    e.mem.set_u32(msg.addr(), VALUE);
    e.mem.set_u32(msg.addr() + UI_COUNT, 0);
    e.mem.set_u32(msg.addr() + P_MOB, 0);
    msg
}

// Typed from 008c82e0
pub fn bs_xenon_tasklet_data_construct(e: &mut Engine, this: Ptr, shared: u32) -> Ptr {
    const VTABLE_MOBILE_OBJECT_TASKLET_DATA: u32 = 0x0108_5748;
    const PMOBLIST: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const UI_HIGH_ACTOR_COUNT: u32 = 0x30;
    const E_TYPE: u32 = 0x34;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_7850,
        crate::pathing::search::win32_tasklet_data_new(e, crate::word_as(this))
    );
    e.mem
        .set_u32(this.addr(), VTABLE_MOBILE_OBJECT_TASKLET_DATA);
    e.mem.set_u32(this.addr() + PMOBLIST, 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a440,
        common_message_queue_constructor(
            e,
            crate::word_as(this.addr() + FIELD_1C),
            crate::word_as(shared)
        )
    );
    e.mem.set_u32(this.addr() + UI_HIGH_ACTOR_COUNT, 0);
    e.mem.set_u32(this.addr() + E_TYPE, 0);
    this
}

// Typed from 008c83a0
pub fn bs_xenon_tasklet_data_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_a480,
        crate::ai::process_tasks::common_message_queue_destructor(
            e,
            crate::word_as(this.addr() + FIELD_1C)
        )
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0ec0,
        crate::archives::file_cache::destroy_tasklet_data(e, crate::word_as(this))
    );
}

// Typed from 008c8450
pub fn detection_task_data_handle_count_message(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const F_NUMBER: u32 = 0x38;
    const I_UPDATED: u32 = 0x3c;
    const CRITICAL_SECTION: u32 = 0x011d_fc04;
    const CRITICAL_SECTION_2: u32 = 0x011d_fbe8;
    e.mem.set_f32(this.addr() + F_NUMBER, 0.0);
    e.mem.set_i32(this.addr() + I_UPDATED, 0);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION), 0u32)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION_2), 0u32)
    );
}

// Typed from 008c88b0
pub fn animation_task_data_handle_count_message(e: &mut Engine, _this: Ptr, _unused_1: u32) {
    const CRITICAL_SECTION: u32 = 0x011d_fc38;
    const CRITICAL_SECTION_2: u32 = 0x011d_fc04;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION), 0u32)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION_2), 0u32)
    );
}

// Typed from 008c88e0
pub fn animation_task_data_handle_end_message(e: &mut Engine, _this: Ptr, _unused_1: u32) {
    const CRITICAL_SECTION: u32 = 0x011d_fc04;
    const CRITICAL_SECTION_2: u32 = 0x011d_fc38;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION))
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION_2))
    );
}

// Typed from 008c8a20
pub fn actor_update_task_data_handle_count_message(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const I_UPDATED: u32 = 0x38;
    const CRITICAL_SECTION: u32 = 0x011d_fc38;
    e.mem.set_i32(this.addr() + I_UPDATED, 0);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION), 0u32)
    );
}

// Typed from 008c8ff0
pub fn package_update_task_data_handle_end_message(e: &mut Engine, _this: Ptr, _unused_1: u32) {
    const TASK_SCALE_OBJECT: u32 = 0x011f_6394;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const CRITICAL_SECTION: u32 = 0x011d_fbe8;
    let scale = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TASK_SCALE_OBJECT))
    ))
    .f32();
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_7130,
        super::process_lists::remove_excess_dead(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(scale)
        )
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION))
    );
}

// Typed from 008c90a0
pub fn actors_script_task_data_handle_count_message(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const I_SCRIPTS_RUN: u32 = 0x3c;
    const CRITICAL_SECTION: u32 = 0x011d_fc38;
    const CRITICAL_SECTION_2: u32 = 0x011d_fc04;
    const CRITICAL_SECTION_3: u32 = 0x011d_fbe8;
    e.mem.set_i32(this.addr() + I_SCRIPTS_RUN, 0);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION), 0u32)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION_2), 0u32)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION_3), 0u32)
    );
}

// Typed from 008c90e0
pub fn actors_script_task_data_handle_end_message(e: &mut Engine, _this: Ptr, _unused_1: u32) {
    const CRITICAL_SECTION: u32 = 0x011d_fbe8;
    const CRITICAL_SECTION_2: u32 = 0x011d_fc04;
    const CRITICAL_SECTION_3: u32 = 0x011d_fc38;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION))
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION_2))
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION_3))
    );
}

// Typed from 008c91f0
pub fn movement_task_data_handle_count_message(e: &mut Engine, this: Ptr, _count: u32) {
    const I_UPDATED: u32 = 0x38;
    const CRITICAL_SECTION: u32 = 0x011d_fc04;
    const CRITICAL_SECTION_2: u32 = 0x011d_fbe8;
    e.mem.set_i32(this.addr() + I_UPDATED, 0);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION), 0u32)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION_2), 0u32)
    );
}

// Typed from 008c9300
pub fn movement_task_data_handle_end_message(e: &mut Engine, _this: Ptr, _end_type: u32) {
    const CRITICAL_SECTION: u32 = 0x011d_fbe8;
    const CRITICAL_SECTION_2: u32 = 0x011d_fc04;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION))
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(CRITICAL_SECTION_2))
    );
}

// Typed from 008c9a20
pub fn task_queue_item_new(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, value);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    this
}

// Typed from 008c9a50
pub fn task_queue_item_existing(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 1);
    e.mem.set_u32(this.addr() + OFFSET_8, value);
    this
}

// Typed from 008c9bd0
pub fn ai_task_thread_constructor(e: &mut Engine, this: Ptr, thread_index: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_5818;
    const OFFSET_30: u32 = 0x30;
    const ARGUMENT_3: u32 = 0xa;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_50: u32 = 0x50;
    const FIELD_4C: u32 = 0x4c;
    const OFFSET_48: u32 = 0x48;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6360,
        crate::bs_core::bsthread_xenon::bs_thread_bs_thread(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_c6a0,
        crate::main_unit::unit::fn_0086c6a0(
            e,
            crate::word_as(this.addr() + OFFSET_30),
            0u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_c6a0,
        crate::main_unit::unit::fn_0086c6a0(
            e,
            crate::word_as(this.addr() + FIELD_3C),
            0u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5770,
        crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
            e,
            crate::word_as(this.addr() + OFFSET_50)
        )
    );
    e.mem.set_u32(this.addr() + FIELD_4C, thread_index);
    e.mem.set_u8(this.addr() + OFFSET_48, 0);
    this
}

// Typed from 008c9ef0
pub fn thread_context_destructor(e: &mut Engine, this: Ptr) {
    const OFFSET_50: u32 = 0x50;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_d240,
        crate::forms::lifecycle::tesimagespacemodifier_invoke_tes_form_empty(
            e,
            crate::word_as(this.addr() + OFFSET_50)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(e, crate::word_as(this.addr() + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(e, crate::word_as(this.addr() + OFFSET_30))
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_63c0,
        crate::bs_core::bsthread_xenon::fn_00aa63c0(e, crate::word_as(this))
    );
}

// Typed from 008ca350
pub fn ai_task_message_pool_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_5834;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x10;
    const ARGUMENT_3: u32 = 0x1000;
    const ARGUMENT_4: u32 = 0x0048_3710;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a3c0,
        super::fields::ai_task_message_pool_base_destructor(e, crate::word_as(this))
    );
}

// Typed from 008ca440
pub fn common_message_queue_constructor(e: &mut Engine, this: Ptr, allocator: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0108_5844;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a740,
        message_queue_constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_8, allocator.addr());
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem
        .set_u32(this.addr() + OFFSET_10, this.addr() + FIELD_C);
    this
}

// Typed from 008ca500
pub fn message_queue_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_5864;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a520,
        super::fields::message_queue_base_destructor(e, crate::word_as(this))
    );
}

// Typed from 008ca740
pub fn message_queue_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_MESSAGE_QUEUE: u32 = 0x0108_5864;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a7a0,
        super::fields::message_queue_base_constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_MESSAGE_QUEUE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 008ca800
pub fn message_pool_base_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_MESSAGE_POOL_BASE: u32 = 0x0108_583c;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_MESSAGE_POOL_BASE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    this
}

// Typed from 008d1650
pub fn bsplayerdistancecheckcontroller_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_67fc;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d290, crate::nimain::time_controller::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 008d1720
pub fn bs_player_distance_check_controller_target_is_required_type(
    e: &mut Engine,
    this: Ptr,
) -> bool {
    const M_PK_TARGET: u32 = 0x2c;
    const TARGET_TYPE: u32 = 0x011f_4280;
    let target = Ptr::<()>::new(e.mem.u32(this.addr() + M_PK_TARGET));
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, crate::word_as(TARGET_TYPE), crate::word_as(target))
    )
}

// Typed from 008d17d0
pub fn bsplayerdistancecheckcontroller_invoke_get_callback(
    e: &mut Engine,
    this: Ptr,
    clone: Ptr,
    cloning_process: u32,
) {
    let callback = engine_core::typed_call!(
        super::FAMILY,
        0x009e_32d0,
        super::fields::detailedactorpathhandler_read_u32_at_38(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_e500,
        crate::magic::fields::spellitem_write_u32_at_38(
            e,
            crate::word_as(clone),
            crate::word_as(callback)
        )
    );
    let check_distance = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8120,
        crate::forms::fields::read_f32_at_34(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_9240,
        super::fields::middlehighprocess_write_f32_at_34(
            e,
            crate::word_as(clone),
            crate::word_as(check_distance)
        )
    );
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_cfe0, crate::nimain::time_controller::copy_members(e, crate::word_as(this), crate::word_as(clone), crate::word_as(cloning_process)); registers this, clone, cloning_process);
}

// Typed from 008d43a0
pub fn creature_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0108_70ac;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0108_70a0;
    const OFFSET_88: u32 = 0x88;
    const VTABLE_3: u32 = 0x0108_704c;
    const OFFSET_94: u32 = 0x94;
    const VTABLE_4: u32 = 0x0108_7014;
    const FIELD_A4: u32 = 0xa4;
    const VTABLE_5: u32 = 0x0108_6fe4;
    const FIELD_A8: u32 = 0xa8;
    const VTABLE_6: u32 = 0x0108_6f9c;
    const ARGUMENT_2: u32 = 0x3c;
    const FIELD_1B4: u32 = 0x1b4;
    const GLOBAL: u32 = 0x0101_2054;
    const FIELD_1B8: u32 = 0x1b8;
    const FIELD_1BC: u32 = 0x1bc;
    const OFFSET_140: u32 = 0x140;
    const FIELD_13C: u32 = 0x13c;
    let base = this.addr();
    engine_core::typed_call!(super::FAMILY, 0x0087_d4a0, super::actor_core::construct(e, crate::word_as(this), 1u8); words this, 1u32);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_88, VTABLE_3);
    e.mem.set_u32(base + OFFSET_94, VTABLE_4);
    e.mem.set_u32(base + FIELD_A4, VTABLE_5);
    e.mem.set_u32(base + FIELD_A8, VTABLE_6);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    e.mem.set_u8(base + FIELD_1B4, 0);
    let first = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL));
    e.mem.set_f32(base + FIELD_1B8, first);
    let second = engine_core::x87::x87_quiet(e.mem.f32(GLOBAL));
    e.mem.set_f32(base + FIELD_1BC, second);
    e.mem.set_u32(base + OFFSET_140, 0);
    e.mem.set_u32(base + FIELD_13C, 0);
    this
}

// Typed from 008d48a0
pub fn creature_invoke_in_order(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_06d0,
        super::actor_core_values::slot_394_int(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value)
        )
    );
}

// Typed from 008d4900
pub fn creature_invoke_in_order_2(e: &mut Engine, this: Ptr, index: u32, value: u32, extra: u32) {
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_0950,
        super::actor_core_values::change_value_int(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value),
            crate::word_as(extra)
        )
    );
}

// Typed from 008d4960
pub fn creature_invoke_in_order_3(e: &mut Engine, this: Ptr, index: u32, value: u32, extra: u32) {
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_0c70,
        super::actor_core_values::change_modifier_int(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value),
            crate::word_as(extra)
        )
    );
}

// Typed from 008d49c0
pub fn creature_invoke_in_order_4(e: &mut Engine, this: Ptr, index: u32, value: u32, extra: u32) {
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_0fb0,
        super::actor_core_values::damage_value_int(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value),
            crate::word_as(extra)
        )
    );
}

// Typed from 008d4a20
pub fn creature_invoke_in_order_5(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    let mapped = engine_core::typed_call!(
        super::FAMILY,
        0x008d_4a80,
        super::movement::creature_value_index(e, crate::word_as(this), crate::word_as(index))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_1330,
        super::actor_core_values::slot_3b4_int(
            e,
            crate::word_as(this),
            crate::word_as(mapped),
            crate::word_as(value)
        )
    );
}

// Typed from 008d55b0
pub fn clear(e: &mut Engine, this: u32) {
    const ARGUMENT_1: u32 = 2;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u8(this, 0);
    let required = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(ARGUMENT_1)
        )
    ))
    .u32();
    e.mem.set_u32(this + OFFSET_4, required);
    e.mem.set_u8(this + OFFSET_8, 0);
}

// Typed from 008d56c0
pub fn invoke_buffer_write(e: &mut Engine, this: u32, buffer: u32) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this + OFFSET_4),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
}

// Typed from 008d56f0
pub fn invoke_buffer_read(e: &mut Engine, this: u32, buffer: u32) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this + OFFSET_4),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 008d5720
pub fn clear_2(e: &mut Engine, this: u32, _unused_1: u32) {
    const ARGUMENT_1: u32 = 2;
    const OFFSET_4: u32 = 4;
    e.mem.set_u8(this, 0);
    let required = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(ARGUMENT_1)
        )
    ))
    .u32();
    e.mem.set_u32(this + OFFSET_4, required);
}

// Typed from 008d7270
pub fn detection_event_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const ARGUMENT_3: u32 = 4;
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3_2: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const P_REF: u32 = 0x18;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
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
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(ARGUMENT_3_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(this.addr() + OFFSET_10),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_14),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    let reference = Ptr::<()>::new(e.mem.u32(this.addr() + P_REF));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(reference), 0u32)
    );
}

// Typed from 008d72e0
pub fn highprocess_invoke_load_bytes(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const ARGUMENT_3: u32 = 4;
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3_2: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(this.addr() + OFFSET_10),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_14),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_18)
        )
    );
}

// Typed from 008d73b0
pub fn highprocess_invoke_base_save(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET_24: u32 = 0x24;
    const ARGUMENT_3: u32 = 4;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_28: u32 = 0x28;
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_c890,
        crate::pathing::path_messages::save_path_record(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_24),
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
            crate::word_as(this.addr() + FIELD_2C),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    let first = e.mem.u32(this.addr() + OFFSET_28);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(first), 0u32)
    );
    let second = e.mem.u32(this.addr() + OFFSET_30);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(second), 0u32)
    );
}

// Typed from 008d81a0
pub fn middle_high_process_get_should_check_magic_node(e: &mut Engine, this: Ptr) -> u8 {
    const B_CHECK_MAGIC_NODE: u32 = 0x168;
    e.mem.u8(this.addr() + B_CHECK_MAGIC_NODE)
}

// Typed from 008d8a80
pub fn middle_high_process_set_weapon_condition_stage(e: &mut Engine, this: Ptr, value: i32) {
    const OFFSET_244: u32 = 0x244;
    e.mem.set_u32(
        this.addr() + OFFSET_244,
        u32::from_ne_bytes(value.to_ne_bytes()),
    );
}

// Typed from 008d8c40
pub fn middle_high_process_set_anim_action_success(e: &mut Engine, this: Ptr, value: i16) {
    const FIELD_22A: u32 = 0x22a;
    e.mem.set_u16(
        this.addr() + FIELD_22A,
        u16::from_ne_bytes(value.to_ne_bytes()),
    );
}

// Typed from 008d8cd0
pub fn high_process_set_number_guards_arresting(e: &mut Engine, this: Ptr, value: i32) {
    const FIELD_39C: u32 = 0x39c;
    e.mem.set_u32(
        this.addr() + FIELD_39C,
        u32::from_ne_bytes(value.to_ne_bytes()),
    );
}

// Typed from 008d8d30
pub fn high_process_save_weapon_last_pos(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    const OFFSET_300: u32 = 0x300;
    const OFFSET_304: u32 = 0x304;
    const OFFSET_308: u32 = 0x308;
    e.mem.set_f32(this.addr() + OFFSET_300, x);
    e.mem.set_f32(this.addr() + OFFSET_304, y);
    e.mem.set_f32(this.addr() + OFFSET_308, z);
}

// Typed from 008d8d80
pub fn high_process_reset_search_chatter_timer(e: &mut Engine, this: Ptr) {
    const OFFSET_298: u32 = 0x298;
    e.mem.set_f32(this.addr() + OFFSET_298, 0.0);
}

// Typed from 008d9470
pub fn high_process_reset_search_timer(e: &mut Engine, this: Ptr) {
    const FIELD_2E0: u32 = 0x2e0;
    e.mem.set_f32(this.addr() + FIELD_2E0, 0.0);
}

// Typed from 008da270
pub fn high_process_set_anim_action(e: &mut Engine, this: Ptr, action: i16, anim_seq: Ptr) {
    const S_ANIM_ACTION: u32 = 0x2ec;
    const P_ANIM_SEQ: u32 = 0x2f0;
    e.mem.set_i16(this.addr() + S_ANIM_ACTION, action);
    e.mem.set_u32(this.addr() + P_ANIM_SEQ, anim_seq.addr());
}

// Typed from 008dd860
pub fn query_plus_44(e: &mut Engine, this: Ptr) -> u32 {
    let inner = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_eef0,
        crate::extra_data::more_setters::say_to_response(e, crate::word_as(inner))
    )
}

// Typed from 008df900
pub fn ni_ref_object_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0x011d_77f0;
    const OFFSET_14: u32 = 0x14;
    const VTABLE: u32 = 0x0108_8158;
    const VTABLE_2: u32 = 0x0108_814c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_5580,
        super::operations::highprocess_destruct(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_68b0,
        crate::dispatch::refs::ref_object_new(e, crate::word_as(this.addr() + OFFSET_14))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_14, VTABLE_2);
    this
}

// Typed from 008df9b0
pub fn ni_ref_object_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_6910,
        crate::dispatch::refs::ref_object_drop(e, crate::word_as(this.addr() + OFFSET_14))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_55c0,
        crate::ai::process_tasks::bst_common_ll_message_queue_actor_pathing_message_destructor(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 008f3fe0
pub fn highprocess_test(e: &mut Engine, this: Ptr, actor: u32, _unused_0: u32) -> bool {
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_8f70,
        super::low_process::process_acquire(e, crate::word_as(this), crate::word_as(actor))
    );
    true
}

// Typed from 008f4000
pub fn highprocess_test_2(e: &mut Engine, this: Ptr, actor: u32, _unused_0: u32) -> bool {
    engine_core::typed_call!(
        super::FAMILY,
        0x0091_21e0,
        super::low_process::process_patrol(e, crate::word_as(this), crate::word_as(actor))
    );
    true
}

// Typed from 008fdb90
/// Constructs an avoid area: the base, the start distance from its setting, the rest cleared.
pub fn avoid_area_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const AVOID_AREA_START_DISTANCE: u32 = 0x0101_6970;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_30: u32 = 0x30;
    let base = this.addr();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_2710,
        crate::pathing::arrays::element_ctor_2710(e, crate::word_as(this))
    );
    let start = engine_core::x87::x87_quiet(e.mem.f32(AVOID_AREA_START_DISTANCE));
    e.mem.set_f32(base + OFFSET_24, start);
    e.mem.set_u32(base + OFFSET_28, 0);
    e.mem.set_f32(base + FIELD_2C, 0.0);
    e.mem.set_u32(base + OFFSET_30, 0);
    this
}

// Typed from 00902680
pub fn highprocess_clear_field_10(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    e.mem.set_f32(this.addr() + OFFSET_10, 0.0);
}

// Typed from 00902c60
pub fn highprocess_set_field_c(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_1: u32 = 1;
    let counter = e.mem.u32(this.addr() + FIELD_C);
    e.mem
        .set_u32(this.addr() + FIELD_C, counter.wrapping_add(OFFSET_1));
}

// Typed from 00905650
pub fn highprocess_destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const COMMON_QUEUE_VTABLE: u32 = 0x0108_8418;
    e.mem.set_u32(this.addr(), COMMON_QUEUE_VTABLE);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0090_5670,
        super::fields::highprocess_write_queue_base_vtable_1(e, crate::word_as(this))
    ))
    .ptr::<()>()
}

// Typed from 009058e0
/// Constructs the idle form array with `size` entries.
pub fn idle_form_array_construct(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const IDLE_FORM_ARRAY_VTABLE: u32 = 0x0108_8450;
    e.mem.set_u32(this.addr(), IDLE_FORM_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 00905910
pub fn highprocess_destruct_3(e: &mut Engine, this: Ptr) {
    const IDLE_FORM_ARRAY_VTABLE: u32 = 0x0108_8450;
    e.mem.set_u32(this.addr(), IDLE_FORM_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00905990
pub fn highprocess_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const COMMON_QUEUE_VTABLE: u32 = 0x0108_8418;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_59f0,
        super::fields::highprocess_write_queue_base_vtable_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), COMMON_QUEUE_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 00905ba0
pub fn lip_task_construct(e: &mut Engine, this: Ptr, manager: u32, mobile: u32, third: u32) -> Ptr {
    const LIP_TASK_VTABLE: u32 = 0x0108_85b8;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const ARGUMENT_2: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(base, LIP_TASK_VTABLE);
    e.mem.set_u32(base + OFFSET_30, mobile);
    e.mem.set_u32(base + OFFSET_34, 0);
    e.mem.set_u32(base + OFFSET_38, manager);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cee0,
        crate::lockfree::queued_files::set_name(e, crate::word_as(this), crate::word_as(third))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf60,
        crate::lockfree::queued_files::find_entry(e, crate::word_as(this), ARGUMENT_2)
    );
    this
}

// Typed from 00905e30
pub fn lipsyncbackgroundmanager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0xa;
    const ARGUMENT_3: u32 = 0x25;
    const ARGUMENT_4: u32 = 0xc;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0090_6160,
        crate::lockfree::map::construct_lip_task_map(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    this
}

// Typed from 00906690
pub fn lipsyncbackgroundmanager_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const LIP_TASK_MAP_ITERATOR_VTABLE: u32 = 0x0108_8640;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), LIP_TASK_MAP_ITERATOR_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u8(this.addr() + FIELD_C, 0);
    this
}

// Typed from 00906f60
pub fn construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_f32(this.addr(), 0.0);
    e.mem.set_f32(this.addr() + OFFSET_4, 0.0);
    this
}

// Typed from 009139b0
pub fn middlehighprocess_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const P_EXTRA: u32 = 4;
    const I_NUMBER: u32 = 8;
    const B_EQUIP: u32 = 0xc;
    const B_NOW: u32 = 0xd;
    const B_FORCE_EQUIP: u32 = 0xe;
    const B_PLAY_PICK_UP_SOUNDS: u32 = 0xf;
    const B_FORCE_UNEQUIP: u32 = 0x10;
    const B_EQUIP_CALLING: u32 = 0x11;
    const OFFSET_14: u32 = 0x14;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + P_EXTRA, 0);
    e.mem.set_i32(this.addr() + I_NUMBER, 0);
    e.mem.set_u8(this.addr() + B_EQUIP, 0);
    e.mem.set_u8(this.addr() + B_NOW, 0);
    e.mem.set_u8(this.addr() + B_FORCE_EQUIP, 0);
    e.mem.set_u8(this.addr() + B_PLAY_PICK_UP_SOUNDS, 0);
    e.mem.set_u8(this.addr() + B_FORCE_UNEQUIP, 0);
    e.mem.set_u8(this.addr() + B_EQUIP_CALLING, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(this.addr() + OFFSET_14),
            0u32
        )
    );
    this
}

// Typed from 00914ae0
pub fn middlehighprocess_deferred_hide_limb(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + FIELD_C))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + OFFSET_8))
    );
}

// Typed from 0092c950
pub fn construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0108_9bcc;
    const FIELD_B8: u32 = 0xb8;
    const ARGUMENT_2: u32 = 2;
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_6dc0,
        crate::ai::process_tasks::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_7000,
        construct_4(e, crate::word_as(base + FIELD_B8))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_cc40,
        crate::forms::records::set_tes_response_p_next(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    this
}

// Typed from 00936fd0
pub fn copy_construct(e: &mut Engine, this: u32, source: u32) -> u32 {
    let byte = e.mem.u8(source);
    e.mem.set_u8(this, byte);
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(source))
    ))
    .f32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_5d90,
        crate::forms::region::set_second_float(e, crate::word_as(this), crate::word_as(value))
    );
    this
}

// Typed from 00937000
pub fn construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const P_FAST_MODIFIERS: u32 = 0xc;
    const B_ZERO_VALUES_ALLOWED: u32 = 8;
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + P_FAST_MODIFIERS, 0);
    e.mem.set_u8(this.addr() + B_ZERO_VALUES_ALLOWED, 0);
    this
}

// Typed from 00937030
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_70b0,
        crate::ai::combat_decisions::modifier_list_delete_all_modifiers(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this))
    );
}

// Typed from 00939880
pub fn playercharacter_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FLOAT_CLEARED_BY: u32 = 0x198;
    e.mem.set_f32(this.addr() + FLOAT_CLEARED_BY, 0.0);
    this
}

// Typed from 0093a5d0
pub fn playercharacter_get_b_ai_controlled_to_pos(e: &mut Engine, this: Ptr) -> u8 {
    const B_AI_CONTROLLED_TO_POS: u32 = 0x798;
    e.mem.u8(this.addr() + B_AI_CONTROLLED_TO_POS)
}

// Typed from 0093a640
pub fn playercharacter_get_b_ai_controlled_from_pos(e: &mut Engine, this: Ptr) -> u8 {
    const B_AI_CONTROLLED_FROM_POS: u32 = 0x799;
    e.mem.u8(this.addr() + B_AI_CONTROLLED_FROM_POS)
}

// Typed from 0093e510
pub fn playercharacter_invoke_field_1c(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0052_72b0,
        crate::dispatch::loaded_refs::item_change_cleanup(
            e,
            crate::word_as(this.addr().wrapping_add(FIELD_1C))
        )
    );
}

// Typed from 00944340
pub fn playercharacter_get_b_block_activate(e: &mut Engine, this: Ptr) -> u8 {
    const B_BLOCK_ACTIVATE: u32 = 0x681;
    e.mem.u8(this.addr() + B_BLOCK_ACTIVATE)
}

// Typed from 00944360
pub fn playercharacter_get_b_can_wait(e: &mut Engine, this: Ptr) -> u8 {
    const B_CAN_WAIT: u32 = 0x66e;
    e.mem.u8(this.addr() + B_CAN_WAIT)
}

// Typed from 00950610
pub fn playercharacter_update_f_fov(e: &mut Engine, this: Ptr, fov: f32) -> f32 {
    let fov = engine_core::x87::x87_quiet(fov);
    const F_FOV: u32 = 0x65c;
    e.mem.set_f32(this.addr() + F_FOV, fov);
    let stored = e.mem.f32(this.addr() + F_FOV);
    let scene = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    engine_core::typed_call!(crate::culling::FAMILY, 0x00c5_2020, crate::culling::scene_graph::set_camera_fov(e, crate::word_as(scene), crate::word_as(stored), false, engine_core::Ptr::new(0), false); words scene, stored, 0u32, 0u32, 0u32);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_4000,
        crate::shader::tasks::fov_ratio(e, crate::word_as(fov))
    );
    e.mem.f32(this.addr() + F_FOV)
}

// Typed from 00953f80
pub fn player_character_set_is_a_murderer(e: &mut Engine, this: Ptr) {
    const FIELD_6D8: u32 = 0x6d8;
    const ARGUMENT_2: u32 = 4;
    e.mem.set_u8(this.addr() + FIELD_6D8, 1);
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_ff70,
        super::actor_p7::add_to_counter(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(1u32)
        )
    );
}

// Typed from 0095d090
pub fn player_character_cast_eat_drink_items(e: &mut Engine, this: Ptr) {
    const EAT_DRINK_ITEMS: u32 = 0x238;
    let list = Ptr::<()>::new(e.mem.u32(this.addr() + EAT_DRINK_ITEMS));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
}

// Typed from 0095ee70
pub fn playercharacter_read_global(e: &mut Engine) -> u32 {
    const POINTER: u32 = 0x011d_ea0c;
    let object = e.mem.u32(POINTER);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_0b90, crate::interface::fields::startmenu_write_u8_at_2(e, crate::word_as(object)); registers object).u32()
}

// Typed from 0096a750
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_b4e4;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 0096ad00
pub fn destruct_4(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_c0c8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.addr().wrapping_add(OFFSET_4));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 00978f70
pub fn beam_projectile_destruct(e: &mut Engine, this: Ptr) {
    const BEAM_POINTER: u32 = 0x150;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + BEAM_POINTER))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_c470,
        super::projectile::fn_009bc470(e, crate::word_as(this))
    );
}

// Typed from 00979f70
pub fn combataction_invoke_store_word(e: &mut Engine, this: Ptr, word: u32) {
    const OFFSET_4: u32 = 4;
    let target = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(target),
            crate::word_as(word)
        )
    );
}

// Typed from 0097aeb0
pub fn combatactions_construct(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cb7c;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x11;
    const ARGUMENT_2_2: u32 = 4;
    const ARGUMENT_2_3: u32 = 7;
    const ARGUMENT_2_4: u32 = 0xb;
    const ARGUMENT_2_5: u32 = 0xa;
    const ARGUMENT_3_2: u32 = 2;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_5),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(e, crate::word_as(this), 0u32, 1u32)
    );
    this
}

// Typed from 0097b0b0
pub fn combatactions_construct_2(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cb94;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_2_2: u32 = 8;
    const ARGUMENT_2_3: u32 = 5;
    const ARGUMENT_2_4: u32 = 6;
    const ARGUMENT_2_5: u32 = 0xb;
    const ARGUMENT_2_6: u32 = 0xa;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_5),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_6),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(e, crate::word_as(this), 0u32, 1u32)
    );
    this
}

// Typed from 0097b280
pub fn combatactions_construct_3(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cbac;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x11;
    const ARGUMENT_2_2: u32 = 4;
    const ARGUMENT_2_3: u32 = 8;
    const ARGUMENT_2_4: u32 = 7;
    const ARGUMENT_2_5: u32 = 0xb;
    const ARGUMENT_2_6: u32 = 0xa;
    const ARGUMENT_3_2: u32 = 2;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_5),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_6),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(e, crate::word_as(this), 0u32, 1u32)
    );
    this
}

// Typed from 0097b350
pub fn combatactions_construct_4(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cbc4;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x11;
    const ARGUMENT_2_2: u32 = 3;
    const ARGUMENT_3_2: u32 = 0x12;
    const ARGUMENT_2_3: u32 = 0xb;
    const ARGUMENT_3_3: u32 = 2;
    const ARGUMENT_2_4: u32 = 0xa;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            crate::word_as(ARGUMENT_3_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            crate::word_as(ARGUMENT_3_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(e, crate::word_as(this), 0u32, 1u32)
    );
    this
}

// Typed from 0097b4e0
pub fn combatactions_construct_5(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cbdc;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x11;
    const ARGUMENT_2_2: u32 = 3;
    const ARGUMENT_3_2: u32 = 0x12;
    const ARGUMENT_2_3: u32 = 0xb;
    const ARGUMENT_3_3: u32 = 6;
    const ARGUMENT_2_4: u32 = 0xa;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            crate::word_as(ARGUMENT_3_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            crate::word_as(ARGUMENT_3_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(e, crate::word_as(this), 0u32, 1u32)
    );
    this
}

// Typed from 0097b620
pub fn combatactions_construct_6(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cbf4;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_2_2: u32 = 8;
    const ARGUMENT_2_3: u32 = 5;
    const ARGUMENT_2_4: u32 = 0xb;
    const ARGUMENT_3: u32 = 3;
    const ARGUMENT_2_5: u32 = 0xa;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_5),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(e, crate::word_as(this), 0u32, 1u32)
    );
    this
}

// Typed from 0097b7a0
pub fn combatactions_construct_7(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cc0c;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_2_2: u32 = 7;
    const ARGUMENT_2_3: u32 = 0xb;
    const ARGUMENT_3: u32 = 3;
    const ARGUMENT_2_4: u32 = 0xa;
    const ARGUMENT_2_5: u32 = 9;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_5),
            1u32
        )
    );
    this
}

// Typed from 0097b9e0
pub fn combatactions_construct_8(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cc24;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x11;
    const ARGUMENT_2_2: u32 = 4;
    const ARGUMENT_2_3: u32 = 8;
    const ARGUMENT_2_4: u32 = 7;
    const ARGUMENT_2_5: u32 = 0xb;
    const ARGUMENT_3_2: u32 = 3;
    const ARGUMENT_2_6: u32 = 0xa;
    const ARGUMENT_3_3: u32 = 2;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_4),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_5),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_6),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(e, crate::word_as(this), 0u32, 1u32)
    );
    this
}

// Typed from 0097c700
pub fn combatactions_construct_9(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_ccb4;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_2_2: u32 = 0xa;
    const ARGUMENT_3: u32 = 7;
    const ARGUMENT_2_3: u32 = 0xb;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(u32::MAX)
        )
    );
    this
}

// Typed from 0097c850
pub fn combatactions_construct_10(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cccc;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_2_2: u32 = 0xb;
    const ARGUMENT_2_3: u32 = 0xa;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            crate::word_as(u32::MAX)
        )
    );
    this
}

// Typed from 0097c9d0
pub fn combatactions_construct_11(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cce4;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x11;
    const ARGUMENT_3_2: u32 = 0xe;
    const ARGUMENT_2_2: u32 = 0xe;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    this
}

// Typed from 0097ca60
pub fn combatactions_construct_12(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_ccfc;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x11;
    const ARGUMENT_2_2: u32 = 0xa;
    const ARGUMENT_3_2: u32 = 0xffff_0018;
    const ARGUMENT_2_3: u32 = 3;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            0u32
        )
    );
    this
}

// Typed from 0097cb70
pub fn combatactions_construct_13(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cd14;
    const ARGUMENT_2: u32 = 0xa;
    const ARGUMENT_3: u32 = 0xffff_0018;
    const ARGUMENT_3_2: u32 = 0xf;
    const ARGUMENT_2_2: u32 = 3;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    this
}

// Typed from 0097cc00
pub fn combatactions_construct_14(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cd2c;
    const ARGUMENT_3: u32 = 3;
    const ARGUMENT_2: u32 = 6;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    this
}

// Typed from 0097cc80
pub fn combatactions_construct_15(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cd44;
    const ARGUMENT_2: u32 = 6;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    this
}

// Typed from 0097cd30
pub fn combatactions_construct_16(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cd5c;
    const ARGUMENT_3: u32 = 0xc;
    const ARGUMENT_2: u32 = 0xf;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    this
}

// Typed from 0097cfe0
pub fn combatactions_construct_17(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cd8c;
    const ARGUMENT_2: u32 = 0xd;
    const ARGUMENT_2_2: u32 = 0x10;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(u32::MAX)
        )
    );
    this
}

// Typed from 0097d130
pub fn combatactions_construct_18(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cda4;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_2_2: u32 = 6;
    const ARGUMENT_2_3: u32 = 5;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            1u32
        )
    );
    this
}

// Typed from 0097d1c0
pub fn combatactions_construct_19(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cdbc;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_3: u32 = 0xd;
    const ARGUMENT_2_2: u32 = 5;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            1u32
        )
    );
    this
}

// Typed from 0097d250
pub fn combatactions_construct_20(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_cdd4;
    const ARGUMENT_3: u32 = 0xa;
    const ARGUMENT_2: u32 = 0x11;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(u32::MAX)
        )
    );
    this
}

// Typed from 0097d370
pub fn combat_action_hide_get_debug_text(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    number: u32,
) {
    const NAME_AND_NUMBER: u32 = 0x0108_cde8;
    let name = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9e20,
        crate::ai::actor_state::combat_action_get_name(e, crate::word_as(this))
    );
    e.call(
        0x0040_6d00,
        &args![buffer, size, NAME_AND_NUMBER, name, number],
    );
}

// Typed from 0097e330
pub fn combat_planner_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const COMBAT_PLANNER_VTABLE: u32 = 0x0108_cfd8;
    const OFFSET_2058: u32 = 0x2058;
    const FIELD_205C: u32 = 0x205c;
    const FIELD_20B8: u32 = 0x20b8;
    const FIELD_20C8: u32 = 0x20c8;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_2480,
        combatcontroller_construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), COMBAT_PLANNER_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_2058), 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_a470,
        super::operations::query_2(e, crate::word_as(this.byte_add(FIELD_205C)))
    );
    e.call(0x00aa_53f0, &args![this.byte_add(FIELD_20B8)]);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_58b0,
        super::combat_groups::combatplanner_clear(e, crate::word_as(this.byte_add(FIELD_20C8)))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(this.byte_add(FIELD_20C8)),
            crate::word_as(this)
        )
    );
    this
}

// Typed from 0097e3e0
pub fn combat_planner_destruct(e: &mut Engine, this: Ptr) {
    const COMBAT_PLANNER_VTABLE: u32 = 0x0108_cfd8;
    const FIELD_20C8: u32 = 0x20c8;
    const FIELD_20B8: u32 = 0x20b8;
    e.mem.set_u32(this.addr(), COMBAT_PLANNER_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_5830,
        super::combat_groups::combatplanner_invoke_object_pointer(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_5910,
        crate::ai::combat_behavior::combatplanner_invoke_free(
            e,
            crate::word_as(this.byte_add(FIELD_20C8))
        )
    );
    e.call(0x00aa_5460, &args![this.byte_add(FIELD_20B8)]);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_2530,
        combatcontroller_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0097f2d0
pub fn query_field_9c(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD_9C: u32 = 0x9c;
    let object = Ptr::<()>::new(e.mem.u32(this.addr() + FIELD_9C));
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_f2f0,
        super::fields::read_u8_at_70(e, crate::word_as(object))
    )
}

// Typed from 0097f7a0
pub fn combatcontroller_invoke_p_combat_state(e: &mut Engine, this: Ptr, value: u32, flag: u8) {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.addr() + P_COMBAT_STATE));
    engine_core::typed_call!(super::FAMILY, 0x0099_a650, super::operations::combatstate_invoke_argument(e, crate::word_as(state), crate::word_as(value), crate::word_as(flag)); words state, value, flag);
}

// Typed from 0097f7d0
pub fn combatcontroller_invoke_p_combat_state_2(e: &mut Engine, this: Ptr, value: u32) {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.addr() + P_COMBAT_STATE));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_a680,
        crate::ai::combat_behavior::combatstate_update_f_last_attack_time_stamp_2(
            e,
            crate::word_as(state),
            crate::word_as(value)
        )
    );
}

// Typed from 0097fae0
pub fn combatcontroller_initialize_field_94(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const OFFSET_94: u32 = 0x94;
    let value = e.mem.u32(this.addr().wrapping_add(OFFSET_94));
    e.mem.set_u32(out.addr(), value);
    out
}

// Typed from 0097fb00
pub fn combatcontroller_initialize_field_98(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const OFFSET_98: u32 = 0x98;
    let value = e.mem.u32(this.addr().wrapping_add(OFFSET_98));
    e.mem.set_u32(out.addr(), value);
    out
}

// Typed from 0097fb40
pub fn combatcontroller_initialize_field_9c(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_9C: u32 = 0x9c;
    let value = e.mem.u32(this.addr().wrapping_add(FIELD_9C));
    e.mem.set_u32(out.addr(), value);
    out
}

// Typed from 0097fd60
pub fn combatcontroller_invoke_p_combat_state_3(e: &mut Engine, this: Ptr, value: u32) {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.addr() + P_COMBAT_STATE));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebd0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_7c(
            e,
            crate::word_as(state),
            crate::word_as(value)
        )
    );
}

// Typed from 00980770
pub fn combatcontroller_reserve_cover_location(e: &mut Engine, this: Ptr) {
    const FIELD_E4: u32 = 0xe4;
    let location = e.mem.u32(this.addr().wrapping_add(FIELD_E4));
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0510,
        super::components::combat_cover_map_reserve_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(location)
        )
    );
}

// Typed from 009807b0
pub fn combatcontroller_unreserve_cover_location(e: &mut Engine, this: Ptr) {
    const FIELD_E4: u32 = 0xe4;
    let location = e.mem.u32(this.addr().wrapping_add(FIELD_E4));
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_05b0,
        super::components::combat_cover_map_unreserve_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(location)
        )
    );
}

// Typed from 009807d0
pub fn combat_controller_start_calmed(e: &mut Engine, this: Ptr) {
    const P_ATTACKER: u32 = 0xbc;
    let attacker = Ptr::<()>::new(e.mem.u32(this.addr() + P_ATTACKER));
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(attacker))
    );
}

// Typed from 009818e0
pub fn combatcontroller_invoke_p_combat_state_4(e: &mut Engine, this: Ptr, value: u8) {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.addr() + P_COMBAT_STATE));
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_07b0, crate::cell_refs::fields::tesland_write_u8(e, crate::word_as(state), crate::word_as(value)); words state, value);
}

// Typed from 00981900
pub fn combatcontroller_query_p_combat_state(e: &mut Engine, this: Ptr) -> u8 {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.addr() + P_COMBAT_STATE));
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_73f0,
        super::movement::byte_at_0(e, crate::word_as(state))
    )
}

// Typed from 00981920
pub fn combat_controller_get_target_segment_in_view(e: &mut Engine, this: Ptr) -> u32 {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.addr() + P_COMBAT_STATE));
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7840,
        crate::magic::effect_setting::enchant_effect(e, crate::word_as(state))
    )
}

// Typed from 009819d0
pub fn combatcontroller_invoke_p_combat_state_5(e: &mut Engine, this: Ptr, value: u8) {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.addr() + P_COMBAT_STATE));
    engine_core::typed_call!(super::FAMILY, 0x0097_f450, super::fields::combatcontroller_write_u8_at_77(e, crate::word_as(state), crate::word_as(value)); words state, value);
}

// Typed from 00982430
pub fn combatcontroller_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PROCEDURE_ARRAY_VTABLE: u32 = 0x0108_cff4;
    e.mem.set_u32(this.addr(), PROCEDURE_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00982460
pub fn combatcontroller_destruct(e: &mut Engine, this: Ptr) {
    const PROCEDURE_ARRAY_VTABLE: u32 = 0x0108_cff4;
    e.mem.set_u32(this.addr(), PROCEDURE_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00982480
pub fn combatcontroller_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const PLAN_SEARCH_VTABLE: u32 = 0x0108_d008;
    const OFFSET_4: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    const FIELD_1FF4: u32 = 0x1ff4;
    const OFFSET_2048: u32 = 0x2048;
    const FIELD_204C: u32 = 0x204c;
    const OFFSET_2050: u32 = 0x2050;
    const OFFSET_2054: u32 = 0x2054;
    e.mem.set_u32(this.addr(), PLAN_SEARCH_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9400,
        crate::pathing::info_search::heap_ctor(e, crate::word_as(this.byte_add(OFFSET_4)))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3de0,
        crate::pathing::search::slots_new(e, crate::word_as(this.byte_add(OFFSET_14)))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9470,
        crate::pathing::search::queue_new(e, crate::word_as(this.byte_add(FIELD_1FF4)))
    );
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_2048), 0);
    e.mem.set_u32(this.addr().wrapping_add(FIELD_204C), 0);
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_2050), 0);
    e.mem.set_u8(this.addr().wrapping_add(OFFSET_2054), 0);
    this
}

// Typed from 00982530
pub fn combatcontroller_destruct_2(e: &mut Engine, this: Ptr) {
    const PLAN_SEARCH_VTABLE: u32 = 0x0108_d008;
    const FIELD_1FF4: u32 = 0x1ff4;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), PLAN_SEARCH_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.byte_add(FIELD_1FF4)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.byte_add(OFFSET_14)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_2610,
        crate::dispatch::forward::run_forward_5(e, crate::word_as(this.byte_add(OFFSET_4)))
    );
}

// Typed from 00982f10
pub fn initialize_field_14(e: &mut Engine, this: Ptr, source: Ptr) {
    const OFFSET_14: u32 = 0x14;
    const OFFSET_1: u32 = 1;
    const OFFSET_15: u32 = 0x15;
    let first = e.mem.u8(source.addr());
    e.mem.set_u8(this.addr() + OFFSET_14, first);
    let second = e.mem.u8(source.addr() + OFFSET_1);
    e.mem.set_u8(this.addr() + OFFSET_15, second);
}

// Typed from 00983080
pub fn combat_cover_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0x25;
    const COMBAT_COVER_MAP_VTABLE: u32 = 0x0108_d0e4;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3670,
        super::operations::ni_t_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    e.mem.set_u32(this.addr(), COMBAT_COVER_MAP_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + OFFSET_10),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_5fc0,
        crate::bs_core::pair::fn_00aa5fc0(e, crate::word_as(this.addr() + OFFSET_14))
    );
    this
}

// Typed from 009836d0
pub fn combatcovermap_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_d124;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_c440,
        crate::pathing::arrays::init_dc440(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00983700
pub fn bs_simple_array_destruct_4(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_d124;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00983880
pub fn combatcovermap_destruct(e: &mut Engine, this: Ptr) {
    const NI_TMAP_BASE_VTABLE: u32 = 0x0108_d138;
    const HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), NI_TMAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + HASH_TABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 00983940
pub fn initialize_globals(e: &mut Engine) {
    const BLOCK: u32 = 0x011f_1708;
    let block = e.mem.u32(BLOCK);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
    e.mem.set_u32(BLOCK, 0);
}

// Typed from 00984b20
pub fn combatgoal_construct(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d47c;
    const ARGUMENT_2: u32 = 3;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            0u32,
            1u32
        )
    );
    this
}

// Typed from 00984ba0
pub fn combat_goal_construct(e: &mut Engine, this: u32, goal_type: u32) -> u32 {
    const COMBAT_GOAL_VTABLE: u32 = 0x0108_d440;
    const OFFSET_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    e.mem.set_u32(this, COMBAT_GOAL_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(this + OFFSET_4))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(this + FIELD_C))
    );
    e.mem.set_u32(this + OFFSET_14, goal_type);
    e.mem.set_u32(this + OFFSET_18, 0);
    this
}

// Typed from 00984c20
pub fn combatgoal_construct_2(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d488;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x10;
    const ARGUMENT_2_2: u32 = 3;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    this
}

// Typed from 00984cb0
pub fn combatgoal_construct_3(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d494;
    const ARGUMENT_2: u32 = 0xe;
    const ARGUMENT_2_2: u32 = 0xf;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    this
}

// Typed from 00984d40
pub fn combatgoal_construct_4(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4a0;
    const ARGUMENT_2: u32 = 0xf;
    const ARGUMENT_3: u32 = 8;
    const ARGUMENT_3_2: u32 = 7;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    this
}

// Typed from 00984dd0
pub fn combatgoal_construct_5(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4ac;
    const ARGUMENT_2: u32 = 0x16;
    const ARGUMENT_3: u32 = 0xffff_0016;
    const ARGUMENT_2_2: u32 = 0xf;
    const ARGUMENT_2_3: u32 = 0xd;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_3),
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00984e60
pub fn combatgoal_construct_6(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4b8;
    const ARGUMENT_2: u32 = 0x16;
    const ARGUMENT_3: u32 = 0xffff_0017;
    const ARGUMENT_2_2: u32 = 0x10;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00984ee0
pub fn combatgoal_construct_7(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4c4;
    const ARGUMENT_2: u32 = 0x13;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(this), 1u32)
    );
    this
}

// Typed from 00984f80
pub fn combatgoal_construct_8(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4d0;
    const ARGUMENT_2: u32 = 0x13;
    const ARGUMENT_3: u32 = 2;
    const ARGUMENT_3_2: u32 = 5;
    const ARGUMENT_2_2: u32 = 2;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(this), crate::word_as(ARGUMENT_2_2))
    );
    this
}

// Typed from 00985000
pub fn combatgoal_construct_9(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4dc;
    const ARGUMENT_2: u32 = 0x13;
    const ARGUMENT_3: u32 = 3;
    const ARGUMENT_2_2: u32 = 0x11;
    const ARGUMENT_3_2: u32 = 0xf;
    const ARGUMENT_2_3: u32 = 3;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(this), crate::word_as(ARGUMENT_2_3))
    );
    this
}

// Typed from 00985080
pub fn combatgoal_construct_10(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4e8;
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 7;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00985100
pub fn combatgoal_construct_11(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d4f4;
    const ARGUMENT_2: u32 = 0x13;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_3_2: u32 = 6;
    const ARGUMENT_2_2: u32 = 4;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3_2)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(this), crate::word_as(ARGUMENT_2_2))
    );
    this
}

// Typed from 00985180
pub fn combatgoal_construct_12(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d500;
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 8;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00985200
pub fn combatgoal_construct_13(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d50c;
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 9;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00985280
pub fn combatgoal_construct_14(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d518;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_2_2: u32 = 0x11;
    const ARGUMENT_3: u32 = 0x3c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00985300
pub fn combatgoal_construct_15(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d524;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_2_2: u32 = 9;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2_2),
            1u32
        )
    );
    this
}

// Typed from 00985390
pub fn combatgoal_construct_16(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const VTABLE: u32 = 0x0108_d530;
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 0x10;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4ba0,
        combat_goal_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00985980
pub fn combatgroup_initialize_f_damage_per_second(e: &mut Engine, this: Ptr, other: Ptr) {
    const F_DAMAGE_PER_SECOND: u32 = 8;
    const F_COMBAT_STRENGTH: u32 = 0xc;
    const P_CLUSTER: u32 = 0x10;
    let damage = engine_core::x87::x87_quiet(e.mem.f32(other.addr() + F_DAMAGE_PER_SECOND));
    e.mem.set_f32(this.addr() + F_DAMAGE_PER_SECOND, damage);
    let strength = engine_core::x87::x87_quiet(e.mem.f32(other.addr() + F_COMBAT_STRENGTH));
    e.mem.set_f32(this.addr() + F_COMBAT_STRENGTH, strength);
    let cluster = Ptr::<()>::new(e.mem.u32(other.addr() + P_CLUSTER));
    e.mem.set_u32(this.addr() + P_CLUSTER, cluster.addr());
}

// Typed from 00985ae0
pub fn combatgroup_call_member_save_bytes(e: &mut Engine, this: Ptr, buffer: Ptr, _unused_2: u32) {
    const ARGUMENT_3: u32 = 0x10;
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_3_2: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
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
            crate::word_as(this.byte_add(OFFSET_10)),
            crate::word_as(ARGUMENT_3_2),
            0u32
        )
    );
}

// Typed from 00985b10
pub fn combatgroup_call_member_load_bytes(e: &mut Engine, this: Ptr, buffer: Ptr, _unused_2: u32) {
    const ARGUMENT_3: u32 = 0x10;
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_3_2: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(OFFSET_10)),
            crate::word_as(ARGUMENT_3_2)
        )
    );
}

// Typed from 009863b0
pub fn combatgroup_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_28: u32 = 0x28;
    const OFFSET_18: u32 = 0x18;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_f560,
        combatgroup_destruct_7(e, crate::word_as(this.byte_add(OFFSET_28)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_f560,
        combatgroup_destruct_7(e, crate::word_as(this.byte_add(OFFSET_18)))
    );
}

// Typed from 0098dc00
pub fn combatgroup_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + OFFSET_10, 0);
    this
}

// Typed from 0098dc20
pub fn combatgroup_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(
            e,
            crate::word_as(this.byte_add(OFFSET_4))
        )
    );
    this
}

// Typed from 0098ed60
pub fn combatgroup_destruct_2(e: &mut Engine, this: Ptr) {
    const TARGET_ARRAY_VTABLE: u32 = 0x0108_d6f4;
    e.mem.set_u32(this.addr(), TARGET_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0098f020
pub fn combatgroup_destruct_3(e: &mut Engine, this: Ptr) {
    const MEMBER_ARRAY_VTABLE: u32 = 0x0108_d708;
    e.mem.set_u32(this.addr(), MEMBER_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0098f2d0
pub fn combatgroup_destruct_4(e: &mut Engine, this: Ptr) {
    const SEARCH_LOCATION_ARRAY_VTABLE: u32 = 0x0108_d71c;
    e.mem.set_u32(this.addr(), SEARCH_LOCATION_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0098f4c0
pub fn combatgroup_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const SEARCH_DOOR_ARRAY_VTABLE: u32 = 0x0108_d730;
    e.mem.set_u32(this.addr(), SEARCH_DOOR_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3f40,
        crate::pathing::search::init_nodes(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0098f4f0
pub fn combatgroup_destruct_5(e: &mut Engine, this: Ptr) {
    const SEARCH_DOOR_ARRAY_VTABLE: u32 = 0x0108_d730;
    e.mem.set_u32(this.addr(), SEARCH_DOOR_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0098f510
pub fn combatgroup_construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const CLUSTER_POINTER_ARRAY_VTABLE: u32 = 0x0108_d744;
    e.mem.set_u32(this.addr(), CLUSTER_POINTER_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0098f540
pub fn combatgroup_destruct_6(e: &mut Engine, this: Ptr) {
    const CLUSTER_POINTER_ARRAY_VTABLE: u32 = 0x0108_d744;
    e.mem.set_u32(this.addr(), CLUSTER_POINTER_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0098f560
pub fn combatgroup_destruct_7(e: &mut Engine, this: Ptr) {
    const GROUP_MEMBER_DATA_ARRAY_VTABLE: u32 = 0x0108_d758;
    e.mem.set_u32(this.addr(), GROUP_MEMBER_DATA_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0098fda0
pub fn construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, crate::word_as(this.addr() + OFFSET_10))
    );
    this
}

// Typed from 0098ffb0
pub fn combatgroupstrategy_construct(e: &mut Engine, this: Ptr, strategy_type: u32) -> Ptr {
    const VTABLE_STRATEGY: u32 = 0x0108_d94c;
    const E_TYPE: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE_STRATEGY);
    e.mem.set_u32(this.addr() + E_TYPE, strategy_type);
    this
}

// Typed from 00990ef0
pub fn combatgroupstrategy_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_MEMBER_ARRAY: u32 = 0x0108_d758;
    e.mem.set_u32(this.addr(), VTABLE_MEMBER_ARRAY);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_c440,
        crate::pathing::arrays::init_dc440(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00992a30
pub fn combatmanager_invoke_field_10(e: &mut Engine, this: Ptr, actor: Ptr) {
    const OFFSET_10: u32 = 0x10;
    let map = e.mem.u32(this.addr().wrapping_add(OFFSET_10));
    engine_core::typed_call!(
        super::FAMILY,
        0x0040_5430,
        super::combat_threat_map::remove_at(e, crate::word_as(map), crate::word_as(actor))
    );
}

// Typed from 00993800
pub fn combatmanager_invoke_in_order(e: &mut Engine, this: Ptr, _unused_1: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_1310,
        crate::ai::combat_behavior::destruct(e, crate::word_as(this), crate::word_as(1u32))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_11c0,
        crate::ai::run_00990f20::fn_009911c0(e, crate::word_as(this))
    );
}

// Typed from 00993880
pub fn combatmanager_destruct(e: &mut Engine, this: Ptr) {
    const COMBAT_GROUP_ARRAY_VTABLE: u32 = 0x0108_db4c;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), COMBAT_GROUP_ARRAY_VTABLE);
    let base = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(base))
    );
}

// Typed from 00993b30
pub fn ni_t_map_base_actor_int64_set_value(
    e: &mut Engine,
    _this: Ptr,
    item: Ptr,
    key: u32,
    value_low: u32,
    value_high: u32,
) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(item.addr().wrapping_add(OFFSET_4), key);
    e.mem.set_u32(item.addr().wrapping_add(OFFSET_8), value_low);
    e.mem.set_u32(item.addr().wrapping_add(FIELD_C), value_high);
}

// Typed from 00993bc0
pub fn combatmanager_destruct_2(e: &mut Engine, this: Ptr) {
    const ACTOR_MAP_BASE_VTABLE: u32 = 0x0108_db5c;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), ACTOR_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr().wrapping_add(OFFSET_8));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00993c10
pub fn ni_t_map_actor_int64_delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(item.addr().wrapping_add(OFFSET_8), 0);
    e.mem.set_u32(item.addr().wrapping_add(FIELD_C), 0);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_8310,
        crate::pathing::search::free_item(
            e,
            crate::word_as(this.byte_add(FIELD_C)),
            crate::word_as(item)
        )
    );
}

// Typed from 00993cd0
pub fn combatmanager_query_operator_new(e: &mut Engine, _this: Ptr) -> u32 {
    const ARGUMENT_1: u32 = 0x10;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_1))
    )
    .addr()
}

// Typed from 00993d60
pub fn clear_field_4(e: &mut Engine, this: Ptr, controller: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const RECORD: u32 = 0xffff_ffff;
    const OFFSET_14: u32 = 0x14;
    let p = this.addr();
    e.mem.set_u32(p, 0);
    e.mem.set_u32(p + OFFSET_4, 0);
    e.mem.set_u32(p + OFFSET_8, 0);
    e.mem.set_u32(p + FIELD_C, 0);
    e.mem.set_u32(p + OFFSET_10, RECORD);
    e.mem.set_u32(p + OFFSET_14, controller);
    this
}

// Typed from 00994e60
pub fn initialize(e: &mut Engine, this: Ptr, world_state: u32) -> Ptr {
    const FIELD_DC: u32 = 0xdc;
    const FIELD_E0: u32 = 0xe0;
    const RECORD: u32 = 0xffff_ffff;
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_a490,
        query_copy_from(e, crate::word_as(this), crate::word_as(world_state))
    );
    e.mem.set_u32(this.addr() + FIELD_DC, 0);
    e.mem.set_u32(this.addr() + FIELD_E0, RECORD);
    this
}

// Typed from 00995780
pub fn combatplanner_construct(
    e: &mut Engine,
    this: Ptr,
    step: u32,
    value: u32,
    third: u32,
) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    e.mem.set_u32(me, step);
    e.mem.set_u32(me.wrapping_add(OFFSET_4), third);
    e.mem.set_u32(me.wrapping_add(OFFSET_8), value);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_5760,
        super::fields::combatplanner_set_minus_one(e, crate::word_as(this.byte_add(FIELD_C)))
    );
    this
}

// Typed from 00996540
pub fn bs_simple_array_destruct_5(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_dc80;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00996640
pub fn bs_simple_array_destruct_6(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_dca8;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 009966c0
pub fn combatplanner_construct_2(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_dcbc;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    this
}

// Typed from 009966f0
pub fn bs_simple_array_destruct_7(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_dcbc;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00996ba0
pub fn combatplanner_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_dc80;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00996bd0
pub fn combatplanner_construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_dca8;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00996db0
pub fn combatplanner_construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_dcbc;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0099b8b0
pub fn combatstate_set_location(e: &mut Engine, this: Ptr, point: u32, space: u32) {
    const P_REF: u32 = 0x10;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_9010,
        super::combat_groups::bgs_world_location_set_location(
            e,
            crate::word_as(this),
            crate::word_as(point),
            crate::word_as(space)
        )
    );
    e.mem.set_u32(this.addr() + P_REF, 0);
}

// Typed from 009a0680
pub fn combatstate_update_operator_delete(e: &mut Engine, this: Ptr) {
    const P_COMBAT_LOCATION: u32 = 0x18c;
    let location = e.mem.u32(this.addr() + P_COMBAT_LOCATION);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(location))
    );
    e.mem.set_u32(this.addr() + P_COMBAT_LOCATION, 0);
}

// Typed from 009a08d0
pub fn combat_location_target_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const B_NEAR_TARGET: u32 = 1;
    const P_REF: u32 = 4;
    const OFFSET_8: u32 = 8;
    const F_MIN_DISTANCE: u32 = 0x18;
    const F_MAX_DISTANCE: u32 = 0x1c;
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u8(this.addr() + B_NEAR_TARGET, 0);
    e.mem.set_u32(this.addr() + P_REF, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(
            e,
            crate::word_as(this.addr() + OFFSET_8)
        )
    );
    e.mem.set_f32(this.addr() + F_MIN_DISTANCE, 0.0);
    e.mem.set_f32(this.addr() + F_MAX_DISTANCE, 0.0);
    this
}

// Typed from 009a0a40
pub fn combatstate_update_operator_delete_2(e: &mut Engine, this: Ptr) {
    const P_LOCATION_TARGET: u32 = 0xc4;
    let target = e.mem.u32(this.addr() + P_LOCATION_TARGET);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(target))
    );
    e.mem.set_u32(this.addr() + P_LOCATION_TARGET, 0);
}

// Typed from 009a2d20
pub fn combatstate_invoke_save_data(e: &mut Engine, this: Ptr, buffer: u32) {
    const ARGUMENT_3: u32 = 4;
    const OFFSET_4: u32 = 4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(me + OFFSET_4),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a2d50
pub fn combatstate_invoke_load_data(e: &mut Engine, this: Ptr, buffer: u32) {
    const ARGUMENT_3: u32 = 4;
    const OFFSET_4: u32 = 4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(me + OFFSET_4),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a2d80
pub fn combatstate_invoke_world_location_save(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_10: u32 = 0x10;
    let me = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(me),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(me + OFFSET_10),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a2db0
pub fn combatstate_invoke_world_location_load(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_10: u32 = 0x10;
    let me = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(me),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(me + OFFSET_10),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a3130
pub fn combatstate_invoke_save_data_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_1: u32 = 1;
    const OFFSET_18: u32 = 0x18;
    const ARGUMENT_3: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const P_REF: u32 = 4;
    const OFFSET_8: u32 = 8;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + OFFSET_1),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + OFFSET_18),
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
            crate::word_as(me + FIELD_1C),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    let reference = e.mem.u32(this.addr() + P_REF);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(reference), 0u32)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(me + OFFSET_8),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a31b0
pub fn combatstate_invoke_load_data_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_1: u32 = 1;
    const OFFSET_18: u32 = 0x18;
    const ARGUMENT_3: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + OFFSET_1),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + OFFSET_18),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_1C),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(me + OFFSET_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(me + OFFSET_8),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a33e0
pub fn bs_simple_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_e068;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 009a3410
pub fn bs_simple_array_destruct_8(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_e068;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 009a3460
pub fn bs_simple_array_destruct_9(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_e07c;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 009a35f0
pub fn bs_simple_array_destruct_10(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_e090;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 009a3750
pub fn bs_simple_array_construct_2(e: &mut Engine, this: Ptr, reserve: u32, size: u32) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_b4c8;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(
            e,
            crate::word_as(this),
            crate::word_as(reserve),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 009a37e0
pub fn bs_simple_array_construct_3(e: &mut Engine, this: Ptr, reserve: u32, size: u32) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_e0a4;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_3d00,
        super::methods::update_construct_items(
            e,
            crate::word_as(this),
            crate::word_as(reserve),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 009a3810
pub fn bs_simple_array_destruct_11(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_e0a4;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 009a3d90
pub fn query_clear_float(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, crate::word_as(this.addr() + OFFSET_4))
    );
    this
}

// Typed from 009a3e90
pub fn combat_target_map_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0x25;
    const COMBAT_TARGET_MAP_VTABLE: u32 = 0x0108_e1e8;
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_4290,
        super::operations::ni_t_map_base_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    e.mem.set_u32(this.addr(), COMBAT_TARGET_MAP_VTABLE);
    this
}

// Typed from 009a42f0
pub fn bs_simple_array_construct_4(e: &mut Engine, this: Ptr, reserve: u32, size: u32) -> Ptr {
    const ACTOR_ARRAY_VTABLE: u32 = 0x0108_4fec;
    e.mem.set_u32(this.addr(), ACTOR_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(
            e,
            crate::word_as(this),
            crate::word_as(reserve),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 009a4420
pub fn ni_t_map_base_destruct(e: &mut Engine, this: Ptr) {
    const NI_TMAP_VTABLE: u32 = 0x0108_e258;
    e.mem.set_u32(this.addr(), NI_TMAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_4480,
        destruct_5(e, crate::word_as(this))
    );
}

// Typed from 009a4480
pub fn destruct_5(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_e278;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let block = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(block))
    );
}

// Typed from 009aa490
pub fn query_copy_from(e: &mut Engine, this: Ptr, other: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_ad80,
        combatworldstate_invoke_memcpy(e, crate::word_as(this), crate::word_as(other))
    );
    this
}

// Typed from 009aa4b0
pub fn invoke_fill_bytes(e: &mut Engine, this: Ptr) {
    const ARGUMENT_3: u32 = 0x50;
    const OFFSET_50: u32 = 0x50;
    const ARGUMENT_3_2: u32 = 0xc;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr() + OFFSET_50),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3_2)
        )
    );
}

// Typed from 009aad80
pub fn combatworldstate_invoke_memcpy(e: &mut Engine, this: Ptr, source: Ptr) {
    const ARGUMENT_3: u32 = 0x50;
    const OFFSET_50: u32 = 0x50;
    const ARGUMENT_3_2: u32 = 0xc;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this),
            crate::word_as(source),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + OFFSET_50),
            crate::word_as(source.addr().wrapping_add(OFFSET_50)),
            crate::word_as(ARGUMENT_3_2)
        )
    );
}

// Typed from 009ac940
pub fn explosion_invoke_field_8(e: &mut Engine, this: Ptr) {
    const OFFSET_8: u32 = 8;
    let list = this.addr() + OFFSET_8;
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
}

// Typed from 009ae240
pub fn explosion_get_ptr(_e: &mut Engine, _this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0126_8420;
    Ptr::<()>::new(RECORD)
}

// Typed from 009afed0
pub fn explosion_query_in_order(e: &mut Engine, this: Ptr) -> Ptr {
    let object = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_d2f0,
        crate::env::trap::embedded_shape(e, crate::word_as(object))
    )
}

// Typed from 009b2e30
pub fn explosion_query_field_c(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_4: u32 = 0x80;
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_e230,
        crate::env::trap::borrow_hit_storage(e, this, this.addr() + FIELD_C, count, ARGUMENT_4)
    );
    this
}

// Typed from 009b7940
pub fn hitdata_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_f9e8;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 009b7970
pub fn bs_simple_array_destruct_12(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_f9e8;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 009ca680
pub fn combat_procedure_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PROCEDURE_VTABLE: u32 = 0x0109_0874;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    e.mem.set_u32(me, PROCEDURE_VTABLE);
    e.mem.set_u32(me.wrapping_add(OFFSET_4), 0);
    e.mem.set_u32(me.wrapping_add(OFFSET_8), 0);
    e.mem.set_u32(me.wrapping_add(FIELD_C), 0);
    this
}

// Typed from 009ca740
pub fn combatprocedureactivateobject_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_082c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009caac0
pub fn combatprocedureactivateobject_initialize_field_c(e: &mut Engine, this: Ptr, text: u32) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD_C), text);
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_8), 1);
}

// Typed from 009cacb0
pub fn combat_procedure_activate_object_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let reference = e.mem.u32(me.wrapping_add(OFFSET_10));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(reference), 0u32)
    );
    let form = e.mem.u32(me.wrapping_add(OFFSET_14));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me.wrapping_add(OFFSET_18)),
            1u32,
            0u32
        )
    );
}

// Typed from 009cad00
pub fn combat_procedure_activate_object_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_3: u32 = 0x0118_3028;
    const ARGUMENT_4: u32 = 0x0118_3108;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ef0,
        crate::dispatch::forward::combat_procedure_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(me.wrapping_add(OFFSET_10))
        )
    );
    let loaded = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let object = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(loaded))
    );
    let form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4),
            0u32
        )
    );
    e.mem.set_u32(me.wrapping_add(OFFSET_14), form);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me.wrapping_add(OFFSET_18)),
            1u32
        )
    );
}

// Typed from 009cafa0
pub fn combatprocedureattackgrenade_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_09bc;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009cbfd0
pub fn save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const P_WEAPON: u32 = 0x1c;
    let t = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(t),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + OFFSET_10),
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
            crate::word_as(t + OFFSET_14),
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
            crate::word_as(t + OFFSET_18),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    let weapon = Ptr::<()>::new(e.mem.u32(this.addr() + P_WEAPON));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(weapon), 0u32)
    );
}

// Typed from 009cc040
pub fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
    const FIELD_1C: u32 = 0x1c;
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
            crate::word_as(t + OFFSET_10),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + OFFSET_14),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + OFFSET_18),
            crate::word_as(ARGUMENT_3)
        )
    );
    let form_id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    let weapon = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_WEAP),
            0u32
        )
    );
    e.mem.set_u32(t + FIELD_1C, weapon);
}

// Typed from 009cc4d0
pub fn shutdown(e: &mut Engine, this: Ptr) {
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6ea0,
        super::operations::combat_procedure_clear_look_at_target(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(attacker))
    );
    engine_core::typed_call!(super::FAMILY, 0x0089_4cc0, super::actor_steps::set_block(e, crate::word_as(attacker), 0u8); words attacker, 0u32);
}

// Typed from 009cf6d0
pub fn combatprocedureattackmelee_initialize_e_combat_state(e: &mut Engine, this: Ptr, state: u32) {
    const E_COMBAT_STATE: u32 = 0x14;
    const E_LAST_COMBAT_STATE: u32 = 0x18;
    let current = e.mem.u32(this.addr() + E_COMBAT_STATE);
    e.mem.set_u32(this.addr() + E_LAST_COMBAT_STATE, current);
    e.mem.set_u32(this.addr() + E_COMBAT_STATE, state);
}

// Typed from 009d1b70
pub fn combatprocedureattackranged_get_field_a4(e: &mut Engine, this: u32, out: u32) -> u32 {
    const FIELD_A4: u32 = 0xa4;
    let word = e.mem.u32(this + FIELD_A4);
    e.mem.set_u32(out, word);
    out
}

// Typed from 009d3b30
pub fn combatprocedureengagetarget_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_1514;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009d3b50
pub fn shutdown_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e40,
        super::operations::combat_procedure_clear_move_mode(e, crate::word_as(this))
    );
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(attacker))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6ea0,
        super::operations::combat_procedure_clear_look_at_target(e, crate::word_as(this))
    );
}

// Typed from 009d5ad0
pub fn construct_6(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    const EVADE_VTABLE: u32 = 0x0109_1984;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    let p = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        combat_procedure_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(p, EVADE_VTABLE);
    e.mem.set_u32(p + OFFSET_10, 0);
    e.mem.set_u32(p + OFFSET_14, value);
    this
}

// Typed from 009d5b40
pub fn destruct_6(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_1984;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009d5b60
pub fn shutdown_3(e: &mut Engine, this: Ptr) {
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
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
}

// Typed from 009d5fb0
pub fn save_game_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    let t = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(t),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + OFFSET_10),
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
            crate::word_as(t + OFFSET_14),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
}

// Typed from 009d5ff0
pub fn load_game_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_14: u32 = 0x14;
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
            crate::word_as(t + OFFSET_10),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + OFFSET_14),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 009d6120
pub fn combatprocedurehidefromtarget_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_1a64;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009d6730
pub fn combatprocedurehidefromtarget_get_field_a0(e: &mut Engine, this: u32, out: u32) -> u32 {
    const FIELD_A0: u32 = 0xa0;
    let word = e.mem.u32(this + FIELD_A0);
    e.mem.set_u32(out, word);
    out
}

// Typed from 009d6ba0
pub fn combatproceduremove_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_1bb4;
    const SP_QUEUED_PATHING_REQUEST: u32 = 0x58;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(
            e,
            crate::word_as(this.addr() + SP_QUEUED_PATHING_REQUEST)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this.addr()))
    );
}

// Typed from 009d6c80
pub fn combat_state_unreserve_cover_location(e: &mut Engine, this: Ptr) {
    const P_SECONDARY_COVER_LOCATION: u32 = 0xe8;
    let cover = e.mem.u32(this.addr() + P_SECONDARY_COVER_LOCATION);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_05b0,
        super::components::combat_cover_map_unreserve_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(cover)
        )
    );
}

// Typed from 009d7c20
pub fn combat_state_reserve_cover_location(e: &mut Engine, this: Ptr) {
    const P_SECONDARY_COVER_LOCATION: u32 = 0xe8;
    let cover = e.mem.u32(this.addr() + P_SECONDARY_COVER_LOCATION);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0510,
        super::components::combat_cover_map_reserve_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(cover)
        )
    );
}

// Typed from 009d7c40
pub fn combat_state_query_state_check_location(e: &mut Engine, this: u32) -> u32 {
    const FIELD_E8: u32 = 0xe8;
    let cover = e.mem.u32(this + FIELD_E8);
    engine_core::typed_call!(super::FAMILY, 0x009a_0560, super::components::combatcovermap_test_reserve_test(e, crate::word_as(this), crate::word_as(cover)); registers this, cover).u32()
}

// Typed from 009d8b60
pub fn combat_procedure_search_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SEARCH_VTABLE: u32 = 0x0109_1db4;
    const SEARCH_STATE: u32 = 0x10;
    const SEARCH_CHECK_DESTINATION_TIMER: u32 = 0x14;
    const SEARCH_LOOKING_TIMER: u32 = 0x1c;
    const SEARCH_CHECK_DOOR_TIMER: u32 = 0x24;
    const SEARCH_INVESTIGATE_LOCATION: u32 = 0x2c;
    const SEARCH_DOOR: u32 = 0x3c;
    let me = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        combat_procedure_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(me, SEARCH_VTABLE);
    e.mem.set_u32(me + SEARCH_STATE, 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        construct_2(e, crate::word_as(me + SEARCH_CHECK_DESTINATION_TIMER))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        construct_2(e, crate::word_as(me + SEARCH_LOOKING_TIMER))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        construct_2(e, crate::word_as(me + SEARCH_CHECK_DOOR_TIMER))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(
            e,
            crate::word_as(me + SEARCH_INVESTIGATE_LOCATION)
        )
    );
    e.mem.set_u32(me + SEARCH_DOOR, 0);
    this
}

// Typed from 009d8c40
pub fn combatproceduresearch_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_1db4;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009da550
pub fn combatproceduresearch_initialize_field_e8(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_E8: u32 = 0xe8;
    let word = e.mem.u32(this.addr() + FIELD_E8);
    e.mem.set_u32(out.addr(), word);
    out
}

// Typed from 009da5c0
pub fn combat_procedure_search_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const SEARCH_STATE: u32 = 0x10;
    const ARGUMENT_3: u32 = 4;
    const SEARCH_INVESTIGATE_LOCATION: u32 = 0x2c;
    const SEARCH_LOOKING_TIMER: u32 = 0x1c;
    const SEARCH_CHECK_DESTINATION_TIMER: u32 = 0x14;
    const SEARCH_CHECK_DOOR_TIMER: u32 = 0x24;
    const SEARCH_DOOR: u32 = 0x3c;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + SEARCH_STATE),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(me + SEARCH_INVESTIGATE_LOCATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me + SEARCH_LOOKING_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me + SEARCH_CHECK_DESTINATION_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(me + SEARCH_CHECK_DOOR_TIMER),
            crate::word_as(buffer)
        )
    );
    let door = e.mem.u32(me + SEARCH_DOOR);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(door), 0u32)
    );
}

// Typed from 009da640
pub fn combat_procedure_search_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const SEARCH_STATE: u32 = 0x10;
    const ARGUMENT_3: u32 = 4;
    const SEARCH_INVESTIGATE_LOCATION: u32 = 0x2c;
    const SEARCH_LOOKING_TIMER: u32 = 0x1c;
    const SEARCH_CHECK_DESTINATION_TIMER: u32 = 0x14;
    const SEARCH_CHECK_DOOR_TIMER: u32 = 0x24;
    const SEARCH_DOOR: u32 = 0x3c;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ef0,
        crate::dispatch::forward::combat_procedure_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + SEARCH_STATE),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(me + SEARCH_INVESTIGATE_LOCATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(me + SEARCH_LOOKING_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(me + SEARCH_CHECK_DESTINATION_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(me + SEARCH_CHECK_DOOR_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(me + SEARCH_DOOR)
        )
    );
}

// Typed from 009da720
pub fn combat_procedure_switch_weapon_construct(e: &mut Engine, this: Ptr, weapon: u32) -> Ptr {
    const VTABLE: u32 = 0x0109_20cc;
    const SWITCH_WEAPON: u32 = 0x10;
    const SWITCH_EQUIP_QUEUED: u32 = 0x14;
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        combat_procedure_construct(e, crate::word_as(this))
    );
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u32(me + SWITCH_WEAPON, weapon);
    e.mem.set_u8(me + SWITCH_EQUIP_QUEUED, 0);
    this
}

// Typed from 009da7a0
pub fn combatprocedureswitchweapon_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_20cc;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009da970
pub fn combat_procedure_use_combat_item_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const USE_ITEM: u32 = 0x10;
    const USE_ANIMATING: u32 = 0x14;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let item = e.mem.u32(me + USE_ITEM);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(item), 0u32)
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + USE_ANIMATING),
            1u32,
            0u32
        )
    );
}

// Typed from 009da9b0
pub fn combat_procedure_switch_weapon_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_OBJECT_WEAP_TYPE: u32 = 0x0118_3998;
    const SWITCH_WEAPON: u32 = 0x10;
    const SWITCH_EQUIP_QUEUED: u32 = 0x14;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ef0,
        crate::dispatch::forward::combat_procedure_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let weapon = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(TES_OBJECT_WEAP_TYPE),
            0u32
        )
    );
    e.mem.set_u32(me + SWITCH_WEAPON, weapon);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + SWITCH_EQUIP_QUEUED),
            1u32
        )
    );
}

// Typed from 009daa10
pub fn combat_procedure_use_combat_item_construct(e: &mut Engine, this: Ptr, item: u32) -> Ptr {
    const VTABLE: u32 = 0x0109_214c;
    const USE_ITEM: u32 = 0x10;
    const USE_ANIMATING: u32 = 0x14;
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        combat_procedure_construct(e, crate::word_as(this))
    );
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u32(me + USE_ITEM, item);
    e.mem.set_u8(me + USE_ANIMATING, 0);
    this
}

// Typed from 009daa90
pub fn combatprocedureusecombatitem_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_214c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a6c0,
        super::fields::combat_procedure_write_procedure_vtable(e, crate::word_as(this))
    );
}

// Typed from 009dac80
pub fn combat_procedure_use_combat_item_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_BOUND_OBJECT_TYPE: u32 = 0x0118_3108;
    const USE_ITEM: u32 = 0x10;
    const USE_ANIMATING: u32 = 0x14;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ef0,
        crate::dispatch::forward::combat_procedure_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let item = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(TES_BOUND_OBJECT_TYPE),
            0u32
        )
    );
    e.mem.set_u32(me + USE_ITEM, item);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + USE_ANIMATING),
            1u32
        )
    );
}

// Typed from 009dace0
pub fn combat_procedure_use_combat_item_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
}

// Typed from 009dfd70
pub fn actor_path_handler_construct(e: &mut Engine, this: Ptr, actor: u32, mover: u32) -> Ptr {
    const VTABLE_ACTOR_PATH_HANDLER: u32 = 0x0109_231c;
    const P_ACTOR: u32 = 4;
    const P_ACTOR_MOVER: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), VTABLE_ACTOR_PATH_HANDLER);
    e.mem.set_u32(this.addr() + P_ACTOR, actor);
    e.mem.set_u32(this.addr() + P_ACTOR_MOVER, mover);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_C),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + OFFSET_10),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 009dfe40
pub fn actor_path_handler_construct_2(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    mover: u32,
    path: u32,
    request: u32,
) -> Ptr {
    const ACTOR_PATH_HANDLER_VTABLE: u32 = 0x0109_231c;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u32(base, ACTOR_PATH_HANDLER_VTABLE);
    e.mem.set_u32(base + OFFSET_4, actor);
    e.mem.set_u32(base + OFFSET_8, mover);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_9a40,
        crate::scene::helpers::pointer_copy(
            e,
            crate::word_as(base + FIELD_C),
            crate::word_as(path)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + OFFSET_10),
            crate::word_as(request)
        )
    );
    this
}

// Typed from 009dfed0
pub fn actor_path_handler_destruct(e: &mut Engine, this: Ptr) {
    const ACTOR_PATH_HANDLER_VTABLE: u32 = 0x0109_231c;
    const OFFSET_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u32(base, ACTOR_PATH_HANDLER_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + OFFSET_10))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_C))
    );
}

// Typed from 009e2690
pub fn detailedactorpathhandler_construct(e: &mut Engine, filter: Ptr, door_id: u32) -> Ptr {
    const DOOR_IN_PATH_FILTER_VTABLE: u32 = 0x0109_2484;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const OFFSET_9: u32 = 9;
    const FIELD_A: u32 = 0xa;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_d650,
        crate::pathing::builder_detail::los_filter_new(e, crate::word_as(filter))
    );
    let f = filter.addr();
    e.mem.set_u32(f, DOOR_IN_PATH_FILTER_VTABLE);
    e.mem.set_u32(f + OFFSET_4, door_id);
    e.mem.set_u8(f + OFFSET_8, 0);
    e.mem.set_u8(f + OFFSET_9, 0);
    e.mem.set_u8(f + FIELD_A, 1);
    filter
}

// Typed from 009e9980
pub fn detailedactorpathhandler_destruct(e: &mut Engine, array: Ptr) {
    const AVOID_ARRAY_VTABLE: u32 = 0x0109_2640;
    e.mem.set_u32(array.addr(), AVOID_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(array), 1u8); words array, 1u32);
}

// Typed from 009e9bb0
pub fn construct_7(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const VTABLE: u32 = 0x0109_2928;
    engine_core::typed_call!(super::FAMILY, 0x009e_9c90, super::methods::ni_t_array_actor_constructor(e, crate::word_as(this), crate::word_as(first), crate::word_as(second)); words this, first, second);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 009e9c30
pub fn ni_t_array_actor_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE_TARRAY_ACTOR: u32 = 0x0109_2930;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE_TARRAY_ACTOR);
    let data = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(data))
    );
}

// Typed from 009e9e30
pub fn player_mover_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_297c;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_aef0,
        super::actor_mover::destroy(e, crate::word_as(this))
    );
}

// Typed from 009ea770
pub fn virtual_actor_path_handler_construct(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    mover: u32,
    path: u32,
    request: u32,
) -> Ptr {
    const VIRTUAL_ACTOR_PATH_HANDLER_VTABLE: u32 = 0x0109_29fc;
    const F_DISTANCE_TRAVELED: u32 = 0x18;
    const F_PATH_LENGTH: u32 = 0x1c;
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_fe40,
        actor_path_handler_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(mover),
            crate::word_as(path),
            crate::word_as(request)
        )
    );
    e.mem
        .set_u32(this.addr(), VIRTUAL_ACTOR_PATH_HANDLER_VTABLE);
    e.mem.set_f32(this.addr() + F_DISTANCE_TRAVELED, 0.0);
    e.mem.set_f32(this.addr() + F_PATH_LENGTH, 0.0);
    this
}

// Typed from 009eb040
pub fn virtual_actor_path_handler_clear_movement(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const I_CURRENT_NODE_INDEX: u32 = 0x14;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_C),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + OFFSET_10),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this.addr() + I_CURRENT_NODE_INDEX, 0);
}

// Typed from 009ec5d0
pub fn tes_package_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ALARM_PACKAGE_VTABLE: u32 = 0x0109_2bdc;
    const CRIMES: u32 = 0x80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), ALARM_PACKAGE_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + CRIMES))
    );
    this
}

// Typed from 009ec700
pub fn tes_package_destruct(e: &mut Engine, this: Ptr) {
    const ALARM_PACKAGE_VTABLE: u32 = 0x0109_2bdc;
    const CRIMES: u32 = 0x80;
    e.mem.set_u32(this.addr(), ALARM_PACKAGE_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr() + CRIMES))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + CRIMES))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 009ed330
pub fn destruct_7(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_2d84;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 009edb60
pub fn tes_package_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_80: u32 = 0x80;
    const ARGUMENT_3: u32 = 0xc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_97c0,
        crate::forms::package_save::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_80),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
}

// Typed from 009edb90
pub fn tes_package_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_80: u32 = 0x80;
    const ARGUMENT_3: u32 = 0xc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_98c0,
        crate::forms::package_save::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_80),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 009ee060
pub fn dialoguepackage_invoke_rt_cast(e: &mut Engine, this: Ptr, reference: u32) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_DIALOGUE_PACKAGE: u32 = 0x0119_9c3c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_3290,
        crate::forms::package::copy(e, crate::word_as(this), crate::word_as(reference))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(reference),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_DIALOGUE_PACKAGE),
            0u32
        )
    );
}

// Typed from 009f0900
pub fn construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const ESCORT_DATA_VTABLE: u32 = 0x0109_3188;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let p = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d920,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(p, ESCORT_DATA_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(p + OFFSET_10))
    );
    e.mem.set_u32(p + OFFSET_4, 0);
    e.mem.set_u32(p + OFFSET_8, 0);
    e.mem.set_u32(p + FIELD_C, 0);
    this
}

// Typed from 009f27a0
pub fn guard_actor_package_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const GUARD_ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0109_33c8;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_4: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d920,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(base, GUARD_ACTOR_PACKAGE_DATA_VTABLE);
    e.mem.set_u32(base + OFFSET_8, 0);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_f32(base + OFFSET_10, 0.0);
    e.mem.set_u32(base + OFFSET_4, 0);
    this
}

// Typed from 009f2830
pub fn guardpackage_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0109_33c8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d970,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 009f2850
pub fn guard_actor_package_data_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const P_GUARD_WARNED_ACTOR: u32 = 8;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_4),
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
            crate::word_as(this.addr() + OFFSET_10),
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
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    let warned = Ptr::<()>::new(e.mem.u32(this.addr() + P_GUARD_WARNED_ACTOR));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(warned), 0u32)
    );
}

// Typed from 009f28b0
pub fn guard_actor_package_data_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_10),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + OFFSET_8)
        )
    );
}

// Typed from 009f2970
pub fn tes_object_refr_update_set_targeted(e: &mut Engine, this: Ptr, reference: u32) {
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr() + OFFSET_8, reference);
    let stored = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(stored), 1u8); words stored, 1u32);
}

// Typed from 009f29a0
pub fn patrol_actor_package_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PATROL_ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0109_3418;
    const FIELD_1C: u32 = 0x1c;
    const OFFSET_4: u32 = 4;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d920,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(base, PATROL_ACTOR_PACKAGE_DATA_VTABLE);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_04c0,
        crate::scripts::operations::tesscriptfunctions_construct_6(
            e,
            crate::word_as(base + FIELD_1C)
        )
    );
    e.mem.set_u32(base + OFFSET_4, 0);
    e.mem.set_u32(base + OFFSET_10, 0);
    e.mem.set_u32(base + OFFSET_14, 0);
    e.mem.set_u32(base + OFFSET_18, 0);
    this
}

// Typed from 009f61e0
pub fn bs_simple_array_destruct_13(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0109_3614;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 009f6500
pub fn construct_9(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const RECORD: u32 = 0xffff_ffff;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + OFFSET_4, RECORD);
    e.mem.set_u32(base + OFFSET_8, 0);
    e.mem.set_u32(base + FIELD_C, 0);
    this
}

// Typed from 009f67b0
pub fn search_package_destruct(e: &mut Engine, this: Ptr) {
    const SEARCH_PACKAGE_VTABLE: u32 = 0x0109_3674;
    const COVER_LOCATIONS: u32 = 0x194;
    const COVER_REQUEST: u32 = 0xa8;
    let base = this.addr();
    e.mem.set_u32(base, SEARCH_PACKAGE_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_ae90,
        crate::pathing::pathfind_cover_arrays::cover_location_array_dtor(
            e,
            crate::word_as(base + COVER_LOCATIONS)
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_ad70,
        crate::pathing::pathfind_solvers_a::request_base_destruct(
            e,
            crate::word_as(base + COVER_REQUEST)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 009f8730
pub fn tes_package_invoke_package_save(e: &mut Engine, this: Ptr) {
    const TIMER: u32 = 0x84;
    const ARGUMENT_3: u32 = 4;
    const CONVERSATION_TIMER: u32 = 0x88;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9120,
        crate::forms::package_save::save_old(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base + TIMER),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base + CONVERSATION_TIMER),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 009f8770
pub fn spectatorpackage_load_game(e: &mut Engine, this: Ptr) {
    const TIMER: u32 = 0x84;
    const ARGUMENT_3: u32 = 4;
    const CONVERSATION_TIMER: u32 = 0x88;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9340,
        crate::forms::package_save::load_old(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base + TIMER),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base + CONVERSATION_TIMER),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 009f8b10
pub fn bs_simple_array_destruct_14(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0109_3980;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(super::FAMILY, 0x009f_8d00, super::operations::spectatorpackage_update_array_free_buffer(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00dcb0c0
pub fn combatworldstate_initialize_field_4(e: &mut Engine, this: u32, out: Ptr, value: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(out.addr(), this);
    e.mem.set_u32(out.addr().wrapping_add(OFFSET_4), value);
    out
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0044_b730, lock_free_map_decrement_count(Ptr)),
        entry!(0x0044_bb90, lipsyncbackgroundmanager_test_in_order(Ptr, u32, u32) -> bool),
        entry!(0x0044_bbc0, lock_free_map_increment_count(Ptr)),
        entry!(0x004a_9950, ni_tmap_base_set_value(Ptr, Ptr, u32, u8)),
        entry!(
            0x0050_2c90,
            middle_low_process_set_package_evaluate_hour(Ptr, i32)
        ),
        entry!(
            0x005a_8060,
            low_process_set_number_of_items_activated(Ptr, i32)
        ),
        entry!(
            0x006c_f4a0,
            bs_scrap_array_combat_plan_node_deallocate(Ptr, u32)
        ),
        entry!(0x006f_25b0, bs_simple_array_destruct(Ptr)),
        entry!(0x006f_26d0, bs_simple_array_destruct_2(Ptr)),
        entry!(0x006f_27f0, bs_simple_array_destruct_3(Ptr)),
        entry!(0x0084_4560, construct(Ptr, u32) -> Ptr),
        entry!(0x008c_1cb0, destruct(Ptr) -> u32),
        entry!(
            0x008c_70c0,
            ailineartaskthread_invoke_store_word(Ptr, u32, u32)
        ),
        entry!(0x008c_8190, aitaskmanager_initialize(Ptr) -> Ptr),
        entry!(0x008c_82e0, bs_xenon_tasklet_data_construct(Ptr, u32) -> Ptr),
        entry!(0x008c_83a0, bs_xenon_tasklet_data_destruct(Ptr)),
        entry!(
            0x008c_8450,
            detection_task_data_handle_count_message(Ptr, u32)
        ),
        entry!(
            0x008c_88b0,
            animation_task_data_handle_count_message(Ptr, u32)
        ),
        entry!(
            0x008c_88e0,
            animation_task_data_handle_end_message(Ptr, u32)
        ),
        entry!(
            0x008c_8a20,
            actor_update_task_data_handle_count_message(Ptr, u32)
        ),
        entry!(
            0x008c_8ff0,
            package_update_task_data_handle_end_message(Ptr, u32)
        ),
        entry!(
            0x008c_90a0,
            actors_script_task_data_handle_count_message(Ptr, u32)
        ),
        entry!(
            0x008c_90e0,
            actors_script_task_data_handle_end_message(Ptr, u32)
        ),
        entry!(
            0x008c_91f0,
            movement_task_data_handle_count_message(Ptr, u32)
        ),
        entry!(0x008c_9300, movement_task_data_handle_end_message(Ptr, u32)),
        entry!(0x008c_9a20, task_queue_item_new(Ptr, u32) -> Ptr),
        entry!(0x008c_9a50, task_queue_item_existing(Ptr, u32) -> Ptr),
        entry!(0x008c_9bd0, ai_task_thread_constructor(Ptr, u32) -> Ptr),
        entry!(0x008c_9ef0, thread_context_destructor(Ptr)),
        entry!(0x008c_a350, ai_task_message_pool_destructor(Ptr)),
        entry!(0x008c_a440, common_message_queue_constructor(Ptr, Ptr) -> Ptr),
        entry!(0x008c_a500, message_queue_destructor(Ptr)),
        entry!(0x008c_a740, message_queue_constructor(Ptr) -> Ptr),
        entry!(0x008c_a800, message_pool_base_constructor(Ptr) -> Ptr),
        entry!(0x008d_1650, bsplayerdistancecheckcontroller_destruct(Ptr)),
        entry!(0x008d_1720, bs_player_distance_check_controller_target_is_required_type(Ptr) -> bool),
        entry!(
            0x008d_17d0,
            bsplayerdistancecheckcontroller_invoke_get_callback(Ptr, Ptr, u32)
        ),
        entry!(0x008d_43a0, creature_constructor(Ptr) -> Ptr),
        entry!(0x008d_48a0, creature_invoke_in_order(Ptr, u32, u32)),
        entry!(0x008d_4900, creature_invoke_in_order_2(Ptr, u32, u32, u32)),
        entry!(0x008d_4960, creature_invoke_in_order_3(Ptr, u32, u32, u32)),
        entry!(0x008d_49c0, creature_invoke_in_order_4(Ptr, u32, u32, u32)),
        entry!(0x008d_4a20, creature_invoke_in_order_5(Ptr, u32, u32)),
        entry!(0x008d_55b0, clear(u32)),
        entry!(0x008d_56c0, invoke_buffer_write(u32, u32)),
        entry!(0x008d_56f0, invoke_buffer_read(u32, u32)),
        entry!(0x008d_5720, clear_2(u32, u32)),
        entry!(0x008d_7270, detection_event_save_game(Ptr, Ptr)),
        entry!(0x008d_72e0, highprocess_invoke_load_bytes(Ptr, Ptr)),
        entry!(0x008d_73b0, highprocess_invoke_base_save(Ptr, Ptr)),
        entry!(0x008d_81a0, middle_high_process_get_should_check_magic_node(Ptr) -> u8),
        entry!(
            0x008d_8a80,
            middle_high_process_set_weapon_condition_stage(Ptr, i32)
        ),
        entry!(
            0x008d_8c40,
            middle_high_process_set_anim_action_success(Ptr, i16)
        ),
        entry!(
            0x008d_8cd0,
            high_process_set_number_guards_arresting(Ptr, i32)
        ),
        entry!(
            0x008d_8d30,
            high_process_save_weapon_last_pos(Ptr, f32, f32, f32)
        ),
        entry!(0x008d_8d80, high_process_reset_search_chatter_timer(Ptr)),
        entry!(0x008d_9470, high_process_reset_search_timer(Ptr)),
        entry!(0x008d_a270, high_process_set_anim_action(Ptr, i16, Ptr)),
        entry!(0x008d_d860, query_plus_44(Ptr) -> u32),
        entry!(0x008d_f900, ni_ref_object_construct(Ptr) -> Ptr),
        entry!(0x008d_f9b0, ni_ref_object_destruct(Ptr)),
        entry!(0x008f_3fe0, highprocess_test(Ptr, u32, u32) -> bool),
        entry!(0x008f_4000, highprocess_test_2(Ptr, u32, u32) -> bool),
        entry!(0x008f_db90, avoid_area_construct(Ptr) -> Ptr),
        entry!(0x0090_2680, highprocess_clear_field_10(Ptr)),
        entry!(0x0090_2c60, highprocess_set_field_c(Ptr)),
        entry!(0x0090_5650, highprocess_destruct(Ptr) -> Ptr),
        entry!(0x0090_58e0, idle_form_array_construct(Ptr, u32) -> Ptr),
        entry!(0x0090_5910, highprocess_destruct_3(Ptr)),
        entry!(0x0090_5990, highprocess_construct_2(Ptr) -> Ptr),
        entry!(0x0090_5ba0, lip_task_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0090_5e30, lipsyncbackgroundmanager_construct(Ptr) -> Ptr),
        entry!(0x0090_6690, lipsyncbackgroundmanager_construct_2(Ptr) -> Ptr),
        entry!(0x0090_6f60, construct_2(Ptr) -> Ptr),
        entry!(0x0091_39b0, middlehighprocess_construct(Ptr) -> Ptr),
        entry!(0x0091_4ae0, middlehighprocess_deferred_hide_limb(Ptr)),
        entry!(0x0092_c950, construct_3(Ptr) -> Ptr),
        entry!(0x0093_6fd0, copy_construct(u32, u32) -> u32),
        entry!(0x0093_7000, construct_4(Ptr) -> Ptr),
        entry!(0x0093_7030, destruct_2(Ptr)),
        entry!(0x0093_9880, playercharacter_construct(Ptr) -> Ptr),
        entry!(0x0093_a5d0, playercharacter_get_b_ai_controlled_to_pos(Ptr) -> u8),
        entry!(0x0093_a640, playercharacter_get_b_ai_controlled_from_pos(Ptr) -> u8),
        entry!(0x0093_e510, playercharacter_invoke_field_1c(Ptr)),
        entry!(0x0094_4340, playercharacter_get_b_block_activate(Ptr) -> u8),
        entry!(0x0094_4360, playercharacter_get_b_can_wait(Ptr) -> u8),
        entry!(0x0095_0610, playercharacter_update_f_fov(Ptr, f32) -> f32),
        entry!(0x0095_3f80, player_character_set_is_a_murderer(Ptr)),
        entry!(0x0095_d090, player_character_cast_eat_drink_items(Ptr)),
        entry!(0x0095_ee70, playercharacter_read_global() -> u32),
        entry!(0x0096_a750, destruct_3(Ptr)),
        entry!(0x0096_ad00, destruct_4(Ptr)),
        entry!(0x0097_8f70, beam_projectile_destruct(Ptr)),
        entry!(0x0097_9f70, combataction_invoke_store_word(Ptr, u32)),
        entry!(0x0097_aeb0, combatactions_construct(Ptr, u32) -> Ptr),
        entry!(0x0097_b0b0, combatactions_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0097_b280, combatactions_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0097_b350, combatactions_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0097_b4e0, combatactions_construct_5(Ptr, u32) -> Ptr),
        entry!(0x0097_b620, combatactions_construct_6(Ptr, u32) -> Ptr),
        entry!(0x0097_b7a0, combatactions_construct_7(Ptr, u32) -> Ptr),
        entry!(0x0097_b9e0, combatactions_construct_8(Ptr, u32) -> Ptr),
        entry!(0x0097_c700, combatactions_construct_9(Ptr, u32) -> Ptr),
        entry!(0x0097_c850, combatactions_construct_10(Ptr, u32) -> Ptr),
        entry!(0x0097_c9d0, combatactions_construct_11(Ptr, u32) -> Ptr),
        entry!(0x0097_ca60, combatactions_construct_12(Ptr, u32) -> Ptr),
        entry!(0x0097_cb70, combatactions_construct_13(Ptr, u32) -> Ptr),
        entry!(0x0097_cc00, combatactions_construct_14(Ptr, u32) -> Ptr),
        entry!(0x0097_cc80, combatactions_construct_15(Ptr, u32) -> Ptr),
        entry!(0x0097_cd30, combatactions_construct_16(Ptr, u32) -> Ptr),
        entry!(0x0097_cfe0, combatactions_construct_17(Ptr, u32) -> Ptr),
        entry!(0x0097_d130, combatactions_construct_18(Ptr, u32) -> Ptr),
        entry!(0x0097_d1c0, combatactions_construct_19(Ptr, u32) -> Ptr),
        entry!(0x0097_d250, combatactions_construct_20(Ptr, u32) -> Ptr),
        entry!(
            0x0097_d370,
            combat_action_hide_get_debug_text(Ptr, u32, u32, u32)
        ),
        entry!(0x0097_e330, combat_planner_construct(Ptr) -> Ptr),
        entry!(0x0097_e3e0, combat_planner_destruct(Ptr)),
        entry!(0x0097_f2d0, query_field_9c(Ptr) -> u8),
        entry!(
            0x0097_f7a0,
            combatcontroller_invoke_p_combat_state(Ptr, u32, u8)
        ),
        entry!(
            0x0097_f7d0,
            combatcontroller_invoke_p_combat_state_2(Ptr, u32)
        ),
        entry!(0x0097_fae0, combatcontroller_initialize_field_94(Ptr, Ptr) -> Ptr),
        entry!(0x0097_fb00, combatcontroller_initialize_field_98(Ptr, Ptr) -> Ptr),
        entry!(0x0097_fb40, combatcontroller_initialize_field_9c(Ptr, Ptr) -> Ptr),
        entry!(
            0x0097_fd60,
            combatcontroller_invoke_p_combat_state_3(Ptr, u32)
        ),
        entry!(0x0098_0770, combatcontroller_reserve_cover_location(Ptr)),
        entry!(0x0098_07b0, combatcontroller_unreserve_cover_location(Ptr)),
        entry!(0x0098_07d0, combat_controller_start_calmed(Ptr)),
        entry!(
            0x0098_18e0,
            combatcontroller_invoke_p_combat_state_4(Ptr, u8)
        ),
        entry!(0x0098_1900, combatcontroller_query_p_combat_state(Ptr) -> u8),
        entry!(0x0098_1920, combat_controller_get_target_segment_in_view(Ptr) -> u32),
        entry!(
            0x0098_19d0,
            combatcontroller_invoke_p_combat_state_5(Ptr, u8)
        ),
        entry!(0x0098_2430, combatcontroller_construct(Ptr) -> Ptr),
        entry!(0x0098_2460, combatcontroller_destruct(Ptr)),
        entry!(0x0098_2480, combatcontroller_construct_2(Ptr) -> Ptr),
        entry!(0x0098_2530, combatcontroller_destruct_2(Ptr)),
        entry!(0x0098_2f10, initialize_field_14(Ptr, Ptr)),
        entry!(0x0098_3080, combat_cover_map_construct(Ptr) -> Ptr),
        entry!(0x0098_36d0, combatcovermap_construct(Ptr) -> Ptr),
        entry!(0x0098_3700, bs_simple_array_destruct_4(Ptr)),
        entry!(0x0098_3880, combatcovermap_destruct(Ptr)),
        entry!(0x0098_3940, initialize_globals()),
        entry!(0x0098_4b20, combatgoal_construct(Ptr, u32) -> Ptr),
        entry!(0x0098_4ba0, combat_goal_construct(u32, u32) -> u32),
        entry!(0x0098_4c20, combatgoal_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0098_4cb0, combatgoal_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0098_4d40, combatgoal_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0098_4dd0, combatgoal_construct_5(Ptr, u32) -> Ptr),
        entry!(0x0098_4e60, combatgoal_construct_6(Ptr, u32) -> Ptr),
        entry!(0x0098_4ee0, combatgoal_construct_7(Ptr, u32) -> Ptr),
        entry!(0x0098_4f80, combatgoal_construct_8(Ptr, u32) -> Ptr),
        entry!(0x0098_5000, combatgoal_construct_9(Ptr, u32) -> Ptr),
        entry!(0x0098_5080, combatgoal_construct_10(Ptr, u32) -> Ptr),
        entry!(0x0098_5100, combatgoal_construct_11(Ptr, u32) -> Ptr),
        entry!(0x0098_5180, combatgoal_construct_12(Ptr, u32) -> Ptr),
        entry!(0x0098_5200, combatgoal_construct_13(Ptr, u32) -> Ptr),
        entry!(0x0098_5280, combatgoal_construct_14(Ptr, u32) -> Ptr),
        entry!(0x0098_5300, combatgoal_construct_15(Ptr, u32) -> Ptr),
        entry!(0x0098_5390, combatgoal_construct_16(Ptr, u32) -> Ptr),
        entry!(
            0x0098_5980,
            combatgroup_initialize_f_damage_per_second(Ptr, Ptr)
        ),
        entry!(
            0x0098_5ae0,
            combatgroup_call_member_save_bytes(Ptr, Ptr, u32)
        ),
        entry!(
            0x0098_5b10,
            combatgroup_call_member_load_bytes(Ptr, Ptr, u32)
        ),
        entry!(0x0098_63b0, combatgroup_destruct(Ptr)),
        entry!(0x0098_dc00, combatgroup_construct(Ptr) -> Ptr),
        entry!(0x0098_dc20, combatgroup_construct_2(Ptr) -> Ptr),
        entry!(0x0098_ed60, combatgroup_destruct_2(Ptr)),
        entry!(0x0098_f020, combatgroup_destruct_3(Ptr)),
        entry!(0x0098_f2d0, combatgroup_destruct_4(Ptr)),
        entry!(0x0098_f4c0, combatgroup_construct_3(Ptr) -> Ptr),
        entry!(0x0098_f4f0, combatgroup_destruct_5(Ptr)),
        entry!(0x0098_f510, combatgroup_construct_4(Ptr) -> Ptr),
        entry!(0x0098_f540, combatgroup_destruct_6(Ptr)),
        entry!(0x0098_f560, combatgroup_destruct_7(Ptr)),
        entry!(0x0098_fda0, construct_5(Ptr) -> Ptr),
        entry!(0x0098_ffb0, combatgroupstrategy_construct(Ptr, u32) -> Ptr),
        entry!(0x0099_0ef0, combatgroupstrategy_construct_2(Ptr) -> Ptr),
        entry!(0x0099_2a30, combatmanager_invoke_field_10(Ptr, Ptr)),
        entry!(0x0099_3800, combatmanager_invoke_in_order(Ptr, u32)),
        entry!(0x0099_3880, combatmanager_destruct(Ptr)),
        entry!(
            0x0099_3b30,
            ni_t_map_base_actor_int64_set_value(Ptr, Ptr, u32, u32, u32)
        ),
        entry!(0x0099_3bc0, combatmanager_destruct_2(Ptr)),
        entry!(0x0099_3c10, ni_t_map_actor_int64_delete_item(Ptr, Ptr)),
        entry!(0x0099_3cd0, combatmanager_query_operator_new(Ptr) -> u32),
        entry!(0x0099_3d60, clear_field_4(Ptr, u32) -> Ptr),
        entry!(0x0099_4e60, initialize(Ptr, u32) -> Ptr),
        entry!(0x0099_5780, combatplanner_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0099_6540, bs_simple_array_destruct_5(Ptr)),
        entry!(0x0099_6640, bs_simple_array_destruct_6(Ptr)),
        entry!(0x0099_66c0, combatplanner_construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x0099_66f0, bs_simple_array_destruct_7(Ptr)),
        entry!(0x0099_6ba0, combatplanner_construct_3(Ptr) -> Ptr),
        entry!(0x0099_6bd0, combatplanner_construct_4(Ptr) -> Ptr),
        entry!(0x0099_6db0, combatplanner_construct_5(Ptr) -> Ptr),
        entry!(0x0099_b8b0, combatstate_set_location(Ptr, u32, u32)),
        entry!(0x009a_0680, combatstate_update_operator_delete(Ptr)),
        entry!(0x009a_08d0, combat_location_target_construct(Ptr) -> Ptr),
        entry!(0x009a_0a40, combatstate_update_operator_delete_2(Ptr)),
        entry!(0x009a_2d20, combatstate_invoke_save_data(Ptr, u32)),
        entry!(0x009a_2d50, combatstate_invoke_load_data(Ptr, u32)),
        entry!(
            0x009a_2d80,
            combatstate_invoke_world_location_save(Ptr, u32)
        ),
        entry!(
            0x009a_2db0,
            combatstate_invoke_world_location_load(Ptr, u32)
        ),
        entry!(0x009a_3130, combatstate_invoke_save_data_2(Ptr, u32)),
        entry!(0x009a_31b0, combatstate_invoke_load_data_2(Ptr, u32)),
        entry!(0x009a_33e0, bs_simple_array_construct(Ptr) -> Ptr),
        entry!(0x009a_3410, bs_simple_array_destruct_8(Ptr)),
        entry!(0x009a_3460, bs_simple_array_destruct_9(Ptr)),
        entry!(0x009a_35f0, bs_simple_array_destruct_10(Ptr)),
        entry!(0x009a_3750, bs_simple_array_construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x009a_37e0, bs_simple_array_construct_3(Ptr, u32, u32) -> Ptr),
        entry!(0x009a_3810, bs_simple_array_destruct_11(Ptr)),
        entry!(0x009a_3d90, query_clear_float(Ptr) -> Ptr),
        entry!(0x009a_3e90, combat_target_map_construct(Ptr) -> Ptr),
        entry!(0x009a_42f0, bs_simple_array_construct_4(Ptr, u32, u32) -> Ptr),
        entry!(0x009a_4420, ni_t_map_base_destruct(Ptr)),
        entry!(0x009a_4480, destruct_5(Ptr)),
        entry!(0x009a_a490, query_copy_from(Ptr, u32) -> Ptr),
        entry!(0x009a_a4b0, invoke_fill_bytes(Ptr)),
        entry!(0x009a_ad80, combatworldstate_invoke_memcpy(Ptr, Ptr)),
        entry!(0x009a_c940, explosion_invoke_field_8(Ptr)),
        entry!(0x009a_e240, explosion_get_ptr(Ptr) -> Ptr),
        entry!(0x009a_fed0, explosion_query_in_order(Ptr) -> Ptr),
        entry!(0x009b_2e30, explosion_query_field_c(Ptr, u32) -> Ptr),
        entry!(0x009b_7940, hitdata_construct(Ptr) -> Ptr),
        entry!(0x009b_7970, bs_simple_array_destruct_12(Ptr)),
        entry!(0x009c_a680, combat_procedure_construct(Ptr) -> Ptr),
        entry!(0x009c_a740, combatprocedureactivateobject_destruct(Ptr)),
        entry!(
            0x009c_aac0,
            combatprocedureactivateobject_initialize_field_c(Ptr, u32)
        ),
        entry!(
            0x009c_acb0,
            combat_procedure_activate_object_save_game(Ptr, Ptr)
        ),
        entry!(
            0x009c_ad00,
            combat_procedure_activate_object_load_game(Ptr, Ptr)
        ),
        entry!(0x009c_afa0, combatprocedureattackgrenade_destruct(Ptr)),
        entry!(0x009c_bfd0, save_game(Ptr, u32)),
        entry!(0x009c_c040, load_game(Ptr, u32)),
        entry!(0x009c_c4d0, shutdown(Ptr)),
        entry!(
            0x009c_f6d0,
            combatprocedureattackmelee_initialize_e_combat_state(Ptr, u32)
        ),
        entry!(0x009d_1b70, combatprocedureattackranged_get_field_a4(u32, u32) -> u32),
        entry!(0x009d_3b30, combatprocedureengagetarget_destruct(Ptr)),
        entry!(0x009d_3b50, shutdown_2(Ptr)),
        entry!(0x009d_5ad0, construct_6(Ptr, u32) -> Ptr),
        entry!(0x009d_5b40, destruct_6(Ptr)),
        entry!(0x009d_5b60, shutdown_3(Ptr)),
        entry!(0x009d_5fb0, save_game_2(Ptr, u32)),
        entry!(0x009d_5ff0, load_game_2(Ptr, u32)),
        entry!(0x009d_6120, combatprocedurehidefromtarget_destruct(Ptr)),
        entry!(0x009d_6730, combatprocedurehidefromtarget_get_field_a0(u32, u32) -> u32),
        entry!(0x009d_6ba0, combatproceduremove_destruct(Ptr)),
        entry!(0x009d_6c80, combat_state_unreserve_cover_location(Ptr)),
        entry!(0x009d_7c20, combat_state_reserve_cover_location(Ptr)),
        entry!(0x009d_7c40, combat_state_query_state_check_location(u32) -> u32),
        entry!(0x009d_8b60, combat_procedure_search_construct(Ptr) -> Ptr),
        entry!(0x009d_8c40, combatproceduresearch_destruct(Ptr)),
        entry!(0x009d_a550, combatproceduresearch_initialize_field_e8(Ptr, Ptr) -> Ptr),
        entry!(0x009d_a5c0, combat_procedure_search_save_game(Ptr, u32)),
        entry!(0x009d_a640, combat_procedure_search_load_game(Ptr, u32)),
        entry!(0x009d_a720, combat_procedure_switch_weapon_construct(Ptr, u32) -> Ptr),
        entry!(0x009d_a7a0, combatprocedureswitchweapon_destruct(Ptr)),
        entry!(
            0x009d_a970,
            combat_procedure_use_combat_item_save_game(Ptr, u32)
        ),
        entry!(
            0x009d_a9b0,
            combat_procedure_switch_weapon_load_game(Ptr, u32)
        ),
        entry!(0x009d_aa10, combat_procedure_use_combat_item_construct(Ptr, u32) -> Ptr),
        entry!(0x009d_aa90, combatprocedureusecombatitem_destruct(Ptr)),
        entry!(
            0x009d_ac80,
            combat_procedure_use_combat_item_load_game(Ptr, u32)
        ),
        entry!(
            0x009d_ace0,
            combat_procedure_use_combat_item_init_load_game(Ptr, u32)
        ),
        entry!(0x009d_fd70, actor_path_handler_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x009d_fe40, actor_path_handler_construct_2(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x009d_fed0, actor_path_handler_destruct(Ptr)),
        entry!(0x009e_2690, detailedactorpathhandler_construct(Ptr, u32) -> Ptr),
        entry!(0x009e_9980, detailedactorpathhandler_destruct(Ptr)),
        entry!(0x009e_9bb0, construct_7(Ptr, u32, u32) -> Ptr),
        entry!(0x009e_9c30, ni_t_array_actor_destructor(Ptr)),
        entry!(0x009e_9e30, player_mover_destruct(Ptr)),
        entry!(0x009e_a770, virtual_actor_path_handler_construct(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x009e_b040, virtual_actor_path_handler_clear_movement(Ptr)),
        entry!(0x009e_c5d0, tes_package_construct(Ptr) -> Ptr),
        entry!(0x009e_c700, tes_package_destruct(Ptr)),
        entry!(0x009e_d330, destruct_7(Ptr)),
        entry!(0x009e_db60, tes_package_save_game(Ptr, u32)),
        entry!(0x009e_db90, tes_package_load_game(Ptr, u32)),
        entry!(0x009e_e060, dialoguepackage_invoke_rt_cast(Ptr, u32)),
        entry!(0x009f_0900, construct_8(Ptr) -> Ptr),
        entry!(0x009f_27a0, guard_actor_package_data_construct(Ptr) -> Ptr),
        entry!(0x009f_2830, guardpackage_destruct(Ptr)),
        entry!(0x009f_2850, guard_actor_package_data_save_game(Ptr, u32)),
        entry!(0x009f_28b0, guard_actor_package_data_load_game(Ptr, u32)),
        entry!(0x009f_2970, tes_object_refr_update_set_targeted(Ptr, u32)),
        entry!(0x009f_29a0, patrol_actor_package_data_construct(Ptr) -> Ptr),
        entry!(0x009f_61e0, bs_simple_array_destruct_13(Ptr)),
        entry!(0x009f_6500, construct_9(Ptr) -> Ptr),
        entry!(0x009f_67b0, search_package_destruct(Ptr)),
        entry!(0x009f_8730, tes_package_invoke_package_save(Ptr)),
        entry!(0x009f_8770, spectatorpackage_load_game(Ptr)),
        entry!(0x009f_8b10, bs_simple_array_destruct_14(Ptr)),
        entry!(0x00dc_b0c0, combatworldstate_initialize_field_4(u32, Ptr, u32) -> Ptr),
    ]
}
