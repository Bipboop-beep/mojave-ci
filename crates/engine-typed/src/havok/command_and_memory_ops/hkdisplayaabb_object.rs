use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FOURTH_LANE: u32 = 0x0101_1d78;

const WIREFRAME_CORNERS: [[u32; 3]; 24] = [
    [0, 0, 0],
    [0, 1, 0],
    [0, 0, 0],
    [0, 0, 1],
    [0, 0, 0],
    [1, 0, 0],
    [1, 1, 1],
    [1, 1, 0],
    [1, 1, 1],
    [0, 1, 1],
    [1, 1, 1],
    [1, 0, 1],
    [0, 1, 0],
    [1, 1, 0],
    [0, 1, 0],
    [0, 1, 1],
    [1, 1, 0],
    [1, 0, 0],
    [0, 1, 1],
    [0, 0, 1],
    [0, 0, 1],
    [1, 0, 1],
    [1, 0, 1],
    [1, 0, 0],
];

use crate::havok::command_and_memory_ops::hkdisplayaabb_collection::store_vector;

// Typed from 00de1260
pub fn hk_display_aabb_get_wireframe_geometry(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
    allocator: u32,
) {
    let box_address = this.addr();
    let array = array.addr();
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < 0x18 {
        let wanted = capacity.wrapping_add(capacity).max(0x18);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, 0x18);
    let fourth = e.mem.u32(FOURTH_LANE);
    for (index, corner) in WIREFRAME_CORNERS.iter().enumerate() {
        let x = e.mem.u32(box_address + 0x60 + 0x10 * corner[0]);
        let y = e.mem.u32(box_address + 0x64 + 0x10 * corner[1]);
        let z = e.mem.u32(box_address + 0x68 + 0x10 * corner[2]);
        let data = e.mem.u32(array);
        store_vector(
            e,
            data + 0x10 * u32::try_from(index).expect("index fits in a game word"),
            [x, y, z, fourth],
        );
    }
}
