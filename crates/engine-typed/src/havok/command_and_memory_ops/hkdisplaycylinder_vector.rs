use engine_core::prelude::*;
const CYLINDER_VTABLE: u32 = 0x010d_0f84;

use crate::havok::capsule_triangle_agent::copy_vec;

use crate::havok::command_and_memory_ops::hkdisplayconvex_group::reset_transform;

// Typed from 00d58510
pub fn hk_display_cylinder_constructor(
    e: &mut Engine,
    this: Ptr,
    end_a: Ptr,
    end_b: Ptr,
    radius: f32,
    sides: i32,
    segments: i32,
) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 8, 0);
    e.mem.set_u32(me + 0x50, 9);
    e.mem.set_u16(me + 6, 1);
    reset_transform(e, me);
    e.mem.set_i32(me + 0x84, sides);
    e.mem.set_i32(me + 0x88, segments);
    e.mem.set_u32(me, CYLINDER_VTABLE);
    copy_vec(e, end_a.addr(), me + 0x60);
    e.mem.set_u32(me + 0x80, x87_quiet_bits(radius.to_bits()));
    copy_vec(e, end_b.addr(), me + 0x70);
    this
}
