use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{ordered, GEOMETRY};

fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::collision::COLLISION)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::scene::SCENE)
}

fn world(e: &mut Engine, mode: u32) -> u32 {
    let node = e.mem.alloc(0xc0);
    for i in 0..3 {
        e.mem.set_u32(node + 0xac + 4 * i, 0x3f80_0000 + i);
    }
    e.mem.set_u32(
        node + 0xb8,
        if mode == 2 { 0x7f80_0001 } else { 0x40a0_0000 },
    );
    e.mem.set_f32(node + 0x98, 1.5);
    e.mem.set_u8(node + 0xbc, u8::from(mode >= 2));
    if mode == 1 {
        e.mem.set_u32(node + 0x20, node + 0xac);
    }
    for addr in [
        NODE_LOAD_BINARY,
        SPHERE_LOAD_BINARY,
        NODE_SAVE_BINARY,
        SPHERE_SAVE_BINARY,
        NODE_ON_VISIBLE,
        START_GROUPING_ALPHAS,
        STOP_GROUPING_ALPHAS,
        NODE_COPY_MEMBERS_00C5FB60,
        NODE_GET_VIEWER_STRINGS,
        STRINGS_SET_SIZE,
        STRINGS_SET_AT,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(TRANSFORM_POINT_00524C40, |e, a| {
        for i in 0..3 {
            let x = e.mem.u32(a[2] + 4 * i);
            e.mem.set_u32(a[1] + 4 * i, x + 1);
        }
        a[1].into_ret()
    });
    e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(ORDERED_NODE_CONSTRUCTOR_00BC2BD0, |_, a| a[0].into_ret());
    node
}
fn stream(e: &mut Engine, version: u32) -> u32 {
    let stream = e.mem.alloc(0x254);
    let file = e.mem.alloc(16);
    e.mem.set_u32(stream + 4, version);
    e.mem.set_u32(file + 4, u32::MAX);
    for off in [0x24c, 0x250] {
        e.mem.set_u32(stream + off, file);
    }
    e.mem.set_u32(file + 8, 0xee1200);
    e.mem.set_u32(file + 12, 0xee1210);
    e.register(0xee1200, |e, a| {
        e.mem.set_u8(a[1], 0x80);
        1u32.into_ret()
    });
    e.register(0xee1210, |e, a| u32::from(e.mem.u8(a[1])).into_ret());
    stream
}

#[test]
fn sorting_bound() {
    Diff::new(entry!(0x00bc_2c50, ordered::copy_members(Ptr, u32, u32)))
        .goes_by_address(&[0x00bc_2bd0, 0x00b6_3090, 0x00b6_3500])
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let node = world(e, c.word(0));
            vec![node, e.mem.alloc(0xc0), 0x54]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00bc_2e00, ordered::clone_node(Ptr, u32) -> u32))
        .goes_by_address(&[0x00bc_2bd0, 0x00b6_3090, 0x00b6_3500])
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let node = world(e, c.word(0));
            vec![node, 0x78]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00bc_2d70, ordered::on_visible(Ptr, u32)))
        .goes_by_address(&[0x00bc_2bd0, 0x00b6_3090, 0x00b6_3500])
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let node = world(e, c.word(0));
            let culler = e.mem.alloc(0xc8);
            e.mem.set_u32(culler + 0xc4, 0x448);
            vec![node, culler]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00bc_2f30, ordered::viewer_strings(Ptr, u32)))
        .goes_by_address(&[0x00bc_2bd0, 0x00b6_3090, 0x00b6_3500])
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let node = world(e, c.word(0));
            e.map(CLASS_RTTI_01201F84, 4);
            e.mem.set_u32(CLASS_RTTI_01201F84, 0xf098);
            for addr in [VIEWER_STRING, VIEWER_STRING_FLAG, BOUND_GET_VIEWER_STRING] {
                e.register(addr, |_, a| a[0].into_ret());
            }
            let list = e.mem.alloc(16);
            e.mem.set_u16(list + 8, u16::from(c.word(0) > 0));
            e.mem.set_u16(list + 14, 4);
            vec![node, list]
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
}

#[test]
fn versioned_flag() {
    Diff::new(entry!(0x00bc_2e80, ordered::load_binary(Ptr, Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0x17, 0x18])])
        .setup(|e, c| vec![world(e, 3), stream(e, c.word(0))])
        .run()
        .assert_same();

    Diff::new(entry!(0x00bc_2ee0, ordered::save_binary(Ptr, u32)))
        .with(check)
        .inputs(&[Input::Of(&[0x17, 0x18])])
        .setup(|e, c| vec![world(e, 3), stream(e, c.word(0))])
        .run()
        .assert_same();
}

const BOUND_GET_VIEWER_STRING: u32 = 0x00a7_fb20;
const CLASS_RTTI_01201F84: u32 = 0x0120_1f84;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NODE_COPY_MEMBERS_00C5FB60: u32 = 0x00c5_fb60;
const NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;
const NODE_LOAD_BINARY: u32 = 0x00a5_dd40;
const NODE_ON_VISIBLE: u32 = 0x00a5_dbe0;
const NODE_SAVE_BINARY: u32 = 0x00a5_e880;
const ORDERED_NODE_CONSTRUCTOR_00BC2BD0: u32 = 0x00bc_2bd0;
const SPHERE_LOAD_BINARY: u32 = 0x00a6_9ac0;
const SPHERE_SAVE_BINARY: u32 = 0x00eb_5410;
const START_GROUPING_ALPHAS: u32 = 0x00b6_3500;
const STOP_GROUPING_ALPHAS: u32 = 0x00b6_3090;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const TRANSFORM_POINT_00524C40: u32 = 0x0052_4c40;
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_FLAG: u32 = 0x00a7_d370;
