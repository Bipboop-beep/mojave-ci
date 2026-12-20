use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::dispatch::{tile_rect, DISPATCH};

use engine_typed::dispatch::widget::Tile;
use std::cell::RefCell;
use std::rc::Rc;
use tile_rect::TileExtra;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const NI_OBJECT_NET_SET_NAME: u32 = 0x00a5_b950;
const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const ATTACH: u32 = 0x0000_1dc0;
const TILE_INIT: u32 = 0x009f_f600;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_NEEDS_UPDATE: u32 = 0x00a0_74d0;
const TILE_GET_PARENT_MODEL: u32 = 0x00a0_89c0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_FINAL_POST_PARSE: u32 = 0x00a0_37e0;
const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const INTERFACE_GET_INTERFACE_ROOT: u32 = 0x0070_6d30;
const INTERFACE_SET_NEED_TO_UPDATE: u32 = 0x0070_7930;
const NI_OBJECT_NET_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const NI_EXTRA_DATA_CONSTRUCTOR: u32 = 0x00a7_b2e0;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;

pub(super) fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}

#[test]
fn init() {
    Diff::new(entry!(
        0x00a1_f370,
        tile_rect::init(Ptr<Tile>, Ptr<Tile>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        quiet(e, &[TILE_INIT, TILE_SET_FLOAT, TILE_SET_NEEDS_UPDATE]);

        args![0x5000u32, 0x6000u32, 0x7000u32, 9u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn make_node() {
    Diff::new(entry!(0x00a1_f3b0, tile_rect::make_node(Ptr<Tile>) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let this = make_node_engine(e, false, 0, true);

            args![this].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a1_f3b0, tile_rect::make_node(Ptr<Tile>) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let this = make_node_engine(e, true, 0x0004_1000, false);

            args![this].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a1_f3b0, tile_rect::make_node(Ptr<Tile>) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let this = make_node_engine(e, true, 0x0004_1000, false);
            e.register(NI_NEW, |_, _| Ret::default());

            e.map(0, 0x40);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn extra() {
    Diff::new(entry!(
        0x00a1_f610,
        tile_rect::extra(Ptr<TileExtra>, Ptr<Tile>, Ptr) -> Ptr<TileExtra>
    ))
    .with(check)
    .setup(|e, _| {
        let names = Rc::new(RefCell::new(vec![]));
        let seen = names.clone();
        e.register(NI_FIXED_STRING_CREATE, |_, _| Ret {
            eax: 0x9008,
            ..Ret::default()
        });
        e.register_double(NI_OBJECT_NET_SET_NAME, move |e, a| {
            seen.borrow_mut().push((a[0], e.mem.u32(a[1])));
            Ret::default()
        });
        e.map(NI_FIXED_STRING_EMPTY, 4);
        quiet(e, &[NI_EXTRA_DATA_CONSTRUCTOR, INTERLOCKED_DECREMENT]);
        let this = e.new_object::<TileExtra>();
        args![this, 0x5000u32, 0x6000u32].to_vec()
    })
    .run()
    .assert_same();
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register(address, |_, _| Ret::default());
    }
}
pub(super) fn make_node_engine(
    e: &mut Engine,
    visible: bool,
    parent_model: u32,
    named: bool,
) -> Ptr<Tile> {
    e.map(NI_FIXED_STRING_EMPTY, 4);
    e.set_global(NI_FIXED_STRING_EMPTY, 0x0000_7770u32);
    e.register(NI_NEW, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register(NI_NODE_CONSTRUCTOR, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TILE_GET_PARENT_MODEL, move |_, _| Ret {
        eax: parent_model,
        ..Ret::default()
    });
    e.register(INTERFACE_GET_INTERFACE_ROOT, |_, _| Ret {
        eax: 0x0004_0000,
        ..Ret::default()
    });
    e.register(NI_FIXED_STRING_CREATE, |_, _| Ret {
        eax: 0x9008,
        ..Ret::default()
    });
    e.register_double(TILE_IS_TRUE, move |_, _| Ret {
        eax: visible as u32,
        ..Ret::default()
    });
    e.register(TILE_GET_FLOAT, |_, a| Ret {
        st0: if a[1] == 0xfa1 { 12.5 } else { -3.0 },
        ..Ret::default()
    });
    quiet(
        e,
        &[
            ATTACH,
            NI_OBJECT_NET_SET_NAME,
            INTERLOCKED_DECREMENT,
            NI_AV_OBJECT_UPDATE_PROPERTIES,
            INTERFACE_SET_NEED_TO_UPDATE,
            NI_EXTRA_DATA_CONSTRUCTOR,
            NI_OBJECT_NET_ADD_EXTRA_DATA,
            TILE_FINAL_POST_PARSE,
        ],
    );

    e.put_vtable(0x0003_0000, &[0; 0x38]);
    e.mem.set_u32(0x0003_0000 + NODE_ATTACH_CHILD_SLOT, ATTACH);
    for parent in [0x0004_0000u32, 0x0004_1000] {
        e.map(parent, 4);
        e.mem.set_u32(parent, 0x0003_0000);
    }
    let this = e.new_object::<Tile>();
    if named {
        let name = e.mem.alloc(8);
        e.mem.set_cstr(name, b"rect");
        e.mem.set_u32(this.addr() + 0x20, name);
    }
    this
}
