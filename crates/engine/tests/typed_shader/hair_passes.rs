use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{hair_passes, SHADER};

const PP_GET_RENDER_PASSES: u32 = 0x00b6_7be0;

const ADD_LOCAL_MAP_PASS_2X: u32 = 0x00bd_e170;

const CHECK_CREATE_RENDER_PASSES: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const GET_ACCUMULATOR: u32 = 0x00b4_f5c0;

const ACTIVE_LIGHT_COUNT: u32 = 0x00b7_07d0;

const FIRST_LIGHT: u32 = 0x00b7_0600;

const NEXT_LIGHT: u32 = 0x00b7_0700;

const COLOR_LUMINANCE_00B719E0: u32 = 0x00b7_19e0;

const VECTOR_LENGTH_00457990: u32 = 0x0045_7990;

const FLOAT_MAX_00404010: u32 = 0x0040_4010;

const SET_FLAG_00441130: u32 = 0x0044_1130;

const DEPTH_PASSES_WANTED_005BF7B0: u32 = 0x005b_f7b0;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const ADD_DEPTH_MAP_PASS: u32 = 0x00bd_f650;

const ADD_TEXTURE_EFFECT_PASS_1X: u32 = 0x00bd_9d00;

fn rig(e: &mut Engine, lights: u32) -> (u32, u32, u32) {
    e.map(0x011f_4000, 0x1000);
    let this = e.mem.alloc(0x100);
    let list = e.mem.alloc(0x14);
    e.mem.set_u32(this + 0x3c, list);
    let sun = e.mem.alloc(0x100);
    let sun_data = e.mem.alloc(0x100);
    e.mem.set_u32(sun + 0xf8, sun_data);
    let accumulator = e.mem.alloc(0x200);
    let holder = e.mem.alloc(0x100);
    e.mem.set_u32(holder + 0xe0, sun);
    e.mem.set_u32(accumulator + 0x194, holder);
    e.register_double(GET_ACCUMULATOR, move |_, _| accumulator.into_ret());
    e.register_double(ACTIVE_LIGHT_COUNT, move |_, _| lights.into_ret());
    e.register(CHECK_CREATE_RENDER_PASSES, |_, _| Ret::default());
    e.register(RENDER_PASS_ARRAY_ADD, |_, _| Ret::default());
    e.register(COLOR_LUMINANCE_00B719E0, |e, a| {
        f64::from(e.mem.f32(a[0])).into_ret()
    });
    e.register(VECTOR_LENGTH_00457990, |e, a| {
        f64::from(e.mem.f32(a[0])).into_ret()
    });
    e.register(FLOAT_MAX_00404010, |_, a| {
        f64::from(f32::from_bits(a[1])).into_ret()
    });
    e.register(DEPTH_PASSES_WANTED_005BF7B0, |_, _| Ret::default());
    e.register(SET_FLAG_00441130, |_, _| Ret::default());
    (this, sun, sun_data)
}

