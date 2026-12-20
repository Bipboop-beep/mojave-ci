use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{culling_node, SHADER};

const VALUE_FOR_B4_01016410: u32 = 0x0101_6410;

const VALUE_FOR_B0_010BA600: u32 = 0x010b_a600;

const PENDING_FLAG_01201F70: u32 = 0x0120_1f70;

const PENDING_CALL_B4E380: u32 = 0x00b4_e380;

const PENDING_CALL_B6C130: u32 = 0x00b6_c130;

const NI_NODE_DESTROY: u32 = 0x00a5_e930;

const NI_FREE_SIZED: u32 = 0x00aa_1460;

const NI_NODE_ON_VISIBLE: u32 = 0x00a5_dbe0;

const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;

const NI_NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const NI_NODE_COPY_MEMBERS: u32 = 0x00a5_dc80;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn flush() {
    Diff::new(entry!(0x00bc_2960, culling_node::flush()))
        .with(check)
        .setup(|e, _| {
            e.map(0x0120_1000, 0x1000);
            e.register(PENDING_CALL_B4E380, |_, _| Ret::default());
            e.register(PENDING_CALL_B6C130, |_, _| Ret::default());
            e.set_global(PENDING_FLAG_01201F70, 1u8);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(0x00bc_29e0, culling_node::delete(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.map(0x0101_6000, 0x1000);
            e.map(0x010b_a000, 0x1000);
            e.set_global(VALUE_FOR_B4_01016410, 0x7f80_0001u32);
            e.set_global(VALUE_FOR_B0_010BA600, 2.5f32);
            e.register(NI_NODE_DESTROY, |_, _| Ret::default());
            e.register(NI_FREE_SIZED, |_, _| Ret::default());
            let this = e.mem.alloc(0xb8);
            e.mem.set_u16(this + 0xac, 0xffff);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_29e0, culling_node::delete(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.map(0x0101_6000, 0x1000);
            e.map(0x010b_a000, 0x1000);
            e.set_global(VALUE_FOR_B4_01016410, 0x7f80_0001u32);
            e.set_global(VALUE_FOR_B0_010BA600, 2.5f32);
            e.register(NI_NODE_DESTROY, |_, _| Ret::default());
            e.register(NI_FREE_SIZED, |_, _| Ret::default());
            let this = e.mem.alloc(0xb8);
            e.mem.set_u16(this + 0xac, 0xffff);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn cull() {
    Diff::new(entry!(0x00bc_2ae0, culling_node::cull(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let culler = e.mem.alloc(0xc8);
            let state = e.mem.alloc(0x88);
            e.mem.set_u32(culler + 0xc4, state);
            e.register_double(NI_NODE_ON_VISIBLE, move |e, _| {
                assert_eq!(e.mem.u8(state + 0x84), 0);
                assert_eq!(e.mem.u32(state + 0x34), 2);
                Ret::default()
            });
            args![0x900u32, culler].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2ae0, culling_node::cull(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let culler = e.mem.alloc(0xc8);
            let state = e.mem.alloc(0x88);
            e.register_double(NI_NODE_ON_VISIBLE, move |e, _| {
                assert_eq!(e.mem.u8(state + 0x84), 0);
                assert_eq!(e.mem.u32(state + 0x34), 2);
                Ret::default()
            });
            e.mem.set_u32(culler + 0xc4, 0);
            e.register(NI_NODE_ON_VISIBLE, |_, _| Ret::default());
            args![0x900u32, culler].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bc_2980, culling_node::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.map(0x0101_6000, 0x1000);
            e.map(0x010b_a000, 0x1000);
            e.set_global(VALUE_FOR_B4_01016410, 100.0f32);
            e.set_global(VALUE_FOR_B0_010BA600, 0x7f80_0003u32);
            e.register(NI_NODE_CONSTRUCT, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xb8);
            e.mem.set_u8(this + 0xac, 0xff);
            e.mem.set_u8(this + 0xad, 0xff);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(0x00bc_29c0, culling_node::viewer_strings(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.register(NI_NODE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clone_node() {
    Diff::new(entry!(0x00bc_2a30, culling_node::clone_node(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(NI_NODE_CONSTRUCT, |_, _| Ret::default());
            e.register(NI_NODE_COPY_MEMBERS, |_, _| Ret::default());
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            e.mem.map(VALUE_FOR_B4_01016410, 4);
            e.mem.set_f32(VALUE_FOR_B4_01016410, 100.0);
            e.mem.map(VALUE_FOR_B0_010BA600, 4);
            e.mem.set_u32(VALUE_FOR_B0_010BA600, 0x7f80_0001);
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2a30, culling_node::clone_node(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(NI_NODE_CONSTRUCT, |_, _| Ret::default());
            e.register(NI_NODE_COPY_MEMBERS, |_, _| Ret::default());
            e.mem.map(VALUE_FOR_B4_01016410, 4);
            e.mem.set_f32(VALUE_FOR_B4_01016410, 100.0);
            e.mem.map(VALUE_FOR_B0_010BA600, 4);
            e.mem.set_u32(VALUE_FOR_B0_010BA600, 0x7f80_0001);
            e.register(NI_ALLOCATE, |_, _| Ret::default());
            args![0x1000u32, 0x2000u32].to_vec()
        })
        .run()
        .assert_same();
}
