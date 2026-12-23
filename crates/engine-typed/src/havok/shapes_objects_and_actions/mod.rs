//! Havok plane and tri-strips shapes, collision objects, phantoms and constraint actions in FalloutNV.exe 1.4.0.525.
use crate::havok::shape_resources::BhkNiCollisionObject;
use crate::havok::shape_resources::BhkNiTriStripsShape;
use engine_core::prelude::*;
pub mod bhknitristripsshape_group;
pub mod bhknitristripsshape_record;
pub mod bhkorienthingedbodyaction_dispatch;
pub mod bhkorienthingedbodyaction_group;
pub mod bhkorienthingedbodyaction_record;
pub mod bhkorienthingedbodyaction_service;
pub mod bhkpcollisionobject_record;
pub mod bhkpcollisionobject_streaming;
pub mod bhkphantom_object;
pub mod bhkplaneshape_group;
pub mod bhkpointtopathconstraint_object;
pub mod bhkposearray_vector;
pub mod bhkpositionconstraintmotor_object;
pub mod bhkpositionconstraintmotor_state;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c8_7f60,bhkpcollisionobject_streaming::bhk_p_collision_object_load_binary(Ptr<BhkNiCollisionObject>, Ptr)),
entry!(0x00c8_7f80,bhkpcollisionobject_streaming::bhk_p_collision_object_link_object(Ptr<BhkNiCollisionObject>, Ptr)),
entry!(0x00c8_8020,bhkpcollisionobject_record::bhk_p_collision_object_hk_to_ni_transform(Ptr<BhkNiCollisionObject>)),
entry!(0x00c8_80f0,bhkpcollisionobject_record::bhk_p_collision_object_ni_to_hk_transform(Ptr<BhkNiCollisionObject>)),
entry!(0x00c8_82c0,bhkpcollisionobject_record::bhk_p_collision_object_add_viewer_strings(Ptr<BhkNiCollisionObject>, Ptr)),
entry!(0x00c9_f480,bhkphantom_object::bhk_phantom_get_viewer_strings(Ptr<BhkPhantom>, u32)),
entry!(0x00ca_6780,bhknitristripsshape_group::bhk_ni_tri_strips_shape_load_c_info(Ptr<BhkNiTriStripsShape>, Ptr) -> u32),
entry!(0x00ca_68d0,bhknitristripsshape_record::bhk_ni_tri_strips_shape_q_sub_material(Ptr<BhkNiTriStripsShape>, u32) -> u32),
entry!(0x00cb_84a0,bhkorienthingedbodyaction_dispatch::copies_the_vectors_and_the_quieted_floats(Ptr<BhkOrientHingedBodyAction>, Ptr)),
entry!(0x00cb_8590,bhkorienthingedbodyaction_group::bhk_orient_hinged_body_action_load_binary(Ptr<BhkOrientHingedBodyAction>, Ptr)),
entry!(0x00cb_8610,bhkorienthingedbodyaction_group::bhk_orient_hinged_body_action_save_binary(Ptr<BhkOrientHingedBodyAction>, Ptr)),
entry!(0x00cb_87e0,bhkorienthingedbodyaction_service::bhk_orient_hinged_body_action_create_cinfo(Ptr<BhkOrientHingedBodyAction>, Ptr) -> Ptr),
entry!(0x00cb_89c0,bhkorienthingedbodyaction_record::bhk_orient_hinged_body_action_get_viewer_strings(Ptr<BhkOrientHingedBodyAction>, Ptr)),
entry!(0x00cc_1730,bhkposearray_vector::bhk_pose_array_load_binary(Ptr, u32)),
entry!(0x00cc_b350,bhkplaneshape_group::bhk_plane_shape_load_binary(Ptr<BhkPlaneShape>, Ptr)),
entry!(0x00cc_b3e0,bhkplaneshape_group::bhk_plane_shape_save_binary(Ptr<BhkPlaneShape>, Ptr)),
entry!(0x00cc_b5d0,bhkplaneshape_group::bhk_plane_shape_init(Ptr<BhkPlaneShape>, Ptr)),
entry!(0x00cc_b730,bhkplaneshape_group::bhk_plane_shape_create_cinfo(Ptr<BhkPlaneShape>, Ptr) -> Ptr),
entry!(0x00cc_b810,bhkplaneshape_group::bhk_plane_shape_get_viewer_strings(Ptr<BhkPlaneShape>, Ptr)),
entry!(0x00cf_41c0,bhkpositionconstraintmotor_state::the_reader_reads_the_four_words_through_the_input_object(Ptr<BhkPositionConstraintMotor>, Ptr)),
entry!(0x00cf_4260,bhkpositionconstraintmotor_state::the_writer_writes_the_four_words_through_the_output_object(Ptr<BhkPositionConstraintMotor>, Ptr)),
entry!(0x00cf_4300,bhkpositionconstraintmotor_object::bhk_position_constraint_motor_get_viewer_strings(Ptr<BhkPositionConstraintMotor>, Ptr)),
entry!(0x00d8_6300,bhkpointtopathconstraint_object::hk_point_to_path_constraint_cinfo_clone_data(Ptr, u32, u32)),
]
}

crate::image! {
    pub struct BhkOrientHingedBodyAction / BhkOrientHingedBodyActionImage: 0x10 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
    }
}

crate::image! {
    pub struct BhkPhantom / BhkPhantomImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0xc reserved_c: [u8; 12],
    }
}

crate::image! {
    pub struct BhkPlaneShape / BhkPlaneShapeImage: 0x14 {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
        0x10 eMaterial: u32,
    }
}

crate::image! {
    pub struct BhkPositionConstraintMotor / BhkPositionConstraintMotorImage: 0x24 {
        0x0 reserved_0: [u8; 20],
        0x14 firstWord: u32,
        0x18 secondWord: u32,
        0x1c thirdWord: u32,
        0x20 fourthWord: u32,
    }
}