fn light(e: &mut Engine, luminance: f32, x: f32) -> u32 {
    let light = e.mem.alloc(0x100);
    let data = e.mem.alloc(0x100);
    e.mem.set_u32(light + 0xf8, data);
    e.mem.set_f32(data + 0xd4, luminance);
    e.mem.set_f32(data + 0x8c, x);
    light
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scripts::SCRIPTS)
}
#[test]
fn passes() {
    for mode in [0u32, 7, 8, 9] {
        Diff::new(
            entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        )
        .with(check)
        .setup(move |e, _| {
            let (this, _, _) = rig(e, 0);
            e.register(PP_GET_RENDER_PASSES, |_, _| 0x4321u32.into_ret());
            e.register(ADD_LOCAL_MAP_PASS_2X, |_, _| Ret::default());
            e.mem.set_u32(this + 0x40, 0x40);
            e.mem.set_u32(this + 0x44, 0x44);
            e.mem.set_u32(this + 0x48, 0x48);
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(geometry + 0xbc, 1);
            args![this, geometry, 3u32, 0x900u32, mode, 0x500u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
    Diff::new(entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            let (this, _sun, _) = rig(e, 0);
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(this + 0x24, 0x380);
            e.mem.set_u32(this + 0x38, 5);
            args![this, geometry, 2u32, 0u32, 1u32, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            let (this, _sun, _) = rig(e, 0);
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(this + 0x24, 0x380);
            e.mem.set_u32(this + 0x38, 0x102);
            args![this, geometry, 2u32, 0u32, 1u32, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            let (this, _sun, _) = rig(e, 0);
            let geometry = e.mem.alloc(0xc0);
            e.mem.set_u32(this + 0x24, 0x380);
            e.mem.set_u32(this + 0x38, 0x102);
            let counter = e.mem.alloc(4);
            e.mem.set_u16(counter, 7);
            args![this, geometry, 2u32, counter, 1u32, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let lights = c.word(0);
            let (this, _sun, sun_data) = rig(e, lights);
            let sun = [4.0, 0.5, 0.0, -0.25][c.word(1) as usize];
            e.mem.set_f32(sun_data + 0xd4, sun);
            let first = light(e, 1.0, 3.0);
            let second = if lights >= 2 { light(e, 1.0, 0.0) } else { 0 };
            let third = if lights == 3 { light(e, 0.25, 2.0) } else { 0 };
            e.register_double(FIRST_LIGHT, move |_, _| first.into_ret());
            let mut remaining = [second, third].into_iter();
            e.register_double(NEXT_LIGHT, move |_, _| remaining.next().unwrap().into_ret());
            e.register_double(SET_FLAG_00441130, move |_, a| {
                assert_eq!(a, &[this, 0x29, u32::from(third != 0)]);
                Ret::default()
            });
            let geometry = e.mem.alloc(0xc0);
            let bound = e.mem.alloc(0x10);
            e.mem.set_u32(geometry + 0x20, bound);
            args![this, geometry, 2u32, 0u32, 1u32, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            let (this, _sun, sun_data) = rig(e, 1);
            e.mem.set_f32(sun_data + 0xd4, 0.5);
            let first = light(e, 2.0, 1.0);
            e.register_double(FIRST_LIGHT, move |_, _| first.into_ret());
            e.register(NEXT_LIGHT, |_, _| Ret::default());
            e.register(ADD_TEXTURE_EFFECT_PASS_1X, |e, a| {
                assert_eq!(e.mem.u8(a[4]), 1);
                Ret::default()
            });
            e.mem.set_u32(this + 0xdc, 0x7777);
            e.mem.set_u32(this + 0x24, 0x200);
            let geometry = e.mem.alloc(0xc0);
            let counter = e.mem.alloc(4);
            args![this, geometry, 2u32, counter, 1u32, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn depth_passes() {
    Diff::new(entry!(0x00bc_3e40, hair_passes::passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            let (this, _, _) = rig(e, 0);
            let geometry = e.mem.alloc(0xc0);
            let skinned = c.word(2);
            e.mem.set_u32(geometry + 0xbc, skinned);
            let alpha = e.mem.alloc(0x1c);
            e.mem.set_u16(alpha + 0x18, (c.word(1) << 9) as u16);
            let direct = if c.word(0) == 1 { alpha } else { 0 };
            if c.word(0) == 2 {
                e.mem.set_u32(geometry + 0x9c, alpha);
            }
            e.register(DEPTH_PASSES_WANTED_005BF7B0, |_, _| 1u32.into_ret());
            e.register_double(GET_PROPERTY, move |_, _| direct.into_ret());
            let tested = u32::from(c.word(0) != 0 && c.word(1) != 0);
            e.register_double(ADD_DEPTH_MAP_PASS, move |_, a| {
                assert_eq!(
                    a,
                    &[this, geometry, skinned, (geometry & !0xff) | tested, 0x500]
                );
                Ret::default()
            });
            vec![this, geometry, 2, 0, 1, 0x500, 1]
        })
        .run()
        .assert_same();
}
