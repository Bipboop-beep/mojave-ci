//! `NiPSysAirFieldModifier` lifecycle, streaming, cloning, equality, viewer strings and velocity
//! update methods (`gamebryo-042`: 16 functions).

use super::shared::{
    copy_global_point3, field_in_system_space, modifier_scalar_deleting_destructor,
    push_viewer_class_name, push_viewer_string, read_point, stream_read, stream_write, write_point,
};
use super::{age_death, bomb_modifier, field_modifier, modifier_base, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_bool_raw, viewer_f32_bits};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{typed_call, Engine};

/// `NiPSysAirFieldModifier` vtable, size, RTTI record and field offsets.
const VTABLE: u32 = 0x010c_04cc;
const OBJECT_SIZE: u32 = 0x68;
const RTTI: u32 = 0x0120_27a8;
const FIELD_OBJECT: u32 = 0x18;
const MAGNITUDE: u32 = 0x1c;
const ATTENUATION: u32 = 0x20;
const USE_MAX_DISTANCE: u32 = 0x24;
const MAX_DISTANCE: u32 = 0x28;
const MAX_DISTANCE_SQUARED: u32 = 0x2c;
const LAST_FIELD_POSITION: u32 = 0x30;
const LAST_UPDATE_TIME: u32 = 0x3c;
const DIRECTION: u32 = 0x40;
const UNIT_DIRECTION: u32 = 0x4c;
const AIR_FRICTION: u32 = 0x58;
const INHERIT_VELOCITY: u32 = 0x5c;
const INHERIT_ROTATION: u32 = 0x60;
const COMPONENT_ONLY: u32 = 0x61;
const ENABLE_SPREAD: u32 = 0x62;
const SPREAD: u32 = 0x64;

/// `NiPSysData` and `NiTransform` offsets.
const DATA_VERTICES: u32 = 0x20;
const DATA_ACTIVE: u32 = 0x50;
const DATA_INFOS: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;
const TRANSFORM_SIZE: u32 = 0x34;
const TRANSLATION: u32 = 0x24;

/// Globals and lookup tables.
const ZERO_POINT: u32 = 0x011f_426c;
const DEFAULT_AXIS: u32 = 0x011a_946c;
const NO_POSITION: u32 = 0x011a_f220;
const DEFAULT_LAST_UPDATE: u32 = 0x0101_6970;
const NO_UPDATE_TIME: u32 = 0x0102_31b0;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const SPREAD_FACTOR: u32 = 0x011a_f218;
const SPREAD_DIVISOR: u32 = 0x011a_f21c;
const TABLE_SIZE: u32 = 0x0102_8338;
const SPREAD_TABLE: u32 = 0x011f_4ae0;

/// Viewer-string labels.
const LABEL_DIRECTION: u32 = 0x0104_4b44;
const LABEL_UNIT_DIRECTION: u32 = 0x010c_05cc;
const LABEL_AIR_FRICTION: u32 = 0x010c_05c0;
const LABEL_INHERIT_VELOCITY: u32 = 0x010c_05ac;
const LABEL_INHERIT_ROTATION: u32 = 0x010c_0598;
const LABEL_COMPONENT_ONLY: u32 = 0x010c_0588;
const LABEL_ENABLE_SPREAD: u32 = 0x010c_0578;
const LABEL_SPREAD: u32 = 0x010c_0570;

fn field_direction(e: &mut Engine, base: u32, product: u32, turned: u32) -> [u32; 3] {
    let unit = base.wrapping_add(UNIT_DIRECTION);
    if e.mem.u8(base.wrapping_add(INHERIT_ROTATION)) != 0 {
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(e, Ptr::new(product), Ptr::new(turned), Ptr::new(unit))
        )
        .addr();
        read_point(e, result)
    } else {
        read_point(e, unit)
    }
}

fn scaled_direction(e: &Engine, base: u32, direction: [u32; 3]) -> [u32; 3] {
    let magnitude = x87_load32(x87_quiet_bits(e.mem.u32(base.wrapping_add(MAGNITUDE))));
    [
        x87_store32(x87_mul(x87_load32(direction[0]), magnitude)),
        x87_store32(x87_mul(x87_load32(direction[1]), magnitude)),
        x87_store32(x87_mul(magnitude, x87_m32(direction[2]))),
    ]
}

