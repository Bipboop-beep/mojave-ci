//! Havok rigid body serialization in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkprismaticconstraint_group;
pub mod bhkprismaticconstraint_record;
pub mod bhkragdollconstraint_conversion;
pub mod bhkragdollconstraint_dispatch;
pub mod bhkragdollconstraint_link;
pub mod bhkragdollconstraint_object;
pub mod bhkragdolllimitsconstraint_group;
pub mod bhkragdolllimitsconstraint_object;
pub mod bhkragdollpenetrationutil_agent;
pub mod bhkragdollpenetrationutil_dispatch;
pub mod bhkragdollpenetrationutil_link;
pub mod bhkragdollpenetrationutil_object;
pub mod bhkragdollpenetrationutil_record;
pub mod bhkragdollpenetrationutil_service;
pub mod bhkrefobject_sdk;
pub mod bhkrigidbodyt_dispatch;
pub mod bhkrigidbodyt_object;
pub mod bhkrigidbodyt_service;
pub mod bhkserializable_dispatch;
pub mod bhkserializable_object;
pub mod bhkserializable_state;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c8_7600,bhkserializable_object::bhk_serializable_copy_members(Ptr, Ptr, Ptr)),
entry!(0x00c8_7710,bhkserializable_dispatch::bhk_serializable_load_c_info(Ptr, Ptr) -> u32),
entry!(0x00c8_7850,bhkserializable_state::bhk_serializable_save_binary(Ptr, Ptr)),
entry!(0x00c8_7de0,bhkrefobject_sdk::bhk_ref_object_get_viewer_strings(Ptr, u32)),
entry!(0x00ca_0cd0,bhkragdollpenetrationutil_object::restarting_detection_marks_every_system_and_resets_the_timer(Ptr<BhkRagdollPenetrationUtil>)),
entry!(0x00ca_0d40,bhkragdollpenetrationutil_dispatch::the_array_destructor_frees_the_buffer_through_the_static_slot(Ptr)),
entry!(0x00ca_0dc0,bhkragdollpenetrationutil_record::construction_empties_the_util_and_keeps_its_group(Ptr<BhkRagdollPenetrationUtil>) -> Ptr<BhkRagdollPenetrationUtil>),
entry!(0x00ca_0e60,bhkragdollpenetrationutil_object::copying_an_array_resizes_the_target_and_copies_the_words(Ptr, Ptr)),
entry!(0x00ca_0f00,bhkragdollpenetrationutil_dispatch::collecting_visits_the_children_and_grows_a_full_list(Ptr, u32, u32)),
entry!(0x00ca_1080,bhkragdollpenetrationutil_link::the_filter_pushes_the_second_field_of_entries_that_fail_both_tests(Ptr, Ptr, Ptr)),
entry!(0x00ca_11e0,bhkragdollpenetrationutil_dispatch::gathering_collects_the_items_and_the_body(Ptr, u32, u32, u32)),
entry!(0x00ca_1410,bhkragdollpenetrationutil_link::bhk_ragdoll_penetration_util_update(Ptr<BhkRagdollPenetrationUtil>)),
entry!(0x00ca_1f00,bhkragdollpenetrationutil_service::the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(Ptr, u32, u32, u32)),
entry!(0x00ca_1fb0,bhkragdollpenetrationutil_dispatch::emptying_the_penetration_array_destroys_items_and_frees_owned_buffers(Ptr)),
entry!(0x00ca_20e0,bhkragdollpenetrationutil_link::bhk_ragdoll_penetration_util_clear(Ptr<BhkRagdollPenetrationUtil>)),
entry!(0x00ca_2140,bhkragdollpenetrationutil_link::the_destructor_body_clears_and_ends_with_the_interface_vtable(Ptr<BhkRagdollPenetrationUtil>)),
entry!(0x00ca_21c0,bhkragdollpenetrationutil_agent::bhk_ragdoll_penetration_util_create_skeleton_for_ragdoll(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00cb_30d0,bhkrigidbodyt_dispatch::bhk_rigid_body_t_copy_members(Ptr, u32, u32)),
entry!(0x00cb_3480,bhkrigidbodyt_object::bhk_rigid_body_t_set_position(Ptr, Ptr)),
entry!(0x00cb_3570,bhkrigidbodyt_object::bhk_rigid_body_t_set_pos_rot(Ptr, Ptr, Ptr)),
entry!(0x00cb_3650,bhkrigidbodyt_object::bhk_rigid_body_t_create_display_geometry(Ptr, u32) -> u32),
entry!(0x00cb_39d0,bhkrigidbodyt_service::allocates_an_aligned_block_and_constructs_it() -> Ptr),
entry!(0x00cb_3b20,bhkrigidbodyt_object::bhk_rigid_body_t_get_viewer_strings(Ptr, Ptr)),
entry!(0x00cb_d9e0,bhkragdollconstraint_dispatch::hk_hinge_constraint_cinfo_apply_scale(f32, Ptr)),
entry!(0x00cc_60b0,bhkragdolllimitsconstraint_object::new_builds_the_object_and_counts_it_or_answers_zero() -> u32),
entry!(0x00cc_6140,bhkragdolllimitsconstraint_object::bhk_ragdoll_limits_constraint_create_clone(Ptr, u32) -> u32),
entry!(0x00cc_61f0,bhkragdolllimitsconstraint_group::hk_ragdoll_limits_constraint_cinfo_load_binary(Ptr, Ptr)),
entry!(0x00cc_63e0,bhkragdolllimitsconstraint_group::hk_ragdoll_limits_constraint_cinfo_save_binary(Ptr, Ptr)),
entry!(0x00cc_6540,bhkragdolllimitsconstraint_object::hk_ragdoll_limits_constraint_cinfo_get_viewer_strings(Ptr, Ptr)),
entry!(0x00cc_67a0,bhkragdollconstraint_object::factory_builds_the_object_or_answers_null() -> Ptr),
entry!(0x00cc_69d0,bhkragdollconstraint_conversion::bhk_ragdoll_constraint_create_clone(Ptr, u32) -> Ptr),
entry!(0x00cc_6b80,bhkragdollconstraint_link::hk_ragdoll_constraint_cinfo_load_binary(Ptr, Ptr)),
entry!(0x00cc_6ef0,bhkragdollconstraint_conversion::hk_ragdoll_constraint_cinfo_save_binary(Ptr, Ptr)),
entry!(0x00cc_7090,bhkragdollconstraint_conversion::hk_ragdoll_constraint_cinfo_get_viewer_strings(Ptr, u32)),
entry!(0x00cc_75b0,bhkprismaticconstraint_record::bhk_prismatic_constraint_init(Ptr<BhkPrismaticConstraint>, Ptr)),
entry!(0x00cc_7600,bhkprismaticconstraint_record::bhk_prismatic_constraint_clone_data(Ptr<PrismaticCinfo>, Ptr, Ptr)),
entry!(0x00cc_7a40,bhkprismaticconstraint_record::bhk_prismatic_constraint_load_binary(Ptr<PrismaticCinfo>, Ptr)),
entry!(0x00cc_7bc0,bhkprismaticconstraint_group::bhk_prismatic_constraint_save_binary(Ptr<PrismaticCinfo>, Ptr)),
]
}

