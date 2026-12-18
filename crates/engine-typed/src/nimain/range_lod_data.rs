//! `NiRangeLODData`: lifecycle, world-data update, LOD level/index selection, cloning, binary
//! I/O and viewer strings (`00a97690`..`00a97ef0`, 15 functions).

use super::color;
use super::helpers::{
    append_slot_viewer_text, copy_words, ni_alloc, ni_free, ni_new, ni_sized_delete,
    read_u32_stream, resize_lod_array, store_viewer_string_inline, viewer_class_name,
    write_u32_stream, NI_SPRINTF,
};
use super::{lod_data, point3};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const RANGE_LOD_DATA_RTTI: u32 = 0x011f_5ef8;
const RANGE_LOD_DATA_VTABLE: u32 = 0x010a_073c;
const RANGE_LOD_DATA_SIZE: u32 = 0x28;
const RANGE_SIZE: u32 = 0x10;

const FIELD_CENTER: u32 = 0x08;
const FIELD_WORLD_CENTER: u32 = 0x14;
const FIELD_NUM_RANGES: u32 = 0x20;
const FIELD_RANGES: u32 = 0x24;

const NODE_WORLD_ROTATION: u32 = 0x68;
const NODE_WORLD_TRANSLATE: u32 = 0x8c;
const NODE_WORLD_SCALE: u32 = 0x98;
const CAMERA_LOD_ADJUST: u32 = super::camera::FIELD_LOD_ADJUST;

const CENTER_DEFAULT: u32 = 0x011f_426c;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const HIGHEST_FLOAT: u32 = 0x010a_0730;

const NAME_CENTER: u32 = 0x010a_07fc;
const NAME_WORLD_CENTER: u32 = 0x010a_07ec;
const FORMAT_RANGE: u32 = 0x010a_07d8;
const VIEWER_BUFFER_SIZE: u32 = 0x80;

fn load32(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

fn op32(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

/// Inlined constructor body shared by `construct`, `create_object`, `duplicate` and `create_clone`.
fn init_in_place(e: &mut Engine, block: u32) {
    typed_call!(
        super::FAMILY,
        0x00aa_09a0,
        lod_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, RANGE_LOD_DATA_VTABLE);
    copy_words(e, block + FIELD_CENTER, CENTER_DEFAULT, 3);
    e.mem.set_u32(block + FIELD_NUM_RANGES, 0);
    e.mem.set_u32(block + FIELD_RANGES, 0);
}

// Typed from 00a97690
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let count = e.mem.u32(this.addr() + FIELD_NUM_RANGES);
    if count != e.mem.u32(other.addr() + FIELD_NUM_RANGES) {
        return false;
    }
    let theirs = e.mem.u32(other.addr() + FIELD_RANGES);
    let mut mine = e.mem.u32(this.addr() + FIELD_RANGES);
    let gap = theirs.wrapping_sub(mine);
    let mut their_far = theirs.wrapping_add(4);
    for _ in 0..count {
        if load32(e, mine) != load32(e, gap.wrapping_add(mine)) {
            return false;
        }
        if load32(e, mine.wrapping_add(4)) != load32(e, their_far) {
            return false;
        }
        their_far = their_far.wrapping_add(RANGE_SIZE);
        mine = mine.wrapping_add(RANGE_SIZE);
    }
    true
}

// Typed from 00a976f0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RANGE_LOD_DATA_RTTI)
}

// Typed from 00a97700
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    init_in_place(e, this.addr());
    this
}

// Typed from 00a97740
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let ranges = e.mem.u32(this.addr() + FIELD_RANGES);
    e.mem.set_u32(this.addr(), RANGE_LOD_DATA_VTABLE);
    ni_free(e, ranges);
    typed_call!(super::FAMILY, 0x00aa_09c0, lod_data::destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RANGE_LOD_DATA_SIZE);
    }
    this
}

