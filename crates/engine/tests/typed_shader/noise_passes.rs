const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{noise_passes, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const TABLE_011AD900: u32 = 0x011a_d900;

const FLOATS_011FFE4C: u32 = 0x011f_fe4c;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const SIZE_ARRAYS_00BA3F90: u32 = 0x00ba_3f90;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const PARAM_CONSTRUCT_00B8A9E0: u32 = 0x00b8_a9e0;

const PARAM_INIT_CONSTANT_MAP_00B8AB10: u32 = 0x00b8_ab10;

const SET_EFFECT_00BA3C70: u32 = 0x00ba_3c70;

const SEED_011F9410: u32 = 0x011f_9410;

const BORROW_RENDERED_TEXTURE_00BA3840: u32 = 0x00ba_3840;

const RETURN_RENDERED_TEXTURE_00BA39A0: u32 = 0x00ba_39a0;

const SET_PIXEL_CONSTANT_00B8A790: u32 = 0x00b8_a790;

const SET_TEXTURE_00BA3CB0: u32 = 0x00ba_3cb0;

const TEXTURE_00BA3760: u32 = 0x00ba_3760;

const ACTIVE_SLOT: u32 = 0x0e60_0000;

const RENDER_SLOT: u32 = 0x0e60_0004;

fn render_rig(e: &mut Engine, active: u8) -> (u32, [u32; 2]) {
    e.map(0x011f_f000, 0x1000);
    for i in 0..20u32 {
        e.set_global(0x011f_fe48 + 4 * i, (i + 1) as f32);
    }
    e.set_global(0x011f_fe4c, 0x7f80_0001u32);
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x1c, ACTIVE_SLOT);
    let this = e.mem.alloc(0x2c0);
    e.mem.set_u32(this, vtable);
    e.mem.set_u8(this + 5, active);
    let effect_vtable = e.mem.alloc(8);
    e.mem.set_u32(effect_vtable + 4, RENDER_SLOT);
    let mut effects = [0u32; 2];
    for effect in effects.iter_mut() {
        *effect = e.mem.alloc(0x100) + 0x6c;
        e.mem.set_u32(*effect, effect_vtable);
    }
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, effects[0]);
    e.mem.set_u32(list + 4, effects[1]);
    e.mem.set_u32(this + 0xc, list);
    let params = e.mem.alloc(8);
    e.mem.set_u32(params, 0x700);
    e.mem.set_u32(params + 4, 0x704);
    e.mem.set_u32(this + 0x1c, params);
    let textures = e.mem.alloc(8);
    e.mem.set_u32(textures, 0x800);
    e.mem.set_u32(textures + 4, 0x804);
    e.mem.set_u32(this + 0x2c, textures);
    e.register(ACTIVE_SLOT, |_, _| 0x2au32.into_ret());
    for target in [
        RENDER_SLOT,
        BORROW_RENDERED_TEXTURE_00BA3840,
        RETURN_RENDERED_TEXTURE_00BA39A0,
        SET_PIXEL_CONSTANT_00B8A790,
        SET_TEXTURE_00BA3CB0,
        TEXTURE_00BA3760,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    (this, effects)
}

