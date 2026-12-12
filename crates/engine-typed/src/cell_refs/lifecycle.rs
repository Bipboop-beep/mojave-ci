//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 004354a0
pub fn extradataobjects_destruct(e: &mut Engine, this: Ptr) {
    const EXTRA_EMITTANCE_SOURCE_VTABLE: u32 = 0x0101_5e34;
    e.mem.set_u32(this.addr(), EXTRA_EMITTANCE_SOURCE_VTABLE);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 004355f0
pub fn extradataobjects_destruct_2(e: &mut Engine, this: Ptr) {
    const EXTRA_MULTI_BOUND_DATA_VTABLE: u32 = 0x0101_5e4c;
    const P_BOUND: u32 = 0xc;
    e.mem.set_u32(this.addr(), EXTRA_MULTI_BOUND_DATA_VTABLE);
    let bound = Ptr::<()>::new(e.mem.u32(this.addr() + P_BOUND));
    e.call(0x0040_1030, &args![bound]);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 00435b20
pub fn extradataobjects_release(e: &mut Engine, this: Ptr) {
    let buffer = e.mem.u32(this.addr());
    e.call(0x0040_1030, &args![buffer]);
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00435ef0
pub fn extradataobjects_destruct_3(e: &mut Engine, this: Ptr) {
    const EXTRA_HEADING_TARGET_VTABLE: u32 = 0x0101_5968;
    const PHEADINGTARGET: u32 = 0xc;
    e.mem.set_u32(this.addr(), EXTRA_HEADING_TARGET_VTABLE);
    e.mem.set_u32(this.addr() + PHEADINGTARGET, 0);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 00435f80
pub fn extradataobjects_destruct_4(e: &mut Engine, this: Ptr) {
    const EXTRA_REFRACTION_PROPERTY_VTABLE: u32 = 0x0101_5ec4;
    e.mem.set_u32(this.addr(), EXTRA_REFRACTION_PROPERTY_VTABLE);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 00436bb0
pub fn extradataobjects_destruct_5(e: &mut Engine, this: Ptr) {
    const EXTRA_TALKING_ACTOR_VTABLE: u32 = 0x0101_5f24;
    e.mem.set_u32(this.addr(), EXTRA_TALKING_ACTOR_VTABLE);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 004377f0
pub fn extradataobjects_destruct_6(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    e.call(0x0043_8720, &args![this.addr() + FIELD_C]);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 00437a90
pub fn extradataobjects_destruct_7(e: &mut Engine, this: Ptr) {
    const EXTRA_PATROL_REF_IN_USE_DATA_VTABLE: u32 = 0x0101_5f70;
    e.mem
        .set_u32(this.addr(), EXTRA_PATROL_REF_IN_USE_DATA_VTABLE);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 00438230
pub fn extradataobjects_update_ni_pointer_assign(e: &mut Engine, this: Ptr, texture: u32) {
    const OFFSET_60: u32 = 0x60;
    const OFFSET_38: u32 = 0x38;
    e.call(0x0066_b0d0, &args![this.addr() + OFFSET_60, texture]);
    e.mem.set_u32(this.addr() + OFFSET_38, 0);
}

// Typed from 00439260
pub fn ni_property_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_6374;
    e.call(0x00a5_c200, &args![this]);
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
    let node = e.call(0x0049_fa80, &args![this]).ptr::<()>();
    e.call(0x006e_5cc0, &args![node.addr() + OFFSET_8, property]);
    e.call(0x0049_fa20, &args![this, node]);
}

// Typed from 0043aa40
pub fn door_teleport_data_save_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    e.call(
        0x0086_5e50,
        &args![buffer, base + OFFSET_4, ARGUMENT_3, 0u32],
    );
    e.call(
        0x0086_5e50,
        &args![buffer, base + OFFSET_10, ARGUMENT_3, 0u32],
    );
    e.call(0x0086_5e50, &args![buffer, base + FIELD_1C, 1u32, 0u32]);
    let door = e.mem.u32(this.addr());
    e.call(0x0086_5df0, &args![buffer, door, 0u32]);
}

// Typed from 0043aaa0
pub fn door_teleport_data_load_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    e.call(0x0086_4980, &args![buffer, base + OFFSET_4, ARGUMENT_3]);
    e.call(0x0086_4980, &args![buffer, base + OFFSET_10, ARGUMENT_3]);
    e.call(0x0086_4980, &args![buffer, base + FIELD_1C, 1u32]);
    e.call(0x0086_48e0, &args![buffer, this]);
}

// Typed from 0043c3d0
pub fn modelloader_test_test_flag_bit_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x34;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_ae50, &args![u32::from(flags)]).bool()
}

// Typed from 0043c630
pub fn modelloader_test_test_flag_bit_4(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x34;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_ae90, &args![u32::from(flags)]).bool()
}

// Typed from 0043caf0
pub fn modelloader_test_test_flag_bit_4_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_ae90, &args![u32::from(flags)]).bool()
}

