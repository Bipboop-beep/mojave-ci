//! `NiPSysGravityFieldModifier` lifecycle, streaming, viewer strings and velocity updates
//! (`gamebryo-045`: 11 functions).

use super::shared::{
    field_in_system_space, modifier_scalar_deleting_destructor, push_viewer_class_name,
    push_viewer_string, read_point, write_point,
};
use super::{field_modifier, NiPSysData, FAMILY};
use crate::nimain::helpers::ni_new;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{typed_call, Engine};

/// `NiPSysGravityFieldModifier` vtable, RTTI, object size and field offsets.
const VTABLE: u32 = 0x010b_f2ac;
const RTTI: u32 = 0x0120_2708;
const OBJECT_SIZE: u32 = 0x48;
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE_SQR: u32 = 0x2c;
const DIRECTION: u32 = 0x30;
const UNIT_DIRECTION: u32 = 0x3c;

/// Default axis global `(0, 1, 0)` (negated on construction), `"Direction"`, and `0.5` double.
const UNIT_Y: u32 = 0x011a_9478;
const LABEL_DIRECTION: u32 = 0x0104_4b44;
const HALF_DOUBLE: u32 = 0x0101_1588;

/// `NiParticleInfo` stride (`0x1c`) and `m_fLastUpdate` offset (`+0x14`).
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;

// Typed from 00c2a9b0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2a9c0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c267f0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_21f0,
        field_modifier::save_binary(e, this, stream)
    );
    let direction = this.addr().wrapping_add(DIRECTION);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(direction), stream)
    );
}

// Typed from 00c26db0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_2060,
        field_modifier::is_equal(e, this, other)
    ) {
        return false;
    }
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(other.addr().wrapping_add(DIRECTION)),
            Ptr::new(this.addr().wrapping_add(DIRECTION))
        )
    )
}

// Typed from 00c2a9e0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00c3_1ff0, field_modifier::construct(e, this));
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let direction = base.wrapping_add(DIRECTION);
    let unit = base.wrapping_add(UNIT_DIRECTION);
    for i in 0..3u32 {
        let negated = x87_quiet_bits(e.global::<u32>(UNIT_Y.wrapping_add(4 * i))) ^ 0x8000_0000;
        e.mem.set_u32(direction.wrapping_add(4 * i), negated);
        e.mem.set_u32(unit.wrapping_add(4 * i), negated);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, Ptr::new(unit))
    );
    this
}

// Typed from 00c2aa50
pub fn factory(e: &mut Engine) -> u32 {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00c2_a9e0, construct(e, Ptr::new(block))).addr()
}

// Typed from 00c2aa70
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_2120,
        field_modifier::load_binary(e, this, stream)
    );
    let direction = this.addr().wrapping_add(DIRECTION);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, Ptr::new(direction), stream)
    );
    let words = read_point(e, direction);
    write_point(e, direction, words);
    let unit = this.addr().wrapping_add(UNIT_DIRECTION);
    write_point(e, unit, read_point(e, direction));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, Ptr::new(unit))
    );
}

