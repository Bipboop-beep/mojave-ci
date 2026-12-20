use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{node_factory, SHADER};

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const NODE_CONSTRUCT: u32 = 0x00bc_2bd0;

const NI_NODE_IS_EQUAL: u32 = 0x00a5_e600;

const FLOAT4_EQUAL_00A92660: u32 = 0x00a9_2660;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn create() {
    Diff::new(entry!(0x00bc_2cb0, node_factory::create() -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(NI_ALLOCATE, |_, _| Ret::default());
            e.register(NODE_CONSTRUCT, |_, _| panic!("no object"));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2cb0, node_factory::create() -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(NODE_CONSTRUCT, |_, a| Ret {
                eax: a[0] + 1,
                ..Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn equal() {
    Diff::new(entry!(0x00bc_2d20, node_factory::equal(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            const ANSWERS: u32 = 0x03f0_0000;

            e.mem.map(ANSWERS, 8);
            e.mem.set_u32(ANSWERS, 1);
            e.mem.set_u32(ANSWERS + 4, 0);
            e.register(NI_NODE_IS_EQUAL, |e, _| e.mem.u32(ANSWERS).into_ret());
            e.register(FLOAT4_EQUAL_00A92660, |e, _| {
                e.mem.u32(ANSWERS + 4).into_ret()
            });
            let a = e.mem.alloc(0xc0);
            let b = e.mem.alloc(0xc0);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2d20, node_factory::equal(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            const ANSWERS: u32 = 0x03f0_0000;

            e.mem.map(ANSWERS, 8);
            e.mem.set_u32(ANSWERS, 1);
            e.mem.set_u32(ANSWERS + 4, 0);
            e.register(NI_NODE_IS_EQUAL, |e, _| e.mem.u32(ANSWERS).into_ret());
            e.register(FLOAT4_EQUAL_00A92660, |e, _| {
                e.mem.u32(ANSWERS + 4).into_ret()
            });
            let a = e.mem.alloc(0xc0);
            let b = e.mem.alloc(0xc0);
            e.mem.set_u8(a + 0xbc, 1);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2d20, node_factory::equal(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            const ANSWERS: u32 = 0x03f0_0000;

            e.mem.map(ANSWERS, 8);
            e.mem.set_u32(ANSWERS, 1);
            e.mem.set_u32(ANSWERS + 4, 0);
            e.register(NI_NODE_IS_EQUAL, |e, _| e.mem.u32(ANSWERS).into_ret());
            e.register(FLOAT4_EQUAL_00A92660, |e, _| {
                e.mem.u32(ANSWERS + 4).into_ret()
            });
            let a = e.mem.alloc(0xc0);
            let b = e.mem.alloc(0xc0);
            e.mem.set_u8(a + 0xbc, 1);
            e.mem.set_u8(b + 0xbc, 1);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2d20, node_factory::equal(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            const ANSWERS: u32 = 0x03f0_0000;

            e.mem.map(ANSWERS, 8);
            e.mem.set_u32(ANSWERS, 1);
            e.register(NI_NODE_IS_EQUAL, |e, _| e.mem.u32(ANSWERS).into_ret());
            e.register(FLOAT4_EQUAL_00A92660, |e, _| {
                e.mem.u32(ANSWERS + 4).into_ret()
            });
            let a = e.mem.alloc(0xc0);
            let b = e.mem.alloc(0xc0);
            e.mem.set_u8(a + 0xbc, 1);
            e.mem.set_u8(b + 0xbc, 1);
            e.mem.set_u32(ANSWERS + 4, 1);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2d20, node_factory::equal(Ptr, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            const ANSWERS: u32 = 0x03f0_0000;

            e.mem.map(ANSWERS, 8);
            e.register(NI_NODE_IS_EQUAL, |e, _| e.mem.u32(ANSWERS).into_ret());
            e.register(FLOAT4_EQUAL_00A92660, |e, _| {
                e.mem.u32(ANSWERS + 4).into_ret()
            });
            let a = e.mem.alloc(0xc0);
            let b = e.mem.alloc(0xc0);
            e.mem.set_u8(a + 0xbc, 1);
            e.mem.set_u8(b + 0xbc, 1);
            e.mem.set_u32(ANSWERS + 4, 1);
            e.mem.set_u32(ANSWERS, 0);
            args![a, b].to_vec()
        })
        .run()
        .assert_same();
}
