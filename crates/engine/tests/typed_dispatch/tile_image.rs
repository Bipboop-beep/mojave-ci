use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{tile_image, DISPATCH};

use engine_typed::dispatch::widget::Tile;
use std::cell::RefCell;
use std::rc::Rc;
use tile_image::TileImage;
const ALLOCATE: u32 = 0x00aa_3e40;
const STRCPY_S: u32 = 0x00ec_65a6;
const FTOL: u32 = 0x00ec_62c0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_GEOMETRY_DATA_SET_CONSISTENCY: u32 = 0x00a6_7050;
const MEMSET: u32 = 0x00ec_61c0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const BS_SCISSOR_TRI_SHAPE_CONSTRUCTOR: u32 = 0x00c5_cf30;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const NI_OBJECT_NET_SET_NAME: u32 = 0x00a5_b950;
const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const TILE_SHADER_PROPERTY_CONSTRUCTOR: u32 = 0x00bb_7c30;
const NI_AV_OBJECT_ATTACH_PROPERTY: u32 = 0x0043_9410;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const INTERFACE_ATTACH_DEFAULT_ALPHA_PROPERTY: u32 = 0x0070_6d50;
const NI_SOURCE_TEXTURE_CREATE: u32 = 0x00a5_fd70;
const BS_SHADER_MANAGER_GET_SHADER: u32 = 0x00b5_5560;
const ATTACH: u32 = 0x0000_1dc0;
const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
const MINUS_ONE: u32 = 0x0101_2054;
const STRSTR: u32 = 0x00ec_7750;
const STRCAT_S: u32 = 0x00ec_6bd2;
const TILE_INIT: u32 = 0x009f_f600;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_STRING: u32 = 0x00a0_1350;
const TILE_SET_NEEDS_UPDATE: u32 = 0x00a0_74d0;
const TILE_GET_VALUE: u32 = 0x00a0_0f30;
const TILE_GET_PARENT_MODEL: u32 = 0x00a0_89c0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_FINAL_POST_PARSE: u32 = 0x00a0_37e0;
const TILE_EXTRA_CONSTRUCTOR: u32 = 0x00a1_f610;
const NI_POINTER_ASSIGN_POINTER: u32 = 0x006e_5cc0;
const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const NI_TRI_SHAPE_CONSTRUCTOR: u32 = 0x00a7_4410;
const NI_OBJECT_NET_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const TEXTURE_PALETTE_GET_TEXTURE: u32 = 0x00a6_1b90;
const TEXTURE_PALETTE_SET_TEXTURE: u32 = 0x00a6_1c50;
const FILE_FINDER_FIND: u32 = 0x00af_e0d0;
const FILE_FINDER: u32 = 0x011f_81dc;
const INTERFACE_GET_INTERFACE_ROOT: u32 = 0x0070_6d30;
const INTERFACE_GET_SCREEN_HEIGHT: u32 = 0x0070_6df0;
const INTERFACE_GET_SCREEN_WIDTH: u32 = 0x0070_6e00;
const INTERFACE_GET_SCREEN_ASPECT_RATIO: u32 = 0x0070_6e70;
const INTERFACE_SET_NEED_TO_UPDATE: u32 = 0x0070_7930;
const ERROR: u32 = 0x0040_fbe0;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const ALLOCATION_TAG_OFFSET: u32 = 0x2b4;
const FULL: u32 = 0x0102_3cd8;
const ONE: u32 = 0x0101_2070;
const TEXTURES_FOLDER: u32 = 0x0103_3e9c;
const MISSING_TEXTURE: u32 = 0x011d_33f0;
const DELETE_THIS: u32 = 0x0000_1d04;
const NODE_VTABLE: u32 = 0x0003_0000;

fn check(diff: Diff) -> Diff {
    diff.control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&leaf::LEAVES)
}