// Typed from 00c2aac0
pub fn update_no_attenuation_no_dist(e: &mut Engine, this: Ptr, time: f32, data: Ptr<NiPSysData>) {
    let base = this.addr();
    e.with_stack(0xc0, |e, frame| {
        let at = |x: u32| frame.addr().wrapping_add(x);
        field_in_system_space(e, base, at(0x50), at(0x1c), at(0x84));
        let m = |e: &Engine, i: u32| x87_m32(e.mem.u32(at(0x1c + 4 * i)));
        let dir = base.wrapping_add(DIRECTION);
        let d = |e: &Engine, i: u32| x87_load32(e.mem.u32(dir.wrapping_add(4 * i)));
        let r0 = x87_add(
            x87_add(x87_mul(d(e, 1), m(e, 1)), x87_mul(d(e, 0), m(e, 0))),
            x87_mul(d(e, 2), m(e, 2)),
        );
        e.mem.set_u32(at(0xc), x87_store32(r0));
        let r1 = x87_add(
            x87_add(x87_mul(d(e, 0), m(e, 3)), x87_mul(d(e, 1), m(e, 4))),
            x87_mul(d(e, 2), m(e, 5)),
        );
        e.mem.set_u32(at(0x10), x87_store32(r1));
        let r2 = x87_add(
            x87_add(x87_mul(d(e, 0), m(e, 6)), x87_mul(d(e, 1), m(e, 7))),
            x87_mul(d(e, 2), m(e, 8)),
        );
        e.mem.set_u32(at(0x14), x87_store32(r2));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(at(0xc)))
        );
        let magnitude = x87_quiet_bits(e.mem.u32(base.wrapping_add(MAGNITUDE)));
        e.mem.set_u32(at(0x18), magnitude);
        let local = |e: &Engine, x: u32| x87_load32(e.mem.u32(at(x)));
        let mag = local(e, 0x18);
        e.mem
            .set_u32(at(0xc), x87_store32(x87_mul(local(e, 0xc), mag)));
        e.mem
            .set_u32(at(0x10), x87_store32(x87_mul(local(e, 0x10), mag)));
        e.mem.set_u32(
            at(0x14),
            x87_store32(x87_mul(mag, x87_m32(e.mem.u32(at(0x14))))),
        );
        let mut i: u16 = 0;
        if i >= e.get(data, NiPSysData::m_usActive) {
            return;
        }
        let now = x87_load32(time.to_bits());
        let (g2, g1, g0) = (local(e, 0x14), local(e, 0x10), local(e, 0xc));
        loop {
            let info = e
                .get(data, NiPSysData::m_pkParticleInfo)
                .wrapping_add(u32::from(i) * INFO_SIZE);
            let last = e.mem.u32(info.wrapping_add(INFO_LAST_UPDATE));
            e.mem
                .set_u32(at(0x18), x87_store32(x87_sub(now, x87_m32(last))));
            let elapsed = local(e, 0x18);
            if elapsed != 0.0 {
                e.mem.set_u32(at(0xc), x87_store32(x87_mul(g0, elapsed)));
                e.mem.set_u32(at(0x10), x87_store32(x87_mul(g1, elapsed)));
                e.mem.set_u32(at(0x14), x87_store32(x87_mul(elapsed, g2)));
                for k in 0..3u32 {
                    let velocity = info.wrapping_add(4 * k);
                    let sum = x87_add(
                        x87_load32(e.mem.u32(velocity)),
                        x87_m32(e.mem.u32(at(0xc + 4 * k))),
                    );
                    e.mem.set_u32(velocity, x87_store32(sum));
                }
            }
            i = i.wrapping_add(1);
            if i >= e.get(data, NiPSysData::m_usActive) {
                break;
            }
        }
    });
}

// Typed from 00c2ac50
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c2_a9e0, construct(e, Ptr::new(block)))
    };
    typed_call!(
        FAMILY,
        0x00c3_2020,
        field_modifier::copy_members(e, this, clone, process)
    );
    let dir = read_point(e, this.addr().wrapping_add(DIRECTION));
    write_point(e, clone.addr().wrapping_add(DIRECTION), dir);
    let unit = clone.addr().wrapping_add(UNIT_DIRECTION);
    write_point(e, unit, read_point(e, this.addr().wrapping_add(DIRECTION)));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, Ptr::new(unit))
    );
    clone
}

