use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const REQUEST_VTABLE: u32 = 0x010c_cfb8;

// Typed from 00d08420
pub fn query_builds_the_records_and_runs_both_casts(
    e: &mut Engine,
    this: Ptr,
    a0: u32,
    a1: u32,
    a2: u32,
) {
    let base = this.addr();
    e.with_stack(0x104, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00d9_a040,
            crate::havok::data_containers::construct_4(e, Ptr::new(f + 0x24))
        );
        e.mem.set_u32(f + 0x2c, a0);
        e.mem.set_u32(f + 0x3c, a2);
        let (end, start) = if a1 == 0 {
            (0, 0)
        } else {
            (a1.wrapping_add(0x14), a1.wrapping_add(0x10))
        };
        e.mem.set_u32(f + 0x30, end);
        e.mem.set_u32(f + 0x34, start);
        e.mem.set_u32(f + 0x58, 0xffff_ffff);
        e.mem.set_u32(f + 0x54, 0x3f80_0000);
        e.mem.set_u32(f + 0x64, 0xffff_ffff);
        e.mem.set_u32(f + 0x38, f + 0x44);
        let collidable = e.mem.u32(base + 0x10);
        e.mem.set_u32(f + 0x84, 0);
        e.mem.set_u32(f + 0x94, 0);
        if collidable != 0 {
            e.mem.set_u32(f + 0xc, REQUEST_VTABLE);
            e.mem.set_u32(f + 0x10, a0);
            e.mem.set_u32(f + 0x20, a2);
            e.mem.set_u32(f + 0x14, end);
            e.mem.set_u32(f + 0x18, start);
            e.mem.set_u32(f + 0xb4, 0x3f80_0000);
            e.mem.set_u32(f + 0xb8, 0xffff_ffff);
            e.mem.set_u32(f + 0xc4, 0xffff_ffff);
            e.mem.set_u32(f + 0x1c, f + 0xa4);
            e.mem.set_u32(f + 0xe4, 0);
            e.mem.set_u32(f + 0xf4, 0);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d9_8ca0,
                crate::havok::counted_block_helpers::quantized_rays_havok::cast(
                    e,
                    crate::word_as(f + 0xb),
                    crate::word_as(collidable),
                    crate::word_as(a0),
                    crate::word_as(a0.wrapping_add(0x10)),
                    crate::word_as(f + 0xc)
                )
            );
        }
        if e.mem.u8(base + 0x24) != 0 {
            let world = e.mem.u32(base + 0xc);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d1_bd00,
                crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::cast_ray_narrow(
                    e,
                    crate::word_as(world),
                    crate::word_as(a0),
                    crate::word_as(a0.wrapping_add(0x10)),
                    crate::word_as(f + 0x28),
                    crate::word_as(1.0f32)
                )
            );
        }
    });
}
