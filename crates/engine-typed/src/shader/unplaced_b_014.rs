//! Native rewrites of `unplaced-b-014` (`BSMaterialEmittanceMultController`,
//! `BSRefractionFirePeriodController`, `BSRefractionStrengthController`,
//! `VolumetricFogShaderProperty::CreateClone`, and `HairShaderProperty` construction/destruction).

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::bs_shader::{clear_pointer, release_reference};
use super::FAMILY;

const FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;

const DISABLED_TIME: u32 = 0x0109_6324;
const HALF: u32 = 0x0101_6248;
const MINUS_HALF: u32 = 0x0102_295c;
const POINT_ORIGIN: u32 = 0x011f_426c;

const FOG_SIZE: u32 = 0x70;
const HAIR_VTABLE: u32 = 0x010b_abf8;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

/// Shared `Update` prologue for the three float-interpolator shader controllers.
fn update_controller(
    e: &mut Engine,
    this: u32,
    update_data: u32,
    write_interpolated_value: impl FnOnce(&mut Engine, u32, u32),
) {
    if (e.mem.u8(this.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        let time = x87_quiet_bits(e.mem.u32(DISABLED_TIME));
        e.mem.set_u32(this.wrapping_add(SCALED_TIME), time);
    } else {
        let time = x87_quiet_bits(e.mem.u32(update_data));
        let skip = typed_call!(
            crate::animation::FAMILY,
            0x00a3_6250,
            crate::animation::controllers::dont_do_update(e, Ptr::new(this), f32::from_bits(time))
        );
        if skip {
            let interp = e.mem.u32(this.wrapping_add(INTERPOLATOR));
            if interp == 0 || !e.vcall(interp, 0xd4, &[]).bool() {
                return;
            }
        }
    }
    let interp = e.mem.u32(this.wrapping_add(INTERPOLATOR));
    if interp == 0 {
        return;
    }
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, update_data);
        let time = x87_quiet_bits(e.mem.u32(this.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(this.wrapping_add(TARGET));
        if e.vcall(interp, 0x9c, &args![time, target, slot]).bool() {
            write_interpolated_value(e, this, slot);
        }
    });
}

/// Resets the three `NiPoint3` vectors (`+0x10c`, `+0x118`, `+0x124`) and trailing floats
/// (`+0x130..+0x138`) on a `HairShaderProperty`.
fn reset_hair_points(e: &mut Engine, base: u32) {
    let zero = 0.0f32.to_bits();
    for (pt_off, flt_off) in [(0x10cu32, 0x130u32), (0x118, 0x134), (0x124, 0x138)] {
        for i in 0..3u32 {
            let w = e.mem.u32(POINT_ORIGIN.wrapping_add(i * 4));
            e.mem.set_u32(base.wrapping_add(pt_off + i * 4), w);
        }
        e.mem.set_u32(base.wrapping_add(flt_off), zero);
    }
}

// Typed from 00bc3080
/// `BSMaterialEmittanceMultController::Update`: evaluates the float interpolator and writes the
/// quieted result to target `+0x40` while incrementing target `+0x44`.
pub fn emittance_mult_update(e: &mut Engine, this: Ptr, update_data: u32) {
    update_controller(e, this.addr(), update_data, |e, this, slot| {
        let target = e.mem.u32(this.wrapping_add(TARGET));
        let val = x87_quiet_bits(e.mem.u32(slot));
        let count = e.mem.u32(target.wrapping_add(0x44));
        e.mem
            .set_u32(target.wrapping_add(0x44), count.wrapping_add(1));
        e.mem.set_u32(target.wrapping_add(0x40), val);
    });
}

// Typed from 00bc3240
/// `BSRefractionFirePeriodController::GetTargetFloatValue`: converts target integer `+0xe4` to
/// `f32` via x87 `FILD`/`FSTP` and stores it at `out_value`.
pub fn fire_period_get_target_float(e: &mut Engine, this: Ptr, out_value: u32) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    let whole = e.mem.i32(target.wrapping_add(0xe4));
    e.mem.set_u32(out_value, x87_store32(f64::from(whole)));
}

// Typed from 00bc3290
/// `BSRefractionFirePeriodController::Update`: evaluates the float interpolator, rounds half away
/// from zero through x87 and `_ftol2`, and stores the integer at target `+0xe4`.
pub fn fire_period_update(e: &mut Engine, this: Ptr, update_data: u32) {
    update_controller(e, this.addr(), update_data, |e, this, slot| {
        let val = x87_load32(e.mem.u32(slot));
        let bias_addr = if val > 0.0 { HALF } else { MINUS_HALF };
        let bias = x87_quiet_bits(e.mem.u32(bias_addr));
        e.mem.set_u32(slot, bias);
        let sum = x87_add(val, x87_m32(e.mem.u32(slot)));
        e.mem.set_u32(slot, x87_store32(sum));
        let rounded = x87_load32(e.mem.u32(slot));
        let whole = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        );
        let target = e.mem.u32(this.wrapping_add(TARGET));
        e.mem
            .set_u32(target.wrapping_add(0xe4), crate::crt::low_word(whole));
    });
}

// Typed from 00bc34a0
/// `BSRefractionStrengthController::GetTargetFloatValue`: copies target float `+0xe0` through x87
/// (quieting signaling NaNs) to `out_value`.
pub fn refraction_strength_get_target_float(e: &mut Engine, this: Ptr, out_value: u32) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    let bits = x87_quiet_bits(e.mem.u32(target.wrapping_add(0xe0)));
    e.mem.set_u32(out_value, bits);
}