// Typed from 0043cf40
pub fn modelloader_test_test_flag_bit_1(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_ae10, &args![u32::from(flags)]).bool()
}

// Typed from 0043cf90
pub fn modelloader_test_test_flag_bit_10(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_af60, &args![u32::from(flags)]).bool()
}

// Typed from 0043cfb0
pub fn modelloader_test_test_flag_bit_20(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_afa0, &args![u32::from(flags)]).bool()
}

// Typed from 0043d490
pub fn modelloader_test_test_flag_bit_2_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_ae50, &args![u32::from(flags)]).bool()
}

// Typed from 0043d4b0
pub fn modelloader_test_test_flag_bit_8(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x3c;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_af20, &args![u32::from(flags)]).bool()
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
    e.call(0x00c3_c590, &args![this, context]);
    e.mem.set_u32(this.addr(), QUEUED_MAGIC_ITEM_VTABLE);
    e.mem.set_u32(this.addr() + P_MAGIC_ITEM, magic_item.addr());
    e.mem
        .set_u32(this.addr() + P_EFFECT_SETTING, effect_setting.addr());
    this
}

// Typed from 0043dc10
pub fn modelloader_query_interlocked_increment(e: &mut Engine, _this: Ptr) -> u32 {
    const KEY_COUNTER_FIRST: u32 = 0x0120_2d9c;
    e.call(0x0040_b460, &args![KEY_COUNTER_FIRST]).u32()
}

// Typed from 0043dc30
pub fn modelloader_query_interlocked_increment_2(e: &mut Engine, _this: Ptr) -> u32 {
    const KEY_COUNTER_SECOND: u32 = 0x0120_2da0;
    e.call(0x0040_b460, &args![KEY_COUNTER_SECOND]).u32()
}

// Typed from 0043e530
pub fn modelloader_test_test_flag_bit_1_2(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x34;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_ae10, &args![u32::from(flags)]).bool()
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
    let name = e.call(0x0040_8da0, &args![npc.byte_add(FIELD_D0)]).u32();
    e.call(0x0040_6d00, &args![buffer, size, QUEUED_HEAD_FORMAT, name]);
    true
}

// Typed from 0043fab0
pub fn modelloader_test_test_flag_bit_1_3(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0x120;
    let flags = e.mem.u8(this.addr() + C_FLAGS);
    e.call(0x0044_ae10, &args![u32::from(flags)]).bool()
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
    e.call(0x00c3_df40, &args![manager, this, requeue_argument]);
}

// Typed from 004408d0
pub fn modelloader_invoke_background_clone_queue_add(e: &mut Engine, this: Ptr, task: Ptr) {
    const OFFSET_28: u32 = 0x28;
    let queue = e.mem.u32(this.addr() + OFFSET_28);
    e.call(0x0044_2580, &args![queue, task]);
}

// Typed from 004469c0
pub fn modelloader_construct_2(e: &mut Engine, this: Ptr, animation: Ptr, context: u32) -> Ptr {
    const QUEUED_REPLACEMENT_KF_LIST_VTABLE: u32 = 0x0101_6fc0;
    const P_ANIM: u32 = 0x28;
    const I_POST_PROCESSING_CHILD_COUNT: u32 = 0x2c;
    const I_POST_PROCESSED_CHILD_COUNT: u32 = 0x30;
    e.call(0x00c3_c590, &args![this, context]);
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
    e.call(0x0044_2600, &args![this]);
    e.call(0x0044_2510, &args![this]);
}

