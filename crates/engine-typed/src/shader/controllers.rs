//! Float-driven shader properties and their object lifetimes.
use crate::{animation, crt, dispatch, particles};
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, ptr::Ptr, typed_call, AbiFn, Engine};

const TARGET: u32 = 0x2c;
const CURVE: u32 = 0x34;
const HAIR: u32 = 0x010b_abf8;

fn sample(e: &mut Engine, controller: u32, data: u32, apply_sample: fn(&mut Engine, u32, u32)) {
    if e.mem.u8(controller + 8) & 0x20 == 0 {
        let seconds = f32::from_bits(x87_quiet_bits(e.mem.u32(data)));
        if typed_call!(
            animation::FAMILY,
            0x00a3_6250,
            animation::controllers::dont_do_update(e, Ptr::new(controller), seconds)
        ) {
            let curve = e.mem.u32(controller + CURVE);
            if curve == 0 || !e.vcall(curve, 0xd4, &[]).bool() {
                return;
            }
        }
    } else {
        let disabled = x87_quiet_bits(e.mem.u32(0x0109_6324));
        e.mem.set_u32(controller + 0x28, disabled);
    }
    // The override check can replace the interpolator.
    let curve = e.mem.u32(controller + CURVE);
    if curve != 0 {
        e.with_stack(4, |e, temp| {
            e.mem.set_u32(temp.addr(), data);
            let scaled = x87_quiet_bits(e.mem.u32(controller + 0x28));
            let property = e.mem.u32(controller + TARGET);
            if e.vcall(curve, 0x9c, &args![scaled, property, temp]).bool() {
                apply_sample(e, controller, temp.addr());
            }
        });
    }
}

// Typed from 00bc3080
pub fn update_emittance(e: &mut Engine, controller: Ptr, data: u32) {
    sample(e, controller.addr(), data, |e, c, result| {
        let property = e.mem.u32(c + TARGET);
        let multiplier = x87_quiet_bits(e.mem.u32(result));
        let revision = e.mem.u32(property + 68).wrapping_add(1);
        e.mem.set_u32(property + 68, revision);
        e.mem.set_u32(property + 64, multiplier);
    });
}

// Typed from 00bc3240
pub fn fire_period(e: &mut Engine, controller: Ptr, out: u32) {
    let period = e.mem.i32(e.mem.u32(controller.addr() + TARGET) + 0xe4);
    e.mem.set_u32(out, x87_store32(f64::from(period)));
}

// Typed from 00bc3290
pub fn update_period(e: &mut Engine, controller: Ptr, data: u32) {
    sample(e, controller.addr(), data, |e, c, result| {
        let period = x87_load32(e.mem.u32(result));
        let bias = if period > 0.0 {
            0x0101_6248
        } else {
            0x0102_295c
        };
        // Both stores are single precision, including the value passed to ftol.
        let half = x87_quiet_bits(e.mem.u32(bias));
        e.mem.set_u32(result, half);
        let biased = x87_store32(x87_add(period, x87_m32(half)));
        e.mem.set_u32(result, biased);
        let ticks = typed_call!(
            crt::FAMILY,
            0x00ec_62c0,
            crt::math::ftol2_sse(e, x87_load32(biased))
        );
        let destination = e.mem.u32(c + TARGET) + 0xe4;
        e.mem.set_u32(destination, ticks as u32);
    });
}

// Typed from 00bc34a0
pub fn strength(e: &mut Engine, controller: Ptr, out: u32) {
    let source = e.mem.u32(controller.addr() + TARGET) + 0xe0;
    let strength = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(out, strength);
}

// Typed from 00bc34c0
pub fn update_strength(e: &mut Engine, controller: Ptr, data: u32) {
    sample(e, controller.addr(), data, |e, c, result| {
        let strength = x87_quiet_bits(e.mem.u32(result));
        let property = e.mem.u32(c + TARGET);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6700, crate::shader::lighting_slots::set_strength(e, crate::word_as(property), crate::word_as(strength)); words property, strength);
    });
}

fn release(e: &mut Engine, pointer: u32) {
    if pointer != 0 && e.call(0x00fd_f1c4, &args![pointer + 4]).u32() == 0 {
        e.vcall(pointer, 4, &[]);
    }
}

