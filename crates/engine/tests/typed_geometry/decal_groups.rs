use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{decal_groups, GEOMETRY};

fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}

const NODE_VTABLE: u32 = 0x0300_c000;
const IS_NODE: u32 = 0x00ee_f000;

fn world(e: &mut Engine, mode: u32) -> u32 {
    e.put_vtable(NODE_VTABLE, &[0, 0, 0, IS_NODE]);
    e.register(IS_NODE, |e, a| {
        u32::from(e.mem.u32(a[0] + 4) == 0).into_ret()
    });
    e.map(NAME_HOLDER, 4);
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(FIXED_STRING_FROM_TEXT, |_, _| 0x0600_0008u32.into_ret());
    e.register(BS_STRISTR, |e, a| {
        let name = String::from_utf8(e.mem.cstr(a[0])).unwrap().to_lowercase();
        let found = name.find("decalplacementvectorgroup");
        found
            .map_or(0, |i| a[0] + u32::try_from(i).unwrap())
            .into_ret()
    });
    e.register_double(BS_STRING_SET, move |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u16(a[0] + 4, if mode == 1 { 25 } else { 0xffff });
        a[0].into_ret()
    });
    e.register(STRLEN, |_, _| 25u32.into_ret());
    e.register(ATOL, |e, a| {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        text.parse::<i32>().unwrap_or(0).into_ret()
    });
    e.register(UNITIZE, |e, a| {
        let v = e.mem.f32(a[0]) * 0.5;
        e.mem.set_f32(a[0], v);
        Ret::default()
    });
    e.register(BS_STRING_RELEASE, |_, _| Ret::default());
    e.register(ADD_EXTRA_DATA, |_, _| Ret::default());

    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    for addr in [GROUPS_CONSTRUCTOR, GROUP_CONSTRUCTOR] {
        e.register(addr, |_, a| a[0].into_ret());
    }
    let groups = e.mem.alloc(0x40);
    if mode == 3 {
        e.mem.set_u16(groups + 0x10, 8);
    }
    if mode == 4 {
        e.mem.set_u32(groups + 0x14 + 2 * 4, 0x88);
    }
    if mode != 1 {
        e.mem.set_u32(NAME_HOLDER, 0x780);
    }
    e.register_double(GET_EXTRA_DATA, move |_, _| {
        if mode == 1 {
            0u32.into_ret()
        } else {
            groups.into_ret()
        }
    });
    let mut children = vec![];
    for i in 0..9 {
        let child = object(e, false, b"", &[]);
        e.mem.set_f32(child + 0x3c, 2.);
        e.mem.set_u32(child + 0x58, i + 1);
        children.push(child);
    }
    let name = if mode == 2 {
        b"DecalPlacementVectorGroup8"
    } else {
        b"DecalPlacementVectorGroup2"
    };
    let node = object(e, mode != 0, name, if mode == 6 { &[] } else { &children });
    if mode == 5 {
        object(e, true, b"root", &[0, node])
    } else {
        node
    }
}

fn object(e: &mut Engine, is_node: bool, name: &[u8], children: &[u32]) -> u32 {
    let o = e.mem.alloc(0xb0);
    e.mem.set_u32(o, NODE_VTABLE);
    e.mem.set_u32(o + 4, u32::from(!is_node));
    if !name.is_empty() {
        let text = e.mem.alloc(u32::try_from(name.len()).unwrap() + 1);
        e.mem.set_cstr(text, name);
        e.mem.set_u32(o + 8, text);
    }
    let list = e.mem.alloc(4 * u32::try_from(children.len()).unwrap() + 4);
    for (i, child) in children.iter().enumerate() {
        e.mem.set_u32(list + 4 * u32::try_from(i).unwrap(), *child);
    }
    e.mem.set_u32(o + CHILDREN, list);
    e.mem
        .set_u16(o + CHILDREN_SIZE, u16::try_from(children.len()).unwrap());
    e.mem
        .set_u16(o + CHILDREN_SET, u16::try_from(children.len()).unwrap());
    o
}

#[test]
fn collect_vectors() {
    Diff::new(entry!(0x00c6_3c10, decal_groups::collect(Ptr) -> bool))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let node = world(e, c.word(0));
            vec![node]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c6_3c30, decal_groups::collect_from(Ptr, Ptr) -> bool))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let node = world(e, c.word(0));
            vec![node, e.mem.alloc(0xb0)]
        })
        .run()
        .assert_same();
}

const ADD_EXTRA_DATA: u32 = 0x00a5_bc40;
const ATOL: u32 = 0x00ec_a6d3;
const BS_STRING_RELEASE: u32 = 0x0040_37f0;
const BS_STRING_SET: u32 = 0x0040_c0e0;
const BS_STRISTR: u32 = 0x004b_75a0;
const CHILDREN: u32 = 0xa0;
const CHILDREN_SET: u32 = 0xa8;
const CHILDREN_SIZE: u32 = 0xa6;
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const GROUPS_CONSTRUCTOR: u32 = 0x00c6_3ab0;
const GROUP_CONSTRUCTOR: u32 = 0x00c6_4640;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const NAME_HOLDER: u32 = 0x0120_43d0;
const NI_NEW: u32 = 0x00aa_13e0;
const STRLEN: u32 = 0x00ec_6130;
const UNITIZE: u32 = 0x004a_0c10;