// Typed from 00446ff0
pub fn modelloader_invoke_clone_thread_call_first_2(e: &mut Engine, this: Ptr) {
    e.call(0x0044_2600, &args![this]);
    e.call(0x0044_2530, &args![this]);
}

// Typed from 00449f50
pub fn modelloader_construct_3(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    const LOCK_FREE_MAP_VTABLE: u32 = 0x0101_72dc;
    e.call(0x0044_c040, &args![this, a, b, c]);
    e.mem.set_u32(this.addr(), LOCK_FREE_MAP_VTABLE);
    this
}

// Typed from 00449fa0
pub fn modelloader_construct_4(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    const LOCK_FREE_MAP_VTABLE: u32 = 0x0101_732c;
    e.call(0x0044_c270, &args![this, a, b, c]);
    e.mem.set_u32(this.addr(), LOCK_FREE_MAP_VTABLE);
    this
}

// Typed from 0044a100
pub fn modelloader_construct_5(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) -> Ptr {
    const LOCK_FREE_MAP_VTABLE: u32 = 0x0101_737c;
    e.call(0x0044_c920, &args![this, a, b, c]);
    e.mem.set_u32(this.addr(), LOCK_FREE_MAP_VTABLE);
    this
}

// Typed from 0044adf0
pub fn ni_stream_save_binary_u32(e: &mut Engine, stream: Ptr, value: Ptr) {
    let output = e.call(0x008d_8b00, &args![stream]).u32();
    e.call(0x0044_e0f0, &args![output, value, 1u32]);
}

// Typed from 0044b010
pub fn modelloader_call_member_interlocked_increment(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    e.call(0x0040_b460, &args![this.byte_add(FIELD_C)]);
}

// Typed from 0044b050
pub fn modelloader_call_member_interlocked_decrement(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    e.call(0x0040_19a0, &args![this.byte_add(FIELD_C)]);
}

// Typed from 0044b2a0
pub fn modelloader_call_member_interlocked_increment_2(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    e.call(0x0040_b460, &args![this.byte_add(OFFSET_20)]);
}

// Typed from 0044b2e0
pub fn modelloader_call_member_interlocked_decrement_2(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    e.call(0x0040_19a0, &args![this.byte_add(OFFSET_20)]);
}

// Typed from 0044f650
pub fn modelloader_destruct(e: &mut Engine, this: Ptr) {
    const SETTINGS_VTABLE: u32 = 0x0101_7758;
    const SETTINGS_LIST_OFFSET: u32 = 0x10c;
    e.mem.set_u32(this.addr(), SETTINGS_VTABLE);
    let list = this.byte_add(SETTINGS_LIST_OFFSET);
    e.call(0x0047_0470, &args![list]);
    e.call(0x0046_ffb0, &args![list]);
    e.call(0x0040_4c80, &args![this]);
}

// Typed from 0044f700
pub fn modelloader_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const SETTINGS_VTABLE: u32 = 0x0101_7758;
    const SETTINGS_LIST_OFFSET: u32 = 0x10c;
    e.call(0x0040_4d00, &args![this]);
    e.mem.set_u32(this.addr(), SETTINGS_VTABLE);
    e.call(0x0096_a2d0, &args![this.byte_add(SETTINGS_LIST_OFFSET)]);
    this
}

// Typed from 004505f0
pub fn ni_node_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BS_TEMP_NODE_MANAGER_VTABLE: u32 = 0x0101_78bc;
    e.call(0x00a5_ecb0, &args![this, 0u32]);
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
    e.call(0x0047_0470, &args![this.addr() + LISTOF_BEDS_AND_CHAIRS]);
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
    e.call(0x0043_92c0, &args![this]);
}

// Typed from 0049f560
pub fn bgsautowater_invoke_field_4(e: &mut Engine, this: Ptr, compare: u32) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const ARGUMENT_3: u32 = 0xc;
    let buffer = e.mem.u32(this.addr().wrapping_add(OFFSET_4));
    let size = e.mem.u32(this.addr().wrapping_add(OFFSET_8));
    e.call(0x00ec_6f20, &args![buffer, size, ARGUMENT_3, compare]);
}

// Typed from 0049f670
pub fn bgsautowater_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_e128;
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(0x0049_faf0, &args![this, 1u32]);
}

