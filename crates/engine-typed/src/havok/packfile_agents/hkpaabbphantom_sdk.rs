use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

const LABEL_END: u32 = 0x010c_41f8;

const LABEL_RAY: u32 = 0x010c_9538;

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

pub(super) fn profile_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}

fn ray_filter(e: &Engine, this: Ptr, input: Ptr) -> (u32, u32) {
    let filter_info = e.mem.u32(input.addr() + 0x24);
    let mut filter_pointer = 0;
    if e.mem.u8(input.addr() + 0x20) != 0 {
        let world = e.mem.u32(this.addr() + 8);
        let filter = e.mem.u32(world + 0x7c);
        if filter != 0 {
            filter_pointer = filter + 0x10;
        }
    }
    (filter_info, filter_pointer)
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

fn to_local_space(e: &Engine, transform: u32, point: Vec4) -> Vec4 {
    let c0 = load_vec(e, transform);
    let c1 = load_vec(e, transform + 0x10);
    let c2 = load_vec(e, transform + 0x20);
    let translation = load_vec(e, transform + 0x30);
    let d: Vec4 = std::array::from_fn(|lane| point[lane] - translation[lane]);
    let x_lane = [c0[0], c1[0], c2[0], c2[1]];
    let y_lane = [c0[1], c1[1], c2[1], c2[3]];
    let z_lane = [c0[2], c1[2], c2[2], c2[3]];
    std::array::from_fn(|lane| (d[1] * y_lane[lane] + d[0] * x_lane[lane]) + z_lane[lane] * d[2])
}

const MONITOR_SLOT: u32 = 0x0126_835c;

const TLS_GET_VALUE: u32 = 0x00fd_f044;

type Vec4 = [f32; 4];

fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

const LABEL_LINEAR_CAST: u32 = 0x010c_bfd0;

// Typed from 00cf24d0
pub fn hkp_aabb_phantom_is_overlapping_collidable_added(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    collidable: u32,
) -> Ptr {
    let size = e.mem.i32(this.addr() + 0xd4);
    let data = e.mem.u32(this.addr() + 0xd0);
    let mut found = 0u8;
    let mut index = 0i32;
    if size > 0 {
        loop {
            if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == collidable {
                found = 1;
                break;
            }
            index += 1;
            if index >= size {
                break;
            }
        }
    }
    e.mem.set_u8(out.addr(), found);
    out
}

// Typed from 00cf26b0
pub fn hkp_aabb_phantom_cast_ray(e: &mut Engine, this: Ptr, input: Ptr, output: Ptr) {
    profile_record(e, LABEL_RAY);
    let (filter_info, filter_pointer) = ray_filter(e, this, input);
    let data = e.mem.u32(this.addr() + 0xd0);
    let size = e.mem.i32(this.addr() + 0xd4);
    let from = load_vec(e, input.addr());
    let to = load_vec(e, input.addr() + 0x10);
    e.with_stack(0x50, |e, block| {
        // The exe's frame: the hit flag byte at +0x1b, the local input at +0x20.
        let flag = block.addr() + 0x1b;
        let local = block.addr() + 0x20;
        let mut index = size.wrapping_sub(1);
        let mut cursor = data;
        while index >= 0 {
            let collidable = e.mem.u32(cursor);
            let shape = e.mem.u32(collidable);
            if shape != 0 {
                let transform = e.mem.u32(collidable + 8);
                let local_from = to_local_space(e, transform, from);
                let local_to = to_local_space(e, transform, to);
                store_vec(e, local, local_from);
                store_vec(e, local + 0x10, local_to);
                e.mem.set_u32(local + 0x20, filter_info);
                e.mem.set_u32(local + 0x24, filter_pointer);
                e.vcall(shape, 0x20, &args![flag, local, output]);
                if e.mem.u8(flag) != 0 {
                    e.mem.set_u32(output.addr() + 0x50, collidable);
                }
            }
            cursor = cursor.wrapping_add(4);
            index = index.wrapping_sub(1);
        }
    });
    let hit_collidable = e.mem.u32(output.addr() + 0x50);
    if hit_collidable != 0 {
        let transform = e.mem.u32(hit_collidable + 8);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(e, output, Ptr::new(transform), output)
        );
    }
    profile_record(e, LABEL_END);
}

