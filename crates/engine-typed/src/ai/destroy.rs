//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 0063fa90
pub fn lip_task_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0090_5c30,
        crate::dispatch::forward::lipsyncbackgroundmanager_forward(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8370
pub fn aitaskmanager_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_83a0,
        super::lifecycle::bs_xenon_tasklet_data_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8400
pub fn detection_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8430,
        super::operations::aitaskmanager_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8860
pub fn animation_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8890,
        super::operations::aitaskmanager_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c89d0
pub fn actor_update_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8a00,
        super::operations::aitaskmanager_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c8b20
pub fn package_update_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_8b50,
        super::operations::aitaskmanager_destruct_4(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c9050
pub fn actors_script_task_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_9080,
        super::operations::aitaskmanager_destruct_5(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c91a0
pub fn movement_task_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_91d0,
        super::operations::movement_task_data_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008c9ec0
pub fn thread_context_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_9ef0,
        super::lifecycle::thread_context_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008ca410
pub fn ai_task_message_pool_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a350,
        super::lifecycle::ai_task_message_pool_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008ca540
pub fn message_queue_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_a500,
        super::lifecycle::message_queue_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008ca710
pub fn common_message_queue_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_a480,
        crate::ai::process_tasks::common_message_queue_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008d1620
pub fn bs_player_distance_check_controller_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x3c;
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_1650,
        super::lifecycle::bsplayerdistancecheckcontroller_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 008d44d0
pub fn creature_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_45f0,
        crate::ai::process_actions::creature_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008d9890
pub fn high_process_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_98e0,
        super::active_process::destructor(e, this.cast())
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008d9f70
pub fn muzzle_flash_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_adc0,
        super::operations::muzzle_flash_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 008df980
pub fn highprocess_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x1c;
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_f9b0,
        super::lifecycle::ni_ref_object_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 008f25e0
pub fn highprocess_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::ai::FAMILY, 0x009e_b660, crate::ai::combat_coordination::crime_destructor(e, crate::word_as(this)); registers this);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00905690
pub fn highprocess_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_5650,
        super::lifecycle::highprocess_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00905930
pub fn bst_common_ll_message_queue_actor_pathing_message_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0090_55c0,
        crate::ai::process_tasks::bst_common_ll_message_queue_actor_pathing_message_destructor(
            e,
            crate::word_as(this)
        )
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00905960
pub fn bs_simple_array_tes_idle_form_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_5910,
        super::lifecycle::highprocess_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009145e0
pub fn middle_high_process_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_4610,
        crate::ai::middle_high_process::middle_high_process_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00914ab0
pub fn middlehighprocess_scalar_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0091_4ae0,
        super::lifecycle::middlehighprocess_deferred_hide_limb(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00915790
pub fn middlehighprocess_scalar_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0091_57c0,
        crate::dispatch::forward::middlehighprocess_forward_to_member_queued_file_pointer_release(
            e,
            crate::word_as(this)
        )
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00937130
pub fn modifierlist_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_7f40,
        crate::ai::combat_behavior::modifierlist_update_free(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009398a0
pub fn player_character_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_98d0,
        crate::ai::player_character::fn_009398d0(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096a700
pub fn scalar_deleting_destructor_71(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0096_a730,
        crate::dispatch::forward::forward_19(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096a780
pub fn scalar_deleting_destructor_72(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a750,
        super::lifecycle::destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096af60
pub fn scalar_deleting_destructor_73(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_ad00,
        super::lifecycle::destruct_4(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0096af90
pub fn scalar_deleting_destructor_74(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0096_a930,
        crate::dispatch::forward::forward_20(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00978f40
pub fn beam_projectile_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_8f70,
        super::lifecycle::beam_projectile_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097ab00
pub fn combataction_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9c80,
        crate::ai::run_00979510::fn_00979c80(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097d740
pub fn combatcontroller_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_d770,
        crate::ai::combat_behavior::combat_state_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097d960
pub fn combatcontroller_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_7aa0,
        super::combat_groups::combat_state_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097e460
pub fn combat_planner_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_e3e0,
        super::lifecycle::combat_planner_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0097fc40
pub fn combatcontroller_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_3f70,
        crate::ai::combat_behavior::invoke_operator_delete(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009825b0
pub fn bs_simple_array_combat_procedure_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_2460,
        super::lifecycle::combatcontroller_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009825e0
pub fn a_star_search_combat_plan_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_2530,
        super::lifecycle::combatcontroller_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00983100
pub fn combat_cover_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3130,
        super::cover::destroy_cover_map(e, this)
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00983250
pub fn combatcovermap_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_2d10,
        super::operations::combatcovermap_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009836a0
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3820,
        super::operations::ni_t_map_base_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009838b0
pub fn bs_simple_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3700,
        super::lifecycle::bs_simple_array_destruct_4(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009838e0
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3880,
        super::lifecycle::combatcovermap_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00984af0
pub fn scalar_deleting_destructor_75(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_4290,
        crate::ai::run_00984290::fn_00984290(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00991050
pub fn scalar_deleting_destructor_76(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_1150,
        super::operations::ni_pointer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009914d0
pub fn scalar_deleting_destructor_77(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(super::FAMILY, 0x0098_5f90, super::group::destroy(e, this));
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993850
pub fn ni_t_map_actor_int64_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_3b60,
        super::operations::combatmanager_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993c40
pub fn combatmanager_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_3880,
        super::lifecycle::combatmanager_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993c70
pub fn combatmanager_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_1130,
        crate::dispatch::forward::forward_22(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00993ca0
pub fn ni_t_map_base_actor_int64_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_3bc0,
        super::lifecycle::combatmanager_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a3ec0
pub fn combat_target_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_3ef0,
        crate::ai::combattargetmap::fn_009a3ef0(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a3fb0
pub fn combat_target_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_3db0,
        super::methods::combat_target_data_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a42c0
pub fn ni_tmap_actor_combat_target_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_4420,
        super::lifecycle::ni_t_map_base_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009a44b0
pub fn ni_tmap_base_actor_combat_target_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_4480,
        super::lifecycle::destruct_5(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ac1d0
pub fn explosion_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x009a_c5a0, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ac910
pub fn explosion_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_c940,
        super::lifecycle::explosion_invoke_field_8(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ae250
pub fn explosion_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x40;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_c920,
        crate::havok::shape_resources::bhk_liquid_action_destruct(e, this.cast())
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 009b79f0
pub fn bs_simple_array_body_part_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_7970,
        super::lifecycle::bs_simple_array_destruct_12(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ba520
pub fn bhk_hinge_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_d970,
        crate::havok::world_shapes::bhk_hinge_constraint_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 009ca710
pub fn combat_procedure_activate_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a740,
        super::lifecycle::combatprocedureactivateobject_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009caeb0
pub fn combat_procedure_attack_grenade_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_afa0,
        super::lifecycle::combatprocedureattackgrenade_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009d5b10
pub fn scalar_deleting_destructor_78(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_5b40,
        super::lifecycle::destruct_6(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009d8c10
pub fn combat_procedure_search_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_8c40,
        super::lifecycle::combatproceduresearch_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009da770
pub fn combat_procedure_switch_weapon_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_a7a0,
        super::lifecycle::combatprocedureswitchweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009daa60
pub fn combat_procedure_use_combat_item_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_aa90,
        super::lifecycle::combatprocedureusecombatitem_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009dfe10
pub fn actor_path_handler_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_fed0,
        super::lifecycle::actor_path_handler_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e0160
pub fn detailed_actor_path_handler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_03e0,
        super::detailed_paths::destroy_body(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e9be0
pub fn scalar_deleting_destructor_79(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009e_9c10,
        crate::dispatch::forward::forward_23(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e9c60
pub fn scalar_deleting_destructor_80(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_9c30,
        super::lifecycle::ni_t_array_actor_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009e9e00
pub fn player_mover_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_9e30,
        super::lifecycle::player_mover_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ea740
pub fn virtual_actor_path_handler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_a7c0,
        super::operations::virtual_actor_path_handler_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ec640
pub fn alarmpackage_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_c700,
        super::lifecycle::tes_package_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009ed0a0
pub fn back_up_package_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_d330,
        super::lifecycle::destruct_7(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009edd50
pub fn dialogue_package_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_df40,
        super::methods::dialogue_package_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f0980
pub fn escort_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_09b0,
        super::operations::escort_actor_package_data_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f1090
pub fn flee_package_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_10c0,
        super::operations::flee_package_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f2800
pub fn guard_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_2830,
        super::lifecycle::guardpackage_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f2a40
pub fn patrol_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_2a70,
        super::operations::actor_package_data_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f3a40
pub fn sand_box_actor_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_3a70,
        super::operations::sand_box_actor_package_data_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f6430
pub fn bs_simple_array_sand_box_choice_list_item_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_61e0,
        super::lifecycle::bs_simple_array_destruct_13(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f6680
pub fn scalar_deleting_destructor_81(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_67b0,
        super::lifecycle::search_package_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f73e0
pub fn spectatorpackage_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_7410,
        super::operations::spectator_package_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f8db0
pub fn bs_simple_array_spectator_threat_info_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_8b10,
        super::lifecycle::bs_simple_array_destruct_14(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f9180
pub fn spectator_threat_info_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_6c90,
        super::methods::destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 009f9220
pub fn trespass_package_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_9450,
        super::methods::trespass_package_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_fa90, lip_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008c_8370, aitaskmanager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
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
        entry!(0x008d_44d0, creature_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_9890, high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_9f70, muzzle_flash_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x008d_f980, highprocess_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x008f_25e0, highprocess_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0090_5690, highprocess_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0090_5930, bst_common_ll_message_queue_actor_pathing_message_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0090_5960, bs_simple_array_tes_idle_form_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0091_45e0, middle_high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0091_4ab0, middlehighprocess_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0091_5790, middlehighprocess_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0093_7130, modifierlist_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0093_98a0, player_character_vector_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0096_a700, scalar_deleting_destructor_71(Ptr, u32) -> Ptr),
        entry!(0x0096_a780, scalar_deleting_destructor_72(Ptr, u32) -> Ptr),
        entry!(0x0096_af60, scalar_deleting_destructor_73(Ptr, u32) -> Ptr),
        entry!(0x0096_af90, scalar_deleting_destructor_74(Ptr, u32) -> Ptr),
        entry!(0x0097_8f40, beam_projectile_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0097_ab00, combataction_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0097_d740, combatcontroller_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0097_d960, combatcontroller_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0097_e460, combat_planner_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0097_fc40, combatcontroller_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0098_25b0, bs_simple_array_combat_procedure_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_25e0, a_star_search_combat_plan_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_3100, combat_cover_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_3250, combatcovermap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_36a0, ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_38b0, bs_simple_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_38e0, ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_4af0, scalar_deleting_destructor_75(Ptr, u32) -> Ptr),
        entry!(0x0099_1050, scalar_deleting_destructor_76(Ptr, u32) -> Ptr),
        entry!(0x0099_14d0, scalar_deleting_destructor_77(Ptr, u32) -> Ptr),
        entry!(0x0099_3850, ni_t_map_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_3c40, combatmanager_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0099_3c70, combatmanager_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0099_3ca0, ni_t_map_base_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_3ec0, combat_target_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_3fb0, combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_42c0, ni_tmap_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_44b0, ni_tmap_base_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_c1d0, explosion_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x009a_c910, explosion_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x009a_e250, explosion_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x009b_79f0, bs_simple_array_body_part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009b_a520, bhk_hinge_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009c_a710, combat_procedure_activate_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009c_aeb0, combat_procedure_attack_grenade_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009d_5b10, scalar_deleting_destructor_78(Ptr, u32) -> Ptr),
        entry!(0x009d_8c10, combat_procedure_search_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009d_a770, combat_procedure_switch_weapon_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009d_aa60, combat_procedure_use_combat_item_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009d_fe10, actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_0160, detailed_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_9be0, scalar_deleting_destructor_79(Ptr, u32) -> Ptr),
        entry!(0x009e_9c60, scalar_deleting_destructor_80(Ptr, u32) -> Ptr),
        entry!(0x009e_9e00, player_mover_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_a740, virtual_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_c640, alarmpackage_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_d0a0, back_up_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009e_dd50, dialogue_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_0980, escort_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_1090, flee_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_2800, guard_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_2a40, patrol_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_3a40, sand_box_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_6430, bs_simple_array_sand_box_choice_list_item_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_6680, scalar_deleting_destructor_81(Ptr, u32) -> Ptr),
        entry!(0x009f_73e0, spectatorpackage_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_8db0, bs_simple_array_spectator_threat_info_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_9180, spectator_threat_info_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009f_9220, trespass_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