// Typed from 004a0eb0
pub fn ni_pointer_construct(e: &mut Engine, this: Ptr, base_argument: u32) -> Ptr {
    const CULLING_PROCESS_VTABLE: u32 = 0x0101_e2ec;
    const OFFSET_90: u32 = 0x90;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    e.call(0x00a6_9400, &args![this, base_argument]);
    let at = this.addr();
    e.mem.set_u32(at, CULLING_PROCESS_VTABLE);
    e.mem.set_u32(at + OFFSET_90, 0);
    e.mem.set_u32(at + FIELD_BC, 0);
    e.mem.set_u32(at + FIELD_C0, 0);
    e.call(0x0063_3c90, &args![at + FIELD_C4, 0u32]);
    this
}

// Typed from 004a2cf0
pub fn bgsdecalmanager_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    let slot = this.addr() + FIELD_C;
    e.call(0x0066_b0d0, &args![slot, 0u32]);
    e.call(0x0045_cec0, &args![slot]);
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
    e.call(0x0062_e230, &args![this, storage, argument, ARGUMENT_4]);
    e.call(
        0x0040_1050,
        &args![storage, ARGUMENT_2, ARGUMENT_3, HIT_CONSTRUCTOR],
    );
    this
}

// Typed from 004a47b0
pub fn bgsdecalmanager_destruct_2(e: &mut Engine, this: Ptr) {
    e.call(0x004e_d900, &args![this]);
    e.call(0x0048_3710, &args![this]);
}

// Typed from 004aaef0
pub fn model_loader_invoke(e: &mut Engine, this: Ptr) {
    let first = e.mem.u32(this.addr());
    e.call(0x004a_fb80, &args![first]);
}

// Typed from 004aaf10
pub fn model_loader_invoke_2(e: &mut Engine, this: Ptr) {
    let first = e.mem.u32(this.addr());
    e.call(0x004a_fba0, &args![first]);
}

// Typed from 004add70
pub fn bipedanim_call_member_field_9c(e: &mut Engine, node: Ptr) {
    const FIELD_9C: u32 = 0x9c;
    let array = node.byte_add(FIELD_9C);
    e.call(0x004a_fc80, &args![array]);
    e.call(0x004a_fe50, &args![array]);
}

// Typed from 004af880
pub fn bipedanim_set_field_43(e: &mut Engine, this: Ptr) {
    const OFFSET_43: u32 = 0x43;
    let address = this.addr().wrapping_add(OFFSET_43);
    let value = e.mem.u8(address);
    e.mem.set_u8(address, value);
}

// Typed from 004afb20
pub fn bipedanim_destruct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const CLONE_MAP_VTABLE: u32 = 0x0101_fb8c;
    e.call(0x004a_ff30, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), CLONE_MAP_VTABLE);
    this
}

// Typed from 004afb50
pub fn bipedanim_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const PROCESS_MAP_VTABLE: u32 = 0x0101_fbac;
    e.call(0x004b_0030, &args![this, hash_size]);
    e.mem.set_u32(this.addr(), PROCESS_MAP_VTABLE);
    this
}

// Typed from 004afb80
pub fn bipedanim_call_member_recursive_lock_enter(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    e.call(0x0040_fbf0, &args![this.byte_add(OFFSET_20), 0u32]);
}

// Typed from 004afba0
pub fn bipedanim_release(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    e.call(0x0040_fba0, &args![this.byte_add(OFFSET_20)]);
}

// Typed from 004afc20
pub fn bipedanim_destruct_2(e: &mut Engine, this: Ptr) {
    const NODE_ARRAY_VTABLE: u32 = 0x0101_fbcc;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), NODE_ARRAY_VTABLE);
    let block = e.mem.u32(this.addr().wrapping_add(OFFSET_4));
    e.call(0x004b_0220, &args![block]);
}

// Typed from 004affa0
pub fn bipedanim_destruct_3(e: &mut Engine, this: Ptr) {
    const CLONE_MAP_VTABLE: u32 = 0x0101_fb8c;
    e.mem.set_u32(this.addr(), CLONE_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004b_0000, &args![this]);
}

// Typed from 004b00a0
pub fn bipedanim_destruct_4(e: &mut Engine, this: Ptr) {
    const PROCESS_MAP_VTABLE: u32 = 0x0101_fbac;
    e.mem.set_u32(this.addr(), PROCESS_MAP_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x004b_0100, &args![this]);
}

