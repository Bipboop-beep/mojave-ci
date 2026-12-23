use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{lod_stream, SHADER};

const SHADER_PROPERTY_LOAD_BINARY: u32 = 0x00ba_92c0;

const SHADER_PROPERTY_STEP_00BA8AA0: u32 = 0x00ba_8aa0;

const SHADER_PROPERTY_STEP_00BA8B10: u32 = 0x00ba_8b10;

fn object_with_slot(e: &mut Engine, target: u32) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 0xc8, target);
    let object = e.mem.alloc(8);
    e.mem.set_u32(object, vtable);
    object
}

const IS_EQUAL_00C9A420: u32 = 0x00c9_a420;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::havok::HAVOK)
}
#[test]
fn load() {
    Diff::new(entry!(0x00b7_0260, lod_stream::load(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            e.register(SHADER_PROPERTY_LOAD_BINARY, |_, _| Ret::default());
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn apply() {
    Diff::new(entry!(0x00b7_0290, lod_stream::apply(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            const SLOT: u32 = 0x0100_00c8;

            e.register(SHADER_PROPERTY_STEP_00BA8AA0, |_, _| Ret::default());
            e.register(SLOT, |_, _| Ret::default());
            let this = object_with_slot(e, SLOT);
            args![this, 7u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn copy() {
    Diff::new(entry!(0x00b7_02b0, lod_stream::copy(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            const SLOT: u32 = 0x0100_00c8;

            e.register(SHADER_PROPERTY_STEP_00BA8B10, |_, _| Ret::default());
            e.register(SLOT, |_, _| Ret::default());
            let this = object_with_slot(e, SLOT);
            args![this, 7u32, 9u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn equal() {
    Diff::new(entry!(0x00b7_0270, lod_stream::equal(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(IS_EQUAL_00C9A420, |_, a| (a[1] << 8).into_ret());
            args![0x10u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_0270, lod_stream::equal(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(IS_EQUAL_00C9A420, |_, a| a[1].into_ret());
            args![0x10u32, 0x7u32].to_vec()
        })
        .run()
        .assert_same();
}
