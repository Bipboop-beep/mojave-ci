use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{pass_settings, SHADER};

const WEIGHT_2_010AE8B0: u32 = 0x010a_e8b0;

const WEIGHT_0_010AE8B8: u32 = 0x010a_e8b8;

const WEIGHT_1_010AE8C0: u32 = 0x010a_e8c0;

const MAKE_OBJECT_00E7F5D0: u32 = 0x00e7_f5d0;

const OBJECT_METHOD_00E7F430: u32 = 0x00e7_f430;

const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00ba_8e50;

const LIGHT_LIST_REMOVE_ALL: u32 = 0x00b7_1300;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::draw::DRAW)
}
#[test]
fn minimum() {
    for (a, b) in [
        (1.5, 2.5),
        (2.5, 1.5),
        (2.0, 2.0),
        (-0.0, 0.0),
        (0.0, -0.0),
        (1.0, f64::NAN),
        (f64::NAN, 3.0),
    ] {
        Diff::new(entry!(0x00b7_19c0, pass_settings::minimum(f64, f64) -> f64))
            .setup(move |_, _| args![a, b].to_vec())
            .with(check)
            .run()
            .assert_same();
    }
}
#[test]
fn intensity() {
    Diff::new(entry!(0x00b7_19e0, pass_settings::intensity(Ptr) -> f32))
        .with(check)
        .setup(|e, _| {
            e.map(0x010a_e000, 0x1000);
            e.mem.set_f64(WEIGHT_2_010AE8B0, 0.114);
            e.mem.set_f64(WEIGHT_0_010AE8B8, 0.299);
            e.mem.set_f64(WEIGHT_1_010AE8C0, 0.587);
            let colour = e.mem.alloc(12);
            e.mem.set_f32(colour, 0.4);
            e.mem.set_f32(colour + 4, 0.01);
            e.mem.set_f32(colour + 8, 0.9);
            [colour].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_render_state() {
    Diff::new(entry!(
        0x00b7_1a10,
        pass_settings::set_render_state(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(MAKE_OBJECT_00E7F5D0, |_, _| 0x4444u32.into_ret());
        e.register(OBJECT_METHOD_00E7F430, |_, _| Ret::default());
        let this = e.mem.alloc(0x34);
        [this, 7, 8, 9].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b7_1a10,
        pass_settings::set_render_state(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(MAKE_OBJECT_00E7F5D0, |_, _| 0x4444u32.into_ret());
        e.register(OBJECT_METHOD_00E7F430, |_, _| Ret::default());
        let this = e.mem.alloc(0x34);
        [this, 1, 2, 3].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn create_lighting() {
    Diff::new(entry!(0x00b7_1920, pass_settings::create_lighting() -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(ALLOCATE_00AA13E0, |e, a| {
                let block = e.mem.alloc(a[0]);
                for offset in (0..a[0]).step_by(4) {
                    e.mem.set_u32(block + offset, 0xdead_beef);
                }
                block.into_ret()
            });
            e.register(SHADER_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(LIGHT_LIST_REMOVE_ALL, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_1920, pass_settings::create_lighting() -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(SHADER_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(LIGHT_LIST_REMOVE_ALL, |_, _| Ret::default());
            e.register(ALLOCATE_00AA13E0, |_, _| 0u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
