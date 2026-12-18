//! `BSStripPSysData` strip point storage, lifecycle, cloning, streaming and viewer strings.

use super::shared::{push_viewer_class_name, push_viewer_string, stream_read, stream_write};
use super::{modifiers, objects, FAMILY};
use crate::nimain::helpers::{
    ni_alloc, ni_free, ni_new, ni_sized_delete, viewer_bool_raw, viewer_f32_bits, viewer_u16,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `BSStripPSysData` vtable, size, RTTI record and field offsets.
const VTABLE: u32 = 0x010b_e514;
const OBJECT_SIZE: u32 = 0x90;
const RTTI: u32 = 0x0120_2680;
const DATA_VERTICES: u32 = 0x08;
const DATA_VERTEX_ARRAY: u32 = 0x20;
const DATA_COLORS: u32 = 0x28;
const DATA_RADII: u32 = 0x4c;
const DATA_ACTIVE: u32 = 0x50;
const DATA_SIZES: u32 = 0x54;
const DATA_INFO: u32 = 0x70;
const STRIP_LIST: u32 = 0x7c;
const MAX_POINT_COUNT: u32 = 0x80;
const START_CAP_SIZE: u32 = 0x84;
const END_CAP_SIZE: u32 = 0x88;
const DO_Z_PRE_PASS: u32 = 0x8c;

/// `BSStripPSysData::StripData` (0x20 bytes per particle).
const STRIP_POINTS: u32 = 0x00;
const STRIP_POINT_COUNT: u32 = 0x04;
const STRIP_HIGHEST_POINT_COUNT: u32 = 0x06;
const STRIP_START_INDEX: u32 = 0x08;
const STRIP_STOP_INDEX: u32 = 0x0c;
const STRIP_MAX_POINT_COUNT: u32 = 0x10;
const STRIP_FIRST_INDEX: u32 = 0x14;
const STRIP_LAST_INDEX: u32 = 0x18;
const STRIP_LAST_TIME: u32 = 0x1c;

/// `BSStripPSysData::PointData` (0x84 bytes per point).
const POINT_SIZE: u32 = 0x84;
const POINT_VERTEX: u32 = 0x0c;
const POINT_DIR: u32 = 0x3c;
const POINT_NORMAL: u32 = 0x48;
const POINT_NORMAL_ALT: u32 = 0x54;
const POINT_COLOR: u32 = 0x6c;
const POINT_F_SIZE: u32 = 0x7c;
const POINT_F_RADII: u32 = 0x80;

/// Globals and viewer string labels.
const INITIAL_TIME: u32 = 0x0101_5f5c;
const DEFAULT_COLOR: u32 = 0x011a_9be0;
const MAX_POINT_COUNT_NAME: u32 = 0x010b_e5ec;
const START_CAP_SIZE_NAME: u32 = 0x010b_e5dc;
const END_CAP_SIZE_NAME: u32 = 0x010b_e5d0;
const DO_Z_PRE_PASS_NAME: u32 = 0x010b_e5c4;

/// Unconverted `NiPSysData` base methods.
const PSYS_DATA_REGISTER_STREAMABLES: u32 = 0x00a7_5f00;
const PSYS_DATA_LINK_OBJECT: u32 = 0x00a7_b7d0;
const PSYS_DATA_IS_EQUAL: u32 = 0x00c2_4de0;
const PSYS_DATA_DESTRUCT: u32 = 0x00c2_4ef0;
const PSYS_DATA_COPY_MEMBERS: u32 = 0x00c2_4f20;
const PSYS_DATA_LOAD_BINARY: u32 = 0x00c2_5340;
const PSYS_DATA_SAVE_BINARY: u32 = 0x00c2_5560;
const PSYS_DATA_GET_VIEWER_STRINGS: u32 = 0x00c2_55b0;

fn strip_at(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem
        .u32(this.wrapping_add(STRIP_LIST))
        .wrapping_add((index & 0xffff) << 5)
}

fn strip_point_at(e: &Engine, this: u32, index: u32, point: u32) -> u32 {
    let points = e
        .mem
        .u32(strip_at(e, this, index).wrapping_add(STRIP_POINTS));
    points.wrapping_add((point & 0xffff).wrapping_mul(POINT_SIZE))
}

fn wrap_index(value: i32, modulus: i32) -> i32 {
    let rest = value.wrapping_rem(modulus);
    if rest < 0 {
        rest.wrapping_add(modulus)
    } else {
        rest
    }
}

fn reset_strip(e: &mut Engine, this: u32, index: u32) {
    let start = x87_quiet_bits(e.global::<u32>(INITIAL_TIME));
    let offset = (index & 0xffff) << 5;
    let at = |e: &Engine| {
        e.mem
            .u32(this.wrapping_add(STRIP_LIST))
            .wrapping_add(offset)
    };
    let address = at(e);
    e.mem.set_u16(address.wrapping_add(STRIP_POINT_COUNT), 0);
    let address = at(e);
    e.mem
        .set_u16(address.wrapping_add(STRIP_HIGHEST_POINT_COUNT), 0);
    let maximum = u32::from(e.mem.u16(this.wrapping_add(MAX_POINT_COUNT)));
    let address = at(e);
    e.mem
        .set_u32(address.wrapping_add(STRIP_MAX_POINT_COUNT), maximum);
    let address = at(e);
    e.mem.set_u32(address.wrapping_add(STRIP_LAST_TIME), start);
    let address = at(e);
    e.mem
        .set_u32(address.wrapping_add(STRIP_FIRST_INDEX), u32::MAX);
    let address = at(e);
    e.mem.set_u32(address.wrapping_add(STRIP_LAST_INDEX), 0);
    let maximum = u32::from(e.mem.u16(this.wrapping_add(MAX_POINT_COUNT)));
    let address = at(e);
    e.mem
        .set_u32(address.wrapping_add(STRIP_STOP_INDEX), maximum);
    let maximum = u32::from(e.mem.u16(this.wrapping_add(MAX_POINT_COUNT)));
    let address = at(e);
    e.mem
        .set_u32(address.wrapping_add(STRIP_START_INDEX), maximum);
}

fn build_strip_geometry(e: &mut Engine, previous: u32, point: u32, position: u32) {
    let radius = x87_load32(e.mem.u32(point.wrapping_add(POINT_F_RADII)));
    let size = x87_store32(x87_mul(
        radius,
        x87_m32(e.mem.u32(point.wrapping_add(POINT_F_SIZE))),
    ));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_2be0,
        crate::nimain::renderer::build_frame_corners(
            e,
            Ptr::new(previous),
            Ptr::new(point),
            Ptr::new(position),
            f32::from_bits(size),
            Ptr::new(point.wrapping_add(POINT_VERTEX)),
            Ptr::new(point.wrapping_add(POINT_NORMAL)),
            Ptr::new(point.wrapping_add(POINT_DIR))
        )
    );
}

