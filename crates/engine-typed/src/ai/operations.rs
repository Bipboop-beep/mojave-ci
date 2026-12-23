//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 006f25d0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0106_d7ec;
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x006f_25b0,
        super::lifecycle::bs_simple_array_destruct(e, crate::word_as(this))
    );
}

// Typed from 006f26f0
pub fn bs_simple_array_destruct_2(e: &mut Engine, this: Ptr) {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0106_d814;
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x006f_26d0,
        super::lifecycle::bs_simple_array_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 006f2810
pub fn bs_simple_array_destruct_3(e: &mut Engine, this: Ptr) {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0106_d83c;
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x006f_27f0,
        super::lifecycle::bs_simple_array_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 00815340
pub fn playercharacter_start_aim(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0081_5360,
        crate::dispatch::forward::playercharacter_call_slot_20(e, crate::word_as(this))
    );
}

// Typed from 00844470
pub fn ni_t_map_base_destruct(e: &mut Engine, this: Ptr) {
    const FORM_DATA_MAP_VTABLE: u32 = 0x0107_eba8;
    e.mem.set_u32(this.addr(), FORM_DATA_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0084_44d0,
        super::components::destruct(e, crate::word_as(this))
    );
}

// Typed from 00844600
pub fn ni_t_map_base_destruct_2(e: &mut Engine, this: Ptr) {
    const FORMS_MAP_MAP_VTABLE: u32 = 0x0107_ebc8;
    e.mem.set_u32(this.addr(), FORMS_MAP_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0084_4660,
        super::components::destruct_2(e, crate::word_as(this))
    );
}

// Typed from 008c7630
pub fn ai_linear_task_thread_construct(e: &mut Engine, this: Ptr, task: u32) -> Ptr {
    const AI_LINEAR_TASK_THREAD_VTABLE: u32 = 0x0108_5688;
    const FIELD_50: u32 = 0x50;
    const PFN_TASK_FUNC: u32 = 0x4c;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_76a0,
        crate::ai::process_tasks::bs_linear_task_thread_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), AI_LINEAR_TASK_THREAD_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5770,
        crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
            e,
            crate::word_as(this.addr() + FIELD_50)
        )
    );
    e.mem.set_u32(this.byte_add(PFN_TASK_FUNC).addr(), task);
    this
}

// Typed from 008c82a0
pub fn aitaskmanager_construct(e: &mut Engine, this: Ptr, shared: u32) -> Ptr {
    const VTABLE_DETECTION_TASK_DATA: u32 = 0x0108_5728;
    const F_NUMBER: u32 = 0x38;
    const I_UPDATED: u32 = 0x3c;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_82e0,
        super::lifecycle::bs_xenon_tasklet_data_construct(
            e,
            crate::word_as(this),
            crate::word_as(shared)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_DETECTION_TASK_DATA);
    e.mem.set_f32(this.byte_add(F_NUMBER).addr(), 0.0);
    e.mem.set_i32(this.byte_add(I_UPDATED).addr(), 0);
    this
}

// Typed from 008c8430
pub fn aitaskmanager_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_DETECTION_TASK_DATA: u32 = 0x0108_5728;
    e.mem.set_u32(this.addr(), VTABLE_DETECTION_TASK_DATA);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_83a0,
        super::lifecycle::bs_xenon_tasklet_data_destruct(e, crate::word_as(this))
    );
}

// Typed from 008c8490
pub fn detection_task_data_handle_end_message(e: &mut Engine, _this: Ptr, _unused_1: u32) {
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    const CRITICAL_SECTION: u32 = 0x011d_fc04;
    const CRITICAL_SECTION_2: u32 = 0x011d_fbe8;
    let player = Ptr::<()>::new(e.mem.u32(PLAYER_CHARACTER));
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0096_4260,
        crate::game_update::aim::update_auto_aim_actor(e, crate::word_as(player))
    );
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

// Typed from 008c8830
pub fn aitaskmanager_construct_2(e: &mut Engine, this: Ptr, shared: u32) -> Ptr {
    const VTABLE_ANIMATION_TASK_DATA: u32 = 0x0108_5768;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_82e0,
        super::lifecycle::bs_xenon_tasklet_data_construct(
            e,
            crate::word_as(this),
            crate::word_as(shared)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_ANIMATION_TASK_DATA);
    this
}

// Typed from 008c8890
pub fn aitaskmanager_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_ANIMATION_TASK_DATA: u32 = 0x0108_5768;
    e.mem.set_u32(this.addr(), VTABLE_ANIMATION_TASK_DATA);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_83a0,
        super::lifecycle::bs_xenon_tasklet_data_destruct(e, crate::word_as(this))
    );
}

// Typed from 008c89a0
pub fn aitaskmanager_construct_3(e: &mut Engine, this: Ptr, shared: u32) -> Ptr {
    const VTABLE_ACTOR_UPDATE_TASK_DATA: u32 = 0x0108_5788;
    const I_UPDATED: u32 = 0x38;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_82e0,
        super::lifecycle::bs_xenon_tasklet_data_construct(
            e,
            crate::word_as(this),
            crate::word_as(shared)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_ACTOR_UPDATE_TASK_DATA);
    e.mem.set_i32(this.byte_add(I_UPDATED).addr(), 0);
    this
}

// Typed from 008c8a00
pub fn aitaskmanager_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE_ACTOR_UPDATE_TASK_DATA: u32 = 0x0108_5788;
    e.mem.set_u32(this.addr(), VTABLE_ACTOR_UPDATE_TASK_DATA);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_83a0,
        super::lifecycle::bs_xenon_tasklet_data_destruct(e, crate::word_as(this))
    );
}

// Typed from 008c8ae0
pub fn aitaskmanager_construct_4(e: &mut Engine, this: Ptr, shared: u32) -> Ptr {
    const VTABLE_PACKAGE_UPDATE_TASK_DATA: u32 = 0x0108_57a8;
    const I_PACKAGE_UPDATED: u32 = 0x3c;
    const I_ACTORS_PROCESSED: u32 = 0x40;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_82e0,
        super::lifecycle::bs_xenon_tasklet_data_construct(
            e,
            crate::word_as(this),
            crate::word_as(shared)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_PACKAGE_UPDATE_TASK_DATA);
    e.mem.set_i32(this.byte_add(I_PACKAGE_UPDATED).addr(), 0);
    e.mem.set_i32(this.byte_add(I_ACTORS_PROCESSED).addr(), 0);
    this
}

// Typed from 008c8b50
pub fn aitaskmanager_destruct_4(e: &mut Engine, this: Ptr) {
    const VTABLE_PACKAGE_UPDATE_TASK_DATA: u32 = 0x0108_57a8;
    e.mem.set_u32(this.addr(), VTABLE_PACKAGE_UPDATE_TASK_DATA);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_83a0,
        super::lifecycle::bs_xenon_tasklet_data_destruct(e, crate::word_as(this))
    );
}

// Typed from 008c8b70
pub fn package_update_task_data_handle_count_message(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const I_PACKAGE_UPDATED: u32 = 0x3c;
    const I_ACTORS_PROCESSED: u32 = 0x40;
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    const CRITICAL_SECTION: u32 = 0x011d_fbe8;
    e.mem.set_i32(this.byte_add(I_PACKAGE_UPDATED).addr(), 0);
    e.mem.set_i32(this.byte_add(I_ACTORS_PROCESSED).addr(), 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8bd0,
        super::process_lists::clear_level_0_byte(e)
    );
    let player = Ptr::<()>::new(e.mem.u32(PLAYER_CHARACTER));
    engine_core::typed_call!(super::FAMILY, 0x008c_8bb0, super::fields::aitaskmanager_write_u8_at_5f8(e, crate::word_as(player), crate::word_as(0u8)); words player, 0u8);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(CRITICAL_SECTION), 0u32)
    );
}

// Typed from 008c9020
pub fn aitaskmanager_construct_5(e: &mut Engine, this: Ptr, shared: u32) -> Ptr {
    const VTABLE_ACTORS_SCRIPT_TASK_DATA: u32 = 0x0108_57c8;
    const I_SCRIPTS_RUN: u32 = 0x3c;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_82e0,
        super::lifecycle::bs_xenon_tasklet_data_construct(
            e,
            crate::word_as(this),
            crate::word_as(shared)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_ACTORS_SCRIPT_TASK_DATA);
    e.mem.set_i32(this.byte_add(I_SCRIPTS_RUN).addr(), 0);
    this
}

// Typed from 008c9080
pub fn aitaskmanager_destruct_5(e: &mut Engine, this: Ptr) {
    const VTABLE_ACTORS_SCRIPT_TASK_DATA: u32 = 0x0108_57c8;
    e.mem.set_u32(this.addr(), VTABLE_ACTORS_SCRIPT_TASK_DATA);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_83a0,
        super::lifecycle::bs_xenon_tasklet_data_destruct(e, crate::word_as(this))
    );
}

// Typed from 008c9170
pub fn movement_task_data_constructor(e: &mut Engine, this: Ptr, task_type: u32) -> Ptr {
    const VTABLE_MOVEMENT_TASK_DATA: u32 = 0x0108_57e8;
    const I_UPDATED: u32 = 0x38;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_82e0,
        super::lifecycle::bs_xenon_tasklet_data_construct(
            e,
            crate::word_as(this),
            crate::word_as(task_type)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_MOVEMENT_TASK_DATA);
    e.mem.set_i32(this.byte_add(I_UPDATED).addr(), 0);
    this
}

// Typed from 008c91d0
pub fn movement_task_data_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE_MOVEMENT_TASK_DATA: u32 = 0x0108_57e8;
    e.mem.set_u32(this.addr(), VTABLE_MOVEMENT_TASK_DATA);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_83a0,
        super::lifecycle::bs_xenon_tasklet_data_destruct(e, crate::word_as(this))
    );
}

// Typed from 008c9430
pub fn ai_task_manager_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_174: u32 = 0x174;
    const FIELD_138: u32 = 0x138;
    const FIELD_F8: u32 = 0xf8;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_78: u32 = 0x78;
    const FIELD_40: u32 = 0x40;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a350,
        super::lifecycle::ai_task_message_pool_destructor(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_174))
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_91d0,
        movement_task_data_destructor(e, crate::word_as(Ptr::<()>::new(this.addr() + FIELD_138)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_9080,
        aitaskmanager_destruct_5(e, crate::word_as(Ptr::<()>::new(this.addr() + FIELD_F8)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8a00,
        aitaskmanager_destruct_3(e, crate::word_as(Ptr::<()>::new(this.addr() + FIELD_BC)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8b50,
        aitaskmanager_destruct_4(e, crate::word_as(Ptr::<()>::new(this.addr() + FIELD_78)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8890,
        aitaskmanager_destruct_2(e, crate::word_as(Ptr::<()>::new(this.addr() + FIELD_40)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8430,
        aitaskmanager_destruct(e, crate::word_as(Ptr::<()>::new(this.addr())))
    );
}

// Typed from 008ca680
pub fn ai_task_message_pool_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_MESSAGE_POOL: u32 = 0x0108_5834;
    const FIELD_C: u32 = 0xc;
    const POOL_NODE_SIZE: u32 = 0x10;
    const POOL_NODE_COUNT: u32 = 0x1000;
    const NODE_CONSTRUCTOR: u32 = 0x008c_aae0;
    const EMPTY_DESTRUCTOR: u32 = 0x0048_3710;
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a800,
        super::lifecycle::message_pool_base_constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_MESSAGE_POOL);
    e.call(
        0x00ec_782f,
        &args![
            this.addr() + FIELD_C,
            POOL_NODE_SIZE,
            POOL_NODE_COUNT,
            NODE_CONSTRUCTOR,
            EMPTY_DESTRUCTOR
        ],
    );
    engine_core::typed_call!(crate::ai::FAMILY, 0x008c_a830, crate::ai::combat_coordination::message_pool_link_nodes(e, crate::word_as(this), crate::word_as(POOL_NODE_COUNT), crate::word_as(Ptr::<()>::new(this.addr() + FIELD_C))); registers this, POOL_NODE_COUNT, Ptr::<()>::new(this.addr() + FIELD_C));
    this
}

// Typed from 008ca770
pub fn message_pool_release_node(e: &mut Engine, this: Ptr, node_slot: Ptr) {
    let node = e.mem.u32(node_slot.addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(node))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_a8d0,
        crate::ai::combat_behavior::message_pool_push_free_node(
            e,
            crate::word_as(this),
            crate::word_as(node_slot)
        )
    );
}

// Typed from 008ca7c0
pub fn message_pool_allocate(e: &mut Engine, this: Ptr, out: Ptr, value: Ptr) -> bool {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_a940,
        crate::ai::combat_behavior::message_pool_pop_free_node(
            e,
            crate::word_as(this),
            crate::word_as(out)
        )
    ))
    .bool()
    {
        return false;
    }
    let node = Ptr::<()>::new(e.mem.u32(out.addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a9e0,
        super::methods::message_construct_copy(e, crate::word_as(node), crate::word_as(value))
    );
    true
}

// Typed from 008d1740
pub fn bs_player_distance_check_controller_create_clone(
    e: &mut Engine,
    this: Ptr,
    cloning_process: u32,
) -> Ptr {
    const SIZE: u32 = 0x3c;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(SIZE))
    );
    let clone = if block == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_15d0,
            super::run_008d10e0::construct_distance_controller(e, crate::word_as(block))
        )
        .addr()
    };
    let clone = Ptr::<()>::new(clone);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_17d0,
        super::lifecycle::bsplayerdistancecheckcontroller_invoke_get_callback(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning_process)
        )
    );
    clone
}

// Typed from 008d5590
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_55b0,
        super::lifecycle::clear(e, crate::word_as(this))
    );
    this
}

// Typed from 008d5660
pub fn invoke(e: &mut Engine, this: u32, buffer: u32) {
    let held = e.mem.u32(this);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_56c0,
        super::lifecycle::invoke_buffer_write(e, crate::word_as(held), crate::word_as(buffer))
    );
}

// Typed from 008d5680
pub fn invoke_2(e: &mut Engine, this: u32, buffer: u32) {
    let held = e.mem.u32(this);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_56f0,
        super::lifecycle::invoke_buffer_read(e, crate::word_as(held), crate::word_as(buffer))
    );
}

// Typed from 008d56a0
pub fn invoke_3(e: &mut Engine, this: u32, value: u32) {
    let held = e.mem.u32(this);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_5720,
        super::lifecycle::clear_2(e, crate::word_as(held), crate::word_as(value))
    );
}

// Typed from 008d7e40
pub fn low_process_get_current_action_complete(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_ACTION_COMPLETE: u32 = 2;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e60, super::records::get_low_process_m_u_flags(e, crate::word_as(this), crate::word_as(FLAG_ACTION_COMPLETE)); words this, FLAG_ACTION_COMPLETE)
}

// Typed from 008d7e80
pub fn low_process_is_a_follower(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_FOLLOWER: u32 = 0x10;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e60, super::records::get_low_process_m_u_flags(e, crate::word_as(this), crate::word_as(FLAG_FOLLOWER)); words this, FLAG_FOLLOWER)
}

// Typed from 008d7ec0
pub fn low_process_get_is_aggressor(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_AGGRESSOR: u32 = 4;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e60, super::records::get_low_process_m_u_flags(e, crate::word_as(this), crate::word_as(FLAG_AGGRESSOR)); words this, FLAG_AGGRESSOR)
}

// Typed from 008d7f20
pub fn low_process_set_combat_delay_timer(e: &mut Engine, this: Ptr, delay: f32) {
    const FIELD_38: u32 = 0x38;
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_38)),
            crate::word_as(delay)
        )
    );
}

// Typed from 008d7f60
pub fn low_process_check_combat_delay_timer(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_38: u32 = 0x38;
    let timer = this.addr() + FIELD_38;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))
    )
}

// Typed from 008d7fc0
pub fn low_process_is_target_activated(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(super::FAMILY, 0x008d_7e60, super::records::get_low_process_m_u_flags(e, crate::word_as(this), 1u8); words this, 1u32)
}

// Typed from 008d8000
pub fn low_process_is_package_done_once(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_PACKAGE_DONE_ONCE: u32 = 0x20;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e60, super::records::get_low_process_m_u_flags(e, crate::word_as(this), crate::word_as(FLAG_PACKAGE_DONE_ONCE)); words this, FLAG_PACKAGE_DONE_ONCE)
}

// Typed from 008d8060
pub fn low_process_get_locked_location(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_LOCKED_LOCATION: u32 = 0x80;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e60, super::records::get_low_process_m_u_flags(e, crate::word_as(this), crate::word_as(FLAG_LOCKED_LOCATION)); words this, FLAG_LOCKED_LOCATION)
}

// Typed from 008d80a0
pub fn low_process_get_alert(e: &mut Engine, this: Ptr) -> bool {
    const FLAG_ALERT: u8 = 8;
    engine_core::typed_call!(super::FAMILY,0x008d_7e60,super::records::get_low_process_m_u_flags(e,this,FLAG_ALERT); inline)
}

// Typed from 008d80e0
pub fn dialogue_package_get_target_of_conversation(e: &mut Engine, this: Ptr) -> Ptr {
    const TARGET_ACTOR: u32 = 0xb4;
    Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(TARGET_ACTOR)))
}

// Typed from 008e7c00
pub fn highprocess_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u8 = 0x40;
    engine_core::typed_call!(super::FAMILY, 0x008d_7e60, super::records::get_low_process_m_u_flags(e, crate::word_as(this), crate::word_as(ARGUMENT)); words this, ARGUMENT)
}

// Typed from 009010f0
pub fn high_process_clear_default_head_track_target(e: &mut Engine, this: Ptr) {
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    let base = this.addr();
    e.mem.set_u32(base + HEAD_TRACKING_TARGETS, 0);
    e.mem.set_u8(base + HEAD_TRACKING_TARGET_FLAGS, 0);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_14d0,
        crate::ai::process_actions::high_process_on_new_head_track_target(e, crate::word_as(this))
    );
}