// Typed from 00c2f590
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2f4e0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c2_e520,
        bomb_modifier::link_object(e, this.cast(), stream)
    );
}

// Typed from 00c2f4f0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c2_8b60,
        age_death::register_streamables(e, this, stream)
    )
}

// Typed from 00c2c110
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_17e0,
        modifier_base::process_clone(e, this.cast(), process)
    );
    e.with_stack(4, |e, out| {
        let map = e.mem.u32(process.addr());
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(this), crate::word_as(out)));
        let clone = e.mem.u32(out.addr());
        let field = e.mem.u32(this.addr().wrapping_add(FIELD_OBJECT));
        if field == 0 {
            return;
        }
        let map = e.mem.u32(process.addr());
        if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(field), crate::word_as(out)); registers map, field, out).bool() {
            let field_clone = e.mem.u32(out.addr());
            e.mem.set_u32(clone.wrapping_add(FIELD_OBJECT), field_clone);
        } else {
            let field = e.mem.u32(this.addr().wrapping_add(FIELD_OBJECT));
            e.mem.set_u32(clone.wrapping_add(FIELD_OBJECT), field);
        }
    });
}

// Typed from 00c2f500
pub fn set_direction(e: &mut Engine, this: Ptr, direction: u32) {
    let base = this.addr();
    let words = read_point(e, direction);
    write_point(e, base.wrapping_add(DIRECTION), words);
    let unit = base.wrapping_add(UNIT_DIRECTION);
    let words = read_point(e, direction);
    write_point(e, unit, words);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, Ptr::new(unit))
    );
    for i in 0..3u32 {
        let component = x87_load32(e.mem.u32(unit.wrapping_add(4 * i)));
        let zero = x87_load32(e.global::<u32>(ZERO_POINT.wrapping_add(4 * i)));
        if zero != component {
            return;
        }
    }
    copy_global_point3(e, unit, DEFAULT_AXIS);
}

// Typed from 00c2f5a0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c2f5c0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00c3_1ff0, field_modifier::construct(e, this));
    e.mem.set_u32(base, VTABLE);
    e.with_stack(12, |e, local| {
        for i in 0..3u32 {
            let axis = x87_load32(e.global::<u32>(DEFAULT_AXIS.wrapping_add(4 * i)));
            e.mem
                .set_u32(local.addr().wrapping_add(4 * i), x87_store32(-axis));
        }
        typed_call!(FAMILY, 0x00c2_f500, set_direction(e, this, local.addr()));
    });
    copy_global_point3(e, base.wrapping_add(LAST_FIELD_POSITION), NO_POSITION);
    let last_update = x87_quiet_bits(e.global::<u32>(DEFAULT_LAST_UPDATE));
    e.mem
        .set_u32(base.wrapping_add(LAST_UPDATE_TIME), last_update);
    this
}

// Typed from 00c2f630
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c2_f5c0, construct(e, Ptr::new(block)))
}

// Typed from 00c2f650
pub fn update_limited(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    air_update_without_attenuation(e, this.addr(), time, data.addr(), true);
}

// Typed from 00c2f8d0
pub fn update_unbounded(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    air_update_without_attenuation(e, this.addr(), time, data.addr(), false);
}

