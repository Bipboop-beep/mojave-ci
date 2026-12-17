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

type Vec4 = [f32; 4];

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