// Typed from 00a97780
pub fn update_world_data(e: &mut Engine, this: Ptr, node: Ptr) {
    let me = this.addr();
    let n = node.addr();
    let scale = load32(e, n + NODE_WORLD_SCALE);
    let a = x87_store32(x87_mul(scale, op32(e, me + FIELD_CENTER)));
    let b = x87_store32(x87_mul(load32(e, me + FIELD_CENTER + 4), scale));
    let c = x87_store32(x87_mul(scale, op32(e, me + FIELD_CENTER + 8)));
    let (a, b, c) = (x87_load32(a), x87_load32(b), x87_load32(c));
    let r = |e: &Engine, offset: u32| load32(e, n + NODE_WORLD_ROTATION + offset);
    let x = x87_store32(x87_add(
        x87_mul(r(e, 0x08), c),
        x87_add(x87_mul(r(e, 0x00), a), x87_mul(r(e, 0x04), b)),
    ));
    let y = x87_store32(x87_add(
        x87_add(x87_mul(r(e, 0x0c), a), x87_mul(r(e, 0x10), b)),
        x87_mul(r(e, 0x14), c),
    ));
    let z = x87_store32(x87_add(
        x87_mul(c, r(e, 0x20)),
        x87_add(x87_mul(b, r(e, 0x1c)), x87_mul(a, r(e, 0x18))),
    ));
    let wx = x87_store32(x87_add(x87_load32(x), op32(e, n + NODE_WORLD_TRANSLATE)));
    let wy = x87_store32(x87_add(load32(e, n + NODE_WORLD_TRANSLATE + 4), x87_m32(y)));
    let wz = x87_store32(x87_add(load32(e, n + NODE_WORLD_TRANSLATE + 8), x87_m32(z)));
    e.mem.set_u32(me + FIELD_WORLD_CENTER, wx);
    e.mem.set_u32(me + FIELD_WORLD_CENTER + 4, wy);
    e.mem.set_u32(me + FIELD_WORLD_CENTER + 8, wz);
    let mut i = 0u32;
    let mut offset = 0u32;
    while i < e.mem.u32(me + FIELD_NUM_RANGES) {
        let range = e.mem.u32(me + FIELD_RANGES).wrapping_add(offset);
        let v = x87_store32(x87_mul(load32(e, range), op32(e, n + NODE_WORLD_SCALE)));
        e.mem.set_u32(range.wrapping_add(8), v);
        let range = e.mem.u32(me + FIELD_RANGES).wrapping_add(offset);
        let v = x87_store32(x87_mul(
            load32(e, range.wrapping_add(4)),
            op32(e, n + NODE_WORLD_SCALE),
        ));
        e.mem.set_u32(range.wrapping_add(0x0c), v);
        i += 1;
        offset += RANGE_SIZE;
    }
}

// Typed from 00a978a0
pub fn set_num_ranges(e: &mut Engine, this: Ptr, count: i32) {
    resize_lod_array(
        e,
        this.addr() + FIELD_NUM_RANGES,
        this.addr() + FIELD_RANGES,
        RANGE_SIZE,
        count,
    );
}

// Typed from 00a97910
pub fn get_lod_level(e: &mut Engine, this: Ptr, camera: Ptr, _unused_1: u32) -> i32 {
    let me = this.addr();
    let cam = camera.addr();
    let d0 = x87_store32(x87_sub(
        load32(e, me + FIELD_WORLD_CENTER),
        op32(e, cam + NODE_WORLD_TRANSLATE),
    ));
    let d1 = x87_store32(x87_sub(
        load32(e, me + FIELD_WORLD_CENTER + 4),
        op32(e, cam + NODE_WORLD_TRANSLATE + 4),
    ));
    let d2 = x87_store32(x87_sub(
        load32(e, me + FIELD_WORLD_CENTER + 8),
        op32(e, cam + NODE_WORLD_TRANSLATE + 8),
    ));
    let r0 = x87_quiet_bits(e.mem.u32(cam + NODE_WORLD_ROTATION));
    let r1 = x87_quiet_bits(e.mem.u32(cam + NODE_WORLD_ROTATION + 0x0c));
    let r2 = x87_quiet_bits(e.mem.u32(cam + NODE_WORLD_ROTATION + 0x18));
    let sum = x87_add(
        x87_mul(x87_load32(r1), x87_m32(d1)),
        x87_mul(x87_load32(r0), x87_m32(d0)),
    );
    let depth = x87_store32(x87_add(sum, x87_mul(x87_load32(r2), x87_m32(d2))));
    let lod_adjust = e.mem.u32(cam + CAMERA_LOD_ADJUST);
    let depth = x87_store32(x87_mul(x87_load32(depth), x87_m32(lod_adjust)));
    let depth = x87_store32(x87_load32(depth).abs());
    let depth = x87_load32(x87_store32(x87_load32(depth)));
    let count = e.mem.u32(me + FIELD_NUM_RANGES);
    if count != 0 {
        let mut range = e.mem.u32(me + FIELD_RANGES).wrapping_add(0x0c);
        for index in 0..count {
            if load32(e, range.wrapping_sub(4)) <= depth && load32(e, range) > depth {
                return i32::from_ne_bytes(index.to_ne_bytes());
            }
            range = range.wrapping_add(RANGE_SIZE);
        }
    }
    -1
}

