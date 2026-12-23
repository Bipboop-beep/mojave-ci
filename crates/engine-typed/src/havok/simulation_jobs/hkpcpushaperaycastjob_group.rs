use super::hkpcpukdtreeraycastjob_agent::into_transform_frame;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::caching_shape_phantom::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_SHAPE_RAY_CAST: u32 = 0x010d_bb24;

fn cast_request(e: &mut Engine, request: u32, b: u32) {
    e.mem.set_u32(b + 0x50, ONE);
    e.mem.set_u32(b + 0x28, ONE);
    e.mem.set_u32(b + 0x54, 0xffff_ffff);
    e.mem.set_u32(b + 0x60, 0xffff_ffff);
    let list = e.mem.u32(request + 0x40);
    e.mem.set_u32(b + 0x1c, list);
    e.mem.set_u32(b + 0x2c, list);
    e.mem.set_u32(b + 0x30, list);
    let capacity_word = e.mem.u32(request + 0x44);
    for word in 0..12 {
        let value = e.mem.u32(request + 4 * word);
        e.mem.set_u32(b + 0xa0 + 4 * word, value);
    }
    e.mem.set_u32(b + 0x34, capacity_word);
    e.set_global(ADD_RAY_HIT_HOOK, ADD_RAY_HIT_TARGET);
    e.mem.set_u32(b + 0x80, 0);
    e.mem.set_u32(b + 0x90, 0);
    e.mem.set_u32(b + 0x24, COLLECTOR_VTABLE);
    e.mem.set_u32(b + 0x38, 0);
    e.mem.set_u32(b + 0x3c, 0);
    if e.mem.i32(request + 0x3c) > 0 {
        let mut shape = 0;
        loop {
            let entries = e.mem.u32(request + 0x38);
            let entry = e.mem.u32(entries + 4 * shape);
            e.mem.set_u32(b + 0x20, entry);
            if e.mem.u32(entry) != 0 {
                cast_shape(e, request, entry, b);
            }
            shape += 1;
            if shape as i32 >= e.mem.i32(request + 0x3c) {
                break;
            }
        }
    }
    if e.mem.u8(request + 0x4c) != 0 {
        let count = e.mem.u32(b + 0x38);
        e.mem.set_u32(request + 0x48, count);
    }
}

fn cast_shape(e: &mut Engine, request: u32, entry: u32, b: u32) {
    let object = e.mem.u32(entry);
    let matrix = e.mem.u32(entry + 8);
    let end = into_transform_frame(e, matrix, load_vec(e, request + 0x10));
    store_vec(e, b + 0xb0, end);
    e.mem.set_u32(b + 0x50, ONE);
    let start = into_transform_frame(e, matrix, load_vec(e, request));
    store_vec(e, b + 0xa0, start);
    e.mem.set_u32(b + 0x90, 0);
    e.mem.set_u32(b + 0x54, 0xffff_ffff);
    e.mem.set_u32(b + 0x80, 0);
    e.mem.set_u32(b + 0x60, 0xffff_ffff);
    if e.mem.u8(request + 0x4c) != 0 {
        e.vcall(object, 0x24, &args![b + 0xa0, entry, b + 0x24]);
        return;
    }
    e.vcall(object, 0x20, &args![b + 0xf, b + 0xa0, b + 0x40]);
    if e.mem.u8(b + 0xf) == 0 {
        return;
    }
    let count = e.mem.i32(request + 0x48);
    let capacity = e.mem.i32(request + 0x44);
    let slot = if count < capacity {
        let slot = e.mem.u32(b + 0x1c);
        e.mem.set_i32(request + 0x48, count.wrapping_add(1));
        e.mem.set_u32(b + 0x1c, slot.wrapping_add(0x60));
        slot
    } else {
        let mut greatest = e.mem.u32(request + 0x40);
        let mut next = greatest.wrapping_add(0x60);
        for _ in 1..count {
            if e.mem.f32(greatest + 0x10) < e.mem.f32(next + 0x10) {
                greatest = next;
            }
            next = next.wrapping_add(0x60);
        }
        if e.mem.f32(greatest + 0x10) > e.mem.f32(b + 0x50) {
            greatest
        } else {
            return;
        }
    };
    if slot == 0 {
        return;
    }
    let normal = load_vec(e, b + 0x40);
    let rows = [
        load_vec(e, matrix),
        load_vec(e, matrix + 0x10),
        load_vec(e, matrix + 0x20),
    ];
    let rotated: [f32; 4] = std::array::from_fn(|lane| {
        (normal[0] * rows[0][lane] + normal[1] * rows[1][lane]) + normal[2] * rows[2][lane]
    });
    store_vec(e, b + 0x40, rotated);
    store_vec(e, slot, rotated);
    let fraction = x87_quiet_bits(e.mem.u32(b + 0x50));
    e.mem.set_u32(slot + 0x10, fraction);
    for word in (0x14..=0x40).step_by(4) {
        let value = e.mem.u32(b + 0x40 + word);
        e.mem.set_u32(slot + word, value);
    }
    e.mem.set_u32(slot + 0x50, entry);
}

const ADD_RAY_HIT_HOOK: u32 = 0x0126_ec04;

const ADD_RAY_HIT_TARGET: u32 = 0x00e2_b9b0;

const COLLECTOR_VTABLE: u32 = 0x010d_bb04;

const ONE: u32 = 0x3f80_0000;

const PROFILE_END: u32 = 0x010c_41f8;

// Typed from 00df94b0
pub fn hk_cpu_shape_ray_cast_job(e: &mut Engine, second: u32, job: Ptr) -> u32 {
    profile_record(e, LABEL_SHAPE_RAY_CAST);
    let job = job.addr();
    e.with_stack(0xe0, |e, frame| {
        let b = frame.addr();
        let mut index = 0;
        let mut offset = 0u32;
        if e.mem.i32(job + 0x28) > 0 {
            loop {
                let request = e.mem.u32(job + 0x24).wrapping_add(offset);
                cast_request(e, request, b);
                offset = offset.wrapping_add(0x50);
                index += 1;
                if index >= e.mem.i32(job + 0x28) {
                    break;
                }
            }
        }
    });
    profile_record(e, PROFILE_END);
    typed_call!(
        FAMILY,
        0x00d0_4e80,
        crate::havok::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0u32)
    )
}
