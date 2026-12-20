//! `NiPSysGravityModifier` lifecycle, streaming, viewer strings and planar/spherical gravity
//! updates (`gamebryo-045`: 9 functions).

use super::shared::{
    copy_global_point3, field_in_system_space, push_viewer_class_name, push_viewer_string,
    read_point, same_optional_object, stream_read, stream_write, write_point,
};
use super::{modifier_base, NiPSysData, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_bool_raw, viewer_f32_bits, viewer_str};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiPSysGravityModifier` vtable, RTTI, object size and field offsets.
const VTABLE: u32 = 0x010b_dff4;
const RTTI: u32 = 0x0120_2548;
const OBJECT_SIZE: u32 = 0x40;
const GRAVITY_OBJECT: u32 = 0x18;
const GRAVITY_AXIS: u32 = 0x1c;
const DECAY: u32 = 0x28;
const STRENGTH: u32 = 0x2c;
const FORCE_TYPE: u32 = 0x30;
const TURBULENCE: u32 = 0x34;
const SCALE: u32 = 0x38;
const WORLD_ALIGNED: u32 = 0x3c;

/// Default axis global, `NiAVObject` local rotation (+0x34), name (+8) and `NiParticleInfo` size.
const DEFAULT_AXIS: u32 = 0x011a_946c;
const OBJECT_MATRIX: u32 = 0x34;
const OBJECT_NAME: u32 = 0x08;
const INFO_SIZE: u32 = 0x1c;
const INFO_LAST_UPDATE: u32 = 0x14;

/// `double` constants `1.6` and `500.0`.
const STRENGTH_SCALE: u32 = 0x0106_efa0;
const TURBULENCE_SCALE: u32 = 0x0103_01a8;

/// `NiStream` version offsets, thresholds, link reader and `SaveLinkID` slot.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_TURBULENCE: u32 = 0x0a00_010e;
const STREAM_BS_VERSION: u32 = 0x04;
const BS_VERSION_WORLD_ALIGNED: u32 = 0x14;
const SLOT_SAVE_LINK_ID: u32 = 0x30;

/// Viewer string labels and text constants.
const LABEL_GRAVITY_OBJECT: u32 = 0x010b_e108;
const LABEL_GRAVITY_AXIS: u32 = 0x010b_e0f8;
const LABEL_DECAY: u32 = 0x010b_e0f0;
const LABEL_STRENGTH: u32 = 0x0106_78ac;
const LABEL_TURBULENCE: u32 = 0x010b_e0e4;
const LABEL_TURBULENCE_SCALE: u32 = 0x010b_e0d4;
const LABEL_FORCE_TYPE: u32 = 0x010b_e0a8;
const LABEL_WORLD_ALIGNED: u32 = 0x010b_e098;
const TEXT_FORCE_PLANAR: u32 = 0x010b_e0c4;
const TEXT_FORCE_SPHERICAL: u32 = 0x010b_e0b4;
const TEXT_UNKNOWN: u32 = 0x0106_f148;
const TEXT_NONE: u32 = 0x0102_909c;

type Vec3 = [u32; 3];

fn scale3(v: Vec3, s: u32) -> Vec3 {
    [
        x87_store32(x87_mul(x87_load32(v[0]), x87_load32(s))),
        x87_store32(x87_mul(x87_load32(v[1]), x87_load32(s))),
        x87_store32(x87_mul(x87_load32(s), x87_m32(v[2]))),
    ]
}

fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [
        x87_store32(x87_add(x87_load32(a[0]), x87_m32(b[0]))),
        x87_store32(x87_add(x87_load32(a[1]), x87_m32(b[1]))),
        x87_store32(x87_add(x87_load32(a[2]), x87_m32(b[2]))),
    ]
}

fn add_to_velocity(e: &mut Engine, velocity: u32, g: Vec3, order: [bool; 3]) {
    for (i, &vel_first) in order.iter().enumerate() {
        let slot = velocity.wrapping_add(4 * u32::try_from(i).unwrap_or(0));
        let current = e.mem.u32(slot);
        let sum = if vel_first {
            x87_add(x87_load32(current), x87_m32(g[i]))
        } else {
            x87_add(x87_load32(g[i]), x87_m32(current))
        };
        e.mem.set_u32(slot, x87_store32(sum));
    }
}

fn to_object(object: Vec3, position: Vec3) -> Vec3 {
    [
        x87_store32(x87_sub(x87_load32(object[0]), x87_m32(position[0]))),
        x87_store32(x87_sub(x87_load32(object[1]), x87_m32(position[1]))),
        x87_store32(x87_sub(x87_load32(object[2]), x87_m32(position[2]))),
    ]
}

fn turbulence(e: &mut Engine, tf: u32) -> Vec3 {
    let mut t = [0u32; 3];
    for slot in &mut t {
        let r = typed_call!(
            crate::sky::FAMILY,
            0x0063_97c0,
            crate::sky::precipitation::random_scaled(e)
        );
        *slot = x87_store32(x87_mul(x87_load32(r.to_bits()), x87_m32(tf)));
    }
    t
}

fn exp_float(e: &mut Engine, x: u32) -> u32 {
    let result = typed_call!(
        crate::crt::FAMILY,
        0x00ec_ae6c,
        crate::crt::math_a::ci_exp(e, x87_load32(x))
    );
    x87_quiet_bits(x87_store32(result))
}

fn is_zero(bits: u32) -> bool {
    x87_m32(bits) == 0.0
}

struct Gravity {
    base: u32,
    frame: u32,
    time: u32,
    strength: u32,
    infos: u32,
    positions: u32,
    count: u16,
}

impl Gravity {
    fn decay(&self, e: &Engine) -> u32 {
        e.mem.u32(self.base.wrapping_add(DECAY))
    }

    fn turbulence_factor(&self, e: &Engine) -> u32 {
        let factor: f64 = e.global(TURBULENCE_SCALE);
        x87_store32(x87_mul(
            x87_mul(
                x87_load32(e.mem.u32(self.base.wrapping_add(SCALE))),
                x87_m32(e.mem.u32(self.base.wrapping_add(TURBULENCE))),
            ),
            factor,
        ))
    }

    fn object_position(&self, e: &Engine) -> Vec3 {
        read_point(e, self.frame.wrapping_add(0x94))
    }

    fn axis(&self, e: &Engine) -> Vec3 {
        read_point(e, self.frame.wrapping_add(0x18))
    }

    fn elapsed(&self, e: &Engine, i: u32) -> u32 {
        x87_store32(self.elapsed_unrounded(e, i))
    }

    fn elapsed_unrounded(&self, e: &Engine, i: u32) -> f64 {
        let last = e.mem.u32(
            self.infos
                .wrapping_add(INFO_SIZE * i)
                .wrapping_add(INFO_LAST_UPDATE),
        );
        x87_sub(x87_load32(self.time), x87_m32(last))
    }

    fn velocity(&self, i: u32) -> u32 {
        self.infos.wrapping_add(INFO_SIZE * i)
    }

    fn position(&self, e: &Engine, i: u32) -> Vec3 {
        read_point(e, self.positions.wrapping_add(12 * i))
    }
}

fn planar_falloff(e: &mut Engine, ctx: &Gravity, dot: u32) -> u32 {
    let d = x87_load32(dot);
    let product = if d < 0.0 {
        x87_mul(d, x87_m32(ctx.decay(e)))
    } else {
        x87_mul(d, -x87_load32(ctx.decay(e)))
    };
    exp_float(e, x87_store32(product))
}

fn spherical(e: &mut Engine, ctx: &Gravity) {
    let decay = ctx.decay(e);
    let turb_bits = e.mem.u32(ctx.base.wrapping_add(TURBULENCE));
    let f = ctx.frame;
    if is_zero(decay) && is_zero(turb_bits) {
        for i in 0..u32::from(ctx.count) {
            let to = to_object(ctx.object_position(e), ctx.position(e, i));
            write_point(e, f.wrapping_add(0x18), to);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, Ptr::new(f.wrapping_add(0x18)))
            );
            let k = x87_store32(x87_mul(ctx.elapsed_unrounded(e, i), x87_m32(ctx.strength)));
            let g = scale3(ctx.axis(e), k);
            add_to_velocity(e, ctx.velocity(i), g, [true, false, false]);
        }
    } else if is_zero(decay) && !is_zero(turb_bits) {
        let tf = ctx.turbulence_factor(e);
        for i in 0..u32::from(ctx.count) {
            let to = to_object(ctx.object_position(e), ctx.position(e, i));
            write_point(e, f.wrapping_add(0x18), to);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, Ptr::new(f.wrapping_add(0x18)))
            );
            let t = turbulence(e, tf);
            let a = scale3(ctx.axis(e), ctx.strength);
            let force = add3(a, t);
            let g = scale3(force, ctx.elapsed(e, i));
            add_to_velocity(e, ctx.velocity(i), g, [false, false, true]);
        }
    } else if !is_zero(decay) && is_zero(turb_bits) {
        for i in 0..u32::from(ctx.count) {
            let to = to_object(ctx.object_position(e), ctx.position(e, i));
            write_point(e, f.wrapping_add(0x18), to);
            let length = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7910,
                crate::cell_refs::tes::ni_point3_unitize_get_length(
                    e,
                    Ptr::new(f.wrapping_add(0x18))
                )
            );
            let exponent = x87_store32(x87_mul(
                x87_load32(length.to_bits()),
                -x87_load32(ctx.decay(e)),
            ));
            let falloff = exp_float(e, exponent);
            let k = x87_store32(x87_mul(
                x87_mul(x87_load32(falloff), x87_m32(ctx.strength)),
                ctx.elapsed_unrounded(e, i),
            ));
            let g = scale3(ctx.axis(e), k);
            add_to_velocity(e, ctx.velocity(i), g, [true, false, false]);
        }
    } else if !is_zero(decay) && !is_zero(turb_bits) {
        let tf = ctx.turbulence_factor(e);
        let along = scale3(ctx.axis(e), ctx.strength);
        for i in 0..u32::from(ctx.count) {
            let t = turbulence(e, tf);
            let to = to_object(ctx.object_position(e), ctx.position(e, i));
            write_point(e, f.wrapping_add(0x58), to);
            let length = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7910,
                crate::cell_refs::tes::ni_point3_unitize_get_length(
                    e,
                    Ptr::new(f.wrapping_add(0x58))
                )
            );
            let exponent = x87_store32(x87_mul(
                x87_load32(length.to_bits()),
                -x87_load32(ctx.decay(e)),
            ));
            let falloff = exp_float(e, exponent);
            let h = scale3(along, falloff);
            let force = add3(h, t);
            let g = scale3(force, ctx.elapsed(e, i));
            write_point(e, f.wrapping_add(0x18), g);
            add_to_velocity(e, ctx.velocity(i), g, [false, false, false]);
        }
    }
}

fn planar(e: &mut Engine, ctx: &Gravity) {
    let decay = ctx.decay(e);
    let turb_bits = e.mem.u32(ctx.base.wrapping_add(TURBULENCE));
    if is_zero(decay) && is_zero(turb_bits) {
        let axis = ctx.axis(e).map(x87_load32);
        let strength = x87_load32(ctx.strength);
        for i in 0..u32::from(ctx.count) {
            let k = x87_load32(x87_store32(x87_mul(ctx.elapsed_unrounded(e, i), strength)));
            let g = [
                x87_store32(x87_mul(axis[0], k)),
                x87_store32(x87_mul(axis[1], k)),
                x87_store32(x87_mul(k, axis[2])),
            ];
            add_to_velocity(e, ctx.velocity(i), g, [false, true, false]);
        }
    } else if is_zero(decay) && !is_zero(turb_bits) {
        let tf = ctx.turbulence_factor(e);
        let along = scale3(ctx.axis(e), ctx.strength);
        for i in 0..u32::from(ctx.count) {
            let t = turbulence(e, tf);
            let force = add3(along, t);
            let g = scale3(force, ctx.elapsed(e, i));
            add_to_velocity(e, ctx.velocity(i), g, [true, true, false]);
        }
    } else if !is_zero(decay) && is_zero(turb_bits) {
        for i in 0..u32::from(ctx.count) {
            let axis = ctx.axis(e);
            let a = axis.map(x87_load32);
            let d = to_object(ctx.object_position(e), ctx.position(e, i));
            let first = x87_add(
                x87_mul(a[1], x87_load32(d[1])),
                x87_mul(a[0], x87_m32(d[0])),
            );
            let dot = x87_store32(x87_add(x87_mul(a[2], x87_load32(d[2])), first));
            let falloff = planar_falloff(e, ctx, dot);
            let k = x87_load32(x87_store32(x87_mul(
                ctx.elapsed_unrounded(e, i),
                x87_mul(x87_load32(falloff), x87_m32(ctx.strength)),
            )));
            let g = [
                x87_store32(x87_mul(k, a[0])),
                x87_store32(x87_mul(a[1], k)),
                x87_store32(x87_mul(k, a[2])),
            ];
            add_to_velocity(e, ctx.velocity(i), g, [true, true, false]);
        }
    } else if !is_zero(decay) && !is_zero(turb_bits) {
        let tf = ctx.turbulence_factor(e);
        let along = scale3(ctx.axis(e), ctx.strength);
        for i in 0..u32::from(ctx.count) {
            let t = turbulence(e, tf);
            let d = to_object(ctx.object_position(e), ctx.position(e, i));
            let axis = ctx.axis(e);
            let first = x87_add(
                x87_mul(x87_load32(d[1]), x87_m32(axis[1])),
                x87_mul(x87_load32(d[0]), x87_m32(axis[0])),
            );
            let dot = x87_store32(x87_add(first, x87_mul(x87_load32(d[2]), x87_m32(axis[2]))));
            let falloff = planar_falloff(e, ctx, dot);
            let h = scale3(along, falloff);
            let force = add3(h, t);
            let g = scale3(force, ctx.elapsed(e, i));
            add_to_velocity(e, ctx.velocity(i), g, [true, false, false]);
        }
    }
}

// Typed from 00c22af0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c22a80
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1720,
        modifier_base::construct(e, this.cast())
    );
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(GRAVITY_OBJECT), 0);
    e.mem.set_u32(base, VTABLE);
    copy_global_point3(e, base.wrapping_add(GRAVITY_AXIS), DEFAULT_AXIS);
    let zero = 0.0f32.to_bits();
    let one = 1.0f32.to_bits();
    e.mem.set_u32(base.wrapping_add(DECAY), zero);
    e.mem.set_u32(base.wrapping_add(FORCE_TYPE), 0);
    e.mem.set_u32(base.wrapping_add(STRENGTH), one);
    e.mem.set_u32(base.wrapping_add(TURBULENCE), zero);
    e.mem.set_u32(base.wrapping_add(SCALE), one);
    this
}

// Typed from 00c22ad0
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c2_2a80, construct(e, Ptr::new(block)))
}

// Typed from 00c22b00
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c2_2a80, construct(e, Ptr::new(block)))
    };
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    let (from, to) = (this.addr(), clone.addr());
    write_point(
        e,
        to.wrapping_add(GRAVITY_AXIS),
        read_point(e, from.wrapping_add(GRAVITY_AXIS)),
    );
    let copy_f32 = |e: &mut Engine, off: u32| {
        let bits = x87_quiet_bits(e.mem.u32(from.wrapping_add(off)));
        e.mem.set_u32(to.wrapping_add(off), bits);
    };
    copy_f32(e, DECAY);
    copy_f32(e, STRENGTH);
    let kind = e.mem.u32(from.wrapping_add(FORCE_TYPE));
    e.mem.set_u32(to.wrapping_add(FORCE_TYPE), kind);
    copy_f32(e, TURBULENCE);
    copy_f32(e, SCALE);
    let aligned = e.mem.u8(from.wrapping_add(WORLD_ALIGNED));
    e.mem.set_u8(to.wrapping_add(WORLD_ALIGNED), aligned);
    clone
}

// Typed from 00c22b70
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: Ptr<NiPSysData>) {
    if e.get(data, NiPSysData::m_usActive) == 0 {
        return;
    }
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(GRAVITY_OBJECT)) == 0 {
        return;
    }
    e.with_stack(0x10c, |e, frame| {
        let f = frame.addr();
        field_in_system_space(
            e,
            base,
            f.wrapping_add(0xa4),
            f.wrapping_add(0x70),
            f.wrapping_add(0xd8),
        );
        let axis = base.wrapping_add(GRAVITY_AXIS);
        let matrix = if e.mem.u8(base.wrapping_add(WORLD_ALIGNED)) != 0 {
            e.mem
                .u32(base.wrapping_add(GRAVITY_OBJECT))
                .wrapping_add(OBJECT_MATRIX)
        } else {
            f.wrapping_add(0x70)
        };
        let turned = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                Ptr::new(matrix),
                Ptr::new(f.wrapping_add(0x58)),
                Ptr::new(axis)
            )
        )
        .addr();
        write_point(e, f.wrapping_add(0x18), read_point(e, turned));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(f.wrapping_add(0x18)))
        );
        let scale: f64 = e.global(STRENGTH_SCALE);
        let strength = x87_store32(x87_mul(
            x87_load32(e.mem.u32(base.wrapping_add(STRENGTH))),
            scale,
        ));
        let kind = e.mem.u32(base.wrapping_add(FORCE_TYPE));
        let ctx = Gravity {
            base,
            frame: f,
            time: time.to_bits(),
            strength,
            infos: e.get(data, NiPSysData::m_pkParticleInfo),
            positions: e.get(data, NiPSysData::m_pkVertex),
            count: e.get(data, NiPSysData::m_usActive),
        };
        match kind {
            1 => spherical(e, &ctx),
            0 => planar(e, &ctx),
            _ => {}
        }
    });
}

// Typed from 00c235f0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    let mine = e.mem.u32(a.wrapping_add(GRAVITY_OBJECT));
    let theirs = e.mem.u32(b.wrapping_add(GRAVITY_OBJECT));
    if !same_optional_object(e, mine, theirs) {
        return false;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(b.wrapping_add(GRAVITY_AXIS)),
            Ptr::new(a.wrapping_add(GRAVITY_AXIS))
        )
    ) {
        return false;
    }
    let same_float = |off: u32| {
        x87_load32(e.mem.u32(b.wrapping_add(off))) == x87_load32(e.mem.u32(a.wrapping_add(off)))
    };
    same_float(DECAY)
        && same_float(STRENGTH)
        && e.mem.u32(b.wrapping_add(FORCE_TYPE)) == e.mem.u32(a.wrapping_add(FORCE_TYPE))
        && same_float(TURBULENCE)
        && same_float(SCALE)
        && e.mem.u8(b.wrapping_add(WORLD_ALIGNED)) == e.mem.u8(a.wrapping_add(WORLD_ALIGNED))
}

// Typed from 00c236b0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (base, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(s))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            Ptr::new(base.wrapping_add(GRAVITY_AXIS)),
            stream
        )
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = local.wrapping_add(4);
        e.mem.set_u32(argument_slot, s);
        stream_read(e, s, base.wrapping_add(DECAY), 4, 4, argument_slot);
        stream_read(e, s, base.wrapping_add(STRENGTH), 4, 4, argument_slot);
        // 00c236b0, 00c23725: the word pushed at entry holds `this` until a read fills it.
        e.mem.set_u32(local, base);
        stream_read(e, s, local, 4, 4, argument_slot);
        let kind = e.mem.u32(local);
        e.mem.set_u32(base.wrapping_add(FORCE_TYPE), kind);
        if e.mem.u32(s.wrapping_add(STREAM_VERSION)) >= VERSION_TURBULENCE {
            stream_read(e, s, base.wrapping_add(TURBULENCE), 4, 4, argument_slot);
            stream_read(e, s, base.wrapping_add(SCALE), 4, 4, argument_slot);
        }
        if e.mem.u32(s.wrapping_add(STREAM_BS_VERSION)) > BS_VERSION_WORLD_ALIGNED {
            stream_read(e, s, base.wrapping_add(WORLD_ALIGNED), 1, 1, argument_slot);
        }
    });
}

// Typed from 00c237c0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (base, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    let object = e.mem.u32(base.wrapping_add(GRAVITY_OBJECT));
    e.vcall(s, SLOT_SAVE_LINK_ID, &args![object]);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(
            e,
            Ptr::new(base.wrapping_add(GRAVITY_AXIS)),
            stream
        )
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), s);
        for off in [DECAY, STRENGTH, FORCE_TYPE, TURBULENCE, SCALE] {
            stream_write(e, s, base.wrapping_add(off), 4, slot.addr());
        }
        stream_write(e, s, base.wrapping_add(WORLD_ALIGNED), 1, slot.addr());
    });
}

// Typed from 00c238c0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let base = this.addr();
    let object = e.mem.u32(base.wrapping_add(GRAVITY_OBJECT));
    let name = if object == 0 {
        TEXT_NONE
    } else {
        e.mem.u32(object.wrapping_add(OBJECT_NAME))
    };
    let text = viewer_str(e, LABEL_GRAVITY_OBJECT, Ptr::new(name));
    push_viewer_string(e, strings, text);
    let axis = base.wrapping_add(GRAVITY_AXIS);
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9af0,
        crate::nimain::point3::get_viewer_string(e, Ptr::new(axis), Ptr::new(LABEL_GRAVITY_AXIS))
    )
    .addr();
    push_viewer_string(e, strings, text);
    for (off, label) in [
        (DECAY, LABEL_DECAY),
        (STRENGTH, LABEL_STRENGTH),
        (TURBULENCE, LABEL_TURBULENCE),
        (SCALE, LABEL_TURBULENCE_SCALE),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(base.wrapping_add(off)));
        let text = viewer_f32_bits(e, label, bits);
        push_viewer_string(e, strings, text);
    }
    let force = match e.mem.u32(base.wrapping_add(FORCE_TYPE)) {
        0 => TEXT_FORCE_PLANAR,
        1 => TEXT_FORCE_SPHERICAL,
        _ => TEXT_UNKNOWN,
    };
    let text = viewer_str(e, LABEL_FORCE_TYPE, Ptr::new(force));
    push_viewer_string(e, strings, text);
    let aligned = e.mem.u8(base.wrapping_add(WORLD_ALIGNED));
    let text = viewer_bool_raw(e, LABEL_WORLD_ALIGNED, aligned);
    push_viewer_string(e, strings, text);
}
