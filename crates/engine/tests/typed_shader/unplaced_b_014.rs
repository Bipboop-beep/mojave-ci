//! Differential tests for `engine_typed::shader::unplaced_b_014` (9 functions).

use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{unplaced_b_014, SHADER};

const DISABLED_TIME: u32 = 0x0109_6324;
const HALF: u32 = 0x0101_6248;
const MINUS_HALF: u32 = 0x0102_295c;
const POINT_ORIGIN: u32 = 0x011f_426c;

const DONT_DO_UPDATE: u32 = 0x00a3_6250;
const SET_STRENGTH: u32 = 0x00b6_6700;
const MODIFIER_LINK_OBJECT: u32 = 0x00a5_7630;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const FLOAT_INTERP_CONSTRUCT: u32 = 0x00a3_c340;
const VOL_FOG_CONSTRUCT: u32 = 0x00bc_37b0;
const BASE_PROP_COPY_MEMBERS: u32 = 0x00ba_8b10;
const LIGHTING_TEX_DESTROY: u32 = 0x00b6_7380;
const LIGHTING_TEX_CONSTRUCT: u32 = 0x00b6_6f50;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const INTERP_VTABLE: u32 = 0x0e80_0000;
const INTERP_DELETE: u32 = 0x0e80_1000;
const INTERP_UPDATE: u32 = 0x0e80_1010;
const INTERP_POST_LOAD: u32 = 0x0e80_1020;
const INTERP_ALWAYS_UPDATE: u32 = 0x0e80_1030;

const OBJ_VTABLE: u32 = 0x0e80_2000;
const OBJ_DELETE: u32 = 0x0e80_2100;

fn fill_sentinel(e: &mut Engine, addr: u32, size: u32) {
    for off in (0..size).step_by(4) {
        e.mem.set_u32(addr + off, 0x6b6b_6b6b);
    }
}

fn map_constants(e: &mut Engine) {
    for page in [0x0101_6000u32, 0x0102_2000, 0x0109_6000, 0x011f_4000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(DISABLED_TIME, 0xff7f_ffff); // -FLT_MAX
    e.mem.set_u32(HALF, 0.5f32.to_bits());
    e.mem.set_u32(MINUS_HALF, (-0.5f32).to_bits());
    e.mem.set_u32(POINT_ORIGIN, 0x3e99_999a);
    e.mem.set_u32(POINT_ORIGIN + 4, 0xbf19_999a);
    e.mem.set_u32(POINT_ORIGIN + 8, 0x402c_cccd);
}

fn register_interlocked(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
}

fn register_interp_vtable(e: &mut Engine, always_update: bool, eval_ok: bool, eval_value: u32) {
    e.register(INTERP_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 0x0c, 0xdead_0001);
        Ret::default()
    });
    e.register_double(INTERP_ALWAYS_UPDATE, move |_, _| {
        u32::from(always_update).into_ret()
    });
    e.register_double(INTERP_UPDATE, move |e, a| {
        if eval_ok {
            e.mem.set_u32(a[3], eval_value);
        }
        u32::from(eval_ok).into_ret()
    });
    e.register(INTERP_POST_LOAD, |e, a| {
        e.mem.set_u32(a[0] + 0x10, 0x1234_5678);
        Ret::default()
    });
    let mut slots = vec![0u32; 0xd8 / 4];
    slots[0x04 / 4] = INTERP_DELETE;
    slots[0x9c / 4] = INTERP_UPDATE;
    slots[0xbc / 4] = INTERP_POST_LOAD;
    slots[0xd4 / 4] = INTERP_ALWAYS_UPDATE;
    e.put_vtable(INTERP_VTABLE, &slots);
}

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::particles::PARTICLES)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}

const FLOAT_BITS: &[u32] = &[
    0x3eaf_1aa0, // 0.342
    0xbfc7_ae14, // -1.56
    0x4020_0000, // 2.5
    0xc020_0000, // -2.5
    0x3f00_0001, // 0.5 + 1 ulp
    0xbf00_0001, // -0.5 - 1 ulp
    0x0000_0000, // +0.0
    0x8000_0000, // -0.0
    0x4b7f_ffff, // 16777215.0
    0x7f80_0001, // sNaN
];

