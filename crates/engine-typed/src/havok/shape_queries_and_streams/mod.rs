//! Havok shape queries and streams in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkshape_geometry;
pub mod bhkshape_object;
pub mod bhkshape_query;
pub mod bhkshape_state;
pub mod bhkshapecollection_object;
pub mod bhkshapephantom_dispatch;
pub mod bhkshapephantom_service;
pub mod bhksimpleshapephantom_object;
pub mod bhkspcollisionobject_object;
pub mod bhksphererepshape_object;
pub mod bhksphereshape_object;
pub mod bhkspringaction_dispatch;
pub mod bhkspringaction_object;
pub mod bhkspringaction_service;
pub mod bhkspringaction_shape_actions;
pub mod bhkspringaction_state;
pub mod bhkspringdamperconstraintmotor_state;
pub mod bhkstiffspringconstraint_state;
pub mod bhkstream_dispatch;
pub mod bhkstream_object;
pub mod bhkstream_shape_actions;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c8_4d00,bhkshape_geometry::bhk_shape_load_binary(Ptr, Ptr)),
entry!(0x00c8_4d50,bhkshape_query::bhk_shape_save_binary(Ptr, Ptr)),
entry!(0x00c8_4fa0,bhkshape_state::bhk_shape_build_display_from_hk_geometry(Ptr, u32, Ptr, u32, u32)),
entry!(0x00c8_51c0,bhkshape_object::bhk_shape_get_viewer_strings(Ptr, Ptr)),
entry!(0x00c9_ec00,bhkshapephantom_dispatch::copies_the_transform_between_two_locks(Ptr, Ptr)),
entry!(0x00c9_ed30,bhkshapephantom_service::bhk_shape_phantom_get_viewer_strings(Ptr, Ptr)),
entry!(0x00c9_efa0,bhksimpleshapephantom_object::bhk_simple_shape_phantom_create_clone(Ptr, Ptr) -> Ptr),
entry!(0x00c9_f050,bhksimpleshapephantom_object::bhk_simple_shape_phantom_init(Ptr, Ptr)),
entry!(0x00c9_f1e0,bhksimpleshapephantom_object::calls_the_handler_of_each_element_from_the_last(Ptr, Ptr)),
entry!(0x00c9_f270,bhksimpleshapephantom_object::bhk_simple_shape_phantom_get_viewer_strings(Ptr, Ptr)),
entry!(0x00ca_05b0,bhksphererepshape_object::bhk_sphere_rep_shape_get_viewer_strings(Ptr, Ptr)),
entry!(0x00ca_0780,bhksphereshape_object::bhk_sphere_shape_create_clone(Ptr, Ptr) -> Ptr),
entry!(0x00ca_0840,bhksphereshape_object::bhk_sphere_shape_create_cinfo(Ptr<BhkSphereShape>, Ptr) -> Ptr),
entry!(0x00ca_0900,bhksphereshape_object::bhk_sphere_shape_init(Ptr, Ptr)),
entry!(0x00ca_0ac0,bhksphereshape_object::bhk_sphere_shape_get_viewer_strings(Ptr, Ptr)),
entry!(0x00cb_7790,bhkspcollisionobject_object::bhk_sp_collision_object_ni_to_hk_transform(Ptr<BhkSPCollisionObject>)),
entry!(0x00cc_2d20,bhkspringaction_shape_actions::bhk_spring_action_copy_members(Ptr, u32, u32)),
entry!(0x00cc_2dc0,bhkspringaction_shape_actions::bhk_spring_action_load_binary(Ptr, u32)),
entry!(0x00cc_2e50,bhkspringaction_state::bhk_spring_action_save_binary(Ptr, u32)),
entry!(0x00cc_2f40,bhkspringaction_dispatch::writes_the_default_cinfo(Ptr) -> Ptr),
entry!(0x00cc_2f90,bhkspringaction_service::bhk_spring_action_create_cinfo(Ptr, Ptr) -> u32),
entry!(0x00cc_31c0,bhkspringaction_object::bhk_spring_action_get_viewer_strings(Ptr, u32)),
entry!(0x00cc_59c0,bhkstiffspringconstraint_state::hk_stiff_spring_constraint_cinfo_clone_data(Ptr, u32, u32)),
entry!(0x00cd_2e50,bhkshapecollection_object::bhk_shape_collection_build_display_geometry(Ptr, u32, u32)),
entry!(0x00cd_2f10,bhkshapecollection_object::bhk_shape_collection_can_share(Ptr, Ptr) -> bool),
entry!(0x00cf_09a0,bhkstream_shape_actions::writes_ten_words_skipping_the_fourth(u32, u32)),
entry!(0x00cf_0b00,bhkstream_dispatch::reads_three_vectors_and_stores_each_after_its_words(u32, u32)),
entry!(0x00cf_0cf0,bhkstream_shape_actions::bhk_stream_save_binary(u32, Ptr) -> u32),
entry!(0x00cf_0dc0,bhkstream_shape_actions::bhk_stream_save_binary_ov2(u32, u32) -> u32),
entry!(0x00cf_0e90,bhkstream_shape_actions::bhk_stream_save_binary_ov3(u32, Ptr) -> u32),
entry!(0x00cf_0f40,bhkstream_dispatch::bhk_stream_load_binary(u32, u32) -> u32),
entry!(0x00cf_10f0,bhkstream_dispatch::bhk_stream_load_binary_ov2(u32, u32) -> u32),
entry!(0x00cf_1270,bhkstream_object::bhk_stream_load_binary_ov3(u32, Ptr) -> u32),
entry!(0x00cf_4600,bhkspringdamperconstraintmotor_state::reads_the_two_words_through_the_input_object(Ptr<BhkSpringDamperConstraintMotor>, Ptr)),
entry!(0x00cf_4670,bhkspringdamperconstraintmotor_state::writes_the_two_words_through_the_output_object(Ptr<BhkSpringDamperConstraintMotor>, Ptr)),
]
}

crate::image! {
    pub struct BhkSPCollisionObject / BhkSPCollisionObjectImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 sceneObject: Ptr = u32,
        0xc reserved_c: [u8; 4],
        0x10 worldObject: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkSphereShape / BhkSphereShapeImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0C pInfo: Ptr = u32,
        0x10 reserved_10: [u8; 4],
    }
}

crate::image! {
    pub struct BhkSpringDamperConstraintMotor / BhkSpringDamperConstraintMotorImage: 0x1c {
        0x0 reserved_0: [u8; 20],
        0x14 firstWord: u32,
        0x18 secondWord: u32,
    }
}
