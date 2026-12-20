use super::BhkRigidBodyCinfo;
use engine_core::prelude::*;
// Typed from 00c8d4a0
pub fn bhk_rigid_body_cinfo_get_quality_type_string(
    e: &mut Engine,
    this: Ptr<BhkRigidBodyCinfo>,
) -> u32 {
    match e.get(this, BhkRigidBodyCinfo::m_qualityType) {
        -1 => 0x0104_8858,
        0 => 0x010c_6084,
        1 => 0x010c_6078,
        2 => 0x0102_9400,
        4 => 0x0109_25bc,
        5 => 0x010c_606c,
        6 => 0x010c_6064,
        7 => 0x010c_605c,
        _ => 0,
    }
}
