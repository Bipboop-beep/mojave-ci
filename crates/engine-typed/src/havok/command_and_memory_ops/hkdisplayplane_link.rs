use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

use crate::havok::command_and_memory_ops::hkdisplaycone_service::allocate_geometry_block;

use crate::havok::capsule_triangle_agent::copy_vec;

use crate::havok::command_and_memory_ops::hkdisplaycylinder_state::push_back_slot;

// Typed from 00de5050
pub fn hk_display_plane_get_wireframe_geometry(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    allocator: u32,
) {
    let array = out.addr();
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < 0xc {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = (doubled as i32).max(0xc) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    e.with_stack(0x40, |e, corners| {
        e.mem.set_u32(array + 4, 0xc);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00de_4e20, crate::havok::command_and_memory_ops::hkdisplayplane_contact::hk_display_plane_create_plane_points(e,crate::word_as(this),crate::word_as(corners)); registers this, corners).ptr::<()>();
        let points: [Vec4; 4] = std::array::from_fn(|i| {
            load_vec(
                e,
                corners.addr() + 0x10 * u32::try_from(i).expect("index fits in a game word"),
            )
        });
        // Segment end points by index into the four corners, in the order they are stored.
        const SEGMENTS: [usize; 12] = [0, 1, 1, 2, 2, 3, 3, 0, 0, 2, 1, 3];
        for (slot, corner) in SEGMENTS.into_iter().enumerate() {
            let data = e.mem.u32(array);
            store_vec(
                e,
                data + 0x10 * u32::try_from(slot).expect("index fits in a game word"),
                points[corner],
            );
        }
    });
}

// Typed from 00de5110
pub fn hk_display_plane_build_geometry(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let block = allocate_geometry_block(e);
    e.mem.set_u32(me + 8, block);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(block + 8) & 0x3fff_ffff;
    if (capacity as i32) < 5 {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = (doubled as i32).max(5) as u32;
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(block),
                new_capacity as i32,
                0x10u32 as i32
            )
        );
    }
    e.mem.set_u32(block + 4, 5);
    let vertices = e.mem.u32(e.mem.u32(me + 8));
    copy_vec(e, me + 0x70, vertices + 0x40);
    let vertices = e.mem.u32(e.mem.u32(me + 8));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00de_4e20, crate::havok::command_and_memory_ops::hkdisplayplane_contact::hk_display_plane_create_plane_points(e,crate::word_as(this),crate::word_as(vertices)); registers this, vertices).ptr::<()>();
    for record in [[2, 4, 3], [0, 4, 2], [1, 4, 0], [3, 4, 1]] {
        let index_array = e.mem.u32(me + 8).wrapping_add(0xc);
        let slot = push_back_slot(e, index_array);
        for (lane, word) in record.into_iter().enumerate() {
            e.mem.set_u32(
                slot + 4 * u32::try_from(lane).expect("index fits in a game word"),
                word,
            );
        }
        e.mem.set_u32(slot + 0xc, 0xffff_ffff);
    }
}

use crate::havok::box_contacts::hkpballgun_geometry::load_vec;

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