// Typed from 00902640
pub fn highprocess_invoke_slot(e: &mut Engine, this: Ptr, actor: u32, state: u32) {
    const SLOT: u32 = 0x7f8;
    e.vcall(this.addr(), SLOT, &args![actor, state]);
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_26a0,
        super::fields::highprocess_write_u32_at_c(e, crate::word_as(Ptr::<()>::new(state)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_2680,
        super::lifecycle::highprocess_clear_field_10(e, crate::word_as(Ptr::<()>::new(state)))
    );
}

// Typed from 00902bd0
pub fn high_process_process_guard_warn(e: &mut Engine, this: Ptr, actor: u32, state: u32) {
    const SLOT: u32 = 0x128;
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 0x14;
    const SLOT_2: u32 = 0x2a4;
    let base = this.addr();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, state)
    );
    let guard = e.vcall(base, SLOT, &args![]).u32();
    if guard != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(guard))
        );
    }
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_a2d0,
        crate::forms::record_values::tes_topic_get_topic(
            e,
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2)
        )
    ))
    .u32();
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_2c60,
        super::lifecycle::highprocess_set_field_c(e, crate::word_as(Ptr::<()>::new(state)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_2680,
        super::lifecycle::highprocess_clear_field_10(e, crate::word_as(Ptr::<()>::new(state)))
    );
    e.vcall(base, SLOT_2, &args![actor, value, 0u32, 0u32, 1u32, 0u32]);
}

// Typed from 00905580
pub fn highprocess_destruct(e: &mut Engine, this: Ptr, free_list: u32) -> Ptr {
    const LL_QUEUE_VTABLE: u32 = 0x0108_83f8;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_5990,
        super::lifecycle::highprocess_construct_2(e, crate::word_as(this))
    );
    let base = this.addr();
    e.mem.set_u32(base, LL_QUEUE_VTABLE);
    e.mem.set_u32(base + FIELD_8, free_list);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, base + FIELD_C);
    this
}

// Typed from 009059c0
pub fn bst_free_list_actor_pathing_message_deallocate(e: &mut Engine, this: Ptr, node_slot: Ptr) {
    let node = e.mem.u32(node_slot.addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0090_5ae0,
        crate::dispatch::forward::highprocess_forward_message_holder_destruct(
            e,
            crate::word_as(Ptr::<()>::new(node))
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_cc70,
        crate::pathing::manager_lists::free_list_prepend(
            e,
            crate::word_as(this),
            crate::word_as(node_slot)
        )
    );
}

// Typed from 00905d20
pub fn lip_task_finish(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const SLOT: u32 = 0x380;
    const SLOT_2: u32 = 0x370;
    const SLOT_3: u32 = 0x374;
    const FIELD_38: u32 = 0x38;
    let base = this.addr();
    let mobile = e.mem.u32(base + FIELD_30);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, mobile)
    )) != 0
    {
        let mobile = e.mem.u32(base + FIELD_30);
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, mobile)
        );
        let anim = e.mem.u32(base + FIELD_34);
        e.vcall(object, SLOT, &args![anim]);
        let mobile = e.mem.u32(base + FIELD_30);
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, mobile)
        );
        e.vcall(object, SLOT_2, &args![0u32]);
        if e.mem.u32(base + FIELD_34) == 0 {
            let mobile = e.mem.u32(base + FIELD_30);
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, mobile)
            );
            e.vcall(object, SLOT_3, &args![1u32]);
        }
    }
    let mobile = e.mem.u32(base + FIELD_30);
    let manager = Ptr::<()>::new(e.mem.u32(base + FIELD_38));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0090_60f0,
        crate::dispatch::forward::lipsyncbackgroundmanager_call_slot_14(
            e,
            crate::word_as(manager),
            crate::word_as(mobile)
        )
    );
}

// Typed from 00905dc0
pub fn lip_task_cancel(e: &mut Engine, this: Ptr, state: u32, second: u32) {
    const LIMIT: u32 = 5;
    const FIELD_30: u32 = 0x30;
    const FIELD_38: u32 = 0x38;
    let base = this.addr();
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cb70,
        crate::lockfree::queued_files::cancel(
            e,
            crate::word_as(this),
            crate::word_as(state),
            crate::word_as(second)
        )
    );
    if state != LIMIT {
        let mobile = e.mem.u32(base + FIELD_30);
        let manager = Ptr::<()>::new(e.mem.u32(base + FIELD_38));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0090_60f0,
            crate::dispatch::forward::lipsyncbackgroundmanager_call_slot_14(
                e,
                crate::word_as(manager),
                crate::word_as(mobile)
            )
        );
    }
}

// Typed from 00913fb0
pub fn middlehighprocess_invoke_slot(e: &mut Engine, this: Ptr, source: u32) {
    const SLOT: u32 = 0xc;
    let actor = e.vcall(source, SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_3a20,
        crate::ai::middle_high_process::fn_00913a20(e, crate::word_as(this), crate::word_as(actor))
    );
}

// Typed from 00914b40
pub fn middle_high_process_clear_reservation(e: &mut Engine, this: Ptr) {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const ARGUMENT: u32 = 0x40;
    const ARGUMENT_2: u32 = 0x1a8;
    const FIELD_1A8: u32 = 0x1a8;
    const ARGUMENT_3: u32 = 0x140;
    const SAVE_LOAD_GAME: u32 = 0x011d_df38;
    const ARGUMENT_4: u32 = 0x144;
    let process = this.addr();
    let handler = e.mem.u32(DATA_HANDLER);
    if (engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
    ) != 0)
    {
        return;
    }
    if (e.mem.u32(process.wrapping_add(ARGUMENT)) != 0)
        && ((i32::from_ne_bytes(e.mem.u32(process.wrapping_add(ARGUMENT_2)).to_ne_bytes())) >= 0)
    {
        let target = e.mem.u32(process.wrapping_add(ARGUMENT));
        let slot = e.mem.u32(process.wrapping_add(ARGUMENT_2));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8150,
            crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                e,
                crate::word_as(target),
                crate::word_as(slot),
                crate::word_as(0u32)
            )
        );
        e.mem.set_u32(process + FIELD_1A8, u32::MAX);
    }
    if e.mem.u32(process.wrapping_add(ARGUMENT_3)) != 0 {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        if !engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(save_load))
        ) {
            let furniture = e.mem.u32(process.wrapping_add(ARGUMENT_3));
            let index = u32::from(e.mem.u8(process.wrapping_add(ARGUMENT_4)));
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8150,
                crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                    e,
                    crate::word_as(furniture),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 00915400
pub fn middle_high_process_setup_new_package(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    const FIELD_22A: u32 = 0x22a;
    const VALUE: u16 = 2;
    const SLOT: u32 = 0x4e4;
    const SLOT_2: u32 = 0x118;
    const SLOT_3: u32 = 0x4ec;
    const SLOT_4: u32 = 0x5a8;
    const SLOT_5: u32 = 0x12c;
    const SLOT_6: u32 = 0x330;
    let p = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(p))
    );
    e.mem.set_u32(p + FIELD_34, 0);
    e.mem.set_u16(p + FIELD_22A, VALUE);
    e.vcall(p, SLOT, &args![0u32]);
    e.vcall(p, SLOT_2, &args![0u32]);
    e.vcall(p, SLOT_3, &args![0u32]);
    engine_core::typed_call!(super::FAMILY, 0x0090_ac20, super::low_process::set_flag_40(e, crate::word_as(p), 0u8); words p, 0u32);
    e.vcall(p, SLOT_4, &args![0u32]);
    e.vcall(p, SLOT_5, &args![0u32]);
    e.vcall(p, SLOT_6, &args![]);
    engine_core::typed_call!(
        super::FAMILY,
        0x0091_4b40,
        middle_high_process_clear_reservation(e, crate::word_as(this))
    );
}

// Typed from 00915d00
pub fn middle_high_process_get_want_weapon_drawn(e: &mut Engine, this: Ptr) -> u8 {
    const ARGUMENT: u32 = 0x134;
    e.mem.u8(this.addr().wrapping_add(ARGUMENT))
}

// Typed from 00915d60
pub fn middle_high_process_set_weapon_drawn(e: &mut Engine, this: Ptr, actor: u32, drawn: u8) {
    const ARGUMENT: u32 = 0x135;
    const FIELD_135: u32 = 0x135;
    const SLOT: u32 = 0x1e4;
    const SLOT_2: u32 = 0x1e8;
    const SLOT_3: u32 = 0x1cc;
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT_2: u32 = 0x114;
    const ARGUMENT_3: u32 = 2;
    const SLOT_4: u32 = 0x3ec;
    let p = this.addr();
    if e.mem.u8(p.wrapping_add(ARGUMENT)) != drawn {
        e.mem.set_u8(p + FIELD_135, drawn);
        if (actor != 0) && (e.mem.u8(p.wrapping_add(ARGUMENT)) == 0) {
            let first = e.vcall(actor, SLOT, &args![]).u32();
            let second = e.vcall(actor, SLOT_2, &args![]).u32();
            let state = u32::from(e.mem.u8(p.wrapping_add(ARGUMENT)));
            e.vcall(p, SLOT_3, &args![state, second, first, actor]);
        }
    }
    if (((actor != 0) && (actor != e.mem.u32(PLAYER))) && (e.mem.u8(p.wrapping_add(ARGUMENT)) != 0))
        && (e.mem.u32(p.wrapping_add(ARGUMENT_2)) != 0)
    {
        let weapon = e.mem.u32(p.wrapping_add(ARGUMENT_2));
        let active = e.call(0x004b_da70, &args![weapon, ARGUMENT_3]).u8();
        let weapon = e.mem.u32(p.wrapping_add(ARGUMENT_2));
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, weapon)
        );
        e.vcall(actor, SLOT_4, &args![form, 0u32, u32::from(active), 0u32]);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_4f80,
        super::actor_p2_speed::clear_cached_speeds(e, crate::word_as(actor))
    );
}

// Typed from 00917770
pub fn middle_high_process_process_accompany_one_hour(e: &mut Engine, this: Ptr, actor: u32) {
    const ACCOMPANY_SECONDS: u32 = 0x0108_4838;
    let seconds = engine_core::x87::x87_quiet(e.mem.f32(ACCOMPANY_SECONDS));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_d3c0,
        crate::ai::middle_high_process::middle_high_process_process_follow_one_hour(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(seconds.to_bits()),
            crate::word_as(1u8)
        )
    );
}

// Typed from 009185e0
pub fn middlehighprocess_get_u32(e: &mut Engine, this: u32) -> u32 {
    const ARGUMENT: u32 = 0x94;
    e.mem.u32(this.wrapping_add(ARGUMENT))
}

// Typed from 0091e9f0
pub fn middle_high_process_set_current_ammo(e: &mut Engine, this: Ptr, ammo: u32) -> bool {
    const ARGUMENT: u32 = 0x118;
    const FIELD_118: u32 = 0x118;
    let p = this.addr();
    let old = e.mem.u32(p.wrapping_add(ARGUMENT));
    if old != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(old),
                1u32
            )
        );
    }
    e.mem.set_u32(p + FIELD_118, ammo);
    true
}

// Typed from 0091ea40
pub fn middle_high_process_set_target(e: &mut Engine, this: Ptr, target: u32) {
    const ARGUMENT: u32 = 0x40;
    const FIELD_40: u32 = 0x40;
    const SLOT: u32 = 0x278;
    const SLOT_2: u32 = 0x294;
    const SLOT_3: u32 = 0x22c;
    const FIELD_1A8: u32 = 0x1a8;
    const ARGUMENT_2: u32 = 0x1a8;
    let p = this.addr();
    let changed = target != e.mem.u32(p.wrapping_add(ARGUMENT));
    if changed {
        if e.mem.u32(p.wrapping_add(ARGUMENT)) != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0091_4b40,
                middle_high_process_clear_reservation(e, crate::word_as(this))
            );
        }
        e.mem.set_u32(p + FIELD_40, target);
        let holder = e.vcall(p, SLOT, &args![]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_3550,
            crate::cell_refs::extra_list::set_next(
                e,
                crate::word_as(holder),
                crate::word_as(target)
            )
        );
    }
    if target == 0 {
        e.vcall(p, SLOT_2, &args![0u32]);
    } else {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
        if changed {
            let package = e.vcall(p, SLOT_3, &args![]).u32();
            if (package != 0)
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8d00,
                    crate::forms::package::should_reserve_target(e, crate::word_as(package))
                )
            {
                let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_82c0,
                    crate::cell_refs::object_refr_p2::tes_object_refr_get_first_free_marker_index(
                        e,
                        crate::word_as(target),
                        crate::word_as(1u32)
                    )
                ))
                .u32();
                e.mem.set_u32(p + FIELD_1A8, index);
                let index = e.mem.u32(p.wrapping_add(ARGUMENT_2));
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8150,
                    crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                        e,
                        crate::word_as(target),
                        crate::word_as(index),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
}

// Typed from 0091eb20
pub fn middle_high_process_reset_target(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x27c;
    const ARGUMENT: u32 = 0x40;
    const SLOT_2: u32 = 0x12c;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    if package == 0 {
        return;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, package)
    )) == 0
    {
        return;
    }
    let target_word = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, package)
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0020,
        crate::forms::package_target::targ_reference(e, crate::word_as(target_word))
    ) == 0
    {
        return;
    }
    let target_word = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, package)
    );
    let reference = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0020,
        crate::forms::package_target::targ_reference(e, crate::word_as(target_word))
    );
    if ((!(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, reference)
    ))) && (e.mem.u32(p.wrapping_add(ARGUMENT)) != 0))
        && (reference != e.mem.u32(p.wrapping_add(ARGUMENT)))
    {
        e.vcall(p, SLOT_2, &args![reference]);
    }
}

// Typed from 0091fe80
pub fn middle_high_process_set_animation(e: &mut Engine, this: Ptr, animation: u32) {
    const ARGUMENT: u32 = 0x1c0;
    const FIELD_1C4: u32 = 0x1c4;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_1C0: u32 = 0x1c0;
    let p = this.addr();
    let old = e.mem.u32(p.wrapping_add(ARGUMENT));
    if old != 0 {
        if old == animation {
            return;
        }
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(p + FIELD_1C4),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT_2)
            )
        );
        let old = e.mem.u32(p.wrapping_add(ARGUMENT));
        engine_core::typed_call!(
            crate::garbage::FAMILY,
            0x0086_8330,
            crate::garbage::collect::garbage_collector_add_ov2(e, crate::word_as(old))
        );
    }
    e.mem.set_u32(p + FIELD_1C0, animation);
}

// Typed from 00921250
pub fn middle_high_process_reload_dynamic_idle_on_1st_person(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 0x140;
    const FIELD_144: u32 = 0x144;
    const SLOT: u32 = 0x4c0;
    const IDLE_MANAGER: u32 = 0x011c_b6a0;
    const ARGUMENT_2: u32 = 4;
    let p = this.addr();
    let player = e.mem.u32(PLAYER);
    let first_person = engine_core::typed_call!(crate::game_update::FAMILY, 0x004e_af60, crate::game_update::readers::third_person(e, crate::word_as(player)); registers player).u32().to_le_bytes()[0];
    if actor == e.mem.u32(PLAYER) {
        if first_person != 0 {
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(player), 0u8); words player, 0u32);
        }
        let reference = e.mem.u32(p.wrapping_add(ARGUMENT));
        let marker = u32::from(e.mem.u8(p + FIELD_144));
        e.vcall(p, SLOT, &args![actor, 1u32, reference, marker]);
        let manager = e.mem.u32(IDLE_MANAGER);
        let reference = e.mem.u32(p.wrapping_add(ARGUMENT));
        let idle = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0950,
            crate::forms::idle_manager::idle_to_play(
                e,
                crate::word_as(manager),
                crate::word_as(actor),
                crate::word_as(reference)
            )
        );
        let reference = e.mem.u32(p.wrapping_add(ARGUMENT));
        let marker = u32::from(e.mem.u8(p + FIELD_144));
        e.vcall(p, SLOT, &args![actor, ARGUMENT_2, reference, marker]);
        if idle != 0 {
            let player = e.mem.u32(PLAYER);
            let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32);
            if animation != 0 {
                let section = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_f160,
                    crate::forms::methods::tes_idle_form_get_idle_anim_group_section(
                        e,
                        crate::word_as(idle)
                    )
                );
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_8030,
                    crate::animation::special::special_idle_replace(
                        e,
                        crate::word_as(animation),
                        crate::word_as(idle),
                        crate::word_as(actor),
                        crate::word_as(section)
                    )
                );
            }
        }
        if first_person != 0 {
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(player), 1u8); words player, 1u32);
        }
    }
    true
}

// Typed from 00922af0
pub fn middle_high_process_get_weapon_bone(e: &mut Engine, this: Ptr, node: u32) -> u32 {
    const ARGUMENT: u32 = 0x12c;
    if node == 0 {
        return e.mem.u32(this.addr().wrapping_add(ARGUMENT));
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b230,
        crate::cell_refs::reference_lifecycle::bipedanim_address_of_bones_offset(
            e,
            crate::word_as(node),
            crate::word_as(1u32)
        )
    )
    .addr()
}

// Typed from 00922b20
pub fn middle_high_process_get_right_weapon_bone(e: &mut Engine, this: Ptr, node: u32) -> u32 {
    const ARGUMENT: u32 = 0x12c;
    if node == 0 {
        e.mem.u32(this.addr().wrapping_add(ARGUMENT))
    } else {
        0
    }
}

// Typed from 00924100
pub fn middle_high_process_remove_and_attach_items(e: &mut Engine, this: Ptr, object: u32) {
    const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    const ARGUMENT: u32 = 5;
    const SLOT: u32 = 0x160;
    const ARGUMENT_2: u32 = 0x114;
    const ARGUMENT_3: u32 = 0x118;
    let p = this.addr();
    let actor = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_MOBILE_OBJECT),
            crate::word_as(TYPE_ACTOR),
            0u32
        )
    );
    if actor == 0 {
        return;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(object))
    );
    let changes = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(list))
    );
    if changes == 0 {
        return;
    }
    engine_core::typed_call!(super::FAMILY, 0x008b_0b00, super::actor_reactions::reload_targets(e, crate::word_as(actor), 0u8); words actor, 0u32);
    let worn = engine_core::typed_call!(crate::forms::FAMILY, 0x004c_8c10, crate::forms::inventory_stacks::worn_item_at_slot(e, crate::word_as(changes), crate::word_as(ARGUMENT), 0u8); words changes, ARGUMENT, 0u32);
    e.vcall(p, SLOT, &args![worn, 0u32, 0u32]);
    engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_1b50,
        crate::refr_3d::equip::tes_object_refr_remove_weapon(e, crate::word_as(object))
    );
    if e.mem.u32(p.wrapping_add(ARGUMENT_2)) != 0 {
        let change = e.mem.u32(p.wrapping_add(ARGUMENT_2));
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, change)
        );
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_1760,
            crate::refr_3d::equip::fn_00571760(e, crate::word_as(object), crate::word_as(form))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(object))
    );
    if e.mem.u32(p.wrapping_add(ARGUMENT_3)) != 0 {
        let change = e.mem.u32(p.wrapping_add(ARGUMENT_3));
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, change)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(e, crate::word_as(object), crate::word_as(form))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(object), 0u32)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(object))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_MOBILE_OBJECT),
            crate::word_as(TYPE_ACTOR),
            0u32
        )
    );
}

