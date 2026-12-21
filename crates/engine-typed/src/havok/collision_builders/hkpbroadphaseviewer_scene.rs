use super::hkpbroadphaseviewer_dispatch::allocator;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DISPLAY_AABB_SIZE: u32 = 0x80;

const DISPLAY_COLOUR: u32 = 0xffff_0000;

const PROCESS_ID: u32 = 0x0126_9028;

const PROFILE_BEGIN_VIEWER: u32 = 0x010d_23c0;

pub(in crate::havok) fn grown_capacity(capacity: i32, wanted: i32) -> i32 {
    let doubled = capacity.wrapping_add(capacity);
    if wanted < doubled {
        doubled
    } else {
        wanted
    }
}

const PROFILE_END: u32 = 0x010c_41f8;

// Typed from 00d6a9b0
pub fn hkp_broadphase_viewer_post_simulation_callback(e: &mut Engine, this: Ptr, step: Ptr) {
    let listener = this.addr();
    profile_record(e, PROFILE_BEGIN_VIEWER);
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        let aabbs = frame + 0x18;
        let pointers = frame + 0x24;
        e.mem.set_u32(aabbs, 0);
        e.mem.set_u32(aabbs + 4, 0);
        e.mem.set_u32(aabbs + 8, 0x8000_0000);
        let chunks = allocator(e);
        e.mem.set_u32(frame + 0x14, 0x8000);
        let block = e.vcall(chunks, 0xc, &args![frame + 0x14]).u32();
        let bytes = e.mem.u32(frame + 0x14) as i32;
        let mut capacity = (bytes + ((bytes >> 31) & 0x1f)) >> 5;
        if capacity == 0 {
            capacity = i32::MIN;
        }
        e.mem.set_u32(aabbs, block);
        let filler = e.mem.u32(step.addr() + 0x58);
        e.mem.set_u32(aabbs + 8, capacity as u32);
        e.mem.set_u32(aabbs + 4, 0x400);
        e.vcall(filler, 0x38, &args![aabbs]);
        let count = e.mem.u32(aabbs + 4) as i32;
        if count > e.mem.u32(listener + 8) as i32 {
            let boxes = allocator(e);
            let have = (e.mem.u32(listener + 0xc) & 0x3fff_ffff) as i32;
            if have < count {
                let wanted = grown_capacity(have, count);
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(boxes),
                        Ptr::new(listener + 4),
                        wanted,
                        DISPLAY_AABB_SIZE as i32
                    )
                );
            }
            let size = e.mem.u32(listener + 8);
            let first_new = e.mem.u32(listener + 4).wrapping_add(size << 7);
            for index in 0..count.wrapping_sub(size as i32).max(0) as u32 {
                let display = first_new.wrapping_add(index * DISPLAY_AABB_SIZE);
                if display != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00de_1210, crate::havok::command_and_memory_ops::hkdisplayaabb_sdk::hk_display_aabb_construct(e,crate::word_as(Ptr::<()>::new(display))));
                }
            }
            e.mem.set_u32(listener + 8, count as u32);
        }
        let count = e.mem.u32(aabbs + 4) as i32;
        e.mem.set_u32(pointers, 0);
        e.mem.set_u32(pointers + 4, 0);
        e.mem.set_u32(pointers + 8, 0x8000_0000);
        let arrays = allocator(e);
        let have = (e.mem.u32(pointers + 8) & 0x3fff_ffff) as i32;
        if have < count {
            let wanted = grown_capacity(have, count);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(arrays),
                    Ptr::new(pointers),
                    wanted,
                    4u32 as i32
                )
            );
        }
        e.mem.set_u32(pointers + 4, count as u32);
        let mut index = e.mem.u32(aabbs + 4).wrapping_sub(1) as i32;
        while index >= 0 {
            let minimum = e.mem.u32(aabbs).wrapping_add((index as u32) << 5);
            let display = e.mem.u32(listener + 4).wrapping_add((index as u32) << 7);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00de_1170, crate::havok::command_and_memory_ops::hkdisplayaabb_sdk::hk_display_aabb_set_extents(e,crate::word_as(Ptr::<()>::new(display)),crate::word_as(Ptr::<()>::new(minimum)),crate::word_as(Ptr::<()>::new(minimum + 0x10))));
            let display = e.mem.u32(listener + 4).wrapping_add((index as u32) << 7);
            let list = e.mem.u32(pointers);
            e.mem
                .set_u32(list.wrapping_add((index as u32).wrapping_mul(4)), display);
            index -= 1;
        }
        let process: u32 = e.global(PROCESS_ID);
        let handler = e.mem.u32(listener - 0x10);
        e.vcall(
            handler,
            0x38,
            &args![pointers, DISPLAY_COLOUR, 0u32, process],
        );
        profile_record(e, PROFILE_END);
        let freeing = allocator(e);
        let flags = e.mem.u32(pointers + 8);
        e.mem.set_u32(pointers + 4, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(pointers);
            e.vcall(
                freeing,
                0x10,
                &args![data, (flags & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        e.mem.set_u32(pointers, 0);
        e.mem.set_u32(pointers + 8, 0x8000_0000);
        let freeing = allocator(e);
        let flags = e.mem.u32(aabbs + 8);
        e.mem.set_u32(aabbs + 4, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(aabbs);
            e.vcall(freeing, 0x10, &args![data, (flags & 0x3fff_ffff) << 5]);
        }
    });
}