fn air_update_without_attenuation(e: &mut Engine, base: u32, time: f32, data: u32, limited: bool) {
    if 0.0 == x87_m32(e.mem.u32(base.wrapping_add(MAGNITUDE))) {
        return;
    }
    e.with_stack(0xc0, |e, frame| {
        let field_world = frame.addr();
        let inverse = field_world.wrapping_add(TRANSFORM_SIZE);
        let product = field_world.wrapping_add(0x68);
        let turned = field_world.wrapping_add(0xa0);
        field_in_system_space(e, base, field_world, product, inverse);
        e.mem.set_u32(
            base.wrapping_add(LAST_UPDATE_TIME),
            x87_quiet_bits(time.to_bits()),
        );
        let origin = read_point(e, product.wrapping_add(TRANSLATION));
        write_point(e, base.wrapping_add(LAST_FIELD_POSITION), origin);
        let direction = field_direction(e, base, product, turned);
        let wind = scaled_direction(e, base, direction).map(x87_load32);
        let mut index: u16 = 0;
        while index < e.mem.u16(data.wrapping_add(DATA_ACTIVE)) {
            let info = e
                .mem
                .u32(data.wrapping_add(DATA_INFOS))
                .wrapping_add(u32::from(index) * INFO_SIZE);
            let current = index;
            index = index.wrapping_add(1);
            let elapsed = x87_sub(
                x87_load32(time.to_bits()),
                x87_m32(e.mem.u32(info.wrapping_add(INFO_LAST_UPDATE))),
            );
            let elapsed = x87_load32(x87_store32(elapsed));
            if elapsed == 0.0 {
                continue;
            }
            if limited {
                let vertex = e
                    .mem
                    .u32(data.wrapping_add(DATA_VERTICES))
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
                let limit = x87_load32(e.mem.u32(base.wrapping_add(MAX_DISTANCE_SQUARED)));
                if !PartialOrd::ge(&limit, &x87_load32(squared)) {
                    continue;
                }
            }
            let velocity = read_point(e, info);
            let relative: [f64; 3] = std::array::from_fn(|i| {
                x87_load32(x87_store32(x87_sub(x87_load32(velocity[i]), wind[i])))
            });
            let along = x87_add(x87_mul(relative[1], wind[1]), x87_mul(relative[0], wind[0]));
            let dot = x87_store32(x87_add(along, x87_mul(relative[2], wind[2])));
            let zero = if limited {
                x87_m32(e.global::<u32>(FLOAT_ZERO))
            } else {
                0.0
            };
            if !PartialOrd::lt(&x87_load32(dot), &zero) {
                continue;
            }
            let friction = x87_load32(x87_quiet_bits(e.mem.u32(base.wrapping_add(AIR_FRICTION))));
            let push = [
                x87_store32(x87_mul(friction, wind[0])),
                x87_store32(x87_mul(friction, wind[1])),
                x87_store32(x87_mul(friction, wind[2])),
            ];
            let change = [
                x87_store32(x87_mul(x87_load32(push[0]), elapsed)),
                x87_store32(x87_mul(x87_load32(push[1]), elapsed)),
                x87_store32(x87_mul(elapsed, x87_m32(push[2]))),
            ];
            let x = x87_add(x87_load32(e.mem.u32(info)), x87_m32(change[0]));
            e.mem.set_u32(info, x87_store32(x));
            if limited {
                let y = x87_add(x87_load32(e.mem.u32(info + 4)), x87_m32(change[1]));
                e.mem.set_u32(info + 4, x87_store32(y));
                let z = x87_add(x87_load32(change[2]), x87_m32(e.mem.u32(info + 8)));
                e.mem.set_u32(info + 8, x87_store32(z));
            } else {
                let y = x87_add(x87_load32(change[1]), x87_m32(e.mem.u32(info + 4)));
                e.mem.set_u32(info + 4, x87_store32(y));
                let z = x87_add(x87_load32(e.mem.u32(info + 8)), x87_m32(change[2]));
                e.mem.set_u32(info + 8, x87_store32(z));
            }
        }
    });
}

// Typed from 00c2fad0
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c2_f5c0, construct(e, Ptr::new(block)))
    };
    typed_call!(
        FAMILY,
        0x00c3_2020,
        field_modifier::copy_members(e, this, clone, process)
    );
    let direction = this.addr().wrapping_add(DIRECTION);
    typed_call!(FAMILY, 0x00c2_f500, set_direction(e, clone, direction));
    clone
}

// Typed from 00c2fb10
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

