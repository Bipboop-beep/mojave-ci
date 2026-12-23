use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{displacement_pass, SHADER};

const TEXTURE_BORROW: u32 = 0x00ba_3840;

const TEXTURE_GET_RENDERED: u32 = 0x00ba_3770;

const TEXTURE_SET: u32 = 0x00ba_37a0;

const TEXTURE_ASSIGN: u32 = 0x00ba_3940;

const TEXTURE_GET: u32 = 0x00ba_3780;

const TEXTURE_RETURN_RENDERED: u32 = 0x00ba_39a0;

const TEXTURE_DESTRUCTOR: u32 = 0x00ba_3a00;

const EFFECT_SET_TEXTURE: u32 = 0x00ba_3cb0;

const SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;

const SET_CONSTANT_00B8A760: u32 = 0x00b8_a760;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const RENDERED_TEXTURE_GET_TEXTURE: u32 = 0x004b_c320;

const TEXTURE_COPY_00B6B380: u32 = 0x00b6_b380;

const VECTOR2_004E7560: u32 = 0x004e_7560;

const IMAGE_SPACE_RENDER_EFFECT: u32 = 0x00b9_7550;

const TIME_STEP_010313D4: u32 = 0x0103_13d4;

const TIME_ADD_011F9410: u32 = 0x011f_9410;

const FIRST_FRAME_011FFFEC: u32 = 0x011f_ffec;

const DISPLACE_011FFFED: u32 = 0x011f_ffed;

const POINTS_011ADA00: u32 = 0x011a_da00;

const OLD_POINTS_011ADA10: u32 = 0x011a_da10;

fn rig(e: &mut Engine) -> u32 {
    for page in [
        0x0103_1000u32,
        0x011f_9000,
        0x011f_f000,
        0x0120_0000,
        0x011a_d000,
        0x0105_4000,
        0x0101_3000,
        0x0109_b000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(TIME_STEP_010313D4, 0.25);
    e.mem.set_f32(TIME_ADD_011F9410, 0.5);
    for addr in [
        TEXTURE_BORROW,
        TEXTURE_SET,
        TEXTURE_ASSIGN,
        TEXTURE_RETURN_RENDERED,
        TEXTURE_DESTRUCTOR,
        EFFECT_SET_TEXTURE,
        SET_PIXEL_CONSTANT,
        SET_CONSTANT_00B8A760,
        TEXTURE_COPY_00B6B380,
        IMAGE_SPACE_RENDER_EFFECT,
        RENDERED_TEXTURE_GET_TEXTURE,
        VECTOR2_004E7560,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(TEXTURE_GET_RENDERED, |_, a| (a[0] | 1).into_ret());
    e.register(TEXTURE_GET, |_, _| 1u32.into_ret());
    e.register(NI_ALLOCATE, |e, a| match a[0] {
        0x40 => Ret::default(),
        0x70 | 0xc4 => e.mem.alloc(a[0]).into_ret(),
        size => panic!("unexpected allocation {size:#x}"),
    });
    e.register(0x00a8_81e0, |_, a| a[0].into_ret());
    e.register(0x00a8_7810, |e, a| {
        e.mem.set_u32(a[0] + 0xb8, a[1]);
        a[0].into_ret()
    });
    e.register(0x0066_b0d0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    for addr in [
        0x00a8_7ae0,
        0x00a8_8020,
        0x00a8_7900,
        0x00a8_8130,
        0x00a5_a040,
        0x00a5_9c60,
        0x00a5_b950,
        0x00fd_f1c0,
        0x00fd_f1c4,
    ] {
        e.register(addr, |_, _| 1u32.into_ret());
    }
    e.register(0x00a5_b690, |e, _| (e.mem.alloc(0x10) + 8).into_ret());
    e.mem.set_f32(0x0105_42a4, 0.75);
    e.mem.set_f32(0x0101_3ea4, -0.25);
    e.register(0x0f00_0004, |_, _| Ret::default());
    e.put_vtable(0x0f00_8000, &[0, 0x0f00_0004]);
    let this = e.mem.alloc(0x70);
    let effects = e.mem.alloc(0x14);
    let params = e.mem.alloc(0x14);
    for k in 0..5u32 {
        let effect = e.mem.alloc(0x80);
        e.mem.set_u32(effect, 0x0f00_8000);
        e.mem.set_u32(effects + 4 * k, effect);
        e.mem.set_u32(params + 4 * k, 0x9000 + k);
    }
    let textures = e.mem.alloc(8);
    e.mem.set_u32(textures + 4, 0x7100);
    e.mem.set_u32(this + 0xc, effects);
    e.mem.set_u32(this + 0x1c, params);
    e.mem.set_u32(this + 0x2c, textures);
    this
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn render() {
    Diff::new(entry!(
        0x00ba_0900,
        displacement_pass::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let this = rig(e);
        e.mem.set_f32(this + 0x5c, 1.0);
        e.mem.set_f32(this + 0x68, 2.0);
        e.mem.set_f32(this + 0x60, 0.5);
        args![this, 0x60u32, 0x61u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_0900,
        displacement_pass::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let this = rig(e);
        e.mem.set_u8(FIRST_FRAME_011FFFEC, 1);
        e.mem.set_u8(DISPLACE_011FFFED, 1);
        e.mem
            .set_f32(this + 0x60, [1.0, 0.5, 0.25][c.word(0) as usize]);
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x58, 0x5858);
        }
        let points = e.mem.alloc(8);
        e.mem.set_f32(points, 3.0);
        e.mem.set_f32(points + 4, 5.0);
        let old = e.mem.alloc(8);
        e.mem.set_f32(old, 2.0);
        e.mem.set_f32(old + 4, 3.0);
        e.mem.set_u32(POINTS_011ADA00, 0x0f00_9000);
        e.mem.set_u32(POINTS_011ADA00 + 4, points);
        e.mem.set_u32(POINTS_011ADA00 + 8, 1);
        e.mem.set_u32(OLD_POINTS_011ADA10, 0x0f00_9000);
        e.mem.set_u32(OLD_POINTS_011ADA10 + 4, old);
        e.put_vtable(0x0f00_9000, &[0, 0, 0x0f00_9008]);
        e.register(0x0f00_9008, |_, _| Ret::default());
        e.mem.set_f32(this + 0x5c, 0.5);
        args![this, 0x60u32, 0x61u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
