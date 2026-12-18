//! `NiPSysDragFieldModifier` updates, cloning, streaming, equality and viewer strings
//! (`gamebryo-044`: 10 functions).

use super::shared::{
    copy_words, field_in_system_space, modifier_scalar_deleting_destructor, push_viewer_class_name,
    push_viewer_string, stream_read, stream_write,
};
use super::FAMILY;
use crate::nimain::helpers::{ni_new, viewer_bool_raw};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiPSysDragFieldModifier` RTTI record, vtable, size and field offsets.
const RTTI: u32 = 0x0120_2770;
const CLONE_VTABLE: u32 = 0x010b_ff2c;
const OBJECT_SIZE: u32 = 0x40;
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE: u32 = 0x28;
const MAX_DISTANCE_SQUARED: u32 = 0x2c;
const USE_DIRECTION: u32 = 0x30;
const DIRECTION: u32 = 0x34;

/// `NiPSysData`, `NiParticleInfo` and `NiTransform` offsets.
const DATA_VERTICES: u32 = 0x20;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFOS: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;
const TRANSFORM_SIZE: u32 = 0x34;
const TRANSLATION: u32 = 0x24;

/// Globals and viewer-string labels.
const ZERO_POINT: u32 = 0x011f_426c;
const ONE_F64: u32 = 0x0101_2070;
const LABEL_USE_DIRECTION: u32 = 0x010b_ffd0;
const LABEL_DIRECTION: u32 = 0x0104_4b44;

/// Unconverted `NiPSysFieldModifier` base functions.
const FIELD_MODIFIER_IS_EQUAL: u32 = 0x00c3_2060;
const FIELD_MODIFIER_LOAD_BINARY: u32 = 0x00c3_2120;
const FIELD_MODIFIER_SAVE_BINARY: u32 = 0x00c3_21f0;
const FIELD_MODIFIER_GET_VIEWER_STRINGS: u32 = 0x00c3_22b0;

fn read_point(e: &Engine, addr: u32) -> [u32; 3] {
    [e.mem.u32(addr), e.mem.u32(addr + 4), e.mem.u32(addr + 8)]
}

fn zero_velocity(e: &mut Engine, velocity: u32) {
    for word in 0..3u32 {
        let value = e.global::<u32>(ZERO_POINT + 4 * word);
        e.mem.set_u32(velocity + 4 * word, value);
    }
}

fn scale_velocity(e: &mut Engine, velocity: u32, scale: f64) {
    let x = x87_mul(x87_load32(e.mem.u32(velocity)), scale);
    e.mem.set_u32(velocity, x87_store32(x));
    let y = x87_mul(x87_load32(e.mem.u32(velocity + 4)), scale);
    e.mem.set_u32(velocity + 4, x87_store32(y));
    let z = x87_mul(scale, x87_m32(e.mem.u32(velocity + 8)));
    e.mem.set_u32(velocity + 8, x87_store32(z));
}

// Typed from 00c2c800
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2c810
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c2c830
pub fn update_unbounded_no_dir(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    let base = this.addr();
    let data = data.addr();
    let time = x87_load32(time.to_bits());
    let mut index: u16 = 0;
    while index < e.mem.u16(data + DATA_ACTIVE) {
        let info = e
            .mem
            .u32(data + DATA_INFOS)
            .wrapping_add(u32::from(index) * INFO_SIZE);
        let elapsed = x87_sub(time, x87_m32(e.mem.u32(info + INFO_LAST_UPDATE)));
        let magnitude = x87_m32(e.mem.u32(base + MAGNITUDE));
        let drag = x87_load32(x87_store32(x87_mul(elapsed, magnitude)));
        if drag < 1.0 {
            let scale = x87_load32(x87_store32(x87_sub(1.0, drag)));
            scale_velocity(e, info, scale);
        } else {
            zero_velocity(e, info);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00c2c8d0
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = Ptr::new(block);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00c3_1ff0,
            super::field_modifier::construct(e, clone)
        );
        e.mem.set_u32(block, CLONE_VTABLE);
        e.mem.set_u8(block + USE_DIRECTION, 0);
        zero_velocity(e, block + DIRECTION);
    }
    typed_call!(
        super::FAMILY,
        0x00c3_2020,
        super::field_modifier::copy_members(e, this, clone, process)
    );
    let use_direction = e.mem.u8(this.addr() + USE_DIRECTION);
    e.mem.set_u8(clone.addr() + USE_DIRECTION, use_direction);
    copy_words(e, clone.addr() + DIRECTION, this.addr() + DIRECTION, 3);
    clone
}

// Typed from 00c2c950
pub fn update_no_attenuation_no_dir(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    let base = this.addr();
    let data = data.addr();
    e.with_stack(0xa0, |e, frame| {
        let field_world = frame.addr();
        let inverse = field_world + TRANSFORM_SIZE;
        let product = field_world + 0x68;
        field_in_system_space(e, base, field_world, product, inverse);
        let origin = read_point(e, product + TRANSLATION).map(x87_load32);
        let mut index: u16 = 0;
        while index < e.mem.u16(data + DATA_ACTIVE) {
            let info = e
                .mem
                .u32(data + DATA_INFOS)
                .wrapping_add(u32::from(index) * INFO_SIZE);
            let elapsed = x87_sub(
                x87_load32(time.to_bits()),
                x87_m32(e.mem.u32(info + INFO_LAST_UPDATE)),
            );
            let magnitude = x87_m32(e.mem.u32(base + MAGNITUDE));
            let drag = x87_load32(x87_store32(x87_mul(elapsed, magnitude)));
            let current = index;
            index = index.wrapping_add(1);
            if drag == 0.0 {
                continue;
            }
            let vertex = e
                .mem
                .u32(data + DATA_VERTICES)
                .wrapping_add(u32::from(current) * 12);
            let position = read_point(e, vertex);
            let offset: [f64; 3] = std::array::from_fn(|i| {
                x87_load32(x87_store32(x87_sub(x87_load32(position[i]), origin[i])))
            });
            let yy = x87_mul(offset[1], offset[1]);
            let xx = x87_mul(offset[0], offset[0]);
            let zz = x87_mul(offset[2], offset[2]);
            let squared = x87_store32(x87_add(zz, x87_add(xx, yy)));
            let limit = x87_load32(e.mem.u32(base + MAX_DISTANCE_SQUARED));
            if !(limit >= x87_load32(squared)) {
                continue;
            }
            if 1.0 > drag {
                let scale = x87_load32(x87_store32(x87_sub(1.0, drag)));
                scale_velocity(e, info, scale);
            } else {
                zero_velocity(e, info);
            }
        }
    });
}

// Typed from 00c2cae0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(FIELD_MODIFIER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    if e.mem.u8(other.addr() + USE_DIRECTION) != e.mem.u8(this.addr() + USE_DIRECTION) {
        return false;
    }
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(other.addr() + DIRECTION),
            Ptr::new(this.addr() + DIRECTION)
        )
    )
}

// Typed from 00c2cb20
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    let base = this.addr();
    let magnitude = x87_m32(e.mem.u32(base + MAGNITUDE));
    if 0.0 == magnitude {
        return;
    }
    if e.mem.u16(data.addr() + DATA_ACTIVE) == 0 || e.mem.u32(base + FIELD_OBJECT) == 0 {
        return;
    }
    if e.mem.u8(base + USE_DIRECTION) == 0 && 0.0 == x87_m32(e.mem.u32(base + ATTENUATION)) {
        let time = f32::from_bits(x87_quiet_bits(time.to_bits()));
        if e.mem.u8(base + USE_MAX_DISTANCE) != 0 {
            typed_call!(
                FAMILY,
                0x00c2_c950,
                update_no_attenuation_no_dir(e, this, time, data)
            );
        } else {
            typed_call!(
                FAMILY,
                0x00c2_c830,
                update_unbounded_no_dir(e, this, time, data)
            );
        }
        return;
    }
    let data_addr = data.addr();
    e.with_stack(0x100, |e, frame| {
        let field_world = frame.addr();
        let inverse = field_world + TRANSFORM_SIZE;
        let product = field_world + 0x68;
        let turned = field_world + 0xa0;
        let direction = field_world + 0xb0;
        let velocity = field_world + 0xc0;
        field_in_system_space(e, base, field_world, product, inverse);
        if e.mem.u8(base + USE_DIRECTION) != 0 {
            let own = base + DIRECTION;
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9090,
                crate::cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    Ptr::new(own),
                    Ptr::new(ZERO_POINT)
                )
            ) {
                let result = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        Ptr::new(product),
                        Ptr::new(turned),
                        Ptr::new(own)
                    )
                )
                .addr();
                copy_words(e, direction, result, 3);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, Ptr::new(direction))
                );
            }
        }
        let origin = read_point(e, product + TRANSLATION);
        let mut index: u16 = 0;
        while index < e.mem.u16(data_addr + DATA_ACTIVE) {
            let info = e
                .mem
                .u32(data_addr + DATA_INFOS)
                .wrapping_add(u32::from(index) * INFO_SIZE);
            let current = index;
            index = index.wrapping_add(1);
            let elapsed = x87_store32(x87_sub(
                x87_load32(time.to_bits()),
                x87_m32(e.mem.u32(info + INFO_LAST_UPDATE)),
            ));
            if 0.0 == x87_m32(elapsed) {
                continue;
            }
            let vertex = e
                .mem
                .u32(data_addr + DATA_VERTICES)
                .wrapping_add(u32::from(current) * 12);
            let position = read_point(e, vertex);
            let offset: [f64; 3] = std::array::from_fn(|i| {
                x87_load32(x87_store32(x87_sub(
                    x87_load32(position[i]),
                    x87_m32(origin[i]),
                )))
            });
            let xx = x87_mul(offset[0], offset[0]);
            let yy = x87_mul(offset[1], offset[1]);
            let zz = x87_mul(offset[2], offset[2]);
            let squared = x87_store32(x87_add(x87_add(yy, xx), zz));
            let root = typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, x87_load32(squared))
            );
            let distance = x87_store32(x87_load32(x87_store32(root)));
            if e.mem.u8(base + USE_MAX_DISTANCE) != 0 {
                let limit = x87_load32(e.mem.u32(base + MAX_DISTANCE));
                if !(limit >= x87_load32(distance)) {
                    continue;
                }
            }
            let mut strength = 1.0f32.to_bits();
            if e.mem.u8(base + USE_DIRECTION) != 0 {
                copy_words(e, velocity, info, 3);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, Ptr::new(velocity))
                );
                let v = read_point(e, velocity);
                let d = read_point(e, direction);
                let yy = x87_mul(x87_load32(v[1]), x87_m32(d[1]));
                let xx = x87_mul(x87_load32(d[0]), x87_m32(v[0]));
                let zz = x87_mul(x87_load32(v[2]), x87_m32(d[2]));
                strength = x87_store32(x87_add(x87_add(yy, xx), zz));
            }
            let drag = x87_mul(x87_load32(elapsed), x87_m32(e.mem.u32(base + MAGNITUDE)));
            let drag = x87_mul(drag, x87_m32(strength));
            let attenuation = x87_load32(e.mem.u32(base + ATTENUATION));
            let divisor = x87_mul(attenuation, x87_m32(distance));
            let divisor = x87_add(divisor, e.global::<f64>(ONE_F64));
            let drag = x87_load32(x87_store32(x87_div(drag, divisor)));
            if drag < 1.0 {
                let change = [
                    x87_store32(x87_mul(x87_load32(e.mem.u32(info)), drag)),
                    x87_store32(x87_mul(x87_load32(e.mem.u32(info + 4)), drag)),
                    x87_store32(x87_mul(drag, x87_m32(e.mem.u32(info + 8)))),
                ];
                for (i, delta) in change.into_iter().enumerate() {
                    let slot = info + 4 * i as u32;
                    let value = x87_sub(x87_load32(e.mem.u32(slot)), x87_m32(delta));
                    e.mem.set_u32(slot, x87_store32(value));
                }
            } else {
                zero_velocity(e, info);
            }
        }
    });
}

// Typed from 00c2ce10
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    e.call(FIELD_MODIFIER_LOAD_BINARY, &args![this, stream]);
    e.with_stack(8, |e, locals| {
        let flag = locals.addr();
        // Matches 00c2ce32 reading into the stream argument's stack slot.
        e.mem.set_u32(flag, stream.addr());
        stream_read(e, stream.addr(), flag, 1, 1, flag + 4);
        e.mem
            .set_u8(base + USE_DIRECTION, u8::from(e.mem.u8(flag) != 0));
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, Ptr::new(base + DIRECTION), stream)
    );
}

// Typed from 00c2ce70
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    e.call(FIELD_MODIFIER_SAVE_BINARY, &args![this, stream]);
    let use_direction = e.mem.u8(base + USE_DIRECTION);
    e.with_stack(8, |e, locals| {
        let flag = locals.addr();
        e.mem.set_u8(flag, use_direction);
        stream_write(e, stream.addr(), flag, 1, flag + 4);
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(base + DIRECTION), stream)
    );
}

// Typed from 00c2cec0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    e.call(FIELD_MODIFIER_GET_VIEWER_STRINGS, &args![this, strings]);
    push_viewer_class_name(e, strings, RTTI);
    let use_direction = e.mem.u8(base + USE_DIRECTION);
    let text = viewer_bool_raw(e, LABEL_USE_DIRECTION, use_direction);
    push_viewer_string(e, strings, text);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9af0,
        crate::nimain::point3::get_viewer_string(
            e,
            Ptr::new(base + DIRECTION),
            Ptr::new(LABEL_DIRECTION)
        )
    )
    .addr();
    push_viewer_string(e, strings, text);
}