// Typed from 00a979e0
pub fn get_lod_index(e: &mut Engine, this: Ptr, lod: i32) -> i32 {
    let me = this.addr();
    let lod = lod.max(0);
    let count = i32::from_ne_bytes(e.mem.u32(me + FIELD_NUM_RANGES).to_ne_bytes());
    let lod = lod.min(count.wrapping_sub(1));
    let mut lower = x87_quiet_bits(e.mem.u32(LOWEST_FLOAT));
    let mut found = -1i32;
    if lod < 0 {
        return found;
    }
    let highest = load32(e, HIGHEST_FLOAT);
    let mut passes = u32::from_ne_bytes(lod.to_ne_bytes()).wrapping_add(1);
    loop {
        let mut upper = x87_store32(highest);
        let mut index = 0i32;
        while index < i32::from_ne_bytes(e.mem.u32(me + FIELD_NUM_RANGES).to_ne_bytes()) {
            let ranges = e.mem.u32(me + FIELD_RANGES);
            let idx = u32::from_ne_bytes(index.to_ne_bytes());
            let near_at = ranges.wrapping_add(idx.wrapping_mul(RANGE_SIZE));
            let near = load32(e, near_at);
            let upper_value = x87_load32(upper);
            if x87_load32(lower) < near
                && !PartialOrd::lt(&upper_value, &near)
                && !upper_value.is_nan()
            {
                let ranges = e.mem.u32(me + FIELD_RANGES);
                let at = ranges.wrapping_add(idx.wrapping_mul(RANGE_SIZE));
                lower = x87_quiet_bits(e.mem.u32(at));
                found = index;
                upper = x87_quiet_bits(e.mem.u32(at));
            }
            index += 1;
        }
        passes = passes.wrapping_sub(1);
        if passes == 0 {
            break;
        }
    }
    found
}

// Typed from 00a97ba0
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, _unused_1: u32) {
    let me = this.addr();
    let dst = clone.addr();
    copy_words(e, dst.wrapping_add(FIELD_CENTER), me + FIELD_CENTER, 6);
    let count = i32::from_ne_bytes(e.mem.u32(me + FIELD_NUM_RANGES).to_ne_bytes());
    typed_call!(super::FAMILY, 0x00a9_78a0, set_num_ranges(e, clone, count));
    let count = e.mem.u32(me + FIELD_NUM_RANGES);
    let from = e.mem.u32(me + FIELD_RANGES);
    let into = e.mem.u32(dst.wrapping_add(FIELD_RANGES));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, into, from, count << 4)
    );
}

// Typed from 00a97c00
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, RANGE_LOD_DATA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    init_in_place(e, block);
    Ptr::new(block)
}

// Typed from 00a97c50
pub fn duplicate(e: &mut Engine, this: Ptr) -> Ptr {
    let block = ni_new(e, RANGE_LOD_DATA_SIZE);
    if block != 0 {
        init_in_place(e, block);
    }
    let copy = Ptr::new(block);
    let me = this.addr();
    copy_words(e, block.wrapping_add(FIELD_CENTER), me + FIELD_CENTER, 3);
    let count = i32::from_ne_bytes(e.mem.u32(me + FIELD_NUM_RANGES).to_ne_bytes());
    typed_call!(super::FAMILY, 0x00a9_78a0, set_num_ranges(e, copy, count));
    let count = e.mem.u32(me + FIELD_NUM_RANGES);
    let from = e.mem.u32(me + FIELD_RANGES);
    let into = e.mem.u32(block.wrapping_add(FIELD_RANGES));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, into, from, count << 4)
    );
    copy
}

// Typed from 00a97ce0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: u32) -> Ptr {
    let block = ni_new(e, RANGE_LOD_DATA_SIZE);
    if block == 0 {
        typed_call!(
            super::FAMILY,
            0x00a9_7ba0,
            copy_members(e, this, Ptr::NULL, cloning_process)
        );
        return Ptr::NULL;
    }
    init_in_place(e, block);
    let clone = Ptr::new(block);
    typed_call!(
        super::FAMILY,
        0x00a9_7ba0,
        copy_members(e, this, clone, cloning_process)
    );
    clone
}