// Typed from 00c2acb0
#[allow(clippy::neg_cmp_op_on_partial_ord)]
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
    if !use_max_distance && 0.0 == x87_m32(e.mem.u32(base.wrapping_add(ATTENUATION))) {
        typed_call!(
            FAMILY,
            0x00c2_aac0,
            update_no_attenuation_no_dist(e, this, time, data)
        );
        return;
    }
    e.with_stack(0x108, |e, frame| {
        let at = |x: u32| frame.addr().wrapping_add(x);
        field_in_system_space(e, base, at(0xa0), at(0x6c), at(0xd4));
        let half: f64 = e.global(HALF_DOUBLE);
        let attenuation = x87_load32(e.mem.u32(base.wrapping_add(ATTENUATION)));
        e.mem
            .set_u32(at(0x50), x87_store32(x87_mul(attenuation, half)));
        let unit = base.wrapping_add(UNIT_DIRECTION);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                Ptr::new(at(0x6c)),
                Ptr::new(at(0x20)),
                Ptr::new(unit)
            )
        );
        let mut i: u16 = 0;
        e.mem.set_u32(at(0x1c), 0);
        if i >= e.get(data, NiPSysData::m_usActive) {
            return;
        }
        let local = |e: &Engine, x: u32| x87_load32(e.mem.u32(at(x)));
        let (dz, dy, dx) = (local(e, 0x28), local(e, 0x24), local(e, 0x20));
        loop {
            let k = u32::from(i);
            let info = e
                .get(data, NiPSysData::m_pkParticleInfo)
                .wrapping_add(k * INFO_SIZE);
            let now = x87_load32(time.to_bits());
            let last = e.mem.u32(info.wrapping_add(INFO_LAST_UPDATE));
            e.mem
                .set_u32(at(0xc), x87_store32(x87_sub(now, x87_m32(last))));
            let elapsed = local(e, 0xc);
            if elapsed != 0.0 {
                let position = e.get(data, NiPSysData::m_pkVertex).wrapping_add(k * 12);
                write_point(e, at(0x2c), read_point(e, position));
                for c in 0..3u32 {
                    let offset =
                        x87_sub(local(e, 0x2c + 4 * c), x87_m32(e.mem.u32(at(0x90 + 4 * c))));
                    e.mem.set_u32(at(0x54 + 4 * c), x87_store32(offset));
                }
                let (oy, ox, oz) = (local(e, 0x58), local(e, 0x54), local(e, 0x5c));
                let xx = x87_mul(ox, ox);
                let yy = x87_mul(oy, oy);
                let sum = x87_add(yy, xx);
                let zz = x87_mul(oz, oz);
                e.mem.set_u32(at(0xc), x87_store32(x87_add(sum, zz)));
                let squared = local(e, 0xc);
                let beyond = use_max_distance
                    && !(x87_load32(e.mem.u32(base.wrapping_add(MAX_DISTANCE_SQR))) >= squared);
                if !beyond {
                    let magnitude = x87_m32(e.mem.u32(base.wrapping_add(MAGNITUDE)));
                    let attenuated =
                        0.0 != x87_m32(e.mem.u32(base.wrapping_add(ATTENUATION))) && 0.0 != squared;
                    let (vx, vy, vz) = if attenuated {
                        let scaled = x87_mul(elapsed, magnitude);
                        let exponent = local(e, 0x50);
                        let power = typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_9b00,
                            crate::crt::math_a::ci_pow(e, squared, exponent)
                        );
                        e.mem.set_u32(at(0xc), x87_store32(power));
                        let power = local(e, 0xc);
                        let bigger = typed_call!(
                            crate::draw_f::FAMILY,
                            0x0040_4010,
                            crate::draw_f::helpers::float_max(
                                e,
                                1.0f32,
                                f32::from_bits(x87_store32(power))
                            )
                        );
                        e.mem.set_u32(
                            at(0xc),
                            x87_store32(x87_div(scaled, x87_load32(bigger.to_bits()))),
                        );
                        let step = local(e, 0xc);
                        let vx = x87_store32(x87_mul(step, local(e, 0x20)));
                        e.mem.set_u32(at(0x38), vx);
                        let vy = x87_store32(x87_mul(local(e, 0x24), step));
                        e.mem.set_u32(at(0x3c), vy);
                        let vz = x87_store32(x87_mul(step, local(e, 0x28)));
                        e.mem.set_u32(at(0x40), vz);
                        (vx, vy, vz)
                    } else {
                        e.mem
                            .set_u32(at(0xc), x87_store32(x87_mul(elapsed, magnitude)));
                        let step = local(e, 0xc);
                        let vx = x87_store32(x87_mul(dx, step));
                        e.mem.set_u32(at(0x44), vx);
                        let vy = x87_store32(x87_mul(dy, step));
                        e.mem.set_u32(at(0x48), vy);
                        let vz = x87_store32(x87_mul(step, dz));
                        e.mem.set_u32(at(0x4c), vz);
                        (vx, vy, vz)
                    };
                    write_point(e, at(0x10), [vx, vy, vz]);
                    let x = x87_add(x87_load32(e.mem.u32(info)), x87_m32(vx));
                    e.mem.set_u32(info, x87_store32(x));
                    let y = x87_add(x87_load32(e.mem.u32(info.wrapping_add(4))), x87_m32(vy));
                    e.mem.set_u32(info.wrapping_add(4), x87_store32(y));
                    let z = x87_add(x87_load32(vz), x87_m32(e.mem.u32(info.wrapping_add(8))));
                    e.mem.set_u32(info.wrapping_add(8), x87_store32(z));
                }
            }
            i = i.wrapping_add(1);
            e.mem.set_u32(at(0x1c), u32::from(i));
            if i >= e.get(data, NiPSysData::m_usActive) {
                break;
            }
        }
    });
}

// Typed from 00c2af80
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_22b0,
        field_modifier::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let direction = this.addr().wrapping_add(DIRECTION);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9af0,
        crate::nimain::point3::get_viewer_string(e, Ptr::new(direction), Ptr::new(LABEL_DIRECTION))
    )
    .addr();
    push_viewer_string(e, strings, text);
}
