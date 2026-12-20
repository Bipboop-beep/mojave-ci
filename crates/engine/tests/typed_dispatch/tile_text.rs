use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{tile_text, DISPATCH};

use engine_typed::dispatch::widget::Tile;
use std::cell::RefCell;
use std::rc::Rc;
use tile_text::ManagerTextData;
use tile_text::TileText;
const FTOL: u32 = 0x00ec_62c0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const BS_STRING_SET: u32 = 0x0040_37f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const BS_STRING_ASSIGN: u32 = 0x0040_47f0;
const ATTACH: u32 = 0x0000_1dc0;
const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
const ZERO: u32 = 0x0101_2060;
const STRCMP: u32 = 0x00ec_6da0;
const TILE_INIT: u32 = 0x009f_f600;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_SET_NEEDS_UPDATE: u32 = 0x00a0_74d0;
const TILE_GET_PARENT_MODEL: u32 = 0x00a0_89c0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_GET_STRING: u32 = 0x00a0_11f0;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_EXTRA_CONSTRUCTOR: u32 = 0x00a1_f610;
const FONT_CREATE_TEXT: u32 = 0x00a1_2880;
const FONT_MANAGER_CREATE_TEXT: u32 = 0x00a1_8f00;
const FONT_MANAGER: u32 = 0x011f_33f8;
const BS_STRING_CONSTRUCT: u32 = 0x0040_c0e0;
const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const NI_OBJECT_NET_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const INTERFACE_GET_INTERFACE_ROOT: u32 = 0x0070_6d30;
const INTERFACE_GET_SCREEN_WIDTH: u32 = 0x0070_6e00;
const INTERFACE_SET_NEED_TO_UPDATE: u32 = 0x0070_7930;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const FULL: u32 = 0x0102_3cd8;
const ALPHA_SCALE: u32 = 0x0101_e568;
const DEPTH_STEP: u32 = 0x0106_f290;
const NODE_VTABLE: u32 = 0x0003_0000;

fn check(diff: Diff) -> Diff {
    diff.control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}