#[test]
fn emittance_mult_update() {
    // Mode encodes (flag_bit5, dont_do_update, has_interp, always_update, eval_ok).
    Diff::new(entry!(
        0x00bc_3080,
        unplaced_b_014::emittance_mult_update(Ptr, u32)
    ))
    .with(check)
    .local_at(INTERP_UPDATE, 3, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| {
        map_constants(e);
        let mode = c.word(0);
        let eval_bits = c.word(1);
        let (flag_bit5, skip_update, has_interp, always_update, eval_ok) = match mode {
            0 => (true, false, true, false, true),
            1 => (true, false, false, false, false),
            2 => (false, true, false, false, false),
            3 => (false, true, true, false, false),
            4 => (false, true, true, true, true),
            5 => (false, false, true, false, false),
            _ => (false, false, true, false, true),
        };
        e.register_double(DONT_DO_UPDATE, move |_, _| {
            u32::from(skip_update).into_ret()
        });
        register_interp_vtable(e, always_update, eval_ok, eval_bits);

        let this = e.mem.alloc(0x40);
        fill_sentinel(e, this, 0x40);
        e.mem
            .set_u8(this + 0x08, if flag_bit5 { 0x20 } else { 0x05 });
        e.mem.set_u32(this + 0x28, 0x3f9d_70a4); // 1.23

        let target = e.mem.alloc(0x60);
        fill_sentinel(e, target, 0x60);
        e.mem.set_u32(target + 0x40, 0x4123_3333);
        e.mem.set_u32(target + 0x44, 7);
        e.mem.set_u32(this + 0x2c, target);

        let interp = if has_interp {
            let p = e.mem.alloc(0x20);
            fill_sentinel(e, p, 0x20);
            e.mem.set_u32(p, INTERP_VTABLE);
            p
        } else {
            0
        };
        e.mem.set_u32(this + 0x34, interp);

        let update_data = e.mem.alloc(0x10);
        e.mem.set_u32(update_data, 0x4049_0fdb); // ~3.1415927
        vec![this, update_data]
    })
    .run()
    .assert_same();
}