// Typed from 00c2fb40
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: Ptr) {
    let base = this.addr();
    let data_addr = data.addr();
    if e.mem.u16(data_addr.wrapping_add(DATA_ACTIVE)) == 0 {
        return;
    }
    if e.mem.u32(base.wrapping_add(FIELD_OBJECT)) == 0 {
        return;
    }
    if 0.0 == x87_m32(e.mem.u32(base.wrapping_add(ATTENUATION)))
        && 0.0 == x87_m32(e.mem.u32(base.wrapping_add(INHERIT_VELOCITY)))
        && e.mem.u8(base.wrapping_add(ENABLE_SPREAD)) == 0
    {
        let quiet_time = f32::from_bits(x87_quiet_bits(time.to_bits()));
        if e.mem.u8(base.wrapping_add(USE_MAX_DISTANCE)) != 0 {
            typed_call!(
                FAMILY,
                0x00c2_f650,
                update_limited(e, this, quiet_time, data)
            );
        } else {
            typed_call!(
                FAMILY,
                0x00c2_f8d0,
                update_unbounded(e, this, quiet_time, data)
            );
        }
        return;
    }
    e.with_stack(0x100, |e, frame| {
        let field_world = frame.addr();
        let inverse = field_world.wrapping_add(TRANSFORM_SIZE);
        let product = field_world.wrapping_add(0x68);
        let turned = field_world.wrapping_add(0xa0);
        let motion = field_world.wrapping_add(0xb0);
        let divided = field_world.wrapping_add(0xc0);
        let unit = field_world.wrapping_add(0xd0);
        let toward = field_world.wrapping_add(0xe0);
        field_in_system_space(e, base, field_world, product, inverse);
        let direction = field_direction(e, base, product, turned);
        let mut wind = [
            e.global::<u32>(ZERO_POINT),
            e.global::<u32>(ZERO_POINT + 4),
            e.global::<u32>(ZERO_POINT + 8),
        ];
        let last_position = base.wrapping_add(LAST_FIELD_POSITION);
        let origin = read_point(e, product.wrapping_add(TRANSLATION));
        let t = x87_load32(time.to_bits());
        let moved = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                Ptr::new(last_position),
                Ptr::new(NO_POSITION)
            )
        );
        if moved {
            let last = x87_load32(e.mem.u32(base.wrapping_add(LAST_UPDATE_TIME)));
            if !(last == e.global::<f64>(NO_UPDATE_TIME)) && !(t == last) {
                let delta: [u32; 3] = [0u32, 1, 2].map(|i| {
                    let previous = x87_m32(e.mem.u32(last_position.wrapping_add(4 * i)));
                    x87_store32(x87_sub(x87_load32(origin[i as usize]), previous))
                });
                let inherit = x87_load32(x87_quiet_bits(
                    e.mem.u32(base.wrapping_add(INHERIT_VELOCITY)),
                ));
                let scaled = [
                    x87_store32(x87_mul(x87_load32(delta[0]), inherit)),
                    x87_store32(x87_mul(x87_load32(delta[1]), inherit)),
                    x87_store32(x87_mul(inherit, x87_m32(delta[2]))),
                ];
                write_point(e, motion, scaled);
                let elapsed = x87_store32(x87_sub(
                    t,
                    x87_m32(e.mem.u32(base.wrapping_add(LAST_UPDATE_TIME))),
                ));
                let result = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0053_d280,
                    crate::dispatch::math::divided(
                        e,
                        Ptr::new(motion),
                        Ptr::new(divided),
                        f32::from_bits(x87_quiet_bits(elapsed))
                    )
                )
                .addr();
                wind = read_point(e, result);
            }
        }
        e.mem
            .set_u32(base.wrapping_add(LAST_UPDATE_TIME), x87_store32(t));
        write_point(e, last_position, origin);
        let push = scaled_direction(e, base, direction);
        wind = [
            x87_store32(x87_add(x87_load32(push[0]), x87_m32(wind[0]))),
            x87_store32(x87_add(x87_load32(wind[1]), x87_m32(push[1]))),
            x87_store32(x87_add(x87_load32(wind[2]), x87_m32(push[2]))),
        ];
        let w = wind.map(x87_load32);
        let xx = x87_mul(w[0], w[0]);
        let yy = x87_mul(w[1], w[1]);
        let zz = x87_mul(w[2], w[2]);
        let squared = x87_store32(x87_add(zz, x87_add(xx, yy)));
        if x87_load32(squared) == x87_m32(e.global::<u32>(FLOAT_ZERO)) {
            return;
        }
        write_point(e, unit, wind);
        let length = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, Ptr::new(unit))
        )
        .to_bits();
        let mut cos_spread = 0.0f32.to_bits();
        if e.mem.u8(base.wrapping_add(ENABLE_SPREAD)) != 0 {
            let spread = x87_mul(
                x87_load32(e.mem.u32(base.wrapping_add(SPREAD))),
                x87_m32(e.global::<u32>(SPREAD_FACTOR)),
            );
            let spread = x87_load32(x87_store32(spread));
            let step = x87_div(
                e.global::<f64>(TABLE_SIZE),
                x87_load32(e.global::<u32>(SPREAD_DIVISOR)),
            );
            let angle = x87_mul(spread, step);
            let raw = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, angle)
            );
            let table_idx = u32::try_from(raw & 0x1ff).unwrap_or(0);
            cos_spread = x87_quiet_bits(e.global::<u32>(SPREAD_TABLE.wrapping_add(table_idx * 4)));
        }
        let mut index: u16 = 0;
        while index < e.mem.u16(data_addr.wrapping_add(DATA_ACTIVE)) {
            let current = index;
            index = index.wrapping_add(1);
            let info = e
                .mem
                .u32(data_addr.wrapping_add(DATA_INFOS))
                .wrapping_add(u32::from(current) * INFO_SIZE);
            let elapsed = x87_store32(x87_sub(
                x87_load32(time.to_bits()),
                x87_m32(e.mem.u32(info.wrapping_add(INFO_LAST_UPDATE))),
            ));
            if 0.0 == x87_m32(elapsed) {
                continue;
            }
            let vertex = e
                .mem
                .u32(data_addr.wrapping_add(DATA_VERTICES))
                .wrapping_add(u32::from(current) * 12);
            let position = read_point(e, vertex);
            let offset: [u32; 3] = std::array::from_fn(|i| {
                x87_store32(x87_sub(x87_load32(position[i]), x87_m32(origin[i])))
            });
            let o = offset.map(x87_load32);
            let xx = x87_mul(o[0], o[0]);
            let yy = x87_mul(o[1], o[1]);
            let zz = x87_mul(o[2], o[2]);
            let distance_squared = x87_store32(x87_add(x87_add(yy, xx), zz));
            let limited = e.mem.u8(base.wrapping_add(USE_MAX_DISTANCE));
            if limited != 0 {
                let limit = x87_load32(e.mem.u32(base.wrapping_add(MAX_DISTANCE_SQUARED)));
                if !PartialOrd::ge(&limit, &x87_load32(distance_squared)) {
                    continue;
                }
            }
            let mut flow = wind;
            if e.mem.u8(base.wrapping_add(ENABLE_SPREAD)) != 0 {
                write_point(e, toward, offset);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, Ptr::new(toward))
                );
                let q = read_point(e, toward);
                let u = read_point(e, unit);
                let yy = x87_mul(x87_load32(u[1]), x87_load32(q[1]));
                let xx = x87_mul(x87_load32(q[0]), x87_m32(u[0]));
                let sum = x87_add(yy, xx);
                let zz = x87_mul(x87_load32(u[2]), x87_load32(q[2]));
                let cosine = x87_store32(x87_add(zz, sum));
                if x87_load32(cos_spread) > x87_load32(cosine) {
                    continue;
                }
                let scale = x87_load32(length);
                flow = [
                    x87_store32(x87_mul(x87_load32(q[0]), scale)),
                    x87_store32(x87_mul(x87_load32(q[1]), scale)),
                    x87_store32(x87_mul(x87_load32(q[2]), scale)),
                ];
            }
            let velocity = read_point(e, info);
            let f = flow.map(x87_load32);
            let relative: [u32; 3] =
                std::array::from_fn(|i| x87_store32(x87_sub(x87_load32(velocity[i]), f[i])));
            let along = x87_add(
                x87_mul(x87_load32(relative[1]), f[1]),
                x87_mul(x87_load32(relative[0]), f[0]),
            );
            let dot = x87_store32(x87_add(along, x87_mul(x87_load32(relative[2]), f[2])));
            if !PartialOrd::gt(&0.0, &x87_load32(dot)) {
                continue;
            }
            let mut factor = x87_quiet_bits(elapsed);
            if limited != 0 && !(0.0 == x87_m32(e.mem.u32(base.wrapping_add(ATTENUATION)))) {
                let root = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6040,
                    crate::crt::math::ci_sqrt(e, x87_load32(distance_squared))
                );
                let ratio = x87_div(
                    x87_load32(x87_store32(root)),
                    x87_m32(e.mem.u32(base.wrapping_add(MAX_DISTANCE))),
                );
                let base_val = x87_load32(x87_store32(x87_sub(1.0, ratio)));
                let exponent = x87_load32(e.mem.u32(base.wrapping_add(ATTENUATION)));
                let power = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_9b00,
                    crate::crt::math_a::ci_pow(e, base_val, exponent)
                );
                let power = x87_load32(x87_store32(power));
                factor = x87_store32(x87_mul(power, x87_m32(elapsed)));
            }
            let friction = x87_load32(x87_quiet_bits(e.mem.u32(base.wrapping_add(AIR_FRICTION))));
            let gust = [
                x87_store32(x87_mul(f[0], friction)),
                x87_store32(x87_mul(f[1], friction)),
                x87_store32(x87_mul(friction, f[2])),
            ];
            let factor = x87_load32(factor);
            let change = [
                x87_store32(x87_mul(x87_load32(gust[0]), factor)),
                x87_store32(x87_mul(x87_load32(gust[1]), factor)),
                x87_store32(x87_mul(factor, x87_m32(gust[2]))),
            ];
            for i in 0..3u32 {
                let slot = info.wrapping_add(4 * i);
                let idx = i as usize;
                let value = x87_add(x87_load32(change[idx]), x87_m32(velocity[idx]));
                e.mem.set_u32(slot, x87_store32(value));
            }
        }
    });
}