// Typed from 00a97d60
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::particles::FAMILY,
        0x00a7_24d0,
        crate::particles::emitter_ctlr_data::link_object(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_9780,
        color::color_save_binary(e, Ptr::new(me + FIELD_CENTER), stream)
    );
    e.with_stack(8, |e, slots| {
        let argument = slots.addr();
        let local = argument + 4;
        write_u32_stream(e, stream, me + FIELD_NUM_RANGES, argument);
        let mut i = 0u32;
        let mut offset = 0u32;
        while i < e.mem.u32(me + FIELD_NUM_RANGES) {
            let range = e.mem.u32(me + FIELD_RANGES).wrapping_add(offset);
            write_u32_stream(e, stream, range, local);
            let range = e
                .mem
                .u32(me + FIELD_RANGES)
                .wrapping_add(offset)
                .wrapping_add(4);
            write_u32_stream(e, stream, range, local);
            i += 1;
            offset += RANGE_SIZE;
        }
    });
}

// Typed from 00a97e20
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x00a8_8a40,
        crate::animation::forwarding::ni_interpolator_load_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a5_9be0,
        color::color_load_binary(e, Ptr::new(me + FIELD_CENTER), stream)
    );
    e.with_stack(0x0c, |e, slots| {
        let argument = slots.addr();
        let first = argument + 4;
        let second = argument + 8;
        read_u32_stream(e, stream, argument, first);
        let count = i32::from_ne_bytes(e.mem.u32(argument).to_ne_bytes());
        typed_call!(super::FAMILY, 0x00a9_78a0, set_num_ranges(e, this, count));
        let mut i = 0u32;
        let mut offset = 0u32;
        while i < e.mem.u32(argument) {
            let range = e.mem.u32(me + FIELD_RANGES).wrapping_add(offset);
            read_u32_stream(e, stream, range, second);
            let range = e
                .mem
                .u32(me + FIELD_RANGES)
                .wrapping_add(offset)
                .wrapping_add(4);
            read_u32_stream(e, stream, range, second);
            i += 1;
            offset += RANGE_SIZE;
        }
    });
}

// Typed from 00a97ef0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let me = this.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(RANGE_LOD_DATA_RTTI);
        let first_text = viewer_class_name(e, Ptr::new(class_name));
        for step in 0..3 {
            let text = match step {
                0 => first_text,
                1 => typed_call!(
                    super::FAMILY,
                    0x00a5_9af0,
                    point3::get_viewer_string(
                        e,
                        Ptr::new(me + FIELD_CENTER),
                        Ptr::new(NAME_CENTER)
                    )
                )
                .addr(),
                _ => typed_call!(
                    super::FAMILY,
                    0x00a5_9af0,
                    point3::get_viewer_string(
                        e,
                        Ptr::new(me + FIELD_WORLD_CENTER),
                        Ptr::new(NAME_WORLD_CENTER)
                    )
                )
                .addr(),
            };
            append_slot_viewer_text(e, strings, slot, text);
        }
    });
    let mut i = 0u32;
    let mut offset = 0u32;
    while i < e.mem.u32(me + FIELD_NUM_RANGES) {
        let text = ni_alloc(e, VIEWER_BUFFER_SIZE);
        let range = e.mem.u32(me + FIELD_RANGES).wrapping_add(offset);
        let far = load32(e, range.wrapping_add(4));
        let near = load32(e, range);
        e.call(
            NI_SPRINTF,
            &args![text, VIEWER_BUFFER_SIZE, FORMAT_RANGE, i, near, far],
        );
        store_viewer_string_inline(e, strings.addr(), text);
        offset += RANGE_SIZE;
        i += 1;
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_7690, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_76f0, get_rtti() -> Ptr),
        entry!(0x00a9_7700, construct(Ptr) -> Ptr),
        entry!(0x00a9_7740, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_7780, update_world_data(Ptr, Ptr)),
        entry!(0x00a9_78a0, set_num_ranges(Ptr, i32)),
        entry!(0x00a9_7910, get_lod_level(Ptr, Ptr, u32) -> i32),
        entry!(0x00a9_79e0, get_lod_index(Ptr, i32) -> i32),
        entry!(0x00a9_7ba0, copy_members(Ptr, Ptr, u32)),
        entry!(0x00a9_7c00, create_object() -> Ptr),
        entry!(0x00a9_7c50, duplicate(Ptr) -> Ptr),
        entry!(0x00a9_7ce0, create_clone(Ptr, u32) -> Ptr),
        entry!(0x00a9_7d60, save_binary(Ptr, Ptr)),
        entry!(0x00a9_7e20, load_binary(Ptr, Ptr)),
        entry!(0x00a9_7ef0, get_viewer_strings(Ptr, Ptr)),
    ]
}