#[test]
fn init() {
    Diff::new(entry!(
        0x00a2_1a10,
        tile_text::init(Ptr<TileText>, Ptr<Tile>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        quiet(
            e,
            &[
                TILE_INIT,
                TILE_SET_FLOAT,
                TILE_SET_STRING,
                TILE_SET_NEEDS_UPDATE,
            ],
        );
        e.map(FULL, 4);
        e.set_global(FULL, 255.0f32);

        args![0x5000u32, 1u32, 2u32, 3u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn make_node() {
    Diff::new(entry!(
        0x00a2_1af0,
        tile_text::make_node(Ptr<TileText>) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _) = make_node_engine(e, 0.0, false, 5.0);

        args![this].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_1af0,
        tile_text::make_node(Ptr<TileText>) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _) = make_node_engine(e, 0.0, false, 2.0);
        let raised = Rc::new(RefCell::new(0.0f32));
        let seen = raised.clone();
        e.register_double(FONT_CREATE_TEXT, move |e, a| {
            *seen.borrow_mut() = e.mem.f32(e.mem.u32(a[0] + 0x38));

            e.mem.set_i32(a[2], 400);
            e.mem.set_i32(a[3], 30);
            let shape = e.mem.alloc(0x70);
            e.mem.set_f32(shape + 0x58, 1.5);
            let icons = e.mem.alloc(0x70);
            e.mem.set_u32(a[9], shape);
            e.mem.set_u32(a[10], icons);
            Ret::default()
        });

        args![this].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_1af0,
        tile_text::make_node(Ptr<TileText>) -> Ptr
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        use engine_core::extend::{Owner, SiteSlot};
        const AT: SiteSlot = SiteSlot::new(Owner::Uio, tile_text::UIO_TEXT_SCALE_SITE);
        let (this, _) = make_node_engine(e, 0.0, false, 2.0);
        e.register_double(FONT_CREATE_TEXT, |e, a| {
            let shape = e.mem.alloc(0x70);
            e.mem.set_u32(a[9], shape);
            Ret::default()
        });
        e.on_site(AT, |e, a| {
            e.mem.set_i32(a[3], 256);
            e.call(
                FONT_CREATE_TEXT,
                &args![a[1], a[2], a[3], a[4], 0u32, a[5], a[6], 10u32, a[7], a[8], a[9]],
            );
            Some(1)
        });
        e.set_uio(c.word(0) != 0);
        args![this].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_1af0,
        tile_text::make_node(Ptr<TileText>) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _) = make_node_engine(e, 1.0, false, 2.0);
        e.register(FONT_MANAGER_CREATE_TEXT, |e, a| {
            let block = Ptr::<ManagerTextData>::new(a[3]);
            assert_eq!(e.get(block, ManagerTextData::iDefaultFont), 1);
            assert_eq!(e.get(block, ManagerTextData::iJustification), 2);
            assert_eq!(e.get(block, ManagerTextData::iWidth), 1280);
            assert_eq!(e.get(block, ManagerTextData::iHeight), 50);
            assert_eq!(e.get(block, ManagerTextData::iPageNum), 1);
            assert_eq!(e.get(block, ManagerTextData::iLines), 0x7fff_ffff);
            assert_eq!(e.get(block, ManagerTextData::cLineSep), 10);
            assert_eq!(e.get(block, ManagerTextData::bIsHypertext), 1);
            assert_eq!(e.mem.f32(a[3] + 0x14), 0.5);
            e.set(block, ManagerTextData::iWidth, 640);
            e.set(block, ManagerTextData::iHeight, 90);
            e.set(block, ManagerTextData::iNumPages, 3);
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });

        args![this].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_1af0,
        tile_text::make_node(Ptr<TileText>) -> Ptr
    ))
    .with(check)
    .setup(|e, _| {
        let (this, _) = make_node_engine(e, 0.0, true, 2.0);
        e.register(FONT_MANAGER_CREATE_TEXT, |_, _| Ret::default());

        args![this].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn post_parse() {
    Diff::new(entry!(
        0x00a2_25b0,
        tile_text::post_parse(Ptr<TileText>, i32, f32, Ptr) -> Ptr<TileText>
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0xfc4, 0xfb7, 0xfa1]),
        Input::Of(&[0x4000_0000, 0x3f80_0000, 0x7fc0_0000]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        quiet(e, &[TILE_ADD_NEEDS_UPDATE]);
        let strings = Rc::new(RefCell::new(0u32));
        let current = strings.clone();
        e.register_double(TILE_GET_STRING, move |_, _| Ret {
            eax: *current.borrow(),
            ..Ret::default()
        });
        e.register(STRCMP, |e, a| Ret {
            eax: (e.mem.cstr(a[0]) != e.mem.cstr(a[1])) as u32,
            ..Ret::default()
        });
        e.register(TILE_GET_FLOAT, |_, _| Ret {
            st0: 2.0,
            ..Ret::default()
        });
        let (a, b) = (e.mem.alloc(4), e.mem.alloc(4));
        e.mem.set_cstr(a, b"x");
        e.mem.set_cstr(b, b"y");
        let this = 0x5000u32;
        let previous = if c.word(2) == 0 { a } else { b };
        if c.word(3) != 0 {
            *strings.borrow_mut() = a;
        }
        let trait_id = c.word(0);
        let value = f32::from_bits(c.word(1));
        args![this, trait_id, value, previous].to_vec()
    })
    .run()
    .assert_same();
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register(address, |_, _| Ret::default());
    }
}
fn traits(id: u32, html: f64, font: f64) -> f64 {
    match id {
        0xfa1 => 10.0,
        0xfa2 => 20.0,
        0xfba => 0.0,
        0xfbb => 50.0,
        0xfbc => 0.0,
        0xff7 => 3.0,
        0xfb7 => 2.0,
        0xfb9 => font,
        0xfbd => 1.0,
        0xfbe => html,
        0xfa9 => 127.5,
        0xff5 => 255.0,
        0xfad => 5.0,
        _ => panic!("trait {id:x}"),
    }
}
fn make_node_engine(e: &mut Engine, html: f64, new_fonts: bool, font: f64) -> (Ptr<TileText>, u32) {
    for (address, value) in [(ZERO, 0.0f64), (ALPHA_SCALE, 255.0), (DEPTH_STEP, -0.008)] {
        e.map(address, 8);
        e.set_global(address, value);
    }
    e.map(0x0109_5260, 12);
    e.map(FONT_MANAGER, 4);
    let manager = e.mem.alloc(0x24);
    e.set_global(FONT_MANAGER, manager);
    e.mem.set_u8(manager + 0x20, new_fonts as u8);
    let font_object = e.mem.alloc(0x54);
    let data = e.mem.alloc(0x10);
    e.mem.set_f32(data, 12.0);
    e.mem.set_u32(font_object + 0x38, data);
    e.mem.set_u32(manager + 4, font_object);
    e.register_double(TILE_GET_FLOAT, move |_, a| Ret {
        st0: traits(a[1], html, font),
        ..Ret::default()
    });
    e.register(FTOL, |_, a| Ret {
        eax: u32::from_ne_bytes(engine_core::x87::fistp_chop(f64::take(a, &mut 0)).to_ne_bytes()),
        ..Ret::default()
    });
    e.register(INTERFACE_GET_SCREEN_WIDTH, |_, _| Ret {
        st0: 1280.0,
        ..Ret::default()
    });
    e.register(NI_NEW, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register(NI_NODE_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], NODE_VTABLE);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(TILE_GET_STRING, |_, _| Ret {
        eax: 0x0000_6000,
        ..Ret::default()
    });
    e.map(0x0000_6000, 8);
    e.mem.set_cstr(0x0000_6000, b"Hello");
    e.register(TILE_IS_TRUE, |_, a| Ret {
        eax: (a[1] == 0xfa3) as u32,
        ..Ret::default()
    });
    e.register(TILE_GET_PARENT_MODEL, |_, _| Ret::default());
    e.register(INTERFACE_GET_INTERFACE_ROOT, |_, _| Ret {
        eax: 0x0004_0000,
        ..Ret::default()
    });
    e.register(TILE_EXTRA_CONSTRUCTOR, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    quiet(
        e,
        &[
            ATTACH,
            BS_STRING_CONSTRUCT,
            BS_STRING_SET,
            BS_STRING_ASSIGN,
            TILE_SET_FLOAT,
            TILE_ADD_NEEDS_UPDATE,
            NI_AV_OBJECT_UPDATE_PROPERTIES,
            INTERFACE_SET_NEED_TO_UPDATE,
            NI_OBJECT_NET_ADD_EXTRA_DATA,
        ],
    );
    let mut slots = vec![0u32; 0x38];
    slots[(NODE_ATTACH_CHILD_SLOT / 4) as usize] = ATTACH;
    e.put_vtable(NODE_VTABLE, &slots);
    e.map(0x0004_0000, 4);
    e.mem.set_u32(0x0004_0000, NODE_VTABLE);
    let this = e.new_object::<TileText>();
    (this, data)
}
