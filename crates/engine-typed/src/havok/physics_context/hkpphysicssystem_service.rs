use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BODIES: u32 = 0x08;

const CONSTRAINTS: u32 = 0x14;

const PHANTOMS: u32 = 0x2c;

fn element(e: &Engine, array: u32, index: i32) -> u32 {
    let data = e.mem.u32(array);
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00d05f60
pub fn physics_system_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.addr() + 0xc) {
        e.with_stack(0x40, |e, copy| {
            for word in 0..16 {
                let value = e.mem.u32(transform.addr() + 4 * word);
                e.mem.set_u32(copy.addr() + 4 * word, value);
            }
            let body = element(e, this.addr() + BODIES, index as i32);
            typed_call!(
                FAMILY,
                0x00cb_23e0,
                crate::havok::inertia_vectors::hk_transform_set_mul_eq(
                    e,
                    copy,
                    Ptr::new(body.wrapping_add(0xf0))
                )
            );
            let body = element(e, this.addr() + BODIES, index as i32);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00ca_8890,
                crate::havok::rigid_body::rigid_body_set_transform(
                    e,
                    crate::word_as(body),
                    crate::word_as(copy)
                )
            );
        });
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.addr() + 0x18) {
        let constraint = element(e, this.addr() + CONSTRAINTS, index as i32);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_30f0, crate::havok::constraint_tools::hkpconstraintinstance_constraint_frames::transform_instance(e,crate::word_as(constraint),crate::word_as(transform)));
        index += 1;
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.addr() + 0x30) {
        let phantom = element(e, this.addr() + PHANTOMS, index as i32);
        typed_call!(
            FAMILY,
            0x00d0_5df0,
            crate::havok::inertia_vectors::tranform_phantom(e, Ptr::new(phantom), transform)
        );
        index += 1;
    }
}