fn allocate(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, size))
}

// Typed from 00bc3540
pub fn load_controller(e: &mut Engine, controller: Ptr, stream: u32) {
    typed_call!(
        particles::FAMILY,
        0x00a5_7630,
        particles::modifier_ctlr::link_object(e, controller, Ptr::new(stream))
    );
    if e.mem.u32(stream + 0xd8) < 0x0a01_0068 {
        let keys = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_3430, crate::nimain::stream::get_object_from_link_id(e, crate::word_as(stream)); registers stream).u32();
        let curve = match allocate(e, 24) {
            0 => 0,
            p => typed_call!(
                animation::FAMILY,
                0x00a3_c340,
                animation::float_interpolator::construct_with_data(e, Ptr::new(p), Ptr::new(keys))
            )
            .addr(),
        };
        let field = controller.addr() + CURVE;
        let previous = e.mem.u32(field);
        if previous != curve {
            release(e, previous);
            e.mem.set_u32(field, curve);
            if curve != 0 {
                e.call(0x00fd_f1c0, &args![curve + 4]);
            }
        }
        let installed = e.mem.u32(field);
        e.vcall(installed, 0xbc, &[]);
    }
}

// Typed from 00bc3830
pub fn clone_fog(e: &mut Engine, source: Ptr, process: u32) -> u32 {
    let copy = match allocate(e, 112) {
        0 => 0,
        p => typed_call!(
            dispatch::FAMILY,
            0x00bc_37b0,
            dispatch::runtime_objects::volumetric_fog_shader_property_construct(e, Ptr::new(p))
        )
        .addr(),
    };
    engine_core::typed_call!(crate::shader::FAMILY, 0x00ba_8b10, crate::shader::base_property::copy_members(e, crate::word_as(source), crate::word_as(copy), crate::word_as(process)); words source, copy, process);
    for offset in (0x60..0x70).step_by(4) {
        let channel = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(copy.wrapping_add(offset), channel);
    }
    copy
}

fn reset_hair(e: &mut Engine, base: u32, fields: &[u32]) {
    for &offset in fields {
        let field = base + offset;
        let old = e.mem.u32(field);
        if old != 0 {
            release(e, old);
            e.mem.set_u32(field, 0);
        }
    }
    for i in 0..3 {
        for component in [0, 4, 8] {
            let value = e.mem.u32(0x011f_426c + component);
            e.mem.set_u32(base + 0x10c + 12 * i + component, value);
        }
        e.mem.set_u32(base + 0x130 + 4 * i, 0);
    }
}

// Typed from 00bc39f0
pub fn destroy_hair(e: &mut Engine, property: Ptr) {
    let base = property.addr();
    e.mem.set_u32(base, HAIR);
    reset_hair(e, base, &[0x17c, 0x104, 0x108]);
    for field in [0x17c, 0x108, 0x104] {
        let remaining = e.mem.u32(base + field);
        release(e, remaining);
    }
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_7380, crate::shader::lighting_textures::destroy(e, crate::word_as(property)); words property);
}

// Typed from 00bc3bb0
pub fn construct_hair(e: &mut Engine, property: Ptr) -> Ptr {
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_6f50, crate::shader::lighting_textures::construct(e, crate::word_as(property)); words property);
    let base = property.addr();
    e.mem.set_u32(base, HAIR);
    for offset in [0x104, 0x108].into_iter().chain((0x13c..0x180).step_by(4)) {
        e.mem.set_u32(base + offset, 0);
    }
    reset_hair(e, base, &[0x104, 0x108]);
    e.mem.set_u32(base + 28, 9);
    property
}
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bc_3080, update_emittance(Ptr, u32)),
        entry!(0x00bc_3240, fire_period(Ptr, u32)),
        entry!(0x00bc_3290, update_period(Ptr, u32)),
        entry!(0x00bc_34a0, strength(Ptr, u32)),
        entry!(0x00bc_34c0, update_strength(Ptr, u32)),
        entry!(0x00bc_3540, load_controller(Ptr, u32)),
        entry!(0x00bc_3830,clone_fog(Ptr,u32)->u32),
        entry!(0x00bc_39f0, destroy_hair(Ptr)),
        entry!(0x00bc_3bb0,construct_hair(Ptr)->Ptr),
    ]
}