// Typed from 0093a5f0
pub fn playercharacter_update_b_ai_controlled_to_pos(e: &mut Engine, this: Ptr, value: u8) {
    const B_AI_CONTROLLED_TO_POS: u32 = 0x798;
    const SLOT: u32 = 0x258;
    e.mem.set_u8(this.addr() + B_AI_CONTROLLED_TO_POS, value);
    let controlled = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_a740,
        crate::ai::process_tasks::playercharacter_address_of_b_ai_controlled_from_pos(
            e,
            crate::word_as(this)
        )
    );
    e.vcall(this.addr(), SLOT, &args![u32::from(!controlled)]);
}

// Typed from 0093a6f0
pub fn playercharacter_update_b_ai_controlled_from_pos(e: &mut Engine, this: Ptr, value: u8) {
    const B_AI_CONTROLLED_FROM_POS: u32 = 0x799;
    const SLOT: u32 = 0x258;
    e.mem.set_u8(this.addr() + B_AI_CONTROLLED_FROM_POS, value);
    let controlled = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_a740,
        crate::ai::process_tasks::playercharacter_address_of_b_ai_controlled_from_pos(
            e,
            crate::word_as(this)
        )
    );
    e.vcall(this.addr(), SLOT, &args![u32::from(!controlled)]);
}

// Typed from 0093be30
pub fn player_character_request_position_player(e: &mut Engine, this: Ptr, request: Ptr) {
    const P_QUEUED_TARGET_LOC: u32 = 0x1ec;
    const RECORD: u32 = 0x0108_af58;
    const TES_SINGLETON: u32 = 0x011d_ea10;
    let earlier = Ptr::<()>::new(e.mem.u32(this.byte_add(P_QUEUED_TARGET_LOC).addr()));
    if !earlier.is_null() {
        if !request.is_null() {
            e.call(0x005b_5e40, &args![RECORD]);
        }
        let earlier = Ptr::<()>::new(e.mem.u32(this.byte_add(P_QUEUED_TARGET_LOC).addr()));
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(earlier))
        );
    }
    e.mem
        .set_u32(this.byte_add(P_QUEUED_TARGET_LOC).addr(), request.addr());
    let tes = e.mem.u32(TES_SINGLETON);
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_1530,
        crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(tes))
    ) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_bea0,
            crate::ai::player_character::player_character_handle_position_player_request(
                e,
                crate::word_as(this)
            )
        );
    }
}

// Typed from 0093e770
pub fn playercharacter_update_game_timer(e: &mut Engine, this: Ptr, mode: i32, flag: bool) {
    const GAME_TIMER: u32 = 0x011f_6394;
    const LIMIT: i32 = 2;
    const F_TIME_IN_SLOW_MO_CAM: u32 = 0xe18;
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 3;
    const VATS_OBJECT: u32 = 0x011f_2250;
    const GLOBAL: u32 = 0x011f_21d0;
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_e840,
        super::methods::playercharacter_invoke_global(
            e,
            crate::word_as(Ptr::<()>::new(GAME_TIMER))
        )
    );
    let third_person = (engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004e_af60,
        crate::game_update::readers::third_person(e, crate::word_as(this))
    ) != 0);
    if engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(!third_person)); words this, !third_person)
        != 0
    {
        let third_person = (engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(this))
        ) != 0);
        let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(this), crate::word_as(!third_person)); words this, !third_person);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0088_b030,
            crate::game_update::readers::set_animation_speed(e, crate::word_as(animation), 1.0f32)
        );
    }
    if mode == LIMIT {
        if (!flag)
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4040,
                crate::cell_refs::operations::interface_manager_read_global(e)
            )
        {
            e.mem
                .set_f32(this.byte_add(F_TIME_IN_SLOW_MO_CAM).addr(), 0.0);
            return;
        }
        let player = e.mem.u32(PLAYER_SINGLETON);
        engine_core::typed_call!(super::FAMILY, 0x0095_f530, playercharacter_invoke_uc_controls_disabled(e, crate::word_as(player), 0u8, crate::word_as(ARGUMENT)); words player, 0u32, ARGUMENT);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8950,
            crate::ai::vats::vats_quit_vats_playback(
                e,
                crate::word_as(VATS_OBJECT),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_6ba0,
            crate::ai::vats::vats_clear_data(e, crate::word_as(VATS_OBJECT))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_6c30,
            crate::ai::vats::vats_set_mode(
                e,
                crate::word_as(VATS_OBJECT),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        e.mem.set_u8(GLOBAL, 1);
    }
    e.mem
        .set_f32(this.byte_add(F_TIME_IN_SLOW_MO_CAM).addr(), 0.0);
}

// Typed from 00944400
pub fn playercharacter_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x410;
    const ARGUMENT_2: u32 = 0x400;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1270,
        crate::havok::bodies::flags_masked(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT)),
            crate::word_as(ARGUMENT_2)
        )
    ) != 0
}

// Typed from 00944460
pub fn playercharacter_query_in_order(e: &mut Engine, low: i32, high: i32) -> i32 {
    let random = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    )
    .addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x0094_4480,
        super::methods::playercharacter_unsigned_int(
            e,
            crate::word_as(Ptr::<()>::new(random)),
            crate::word_as(low),
            crate::word_as(high)
        )
    )
}

// Typed from 0094a0a0
pub fn playercharacter_get_u8(e: &mut Engine, this: Ptr) -> u8 {
    const ARGUMENT: u32 = 0x198;
    e.mem.u8(this.addr().wrapping_add(ARGUMENT))
}

// Typed from 0094c460
pub fn actor_value_owner_query_actor_value_owner_base(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
) -> f32 {
    const ACTOR_VALUE_OWNER_BASE: u32 = 0xa4;
    let player = Ptr::<()>::new(this.addr().wrapping_sub(ACTOR_VALUE_OWNER_BASE));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_c3d0,
        crate::ai::player_character::fn_0094c3d0(
            e,
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(actor_value)
        )
    )
}

// Typed from 0094c680
pub fn player_character_add_spell(e: &mut Engine, this: Ptr, spell: Ptr) -> u8 {
    let added = engine_core::typed_call!(super::FAMILY, 0x008c_32f0, super::actor_magic::add_spell(e, crate::word_as(this), crate::word_as(spell)); registers this, spell).u8();
    if added != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_c6c0,
            crate::ai::player_character_p2::player_character_spell_learned(
                e,
                crate::word_as(this),
                crate::word_as(spell)
            )
        );
    }
    added
}

// Typed from 0094c7a0
pub fn playercharacter_remove_spell(e: &mut Engine, this: Ptr, spell: Ptr) -> u8 {
    const STEP: u32 = 0x18;
    let removed = engine_core::typed_call!(super::FAMILY, 0x008c_3400, super::actor_magic::remove_spell(e, crate::word_as(this), crate::word_as(spell)); registers this, spell).u8();
    if removed != 0 {
        let interface = if spell.is_null() {
            0u32
        } else {
            spell.addr().wrapping_add(STEP)
        };
        if interface
            == engine_core::typed_call!(
                super::FAMILY,
                0x0094_c8c0,
                super::records::get_player_character_p_selected_spell(e, crate::word_as(this))
            )
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x0094_c8e0,
                super::methods::player_character_set_selected_spell(e, crate::word_as(this), 0u32)
            );
        }
    }
    removed
}

// Typed from 00950030
pub fn player_character_update_player_3d(e: &mut Engine, this: Ptr) {
    const P_CURRENT_PROCESS: u32 = 0x68;
    const SLOT: u32 = 0x474;
    const SLOT_2: u32 = 0x464;
    let process = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_PROCESS).addr()))).addr();
    if (!e.vcall(process, SLOT, &args![1u32]).bool())
        && (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_4ad0,
            crate::interface::interface_cpp::interface_get_inventory_menu_visible(e)
        ) != 0)
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this))
        );
    }
    let process = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_PROCESS).addr()))).addr();
    e.vcall(process, SLOT_2, &args![this]);
}

// Typed from 009508b0
pub fn playercharacter_damage_equipment(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    amount: f32,
    flag: u8,
) -> bool {
    if engine_core::typed_call!(
        super::FAMILY,
        0x0095_26b0,
        super::methods::player_character_is_god_mode(e)
    ) != 0
    {
        return false;
    }
    (engine_core::typed_call!(
        super::FAMILY,
        0x0089_1360,
        super::actor_p2_items::damage_equipment(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(amount),
            crate::word_as(flag)
        )
    ) != 0)
}

// Typed from 00950ad0
pub fn playercharacter_query_in_order_2(e: &mut Engine, this: Ptr) -> u32 {
    let own = (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4d10,
        crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(this))
    ) != 0);
    engine_core::typed_call!(super::FAMILY, 0x0095_0b00, super::methods::player_character_get_biped(e, crate::word_as(this), crate::word_as(u8::from(!own))); words this, u8::from(!own))
}

// Typed from 00950be0
pub fn player_character_get_current_3d(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_694: u32 = 0x694;
    let player = this.addr();
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4d10,
        crate::forms::fields::tesobjectweap_read_u8_at_64b(e, crate::word_as(player))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(player))
        )
        .addr()
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, player + FIELD_694)
        )
    }
}

// Typed from 00952720
pub fn playercharacter_query(e: &mut Engine, _this: Ptr) -> u8 {
    engine_core::typed_call!(
        super::FAMILY,
        0x0095_26b0,
        super::methods::player_character_is_god_mode(e)
    )
}

// Typed from 00958fc0
pub fn playercharacter_update_list_clear(e: &mut Engine, this: Ptr, flags: u32) {
    const FIELD_C8: u32 = 0xc8;
    const FIELD_66D: u32 = 0x66d;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const SAVED_FORM: u32 = 0x011e_0784;
    const SAVED_FORM_2: u32 = 0x011e_078c;
    const RECORD: u32 = 0x011e_0ae8;
    const FIELD_210: u32 = 0x210;
    const MASK: u32 = 0x1000_0000;
    const FIELD_690: u32 = 0x690;
    const FIELD_84C: u32 = 0x84c;
    const CHARACTER_PROGRESSION: u32 = 0x878;
    const FIELD_75D: u32 = 0x75d;
    let player = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_3330,
        super::character::forward_8aa210(e, crate::word_as(this), crate::word_as(flags))
    );
    engine_core::typed_call!(super::FAMILY, 0x0095_90d0, super::fields::playercharacter_write_u8_at_e39(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    e.mem.set_f32(player + FIELD_C8, 0.0);
    e.mem.set_u8(player + FIELD_66D, 0);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_14d0, crate::scripts::methods::tesscriptfunctions_clear_player_flags_66d(e, crate::word_as(this), 1u8); words this, 1u32);
    e.mem.set_f32(player + FIELD_C8, 0.0);
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_f5b0,
        crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(e, crate::word_as(save_load))
    ) {
        e.mem.set_u32(SAVED_FORM, 0u32);
        e.mem.set_u32(SAVED_FORM_2, 0u32);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_00a0,
            crate::ai::process_tasks::player_character_stop_vanity_mode(e, crate::word_as(this))
        );
        engine_core::typed_call!(super::FAMILY, 0x0095_0010, super::records::set_player_character_b_chargen(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(RECORD))
        );
        let progress = e.mem.u32(player + FIELD_210);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_61b0,
            crate::magic::active_effect::fn_008061b0(
                e,
                crate::word_as(progress),
                crate::word_as(this)
            )
        );
        if ((flags & MASK) != 0) && (e.mem.u32(player + FIELD_690) != 0) {
            let animation = e.mem.u32(player + FIELD_690);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_a920,
                crate::animation::save_game::fn_0049a920(
                    e,
                    crate::word_as(animation),
                    crate::word_as(this)
                )
            );
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_1d10,
            crate::save::manager::fn_00851d10(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0096_1280,
            super::methods::playercharacter_release(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(player + FIELD_84C))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(
            e,
            crate::word_as(player + CHARACTER_PROGRESSION),
            crate::word_as(flags)
        )
    );
    e.mem.set_u8(player + FIELD_75D, 1);
}

// Typed from 0095f530
pub fn playercharacter_invoke_uc_controls_disabled(
    e: &mut Engine,
    this: Ptr,
    enable: u8,
    bits: u8,
) {
    const UC_CONTROLS_DISABLED: u32 = 0x680;
    let current = e.mem.u8(this.byte_add(UC_CONTROLS_DISABLED).addr());
    let value = if enable != 0 {
        current | bits
    } else {
        current & (!bits)
    };
    engine_core::typed_call!(super::FAMILY, 0x0095_f590, super::methods::player_character_set_controls_disabled(e, crate::word_as(this), crate::word_as(value)); words this, value);
}

// Typed from 0095f6a0
pub fn playercharacter_query_2(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0096_1280,
        super::methods::playercharacter_release(e, crate::word_as(this))
    ))
    .ptr::<()>()
}

// Typed from 0096a950
pub fn invoke_4(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0096_a930,
        crate::dispatch::forward::forward_20(e, crate::word_as(this))
    );
}

// Typed from 0096af30
pub fn construct_2(e: &mut Engine, this: Ptr, capacity: u32, second_word: u32) -> Ptr {
    const RECORD: u32 = 0x0108_c0d0;
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_afe0,
        super::methods::construct_3(
            e,
            crate::word_as(this),
            crate::word_as(capacity),
            crate::word_as(second_word)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00979e60
pub fn combat_action_get_debug_text(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    _unused_3: u32,
) {
    let name = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9e20,
        crate::ai::actor_state::combat_action_get_name(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(size),
            crate::word_as(name)
        )
    );
}

// Typed from 0097ad10
pub fn combat_action_attack_ranged_construct(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const ATTACK_RANGED_VTABLE: u32 = 0x0108_cb50;
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 5;
    const ARGUMENT_3: u32 = 6;
    const ARGUMENT_4: u32 = 0xb;
    const ARGUMENT_5: u32 = 0xa;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), ATTACK_RANGED_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT),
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
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_4),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_5),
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

// Typed from 0097bbd0
pub fn combatactions_construct(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const RECORD: u32 = 0x0108_cc3c;
    const ARGUMENT: u32 = 0x12;
    const ARGUMENT_2: u32 = 0x11;
    const ARGUMENT_3: u32 = 0xa;
    const RECORD_2: u32 = 0xffff_0018;
    const ARGUMENT_4: u32 = 6;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_3),
            crate::word_as(RECORD_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_bc60,
        crate::dispatch::forward::combatactions_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_4),
            0u32
        )
    );
    this
}

// Typed from 0097bc80
pub fn combat_action_move_check_identical(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    location: u32,
) -> bool {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_bd20,
        crate::ai::process_tasks::combat_action_move_check_location_identical(
            e,
            crate::word_as(controller),
            crate::word_as(location)
        )
    )
}

// Typed from 0097bca0
pub fn combat_action_move_execute(e: &mut Engine, _this: Ptr, controller: u32, word: u32) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_bed0,
        crate::ai::combat_action_move::combat_action_move_start_movement_procedure(
            e,
            crate::word_as(controller),
            crate::word_as(word)
        )
    );
}

// Typed from 0097bfe0
pub fn combatactions_construct_2(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const RECORD: u32 = 0x0108_cc54;
    const ARGUMENT: u32 = 0xa;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 2;
    const ARGUMENT_4: u32 = 0xb;
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_bbd0,
        combatactions_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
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
        0x0097_bc60,
        crate::dispatch::forward::combatactions_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_4),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_bc60,
        crate::dispatch::forward::combatactions_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 0097c170
pub fn combatactions_construct_3(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const RECORD: u32 = 0x0108_cc6c;
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 6;
    const ARGUMENT_4: u32 = 5;
    const ARGUMENT_5: u32 = 0x11;
    const ARGUMENT_6: u32 = 0xf;
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_ad10,
        combat_action_attack_ranged_construct(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c260,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_3(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c260,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_3(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c240,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_2(
            e,
            crate::word_as(this),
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
            crate::word_as(ARGUMENT_5)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_6),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_bc60,
        crate::dispatch::forward::combatactions_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    this
}

// Typed from 0097c3a0
pub fn combatactions_construct_4(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const RECORD: u32 = 0x0108_cc84;
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 0x12;
    const ARGUMENT_3: u32 = 6;
    const ARGUMENT_4: u32 = 5;
    const ARGUMENT_5: u32 = 0x11;
    const ARGUMENT_6: u32 = 0xf;
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_b0b0,
        super::lifecycle::combatactions_construct_2(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c260,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_3(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c260,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_3(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c240,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_2(
            e,
            crate::word_as(this),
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
            crate::word_as(ARGUMENT_5)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_6),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_bc60,
        crate::dispatch::forward::combatactions_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    this
}

// Typed from 0097c490
pub fn combat_action_move_and_attack_ranged_can_execute(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    world_state: u32,
    default_value: u32,
) -> bool {
    if !e
        .call(
            0x0097_9e90,
            &args![this, controller, world_state, default_value],
        )
        .bool()
    {
        return false;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_beb0,
        super::components::combatactions_test_find_combat_location(
            e,
            crate::word_as(controller),
            crate::word_as(world_state),
            crate::word_as(default_value)
        )
    )
}

// Typed from 0097c560
pub fn combatactions_construct_5(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const RECORD: u32 = 0x0108_cc9c;
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 6;
    const ARGUMENT_3: u32 = 5;
    const ARGUMENT_4: u32 = 0x12;
    const ARGUMENT_5: u32 = 0x11;
    const ARGUMENT_6: u32 = 0xf;
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_b620,
        super::lifecycle::combatactions_construct_6(e, crate::word_as(this), crate::word_as(kind))
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c260,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_3(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c070,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_c240,
        crate::dispatch::forward::combatactions_forward_to_member_list_remove_2(
            e,
            crate::word_as(this),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_4),
            crate::word_as(ARGUMENT_5)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_ade0,
        crate::dispatch::forward::forward_to_member_list_add_2(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_6),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_bc60,
        crate::dispatch::forward::combatactions_forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    this
}

// Typed from 0097d990
pub fn combatcontroller_invoke_p_combat_state(e: &mut Engine, this: Ptr) {
    const P_COMBAT_STATE: u32 = 0x9c;
    const P_ATTACKER: u32 = 0xbc;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_f390,
        crate::ai::process_tasks::combatcontroller_update_p_current_weapon(e, crate::word_as(this))
    );
    let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_7c30,
        crate::ai::combat_procedures::combatstate_update_b_has_hand_to_hand_equip(
            e,
            crate::word_as(state)
        )
    );
    let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, crate::word_as(attacker))
    ))
    .u32()
        == 0
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_d9d0,
            crate::ai::process_actions::combat_controller_calculate_attacker_info(
                e,
                crate::word_as(this)
            )
        );
    }
}

