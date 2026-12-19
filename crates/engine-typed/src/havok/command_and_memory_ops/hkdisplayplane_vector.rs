use crate::havok::capsule_triangle_agent::copy_vec;
use engine_core::prelude::*;

const PLANE_VTABLE: u32 = 0x010d_828c;

use crate::havok::command_and_memory_ops::hkdisplayconvex_group::reset_transform;

// Typed from 00de4f20
pub fn builds_the_header_and_copies_the_vectors(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0x50, 7);
    e.mem.set_u16(me + 6, 1);
    reset_transform(e, me);
    e.mem.set_u32(me, PLANE_VTABLE);
    copy_vec(e, first.addr(), me + 0x60);
    copy_vec(e, third.addr(), me + 0x70);
    copy_vec(e, second.addr(), me + 0x80);
    copy_vec(e, fourth.addr(), me + 0x90);
    this
}

// Typed from 00de4ff0
pub fn builds_the_header_and_zeroes_the_vectors(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0x50, 7);
    e.mem.set_u16(me + 6, 1);
    reset_transform(e, me);
    e.mem.set_u32(me, PLANE_VTABLE);
    for vector in [0x90, 0x60, 0x70, 0x80] {
        store_vec(e, me + vector, [0.0; 4]);
    }
    this
}

use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
