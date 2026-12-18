use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::load_vec;
use crate::havok::box_contacts::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::capsule_capsule_agent::transform_point;
use crate::havok::island_solver::hkpspherecapsuleagent_request::contact;
use engine_core::prelude::*;

// Typed from 00d3e530
pub fn sphere_capsule_contact(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) -> u32 {
    match contact(e, body_a.addr(), body_b.addr(), input.addr()) {
        Some(found) => {
            store_vec(e, output.addr(), found.position);
            store_vec(e, output.addr() + 0x10, found.normal);
            1
        }
        None => 0,
    }
}