#[test]
fn fire_period_get_target_float() {
    Diff::new(entry!(
        0x00bc_3240,
        unplaced_b_014::fire_period_get_target_float(Ptr, u32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[
        0,
        1,
        u32::MAX,
        12_345,
        (-98_765i32) as u32,
        16_777_217,
        (-16_777_217i32) as u32,
        16_777_219,
        i32::MAX as u32,
        i32::MIN as u32,
    ])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x40);
        fill_sentinel(e, this, 0x40);
        let target = e.mem.alloc(0x100);
        fill_sentinel(e, target, 0x100);
        e.mem.set_u32(target + 0xe4, c.word(0));
        e.mem.set_u32(this + 0x2c, target);
        let out = e.mem.alloc(0x10);
        fill_sentinel(e, out, 0x10);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn fire_period_update() {
    Diff::new(entry!(
        0x00bc_3290,
        unplaced_b_014::fire_period_update(Ptr, u32)
    ))
    .with(check)
    .local_at(INTERP_UPDATE, 3, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| {
        map_constants(e);
        let mode = c.word(0);
        let eval_bits = c.word(1);
        let (flag_bit5, skip_update, has_interp, always_update, eval_ok) = match mode {
            0 => (true, false, true, false, true),
            1 => (false, true, true, false, false),
            2 => (false, true, true, true, true),
            3 => (false, false, true, false, false),
            _ => (false, false, true, false, true),
        };
        e.register_double(DONT_DO_UPDATE, move |_, _| {
            u32::from(skip_update).into_ret()
        });
        register_interp_vtable(e, always_update, eval_ok, eval_bits);

        let this = e.mem.alloc(0x40);
        fill_sentinel(e, this, 0x40);
        e.mem
            .set_u8(this + 0x08, if flag_bit5 { 0x20 } else { 0x01 });
        e.mem.set_u32(this + 0x28, 0x3f4c_cccd);

        let target = e.mem.alloc(0x100);
        fill_sentinel(e, target, 0x100);
        e.mem.set_u32(target + 0xe4, 42);
        e.mem.set_u32(this + 0x2c, target);

        let interp = if has_interp {
            let p = e.mem.alloc(0x20);
            fill_sentinel(e, p, 0x20);
            e.mem.set_u32(p, INTERP_VTABLE);
            p
        } else {
            0
        };
        e.mem.set_u32(this + 0x34, interp);

        let update_data = e.mem.alloc(0x10);
        e.mem.set_u32(update_data, 0x3f33_3333);
        vec![this, update_data]
    })
    .run()
    .assert_same();
}

#[test]
fn refraction_strength_get_target_float() {
    Diff::new(entry!(
        0x00bc_34a0,
        unplaced_b_014::refraction_strength_get_target_float(Ptr, u32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[
        0x3ebe_76c9, // 0.372
        0xbfdf_3b64, // -1.744
        0x42f6_e979, // 123.456
        0x0000_0000,
        0x8000_0000,
        0x7f80_0000, // +inf
        0x7f80_0001, // sNaN
        0x7fc0_1234, // qNaN
    ])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x40);
        fill_sentinel(e, this, 0x40);
        let target = e.mem.alloc(0x100);
        fill_sentinel(e, target, 0x100);
        e.mem.set_u32(target + 0xe0, c.word(0));
        e.mem.set_u32(this + 0x2c, target);
        let out = e.mem.alloc(0x10);
        fill_sentinel(e, out, 0x10);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn refraction_strength_update() {
    Diff::new(entry!(
        0x00bc_34c0,
        unplaced_b_014::refraction_strength_update(Ptr, u32)
    ))
    .with(check)
    .local_at(INTERP_UPDATE, 3, 4)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(FLOAT_BITS)])
    .setup(|e, c| {
        map_constants(e);
        let mode = c.word(0);
        let eval_bits = c.word(1);
        let (flag_bit5, skip_update, always_update, eval_ok) = match mode {
            0 => (true, false, false, true),
            1 => (false, true, false, false),
            2 => (false, true, true, true),
            3 => (false, false, false, false),
            _ => (false, false, false, true),
        };
        e.register_double(DONT_DO_UPDATE, move |_, _| {
            u32::from(skip_update).into_ret()
        });
        e.register(SET_STRENGTH, |e, a| {
            e.mem.set_u32(a[0] + 0xe0, a[1]);
            Ret::default()
        });
        register_interp_vtable(e, always_update, eval_ok, eval_bits);

        let this = e.mem.alloc(0x40);
        fill_sentinel(e, this, 0x40);
        e.mem
            .set_u8(this + 0x08, if flag_bit5 { 0x20 } else { 0x03 });
        e.mem.set_u32(this + 0x28, 0x4019_999a);

        let target = e.mem.alloc(0x100);
        fill_sentinel(e, target, 0x100);
        e.mem.set_u32(this + 0x2c, target);

        let interp = e.mem.alloc(0x20);
        fill_sentinel(e, interp, 0x20);
        e.mem.set_u32(interp, INTERP_VTABLE);
        e.mem.set_u32(this + 0x34, interp);

        let update_data = e.mem.alloc(0x10);
        e.mem.set_u32(update_data, 0x3ec2_8f5c);
        vec![this, update_data]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_controller_load_binary() {
    // 0: new version (>= 0x0a010068)
    // 1: old version, old == 0
    // 2: old version, old != 0 (refcount 1 -> DeleteThis)
    // 3: old version, old != 0 (refcount 3 -> no DeleteThis)
    // 4: old version, old == newly constructed interp (no refcount churn)
    Diff::new(entry!(
        0x00bc_3540,
        unplaced_b_014::shader_controller_load_binary(Ptr, u32)
    ))
    .with(check)
    .family(&engine_typed::nimain::NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        register_interlocked(e);
        register_interp_vtable(e, false, false, 0);

        let this = e.mem.alloc(0x40);
        fill_sentinel(e, this, 0x40);
        let stream = e.mem.alloc(0x264);
        fill_sentinel(e, stream, 0x264);
        e.mem.set_u32(
            stream + 0xd8,
            if mode == 0 { 0x0a01_0068 } else { 0x0a01_0067 },
        );

        let old = if mode == 1 {
            0
        } else {
            let p = e.mem.alloc(0x20);
            fill_sentinel(e, p, 0x20);
            e.mem.set_u32(p, INTERP_VTABLE);
            e.mem.set_u32(p + 4, if mode == 2 { 1 } else { 3 });
            p
        };
        e.mem.set_u32(this + 0x34, old);

        let linked_data = e.mem.alloc(0x20);
        e.register(MODIFIER_LINK_OBJECT, |e, a| {
            e.mem.set_u32(a[0] + 0x10, a[1]);
            Ret::default()
        });
        let links = e.mem.alloc(8);
        let objects = e.mem.alloc(12);
        e.mem.set_u32(stream + 0x254, links);
        e.mem.set_u32(stream + 0x260, 1);
        e.mem.set_u32(stream + 0x1f0, objects);
        e.mem
            .set_u32(links + 4, if mode == 3 { u32::MAX } else { 2 });
        e.mem.set_u32(objects + 8, linked_data);
        e.register_double(NI_ALLOCATE, move |e, a| {
            if mode == 4 {
                old.into_ret()
            } else {
                let p = e.mem.alloc(a[0]);
                fill_sentinel(e, p, a[0]);
                p.into_ret()
            }
        });
        e.register(FLOAT_INTERP_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], INTERP_VTABLE);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, a[1]);
            a[0].into_ret()
        });

        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn volumetric_fog_create_clone() {
    Diff::new(entry!(
        0x00bc_3830,
        unplaced_b_014::volumetric_fog_create_clone(Ptr, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x70);
        fill_sentinel(e, this, 0x70);
        let seed = c.word(0);
        e.mem.set_u32(this + 0x60, 0x3e99_999a ^ seed);
        e.mem.set_u32(this + 0x64, 0x3f2e_147b);
        e.mem.set_u32(this + 0x68, 0x3f4c_cccd);
        e.mem.set_u32(this + 0x6c, 0x3f80_0000);
        let process = e.mem.alloc(0x20);

        e.register(NI_ALLOCATE, |e, a| {
            let p = e.mem.alloc(a[0]);
            fill_sentinel(e, p, a[0]);
            p.into_ret()
        });
        e.register(VOL_FOG_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x010b_a100);
            e.mem.set_u32(a[0] + 0x10, 0x1111_2222);
            a[0].into_ret()
        });
        e.register(BASE_PROP_COPY_MEMBERS, |e, a| {
            e.mem.set_u32(a[1] + 0x14, a[0]);
            e.mem.set_u32(a[1] + 0x18, a[2]);
            Ret::default()
        });

        vec![this, process]
    })
    .run()
    .assert_same();
}

#[test]
fn hair_shader_property_destroy() {
    // 0: all three pointers null
    // 1: all three non-null with refcount 1 (all DeleteThis)
    // 2: mixed (null, refcount 3, refcount 1)
    Diff::new(entry!(
        0x00bc_39f0,
        unplaced_b_014::hair_shader_property_destroy(Ptr)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        map_constants(e);
        register_interlocked(e);
        e.register(OBJ_DELETE, |e, a| {
            e.mem.set_u32(a[0] + 8, 0xdead_beef);
            Ret::default()
        });
        e.put_vtable(OBJ_VTABLE, &[0, OBJ_DELETE]);
        e.register(LIGHTING_TEX_DESTROY, |e, a| {
            e.mem.set_u32(a[0] + 0x08, 0xbeef_cafe);
            Ret::default()
        });

        let make_obj = |e: &mut Engine, refs: u32| -> u32 {
            let p = e.mem.alloc(0x10);
            fill_sentinel(e, p, 0x10);
            e.mem.set_u32(p, OBJ_VTABLE);
            e.mem.set_u32(p + 4, refs);
            p
        };

        let this = e.mem.alloc(0x188);
        fill_sentinel(e, this, 0x188);
        let (p17c, p104, p108) = match c.word(0) {
            0 => (0, 0, 0),
            1 => (make_obj(e, 1), make_obj(e, 1), make_obj(e, 1)),
            _ => (0, make_obj(e, 3), make_obj(e, 1)),
        };
        e.mem.set_u32(this + 0x17c, p17c);
        e.mem.set_u32(this + 0x104, p104);
        e.mem.set_u32(this + 0x108, p108);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn hair_shader_property_construct() {
    Diff::new(entry!(
        0x00bc_3bb0,
        unplaced_b_014::hair_shader_property_construct(Ptr) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        map_constants(e);
        register_interlocked(e);
        e.register(LIGHTING_TEX_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 0x08, 0x4444_5555);
            a[0].into_ret()
        });
        let this = e.mem.alloc(0x188);
        fill_sentinel(e, this, 0x188);
        vec![this]
    })
    .run()
    .assert_same();
}