// Typed from 0097f200
pub fn call_member_offset(e: &mut Engine, this: Ptr) {
    const FIELD_B4: u32 = 0xb4;
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_f220,
        super::methods::set_float_minus_one(e, crate::word_as(this.byte_add(FIELD_B4)))
    );
}

// Typed from 00980250
pub fn combatcontroller_invoke_in_order(e: &mut Engine, this: Ptr) {
    e.call(0x0098_0110, &args![this, Ptr::<()>::NULL]);
    e.call(0x0098_01b0, &args![this, Ptr::<()>::NULL]);
}

// Typed from 00980470
pub fn combatcontroller_test_p_action_procedure(e: &mut Engine, this: Ptr) -> bool {
    const P_ACTION_PROCEDURE: u32 = 0x84;
    const P_MOVEMENT_PROCEDURE: u32 = 0x88;
    let action = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTION_PROCEDURE).addr()));
    if (!action.is_null())
        && engine_core::typed_call!(
            super::FAMILY,
            0x0097_e310,
            super::methods::combatcontroller_get_step(e, crate::word_as(action))
        )
    {
        return true;
    }
    let movement = Ptr::<()>::new(e.mem.u32(this.byte_add(P_MOVEMENT_PROCEDURE).addr()));
    if (!movement.is_null())
        && engine_core::typed_call!(
            super::FAMILY,
            0x0097_e310,
            super::methods::combatcontroller_get_step(e, crate::word_as(movement))
        )
    {
        return true;
    }
    false
}

// Typed from 00980790
pub fn combatcontroller_release(e: &mut Engine, this: Ptr) {
    const P_COMBAT_STATE: u32 = 0x9c;
    let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_07b0,
        super::lifecycle::combatcontroller_unreserve_cover_location(e, crate::word_as(state))
    );
}

// Typed from 00981660
pub fn combat_controller_clear_move_mode(e: &mut Engine, this: Ptr) {
    const I_MOVE_MODE: u32 = 0xc8;
    e.mem.set_u32(this.byte_add(I_MOVE_MODE).addr(), 0);
    let mode = e.mem.u32(this.byte_add(I_MOVE_MODE).addr());
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_15f0,
        crate::ai::process_tasks::combatcontroller_update_b_force_sneak(
            e,
            crate::word_as(this),
            crate::word_as(mode)
        )
    );
}

// Typed from 00981940
pub fn combat_plan_contains_action(e: &mut Engine, this: Ptr, action: u32) -> bool {
    const STEP: u32 = 0xa0;
    let steps = e.mem.u32(this.addr().wrapping_add(STEP));
    if steps == 0 {
        return false;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_4860,
        crate::ai::combat_behavior::combatplan_test_step_action(
            e,
            crate::word_as(Ptr::<()>::new(steps)),
            crate::word_as(action)
        )
    ))
    .bool()
}

// Typed from 00981970
pub fn combat_controller_is_switching_weapons(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 5;
    !engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_0400,
        crate::ai::process_actions::combat_controller_get_background_procedure(
            e,
            crate::word_as(this),
            ARGUMENT_2
        )
    )
    .is_null()
}

// Typed from 00982310
pub fn combatcontroller_invoke_in_order_2(e: &mut Engine, this: Ptr, value: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_ace0,
        super::lifecycle::combat_procedure_use_combat_item_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_f390,
        crate::ai::process_tasks::combatcontroller_update_p_current_weapon(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_f3f0,
        super::methods::combatcontroller_update_after_target_change(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_d9d0,
        crate::ai::process_actions::combat_controller_calculate_attacker_info(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_ff60,
        crate::ai::combat_behavior::combat_controller_determine_power_attack_deltas(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00982d10
pub fn combatcovermap_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xe8;
    let pointer = this.addr() + FIELD_18;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, pointer)
    )) != 0
    {
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, pointer)
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(object))
        ) != 0
        {
            if !engine_core::typed_call!(
                super::FAMILY,
                0x008c_7aa0,
                super::actor_update::thread_is_special(e)
            ) {
                let object = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, pointer)
                );
                let owner = engine_core::typed_call!(
                    super::FAMILY,
                    0x0096_11e0,
                    super::actor_frame::word_at_18(e, crate::word_as(object))
                );
                let object = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, pointer)
                );
                e.vcall(owner, SLOT, &args![object]);
            } else {
                let object = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, pointer)
                );
                let queue = engine_core::typed_call!(
                    super::FAMILY,
                    0x0045_37b0,
                    super::actor_update::current_object(e)
                );
                engine_core::typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ac60,
                    crate::task_queue::interface::fn_0087ac60(
                        e,
                        crate::word_as(queue),
                        crate::word_as(object)
                    )
                );
            }
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(pointer))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3700,
        super::lifecycle::bs_simple_array_destruct_4(e, crate::word_as(this))
    );
}

// Typed from 00983380
pub fn combatcovermap_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_15: u32 = 0x15;
    const FIELD_16: u32 = 0x16;
    const FIELD_18: u32 = 0x18;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_36d0,
        super::lifecycle::combatcovermap_construct(e, crate::word_as(this))
    );
    let base = this.addr();
    e.mem.set_u32(base + FIELD_10, 0);
    e.mem.set_u8(base + FIELD_14, 0);
    e.mem.set_u8(base + FIELD_15, 0);
    e.mem.set_u8(base + FIELD_16, 0);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_18),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 00983670
pub fn ni_t_map_base_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_TMAP_VTABLE: u32 = 0x0108_d104;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_37b0,
        super::methods::combatcovermap_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), NI_TMAP_VTABLE);
    this
}

// Typed from 00983820
pub fn ni_t_map_base_destruct_3(e: &mut Engine, this: Ptr) {
    const NI_TMAP_VTABLE: u32 = 0x0108_d104;
    e.mem.set_u32(this.addr(), NI_TMAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3880,
        super::lifecycle::combatcovermap_destruct(e, crate::word_as(this))
    );
}

// Typed from 00983970
pub fn combat_dialogue_manager_start_dialogue(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    dialogue_type: u32,
    subtype: u32,
    flag: u8,
) -> bool {
    let word = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller))
    );
    let actor = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    );
    engine_core::typed_call!(super::FAMILY,0x0098_39b0,super::dialogue::start_line(e,crate::word_as(this),crate::word_as(actor),crate::word_as(word),crate::word_as(dialogue_type),crate::word_as(subtype),crate::word_as(flag),crate::word_as(controller)); words this, actor, word, dialogue_type, subtype, flag, controller)
}

// Typed from 009865b0
pub fn combat_group_is_target(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65d0,
        combat_target_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>()
    .is_null()
}

// Typed from 009865d0
pub fn combat_target_query(e: &mut Engine, this: Ptr, actor: Ptr) -> Ptr {
    let form_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, actor)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_6610,
        super::combat_roster::target_by_form_id(e, crate::word_as(this), form_id)
    )
    .cast()
}

// Typed from 009865f0
pub fn combat_member_query(e: &mut Engine, this: Ptr, actor: Ptr) -> Ptr {
    let form_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, actor)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_6670,
        super::combat_roster::member_by_form_id(e, crate::word_as(this), form_id)
    )
    .cast()
}

// Typed from 00986a80
pub fn combat_group_is_member(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65f0,
        combat_member_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>()
    .is_null()
}

// Typed from 009874b0
pub fn combat_group_increment_attacker_count(e: &mut Engine, this: Ptr, actor: Ptr) {
    const S_ATTACKER_COUNT: u32 = 0x4a;
    let target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65d0,
        combat_target_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>();
    if !target.is_null() {
        let count = e.mem.u16(target.byte_add(S_ATTACKER_COUNT).addr());
        e.mem.set_u16(
            target.byte_add(S_ATTACKER_COUNT).addr(),
            count.wrapping_add(1),
        );
    }
}

// Typed from 009874f0
pub fn combatgroup_update_s_attacker_count(e: &mut Engine, this: Ptr, actor: Ptr) {
    const S_ATTACKER_COUNT: u32 = 0x4a;
    let target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65d0,
        combat_target_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>();
    if !target.is_null() {
        let count = e.mem.u16(target.byte_add(S_ATTACKER_COUNT).addr());
        e.mem.set_u16(
            target.byte_add(S_ATTACKER_COUNT).addr(),
            count.wrapping_sub(1),
        );
    }
}

// Typed from 00989090
pub fn combatgroup_initialize(e: &mut Engine, this: Ptr, result: Ptr, actor: Ptr) -> Ptr {
    const MAX_FLOAT: u32 = 0x0108_d540;
    const F_LAST_DETECTED_TIME_STAMP: u32 = 0x50;
    let target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65d0,
        combat_target_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>();
    if target.is_null() {
        let lowest = -e.mem.f32(MAX_FLOAT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(result),
                crate::word_as(lowest)
            )
        );
    } else {
        let value = e.mem.u32(target.addr() + F_LAST_DETECTED_TIME_STAMP);
        e.mem.set_u32(result.addr(), value);
    }
    result
}

// Typed from 009891a0
pub fn combatgroup_query_c_member_los_count(e: &mut Engine, this: Ptr, actor: Ptr) -> u8 {
    const C_MEMBER_LOS_COUNT: u32 = 0x64;
    let target = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65d0,
        combat_target_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>();
    if target.is_null() {
        0
    } else {
        e.mem.u8(target.byte_add(C_MEMBER_LOS_COUNT).addr())
    }
}

// Typed from 009891d0
pub fn combatgroup_invoke_p_group_strategy(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    const P_GROUP_STRATEGY: u32 = 0x28;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_GROUP_STRATEGY).addr()))).is_null() {
        return;
    }
    let actor = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(first))
    );
    let wanted = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(second))
    );
    if (wanted != 0)
        && (e
            .call(0x0098_a310, &args![this, Ptr::<()>::new(actor)])
            .u32()
            == wanted)
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_a360,
            combatgroup_update_i_group_strategy_assignment(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(actor)),
                0u32
            )
        );
    }
}

// Typed from 0098a310
pub fn combatgroup_query_i_group_strategy_assignment(e: &mut Engine, this: Ptr, actor: Ptr) -> u32 {
    const I_GROUP_STRATEGY_ASSIGNMENT: u32 = 4;
    let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65f0,
        combat_member_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>();
    if member.is_null() {
        0
    } else {
        e.mem
            .u32(member.byte_add(I_GROUP_STRATEGY_ASSIGNMENT).addr())
    }
}

// Typed from 0098a360
pub fn combatgroup_update_i_group_strategy_assignment(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    assignment: u32,
) {
    const I_GROUP_STRATEGY_ASSIGNMENT: u32 = 4;
    let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65f0,
        combat_member_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>();
    if !member.is_null() {
        e.mem.set_u32(
            member.byte_add(I_GROUP_STRATEGY_ASSIGNMENT).addr(),
            assignment,
        );
    }
}

// Typed from 0098c6e0
pub fn combatgroup_update_offset(e: &mut Engine, this: Ptr, reference: u32) {
    const FIELD_9: u32 = 9;
    let door = engine_core::typed_call!(
        super::FAMILY,
        0x0098_c590,
        super::combat_roster::find_search_door(e, crate::word_as(this), reference)
    );
    if !door.is_null() {
        e.mem.set_u8(door.addr() + FIELD_9, 1);
    }
}

// Typed from 0098c710
pub fn combat_group_failed_to_investigate_search_door(e: &mut Engine, this: Ptr, reference: u32) {
    const FIELD_A: u32 = 0xa;
    const FIELD_8: u32 = 8;
    let door = engine_core::typed_call!(
        super::FAMILY,
        0x0098_c590,
        super::combat_roster::find_search_door(e, crate::word_as(this), reference)
    );
    if !door.is_null() {
        e.mem.set_u8(door.addr() + FIELD_A, 0);
        let attempts = (e.mem.u8(door.addr() + FIELD_8)).wrapping_add(1);
        e.mem.set_u8(door.addr() + FIELD_8, attempts);
    }
}

// Typed from 0098c750
pub fn combatgroup_update_offset_2(e: &mut Engine, this: Ptr, reference: u32) {
    const FIELD_A: u32 = 0xa;
    let door = engine_core::typed_call!(
        super::FAMILY,
        0x0098_c590,
        super::combat_roster::find_search_door(e, crate::word_as(this), reference)
    );
    if !door.is_null() {
        e.mem.set_u8(door.addr() + FIELD_A, 1);
    }
}

// Typed from 0098c780
pub fn combat_group_unreserve_search_door(e: &mut Engine, this: Ptr, reference: u32) {
    const FIELD_A: u32 = 0xa;
    let door = engine_core::typed_call!(
        super::FAMILY,
        0x0098_c590,
        super::combat_roster::find_search_door(e, crate::word_as(this), reference)
    );
    if !door.is_null() {
        e.mem.set_u8(door.addr() + FIELD_A, 0);
    }
}

// Typed from 0098de00
pub fn combatgroup_query_p_cluster(e: &mut Engine, this: Ptr, actor: Ptr) -> u32 {
    const P_CLUSTER: u32 = 0x10;
    let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0098_65f0,
        combat_member_query(e, crate::word_as(this), crate::word_as(actor))
    ))
    .ptr::<()>();
    if member.is_null() {
        0
    } else {
        (Ptr::<()>::new(e.mem.u32(member.byte_add(P_CLUSTER).addr()))).addr()
    }
}

// Typed from 0098ed30
pub fn combatgroup_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TARGET_ARRAY_VTABLE: u32 = 0x0108_d6f4;
    e.mem.set_u32(this.addr(), TARGET_ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_fab0,
        super::combat_roster::initialize_targets(e, crate::word_as(this), 0, 0)
    );
    this
}

// Typed from 0098eff0
pub fn combatgroup_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const MEMBER_ARRAY_VTABLE: u32 = 0x0108_d708;
    e.mem.set_u32(this.addr(), MEMBER_ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_fbe0,
        super::combat_roster::initialize_members(e, crate::word_as(this), 0, 0)
    );
    this
}

// Typed from 0098f2a0
pub fn combatgroup_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const SEARCH_LOCATION_ARRAY_VTABLE: u32 = 0x0108_d71c;
    e.mem.set_u32(this.addr(), SEARCH_LOCATION_ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_fd10,
        super::combat_roster::initialize_search_locations(e, crate::word_as(this), 0, 0)
    );
    this
}

// Typed from 0098fa00
pub fn update_offset(e: &mut Engine, this: Ptr, capacity: u32, old_capacity: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT_2: u32 = 0xc;
    let at = this.addr();
    if e.mem.u32(at + FIELD_4) == 0 {
        let buffer = e.vcall(at, SLOT, &args![capacity]).u32();
        e.mem.set_u32(at + FIELD_4, buffer);
        e.mem.set_u32(at + FIELD_C, capacity);
        return;
    }
    if old_capacity == e.mem.u32(at + FIELD_C) {
        let buffer = e.mem.u32(at + FIELD_4);
        let resized = e.vcall(at, SLOT_2, &args![buffer, capacity]).u32();
        e.mem.set_u32(at + FIELD_4, resized);
    } else {
        let buffer = e.vcall(at, SLOT, &args![capacity]).u32();
        let old = e.mem.u32(at + FIELD_4);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_f960,
            crate::ai::run_0098f840::fn_0098f960(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(old),
                crate::word_as(old_capacity)
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(at + FIELD_4, buffer);
    }
}

// Typed from 0098ff80
pub fn combatgroupstrategy_construct(e: &mut Engine, this: Ptr, strategy_type: u32) -> Ptr {
    const VTABLE_FLANK: u32 = 0x0108_d93c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_ffb0,
        super::lifecycle::combatgroupstrategy_construct(
            e,
            crate::word_as(this),
            crate::word_as(strategy_type)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_FLANK);
    this
}

// Typed from 0098ffe0
pub fn combatgroupstrategy_construct_2(e: &mut Engine, this: Ptr, strategy_type: u32) -> Ptr {
    const VTABLE_FALL_BACK: u32 = 0x0108_d95c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_ffb0,
        super::lifecycle::combatgroupstrategy_construct(
            e,
            crate::word_as(this),
            crate::word_as(strategy_type)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_FALL_BACK);
    this
}

// Typed from 00990010
pub fn combatgroupstrategy_construct_3(e: &mut Engine, this: Ptr, strategy_type: u32) -> Ptr {
    const VTABLE_AMBUSH: u32 = 0x0108_d96c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_ffb0,
        super::lifecycle::combatgroupstrategy_construct(
            e,
            crate::word_as(this),
            crate::word_as(strategy_type)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_AMBUSH);
    this
}

// Typed from 00990040
pub fn combatgroupstrategy_construct_4(e: &mut Engine, this: Ptr, strategy_type: u32) -> Ptr {
    const VTABLE_ADVANCE: u32 = 0x0108_d97c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_ffb0,
        super::lifecycle::combatgroupstrategy_construct(
            e,
            crate::word_as(this),
            crate::word_as(strategy_type)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_ADVANCE);
    this
}

// Typed from 00990540
pub fn combatgroupstrategy_query_data_min_detection(e: &mut Engine, this: Ptr) -> i32 {
    const DATA_MIN_DETECTION: u32 = 0xc;
    if (e.mem.u32(this.addr() + DATA_MIN_DETECTION)) == u32::from_ne_bytes(i32::MAX.to_ne_bytes()) {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_05a0,
            super::combat_groups::combatgroupstrategy_update_group_member_actor(
                e,
                crate::word_as(this)
            )
        );
    }
    i32::from_ne_bytes((e.mem.u32(this.addr() + DATA_MIN_DETECTION)).to_ne_bytes())
}