// Typed from 00c30170
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    typed_call!(
        FAMILY,
        0x00c3_2120,
        field_modifier::load_binary(e, this, stream)
    );
    let direction = base.wrapping_add(DIRECTION);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, Ptr::new(direction), stream)
    );
    typed_call!(FAMILY, 0x00c2_f500, set_direction(e, this, direction));
    e.with_stack(8, |e, locals| {
        let (byte, slot) = (locals.addr(), locals.addr() + 4);
        for off in [AIR_FRICTION, INHERIT_VELOCITY] {
            stream_read(e, stream_addr, base.wrapping_add(off), 4, 4, slot);
        }
        for off in [INHERIT_ROTATION, COMPONENT_ONLY, ENABLE_SPREAD] {
            stream_read(e, stream_addr, byte, 1, 1, slot);
            let flag = u8::from(e.mem.u8(byte) != 0);
            e.mem.set_u8(base.wrapping_add(off), flag);
        }
        stream_read(e, stream_addr, base.wrapping_add(SPREAD), 4, 4, slot);
    });
}

// Typed from 00c302a0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    typed_call!(
        FAMILY,
        0x00c3_21f0,
        field_modifier::save_binary(e, this, stream)
    );
    let direction = base.wrapping_add(DIRECTION);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(direction), stream)
    );
    e.with_stack(8, |e, locals| {
        let (byte, slot) = (locals.addr(), locals.addr() + 4);
        for off in [AIR_FRICTION, INHERIT_VELOCITY] {
            stream_write(e, stream_addr, base.wrapping_add(off), 4, slot);
        }
        for off in [INHERIT_ROTATION, COMPONENT_ONLY, ENABLE_SPREAD] {
            e.mem.set_u8(byte, e.mem.u8(base.wrapping_add(off)));
            stream_write(e, stream_addr, byte, 1, slot);
        }
        stream_write(e, stream_addr, base.wrapping_add(SPREAD), 4, slot);
    });
}