fn fill_previous_point(e: &mut Engine, strip: u32, point: i32, previous: u32) {
    let maximum = e.mem.i32(strip.wrapping_add(STRIP_MAX_POINT_COUNT));
    let before = wrap_index(point.wrapping_sub(1), maximum) as u32;
    let offset = before.wrapping_mul(POINT_SIZE);
    for (slot, field) in [POINT_DIR, POINT_NORMAL, POINT_NORMAL_ALT]
        .into_iter()
        .enumerate()
    {
        let points = e.mem.u32(strip.wrapping_add(STRIP_POINTS));
        e.mem.set_u32(
            previous.wrapping_add(4 * slot as u32),
            points.wrapping_add(offset).wrapping_add(field),
        );
    }
}

// Typed from 00a817a0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(PSYS_DATA_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00a817b0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(PSYS_DATA_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
}

// Typed from 00c25ee0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c25cd0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(PSYS_DATA_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let (mine, theirs) = (this.addr(), other.addr());
    if e.mem.u16(theirs.wrapping_add(MAX_POINT_COUNT))
        != e.mem.u16(mine.wrapping_add(MAX_POINT_COUNT))
    {
        return false;
    }
    for offset in [START_CAP_SIZE, END_CAP_SIZE] {
        let other_val = x87_load32(e.mem.u32(theirs.wrapping_add(offset)));
        let my_val = x87_load32(e.mem.u32(mine.wrapping_add(offset)));
        if my_val != other_val {
            return false;
        }
    }
    e.mem.u8(theirs.wrapping_add(DO_Z_PRE_PASS)) == e.mem.u8(mine.wrapping_add(DO_Z_PRE_PASS))
}