// Typed from 00990570
pub fn combatgroupstrategy_compute_min_max_target_detection(e: &mut Engine, this: Ptr) -> i32 {
    const DATA_MAX_DETECTION: u32 = 0x10;
    if (e.mem.u32(this.addr() + DATA_MAX_DETECTION)) == u32::from_ne_bytes(i32::MIN.to_ne_bytes()) {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_05a0,
            super::combat_groups::combatgroupstrategy_update_group_member_actor(
                e,
                crate::word_as(this)
            )
        );
    }
    i32::from_ne_bytes((e.mem.u32(this.addr() + DATA_MAX_DETECTION)).to_ne_bytes())
}

// Typed from 009908b0
pub fn combat_group_strategy_flank_can_execute(
    e: &mut Engine,
    _this: Ptr,
    group: Ptr,
    data: Ptr,
) -> bool {
    const LIMIT: i32 = 3;
    const TIME_FLANK_FALL_BACK: u32 = 0x0101_8f5c;
    const ARGUMENT: u32 = 2;
    if i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, data)
        ))
        .to_ne_bytes(),
    ) < LIMIT
    {
        return false;
    }
    if (i32::from_ne_bytes(
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(data))
        )
        .to_ne_bytes(),
    )) < 1
    {
        return false;
    }
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(TIME_FLANK_FALL_BACK));
    if !engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_a470,
        crate::ai::combat_procedures::combat_group_check_group_strategy_chosen_time_stamp(
            e,
            crate::word_as(group),
            crate::word_as(ARGUMENT),
            crate::word_as(time)
        )
    ) {
        return false;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0099_0570,
        combatgroupstrategy_compute_min_max_target_detection(e, crate::word_as(data))
    ) <= 0
    {
        return false;
    }
    !engine_core::typed_call!(
        super::FAMILY,
        0x0099_04c0,
        super::methods::combat_group_data_get_members_targets_intersecting(e, crate::word_as(data))
    )
}

// Typed from 00990c40
pub fn combat_group_strategy_ambush_can_execute(
    e: &mut Engine,
    _this: Ptr,
    group: Ptr,
    data: Ptr,
) -> bool {
    const LIMIT: i32 = 2;
    const TIME_AMBUSH_ADVANCE: u32 = 0x0103_4294;
    const ARGUMENT: u32 = 3;
    if i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, data)
        ))
        .to_ne_bytes(),
    ) < LIMIT
    {
        return false;
    }
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(TIME_AMBUSH_ADVANCE));
    if !engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_a470,
        crate::ai::combat_procedures::combat_group_check_group_strategy_chosen_time_stamp(
            e,
            crate::word_as(group),
            crate::word_as(ARGUMENT),
            crate::word_as(time)
        )
    ) {
        return false;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0099_0570,
        combatgroupstrategy_compute_min_max_target_detection(e, crate::word_as(data))
    ) <= 0
    {
        return false;
    }
    !engine_core::typed_call!(
        super::FAMILY,
        0x0099_04c0,
        super::methods::combat_group_data_get_members_targets_intersecting(e, crate::word_as(data))
    )
}

// Typed from 00990ff0
pub fn destruct(e: &mut Engine) {
    const COMBAT_MANAGER: u32 = 0x011f_1958;
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_aa40,
        super::combat_actions::release_actions(e)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_4a90,
        crate::ai::process_tasks::read_global(e)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_00b0,
        super::combat_groups::combatgroupstrategy_read_global(e)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3940,
        super::lifecycle::initialize_globals(e)
    );
    let manager = e.mem.u32(COMBAT_MANAGER);
    if manager != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_1050,
            super::destroy::scalar_deleting_destructor_76(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                1u32
            )
        );
    }
    e.mem.set_u32(COMBAT_MANAGER, 0u32);
}

// Typed from 00991080
pub fn combat_timer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FLOAT_MAX: u32 = 0x0108_d9b0;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const I_NEXT_GROUP_ID: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    engine_core::typed_call!(super::FAMILY, 0x0099_3960, ni_t_array_construct(e, crate::word_as(this), crate::word_as(0u32), crate::word_as(1u32)); words this, 0u32, 1u32);
    let stamp = -engine_core::x87::x87_quiet(e.mem.f32(FLOAT_MAX));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(this.addr() + FIELD_20),
            crate::word_as(stamp)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(this.addr() + FIELD_24))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(this.addr() + FIELD_2C))
    );
    e.mem.set_u32(this.byte_add(I_NEXT_GROUP_ID).addr(), 1);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_38),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_11c0,
        crate::ai::run_00990f20::fn_009911c0(e, crate::word_as(this))
    );
    this
}

// Typed from 00991150
pub fn ni_pointer_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_38: u32 = 0x38;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_1310,
        crate::ai::combat_behavior::destruct(e, crate::word_as(this), crate::word_as(0u8))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + FIELD_38))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_1130,
        crate::dispatch::forward::forward_22(e, crate::word_as(this))
    );
}

// Typed from 009926c0
pub fn combatmanager_invoke(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_2a50,
        crate::ai::combat_decisions::combat_manager_target_localactor(
            e,
            crate::word_as(this),
            crate::word_as(second),
            crate::word_as(first)
        )
    );
}

// Typed from 009926e0
pub fn combatmanager_invoke_2(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_2b00,
        crate::ai::combat_decisions::clear_group_flag(
            e,
            crate::word_as(this),
            crate::word_as(second),
            crate::word_as(first)
        )
    );
}

// Typed from 00992700
pub fn combatmanager_invoke_3(e: &mut Engine, this: Ptr, _unused_1: u32, actor: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_29e0,
        super::combat_groups::combatmanager_invoke_frame_bytes(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    );
}

// Typed from 009928a0
pub fn combatmanager_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x20;
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_28c0,
        super::methods::combatmanager_get_step(e, crate::word_as(this), crate::word_as(ARGUMENT))
    )
}

// Typed from 009928e0
pub fn combatmanager_test_argument_2(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x40;
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_28c0,
        super::methods::combatmanager_get_step(e, crate::word_as(this), crate::word_as(ARGUMENT))
    )
}

// Typed from 00992900
pub fn combatmanager_test_argument_3(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x80;
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_28c0,
        super::methods::combatmanager_get_step(e, crate::word_as(this), crate::word_as(ARGUMENT))
    )
}

// Typed from 00993820
pub fn combatmanager_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const ACTOR_MAP_VTABLE: u32 = 0x0108_db2c;
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_3990,
        super::methods::combatmanager_construct(e, crate::word_as(this), crate::word_as(hash_size))
    );
    e.mem.set_u32(this.addr(), ACTOR_MAP_VTABLE);
    this
}

// Typed from 00993960
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const COMBAT_GROUP_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0108_db54;
    engine_core::typed_call!(super::FAMILY, 0x0099_3cf0, super::methods::combatmanager_construct_2(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem
        .set_u32(this.addr(), COMBAT_GROUP_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 00993b60
pub fn combatmanager_destruct(e: &mut Engine, this: Ptr) {
    const ACTOR_MAP_VTABLE: u32 = 0x0108_db2c;
    e.mem.set_u32(this.addr(), ACTOR_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_3bc0,
        super::lifecycle::combatmanager_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 009950a0
pub fn query(e: &mut Engine, _this: Ptr, node: u32) -> u32 {
    let node = e.mem.u32(node);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_4a90,
        crate::ai::run_009948f0::fn_00994a90(e, crate::word_as(Ptr::<()>::new(node)))
    )
}

// Typed from 009959f0
pub fn combatplanner_construct(
    e: &mut Engine,
    this: Ptr,
    planner: u32,
    plan: u32,
    known: u32,
) -> Ptr {
    const GLOBAL: u32 = 0x011d_ea0c;
    const COMBAT_PLAN_TITLE: u32 = 0x0108_dc00;
    const RECORD: u32 = 0x8000_0000;
    const ARGUMENT: u32 = 0x320;
    const ARGUMENT_2: u32 = 0x258;
    const STEP: u32 = 0x30;
    const STEP_2: u32 = 0x34;
    const STEP_3: u32 = 0x38;
    let object = e.mem.u32(GLOBAL);
    let second = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, object)
    );
    let object = e.mem.u32(GLOBAL);
    let first = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, object)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_61b0,
        crate::forms::components::construct(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            0u32,
            crate::word_as(COMBAT_PLAN_TITLE),
            crate::word_as(RECORD),
            crate::word_as(RECORD),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2)
        )
    );
    let me = this.addr();
    e.mem.set_u32(me.wrapping_add(STEP), planner);
    e.mem.set_u32(me.wrapping_add(STEP_2), plan);
    e.mem.set_u32(me.wrapping_add(STEP_3), known);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0099_5aa0, crate::ai::combat_coordination::display_planner_state(e, crate::word_as(this)); registers this);
    this
}

// Typed from 00996de0
pub fn combat_procedure_get_attacker(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 4;
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    )
}

// Typed from 00996e00
pub fn combat_procedure_get_target(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 4;
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller))
    )
}

// Typed from 00996e20
pub fn combat_procedure_set_move_mode(e: &mut Engine, this: Ptr, mode: u32) {
    const STEP: u32 = 4;
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::typed_call!(crate::ai::FAMILY, 0x0098_1570, crate::ai::combat_coordination::combat_controller_set_move_mode(e, crate::word_as(controller), crate::word_as(mode)); registers controller, mode);
}

// Typed from 00996e40
pub fn combat_procedure_clear_move_mode(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_1660,
        combat_controller_clear_move_mode(e, crate::word_as(controller))
    );
}

// Typed from 00996e60
pub fn combat_procedure_set_look_at_target(e: &mut Engine, this: Ptr, target: Ptr, priority: u8) {
    const STEP: u32 = 4;
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    let index = engine_core::typed_call!(
        super::FAMILY,
        0x0098_1690,
        super::methods::combat_controller_get_look_at_target_index(
            e,
            crate::word_as(controller),
            crate::word_as(this)
        )
    );
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::typed_call!(crate::ai::FAMILY, 0x0098_16d0, crate::ai::combat_coordination::combat_controller_set_look_at_target(e, crate::word_as(controller), crate::word_as(index), crate::word_as(target), crate::word_as(u32::from(priority))); registers controller, index, target, u32::from(priority));
}

// Typed from 00996ea0
pub fn combat_procedure_clear_look_at_target(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    let index = engine_core::typed_call!(
        super::FAMILY,
        0x0098_1690,
        super::methods::combat_controller_get_look_at_target_index(
            e,
            crate::word_as(controller),
            crate::word_as(this)
        )
    );
    let controller = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::typed_call!(super::FAMILY, 0x0098_1720, super::components::combat_controller_clear_look_at_target(e, crate::word_as(controller), crate::word_as(index)); words controller, index);
}

// Typed from 00997ba0
pub fn combatstate_invoke_clear_cover_location(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    if (first == 0) && (second != 0) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_03d0,
            crate::ai::combat_decisions::combat_state_clear_cover_location(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_7bf0,
            combatstate_call_member_cover_search_info(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_0470,
            crate::ai::combat_decisions::combat_state_clear_secondary_cover_location(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_7c10,
            combatstate_call_member_secondary_cover_search_info(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_0680,
            super::lifecycle::combatstate_update_operator_delete(e, crate::word_as(this))
        );
    }
}

// Typed from 00997bf0
pub fn combatstate_call_member_cover_search_info(e: &mut Engine, this: Ptr) {
    const COVER_SEARCH_INFO: u32 = 0xec;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_75c0,
        crate::ai::combat_behavior::combatstate_update_f_radius(
            e,
            crate::word_as(this.byte_add(COVER_SEARCH_INFO))
        )
    );
}

// Typed from 00997c10
pub fn combatstate_call_member_secondary_cover_search_info(e: &mut Engine, this: Ptr) {
    const SECONDARY_COVER_SEARCH_INFO: u32 = 0x128;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_75c0,
        crate::ai::combat_behavior::combatstate_update_f_radius(
            e,
            crate::word_as(this.byte_add(SECONDARY_COVER_SEARCH_INFO))
        )
    );
}

// Typed from 0099a2a0
pub fn combatstate_call_member_fill_bytes(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x18;
    const EMBEDDED_WEAPONS_ARRAY: u32 = 0x24;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT)),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_2)
        )
    );
    let embedded = this.byte_add(EMBEDDED_WEAPONS_ARRAY).addr();
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(embedded), 0u8); words embedded, 0u32);
}

// Typed from 0099a650
pub fn combatstate_invoke_argument(e: &mut Engine, this: Ptr, _unused_1: u32, skip: u8) {
    const ARGUMENT: u32 = 0x214;
    if skip == 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_f220,
            super::methods::set_float_minus_one(
                e,
                crate::word_as(this.addr().wrapping_add(ARGUMENT))
            )
        );
    }
}

// Typed from 0099a780
pub fn combat_state_pre_activate_reference(e: &mut Engine, this: Ptr, reference: u32) {
    const ARGUMENT: u32 = 2;
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    let item = engine_core::typed_call!(
        super::FAMILY,
        0x0097_cfc0,
        super::components::combatactions_get_stride_3(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    if (item != 0) && (e.mem.u32(item) == reference) {
        let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_1380,
            crate::ai::combat_decisions::current_process_package(e, crate::word_as(controller))
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_a420,
        super::combat_decisions::forget_reference(e, crate::word_as(this), reference, 1)
    );
}

// Typed from 0099aa10
pub fn combatstate_invoke_controller_group(e: &mut Engine, this: Ptr, reference: u32, kind: u32) {
    const LIMIT: u32 = 0xf;
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const P_COMBAT_LOCATION: u32 = 0x18c;
    if kind == LIMIT {
        let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
        let group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_b070,
            crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_bd70,
            super::group::visit_search_locations(
                e,
                crate::word_as(group),
                crate::word_as(reference)
            )
        );
    }
    if e.mem.u32(this.byte_add(P_COMBAT_LOCATION).addr()) != 0 {
        let location = e.mem.u32(this.byte_add(P_COMBAT_LOCATION).addr());
        if engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(location))
        ) == kind
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_0680,
                super::lifecycle::combatstate_update_operator_delete(e, crate::word_as(this))
            );
        }
    }
}

// Typed from 009a0370
pub fn combatstate_clear(e: &mut Engine, this: Ptr, cover: u32) {
    const P_COVER_LOCATION: u32 = 0xe4;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_03d0,
        crate::ai::combat_decisions::combat_state_clear_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(0u8)
        )
    );
    e.mem.set_u32(this.byte_add(P_COVER_LOCATION).addr(), cover);
}

// Typed from 009a03a0
pub fn combatstate_clear_2(e: &mut Engine, this: Ptr, cover: u32) {
    const P_SECONDARY_COVER_LOCATION: u32 = 0xe8;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_0470,
        crate::ai::combat_decisions::combat_state_clear_secondary_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(0u8)
        )
    );
    e.mem
        .set_u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr(), cover);
}

// Typed from 009a0650
pub fn combatstate_update_p_combat_location(e: &mut Engine, this: Ptr, location: u32) {
    const P_COMBAT_LOCATION: u32 = 0x18c;
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0680,
        super::lifecycle::combatstate_update_operator_delete(e, crate::word_as(this))
    );
    e.mem
        .set_u32(this.byte_add(P_COMBAT_LOCATION).addr(), location);
}

// Typed from 009a0b00
pub fn combat_state_get_location_target_distance(e: &mut Engine, this: Ptr) -> f32 {
    const P_LOCATION_TARGET: u32 = 0xc4;
    const F_MAX_DISTANCE: u32 = 0x1c;
    if engine_core::typed_call!(
        super::FAMILY,
        0x009a_0a80,
        super::components::combatstate_test_p_combat_controller(e, crate::word_as(this))
    ) {
        engine_core::x87::x87_quiet(
            e.mem.f32(
                ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr())))
                    .byte_add(F_MAX_DISTANCE))
                .addr(),
            ),
        )
    } else {
        engine_core::typed_call!(crate::ai::FAMILY, 0x009a_0b30, crate::ai::combat_coordination::target_location_distances(e, crate::word_as(this)); registers this).f32()
    }
}

// Typed from 009a3430
pub fn bs_simple_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_e07c;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_39f0,
        super::components::combatstate_update_argument(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 009a35c0
pub fn bs_simple_array_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0108_e090;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_3bc0,
        super::components::combatstate_update_argument_2(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 009a40c0
pub fn combat_target_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 5;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_42f0,
        super::lifecycle::bs_simple_array_construct_4(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_10),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 009a4290
pub fn ni_t_map_base_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_TMAP_VTABLE: u32 = 0x0108_e258;
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_43b0,
        super::methods::combattargetmap_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), NI_TMAP_VTABLE);
    this
}

// Typed from 009aa250
pub fn state_matches_kind_and_value(e: &mut Engine, this: Ptr, kind: u32, value: u32) -> bool {
    if kind == e.mem.u32(this.addr()) {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_a280,
            super::methods::get_offset_6(e, crate::word_as(this), crate::word_as(value))
        )
    } else {
        false
    }
}

// Typed from 009aa470
pub fn query_2(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_a4b0,
        super::lifecycle::invoke_fill_bytes(e, crate::word_as(this))
    );
    this
}

// Typed from 009ae4a0
pub fn explosion_query_offset(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_30: u32 = 0x30;
    const FIELD_24: u32 = 0x24;
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_e4d0,
        super::combat_groups::explosion_query_frame_bytes(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4e50,
        crate::scene::unplaced_a_004::scale_vec3_zero_w(
            e,
            crate::word_as(this.addr() + FIELD_30),
            crate::word_as(source.addr() + FIELD_24)
        )
    );
    this
}

// Typed from 009b0cf0
pub fn explosion_invoke_in_order(e: &mut Engine, this: Ptr, impulse: Ptr) {
    let body = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if body != 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_0d30,
            super::methods::explosion_invoke_slot_2(
                e,
                crate::word_as(Ptr::<()>::new(body)),
                crate::word_as(impulse)
            )
        );
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    }
}

// Typed from 009b2cb0
pub fn explosion_initialize(e: &mut Engine, this: Ptr, capacity: u32) -> Ptr {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_99a0,
        crate::env::loadedareabound::fn_006299a0(e, crate::word_as(this))
    );
    let storage = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x009b_2e60,
        super::methods::explosion_query_stride(e, crate::word_as(capacity), 0u32)
    ))
    .ptr::<()>();
    e.mem.set_u32(this.addr(), storage.addr());
    e.mem.set_u32(this.addr() + FIELD_8, capacity | MASK);
    e.mem.set_u32(this.addr() + FIELD_C, storage.addr());
    this
}

