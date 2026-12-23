use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use engine_core::prelude::*;
fn zero_matrix(e: &mut Engine, out: Ptr) {
    for row in [0, 0x10, 0x20] {
        store_vec(e, out.addr() + row, [0.0; 4]);
    }
}

// Typed from 00d1e010
pub fn hkp_keyframed_rigid_motion_get_inertia_local(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}

// Typed from 00d1e030
pub fn hkp_keyframed_rigid_motion_get_inertia_world(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}

// Typed from 00d1e050
pub fn hkp_keyframed_rigid_motion_get_inertia_inv_local(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}

// Typed from 00d1e070
pub fn hkp_keyframed_rigid_motion_get_inertia_inv_world(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}
