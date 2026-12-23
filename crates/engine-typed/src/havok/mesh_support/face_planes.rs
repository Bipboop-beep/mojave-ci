use super::shared::sum3;
use super::shared::zip_with;

use super::shared::cross;
use super::shared::inverse_length;
use super::shared::load_vec;
use super::shared::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

type Vec4 = [f32; 4];

const MAX_FLOAT: u32 = 0x0104_da48;

// Typed from 00e2cfe0
pub fn face_plane_is_the_unit_normal_and_its_distance(e: &mut Engine, face: Ptr) {
    let v1 = load_vec(e, e.mem.u32(face.addr() + 0x20));
    let v0_address = e.mem.u32(face.addr() + 0x10);
    let v0 = load_vec(e, v0_address);
    let v2 = load_vec(e, e.mem.u32(face.addr() + 0x30));
    let first = zip_with(v0, v1, |a, b| a - b);
    let second = zip_with(v1, v2, |a, b| a - b);
    let normal = cross(first, second);
    let sum = sum3(zip_with(normal, normal, |a, b| a * b));
    let scale = inverse_length(e, sum);
    let unit: Vec4 = normal.map(|lane| scale * lane);
    store_vec(e, face.addr(), unit);
    let v0_again = load_vec(e, v0_address);
    let distance = sum3(zip_with(unit, v0_again, |a, b| a * b));
    e.mem.set_f32(face.addr() + 0x40, x87_quiet(distance));
}

// Typed from 00e2d0d0
pub fn walk_links_neighbours_that_are_in_state_two(
    e: &mut Engine,
    this: Ptr,
    face: Ptr,
    point_test: u32,
    count: Ptr,
    last: Ptr,
) -> i32 {
    let mut result = 0i32;
    let mut slot_pointer = face.addr() + 0x18;
    let mut index = 0;
    loop {
        let record = e.mem.u32(slot_pointer);
        let neighbour = e.mem.u32(record + 0xc);
        let mut state = e.mem.u32(neighbour + 0x44);
        if state == 0 {
            state = engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_3af0, crate::havok::geometry_support::plane_clip::clip_against_plane(e,crate::word_as(neighbour),crate::word_as(point_test),crate::word_as(this),crate::word_as(this.addr() + 4)); registers neighbour, point_test, this, this.addr() + 4)
                .u32();
            e.mem.set_u32(neighbour + 0x44, state);
            if state == 1 {
                result = typed_call!(FAMILY,0x00e2_d0d0, crate::havok::mesh_support::face_planes::walk_links_neighbours_that_are_in_state_two(e, this, Ptr::new(neighbour), point_test, count, last)) as u32 as i32;
                if result == 2 {
                    break;
                }
            } else if state == 4 {
                result = 2;
                break;
            }
        }
        if state == 2 {
            let target = e.mem.u32(record);
            e.mem.set_u32(target + 0x30, record);
            let counted = e.mem.u32(count.addr());
            e.mem.set_u32(count.addr(), counted.wrapping_add(1));
            e.mem.set_u32(last.addr(), record);
        }
        slot_pointer = slot_pointer.wrapping_add(0x10);
        index += 1;
        if index >= 3 {
            break;
        }
    }
    // The plane distance is reset to the largest float (`FLD`/`FSTP`).
    let largest = x87_quiet(e.global::<f32>(MAX_FLOAT));
    e.mem.set_f32(face.addr() + 0x40, largest);
    let depth = e.mem.i32(this.addr() + 0xc);
    if depth >= 100 {
        return 2;
    }
    e.mem
        .set_u32(this.addr() + 0xde0 + 4 * depth as u32, face.addr());
    e.mem.set_i32(this.addr() + 0xc, depth + 1);
    result
}
