use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{lighting_links, SHADER};

const BASE_LINK_OBJECT: u32 = 0x00b6_f460;

const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const OBJECT_COUNT: u32 = 0x011f_4400;

fn word(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn with_refcounts(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        word(v)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        word(v)
    });
}

const BASE_REGISTER_STREAMABLES: u32 = 0x00bc_3770;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
}
#[test]
fn link() {
    Diff::new(entry!(0x00b6_6780, lighting_links::link(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            const DELETE_THIS: u32 = 0x0100_0004;

            with_refcounts(e);
            e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
            e.register(DELETE_THIS, |_, _| Ret::default());
            let vtable = e.mem.alloc(8);
            e.mem.set_u32(vtable + 4, DELETE_THIS);
            let old = e.mem.alloc(8);
            e.mem.set_u32(old, vtable);
            e.mem.set_u32(old + 4, 1);
            let linked = e.mem.alloc(8);
            e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| word(linked));
            let this = e.mem.alloc(0xa8);
            e.mem.set_u32(this + 0xa4, old);
            args![this, 0x6000u32].to_vec()
        })
        .goes_by_address(&[0x00a6_3430])
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b6_6810, lighting_links::construct(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            with_refcounts(e);
            e.map(OBJECT_COUNT, 4);
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this + 0xc, 0x99);
            args![this, 0x0201u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn register_streamables() {
    Diff::new(entry!(0x00b6_67e0, lighting_links::register_streamables(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(BASE_REGISTER_STREAMABLES, |_, a| (a[1] != 0).into_ret());
            e.put_vtable(0x0f00_1000, &[0; 0x16]);
            e.mem.set_u32(0x0f00_1054, 0x0f00_0054);
            e.register(0x0f00_0054, |_, _| Ret::default());
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0f00_1000);
            let this = e.mem.alloc(0xa8);
            e.mem.set_u32(this + 0xa4, object);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_67e0, lighting_links::register_streamables(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(BASE_REGISTER_STREAMABLES, |_, a| (a[1] != 0).into_ret());
            e.put_vtable(0x0f00_1000, &[0; 0x16]);
            e.mem.set_u32(0x0f00_1054, 0x0f00_0054);
            e.register(0x0f00_0054, |_, _| Ret::default());
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0f00_1000);
            let this = e.mem.alloc(0xa8);
            e.mem.set_u32(this + 0xa4, object);
            args![this, 0x700u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_67e0, lighting_links::register_streamables(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.register(BASE_REGISTER_STREAMABLES, |_, a| (a[1] != 0).into_ret());
            e.put_vtable(0x0f00_1000, &[0; 0x16]);
            e.mem.set_u32(0x0f00_1054, 0x0f00_0054);
            e.register(0x0f00_0054, |_, _| Ret::default());
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0f00_1000);
            let this = e.mem.alloc(0xa8);
            e.mem.set_u32(this + 0xa4, 0);
            args![this, 0x700u32].to_vec()
        })
        .run()
        .assert_same();
}