// Typed from 00c25d40
pub fn initialize_point(e: &mut Engine, this: Ptr, index: u32) {
    reset_strip(e, this.addr(), index);
}

// Typed from 00c25db0
pub fn point_count(e: &mut Engine, this: Ptr, index: u32) -> u16 {
    let at = strip_at(e, this.addr(), index);
    e.mem.u16(at.wrapping_add(STRIP_POINT_COUNT))
}

// Typed from 00c25dd0
pub fn max_point_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr().wrapping_add(MAX_POINT_COUNT))
}

// Typed from 00c25de0
pub fn last_time(e: &mut Engine, this: Ptr, index: u32) -> f64 {
    let at = strip_at(e, this.addr(), index);
    x87_load32(e.mem.u32(at.wrapping_add(STRIP_LAST_TIME)))
}

// Typed from 00c25e00
pub fn point_at(e: &mut Engine, this: Ptr, index: u32, point: u32) -> u32 {
    strip_point_at(e, this.addr(), index, point)
}

// Typed from 00c25e20
pub fn point_size(e: &mut Engine, this: Ptr, index: u32, point: u32) -> f64 {
    let at = strip_point_at(e, this.addr(), index, point);
    x87_load32(e.mem.u32(at.wrapping_add(POINT_F_SIZE)))
}

// Typed from 00c25e40
pub fn point_radius(e: &mut Engine, this: Ptr, index: u32, point: u32) -> f64 {
    let at = strip_point_at(e, this.addr(), index, point);
    x87_load32(e.mem.u32(at.wrapping_add(POINT_F_RADII)))
}

// Typed from 00c25e70
pub fn point_vertex(e: &mut Engine, this: Ptr, index: u32, point: u32) -> u32 {
    strip_point_at(e, this.addr(), index, point).wrapping_add(POINT_VERTEX)
}

// Typed from 00c25e90
pub fn point_normal(e: &mut Engine, this: Ptr, index: u32, point: u32) -> u32 {
    strip_point_at(e, this.addr(), index, point).wrapping_add(POINT_NORMAL)
}

// Typed from 00c25eb0
pub fn highest_point_step(e: &mut Engine, this: Ptr, index: u32) -> f64 {
    let at = strip_at(e, this.addr(), index);
    let highest = f64::from(e.mem.u16(at.wrapping_add(STRIP_HIGHEST_POINT_COUNT)));
    let span = x87_sub(highest, 1.0);
    let step = x87_store32(x87_div(1.0, span));
    x87_load32(step)
}

// Typed from 00c25ef0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = u32::from(e.mem.u16(base.wrapping_add(DATA_VERTICES)));
    e.mem.set_u32(base, VTABLE);
    let mut offset = 0u32;
    for _ in 0..count {
        let points = e.mem.u32(
            e.mem
                .u32(base.wrapping_add(STRIP_LIST))
                .wrapping_add(offset),
        );
        ni_free(e, points);
        let strips = e.mem.u32(base.wrapping_add(STRIP_LIST));
        e.mem.set_u32(strips.wrapping_add(offset), 0);
        offset = offset.wrapping_add(0x20);
    }
    let strips = e.mem.u32(base.wrapping_add(STRIP_LIST));
    ni_free(e, strips);
    e.call(PSYS_DATA_DESTRUCT, &args![this]);
}