// Typed from 004b0130
pub fn ni_t_pointer_map_tes_object_refr_p_bool_delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u8(item.addr() + OFFSET_8, 0);
    e.call(0x0045_cee0, &args![this.addr() + FIELD_C, item]);
}

// Typed from 004d9380
pub fn ragdolldata_clear(e: &mut Engine, this: Ptr) {
    const P_BONE_ARRAY: u32 = 4;
    let bones = e.mem.u32(this.addr() + P_BONE_ARRAY);
    e.call(0x0040_1030, &args![bones]);
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u32(this.addr() + P_BONE_ARRAY, 0);
}

// Typed from 004dcce0
pub fn renderer_query_callee(e: &mut Engine, this: Ptr) -> u16 {
    const OFFSET_450: u32 = 0x450;
    e.call(0x0065_8930, &args![this.byte_add(OFFSET_450)]).u16()
}

// Typed from 004dd2a0
pub fn renderer_query_adl_free_slot(e: &mut Engine, slot: Ptr) -> u32 {
    e.call(0x004d_d270, &args![slot]);
    1u32
}

// Typed from 004eba20
pub fn image_space_effect_param_image_space_effect_param(e: &mut Engine, this: u32) -> u32 {
    const IMAGE_SPACE_EFFECT_PARAM_VTABLE: u32 = 0x0102_31cc;
    const OFFSET_4: u32 = 4;
    const OFFSET_14: u32 = 0x14;
    e.mem.set_u32(this, IMAGE_SPACE_EFFECT_PARAM_VTABLE);
    e.call(0x004e_dc90, &args![this + OFFSET_4, 0u32, 1u32]);
    e.call(0x004e_dcf0, &args![this + OFFSET_14, 0u32, 1u32]);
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
    e.call(0x0063_3c90, &args![this + OFFSET_4, 0u32]);
    e.mem.set_u32(this + OFFSET_8, 0);
    e.mem.set_u32(this + FIELD_C, 0);
    this
}

// Typed from 004ed110
pub fn teswater_query_memory_copy(e: &mut Engine, this: u32, source: u32) -> u32 {
    const ARGUMENT_3: u32 = 0x40;
    e.call(0x00ec_44d0, &args![this, source, ARGUMENT_3]);
    this
}

// Typed from 004ed780
pub fn teswater_query_setting_store_float(e: &mut Engine, this: u32, value: f32) -> u32 {
    e.call(0x004d_e290, &args![this, value]);
    this
}

// Typed from 004ed800
pub fn teswater_construct(e: &mut Engine, this: u32, size: u32) -> u32 {
    const WADING_MAP_VTABLE: u32 = 0x0102_3234;
    e.call(0x004e_db60, &args![this, size]);
    e.mem.set_u32(this, WADING_MAP_VTABLE);
    this
}