#[test]
fn init() {
    Diff::new(entry!(
        0x00a1_f6e0,
        tile_image::init(Ptr<TileImage>, Ptr<Tile>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        quiet(
            e,
            &[
                TILE_INIT,
                TILE_SET_FLOAT,
                TILE_SET_NEEDS_UPDATE,
                NI_POINTER_ASSIGN,
            ],
        );
        e.map(FULL, 4);
        e.set_global(FULL, 255.0f32);
        let this = e.new_object::<TileImage>();
        e.set(this, TileImage::bIsScissor, true);

        args![this, 1u32, 2u32, 3u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn resolve_path() {
    Diff::new(entry!(
        0x00a1_f7d0,
        tile_image::resolve_path(Ptr, Ptr, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        path_engine(e, 0, vec![0]);
        let path = text(e, b"menus\\a.dds");
        let scale = e.mem.alloc(4);
        let buffer = e.mem.alloc(0x104);

        args![path, scale, 0u32, buffer].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_f7d0,
        tile_image::resolve_path(Ptr, Ptr, u32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        path_engine(e, 0, vec![1]);
        let path = text(e, b"a.dds");
        let scale = e.mem.alloc(4);
        let buffer = e.mem.alloc(0x104);
        args![path, scale, 0u32, buffer].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_f7d0,
        tile_image::resolve_path(Ptr, Ptr, u32, Ptr)
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        path_engine(e, 0, vec![]);
        let path = text(e, if c.word(0) == 0 { b"" } else { b" " });
        vec![path, e.mem.alloc(4), 0, e.mem.alloc(0x104)]
    })
    .run()
    .assert_same();
}

#[test]
fn register_texture() {
    Diff::new(entry!(
        0x00a1_fa20,
        tile_image::register_texture(Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        textures_engine(e, 0, 1, 0x0000_8800, 0);
        let path = text(e, b"a.dds");
        let scale = e.mem.alloc(4);
        let slot = e.mem.alloc(4);
        let tags = Rc::new(RefCell::new(vec![]));
        let seen = tags.clone();
        e.register_double(NI_SOURCE_TEXTURE_CREATE, move |e, a| {
            let tls = e.tls();
            seen.borrow_mut()
                .push((e.mem.u32(tls + ALLOCATION_TAG_OFFSET), a[1], a[2], a[3]));
            Ret {
                eax: 0x8800,
                ..Ret::default()
            }
        });

        args![path, scale, slot, 2.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_fa20,
        tile_image::register_texture(Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        textures_engine(e, 0, 1, 0, 0);
        let path = text(e, b"a.dds");
        let (scale, slot) = (e.mem.alloc(4), e.mem.alloc(4));

        args![path, scale, slot, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_fa20,
        tile_image::register_texture(Ptr, Ptr, Ptr, f32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        textures_engine(e, 0, 1, 0, 0);
        let source = object(e, 1);
        e.register(NI_POINTER_ASSIGN_POINTER, |e, a| {
            let value = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        let slot = e.mem.alloc(4);

        args![0u32, 0u32, slot, 0u32, source].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn make_node() {
    Diff::new(entry!(
        0x00a1_fd50,
        tile_image::make_node(Ptr<TileImage>) -> Ptr
    ))
    .goes_by_address(&[0x00b5_5560, 0x00bb_7c30])
    .with(check)
    .setup(|e, _| {
        let this = make_node_engine(e, true, 0x0004_1000);

        args![this].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_fd50,
        tile_image::make_node(Ptr<TileImage>) -> Ptr
    ))
    .goes_by_address(&[0x00b5_5560, 0x00bb_7c30])
    .with(check)
    .setup(|e, _| {
        let this = make_node_engine(e, false, 0);

        args![this].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn post_parse() {
    Diff::new(entry!(
        0x00a2_0580,
        tile_image::post_parse(Ptr<TileImage>, i32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0xfa1, 0xfa2, 0xfb1, 0xfb0, 0xfcc, 0xfb2]),
        Input::Of(&[0, 1, 0x10]),
        Input::Of(&[0, 0x1234]),
    ])
    .setup(|e, c| {
        quiet(e, &[TILE_ADD_NEEDS_UPDATE]);
        e.register(TILE_GET_VALUE, |e, _| Ret {
            eax: e.mem.u32(0x0000_6000),
            ..Ret::default()
        });
        e.map(0x0000_6000, 4);
        let this = e.new_object::<TileImage>();
        let trait_id = c.word(0);
        e.set(this.cast::<Tile>(), Tile::uiFlags, c.word(1));
        e.mem.set_u32(0x6000, c.word(2));
        args![this, trait_id, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn set_source_texture() {
    Diff::new(entry!(
        0x00a2_0610,
        tile_image::set_source_texture(Ptr<TileImage>, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        quiet(
            e,
            &[TILE_SET_STRING, NI_POINTER_ASSIGN, TILE_ADD_NEEDS_UPDATE],
        );

        args![0x5000u32, 0x8800u32].to_vec()
    })
    .run()
    .assert_same();
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register(address, |_, _| Ret::default());
    }
}
fn strings(e: &mut Engine) {
    e.register(STRCPY_S, |e, a| {
        let text = if a[2] == 0 { vec![] } else { e.mem.cstr(a[2]) };
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register(STRCAT_S, |e, a| {
        let mut text = e.mem.cstr(a[0]);
        text.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &text);
        Ret::default()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        Ret {
            eax: count,
            ..Ret::default()
        }
    });
}
fn object(e: &mut Engine, count: u32) -> u32 {
    e.put_vtable(0x0003_1000, &[0, DELETE_THIS]);
    quiet(e, &[DELETE_THIS]);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, 0x0003_1000);
    e.mem.set_u32(object + 4, count);
    object
}
fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let address = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(address, s);
    address
}
fn path_engine(e: &mut Engine, texture: u32, finds: Vec<u32>) {
    strings(e);
    e.map(NI_FIXED_STRING_EMPTY, 4);
    e.map(FILE_FINDER, 4);
    e.set_global(FILE_FINDER, 0x0000_7000u32);
    e.map(MISSING_TEXTURE, 8);
    let missing = text(e, b"Missing.dds");
    e.mem.set_u32(MISSING_TEXTURE + 4, missing);
    e.map(ONE, 8);
    e.set_global(ONE, 1.0f64);
    e.map(TEXTURES_FOLDER, 16);
    e.mem.set_cstr(TEXTURES_FOLDER, b"Data\\Textures\\");
    let handle = e.mem.alloc(0x10) + 8;
    e.register_double(NI_FIXED_STRING_CREATE, move |_, _| Ret {
        eax: handle,
        ..Ret::default()
    });
    e.register_double(TEXTURE_PALETTE_GET_TEXTURE, move |e, a| {
        e.mem.set_u32(a[1], texture);
        Ret::default()
    });
    let finds = RefCell::new(finds.into_iter());
    e.register_double(FILE_FINDER_FIND, move |_, _| Ret {
        eax: finds.borrow_mut().next().unwrap(),
        ..Ret::default()
    });
    quiet(e, &[INTERFACE_GET_SCREEN_ASPECT_RATIO]);
}
fn textures_engine(e: &mut Engine, palette: u32, found: u32, created: u32, loading: u32) {
    path_engine(e, palette, vec![1, found]);
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register_double(NI_SOURCE_TEXTURE_CREATE, move |_, _| Ret {
        eax: created,
        ..Ret::default()
    });
    e.register(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(STRSTR, move |_, _| Ret {
        eax: loading,
        ..Ret::default()
    });
    quiet(e, &[TEXTURE_PALETTE_SET_TEXTURE, ERROR]);
}
fn make_node_engine(e: &mut Engine, clips: bool, parent: u32) -> Ptr<TileImage> {
    e.map(NI_FIXED_STRING_EMPTY, 4);
    e.set_global(NI_FIXED_STRING_EMPTY, 0x0000_7770u32);
    e.map(MINUS_ONE, 4);
    e.set_global(MINUS_ONE, -1.0f32);
    e.register(ALLOCATE, |e, a| Ret {
        eax: e.mem.alloc(a[1]),
        ..Ret::default()
    });
    e.register(NI_ALLOC, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register(NI_NEW, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    for constructor in [
        BS_SCISSOR_TRI_SHAPE_CONSTRUCTOR,
        NI_TRI_SHAPE_CONSTRUCTOR,
        TILE_SHADER_PROPERTY_CONSTRUCTOR,
        NI_NODE_CONSTRUCTOR,
        TILE_EXTRA_CONSTRUCTOR,
    ] {
        e.register(constructor, |e, a| {
            e.mem.set_u32(a[0], NODE_VTABLE);
            e.mem.set_u32(a[0] + 4, 1);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }
    e.register(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(TILE_GET_PARENT_MODEL, move |_, _| Ret {
        eax: parent,
        ..Ret::default()
    });
    e.register(INTERFACE_GET_INTERFACE_ROOT, |_, _| Ret {
        eax: 0x0004_0000,
        ..Ret::default()
    });
    e.register_double(TILE_IS_TRUE, move |_, _| Ret {
        eax: clips as u32,
        ..Ret::default()
    });
    e.register(INTERFACE_GET_SCREEN_HEIGHT, |_, _| Ret {
        st0: 720.75,
        ..Ret::default()
    });
    e.register(INTERFACE_GET_SCREEN_WIDTH, |_, _| Ret {
        st0: 1280.5,
        ..Ret::default()
    });
    e.register(FTOL, |_, a| Ret {
        eax: u32::from_ne_bytes(engine_core::x87::fistp_chop(f64::take(a, &mut 0)).to_ne_bytes()),
        ..Ret::default()
    });
    e.register(BS_SHADER_MANAGER_GET_SHADER, |_, _| Ret {
        eax: 0x0000_5e00,
        ..Ret::default()
    });
    e.register(TILE_GET_FLOAT, |_, _| Ret {
        st0: 3.0,
        ..Ret::default()
    });
    e.register(NI_FIXED_STRING_CREATE, |_, _| Ret {
        eax: 0x9008,
        ..Ret::default()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        if a[0] == 0x9000 {
            return Ret::default();
        }
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        Ret {
            eax: count,
            ..Ret::default()
        }
    });
    quiet(
        e,
        &[
            ATTACH,
            DELETE_THIS,
            NI_OBJECT_NET_SET_NAME,
            NI_GEOMETRY_DATA_SET_CONSISTENCY,
            NI_AV_OBJECT_ATTACH_PROPERTY,
            INTERFACE_ATTACH_DEFAULT_ALPHA_PROPERTY,
            NI_AV_OBJECT_UPDATE_PROPERTIES,
            INTERFACE_SET_NEED_TO_UPDATE,
            NI_OBJECT_NET_ADD_EXTRA_DATA,
            TILE_FINAL_POST_PARSE,
            TILE_ADD_NEEDS_UPDATE,
        ],
    );
    let mut slots = vec![0u32; 0x38];
    slots[1] = DELETE_THIS;
    slots[(NODE_ATTACH_CHILD_SLOT / 4) as usize] = ATTACH;
    e.put_vtable(NODE_VTABLE, &slots);
    for parent in [0x0004_0000u32, 0x0004_1000] {
        e.map(parent, 4);
        e.mem.set_u32(parent, NODE_VTABLE);
    }
    let this = e.new_object::<TileImage>();
    this
}