// Typed from 00c25f40
pub fn remove_particle(e: &mut Engine, this: Ptr, index: u32) {
    let base = this.addr();
    let offset = (index & 0xffff) << 5;
    let at = e
        .mem
        .u32(base.wrapping_add(STRIP_LIST))
        .wrapping_add(offset);
    if e.mem.u16(at.wrapping_add(STRIP_POINT_COUNT)) > 1 {
        let first = e
            .mem
            .i32(at.wrapping_add(STRIP_FIRST_INDEX))
            .wrapping_add(1);
        let maximum = e.mem.i32(at.wrapping_add(STRIP_MAX_POINT_COUNT));
        e.mem.set_u32(
            at.wrapping_add(STRIP_FIRST_INDEX),
            wrap_index(first, maximum) as u32,
        );
        let at = e
            .mem
            .u32(base.wrapping_add(STRIP_LIST))
            .wrapping_add(offset);
        let count = e
            .mem
            .u16(at.wrapping_add(STRIP_POINT_COUNT))
            .wrapping_add(0xffff);
        e.mem.set_u16(at.wrapping_add(STRIP_POINT_COUNT), count);
        let at = e
            .mem
            .u32(base.wrapping_add(STRIP_LIST))
            .wrapping_add(offset);
        let stop = e.mem.u32(at.wrapping_add(STRIP_STOP_INDEX)).wrapping_sub(1);
        e.mem.set_u32(at.wrapping_add(STRIP_STOP_INDEX), stop);
        return;
    }
    let last = u32::from(e.mem.u16(base.wrapping_add(DATA_ACTIVE)).wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c2_4cc0,
        modifiers::remove_particle(e, Ptr::new(base), index)
    );
    if index & 0xffff == last {
        return;
    }
    let strips = e.mem.u32(base.wrapping_add(STRIP_LIST));
    let own = strips.wrapping_add(offset);
    let other = strips.wrapping_add(last << 5);
    let mut saved = [0u32; 8];
    for (word, slot) in saved.iter_mut().enumerate() {
        *slot = e.mem.u32(own.wrapping_add(4 * word as u32));
    }
    for word in 0..8u32 {
        let value = e.mem.u32(other.wrapping_add(4 * word));
        e.mem.set_u32(own.wrapping_add(4 * word), value);
    }
    let other = e
        .mem
        .u32(base.wrapping_add(STRIP_LIST))
        .wrapping_add(last << 5);
    for (word, value) in saved.into_iter().enumerate() {
        e.mem.set_u32(other.wrapping_add(4 * word as u32), value);
    }
}

