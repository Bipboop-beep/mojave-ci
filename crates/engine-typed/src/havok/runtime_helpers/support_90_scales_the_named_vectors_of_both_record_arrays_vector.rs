use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::mesh_pools::mul_ps as mulps;
use engine_core::prelude::*;
type Vec4 = [f32; 4];

const MAXIMUM_START: u32 = 0x0104_e148;

const MINIMUM_START: u32 = 0x0104_da48;

// Typed from 00ce54c0
pub fn scales_the_named_vectors_of_both_record_arrays(e: &mut Engine, object: Ptr, scale: f32) {
    let base = object.addr();
    let scale = splat(scale);
    let mut index = 0;
    let mut offset = 0u32;
    if e.mem.i32(base + 0x1c) > 0 {
        loop {
            let at = e
                .mem
                .u32(base + 0x18)
                .wrapping_add(offset)
                .wrapping_add(0x10);
            let vector = load_vec(e, at);
            store_vec(e, at, mulps(scale, vector));
            index += 1;
            offset = offset.wrapping_add(0x40);
            if index >= e.mem.i32(base + 0x1c) {
                break;
            }
        }
    }
    let mut index = 0;
    let mut offset = 0u32;
    if e.mem.i32(base + 0x28) > 0 {
        loop {
            let at = e
                .mem
                .u32(base + 0x24)
                .wrapping_add(offset)
                .wrapping_add(0x10);
            let vector = load_vec(e, at);
            store_vec(e, at, mulps(scale, vector));
            let at = e
                .mem
                .u32(base + 0x24)
                .wrapping_add(offset)
                .wrapping_add(0x40);
            let vector = load_vec(e, at);
            store_vec(e, at, mulps(scale, vector));
            index += 1;
            offset = offset.wrapping_add(0x70);
            if index >= e.mem.i32(base + 0x28) {
                break;
            }
        }
    }
}

// Typed from 00ce5560
pub fn bounds_are_folded_lane_by_lane(
    e: &mut Engine,
    vectors: Ptr,
    count: i32,
    minimum: Ptr,
    maximum: Ptr,
) {
    let low = e.mem.f32(MINIMUM_START);
    store_vec(e, minimum.addr(), splat(low));
    let high = e.mem.f32(MAXIMUM_START);
    store_vec(e, maximum.addr(), splat(high));
    let mut cursor = vectors.addr();
    let mut remaining = count;
    if remaining > 0 {
        loop {
            let vector = load_vec(e, cursor);
            let current = load_vec(e, minimum.addr());
            let folded: [f32; 4] = std::array::from_fn(|lane| {
                if current[lane] < vector[lane] {
                    current[lane]
                } else {
                    vector[lane]
                }
            });
            store_vec(e, minimum.addr(), folded);
            let vector = load_vec(e, cursor);
            let current = load_vec(e, maximum.addr());
            cursor = cursor.wrapping_add(0x30);
            remaining -= 1;
            let folded: [f32; 4] = std::array::from_fn(|lane| {
                if current[lane] > vector[lane] {
                    current[lane]
                } else {
                    vector[lane]
                }
            });
            store_vec(e, maximum.addr(), folded);
            if remaining == 0 {
                break;
            }
        }
    }
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}
