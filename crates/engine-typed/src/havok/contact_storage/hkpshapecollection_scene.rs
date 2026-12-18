use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::box_contacts::hkpboxboxagent3_vector::profile_record;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::store_bits;
use engine_core::prelude::*;
const LABEL_END: u32 = 0x010c_41f8;

const LABEL_GET_AABB: u32 = 0x010c_e208;

const MAXIMUM_FLOAT: u32 = 0x0104_da48;

const MINIMUM_FLOAT: u32 = 0x0104_e148;

const NO_KEY: u32 = 0xffff_ffff;

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

// Typed from 00d215d0
pub fn hkp_shape_collection_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let container = this.addr() + 0x10;
    let transform = transform.addr();
    let out = out.addr();
    profile_record(e, LABEL_GET_AABB);
    let start_min: u32 = e.global(MAXIMUM_FLOAT);
    store_bits(e, out, [start_min; 4]);
    let start_max: u32 = e.global(MINIMUM_FLOAT);
    store_bits(e, out + 0x10, [start_max; 4]);
    let tolerance = x87_quiet_bits(tolerance.to_bits());
    // The exe keeps the box of a child (0x20 bytes) and the scratch buffer on its stack.
    e.with_stack(0x240, |e, frame| {
        let child_box = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x30;
        let mut key = e.vcall(container, 8, &args![]).u32();
        while key != NO_KEY {
            let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
            e.vcall(child, 0x1c, &args![transform, tolerance, child_box]);
            let minimum = zip_with(load_vec(e, out), load_vec(e, child_box), minps);
            store_vec(e, out, minimum);
            let maximum = zip_with(
                load_vec(e, out + 0x10),
                load_vec(e, child_box + 0x10),
                maxps,
            );
            store_vec(e, out + 0x10, maximum);
            key = e.vcall(container, 0xc, &args![key]).u32();
        }
    });
    profile_record(e, LABEL_END);
}
