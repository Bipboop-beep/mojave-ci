//! `NiPSysRadialFieldModifier` methods (`gamebryo-046`: 8 functions).

#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::shared::{
    field_in_system_space, push_viewer_class_name, push_viewer_string, stream_read, stream_write,
};
use super::{NiPSysData, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_f32_bits};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiPSysRadialFieldModifier` vtable, size, RTTI record and viewer label.
const VTABLE: u32 = 0x010b_e99c;
const OBJECT_SIZE: u32 = 0x34;
const RTTI: u32 = 0x0120_26b0;
const LABEL_RADIAL_TYPE: u32 = 0x010b_ea40;

/// Field offsets on `NiPSysFieldModifier`, `NiPSysRadialFieldModifier` and `NiParticleInfo`.
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE_SQR: u32 = 0x2c;
const RADIAL_TYPE: u32 = 0x30;
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;
const HALF_DOUBLE: u32 = 0x0101_1588;

/// Unconverted `NiPSysFieldModifier` base methods.
const FIELD_MODIFIER_IS_EQUAL: u32 = 0x00c3_2060;
const FIELD_MODIFIER_LOAD_BINARY: u32 = 0x00c3_2120;
const FIELD_MODIFIER_SAVE_BINARY: u32 = 0x00c3_21f0;
const FIELD_MODIFIER_GET_VIEWER_STRINGS: u32 = 0x00c3_22b0;

fn add_velocity(e: &mut Engine, info: u32, v: [u32; 3]) {
    let x = x87_add(x87_load32(e.mem.u32(info)), x87_m32(v[0]));
    e.mem.set_u32(info, x87_store32(x));
    let y_at = info.wrapping_add(4);
    let y = x87_add(x87_load32(e.mem.u32(y_at)), x87_m32(v[1]));
    e.mem.set_u32(y_at, x87_store32(y));
    let z_at = info.wrapping_add(8);
    let z = x87_add(x87_load32(v[2]), x87_m32(e.mem.u32(z_at)));
    e.mem.set_u32(z_at, x87_store32(z));
}

// Typed from 00c285c0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c27770
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let s = stream.addr();
    e.call(FIELD_MODIFIER_SAVE_BINARY, &args![this, s]);
    e.with_stack(4, |e, argument_slot| {
        e.mem.set_u32(argument_slot.addr(), s);
        let radial = this.addr().wrapping_add(RADIAL_TYPE);
        stream_write(e, s, radial, 4, argument_slot.addr());
    });
}

// Typed from 00c285a0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(FIELD_MODIFIER_IS_EQUAL, &args![this, other]).bool()
}

// Typed from 00c285d0
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = Ptr::new(block);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00c3_1ff0,
            super::field_modifier::construct(e, clone)
        );
        e.mem.set_u32(block.wrapping_add(RADIAL_TYPE), 0);
        e.mem.set_u32(block, VTABLE);
    }
    typed_call!(
        super::FAMILY,
        0x00c3_2020,
        super::field_modifier::copy_members(e, this, clone, process)
    );
    clone
}

// Typed from 00c28620
pub fn update_no_attenuation_no_dir_no_dist(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    data: Ptr<NiPSysData>,
) {
    let base = this.addr();
    e.with_stack(0xc8, |e, frame| {
        let at = |x: u32| frame.addr() + x;
        field_in_system_space(e, base, at(0x5c), at(0x28), at(0x90));
        let magnitude = x87_quiet_bits(e.mem.u32(base.wrapping_add(MAGNITUDE)));
        let mut position = e.get(data, NiPSysData::m_pkVertex);
        e.mem.set_u32(at(0x0c), magnitude);
        let mut i: u16 = 0;
        if i >= e.get(data, NiPSysData::m_usActive) {
            return;
        }
        let local = |e: &Engine, x: u32| x87_load32(e.mem.u32(at(x)));
        let now = x87_load32(time.to_bits());
        let (tz, ty, tx, magnitude) = (
            local(e, 0x54),
            local(e, 0x50),
            local(e, 0x4c),
            local(e, 0x0c),
        );
        loop {
            let info = e
                .get(data, NiPSysData::m_pkParticleInfo)
                .wrapping_add(u32::from(i) * INFO_SIZE);
            let last = e.mem.u32(info.wrapping_add(INFO_LAST_UPDATE));
            e.mem
                .set_u32(at(0x0c), x87_store32(x87_sub(now, x87_m32(last))));
            let elapsed = local(e, 0x0c);
            if elapsed != 0.0 {
                let p = position;
                position = position.wrapping_add(0x0c);
                for (k, t) in [tx, ty, tz].into_iter().enumerate() {
                    let offset = x87_sub(x87_load32(e.mem.u32(p.wrapping_add(4 * k as u32))), t);
                    e.mem.set_u32(at(0x1c + 4 * k as u32), x87_store32(offset));
                }
                e.mem
                    .set_u32(at(0x0c), x87_store32(x87_mul(elapsed, magnitude)));
                let step = local(e, 0x0c);
                let vx = x87_store32(x87_mul(local(e, 0x1c), step));
                e.mem.set_u32(at(0x10), vx);
                let vy = x87_store32(x87_mul(local(e, 0x20), step));
                e.mem.set_u32(at(0x14), vy);
                let vz = x87_store32(x87_mul(step, x87_m32(e.mem.u32(at(0x24)))));
                e.mem.set_u32(at(0x18), vz);
                add_velocity(e, info, [vx, vy, vz]);
            }
            i = i.wrapping_add(1);
            if i >= e.get(data, NiPSysData::m_usActive) {
                break;
            }
        }
    });
}

// Typed from 00c28760
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let s = stream.addr();
    e.call(FIELD_MODIFIER_LOAD_BINARY, &args![this, s]);
    e.with_stack(4, |e, argument_slot| {
        e.mem.set_u32(argument_slot.addr(), s);
        let radial = this.addr().wrapping_add(RADIAL_TYPE);
        stream_read(e, s, radial, 4, 4, argument_slot.addr());
    });
}

// Typed from 00c287a0
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: Ptr<NiPSysData>) {
    let base = this.addr();
    if 0.0 == x87_m32(e.mem.u32(base.wrapping_add(MAGNITUDE))) {
        return;
    }
    if e.get(data, NiPSysData::m_usActive) == 0 {
        return;
    }
    if e.mem.u32(base.wrapping_add(FIELD_OBJECT)) == 0 {
        return;
    }
    let use_max_distance = e.mem.u8(base.wrapping_add(USE_MAX_DISTANCE)) != 0;
    if !use_max_distance
        && (0.0 == x87_m32(e.mem.u32(base.wrapping_add(ATTENUATION)))
            || 0.0 == x87_m32(e.mem.u32(base.wrapping_add(RADIAL_TYPE))))
    {
        typed_call!(
            FAMILY,
            0x00c2_8620,
            update_no_attenuation_no_dir_no_dist(e, this, time, data)
        );
        return;
    }
    e.with_stack(0x100, |e, frame| {
        let at = |x: u32| frame.addr() + x;
        field_in_system_space(e, base, at(0x98), at(0x64), at(0xcc));
        let half: f64 = e.global(HALF_DOUBLE);
        let attenuation = x87_load32(e.mem.u32(base.wrapping_add(ATTENUATION)));
        let mut i: u16 = 0;
        e.mem.set_u32(at(0x20), 0);
        e.mem
            .set_u32(at(0x48), x87_store32(x87_mul(attenuation, half)));
        if i >= e.get(data, NiPSysData::m_usActive) {
            return;
        }
        let local = |e: &Engine, x: u32| x87_load32(e.mem.u32(at(x)));
        loop {
            let k = u32::from(i);
            let info = e
                .get(data, NiPSysData::m_pkParticleInfo)
                .wrapping_add(k * INFO_SIZE);
            let now = x87_load32(time.to_bits());
            let last = e.mem.u32(info.wrapping_add(INFO_LAST_UPDATE));
            e.mem
                .set_u32(at(0x10), x87_store32(x87_sub(now, x87_m32(last))));
            let elapsed = local(e, 0x10);
            if elapsed != 0.0 {
                let position = e.get(data, NiPSysData::m_pkVertex).wrapping_add(k * 12);
                for c in 0..3u32 {
                    let word = e.mem.u32(position.wrapping_add(4 * c));
                    e.mem.set_u32(at(0x30 + 4 * c), word);
                }
                for c in 0..3u32 {
                    let offset =
                        x87_sub(local(e, 0x30 + 4 * c), x87_m32(e.mem.u32(at(0x88 + 4 * c))));
                    e.mem.set_u32(at(0x24 + 4 * c), x87_store32(offset));
                }
                let (oy, ox, oz) = (local(e, 0x28), local(e, 0x24), local(e, 0x2c));
                let xx = x87_mul(ox, ox);
                let yy = x87_mul(oy, oy);
                let sum = x87_add(yy, xx);
                let zz = x87_mul(oz, oz);
                e.mem.set_u32(at(0x10), x87_store32(x87_add(zz, sum)));
                let squared = local(e, 0x10);
                let beyond = use_max_distance
                    && !(x87_load32(e.mem.u32(base.wrapping_add(MAX_DISTANCE_SQR))) >= squared);
                if !beyond {
                    let magnitude = x87_load32(e.mem.u32(base.wrapping_add(MAGNITUDE)));
                    let attenuated =
                        0.0 != x87_m32(e.mem.u32(base.wrapping_add(ATTENUATION))) && 0.0 != squared;
                    let v = if attenuated {
                        let scaled = x87_mul(elapsed, magnitude);
                        let exponent = local(e, 0x48);
                        let power = typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_9b00,
                            crate::crt::math_a::ci_pow(e, squared, exponent)
                        );
                        e.mem.set_u32(at(0x10), x87_store32(power));
                        let radial = x87_m32(e.mem.u32(base.wrapping_add(RADIAL_TYPE)));
                        let weighted = x87_store32(x87_mul(local(e, 0x10), radial));
                        e.mem.set_u32(at(0x10), weighted);
                        let weighted = x87_store32(local(e, 0x10));
                        let one_bits = 1.0f32.to_bits();
                        let bigger = typed_call!(
                            crate::draw_f::FAMILY,
                            0x0040_4010,
                            crate::draw_f::helpers::float_max(e, 1.0f32, f32::from_bits(weighted));
                            registers one_bits, weighted
                        )
                        .f64();
                        e.mem
                            .set_u32(at(0x10), x87_store32(x87_div(scaled, bigger)));
                        let step = local(e, 0x10);
                        let vx = x87_store32(x87_mul(step, x87_m32(e.mem.u32(at(0x24)))));
                        e.mem.set_u32(at(0x4c), vx);
                        let vy = x87_store32(x87_mul(local(e, 0x28), step));
                        e.mem.set_u32(at(0x50), vy);
                        let vz = x87_store32(x87_mul(step, x87_m32(e.mem.u32(at(0x2c)))));
                        e.mem.set_u32(at(0x54), vz);
                        [vx, vy, vz]
                    } else {
                        e.mem
                            .set_u32(at(0x10), x87_store32(x87_mul(elapsed, magnitude)));
                        let step = local(e, 0x10);
                        let vx = x87_store32(x87_mul(ox, step));
                        e.mem.set_u32(at(0x3c), vx);
                        let vy = x87_store32(x87_mul(oy, step));
                        e.mem.set_u32(at(0x40), vy);
                        let vz = x87_store32(x87_mul(step, oz));
                        e.mem.set_u32(at(0x44), vz);
                        [vx, vy, vz]
                    };
                    e.mem.set_u32(at(0x14), v[0]);
                    e.mem.set_u32(at(0x18), v[1]);
                    e.mem.set_u32(at(0x1c), v[2]);
                    add_velocity(e, info, v);
                }
            }
            i = i.wrapping_add(1);
            e.mem.set_u32(at(0x20), u32::from(i));
            if i >= e.get(data, NiPSysData::m_usActive) {
                break;
            }
        }
    });
}

// Typed from 00c28a90
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(FIELD_MODIFIER_GET_VIEWER_STRINGS, &args![this, strings]);
    push_viewer_class_name(e, strings, RTTI);
    let radial = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(RADIAL_TYPE)));
    let text = viewer_f32_bits(e, LABEL_RADIAL_TYPE, radial);
    push_viewer_string(e, strings, text);
}
