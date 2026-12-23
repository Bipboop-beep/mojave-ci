use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const DISPLAY_OBJECT: u32 = 0x0126_81e0;

// Typed from 00de0fe0
pub fn run(e: &mut Engine, shape: u32, second: u32, third: u32) {
    // The exe's frame (`SUB ESP,0x20`, one push): 0x24 bytes, the environment and later the
    // geometry array at +0x4 (00de0fe4, 00de0ffd) and the builder at +0x10 (00de0ff0).
    e.with_stack(0x24, |e, frame| {
        let frame = frame.addr();
        let environment = frame + 4;
        let builder = frame + 0x10;
        let array = frame + 4;
        typed_call!(
            FAMILY,
            0x00dd_fb70,
            crate::havok::lifecycle::hkp_shape_display_builder_environment_constructor(
                e,
                Ptr::new(environment)
            )
        );
        typed_call!(
            FAMILY,
            0x00dd_fb80,
            crate::havok::lifecycle::hkp_shape_display_builder_constructor(
                e,
                Ptr::new(builder),
                Ptr::new(environment)
            )
        );
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00de_0f90, crate::havok::geometry_vectors::hkp_shape_display_builder_build_display_geometries(e,crate::word_as(builder),crate::word_as(shape),crate::word_as(array)));
        let target = e.mem.u32(DISPLAY_OBJECT);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_83e0, crate::havok::runtime_helpers::support_90_listeners_are_notified_inside_the_section_1_forward::listeners_are_notified_inside_the_section_1(e,crate::word_as(target),crate::word_as(array),crate::word_as(second),crate::word_as(third),crate::word_as(0u32),crate::word_as(shape)));
        if e.mem.u32(array + 4) != 0 {
            loop {
                let data = e.mem.u32(array);
                let first = e.mem.u32(data);
                if first != 0 {
                    e.vcall(first, 0, &args![1u32]);
                }
                let data = e.mem.u32(array);
                let size = e.mem.u32(array + 4).wrapping_sub(1);
                e.mem.set_u32(array + 4, size);
                if size == 0 {
                    break;
                }
                let last = e.mem.u32(data.wrapping_add(size.wrapping_mul(4)));
                e.mem.set_u32(data, last);
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 2]);
        }
    });
}