// Typed from 00bc34c0
/// `BSRefractionStrengthController::Update`: evaluates the float interpolator and passes the
/// quieted result to the target's refraction-strength setter (`00b66700`).
pub fn refraction_strength_update(e: &mut Engine, this: Ptr, update_data: u32) {
    update_controller(e, this.addr(), update_data, |e, this, slot| {
        let bits = x87_quiet_bits(e.mem.u32(slot));
        let target = e.mem.u32(this.wrapping_add(TARGET));
        typed_call!(
            FAMILY,
            0x00b6_6700,
            super::lighting_slots::set_strength(e, Ptr::new(target), f32::from_bits(bits))
        );
    });
}

// Typed from 00bc3540
/// Shared `LoadBinary` for the three refraction/emittance controllers: delegates to the base class
/// and, for older NIF versions (`< 0x0a010068`), allocates an `NiFloatInterpolator` from the next
/// linked stream object, replaces `+0x34`, and invokes slot `+0xbc` on it.
pub fn shader_controller_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let base = this.addr();
    typed_call!(
        crate::particles::FAMILY,
        0x00a5_7630,
        crate::particles::modifier_ctlr::link_object(e, this, Ptr::new(stream))
    );
    if e.mem.u32(stream.wrapping_add(0xd8)) >= 0x0a01_0068 {
        return;
    }
    let data = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x18)
    );
    let interp = if block == 0 {
        0
    } else {
        typed_call!(
            crate::animation::FAMILY,
            0x00a3_c340,
            crate::animation::float_interpolator::construct_with_data(
                e,
                Ptr::new(block),
                Ptr::new(data)
            )
        )
        .addr()
    };
    let old = e.mem.u32(base.wrapping_add(INTERPOLATOR));
    if old != interp {
        if old != 0 {
            release_reference(e, old);
        }
        e.mem.set_u32(base.wrapping_add(INTERPOLATOR), interp);
        if interp != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![interp.wrapping_add(4)]);
        }
    }
    let current = e.mem.u32(base.wrapping_add(INTERPOLATOR));
    e.vcall(current, 0xbc, &[]);
}

// Typed from 00bc3830
/// `VolumetricFogShaderProperty::CreateClone`: allocates and constructs a 0x70-byte property,
/// copies base members (`00ba8b10`), and copies the 4-word color at `+0x60..+0x6c`.
pub fn volumetric_fog_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, FOG_SIZE)
    );
    let clone = if block != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00bc_37b0,
            crate::dispatch::runtime_objects::volumetric_fog_shader_property_construct(
                e,
                Ptr::new(block)
            )
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00ba_8b10,
        super::base_property::copy_members(e, this, clone, process)
    );
    let src = this.addr();
    for i in 0..4u32 {
        let w = e.mem.u32(src.wrapping_add(0x60 + i * 4));
        e.mem.set_u32(clone.wrapping_add(0x60 + i * 4), w);
    }
    clone
}

// Typed from 00bc39f0
/// `HairShaderProperty::~HairShaderProperty`: restores the vtable, releases and clears pointers at
/// `+0x17c`, `+0x104`, `+0x108`, resets the three points and floats, re-checks member smart
/// pointers in unwind order (`+0x17c`, `+0x108`, `+0x104`), and destroys the lighting-property
/// base (`00b67380`).
pub fn hair_shader_property_destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, HAIR_VTABLE);
    for off in [0x17cu32, 0x104, 0x108] {
        clear_pointer(e, base.wrapping_add(off));
    }
    reset_hair_points(e, base);
    for off in [0x17cu32, 0x108, 0x104] {
        let obj = e.mem.u32(base.wrapping_add(off));
        if obj != 0 {
            release_reference(e, obj);
        }
    }
    typed_call!(
        FAMILY,
        0x00b6_7380,
        super::lighting_textures::destroy(e, this)
    );
}

// Typed from 00bc3bb0
/// `HairShaderProperty::HairShaderProperty`: constructs the lighting-property base (`00b66f50`),
/// installs the hair vtable, zeroes member pointers and the 16-float table `+0x13c..+0x178`,
/// runs the inlined pointer resets, resets the three points/floats, and stores type `9` at `+0x1c`.
pub fn hair_shader_property_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00b6_6f50,
        super::lighting_textures::construct(e, this)
    );
    e.mem.set_u32(base, HAIR_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x104), 0);
    e.mem.set_u32(base.wrapping_add(0x108), 0);
    let zero = 0.0f32.to_bits();
    for i in 0..16u32 {
        e.mem.set_u32(base.wrapping_add(0x13c + i * 4), zero);
    }
    e.mem.set_u32(base.wrapping_add(0x17c), 0);
    for off in [0x104u32, 0x108] {
        clear_pointer(e, base.wrapping_add(off));
    }
    reset_hair_points(e, base);
    e.mem.set_u32(base.wrapping_add(0x1c), 9);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bc_3080, emittance_mult_update(Ptr, u32)),
        entry!(0x00bc_3240, fire_period_get_target_float(Ptr, u32)),
        entry!(0x00bc_3290, fire_period_update(Ptr, u32)),
        entry!(0x00bc_34a0, refraction_strength_get_target_float(Ptr, u32)),
        entry!(0x00bc_34c0, refraction_strength_update(Ptr, u32)),
        entry!(0x00bc_3540, shader_controller_load_binary(Ptr, u32)),
        entry!(0x00bc_3830, volumetric_fog_create_clone(Ptr, u32) -> u32),
        entry!(0x00bc_39f0, hair_shader_property_destroy(Ptr)),
        entry!(0x00bc_3bb0, hair_shader_property_construct(Ptr) -> Ptr),
    ]
}
