use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{effect_node, SHADER};

const BS_NI_NODE_CONSTRUCT: u32 = 0x00c5_f570;

const BS_NI_NODE_DESTRUCTOR: u32 = 0x00c5_faa0;

const NI_SIZED_DELETE: u32 = 0x00aa_1460;

const ORIGIN: u32 = 0x011f_426c;

const NODE_SIZE: u32 = 0xc0;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bc_2bd0, effect_node::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(BS_NI_NODE_CONSTRUCT, |_, _| Ret::default());
            e.map(ORIGIN, 0xc);
            e.mem.set_f32(ORIGIN + 4, 2.0);
            let this = e.mem.alloc(NODE_SIZE);
            e.mem.set_u8(this + 0xbc, 1);
            e.mem.set_f32(this + 0xb8, 5.0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(0x00bc_2c20, effect_node::delete(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(BS_NI_NODE_DESTRUCTOR, |_, _| Ret::default());
            e.register(NI_SIZED_DELETE, |_, _| Ret::default());
            let this = e.mem.alloc(NODE_SIZE);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2c20, effect_node::delete(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(BS_NI_NODE_DESTRUCTOR, |_, _| Ret::default());
            e.register(NI_SIZED_DELETE, |_, _| Ret::default());
            let this = e.mem.alloc(NODE_SIZE);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
}