// Typed from 00cf2880
pub fn hkp_aabb_phantom_linear_cast(
    e: &mut Engine,
    this: Ptr,
    collidable: u32,
    cast_input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    profile_record(e, LABEL_LINEAR_CAST);
    let world = e.mem.u32(this.addr() + 8);
    let world_input = e.mem.u32(world + 0x78);
    let transform = e.mem.u32(collidable + 8);
    let point = load_vec(e, cast_input.addr());
    let translation = load_vec(e, transform + 0x30);
    let delta: Vec4 = std::array::from_fn(|lane| point[lane] - translation[lane]);
    let squares: Vec4 = std::array::from_fn(|lane| delta[lane] * delta[lane]);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let filter = e.mem.u32(world + 0x7c);
    let dispatcher = e.mem.u32(world + 0x80);
    let count = e.mem.i32(this.addr() + 0xd4);
    e.with_stack(0x90, |e, block| {
        let flag = block.addr() + 0x13;
        let input = block.addr() + 0x20;
        for word in [0u32, 4, 0xc, 0x10, 0x14] {
            let value = e.mem.u32(world_input + word);
            e.mem.set_u32(input + word, value);
        }
        let to_y = x87_quiet_bits(e.mem.u32(cast_input.addr() + 0x14));
        e.mem.set_u32(input + 8, to_y);
        for offset in [0x20u32, 0x30, 0x40] {
            copy_vec(e, world_input + offset, input + offset);
        }
        store_vec(e, input + 0x50, delta);
        let to_x = x87_quiet_bits(e.mem.u32(cast_input.addr() + 0x10));
        e.mem.set_u32(input + 0x60, to_x);
        e.mem.set_f32(input + 0x64, x87_quiet(length));
        let world_word = e.mem.u32(world_input + 0x70);
        e.mem.set_u32(input + 0x68, world_word);
        let mut index = 0;
        while index < count {
            let data = e.mem.u32(this.addr() + 0xd0);
            let other = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let enabled = e
                .vcall(filter + 8, 4, &args![flag, collidable, other])
                .u32();
            let other_shape = e.mem.u32(other);
            if other_shape != 0 && e.mem.u8(enabled) != 0 && other != collidable {
                let shape = e.mem.u32(collidable);
                let first_type = e.mem.u32(shape + 0xc);
                let second_type = e.mem.u32(other_shape + 0xc);
                let slot = dispatcher
                    .wrapping_add(first_type.wrapping_add(0xd).wrapping_mul(0x20))
                    .wrapping_add(second_type);
                let record = u32::from(e.mem.u8(slot));
                let function = e.mem.u32(dispatcher + 0x9ac + record * 0x14);
                e.call(
                    function,
                    &args![collidable, other, input, cast_collector, start_collector],
                );
            }
            index += 1;
        }
    });
    profile_record(e, LABEL_END);
}

// Typed from 00cf2a60
pub fn hkp_aabb_phantom_remove_overlapping_collidable(e: &mut Engine, this: Ptr, collidable: u32) {
    let size = e.mem.i32(this.addr() + 0xd4);
    let mut found = -1i32;
    let mut index = 0i32;
    if size > 0 {
        let data = e.mem.u32(this.addr() + 0xd0);
        loop {
            let at = data.wrapping_add((index as u32).wrapping_mul(4));
            if e.mem.u32(at) == collidable {
                found = index;
                break;
            }
            index += 1;
            if index >= size {
                break;
            }
        }
    }
    let flag = (size as u32 & 0xffff_ff00) | u32::from(found >= 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_9520,
        crate::havok::phantom::hkp_phantom_fire_collidable_removed(
            e,
            crate::word_as(this),
            crate::word_as(collidable),
            crate::word_as(flag)
        )
    );
    if found >= 0 {
        let new_size = e.mem.i32(this.addr() + 0xd4).wrapping_sub(1);
        e.mem.set_i32(this.addr() + 0xd4, new_size);
        if new_size != found {
            let data = e.mem.u32(this.addr() + 0xd0);
            let last = e
                .mem
                .u32(data.wrapping_add((new_size as u32).wrapping_mul(4)));
            e.mem
                .set_u32(data.wrapping_add((found as u32).wrapping_mul(4)), last);
        }
        e.mem.set_u8(this.addr() + 0xdc, 1);
    }
}