// Typed from 004edc90
pub fn teswater_construct_2(e: &mut Engine, this: u32, first: u32, second: u32) -> u32 {
    const VTABLE: u32 = 0x0102_32bc;
    e.call(0x004e_df70, &args![this, first, second]);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 004edcf0
pub fn teswater_install_table_and_call(e: &mut Engine, this: u32, first: u32, second: u32) -> u32 {
    const VTABLE: u32 = 0x0102_32cc;
    e.call(0x004e_dfe0, &args![this, first, second]);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00527c00
pub fn exteriorcellloader_construct(e: &mut Engine, this: Ptr, loader: Ptr, data: Ptr) -> Ptr {
    const TASK_VTABLE: u32 = 0x0102_d028;
    const OFFSET_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    e.call(0x0044_0540, &args![this, 0u32]);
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
    e.call(0x0040_1030, &args![data]);
    e.call(0x0044_0640, &args![this]);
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
    e.call(0x0066_b0d0, &args![this.byte_add(OFFSET_10), 0u32]);
    e.call(0x0045_cec0, &args![this.byte_add(OFFSET_10)]);
    e.call(0x00a5_d3d0, &args![this]);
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
    e.call(0x00aa_10f0, &args![data]);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.call(0x00a7_b300, &args![this]);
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
    e.call(0x00b6_00e0, &args![this]);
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
    e.call(0x004e_de70, &args![table]);
}

// Typed from 00540a10
pub fn tesland_destruct_3(e: &mut Engine, this: Ptr) {
    const MAP_BASE_VTABLE: u32 = 0x0102_e47c;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    let table = e.mem.u32(this.addr() + OFFSET_8);
    e.call(0x00aa_10f0, &args![table]);
}

// Typed from 00541a60
pub fn nav_mesh_array_destruct(e: &mut Engine, this: Ptr) {
    e.call(0x0069_bca0, &args![this]);
    e.call(0x0042_f830, &args![this]);
}

// Typed from 00546890
pub fn tesobjectcell_construct(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> Ptr {
    e.call(0x0062_40d0, &args![this]);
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
    e.call(0x0044_0540, &args![this, ARGUMENT_2]);
    e.mem
        .set_u32(this.addr(), CHECK_WITHIN_MULTI_BOUND_TASK_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_18, reference.addr());
    e.call(0x0063_3c90, &args![this.byte_add(FIELD_1C), node]);
    e.call(0x0063_3c90, &args![this.byte_add(OFFSET_20), 0u32]);
    e.mem.set_u8(this.addr() + OFFSET_24, 0);
    let multi_bound = e.call(0x0056_9920, &args![reference]).u32();
    e.call(0x0066_b0d0, &args![this.byte_add(OFFSET_20), multi_bound]);
    this
}

// Typed from 0054ab60
pub fn tesobjectcell_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    e.call(0x0045_cec0, &args![this.byte_add(OFFSET_20)]);
    e.call(0x0045_cec0, &args![this.byte_add(FIELD_1C)]);
    e.call(0x0044_0640, &args![this]);
}

// Typed from 0054acf0
pub fn tesobjectcell_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.call(0x0063_3c90, &args![this, 0u32]);
    e.call(0x0063_3c90, &args![this.byte_add(OFFSET_4), 0u32]);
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
    e.call(0x0055_9a40, &args![this, source]);
    e.call(
        0x0055_9a40,
        &args![this.byte_add(OFFSET_4), source.byte_add(OFFSET_4)],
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
    e.call(0x0047_6ae0, &args![this, 0u32]);
}

// Typed from 00554590
pub fn tesobjectcell_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const WIND_LISTENER_VTABLE: u32 = 0x0102_f10c;
    e.call(0x00c7_4760, &args![this]);
    e.mem.set_u32(this.addr(), WIND_LISTENER_VTABLE);
    this
}

// Typed from 005545f0
pub fn tesobjectcell_destruct_2(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    e.call(0x004e_e840, &args![this.byte_add(FIELD_C)]);
    e.call(0x0055_4650, &args![this]);
}

// Typed from 00558d40
pub fn tesobjectcell_construct_3(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const SMALL_CLASS_VTABLE_A: u32 = 0x0102_f2f8;
    e.call(0x0055_8eb0, &args![this, size]);
    e.mem.set_u32(this.addr(), SMALL_CLASS_VTABLE_A);
    this
}

// Typed from 00558d70
pub fn tesobjectcell_construct_4(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const SMALL_CLASS_VTABLE_B: u32 = 0x0102_f318;
    e.call(0x0055_8fb0, &args![this, size]);
    e.mem.set_u32(this.addr(), SMALL_CLASS_VTABLE_B);
    this
}

// Typed from 00558da0
pub fn tesobjectcell_construct_5(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const SMALL_CLASS_VTABLE_C: u32 = 0x0102_f338;
    e.call(0x0055_90b0, &args![this, size]);
    e.mem.set_u32(this.addr(), SMALL_CLASS_VTABLE_C);
    this
}

// Typed from 00559460
pub fn tesobjectcell_destruct_3(e: &mut Engine, this: Ptr) {
    const NI_T_ARRAY_VTABLE: u32 = 0x0102_f3b8;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), NI_T_ARRAY_VTABLE);
    let buffer = e.mem.u32(this.addr() + M_P_BASE);
    e.call(0x004e_de70, &args![buffer]);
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
    e.call(0x006e_5cc0, &args![this, other]);
    e.call(
        0x006e_5cc0,
        &args![this.byte_add(OFFSET_4), other.byte_add(OFFSET_4)],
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
    e.call(0x006b_8310, &args![this.byte_add(OFFSET_8), node]);
}