crate::image! {
    pub struct BhkPrismaticConstraint / BhkPrismaticConstraintImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkRagdollPenetrationUtil / BhkRagdollPenetrationUtilImage: 0x30 {
        0x00 vtable: u32,
        0x04 activeSystemsVtable: u32,
        0x08 pActiveSystems: Ptr = u32,
        0x0c iActiveSystemsSize: u32,
        0x10 iActiveSystemsReserved: u32,
        0x14 iGroup: i32,
        0x18 bAttemptToInitializeNextUpdate: bool,
        0x19 reserved_19: [u8; 3],
        0x1c uiInitAttempts: u32,
        0x20 timerStart: u64 = [u8; 8],
        0x28 timerLimit: u64 = [u8; 8],
    }
}

crate::image! {
    pub struct ConstrainedSystem / ConstrainedSystemImage: 0x24 {
        0x00 pRoot3d: Ptr = u32,
        0x04 pRagdollInstance: Ptr = u32,
        0x08 pSkel: Ptr = u32,
        0x0c pBoundingPhantom: Ptr = u32,
        0x10 pDetectionUtil: Ptr = u32,
        0x14 penetratedBones: Ptr = u32,
        0x18 penetratedBonesSize: i32,
        0x1c penetratedBonesCapacity: u32,
        0x20 bPenetrating: bool,
        0x21 reserved_21: [u8; 3],
    }
}

crate::image! {
    pub struct DetectionInput / DetectionInputImage: 0x38 {
        0x00 skeleton: Ptr = u32,
        0x04 firstData: Ptr = u32,
        0x08 firstSize: i32,
        0x0c firstCapacity: u32,
        0x10 poseData: Ptr = u32,
        0x14 poseSize: i32,
        0x18 poseCapacity: u32,
        0x1c boneFlagsData: Ptr = u32,
        0x20 boneFlagsSize: i32,
        0x24 boneFlagsCapacity: u32,
        0x28 flagA: u8,
        0x29 flagB: u8,
        0x2a reserved_2a: [u8; 2],
        0x2c wordsData: Ptr = u32,
        0x30 wordsSize: i32,
        0x34 wordsCapacity: u32,
    }
}

crate::image! {
    pub struct PrismaticCinfo / PrismaticCinfoImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 data: Ptr = u32,
        0x8 reserved_8: [u8; 12],
    }
}