fn seed_rig(e: &mut Engine, seed: f32) -> (u32,) {
    e.map(0x011f_9000, 0x1000);
    e.map(0x011a_d000, 0x1000);
    for i in 0..0x100u32 {
        e.mem.set_u8(TABLE_011AD900 + i, i as u8);
    }
    e.set_global(SEED_011F9410, seed);
    let this = e.mem.alloc(0x2c0);
    (this,)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b9_b830, noise_passes::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
            e.map(0x011a_d000, 0x1000);
            e.map(0x011f_f000, 0x1000);
            let table: Vec<u8> = (0..=255u8).map(|b| b ^ 0x5a).collect();
            e.mem.write(TABLE_011AD900, &table);
            e.mem.write(FLOATS_011FFE4C - 4, &[0xff; 0x50]);
            let this = e.mem.alloc(0x2bc);
            e.mem.write(this, &[0xcc; 0x2bc]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn seed() {
    Diff::new(entry!(0x00b9_b400, noise_passes::seed(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011a_d000, 0x1000);
            let table: Vec<u8> = (0..=255u8).collect();
            e.mem.write(TABLE_011AD900, &table);
            let this = e.mem.alloc(0x2bc);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_b400, noise_passes::seed(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011a_d000, 0x1000);
            let table: Vec<u8> = (0..=255u8).collect();
            e.mem.write(TABLE_011AD900, &table);
            let this = e.mem.alloc(0x2bc);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00b9_b950, noise_passes::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011a_d000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.map(0x0e78_0000, 0x1000);
            let table: Vec<u8> = (0..=255u8).collect();
            e.mem.write(TABLE_011AD900, &table);
            e.set_global(SEED_011F9410, -1.75f32);
            let mut next = 0x0e78_0000u32;
            e.register_double(PARAM_CONSTRUCT_00B8A9E0, move |_, _| {
                next += 0x100;
                next.into_ret()
            });
            for callee in [
                SIZE_ARRAYS_00BA3F90,
                ARRAY_SET_SIZE_00A90180,
                PARAM_INIT_CONSTANT_MAP_00B8AB10,
                ARRAY_SET_AT_00BA3AA0,
                SET_EFFECT_00BA3C70,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x2bc);
            let manager = e.mem.alloc(0x10);
            let effects = e.mem.alloc(0x1d0);
            e.mem.set_u32(effects + 0x1c8, 0x0e79_0000);
            e.mem.set_u32(effects + 0x1cc, 0x0e79_0001);
            e.mem.set_u32(manager + 8, effects);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_b950, noise_passes::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011a_d000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.map(0x0e78_0000, 0x1000);
            let table: Vec<u8> = (0..=255u8).collect();
            e.mem.write(TABLE_011AD900, &table);
            e.set_global(SEED_011F9410, -1.75f32);
            let mut next = 0x0e78_0000u32;
            e.register_double(PARAM_CONSTRUCT_00B8A9E0, move |_, _| {
                next += 0x100;
                next.into_ret()
            });
            for callee in [
                SIZE_ARRAYS_00BA3F90,
                ARRAY_SET_SIZE_00A90180,
                PARAM_INIT_CONSTANT_MAP_00B8AB10,
                ARRAY_SET_AT_00BA3AA0,
                SET_EFFECT_00BA3C70,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x2bc);
            let manager = e.mem.alloc(0x10);
            let effects = e.mem.alloc(0x1d0);
            e.mem.set_u32(effects + 0x1c8, 0x0e79_0000);
            e.mem.set_u32(effects + 0x1cc, 0x0e79_0001);
            e.mem.set_u32(manager + 8, effects);

            e.mem.set_u8(this + 0x98, 0x77);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(
        0x00b9_b540,
        noise_passes::update(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _effects) = render_rig(e, 1);
        args![this, 0x11u32, 0x22u32, 0x33u32, 0x44u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_b540,
        noise_passes::update(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _) = render_rig(e, 0);
        args![this, 0u32, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_b540,
        noise_passes::update(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _) = render_rig(e, 0);
        let list = e.mem.u32(this + 0xc);
        e.mem.set_u32(list, 0x6c);
        e.map(0, 0x1000);
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable + 4, RENDER_SLOT);
        e.mem.set_u32(0, vtable);
        args![this, 0u32, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn active() {
    Diff::new(entry!(0x00b9_b7f0, noise_passes::active(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = seed_rig(e, 2.75);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_b7f0, noise_passes::active(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = seed_rig(e, 2.75);

            e.mem.set_u8(this + 0x98, 0x77);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render() {
    Diff::new(entry!(0x00b9_bac0, noise_passes::render(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            let (this,) = seed_rig(e, -1.5);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_bac0, noise_passes::render(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            let (this,) = seed_rig(e, -1.5);

            e.mem.set_u8(this + 0x98, 0x77);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00b9_b450, noise_passes::destroy(Ptr)))
        .with(check)
        .setup(move |e, _| {
            rig(e);
            for callee in [
                ARRAY_SET_AT_00BA3AA0,
                TEXTURE_DESTRUCT_00BA3A00,
                EFFECT_DESTRUCT_00BA3D30,
                MEMORY_DEALLOCATE_00AA4060,
                0x0e76_0000,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            e.put_vtable(0x0e77_0000, &[0x0e76_0000]);
            let this = e.mem.alloc(0x2bc);
            let list = e.mem.alloc(8);
            let param = e.mem.alloc(8);
            e.mem.set_u32(param, 0x0e77_0000);
            e.mem.set_u32(list + 4, param);
            e.mem.set_u32(this + 0x1c, list);
            vec![this]
        })
        .run()
        .assert_same();
}