// Typed from 00c26000
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: u32) {
    let (base, target) = (this.addr(), clone.addr());
    e.call(PSYS_DATA_COPY_MEMBERS, &args![this, clone, cloning]);
    let maximum = e.mem.u16(base.wrapping_add(MAX_POINT_COUNT));
    e.mem.set_u16(target.wrapping_add(MAX_POINT_COUNT), maximum);
    for offset in [START_CAP_SIZE, END_CAP_SIZE] {
        let value = x87_quiet_bits(e.mem.u32(base.wrapping_add(offset)));
        e.mem.set_u32(target.wrapping_add(offset), value);
    }
    let pre_pass = e.mem.u8(base.wrapping_add(DO_Z_PRE_PASS));
    e.mem.set_u8(target.wrapping_add(DO_Z_PRE_PASS), pre_pass);
    let count = u32::from(e.mem.u16(base.wrapping_add(DATA_VERTICES)));
    let strips = ni_alloc(e, count << 5);
    let mut offset = 0u32;
    for _ in 0..count {
        let new_strip = strips.wrapping_add(offset);
        let old = |e: &Engine| {
            e.mem
                .u32(base.wrapping_add(STRIP_LIST))
                .wrapping_add(offset)
        };
        let time = x87_quiet_bits(e.mem.u32(old(e).wrapping_add(STRIP_LAST_TIME)));
        e.mem.set_u32(new_strip.wrapping_add(STRIP_LAST_TIME), time);
        let value = e.mem.u16(old(e).wrapping_add(STRIP_POINT_COUNT));
        e.mem
            .set_u16(new_strip.wrapping_add(STRIP_POINT_COUNT), value);
        let value = e.mem.u16(old(e).wrapping_add(STRIP_HIGHEST_POINT_COUNT));
        e.mem
            .set_u16(new_strip.wrapping_add(STRIP_HIGHEST_POINT_COUNT), value);
        for field in [
            STRIP_STOP_INDEX,
            STRIP_START_INDEX,
            STRIP_MAX_POINT_COUNT,
            STRIP_FIRST_INDEX,
        ] {
            let value = e.mem.u32(old(e).wrapping_add(field));
            e.mem.set_u32(new_strip.wrapping_add(field), value);
        }
        let points_bytes = e
            .mem
            .u32(new_strip.wrapping_add(STRIP_MAX_POINT_COUNT))
            .wrapping_mul(POINT_SIZE);
        let last = e.mem.u32(old(e).wrapping_add(STRIP_LAST_INDEX));
        e.mem
            .set_u32(new_strip.wrapping_add(STRIP_LAST_INDEX), last);
        let list = ni_alloc(e, points_bytes);
        e.mem.set_u32(new_strip.wrapping_add(STRIP_POINTS), list);
        let source = old(e);
        let bytes =
            u32::from(e.mem.u16(source.wrapping_add(STRIP_POINT_COUNT))).wrapping_mul(POINT_SIZE);
        let from = e.mem.u32(source.wrapping_add(STRIP_POINTS));
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, list, from, bytes)
        );
        offset = offset.wrapping_add(0x20);
    }
    e.mem.set_u32(target.wrapping_add(STRIP_LIST), strips);
}