// Typed from 00c303c0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00c3_22b0,
        field_modifier::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    for (label, off) in [
        (LABEL_DIRECTION, DIRECTION),
        (LABEL_UNIT_DIRECTION, UNIT_DIRECTION),
    ] {
        let point = base.wrapping_add(off);
        let text = typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9af0,
            crate::nimain::point3::get_viewer_string(e, Ptr::new(point), Ptr::new(label))
        )
        .addr();
        push_viewer_string(e, strings, text);
    }
    for (label, off) in [
        (LABEL_AIR_FRICTION, AIR_FRICTION),
        (LABEL_INHERIT_VELOCITY, INHERIT_VELOCITY),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(base.wrapping_add(off)));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
    for (label, off) in [
        (LABEL_INHERIT_ROTATION, INHERIT_ROTATION),
        (LABEL_COMPONENT_ONLY, COMPONENT_ONLY),
        (LABEL_ENABLE_SPREAD, ENABLE_SPREAD),
    ] {
        let flag = e.mem.u8(base.wrapping_add(off));
        let text = viewer_bool_raw(e, label, flag);
        push_viewer_string(e, strings, text);
    }
    let spread = x87_quiet_bits(e.mem.u32(base.wrapping_add(SPREAD)));
    let text = viewer_f32_bits(e, LABEL_SPREAD, spread);
    push_viewer_string(e, strings, text);
}