// Typed from 009b2e00
pub fn explosion_invoke(e: &mut Engine, records: Ptr, count: i32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_2e90,
        super::combat_groups::explosion_invoke(
            e,
            crate::word_as(records),
            crate::word_as(count),
            crate::word_as(0u8)
        )
    );
}

// Typed from 009b4d90
pub fn hit_data_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const HIT_LOCATION: u32 = 0x38;
    const HIT_DIRECTION: u32 = 0x44;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr().wrapping_add(HIT_LOCATION))
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr().wrapping_add(HIT_DIRECTION))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009b_4dc0,
        crate::ai::combat_procedures::hit_data_clear_data(e, crate::word_as(this))
    );
    this
}

// Typed from 009b5050
pub fn hit_data_initialize_hit_data(e: &mut Engine, hit: Ptr, command: Ptr) {
    const FIELD_C: u32 = 0xc;
    const P_VATS_COMMAND: u32 = 0x54;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x100;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT_2: u32 = 0x148;
    if (hit.is_null() || command.is_null()) || ((e.mem.u32(command.addr() + FIELD_C)) == 0) {
        return;
    }
    e.mem
        .set_u32(hit.byte_add(P_VATS_COMMAND).addr(), command.addr());
    let action = e.mem.u32(command.addr());
    let melee = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_de30,
        crate::forms::actionpoints::action_points_is_melee_attack_action(e, crate::word_as(action))
    ) && ((e.mem.u8(command.addr() + FIELD_4)) != 0);
    let target = e.mem.u32(command.addr() + FIELD_C);
    let character = if e.vcall(target, SLOT, &args![]).bool() {
        e.mem.u32(command.addr() + FIELD_C)
    } else {
        0u32
    };
    let player = e.mem.u32(PLAYER);
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    let item = e.vcall(process, SLOT_2, &args![]).u32();
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009b_5170,
        crate::ai::hitdata::hit_data_initialize_hit_data_ov3(
            e,
            crate::word_as(hit),
            crate::word_as(player),
            crate::word_as(character),
            crate::word_as(item),
            crate::word_as(u32::from(melee))
        )
    );
}

// Typed from 009b5120
pub fn hit_data_initialize_hit_data_ov2(
    e: &mut Engine,
    hit: Ptr,
    aggressor: u32,
    target: u32,
    item: u32,
    power_attack: u32,
    projectile: u32,
) {
    const MASK: u32 = 0xff;
    if projectile != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_5650,
            crate::ai::hitdata::hit_data_initialize_hit_data_ov4(
                e,
                crate::word_as(hit),
                crate::word_as(aggressor),
                crate::word_as(target),
                crate::word_as(item),
                crate::word_as(projectile)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_5170,
            crate::ai::hitdata::hit_data_initialize_hit_data_ov3(
                e,
                crate::word_as(hit),
                crate::word_as(aggressor),
                crate::word_as(target),
                crate::word_as(item),
                crate::word_as(power_attack & MASK)
            )
        );
    }
}

// Typed from 009b7870
pub fn hitdata_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_7940,
        super::lifecycle::hitdata_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8660,
        crate::extra_data::object_templates::fn_00438660(e, crate::word_as(this.addr() + FIELD_10))
    );
    e.mem.set_u32(this.addr() + FIELD_20, 0);
    this
}

// Typed from 009b78e0
pub fn hitdata_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8690,
        crate::extra_data::object_templates::fn_00438690(e, crate::word_as(this.addr() + FIELD_10))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_7970,
        super::lifecycle::bs_simple_array_destruct_12(e, crate::word_as(this))
    );
}

// Typed from 009badc0
pub fn muzzle_flash_destruct(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x14;
    const DESTRUCTOR_TARGET: u32 = 0x011c_3b3c;
    const FIELD_C: u32 = 0xc;
    const SLOT_2: u32 = 0xe8;
    const FIELD_10: u32 = 0x10;
    let object = engine_core::typed_call!(
        super::FAMILY,
        0x009b_aee0,
        super::run_009baee0::object_entry(e, crate::word_as(this))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(object))
    ) != 0
    {
        let value = e.vcall(object, SLOT, &args![]).u32();
        let target = e.mem.u32(DESTRUCTOR_TARGET);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a5e0,
            crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(target), crate::word_as(value))
        );
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_C))
    )) != 0
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_C))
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
                    engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_C))
                );
                let parent = engine_core::typed_call!(
                    super::FAMILY,
                    0x0096_11e0,
                    super::actor_frame::word_at_18(e, crate::word_as(node))
                );
                let node = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_C))
                );
                e.vcall(parent, SLOT_2, &args![node]);
            } else {
                let node = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_C))
                );
                let queue = engine_core::typed_call!(
                    super::FAMILY,
                    0x0045_37b0,
                    super::actor_update::current_object(e)
                );
                engine_core::typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ac60,
                    crate::task_queue::interface::fn_0087ac60(
                        e,
                        crate::word_as(queue),
                        crate::word_as(node)
                    )
                );
            }
        }
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(FIELD_C)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_b850,
        muzzleflash_call_member_shadow_scene_node(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(FIELD_10)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(FIELD_C)))
    );
}

// Typed from 009bb7f0
pub fn muzzleflash_call_member_projectile_light(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const P_PROJECTILE: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_C))
    )) == 0
    {
        return;
    }
    let projectile = Ptr::<()>::new(e.mem.u32(this.byte_add(P_PROJECTILE).addr()));
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3a0,
        crate::forms::fields::read_u32_at_74(e, crate::word_as(projectile))
    ) == 0
    {
        return;
    }
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_C))
    );
    let projectile = Ptr::<()>::new(e.mem.u32(this.byte_add(P_PROJECTILE).addr()));
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3a0,
        crate::forms::fields::read_u32_at_74(e, crate::word_as(projectile))
    );
    let light = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_d810,
        crate::forms::lights::generate(e, Ptr::new(form), 0u32, node, true)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(FIELD_10)),
            crate::word_as(light)
        )
    );
}

// Typed from 009bb850
pub fn muzzleflash_call_member_shadow_scene_node(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_10))
    )) == 0
    {
        return;
    }
    let light = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_10))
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
            crate::word_as(this.byte_add(FIELD_10)),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 009c8a90
pub fn vats_quit_vats_playback_ov2(e: &mut Engine, this: Ptr, weapon: u32, extra: u32) {
    const P_UN_EQUIP_WEAPON: u32 = 0x40;
    const P_UN_EQUIP_EXTRA: u32 = 0x44;
    e.mem.set_u32(
        this.byte_add(P_UN_EQUIP_WEAPON).addr(),
        (Ptr::<()>::new(weapon)).addr(),
    );
    e.mem.set_u32(
        this.byte_add(P_UN_EQUIP_EXTRA).addr(),
        (Ptr::<()>::new(extra)).addr(),
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_8950,
        crate::ai::vats::vats_quit_vats_playback(
            e,
            crate::word_as(this),
            crate::word_as(1u8),
            crate::word_as(1u8)
        )
    );
}

// Typed from 009ca5f0
pub fn combat_procedure_activate_object_construct(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    form: u32,
) -> Ptr {
    const ACTIVATE_OBJECT_VTABLE: u32 = 0x0109_082c;
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0x14;
    const STEP_3: u32 = 0x18;
    let me = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        super::lifecycle::combat_procedure_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(me, ACTIVATE_OBJECT_VTABLE);
    e.mem.set_u32(me.wrapping_add(STEP), reference.addr());
    e.mem.set_u32(me.wrapping_add(STEP_2), form);
    e.mem.set_u8(me.wrapping_add(STEP_3), 0);
    let reference = e.mem.u32(me.wrapping_add(STEP));
    if reference != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8); words reference, 1u32);
    }
    this
}

// Typed from 009cab00
pub fn combat_procedure_activate_object_clear_reference_pointers(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
) {
    const STEP: u32 = 0x10;
    const CLEARED_REFERENCE_TEXT: u32 = 0x0109_08e4;
    if e.mem.u32(this.addr().wrapping_add(STEP)) == reference.addr() {
        e.mem.set_u32(this.addr().wrapping_add(STEP), 0);
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_aac0,
            super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                e,
                crate::word_as(this),
                crate::word_as(CLEARED_REFERENCE_TEXT)
            )
        );
    }
}

// Typed from 009cce70
pub fn start_attack(e: &mut Engine, this: Ptr, attack: u32, _unused_2: u32) {
    const LIMIT: u32 = 0xff;
    const E_CURRENT_ATTACK: u32 = 0x1c;
    if (attack == LIMIT)
        || (engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(this))
        ) == 0)
    {
        return;
    }
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        combat_procedure_get_attacker(e, crate::word_as(this))
    );
    if engine_core::typed_call!(
        super::FAMILY,
        0x0089_35f0,
        super::actor_p3::actor_queue_attack(e, crate::word_as(attacker), crate::word_as(attack))
    ) {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_f6d0,
            super::lifecycle::combatprocedureattackmelee_initialize_e_combat_state(
                e,
                crate::word_as(this),
                0u32
            )
        );
        e.mem
            .set_u32(this.byte_add(E_CURRENT_ATTACK).addr(), attack);
    }
}

// Typed from 009cced0
pub fn handle_attack(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1e4;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 3;
    const LIMIT: u32 = 3;
    const P_COMBAT_CONTROLLER: u32 = 4;
    let t = this.addr();
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(t))
    ) != 0
    {
        return;
    }
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        combat_procedure_get_attacker(e, crate::word_as(t))
    );
    let _target = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e00,
        combat_procedure_get_target(e, crate::word_as(t))
    );
    let animation = e.vcall(attacker, SLOT, &args![]).u32();
    let group = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_01b0,
        crate::extra_data::objects::sequence_word(
            e,
            crate::word_as(animation),
            crate::word_as(ARGUMENT)
        )
    );
    if !engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2540, crate::animation::anim_group::is_attack(e, crate::word_as(u32::from(group))); words u32::from(group))
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_f6d0,
            super::lifecycle::combatprocedureattackmelee_initialize_e_combat_state(
                e,
                crate::word_as(this),
                crate::word_as(ARGUMENT_2)
            )
        );
        return;
    }
    let animation = e.vcall(attacker, SLOT, &args![]).u32();
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_f490,
        crate::interface::interface_manager::fn_0070f490(
            e,
            crate::word_as(animation),
            crate::word_as(ARGUMENT)
        )
    ) == LIMIT
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_f6d0,
            super::lifecycle::combatprocedureattackmelee_initialize_e_combat_state(
                e,
                crate::word_as(this),
                crate::word_as(ARGUMENT_2)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_c510,
            super::melee::decide_combat(e, this)
        );
    }
    let controller = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
    let weapon = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_31c0,
        crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(controller))
    );
    if weapon != 0 {
        let group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_f5f0,
            crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
        );
        if engine_core::typed_call!(crate::animation::FAMILY, 0x005f_25d0, crate::animation::anim_group::category_9(e, crate::word_as(group)); words group)
        {
            let group = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_f5f0,
                crate::forms::unplaced_a_005::weapons::byte_at_11d(e, crate::word_as(weapon))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0089_35f0,
                super::actor_p3::actor_queue_attack(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(group)
                )
            );
        }
    }
}

// Typed from 009cd3d0
pub fn combatprocedureattackmelee_invoke_word_at_14(e: &mut Engine, this: Ptr) {
    const LIMIT: u32 = 2;
    const MELEE_TIMER: u32 = 0x20;
    const ARGUMENT: u32 = 3;
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(this))
    ) != LIMIT
    {
        return;
    }
    let timer = this.addr() + MELEE_TIMER;
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))
    ) {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_f6d0,
            super::lifecycle::combatprocedureattackmelee_initialize_e_combat_state(
                e,
                crate::word_as(this),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 009cd410
pub fn combatprocedureattackmelee_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_f660,
        combatprocedureattackmelee_update_empty_hook(e, crate::word_as(this), 0u32)
    );
}

// Typed from 009ce190
pub fn combatprocedureattackmelee_invoke_set_move_mode(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT: u32 = 3;
    const THREE_FLOAT: u32 = 0x0101_7718;
    const MANEUVER_TIMER: u32 = 0x28;
    let t = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_f660,
        combatprocedureattackmelee_update_empty_hook(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e20,
        combat_procedure_set_move_mode(e, crate::word_as(t), crate::word_as(ARGUMENT))
    );
    let three = engine_core::x87::x87_quiet_bits(e.mem.u32(THREE_FLOAT));
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(t + MANEUVER_TIMER),
            crate::word_as(three)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_e1d0,
        super::melee::update_advance(e, this)
    );
}

// Typed from 009cf660
pub fn combatprocedureattackmelee_update_empty_hook(e: &mut Engine, this: Ptr, state: u32) {
    const E_MANEUVER_STATE: u32 = 0x10;
    const LIMIT: u32 = 4;
    const P_COMBAT_CONTROLLER: u32 = 4;
    let current = e.mem.u32(this.byte_add(E_MANEUVER_STATE).addr());
    if current != state {
        if ((state == 0) && (current == LIMIT))
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009c_fd70,
                crate::ai::combat_procedures::is_target_moving_away(e, crate::word_as(this))
            )
        {
            return;
        }
        if (state == LIMIT) || (e.mem.u32(this.byte_add(E_MANEUVER_STATE).addr()) == LIMIT) {
            let controller =
                (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(controller))
            );
        }
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_fc00,
            combatprocedureattackmelee_invoke_get_attacker(e, crate::word_as(this))
        );
    }
    e.mem.set_u32(this.byte_add(E_MANEUVER_STATE).addr(), state);
}

// Typed from 009cfbd0
pub fn combatprocedureattackmelee_test_movement_restrictions(
    e: &mut Engine,
    this: Ptr,
    moves: u16,
) -> bool {
    const MOVEMENT_RESTRICTIONS: u32 = 0x64;
    engine_core::typed_call!(super::FAMILY, 0x009c_dde0, super::records::get_combat_movement_restrictions_s_restricted_moves(e, crate::word_as(Ptr::<()>::new(this.addr() + MOVEMENT_RESTRICTIONS)), crate::word_as(moves)); words Ptr::<()>::new(this.addr() + MOVEMENT_RESTRICTIONS), moves)
}

// Typed from 009cfc00
pub fn combatprocedureattackmelee_invoke_get_attacker(e: &mut Engine, this: Ptr) {
    const MOVEMENT_RESTRICTIONS: u32 = 0x64;
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        combat_procedure_get_attacker(e, crate::word_as(this))
    );
    if !engine_core::typed_call!(
        super::FAMILY,
        0x008b_3bd0,
        super::actor_update::is_pathing(e, crate::word_as(attacker))
    ) {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_fc40,
            super::records::set_combat_movement_restrictions_b_reset(
                e,
                crate::word_as(Ptr::<()>::new(this.addr() + MOVEMENT_RESTRICTIONS)),
                1u32
            )
        );
    }
}

// Typed from 009cfc60
pub fn stop_moving(e: &mut Engine, this: Ptr) {
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        combat_procedure_get_attacker(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3a50,
        super::actor_pathing::clear_forced_move_mode(e, crate::word_as(attacker))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(attacker))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_fc90,
        crate::ai::combat_behavior::check_movement_restrictions_distance(e, crate::word_as(this))
    );
}

// Typed from 009d09a0
pub fn shutdown(e: &mut Engine, this: Ptr) {
    const P_COMBAT_CONTROLLER: u32 = 4;
    let _attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        combat_procedure_get_attacker(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6ea0,
        combat_procedure_clear_look_at_target(e, crate::word_as(this))
    );
    let controller = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
    engine_core::typed_call!(super::FAMILY, 0x009d_0a10, super::fields::combatprocedureattackranged_write_u8_at_142(e, crate::word_as(controller), crate::word_as(0u8)); words controller, 0u8);
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_1c30,
        stop_firing(e, crate::word_as(this))
    );
    let controller = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
    engine_core::typed_call!(super::FAMILY, 0x009d_09f0, super::fields::combatprocedureattackranged_write_u8_at_c6(e, crate::word_as(controller), crate::word_as(u8::MAX)); words controller, u8::MAX);
}

// Typed from 009d1bc0
pub fn combatprocedureattackranged_invoke_controller_actor(
    e: &mut Engine,
    this: Ptr,
    automatic: u8,
) {
    const P_COMBAT_CONTROLLER: u32 = 4;
    const SLOT: u32 = 0x6e0;
    const SLOT_2: u32 = 0x434;
    const FIRING_TIMER: u32 = 0x28;
    let controller = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
    let actor = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    );
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    e.vcall(object, SLOT, &args![u32::from(automatic)]);
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    e.vcall(object, SLOT_2, &args![1u32]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0091_0b10,
        crate::forms::entry_conditions::tes_weight_form_initialize_data_component(
            e,
            crate::word_as(this.addr() + FIRING_TIMER)
        )
    );
}

// Typed from 009d1c30
pub fn stop_firing(e: &mut Engine, this: Ptr) {
    const P_COMBAT_CONTROLLER: u32 = 4;
    const SLOT: u32 = 0x6e0;
    const SLOT_2: u32 = 0x434;
    const FIRING_TIMER: u32 = 0x28;
    let controller = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
    let actor = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    );
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    e.vcall(object, SLOT, &args![0u32]);
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    e.vcall(object, SLOT_2, &args![0u32]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0091_0b10,
        crate::forms::entry_conditions::tes_weight_form_initialize_data_component(
            e,
            crate::word_as(this.addr() + FIRING_TIMER)
        )
    );
}

// Typed from 009d2570
pub fn shutdown_2(e: &mut Engine, this: Ptr) {
    const P_COMBAT_CONTROLLER: u32 = 4;
    let controller = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
    let actor = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(actor))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e40,
        combat_procedure_clear_move_mode(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6ea0,
        combat_procedure_clear_look_at_target(e, crate::word_as(this))
    );
}

// Typed from 009d3b00
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_3b30,
        super::lifecycle::combatprocedureengagetarget_destruct(e, crate::word_as(this))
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

// Typed from 009d60f0
pub fn scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_6120,
        super::lifecycle::combatprocedurehidefromtarget_destruct(e, crate::word_as(this))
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

// Typed from 009d6b70
pub fn scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_6ba0,
        super::lifecycle::combatproceduremove_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this.addr()))
        );
    }
    this
}