// Typed from 00c26120
pub fn add_point(e: &mut Engine, this: Ptr, index: u32, _unused: u32) {
    let base = this.addr();
    let particle = index & 0xffff;
    let info = e
        .mem
        .u32(base.wrapping_add(DATA_INFO))
        .wrapping_add(particle.wrapping_mul(0x1c));
    let age = x87_load32(e.mem.u32(info.wrapping_add(0x0c)));
    let lifespan = x87_load32(e.mem.u32(info.wrapping_add(0x10)));
    if lifespan < age {
        return;
    }
    e.with_stack(0x0c, |e, previous| {
        let previous = previous.addr();
        let strip = e
            .mem
            .u32(base.wrapping_add(STRIP_LIST))
            .wrapping_add(particle << 5);
        for slot in 0..3u32 {
            e.mem.set_u32(previous.wrapping_add(4 * slot), 0);
        }
        let last_index = e.mem.i32(strip.wrapping_add(STRIP_LAST_INDEX));
        let maximum = e.mem.i32(strip.wrapping_add(STRIP_MAX_POINT_COUNT));
        let last = wrap_index(last_index.wrapping_sub(1), maximum);
        let count = e.mem.u16(strip.wrapping_add(STRIP_POINT_COUNT));
        if count == 0 {
            e.mem.set_u32(strip.wrapping_add(STRIP_FIRST_INDEX), 0);
        } else {
            if count > 1 {
                fill_previous_point(e, strip, last, previous);
            }
            let point = e
                .mem
                .u32(strip.wrapping_add(STRIP_POINTS))
                .wrapping_add((last as u32).wrapping_mul(POINT_SIZE));
            let vertices = e.mem.u32(base.wrapping_add(DATA_VERTEX_ARRAY));
            let position = vertices.wrapping_add(particle.wrapping_mul(0x0c));
            build_strip_geometry(e, previous, point, position);
        }
        let last_index = e.mem.i32(strip.wrapping_add(STRIP_LAST_INDEX));
        if e.mem.u16(strip.wrapping_add(STRIP_POINT_COUNT)) == 0 {
            for slot in 0..3u32 {
                e.mem.set_u32(previous.wrapping_add(4 * slot), 0);
            }
        } else {
            fill_previous_point(e, strip, last_index, previous);
        }
        let offset = (last_index as u32).wrapping_mul(POINT_SIZE);
        let vertices = e.mem.u32(base.wrapping_add(DATA_VERTEX_ARRAY));
        let position = vertices.wrapping_add(particle.wrapping_mul(0x0c));
        let point = e
            .mem
            .u32(strip.wrapping_add(STRIP_POINTS))
            .wrapping_add(offset);
        for word in 0..3u32 {
            let value = e.mem.u32(position.wrapping_add(4 * word));
            e.mem.set_u32(point.wrapping_add(4 * word), value);
        }
        let sizes = e.mem.u32(base.wrapping_add(DATA_SIZES));
        let size = x87_quiet_bits(e.mem.u32(sizes.wrapping_add(particle * 4)));
        let point = e
            .mem
            .u32(strip.wrapping_add(STRIP_POINTS))
            .wrapping_add(offset);
        e.mem.set_u32(point.wrapping_add(POINT_F_SIZE), size);
        let radii = e.mem.u32(base.wrapping_add(DATA_RADII));
        let radius = x87_quiet_bits(e.mem.u32(radii.wrapping_add(particle * 4)));
        let point = e
            .mem
            .u32(strip.wrapping_add(STRIP_POINTS))
            .wrapping_add(offset);
        e.mem.set_u32(point.wrapping_add(POINT_F_RADII), radius);
        let colors = e.mem.u32(base.wrapping_add(DATA_COLORS));
        if colors != 0 {
            let color = colors.wrapping_add(particle << 4);
            let point = e
                .mem
                .u32(strip.wrapping_add(STRIP_POINTS))
                .wrapping_add(offset);
            for word in 0..4u32 {
                let value = e.mem.u32(color.wrapping_add(4 * word));
                e.mem
                    .set_u32(point.wrapping_add(POINT_COLOR + 4 * word), value);
            }
        }
        let point = e
            .mem
            .u32(strip.wrapping_add(STRIP_POINTS))
            .wrapping_add(offset);
        build_strip_geometry(e, previous, point, 0);
        let count = e.mem.u16(strip.wrapping_add(STRIP_POINT_COUNT));
        if count < e.mem.u16(base.wrapping_add(MAX_POINT_COUNT)) {
            let highest = e
                .mem
                .u16(strip.wrapping_add(STRIP_HIGHEST_POINT_COUNT))
                .wrapping_add(1);
            e.mem
                .set_u16(strip.wrapping_add(STRIP_HIGHEST_POINT_COUNT), highest);
            let start = e
                .mem
                .u32(strip.wrapping_add(STRIP_START_INDEX))
                .wrapping_sub(1);
            e.mem.set_u32(strip.wrapping_add(STRIP_START_INDEX), start);
            e.mem
                .set_u16(strip.wrapping_add(STRIP_POINT_COUNT), count.wrapping_add(1));
        } else {
            let first = e
                .mem
                .i32(strip.wrapping_add(STRIP_FIRST_INDEX))
                .wrapping_add(1);
            let maximum = e.mem.i32(strip.wrapping_add(STRIP_MAX_POINT_COUNT));
            e.mem.set_u32(
                strip.wrapping_add(STRIP_FIRST_INDEX),
                wrap_index(first, maximum) as u32,
            );
        }
        let next = e
            .mem
            .i32(strip.wrapping_add(STRIP_LAST_INDEX))
            .wrapping_add(1);
        let maximum = e.mem.i32(strip.wrapping_add(STRIP_MAX_POINT_COUNT));
        e.mem.set_u32(
            strip.wrapping_add(STRIP_LAST_INDEX),
            wrap_index(next, maximum) as u32,
        );
    });
}

