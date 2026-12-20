use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{lighting_slots, SHADER};

const ACCUMULATOR_DESTRUCTOR: u32 = 0x00b6_56e0;

const DEALLOCATE_SIZED: u32 = 0x00aa_1460;

const ACCUMULATOR_PASS_00B65AE0: u32 = 0x00b6_5ae0;

const ACCUMULATOR_PASS_00B65C60: u32 = 0x00b6_5c60;

const HELPER_00B702B0: u32 = 0x00b7_02b0;

const HELPER_00B70290: u32 = 0x00b7_0290;

fn quiet(e: &mut Engine, addr: u32) {
    e.register(addr, |_, _| Ret::default());
}

fn object_with_slot_d0(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0xd4);
    e.mem.set_u32(vtable + 0xd0, 0x0066_00d0);
    quiet(e, 0x0066_00d0);
    let this = e.mem.alloc(4);
    e.mem.set_u32(this, vtable);
    this
}

const IS_EQUAL_00B70270: u32 = 0x00b7_0270;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn delete_accumulator() {
    Diff::new(entry!(0x00b6_64f0, lighting_slots::delete_accumulator(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            quiet(e, ACCUMULATOR_DESTRUCTOR);
            quiet(e, DEALLOCATE_SIZED);
            [0x5000, 3].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_64f0, lighting_slots::delete_accumulator(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            quiet(e, ACCUMULATOR_DESTRUCTOR);
            quiet(e, DEALLOCATE_SIZED);
            [0x5000, 0x102].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn draw_default() {
    Diff::new(entry!(0x00b6_65a0, lighting_slots::draw_default(u32)))
        .with(check)
        .setup(|e, _| {
            quiet(e, ACCUMULATOR_PASS_00B65AE0);
            quiet(e, ACCUMULATOR_PASS_00B65C60);
            [0x1234].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn copy_and_apply() {
    Diff::new(entry!(
        0x00b6_65d0,
        lighting_slots::copy_and_apply(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        quiet(e, HELPER_00B702B0);
        let this = object_with_slot_d0(e);
        [this, 5, 6].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn load() {
    Diff::new(entry!(0x00b6_6600, lighting_slots::load(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            quiet(e, HELPER_00B70290);
            let this = object_with_slot_d0(e);
            [this, 9].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_channels() {
    Diff::new(entry!(
        0x00b6_6640,
        lighting_slots::set_channels(Ptr, u8, u8, u8, u8, u8, u8, u8, u8, u8, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let this = e.mem.alloc(0xc8);
        let target = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc4, target);
        let args = [this, 1, 2, 3, 4, 5, 6, 7, 8, 0x109, 0xdead];
        args.to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_6640,
        lighting_slots::set_channels(Ptr, u8, u8, u8, u8, u8, u8, u8, u8, u8, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let this = e.mem.alloc(0xc8);
        let target = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc4, target);
        let args = [this, 1, 2, 3, 4, 5, 6, 7, 8, 0x109, 0xdead];
        e.mem.set_u16(this + 0xa8, 9);
        args.to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn equal() {
    Diff::new(entry!(0x00b6_65c0, lighting_slots::equal(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(IS_EQUAL_00B70270, |_, _| 1u32.into_ret());
            args![0x10u32, 0x20u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset_texture() {
    Diff::new(entry!(0x00b6_6620, lighting_slots::reset_texture(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0xe0);
            args![this, 3u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_6620, lighting_slots::reset_texture(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0xe0);
            args![this, 4u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn visit_textures() {
    Diff::new(entry!(
        0x00b6_66d0,
        lighting_slots::visit_textures(Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.put_vtable(0x0f00_1000, &[0; 0x25]);
        e.mem.set_u32(0x0f00_1090, 0x0f00_0090);
        e.register(0x0f00_0090, |_, _| Ret::default());
        let target = e.mem.alloc(4);
        e.mem.set_u32(target, 0x0f00_1000);
        let this = e.mem.alloc(0xc4);
        for i in 0..6 {
            e.mem.set_u32(this + 0xac + 4 * i, 0x100 + i);
        }
        args![this, target].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn set_strength() {
    Diff::new(entry!(0x00b6_6700, lighting_slots::set_strength(Ptr, f32)))
        .with(check)
        .inputs(&[Input::Of(&[
            0xbf00_0000,
            0x8000_0000,
            0,
            0x3e80_0000,
            0x3f80_0000,
            0x40e0_0000,
            0x7f80_0001,
        ])])
        .setup(|e, c| {
            e.map(0x0101_2000, 0x1000);
            vec![e.mem.alloc(0xe4), c.word(0)]
        })
        .run()
        .assert_same();
}