// Typed from 00559df0
pub fn tesobjectcell_destruct_4(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_BASE_REFERENCE_REFERENCE_VTABLE: u32 = 0x0102_f428;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem
        .set_u32(this.addr(), NI_T_MAP_BASE_REFERENCE_REFERENCE_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    let table = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    e.call(0x00aa_10f0, &args![table]);
}

// Typed from 00559ff0
pub fn tesobjectcell_destruct_5(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_BASE_QUEUED_ATTACH_VTABLE: u32 = 0x0102_f468;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem
        .set_u32(this.addr(), NI_T_MAP_BASE_QUEUED_ATTACH_VTABLE);
    e.call(0x0043_8af0, &args![this]);
    let table = e.mem.u32(this.addr() + M_PPK_HASH_TABLE);
    e.call(0x00aa_10f0, &args![table]);
}

// Typed from 0055a0c0
pub fn tesobjectcell_construct_6(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    const B_FIRST_AVAIL: u32 = 8;
    e.call(0x0063_3c90, &args![this, 0u32]);
    e.call(0x0063_3c90, &args![this.byte_add(OFFSET_4), 0u32]);
    e.mem.set_u8(this.addr() + B_FIRST_AVAIL, 0);
    this
}

// Typed from 0055a220
pub fn tesobjectcell_construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0055_a270, &args![this]);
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
    e.call(0x0043_0a90, &args![record, 1u32]);
}

// Typed from 0056df00
pub fn tesobjectrefr_query(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0062_1990, &args![this]);
    this
}

// Typed from 0056e090
pub fn tesobjectrefr_query_2(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0056_e0b0, &args![this]);
    this
}

// Typed from 0056e140
pub fn tesobjectrefr_update_field_10(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_28: u32 = 0x28;
    e.call(0x004b_4fc0, &args![this]);
    e.call(0x004b_4fc0, &args![this.addr() + OFFSET_10]);
    e.call(0x004b_4fc0, &args![this.addr() + OFFSET_20]);
    e.mem.set_f32(this.addr(), 1.0);
    e.mem.set_f32(this.addr() + OFFSET_14, 1.0);
    e.mem.set_f32(this.addr() + OFFSET_28, 1.0);
}

// Typed from 0056e2a0
pub fn tesobjectrefr_query_field_10(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_10: u32 = 0x10;
    const OFFSET_20: u32 = 0x20;
    e.call(0x004b_4fa0, &args![this]);
    e.call(0x004b_4fa0, &args![this.addr() + OFFSET_10]);
    e.call(0x004b_4fa0, &args![this.addr() + OFFSET_20]);
    this
}

// Typed from 0056e900
pub fn tesobjectrefr_query_3(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x004b_5020, &args![this]);
    this
}

// Typed from 005770e0
pub fn tesobjectrefr_query_in_order(e: &mut Engine, this: Ptr, column: u32, row: u32) -> u32 {
    let row_address = e.call(0x004b_4cf0, &args![this, row]).u32();
    e.call(0x0056_0d30, &args![row_address, column]).u32()
}

// Typed from 0057a870
pub fn tesobjectrefr_construct_2(e: &mut Engine, this: Ptr, wrapped: u32) -> Ptr {
    const RECORD_TYPE_0X6D: u32 = 0x6d;
    const VTABLE_SAY_TO_RECORD: u32 = 0x0103_0f14;
    const FIELD_C: u32 = 0xc;
    e.call(0x0040_ec80, &args![this, RECORD_TYPE_0X6D]);
    e.mem.set_u32(this.addr(), VTABLE_SAY_TO_RECORD);
    e.mem.set_u32(this.addr() + FIELD_C, wrapped);
    this
}

// Typed from 0057a960
pub fn tesobjectrefr_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_ANIM_NOTE_RECEIVER: u32 = 0x0101_fc74;
    const OFFSET_8: u32 = 8;
    e.call(0x0057_a9d0, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_ANIM_NOTE_RECEIVER);
    e.call(0x0057_c700, &args![this.addr() + OFFSET_8, 0u32, 1u32]);
    this
}

// Typed from 0057b1d0
pub fn tesobjectrefr_update_field_53c(e: &mut Engine, this: Ptr, height: f32) {
    const FIELD_53C: u32 = 0x53c;
    let converted = e.call(0x004a_3e90, &args![height]).f32();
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
    e.call(0x0063_3c90, &args![this.addr() + OFFSET_14, 0u32]);
    e.call(0x0063_3c90, &args![this.addr() + OFFSET_18, 0u32]);
    this
}