// Typed from 009e3970
pub fn detailedactorpathhandler_get_offset(e: &mut Engine, controller: Ptr) -> f32 {
    const FIELD_560: u32 = 0x560;
    engine_core::x87::x87_quiet(e.mem.f32(controller.addr() + FIELD_560))
}

// Typed from 009e9950
pub fn detailedactorpathhandler_construct(e: &mut Engine, array: Ptr) -> Ptr {
    const AVOID_ARRAY_VTABLE: u32 = 0x0109_2640;
    e.mem.set_u32(array.addr(), AVOID_ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_9b20,
        super::methods::detailedactorpathhandler_update_avoid_data_construct_range(
            e,
            crate::word_as(array),
            0u32,
            0u32
        )
    );
    array
}

// Typed from 009e9a20
pub fn bs_simple_array_actor_avoidance_data_scalar_deleting_destructor(
    e: &mut Engine,
    array: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_9980,
        super::lifecycle::detailedactorpathhandler_destruct(e, crate::word_as(array))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(array))
        );
    }
    array
}

// Typed from 009e9dc0
pub fn player_mover_set_move_mode_preference(e: &mut Engine, this: Ptr, mode: u32) {
    engine_core::typed_call!(super::FAMILY, 0x009e_a360, super::methods::playermover_clear_move_mode(e, crate::word_as(this), crate::word_as(mode), true); words this, mode, true);
}

// Typed from 009e9de0
pub fn player_mover_clear_move_mode(e: &mut Engine, this: Ptr, mode: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_a3b0,
        super::methods::playermover_clear_move_mode_2(
            e,
            crate::word_as(this),
            crate::word_as(mode)
        )
    );
}

// Typed from 009ea7c0
pub fn virtual_actor_path_handler_destruct(e: &mut Engine, this: Ptr) {
    const VIRTUAL_ACTOR_PATH_HANDLER_VTABLE: u32 = 0x0109_29fc;
    e.mem
        .set_u32(this.addr(), VIRTUAL_ACTOR_PATH_HANDLER_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_b040,
        super::lifecycle::virtual_actor_path_handler_clear_movement(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_fed0,
        super::lifecycle::actor_path_handler_destruct(e, crate::word_as(this))
    );
}

// Typed from 009ee040
pub fn dialogue_package_get_actor_started_conversation(e: &mut Engine, this: Ptr) -> Ptr {
    const ACTOR: u32 = 0xb0;
    Ptr::<()>::new(e.mem.u32(this.addr().wrapping_add(ACTOR)))
}

// Typed from 009ef510
pub fn dialoguepackage_get_actor_head_track(e: &mut Engine, this: Ptr) -> u8 {
    const ACTOR_HEAD_TRACK: u32 = 0xbc;
    e.mem.u8(this.addr().wrapping_add(ACTOR_HEAD_TRACK))
}

// Typed from 009ef530
pub fn dialoguepackage_invoke_talking_actor(e: &mut Engine, this: Ptr) {
    const TALKING_ACTOR: u32 = 0x94;
    let talking = e.mem.u32(this.addr().wrapping_add(TALKING_ACTOR));
    if talking != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0093_4250,
            super::mobile_object_dialogue::stop_current_dialogue(e, crate::word_as(talking))
        );
    }
}

// Typed from 009f09b0
pub fn escort_actor_package_data_destruct(e: &mut Engine, this: Ptr) {
    const ESCORT_ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0109_3188;
    const FIELD_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), ESCORT_ACTOR_PACKAGE_DATA_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr() + FIELD_10))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + FIELD_10))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d970,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 009f0b70
pub fn escort_actor_package_data_handle_deleted_reference(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
) {
    const SLOT: u32 = 0x100;
    if e.vcall(reference.addr(), SLOT, &args![]).bool() {
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_0a60,
            super::combat_groups::escortpackage_update_list_remove(
                e,
                crate::word_as(this),
                crate::word_as(reference)
            )
        );
    }
}

// Typed from 009f10c0
pub fn flee_package_destruct(e: &mut Engine, this: Ptr) {
    const FLEE_PACKAGE_VTABLE: u32 = 0x0109_31e4;
    const AVOID_LIST: u32 = 0x98;
    e.mem.set_u32(this.addr(), FLEE_PACKAGE_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(
            e,
            crate::word_as(this.addr().wrapping_add(AVOID_LIST))
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(
            e,
            crate::word_as(this.addr().wrapping_add(AVOID_LIST))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 009f1140
pub fn flee_package_find_teleport_door(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    actor: u32,
) -> bool {
    const EVALUATE_POINT: u32 = 0x80;
    const DOOR_SEARCH_ACTOR: u32 = 0x011f_2f1c;
    const GLOBAL: u32 = 0x0104_fabc;
    const SLOT: u32 = 0x1f4;
    const GLOBAL_2: u32 = 0x011c_3f2c;
    const ARGUMENT: u32 = 0x009f_1600;
    const DOOR_FOUND: u32 = 0x011f_2f10;
    const TELEPORT_DOOR: u32 = 0xa0;
    if e.mem.u8(this.addr().wrapping_add(EVALUATE_POINT)) == 0 {
        return false;
    }
    if actor == 0 {
        return false;
    }
    e.mem.set_u32(DOOR_SEARCH_ACTOR, actor);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_53d0,
        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference))
    ) {
        let radius = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
        let near = e.vcall(reference, SLOT, &args![]).u32();
        let radius_near = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
        let point = e.vcall(reference, SLOT, &args![]).u32();
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        let handler = e.mem.u32(GLOBAL_2);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_f280,
            crate::forms::components::tes_data_handler_enum_references_close_to_point(
                e,
                crate::word_as(handler),
                crate::word_as(cell),
                crate::word_as(point),
                crate::word_as(radius_near),
                crate::word_as(near),
                crate::word_as(radius),
                crate::word_as(ARGUMENT),
                crate::word_as(reference)
            )
        );
    }
    let door = e.mem.u32(DOOR_FOUND);
    e.mem.set_u32(this.addr().wrapping_add(TELEPORT_DOOR), door);
    e.mem.set_u32(DOOR_SEARCH_ACTOR, 0u32);
    e.mem.set_u32(DOOR_FOUND, 0u32);
    e.mem.u32(this.addr().wrapping_add(TELEPORT_DOOR)) != 0
}

// Typed from 009f2a70
pub fn actor_package_data_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0109_3418;
    const GLOBAL: u32 = 0x011c_3f2c;
    const REFERENCES: u32 = 0x1c;
    const E_STATE: u32 = 4;
    const VALUE: u32 = 4;
    const P_ACTOR: u32 = 0x10;
    const P_PACKAGE: u32 = 0x14;
    const P_PACKAGE_DATA: u32 = 0x18;
    e.mem.set_u32(this.addr(), RECORD);
    let data_handler = e.mem.u32(GLOBAL);
    if !(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
    ) != 0)
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_2b30,
            super::components::patrolpackage_release(e, crate::word_as(this))
        );
    }
    engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(this.addr().wrapping_add(REFERENCES)), 0u32, 1u8); words this.addr().wrapping_add(REFERENCES), 0u32, 1u32);
    e.mem.set_u32(this.byte_add(E_STATE).addr(), VALUE);
    e.mem.set_u32(this.byte_add(P_ACTOR).addr(), 0);
    e.mem.set_u32(this.byte_add(P_PACKAGE).addr(), 0);
    e.mem.set_u32(this.byte_add(P_PACKAGE_DATA).addr(), 0);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_04f0,
        crate::scripts::operations::bs_simple_array_destruct(
            e,
            crate::word_as(this.addr().wrapping_add(REFERENCES))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d970,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 009f2ba0
pub fn patrol_actor_package_data_init(e: &mut Engine, this: Ptr, actor: u32, package: u32) -> u8 {
    const P_ACTOR: u32 = 0x10;
    const P_PACKAGE: u32 = 0x14;
    const P_PACKAGE_DATA: u32 = 0x18;
    const I_CURRENT_REFERENCE: u32 = 0x34;
    const B_PATROL_DIRECTION: u32 = 0xc;
    const I_LOOP_AROUND_INDEX: u32 = 0x30;
    const SLOT: u32 = 0x1f4;
    e.mem.set_u32(this.byte_add(P_ACTOR).addr(), actor);
    e.mem.set_u32(this.byte_add(P_PACKAGE).addr(), package);
    let data = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_5920,
        crate::forms::package::patrol_data(e, crate::word_as(package))
    );
    e.mem.set_u32(this.byte_add(P_PACKAGE_DATA).addr(), data);
    e.mem.set_u32(this.byte_add(I_CURRENT_REFERENCE).addr(), 0);
    e.mem.set_u8(this.byte_add(B_PATROL_DIRECTION).addr(), 1);
    e.mem.set_u32(this.byte_add(I_LOOP_AROUND_INDEX).addr(), 0);
    let built = engine_core::typed_call!(
        super::FAMILY,
        0x009f_2da0,
        super::combat_groups::patrol_actor_package_data_build_reference_array(
            e,
            crate::word_as(this)
        )
    )
    .to_le_bytes()[0];
    if built != 0 {
        let data = e.mem.u32(this.byte_add(P_PACKAGE_DATA).addr());
        if (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, crate::word_as(data))
        ) != 0)
        {
            let position = e.vcall(actor, SLOT, &args![]).u32();
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009f_31c0,
                crate::ai::combat_behavior::patrol_actor_package_data_resume_repeatable_patrol(
                    e,
                    crate::word_as(this),
                    crate::word_as(position)
                )
            );
        }
    }
    built
}

// Typed from 009f3a70
pub fn sand_box_actor_package_data_destruct(e: &mut Engine, this: Ptr) {
    const SANDBOX_ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0109_35f8;
    const POTENTIAL_TARGETS: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base, SANDBOX_ACTOR_PACKAGE_DATA_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_4060,
        super::methods::sandboxpackage_update_data_handler_test(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(base + POTENTIAL_TARGETS), 1u8); words base + POTENTIAL_TARGETS, 1u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_61e0,
        super::lifecycle::bs_simple_array_destruct_13(
            e,
            crate::word_as(Ptr::<()>::new(base + POTENTIAL_TARGETS))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d970,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 009f41c0
pub fn sandboxpackage_update_should_pick_new_procedure(e: &mut Engine, this: Ptr) {
    const SHOULD_PICK_NEW_PROCEDURE: u32 = 0x34;
    const STATE: u32 = 4;
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_4060,
        super::methods::sandboxpackage_update_data_handler_test(e, crate::word_as(this))
    );
    let base = this.addr();
    e.mem.set_u8(base + SHOULD_PICK_NEW_PROCEDURE, 1);
    e.mem.set_u32(base + STATE, 1);
}

// Typed from 009f45e0
pub fn sandboxpackage_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_24: u32 = 0x24;
    ((e.mem.u16(this.addr() + FIELD_24)) & 1) == 0
}

// Typed from 009f4600
pub fn sandboxpackage_get_bool(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u16 = 2;
    const FIELD_24: u32 = 0x24;
    ((e.mem.u16(this.addr() + FIELD_24)) & ARGUMENT) == 0
}

// Typed from 009f4620
pub fn sandboxpackage_get_bool_2(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u16 = 0x10;
    const FIELD_24: u32 = 0x24;
    ((e.mem.u16(this.addr() + FIELD_24)) & ARGUMENT) == 0
}

// Typed from 009f54b0
pub fn sandboxpackage_get_bool_3(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u16 = 8;
    const FIELD_24: u32 = 0x24;
    ((e.mem.u16(this.addr() + FIELD_24)) & ARGUMENT) == 0
}

// Typed from 009f5690
pub fn sandboxpackage_get_bool_4(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u16 = 0x20;
    const FIELD_24: u32 = 0x24;
    ((e.mem.u16(this.addr() + FIELD_24)) & ARGUMENT) == 0
}

// Typed from 009f7410
pub fn spectator_package_destruct(e: &mut Engine, this: Ptr) {
    const DEBUG_GEOMETRY: u32 = 0xb0;
    const SPECTATOR_PACKAGE_VTABLE: u32 = 0x0109_381c;
    const SLOT: u32 = 0xe8;
    const THREAT_INFO_LIST: u32 = 0xa0;
    let base = this.addr();
    let pointer = base + DEBUG_GEOMETRY;
    e.mem.set_u32(base, SPECTATOR_PACKAGE_VTABLE);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, pointer)
    )) != 0
    {
        let geometry = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, pointer)
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(geometry))
        ) != 0
        {
            let geometry = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, pointer)
            );
            let parent = engine_core::typed_call!(
                super::FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, crate::word_as(geometry))
            );
            let geometry = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, pointer)
            );
            e.vcall(parent, SLOT, &args![geometry]);
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(pointer),
                engine_core::Ptr::new(0)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(pointer))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_8b10,
        super::lifecycle::bs_simple_array_destruct_14(
            e,
            crate::word_as(Ptr::<()>::new(base + THREAT_INFO_LIST))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 009f8aa0
pub fn spectatorpackage_query(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x009f_8ac0,
        super::methods::spectatorpackage_get_array_buffer(e, crate::word_as(this), 0u32)
    ))
    .ptr::<()>()
}

