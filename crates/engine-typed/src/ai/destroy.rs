//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 0063fa90
pub fn lip_task_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0090_5c30;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8370
pub fn destroy_008c8370(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_83a0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8400
pub fn detection_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_8430;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8860
pub fn animation_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_8890;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c89d0
pub fn actor_update_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_8a00;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8b20
pub fn package_update_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_8b50;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c9050
pub fn actors_script_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_9080;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c91a0
pub fn movement_task_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_91d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c9ec0
pub fn thread_context_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_9ef0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008ca410
pub fn ai_task_message_pool_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_a350;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008ca540
pub fn message_queue_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_a500;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008ca710
pub fn common_message_queue_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x008c_a480;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008d1620
pub fn bs_player_distance_check_controller_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x3c;
    const DESTRUCTOR: u32 = 0x008d_1650;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 008d44d0
pub fn destroy_008d44d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x008d_45f0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008d9890
pub fn high_process_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x008d_98e0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008d9f70
pub fn muzzle_flash_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009b_adc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008df980
pub fn destroy_008df980(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x1c;
    const DESTRUCTOR: u32 = 0x008d_f9b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 008f25e0
pub fn destroy_008f25e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_b660;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00905690
pub fn destroy_00905690(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0090_5650;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00905930
pub fn bst_common_ll_message_queue_actor_pathing_message_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0090_55c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00905960
pub fn bs_simple_array_tes_idle_form_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0090_5910;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009145e0
pub fn middle_high_process_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0091_4610;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00914ab0
pub fn destroy_00914ab0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0091_4ae0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00915790
pub fn destroy_00915790(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0091_57c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00937130
pub fn destroy_00937130(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0093_7f40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009398a0
pub fn player_character_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0093_98d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096a700
pub fn destroy_0096a700(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0096_a730;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096a780
pub fn destroy_0096a780(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0096_a750;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096af60
pub fn destroy_0096af60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0096_ad00;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096af90
pub fn destroy_0096af90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0096_a930;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00978f40
pub fn destroy_00978f40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0097_8f70;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097ab00
pub fn destroy_0097ab00(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0097_9c80;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097d740
pub fn destroy_0097d740(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0097_d770;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097d960
pub fn destroy_0097d960(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0099_7aa0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097e460
pub fn combat_planner_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0097_e3e0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097fc40
pub fn destroy_0097fc40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0099_3f70;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009825b0
pub fn bs_simple_array_combat_procedure_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_2460;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009825e0
pub fn a_star_search_combat_plan_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_2530;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00983100
pub fn combat_cover_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_3130;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00983250
pub fn destroy_00983250(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_2d10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009836a0
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_3820;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009838b0
pub fn bs_simple_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_3700;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009838e0
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_3880;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00984af0
pub fn destroy_00984af0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_4290;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00991050
pub fn destroy_00991050(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0099_1150;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009914d0
pub fn destroy_009914d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0098_5f90;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993850
pub fn ni_t_map_actor_int64_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0099_3b60;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993c40
pub fn destroy_00993c40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0099_3880;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993c70
pub fn destroy_00993c70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0099_1130;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993ca0
pub fn ni_t_map_base_actor_int64_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0099_3bc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a3ec0
pub fn combat_target_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009a_3ef0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a3fb0
pub fn destroy_009a3fb0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009a_3db0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a42c0
pub fn ni_tmap_actor_combat_target_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009a_4420;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a44b0
pub fn ni_tmap_base_actor_combat_target_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009a_4480;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ac1d0
pub fn destroy_009ac1d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009a_c5a0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ac910
pub fn destroy_009ac910(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009a_c940;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ae250
pub fn destroy_009ae250(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x40;
    const DESTRUCTOR: u32 = 0x00cb_c920;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 009b79f0
pub fn bs_simple_array_body_part_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009b_7970;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ba520
pub fn bhk_hinge_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x10;
    const DESTRUCTOR: u32 = 0x00cb_d970;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 009ca710
pub fn destroy_009ca710(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009c_a740;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009caeb0
pub fn destroy_009caeb0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009c_afa0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009d5b10
pub fn destroy_009d5b10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009d_5b40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009d8c10
pub fn destroy_009d8c10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009d_8c40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009da770
pub fn destroy_009da770(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009d_a7a0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009daa60
pub fn destroy_009daa60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009d_aa90;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009dfe10
pub fn actor_path_handler_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009d_fed0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e0160
pub fn detailed_actor_path_handler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_03e0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e9be0
pub fn destroy_009e9be0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_9c10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e9c60
pub fn destroy_009e9c60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_9c30;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e9e00
pub fn player_mover_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_9e30;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ea740
pub fn virtual_actor_path_handler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_a7c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ec640
pub fn destroy_009ec640(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_c700;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ed0a0
pub fn destroy_009ed0a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_d330;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009edd50
pub fn destroy_009edd50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009e_df40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f0980
pub fn escort_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_09b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f1090
pub fn destroy_009f1090(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_10c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f2800
pub fn guard_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_2830;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f2a40
pub fn patrol_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_2a70;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f3a40
pub fn sand_box_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_3a70;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f6430
pub fn bs_simple_array_sand_box_choice_list_item_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_61e0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f6680
pub fn destroy_009f6680(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_67b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f73e0
pub fn destroy_009f73e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_7410;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f8db0
pub fn bs_simple_array_spectator_threat_info_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_8b10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f9180
pub fn destroy_009f9180(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_6c90;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f9220
pub fn destroy_009f9220(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x009f_9450;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_fa90, lip_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_8370, destroy_008c8370(Ptr, u32) -> Ptr),
        entry!(0x008c_8400, detection_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_8860, animation_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_89d0, actor_update_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_8b20, package_update_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_9050, actors_script_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_91a0, movement_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_9ec0, thread_context_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_a410, ai_task_message_pool_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_a540, message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_a710, common_message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_1620, bs_player_distance_check_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_44d0, destroy_008d44d0(Ptr, u32) -> Ptr),
        entry!(0x008d_9890, high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_9f70, muzzle_flash_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_f980, destroy_008df980(Ptr, u32) -> Ptr),
        entry!(0x008f_25e0, destroy_008f25e0(Ptr, u32) -> Ptr),
        entry!(0x0090_5690, destroy_00905690(Ptr, u32) -> Ptr),
        entry!(0x0090_5930, bst_common_ll_message_queue_actor_pathing_message_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0090_5960, bs_simple_array_tes_idle_form_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0091_45e0, middle_high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0091_4ab0, destroy_00914ab0(Ptr, u32) -> Ptr),
        entry!(0x0091_5790, destroy_00915790(Ptr, u32) -> Ptr),
        entry!(0x0093_7130, destroy_00937130(Ptr, u32) -> Ptr),
        entry!(0x0093_98a0, player_character_vector_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0096_a700, destroy_0096a700(Ptr, u32) -> Ptr),
        entry!(0x0096_a780, destroy_0096a780(Ptr, u32) -> Ptr),
        entry!(0x0096_af60, destroy_0096af60(Ptr, u32) -> Ptr),
        entry!(0x0096_af90, destroy_0096af90(Ptr, u32) -> Ptr),
        entry!(0x0097_8f40, destroy_00978f40(Ptr, u32) -> Ptr),
        entry!(0x0097_ab00, destroy_0097ab00(Ptr, u32) -> Ptr),
        entry!(0x0097_d740, destroy_0097d740(Ptr, u32) -> Ptr),
        entry!(0x0097_d960, destroy_0097d960(Ptr, u32) -> Ptr),
        entry!(0x0097_e460, combat_planner_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0097_fc40, destroy_0097fc40(Ptr, u32) -> Ptr),
        entry!(0x0098_25b0, bs_simple_array_combat_procedure_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_25e0, a_star_search_combat_plan_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_3100, combat_cover_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_3250, destroy_00983250(Ptr, u32) -> Ptr),
        entry!(0x0098_36a0, ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_38b0, bs_simple_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_38e0, ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_4af0, destroy_00984af0(Ptr, u32) -> Ptr),
        entry!(0x0099_1050, destroy_00991050(Ptr, u32) -> Ptr),
        entry!(0x0099_14d0, destroy_009914d0(Ptr, u32) -> Ptr),
        entry!(0x0099_3850, ni_t_map_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_3c40, destroy_00993c40(Ptr, u32) -> Ptr),
        entry!(0x0099_3c70, destroy_00993c70(Ptr, u32) -> Ptr),
        entry!(0x0099_3ca0, ni_t_map_base_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_3ec0, combat_target_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_3fb0, destroy_009a3fb0(Ptr, u32) -> Ptr),
        entry!(0x009a_42c0, ni_tmap_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_44b0, ni_tmap_base_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_c1d0, destroy_009ac1d0(Ptr, u32) -> Ptr),
        entry!(0x009a_c910, destroy_009ac910(Ptr, u32) -> Ptr),
        entry!(0x009a_e250, destroy_009ae250(Ptr, u32) -> Ptr),
        entry!(0x009b_79f0, bs_simple_array_body_part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009b_a520, bhk_hinge_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009c_a710, destroy_009ca710(Ptr, u32) -> Ptr),
        entry!(0x009c_aeb0, destroy_009caeb0(Ptr, u32) -> Ptr),
        entry!(0x009d_5b10, destroy_009d5b10(Ptr, u32) -> Ptr),
        entry!(0x009d_8c10, destroy_009d8c10(Ptr, u32) -> Ptr),
        entry!(0x009d_a770, destroy_009da770(Ptr, u32) -> Ptr),
        entry!(0x009d_aa60, destroy_009daa60(Ptr, u32) -> Ptr),
        entry!(0x009d_fe10, actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_0160, detailed_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_9be0, destroy_009e9be0(Ptr, u32) -> Ptr),
        entry!(0x009e_9c60, destroy_009e9c60(Ptr, u32) -> Ptr),
        entry!(0x009e_9e00, player_mover_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_a740, virtual_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_c640, destroy_009ec640(Ptr, u32) -> Ptr),
        entry!(0x009e_d0a0, destroy_009ed0a0(Ptr, u32) -> Ptr),
        entry!(0x009e_dd50, destroy_009edd50(Ptr, u32) -> Ptr),
        entry!(0x009f_0980, escort_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_1090, destroy_009f1090(Ptr, u32) -> Ptr),
        entry!(0x009f_2800, guard_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_2a40, patrol_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_3a40, sand_box_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_6430, bs_simple_array_sand_box_choice_list_item_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_6680, destroy_009f6680(Ptr, u32) -> Ptr),
        entry!(0x009f_73e0, destroy_009f73e0(Ptr, u32) -> Ptr),
        entry!(0x009f_8db0, bs_simple_array_spectator_threat_info_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_9180, destroy_009f9180(Ptr, u32) -> Ptr),
        entry!(0x009f_9220, destroy_009f9220(Ptr, u32) -> Ptr),
    ]
}