// Typed from 0057c3a0
pub fn ni_pointer_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_14: u32 = 0x14;
    e.call(0x0045_cec0, &args![this.addr() + OFFSET_18]);
    e.call(0x0045_cec0, &args![this.addr() + OFFSET_14]);
}

// Typed from 0057c440
pub fn tesobjectrefr_construct_4(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const VTABLE_BS_MAP_REFR_BOOL: u32 = 0x0103_0f4c;
    e.call(0x0055_9b40, &args![this, size]);
    e.mem.set_u32(this.addr(), VTABLE_BS_MAP_REFR_BOOL);
    this
}

// Typed from 0057c530
pub fn tesobjectrefr_invoke_in_order(e: &mut Engine, this: Ptr) {
    e.call(0x0057_caf0, &args![this]);
    e.call(0x0048_3710, &args![this]);
}

// Typed from 0057c590
pub fn ni_t_pointer_list_base_add_tail(e: &mut Engine, this: Ptr, item: u32) {
    const OFFSET_8: u32 = 8;
    let node = e.call(0x0049_fa80, &args![this]).u32();
    e.call(0x006e_5cc0, &args![node + OFFSET_8, item]);
    e.call(0x0055_9a70, &args![this, node]);
}

// Typed from 0057c700
pub fn ni_t_primitive_array_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const VTABLE_NI_PRIMITIVE_ARRAY_NOTE_TYPE: u32 = 0x0103_0fac;
    e.call(0x0057_cb70, &args![this, first, second]);
    e.mem
        .set_u32(this.addr(), VTABLE_NI_PRIMITIVE_ARRAY_NOTE_TYPE);
    this
}

// Typed from 0057c780
pub fn tesobjectrefr_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_BS_MAP_REFR_BOOL: u32 = 0x0103_0f4c;
    e.mem.set_u32(this.addr(), VTABLE_BS_MAP_REFR_BOOL);
    e.call(0x0043_8af0, &args![this]);
    e.call(0x0055_96a0, &args![this]);
}

// Typed from 0057c930
pub fn tesobjectrefr_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_NI_MAP_BASE_REFR_BOOL: u32 = 0x0103_0fb4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_NI_MAP_BASE_REFR_BOOL);
    e.call(0x0043_8af0, &args![this]);
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    e.call(0x00aa_10f0, &args![buckets]);
}

// Typed from 0057ca30
pub fn tesobjectrefr_destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE_NI_MAP_BASE_UINT_BOOL: u32 = 0x0103_0fd4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_NI_MAP_BASE_UINT_BOOL);
    e.call(0x0043_8af0, &args![this]);
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    e.call(0x00aa_10f0, &args![buckets]);
}

// Typed from 0086d490
pub fn tes_object_refr_set_angle_on_reference(e: &mut Engine, this: Ptr, angle: Ptr) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    let base = angle.addr();
    let x = e.mem.u32(base);
    let y = e.mem.u32(base + OFFSET_4);
    let z = e.mem.u32(base + OFFSET_8);
    e.call(0x0057_5700, &args![this, x, y, z]);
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
        entry!(0x004a_0eb0, ni_pointer_construct(Ptr, u32) -> Ptr),
        entry!(0x004a_2cf0, bgsdecalmanager_destruct(Ptr)),
        entry!(0x004a_3b50, bgsdecalmanager_set_field_4(Ptr)),
        entry!(0x004a_3fb0, clear_p_all_collector(Ptr, Ptr)),
        entry!(0x004a_4730, bgsdecalmanager_construct(Ptr, u32) -> Ptr),
        entry!(0x004a_47b0, bgsdecalmanager_destruct_2(Ptr)),
        entry!(0x004a_aef0, model_loader_invoke(Ptr)),
        entry!(0x004a_af10, model_loader_invoke_2(Ptr)),
        entry!(0x004a_dd70, bipedanim_call_member_field_9c(Ptr)),
        entry!(0x004a_f880, bipedanim_set_field_43(Ptr)),
        entry!(0x004a_fb20, bipedanim_destruct(Ptr, u32) -> Ptr),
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