// Typed from 00c26350
pub fn point_color(e: &mut Engine, this: Ptr, index: u32, point: u32) -> u32 {
    if e.mem.u32(this.addr().wrapping_add(DATA_COLORS)) == 0 {
        return DEFAULT_COLOR;
    }
    strip_point_at(e, this.addr(), index, point).wrapping_add(POINT_COLOR)
}

// Typed from 00c26380
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c2_5ef0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c263b0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let clone = ni_new(e, OBJECT_SIZE);
    if clone != 0 {
        typed_call!(
            FAMILY,
            0x00c2_4c90,
            objects::psys_data_constructor(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, VTABLE);
        e.mem.set_u32(clone.wrapping_add(STRIP_LIST), 0);
    }
    typed_call!(
        FAMILY,
        0x00c2_6000,
        copy_members(e, this, Ptr::new(clone), cloning)
    );
    clone
}

// Typed from 00c26410
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    e.call(PSYS_DATA_LOAD_BINARY, &args![this, stream]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        stream_read(
            e,
            stream_addr,
            base.wrapping_add(MAX_POINT_COUNT),
            2,
            2,
            slot,
        );
        stream_read(
            e,
            stream_addr,
            base.wrapping_add(START_CAP_SIZE),
            4,
            4,
            slot,
        );
        stream_read(e, stream_addr, base.wrapping_add(END_CAP_SIZE), 4, 4, slot);
        stream_read(e, stream_addr, base.wrapping_add(DO_Z_PRE_PASS), 1, 1, slot);
    });
    let count = u32::from(e.mem.u16(base.wrapping_add(DATA_VERTICES)));
    let strips = ni_alloc(e, count << 5);
    e.mem.set_u32(base.wrapping_add(STRIP_LIST), strips);
    for index in 0..count {
        let points_bytes =
            u32::from(e.mem.u16(base.wrapping_add(MAX_POINT_COUNT))).wrapping_mul(POINT_SIZE);
        let list = ni_alloc(e, points_bytes);
        let strips = e.mem.u32(base.wrapping_add(STRIP_LIST));
        e.mem.set_u32(strips.wrapping_add(index << 5), list);
        reset_strip(e, base, index);
    }
}

// Typed from 00c26570
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    e.call(PSYS_DATA_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        stream_write(e, stream_addr, base.wrapping_add(MAX_POINT_COUNT), 2, slot);
        stream_write(e, stream_addr, base.wrapping_add(START_CAP_SIZE), 4, slot);
        stream_write(e, stream_addr, base.wrapping_add(END_CAP_SIZE), 4, slot);
        stream_write(e, stream_addr, base.wrapping_add(DO_Z_PRE_PASS), 1, slot);
    });
}

// Typed from 00c26630
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    e.call(PSYS_DATA_GET_VIEWER_STRINGS, &args![this, strings]);
    push_viewer_class_name(e, strings, RTTI);
    let maximum = e.mem.u16(base.wrapping_add(MAX_POINT_COUNT));
    let text = viewer_u16(e, MAX_POINT_COUNT_NAME, maximum);
    push_viewer_string(e, strings, text);
    for (offset, label) in [
        (START_CAP_SIZE, START_CAP_SIZE_NAME),
        (END_CAP_SIZE, END_CAP_SIZE_NAME),
    ] {
        let value = x87_quiet_bits(e.mem.u32(base.wrapping_add(offset)));
        let text = viewer_f32_bits(e, label, value);
        push_viewer_string(e, strings, text);
    }
    let pre_pass = e.mem.u8(base.wrapping_add(DO_Z_PRE_PASS));
    let text = viewer_bool_raw(e, DO_Z_PRE_PASS_NAME, pre_pass);
    push_viewer_string(e, strings, text);
}
