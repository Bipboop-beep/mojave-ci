//! Havok rigid body updates in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
pub mod bhkrigidbody_dispatch;
pub mod bhkrigidbody_link;
pub mod bhkrigidbody_object;
pub mod bhkrigidbody_query;
pub mod bhkrigidbody_service;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c8_cd20,
            bhkrigidbody_dispatch::bhk_rigid_body_get_max_angular_velocity(
                Ptr<BhkRigidBody>,
            ) -> f32
        ),
        entry!(
            0x00c8_d4a0,
            bhkrigidbody_query::bhk_rigid_body_cinfo_get_quality_type_string(
                Ptr<BhkRigidBodyCinfo>,
            ) -> u32
        ),
        entry!(
            0x00c8_dcb0,
            bhkrigidbody_service::bhk_rigid_body_force_add(Ptr<BhkRigidBody>, u32) -> bool
        ),
        entry!(
            0x00c8_dd10,
            bhkrigidbody_link::bhk_rigid_body_set_motion_type(Ptr<BhkRigidBody>, i32) -> bool
        ),
        entry!(
            0x00c8_de20,
            bhkrigidbody_service::blends_the_velocity_towards_the_target(
                Ptr<BhkRigidBody>,
                Ptr,
                Ptr,
                f32,
                f32,
            )
        ),
        entry!(0x00c8_ed70,bhkrigidbody_object::constructs_an_empty_rigid_body() -> u32),
        entry!(
            0x00c8_ee20,
            bhkrigidbody_dispatch::bhk_rigid_body_add_motion_type(Ptr, i32)
        ),
        entry!(
            0x00c8_f400,
            bhkrigidbody_link::bhk_rigid_body_create_clone(Ptr<BhkRigidBody>, Ptr) -> u32
        ),
    ]
}

crate::image! {
    pub struct BhkRigidBody / BhkRigidBodyImage: 0x1c {
        0x0 reserved_0: [u8; 8],
        0x08 phkObject: Ptr = u32,
        0x0c pInfo: Ptr = u32,
        0x10 iFlags: u32,
        0x14 ActionConstraint: Inline<BSSimpleList> = [u8; 8],
    }
}

crate::image! {
    pub struct BhkRigidBodyCinfo / BhkRigidBodyCinfoImage: 0xe0 {
        0x00 m_collisionFilterInfo: u32,
        0x04 m_shape: Ptr = u32,
        0x8 reserved_8: [u8; 152],
        0xa0 m_centerOfMass: [f32; 4],
        0xb0 m_mass: f32,
        0xb4 reserved_b4: [u8; 16],
        0xc4 m_restitution: f32,
        0xc8 m_maxLinearVelocity: f32,
        0xcc m_maxAngularVelocity: f32,
        0xd0 m_allowedPenetrationDepth: f32,
        0xd4 reserved_d4: [u8; 3],
        0xd7 m_qualityType: i8,
        0xd8 reserved_d8: [u8; 8],
    }
}