// Typed from 009f8ae0
pub fn spectatorpackage_construct(e: &mut Engine, this: Ptr, alloc_size: u32, size: u32) -> Ptr {
    const ARRAY_VTABLE: u32 = 0x0109_3980;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_90f0,
        super::components::spectatorpackage_update_threats_construct(
            e,
            crate::word_as(this),
            crate::word_as(alloc_size),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 009f8c70
pub fn spectatorpackage_update_move_count(e: &mut Engine, this: Ptr, start: u32, count: u32) {
    const ARRAY_SIZE: u32 = 8;
    const THREAT_SIZE: u32 = 0x34;
    const ARRAY_BUFFER: u32 = 4;
    let base = this.addr();
    let size = e.mem.u32(base + ARRAY_SIZE);
    let moved = e
        .call(
            0x0042_f5a0,
            &args![size.wrapping_sub(start).wrapping_sub(count), count],
        )
        .u32();
    let gap = start
        .wrapping_mul(THREAT_SIZE)
        .wrapping_add(e.mem.u32(base + ARRAY_BUFFER));
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_8f60,
        super::combat_groups::spectatorpackage_invoke_threat_delete(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(gap)),
            crate::word_as(count)
        )
    );
    let size = e.mem.u32(base + ARRAY_SIZE);
    let source = e
        .mem
        .u32(base + ARRAY_BUFFER)
        .wrapping_add(size.wrapping_mul(THREAT_SIZE))
        .wrapping_sub(moved.wrapping_mul(THREAT_SIZE));
    let gap = start
        .wrapping_mul(THREAT_SIZE)
        .wrapping_add(e.mem.u32(base + ARRAY_BUFFER));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009f_8fa0,
        crate::ai::run_009f8fa0::fn_009f8fa0(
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

// Typed from 009f8d00
pub fn spectatorpackage_update_array_free_buffer(e: &mut Engine, this: Ptr, free: u8) {
    const ARRAY_BUFFER: u32 = 4;
    const ARRAY_SIZE: u32 = 8;
    const ARRAY_ALLOC_SIZE: u32 = 0xc;
    let base = this.addr();
    if e.mem.u32(base + ARRAY_BUFFER) == 0 {
        return;
    }
    let buffer = e.mem.u32(base + ARRAY_BUFFER);
    let size = e.mem.u32(base + ARRAY_SIZE);
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_8f60,
        super::combat_groups::spectatorpackage_invoke_threat_delete(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(buffer)),
            crate::word_as(size)
        )
    );
    if free != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(base + ARRAY_BUFFER, 0);
        e.mem.set_u32(base + ARRAY_ALLOC_SIZE, 0);
    }
    e.mem.set_u32(base + ARRAY_SIZE, 0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_25d0, bs_simple_array_destruct(Ptr)),
        entry!(0x006f_26f0, bs_simple_array_destruct_2(Ptr)),
        entry!(0x006f_2810, bs_simple_array_destruct_3(Ptr)),
        entry!(0x0081_5340, playercharacter_start_aim(Ptr)),
        entry!(0x0084_4470, ni_t_map_base_destruct(Ptr)),
        entry!(0x0084_4600, ni_t_map_base_destruct_2(Ptr)),
        entry!(0x008c_7630, ai_linear_task_thread_construct(Ptr, u32) -> Ptr),
        entry!(0x008c_82a0, aitaskmanager_construct(Ptr, u32) -> Ptr),
        entry!(0x008c_8430, aitaskmanager_destruct(Ptr)),
        entry!(
            0x008c_8490,
            detection_task_data_handle_end_message(Ptr, u32)
        ),
        entry!(0x008c_8830, aitaskmanager_construct_2(Ptr, u32) -> Ptr),
        entry!(0x008c_8890, aitaskmanager_destruct_2(Ptr)),
        entry!(0x008c_89a0, aitaskmanager_construct_3(Ptr, u32) -> Ptr),
        entry!(0x008c_8a00, aitaskmanager_destruct_3(Ptr)),
        entry!(0x008c_8ae0, aitaskmanager_construct_4(Ptr, u32) -> Ptr),
        entry!(0x008c_8b50, aitaskmanager_destruct_4(Ptr)),
        entry!(
            0x008c_8b70,
            package_update_task_data_handle_count_message(Ptr, u32)
        ),
        entry!(0x008c_9020, aitaskmanager_construct_5(Ptr, u32) -> Ptr),
        entry!(0x008c_9080, aitaskmanager_destruct_5(Ptr)),
        entry!(0x008c_9170, movement_task_data_constructor(Ptr, u32) -> Ptr),
        entry!(0x008c_91d0, movement_task_data_destructor(Ptr)),
        entry!(0x008c_9430, ai_task_manager_destructor(Ptr)),
        entry!(0x008c_a680, ai_task_message_pool_constructor(Ptr) -> Ptr),
        entry!(0x008c_a770, message_pool_release_node(Ptr, Ptr)),
        entry!(0x008c_a7c0, message_pool_allocate(Ptr, Ptr, Ptr) -> bool),
        entry!(0x008d_1740, bs_player_distance_check_controller_create_clone(Ptr, u32) -> Ptr),
        entry!(0x008d_5590, construct(u32) -> u32),
        entry!(0x008d_5660, invoke(u32, u32)),
        entry!(0x008d_5680, invoke_2(u32, u32)),
        entry!(0x008d_56a0, invoke_3(u32, u32)),
        entry!(0x008d_7e40, low_process_get_current_action_complete(Ptr) -> bool),
        entry!(0x008d_7e80, low_process_is_a_follower(Ptr) -> bool),
        entry!(0x008d_7ec0, low_process_get_is_aggressor(Ptr) -> bool),
        entry!(0x008d_7f20, low_process_set_combat_delay_timer(Ptr, f32)),
        entry!(0x008d_7f60, low_process_check_combat_delay_timer(Ptr) -> bool),
        entry!(0x008d_7fc0, low_process_is_target_activated(Ptr) -> bool),
        entry!(0x008d_8000, low_process_is_package_done_once(Ptr) -> bool),
        entry!(0x008d_8060, low_process_get_locked_location(Ptr) -> bool),
        entry!(0x008d_80a0, low_process_get_alert(Ptr) -> bool),
        entry!(0x008d_80e0, dialogue_package_get_target_of_conversation(Ptr) -> Ptr),
        entry!(0x008e_7c00, highprocess_test_argument(Ptr) -> bool),
        entry!(
            0x0090_10f0,
            high_process_clear_default_head_track_target(Ptr)
        ),
        entry!(0x0090_2640, highprocess_invoke_slot(Ptr, u32, u32)),
        entry!(0x0090_2bd0, high_process_process_guard_warn(Ptr, u32, u32)),
        entry!(0x0090_5580, highprocess_destruct(Ptr, u32) -> Ptr),
        entry!(
            0x0090_59c0,
            bst_free_list_actor_pathing_message_deallocate(Ptr, Ptr)
        ),
        entry!(0x0090_5d20, lip_task_finish(Ptr)),
        entry!(0x0090_5dc0, lip_task_cancel(Ptr, u32, u32)),
        entry!(0x0091_3fb0, middlehighprocess_invoke_slot(Ptr, u32)),
        entry!(0x0091_4b40, middle_high_process_clear_reservation(Ptr)),
        entry!(0x0091_5400, middle_high_process_setup_new_package(Ptr)),
        entry!(0x0091_5d00, middle_high_process_get_want_weapon_drawn(Ptr) -> u8),
        entry!(
            0x0091_5d60,
            middle_high_process_set_weapon_drawn(Ptr, u32, u8)
        ),
        entry!(
            0x0091_7770,
            middle_high_process_process_accompany_one_hour(Ptr, u32)
        ),
        entry!(0x0091_85e0, middlehighprocess_get_u32(u32) -> u32),
        entry!(0x0091_e9f0, middle_high_process_set_current_ammo(Ptr, u32) -> bool),
        entry!(0x0091_ea40, middle_high_process_set_target(Ptr, u32)),
        entry!(0x0091_eb20, middle_high_process_reset_target(Ptr)),
        entry!(0x0091_fe80, middle_high_process_set_animation(Ptr, u32)),
        entry!(0x0092_1250, middle_high_process_reload_dynamic_idle_on_1st_person(Ptr, u32) -> bool),
        entry!(0x0092_2af0, middle_high_process_get_weapon_bone(Ptr, u32) -> u32),
        entry!(0x0092_2b20, middle_high_process_get_right_weapon_bone(Ptr, u32) -> u32),
        entry!(
            0x0092_4100,
            middle_high_process_remove_and_attach_items(Ptr, u32)
        ),
        entry!(
            0x0093_a5f0,
            playercharacter_update_b_ai_controlled_to_pos(Ptr, u8)
        ),
        entry!(
            0x0093_a6f0,
            playercharacter_update_b_ai_controlled_from_pos(Ptr, u8)
        ),
        entry!(
            0x0093_be30,
            player_character_request_position_player(Ptr, Ptr)
        ),
        entry!(
            0x0093_e770,
            playercharacter_update_game_timer(Ptr, i32, bool)
        ),
        entry!(0x0094_4400, playercharacter_test_argument(Ptr) -> bool),
        entry!(0x0094_4460, playercharacter_query_in_order(i32, i32) -> i32),
        entry!(0x0094_a0a0, playercharacter_get_u8(Ptr) -> u8),
        entry!(0x0094_c460, actor_value_owner_query_actor_value_owner_base(Ptr, u32) -> f32),
        entry!(0x0094_c680, player_character_add_spell(Ptr, Ptr) -> u8),
        entry!(0x0094_c7a0, playercharacter_remove_spell(Ptr, Ptr) -> u8),
        entry!(0x0095_0030, player_character_update_player_3d(Ptr)),
        entry!(0x0095_08b0, playercharacter_damage_equipment(Ptr, u32, f32, u8) -> bool),
        entry!(0x0095_0ad0, playercharacter_query_in_order_2(Ptr) -> u32),
        entry!(0x0095_0be0, player_character_get_current_3d(Ptr) -> u32),
        entry!(0x0095_2720, playercharacter_query(Ptr) -> u8),
        entry!(0x0095_8fc0, playercharacter_update_list_clear(Ptr, u32)),
        entry!(
            0x0095_f530,
            playercharacter_invoke_uc_controls_disabled(Ptr, u8, u8)
        ),
        entry!(0x0095_f6a0, playercharacter_query_2(Ptr) -> Ptr),
        entry!(0x0096_a950, invoke_4(Ptr)),
        entry!(0x0096_af30, construct_2(Ptr, u32, u32) -> Ptr),
        entry!(
            0x0097_9e60,
            combat_action_get_debug_text(Ptr, u32, u32, u32)
        ),
        entry!(0x0097_ad10, combat_action_attack_ranged_construct(Ptr, u32) -> Ptr),
        entry!(0x0097_bbd0, combatactions_construct(Ptr, u32) -> Ptr),
        entry!(0x0097_bc80, combat_action_move_check_identical(Ptr, u32, u32) -> bool),
        entry!(0x0097_bca0, combat_action_move_execute(Ptr, u32, u32)),
        entry!(0x0097_bfe0, combatactions_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0097_c170, combatactions_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0097_c3a0, combatactions_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0097_c490, combat_action_move_and_attack_ranged_can_execute(Ptr, u32, u32, u32) -> bool),
        entry!(0x0097_c560, combatactions_construct_5(Ptr, u32) -> Ptr),
        entry!(0x0097_d990, combatcontroller_invoke_p_combat_state(Ptr)),
        entry!(0x0097_f200, call_member_offset(Ptr)),
        entry!(0x0098_0250, combatcontroller_invoke_in_order(Ptr)),
        entry!(0x0098_0470, combatcontroller_test_p_action_procedure(Ptr) -> bool),
        entry!(0x0098_0790, combatcontroller_release(Ptr)),
        entry!(0x0098_1660, combat_controller_clear_move_mode(Ptr)),
        entry!(0x0098_1940, combat_plan_contains_action(Ptr, u32) -> bool),
        entry!(0x0098_1970, combat_controller_is_switching_weapons(Ptr) -> bool),
        entry!(0x0098_2310, combatcontroller_invoke_in_order_2(Ptr, u32)),
        entry!(0x0098_2d10, combatcovermap_destruct(Ptr)),
        entry!(0x0098_3380, combatcovermap_construct(Ptr) -> Ptr),
        entry!(0x0098_3670, ni_t_map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x0098_3820, ni_t_map_base_destruct_3(Ptr)),
        entry!(0x0098_3970, combat_dialogue_manager_start_dialogue(Ptr, u32, u32, u32, u8) -> bool),
        entry!(0x0098_65b0, combat_group_is_target(Ptr, Ptr) -> bool),
        entry!(0x0098_65d0, combat_target_query(Ptr, Ptr) -> Ptr),
        entry!(0x0098_65f0, combat_member_query(Ptr, Ptr) -> Ptr),
        entry!(0x0098_6a80, combat_group_is_member(Ptr, Ptr) -> bool),
        entry!(0x0098_74b0, combat_group_increment_attacker_count(Ptr, Ptr)),
        entry!(0x0098_74f0, combatgroup_update_s_attacker_count(Ptr, Ptr)),
        entry!(0x0098_9090, combatgroup_initialize(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0098_91a0, combatgroup_query_c_member_los_count(Ptr, Ptr) -> u8),
        entry!(
            0x0098_91d0,
            combatgroup_invoke_p_group_strategy(Ptr, Ptr, Ptr)
        ),
        entry!(0x0098_a310, combatgroup_query_i_group_strategy_assignment(Ptr, Ptr) -> u32),
        entry!(
            0x0098_a360,
            combatgroup_update_i_group_strategy_assignment(Ptr, Ptr, u32)
        ),
        entry!(0x0098_c6e0, combatgroup_update_offset(Ptr, u32)),
        entry!(
            0x0098_c710,
            combat_group_failed_to_investigate_search_door(Ptr, u32)
        ),
        entry!(0x0098_c750, combatgroup_update_offset_2(Ptr, u32)),
        entry!(0x0098_c780, combat_group_unreserve_search_door(Ptr, u32)),
        entry!(0x0098_de00, combatgroup_query_p_cluster(Ptr, Ptr) -> u32),
        entry!(0x0098_ed30, combatgroup_construct(Ptr) -> Ptr),
        entry!(0x0098_eff0, combatgroup_construct_2(Ptr) -> Ptr),
        entry!(0x0098_f2a0, combatgroup_construct_3(Ptr) -> Ptr),
        entry!(0x0098_fa00, update_offset(Ptr, u32, u32)),
        entry!(0x0098_ff80, combatgroupstrategy_construct(Ptr, u32) -> Ptr),
        entry!(0x0098_ffe0, combatgroupstrategy_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0099_0010, combatgroupstrategy_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0099_0040, combatgroupstrategy_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0099_0540, combatgroupstrategy_query_data_min_detection(Ptr) -> i32),
        entry!(0x0099_0570, combatgroupstrategy_compute_min_max_target_detection(Ptr) -> i32),
        entry!(0x0099_08b0, combat_group_strategy_flank_can_execute(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_0c40, combat_group_strategy_ambush_can_execute(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_0ff0, destruct()),
        entry!(0x0099_1080, combat_timer_construct(Ptr) -> Ptr),
        entry!(0x0099_1150, ni_pointer_destruct(Ptr)),
        entry!(0x0099_26c0, combatmanager_invoke(Ptr, Ptr, Ptr)),
        entry!(0x0099_26e0, combatmanager_invoke_2(Ptr, Ptr, Ptr)),
        entry!(0x0099_2700, combatmanager_invoke_3(Ptr, u32, Ptr)),
        entry!(0x0099_28a0, combatmanager_test_argument(Ptr) -> bool),
        entry!(0x0099_28e0, combatmanager_test_argument_2(Ptr) -> bool),
        entry!(0x0099_2900, combatmanager_test_argument_3(Ptr) -> bool),
        entry!(0x0099_3820, combatmanager_construct(Ptr, u32) -> Ptr),
        entry!(0x0099_3960, ni_t_array_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x0099_3b60, combatmanager_destruct(Ptr)),
        entry!(0x0099_50a0, query(Ptr, u32) -> u32),
        entry!(0x0099_59f0, combatplanner_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0099_6de0, combat_procedure_get_attacker(Ptr) -> u32),
        entry!(0x0099_6e00, combat_procedure_get_target(Ptr) -> u32),
        entry!(0x0099_6e20, combat_procedure_set_move_mode(Ptr, u32)),
        entry!(0x0099_6e40, combat_procedure_clear_move_mode(Ptr)),
        entry!(
            0x0099_6e60,
            combat_procedure_set_look_at_target(Ptr, Ptr, u8)
        ),
        entry!(0x0099_6ea0, combat_procedure_clear_look_at_target(Ptr)),
        entry!(
            0x0099_7ba0,
            combatstate_invoke_clear_cover_location(Ptr, u32, u32)
        ),
        entry!(0x0099_7bf0, combatstate_call_member_cover_search_info(Ptr)),
        entry!(
            0x0099_7c10,
            combatstate_call_member_secondary_cover_search_info(Ptr)
        ),
        entry!(0x0099_a2a0, combatstate_call_member_fill_bytes(Ptr)),
        entry!(0x0099_a650, combatstate_invoke_argument(Ptr, u32, u8)),
        entry!(0x0099_a780, combat_state_pre_activate_reference(Ptr, u32)),
        entry!(
            0x0099_aa10,
            combatstate_invoke_controller_group(Ptr, u32, u32)
        ),
        entry!(0x009a_0370, combatstate_clear(Ptr, u32)),
        entry!(0x009a_03a0, combatstate_clear_2(Ptr, u32)),
        entry!(0x009a_0650, combatstate_update_p_combat_location(Ptr, u32)),
        entry!(0x009a_0b00, combat_state_get_location_target_distance(Ptr) -> f32),
        entry!(0x009a_3430, bs_simple_array_construct(Ptr) -> Ptr),
        entry!(0x009a_35c0, bs_simple_array_construct_2(Ptr) -> Ptr),
        entry!(0x009a_40c0, combat_target_data_construct(Ptr) -> Ptr),
        entry!(0x009a_4290, ni_t_map_base_construct_2(Ptr, u32) -> Ptr),
        entry!(0x009a_a250, state_matches_kind_and_value(Ptr, u32, u32) -> bool),
        entry!(0x009a_a470, query_2(Ptr) -> Ptr),
        entry!(0x009a_e4a0, explosion_query_offset(Ptr, Ptr) -> Ptr),
        entry!(0x009b_0cf0, explosion_invoke_in_order(Ptr, Ptr)),
        entry!(0x009b_2cb0, explosion_initialize(Ptr, u32) -> Ptr),
        entry!(0x009b_2e00, explosion_invoke(Ptr, i32)),
        entry!(0x009b_4d90, hit_data_constructor(Ptr) -> Ptr),
        entry!(0x009b_5050, hit_data_initialize_hit_data(Ptr, Ptr)),
        entry!(
            0x009b_5120,
            hit_data_initialize_hit_data_ov2(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(0x009b_7870, hitdata_construct(Ptr) -> Ptr),
        entry!(0x009b_78e0, hitdata_destruct(Ptr)),
        entry!(0x009b_adc0, muzzle_flash_destruct(Ptr)),
        entry!(0x009b_b7f0, muzzleflash_call_member_projectile_light(Ptr)),
        entry!(0x009b_b850, muzzleflash_call_member_shadow_scene_node(Ptr)),
        entry!(0x009c_8a90, vats_quit_vats_playback_ov2(Ptr, u32, u32)),
        entry!(0x009c_a5f0, combat_procedure_activate_object_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x009c_ab00,
            combat_procedure_activate_object_clear_reference_pointers(Ptr, Ptr)
        ),
        entry!(0x009c_ce70, start_attack(Ptr, u32, u32)),
        entry!(0x009c_ced0, handle_attack(Ptr)),
        entry!(
            0x009c_d3d0,
            combatprocedureattackmelee_invoke_word_at_14(Ptr)
        ),
        entry!(0x009c_d410, combatprocedureattackmelee_invoke(Ptr)),
        entry!(
            0x009c_e190,
            combatprocedureattackmelee_invoke_set_move_mode(Ptr)
        ),
        entry!(
            0x009c_f660,
            combatprocedureattackmelee_update_empty_hook(Ptr, u32)
        ),
        entry!(0x009c_fbd0, combatprocedureattackmelee_test_movement_restrictions(Ptr, u16) -> bool),
        entry!(
            0x009c_fc00,
            combatprocedureattackmelee_invoke_get_attacker(Ptr)
        ),
        entry!(0x009c_fc60, stop_moving(Ptr)),
        entry!(0x009d_09a0, shutdown(Ptr)),
        entry!(
            0x009d_1bc0,
            combatprocedureattackranged_invoke_controller_actor(Ptr, u8)
        ),
        entry!(0x009d_1c30, stop_firing(Ptr)),
        entry!(0x009d_2570, shutdown_2(Ptr)),
        entry!(0x009d_3b00, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009d_60f0, scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x009d_6b70, scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x009e_3970, detailedactorpathhandler_get_offset(Ptr) -> f32),
        entry!(0x009e_9950, detailedactorpathhandler_construct(Ptr) -> Ptr),
        entry!(0x009e_9a20, bs_simple_array_actor_avoidance_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_9dc0, player_mover_set_move_mode_preference(Ptr, u32)),
        entry!(0x009e_9de0, player_mover_clear_move_mode(Ptr, u32)),
        entry!(0x009e_a7c0, virtual_actor_path_handler_destruct(Ptr)),
        entry!(0x009e_e040, dialogue_package_get_actor_started_conversation(Ptr) -> Ptr),
        entry!(0x009e_f510, dialoguepackage_get_actor_head_track(Ptr) -> u8),
        entry!(0x009e_f530, dialoguepackage_invoke_talking_actor(Ptr)),
        entry!(0x009f_09b0, escort_actor_package_data_destruct(Ptr)),
        entry!(
            0x009f_0b70,
            escort_actor_package_data_handle_deleted_reference(Ptr, Ptr)
        ),
        entry!(0x009f_10c0, flee_package_destruct(Ptr)),
        entry!(0x009f_1140, flee_package_find_teleport_door(Ptr, u32, u32) -> bool),
        entry!(0x009f_2a70, actor_package_data_destruct(Ptr)),
        entry!(0x009f_2ba0, patrol_actor_package_data_init(Ptr, u32, u32) -> u8),
        entry!(0x009f_3a70, sand_box_actor_package_data_destruct(Ptr)),
        entry!(
            0x009f_41c0,
            sandboxpackage_update_should_pick_new_procedure(Ptr)
        ),
        entry!(0x009f_45e0, sandboxpackage_get_offset(Ptr) -> bool),
        entry!(0x009f_4600, sandboxpackage_get_bool(Ptr) -> bool),
        entry!(0x009f_4620, sandboxpackage_get_bool_2(Ptr) -> bool),
        entry!(0x009f_54b0, sandboxpackage_get_bool_3(Ptr) -> bool),
        entry!(0x009f_5690, sandboxpackage_get_bool_4(Ptr) -> bool),
        entry!(0x009f_7410, spectator_package_destruct(Ptr)),
        entry!(0x009f_8aa0, spectatorpackage_query(Ptr) -> Ptr),
        entry!(0x009f_8ae0, spectatorpackage_construct(Ptr, u32, u32) -> Ptr),
        entry!(
            0x009f_8c70,
            spectatorpackage_update_move_count(Ptr, u32, u32)
        ),
        entry!(
            0x009f_8d00,
            spectatorpackage_update_array_free_buffer(Ptr, u8)
        ),
    ]
}
