use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{tile_3d, DISPATCH};

use engine_typed::dispatch::widget::Tile;
use std::cell::RefCell;
use std::rc::Rc;
use tile_3d::Tile3D;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const BS_STRING_SET: u32 = 0x0040_37f0;
const FLOAT_MAX: u32 = 0x0109_5728;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const TILE_SHADER_PROPERTY_CONSTRUCTOR: u32 = 0x00bb_7c30;
const NI_AV_OBJECT_ATTACH_PROPERTY: u32 = 0x0043_9410;
const TILE_SHADER_PROPERTY_SET_TILE_TEXTURE: u32 = 0x00bb_7a10;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const BS_SHADER_MANAGER_GET_SHADER: u32 = 0x00b5_5560;
const NI_AV_OBJECT_UPDATE: u32 = 0x00a5_9c60;
const ATTACH: u32 = 0x0000_1dc0;
const TILE_ADD_NEEDS_UPDATE: u32 = 0x00a0_7530;
const MINUS_ONE: u32 = 0x0101_a6b0;
const STRSTR: u32 = 0x00ec_7750;
const UPDATE_NIF_FILE: u32 = 0x40;
const TILE_INIT: u32 = 0x009f_f600;
const TILE_RELEASE: u32 = 0x009f_f690;
const TILE_DESTRUCTOR: u32 = 0x009f_f340;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_NEEDS_UPDATE: u32 = 0x00a0_74d0;
const TILE_GET_PARENT_MODEL: u32 = 0x00a0_89c0;
const TILE_IS_TRUE: u32 = 0x00a0_1230;
const TILE_GET_STRING: u32 = 0x00a0_11f0;
const TILE_EXTRA_CONSTRUCTOR: u32 = 0x00a1_f610;
const BS_STRING_FORMAT: u32 = 0x0040_6f60;
const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const NI_OBJECT_NET_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const NI_OBJECT_NET_GET_CONTROLLER: u32 = 0x00a5_c570;
const NI_AV_OBJECT_REMOVE_PROPERTY: u32 = 0x00a5_b230;
const NI_AV_OBJECT_GET_PROPERTY: u32 = 0x00a5_9d30;
const CHILDREN_COMPACT: u32 = 0x004a_fc80;
const CHILDREN_UPDATE_SIZE: u32 = 0x004a_fe50;
const CHILDREN_REMOVE_ALL: u32 = 0x004d_ffa0;
const SEQUENCE_MAP_GET: u32 = 0x0085_3130;
const SEQUENCE_ACTIVATE: u32 = 0x00a3_4f20;
const INTERFACE_RELEASE_MODEL_FILE: u32 = 0x0070_7640;
const INTERFACE_LOAD_MODEL_FILE: u32 = 0x0070_7660;
const INTERFACE_CLEAR_TEMP_MODEL: u32 = 0x0070_7820;
const INTERFACE_MODEL_FOLDER: u32 = 0x0070_7860;
const INTERFACE_COPY_OR_DEEP_COPY_NODE: u32 = 0x0070_7870;
const INTERFACE_SEQUENCE_DONE: u32 = 0x0070_7970;
const INTERFACE_GET_INTERFACE_ROOT: u32 = 0x0070_6d30;
const INTERFACE_SET_NEED_TO_UPDATE: u32 = 0x0070_7930;
const BS_TIMER_ENABLE: u32 = 0x00aa_5040;
const BS_TIMER_TICK: u32 = 0x00aa_4ee0;
const GET_TICK_COUNT: u32 = 0x00fd_f060;
const IS_NODE_SLOT: u32 = 0x0c;
const IS_GEOMETRY_SLOT: u32 = 0x18;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const SET_ALPHA_AND_COLOR_SLOT: u32 = 0x24;
const SEQUENCE_DEACTIVATE_SLOT: u32 = 0x8c;
const FULL: u32 = 0x0102_3cd8;
const ONE: u32 = 0x0101_2070;
const TIME_STEP: u32 = 0x011f_356c;
const FLAG_MODEL_FILE: u32 = 0x2_0000;
const TILE_SHADER_TYPE: u32 = 0x13;
const IS_NODE: u32 = 0x0000_1d0c;
const IS_GEOMETRY: u32 = 0x0000_1d18;
const DEACTIVATE: u32 = 0x0000_1d8c;
const SET_ALPHA: u32 = 0x0000_1d24;
const OBJECT_VTABLE: u32 = 0x0003_0000;

fn check(diff: Diff) -> Diff {
    diff.control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::garbage::GARBAGE)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00a2_0650, tile_3d::destroy(Ptr<Tile3D>)))
        .with(check)
        .setup(|e, _| {
            quiet(
                e,
                &[
                    INTERFACE_RELEASE_MODEL_FILE,
                    TILE_RELEASE,
                    BS_STRING_SET,
                    TILE_DESTRUCTOR,
                ],
            );
            let this = e.new_object::<Tile3D>();
            e.set(this.cast::<Tile>(), Tile::uiFlags, FLAG_MODEL_FILE);
            e.set(this, Tile3D::strFilename, 0x6000);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn init() {
    Diff::new(entry!(
        0x00a2_0720,
        tile_3d::init(Ptr<Tile3D>, Ptr<Tile>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        quiet(
            e,
            &[
                TILE_INIT,
                TILE_SET_FLOAT,
                TILE_SET_NEEDS_UPDATE,
                BS_TIMER_ENABLE,
                BS_TIMER_TICK,
            ],
        );
        e.register(GET_TICK_COUNT, |_, _| Ret {
            eax: 777,
            ..Ret::default()
        });
        e.map(FULL, 4);
        e.set_global(FULL, 255.0f32);

        args![0x5000u32, 1u32, 2u32, 3u32].to_vec()
    })
    .goes_by_address(&[0x00aa_5040])
    .run()
    .assert_same();
}

#[test]
fn make_node() {
    Diff::new(entry!(0x00a2_0800, tile_3d::make_node(Ptr<Tile3D>) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(TILE_GET_STRING, |_, _| Ret::default());
            e.register(TILE_GET_PARENT_MODEL, |_, _| Ret::default());
            let root = object(e, 1, &[]);
            e.register_double(INTERFACE_GET_INTERFACE_ROOT, move |_, _| Ret {
                eax: root,
                ..Ret::default()
            });
            e.register(TILE_EXTRA_CONSTRUCTOR, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            quiet(e, &[NI_OBJECT_NET_ADD_EXTRA_DATA]);
            let this = e.new_object::<Tile3D>();
            let old = object(e, 1, &[]);
            e.mem.set_u32(old + 0x18, 0x1234);
            e.set(this.cast::<Tile>(), Tile::spModel, Ptr::new(old));
            e.set(this.cast::<Tile>(), Tile::pParent, Ptr::new(0x7000));

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn update_nif() {
    Diff::new(entry!(0x00a2_0980, tile_3d::update_nif(Ptr<Tile3D>)))
        .with(check)
        .setup(|e, _| {
            nif_engine(e, 0, 0);
            let this = e.new_object::<Tile3D>();

            args![this].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a2_0980, tile_3d::update_nif(Ptr<Tile3D>)))
        .with(check)
        .setup(|e, _| {
            nif_engine(e, 0, 0);
            let loaded = object(e, 1, &[]);
            e.mem.set_u32(loaded + 0x18, 0x9999);
            let path = text(e, b"C:\\Data\\b.nif");
            e.register_double(TILE_GET_STRING, move |_, _| Ret {
                eax: path,
                ..Ret::default()
            });
            e.register_double(INTERFACE_LOAD_MODEL_FILE, move |e, a| {
                e.mem.set_u8(a[1], 1);
                Ret {
                    eax: loaded,
                    ..Ret::default()
                }
            });
            let this = e.new_object::<Tile3D>();
            let node = object(e, 1, &[]);
            e.set(this.cast::<Tile>(), Tile::spModel, Ptr::new(node));
            e.set(this.cast::<Tile>(), Tile::uiFlags, UPDATE_NIF_FILE);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn remove_properties() {
    Diff::new(entry!(
        0x00a2_0ba0,
        tile_3d::remove_properties(Ptr<Tile3D>, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        quiet(
            e,
            &[
                NI_AV_OBJECT_REMOVE_PROPERTY,
                CHILDREN_COMPACT,
                CHILDREN_UPDATE_SIZE,
            ],
        );
        let leaf = object(e, 2, &[]);
        let inner = object(e, 1, &[leaf]);
        let root = object(e, 1, &[0, inner, leaf]);

        args![0x5000u32, root].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn post_parse() {
    Diff::new(entry!(
        0x00a2_0c50,
        tile_3d::post_parse(Ptr<Tile3D>, i32, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        quiet(e, &[BS_STRING_SET]);
        args![0x5000u32, 0xfc4u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn find_manager() {
    Diff::new(entry!(
        0x00a2_0c80,
        tile_3d::find_manager(Ptr<Tile3D>, Ptr) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        let answer = Rc::new(RefCell::new(0u32));
        let seen = answer.clone();
        e.register_double(NI_OBJECT_NET_GET_CONTROLLER, move |_, _| Ret {
            eax: *seen.borrow(),
            ..Ret::default()
        });
        let this = e.new_object::<Tile3D>();
        e.set(this, Tile3D::pAniManager, Ptr::new(0x4444));
        args![this, 0x6000u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn play() {
    Diff::new(entry!(0x00a2_0cc0, tile_3d::play(Ptr<Tile3D>, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            names(e);
            let (this, _) = animated(e);
            let found = sequence(e, 2, 1.0, 0.0);
            let current = sequence(e, 0, 1.0, 0.0);
            e.set(this, Tile3D::pCurrentSequence, Ptr::new(current));
            e.register_double(SEQUENCE_MAP_GET, move |e, a| {
                e.mem.set_u32(a[2], found);
                Ret {
                    eax: 1,
                    ..Ret::default()
                }
            });
            e.register(SEQUENCE_ACTIVATE, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });

            args![this, 0x6000u32].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a2_0cc0, tile_3d::play(Ptr<Tile3D>, Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            engine(e);
            names(e);
            e.register(SEQUENCE_MAP_GET, |_, _| Ret::default());
            let (this, _) = animated(e);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn update_sequence() {
    Diff::new(entry!(
        0x00a2_0ed0,
        tile_3d::update_sequence(Ptr<Tile3D>, f32, bool) -> bool
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0x3f00_0000, 0xbf80_0000, 0x4000_0000, 0xbf00_0000]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        update_engine(e);
        let first = c.word(2) == 0;
        let time = f32::from_bits(c.word(0));
        let force = c.word(1) != 0;
        let expected = if first {
            0.0
        } else if time == -1.0 {
            1.75 // (3 + 0.75) wrapped at 2 seconds
        } else if force || time > 1.0 {
            (time * 2.0).clamp(0.0, 2.0)
        } else {
            time
        };
        e.register_double(NI_AV_OBJECT_UPDATE, move |e, a| {
            assert_eq!(e.mem.u32(a[1]), expected.to_bits());
            assert_eq!(e.mem.bytes(a[1] + 4, 5), &[1, 0, 0, 0, 0]);
            Ret::default()
        });
        e.register(INTERFACE_SEQUENCE_DONE, |_, _| Ret::default());
        let (this, _) = animated(e);
        let current = sequence(e, 1, 2.0, if first { -f32::MAX } else { 3.0 });
        e.set(this, Tile3D::pCurrentSequence, Ptr::new(current));
        args![this, time, force].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_0ed0,
        tile_3d::update_sequence(Ptr<Tile3D>, f32, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        update_engine(e);
        e.register(INTERFACE_SEQUENCE_DONE, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        let (this, manager) = animated(e);
        e.mem.set_u16(manager + 8, 0xffff);
        let current = sequence(e, 1, 2.0, 0.5);
        e.set(this, Tile3D::pCurrentSequence, Ptr::new(current));

        args![this, -1.0f32, false].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a2_0ed0,
        tile_3d::update_sequence(Ptr<Tile3D>, f32, bool) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        update_engine(e);
        e.register(TILE_IS_TRUE, |_, _| Ret::default());
        let (this, _) = animated(e);

        args![this, 0.5f32, false].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn setup_shaders() {
    Diff::new(entry!(
        0x00a2_1340,
        tile_3d::setup_shaders(Ptr<Tile3D>, Ptr)
    ))
    .goes_by_address(&[0x00b5_5560, 0x00bb_7a10, 0x00bb_7c30])
    .with(check)
    .setup(|e, _| {
        engine(e);
        let plain = object(e, 2, &[]);
        let tiled = object(e, 2, &[]);
        let inner = object(e, 1, &[plain]);
        let root = object(e, 1, &[tiled, inner, 0]);
        let shade = e.mem.alloc(0x80);
        let tile_shade = e.mem.alloc(0x80);
        e.mem.set_u32(tile_shade + 0x1c, TILE_SHADER_TYPE);
        let texturing = e.mem.alloc(0x40);
        let maps = e.mem.alloc(8);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 8, 0x7e57);
        e.mem.set_u32(maps, map);
        e.mem.set_u32(texturing + 0x20, maps);
        e.register_double(NI_AV_OBJECT_GET_PROPERTY, move |_, a| Ret {
            eax: match (a[0] == tiled, a[1]) {
                (true, 3) => tile_shade,
                (false, 3) => shade,
                (_, _) => texturing,
            },
            ..Ret::default()
        });
        e.register(TILE_SHADER_PROPERTY_CONSTRUCTOR, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(BS_SHADER_MANAGER_GET_SHADER, |_, _| Ret {
            eax: 0x5e00,
            ..Ret::default()
        });
        quiet(
            e,
            &[
                NI_AV_OBJECT_REMOVE_PROPERTY,
                NI_AV_OBJECT_ATTACH_PROPERTY,
                TILE_SHADER_PROPERTY_SET_TILE_TEXTURE,
            ],
        );

        args![0x5000u32, root].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn set_color() {
    Diff::new(entry!(
        0x00a2_1570,
        tile_3d::set_color(Ptr<Tile3D>, Ptr, f32, Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let leaf = object(e, 2, &[]);
        let inner = object(e, 1, &[]);
        let root = object(e, 1, &[leaf, 0, inner]);
        let shade = e.mem.alloc(0x80);
        e.register_double(NI_AV_OBJECT_GET_PROPERTY, move |_, _| Ret {
            eax: shade,
            ..Ret::default()
        });
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this, OBJECT_VTABLE);
        let color = e.mem.alloc(0x10);
        for (i, value) in [0.1f32, 0.2, 0.3, 0.4].iter().enumerate() {
            e.mem.set_f32(color + 4 * i as u32, *value);
        }

        args![this, root, 0.5f32, color].to_vec()
    })
    .run()
    .assert_same();
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register(address, |_, _| Ret::default());
    }
}
fn objects(e: &mut Engine) {
    let mut slots = vec![0u32; 0x38];
    slots[(IS_NODE_SLOT / 4) as usize] = IS_NODE;
    slots[(IS_GEOMETRY_SLOT / 4) as usize] = IS_GEOMETRY;
    slots[(NODE_ATTACH_CHILD_SLOT / 4) as usize] = ATTACH;
    slots[(SET_ALPHA_AND_COLOR_SLOT / 4) as usize] = SET_ALPHA;
    slots[(SEQUENCE_DEACTIVATE_SLOT / 4) as usize] = DEACTIVATE;
    e.put_vtable(OBJECT_VTABLE, &slots);
    e.register(IS_NODE, |e, a| Ret {
        eax: if e.mem.u32(a[0] + 0x40) == 1 { a[0] } else { 0 },
        ..Ret::default()
    });
    e.register(IS_GEOMETRY, |e, a| Ret {
        eax: if e.mem.u32(a[0] + 0x40) == 2 { a[0] } else { 0 },
        ..Ret::default()
    });
    quiet(e, &[ATTACH, SET_ALPHA, DEACTIVATE]);
}
fn object(e: &mut Engine, kind: u32, children: &[u32]) -> u32 {
    let object = e.mem.alloc(0xd0);
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object + 0x40, kind);
    let array = e.mem.alloc(4 * children.len() as u32 + 4);
    for (i, child) in children.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, *child);
    }
    e.mem.set_u32(object + 0xa0, array);
    e.mem.set_u16(object + 0xa6, children.len() as u16);
    e.mem.set_u16(object + 0xa8, children.len() as u16);
    object
}
fn text(e: &mut Engine, s: &[u8]) -> u32 {
    let address = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(address, s);
    address
}
fn engine(e: &mut Engine) {
    objects(e);
    e.register(NI_NEW, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register(NI_NODE_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], OBJECT_VTABLE);
        e.mem.set_u32(a[0] + 0x40, 1);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
}
fn nif_engine(e: &mut Engine, path: u32, loaded: u32) {
    engine(e);
    e.register_double(TILE_GET_STRING, move |_, _| Ret {
        eax: path,
        ..Ret::default()
    });
    e.register(STRSTR, |e, a| Ret {
        eax: e.mem.cstr(a[0]).windows(5).any(|w| w == b"\\Data") as u32,
        ..Ret::default()
    });
    e.register(INTERFACE_MODEL_FOLDER, |_, _| Ret {
        eax: 0x0000_6100,
        ..Ret::default()
    });
    e.register_double(INTERFACE_LOAD_MODEL_FILE, move |e, a| {
        e.mem.set_u8(a[1], 1);
        Ret {
            eax: loaded,
            ..Ret::default()
        }
    });
    e.register(INTERFACE_COPY_OR_DEEP_COPY_NODE, |e, a| {
        let copy = e.mem.alloc(0xd0);
        let words = e.mem.bytes(a[0], 0xd0);
        e.mem.write(copy, &words);
        e.mem.set_u32(copy + 0x18, 0);
        Ret {
            eax: copy,
            ..Ret::default()
        }
    });
    e.register(TILE_IS_TRUE, |_, _| Ret::default());
    quiet(
        e,
        &[
            BS_STRING_FORMAT,
            NI_OBJECT_NET_GET_CONTROLLER,
            CHILDREN_REMOVE_ALL,
            CHILDREN_COMPACT,
            CHILDREN_UPDATE_SIZE,
            NI_AV_OBJECT_REMOVE_PROPERTY,
            TILE_SET_FLOAT,
            NI_AV_OBJECT_UPDATE_PROPERTIES,
            TILE_ADD_NEEDS_UPDATE,
            INTERFACE_SET_NEED_TO_UPDATE,
            INTERFACE_CLEAR_TEMP_MODEL,
        ],
    );
}
fn animated(e: &mut Engine) -> (Ptr<Tile3D>, u32) {
    let this = e.new_object::<Tile3D>();
    let model = object(e, 1, &[]);
    e.set(this.cast::<Tile>(), Tile::spModel, Ptr::new(model));
    let manager = e.mem.alloc(0x60);
    e.set(this, Tile3D::pAniManager, Ptr::new(manager));
    (this, manager)
}
fn sequence(e: &mut Engine, state: u32, end: f32, last: f32) -> u32 {
    let sequence = e.mem.alloc(0x80);
    e.mem.set_u32(sequence, OBJECT_VTABLE);
    e.mem.set_f32(sequence + 0x30, end);
    e.mem.set_f32(sequence + 0x34, last);
    e.mem.set_u32(sequence + 0x44, state);
    sequence
}
fn names(e: &mut Engine) {
    e.map(NI_FIXED_STRING_EMPTY, 4);
    e.register(NI_FIXED_STRING_CREATE, |_, _| Ret {
        eax: 0x9008,
        ..Ret::default()
    });
    quiet(e, &[INTERLOCKED_DECREMENT]);
}
fn update_engine(e: &mut Engine) {
    engine(e);
    for (address, value) in [(MINUS_ONE, -1.0f64), (ONE, 1.0)] {
        e.map(address, 8);
        e.set_global(address, value);
    }
    e.map(FLOAT_MAX, 4);
    e.set_global(FLOAT_MAX, f32::MAX);
    e.map(TIME_STEP, 4);
    e.set_global(TIME_STEP, 0.75f32);
    e.register(TILE_GET_STRING, |_, _| Ret::default());
    e.register(TILE_IS_TRUE, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register(GET_TICK_COUNT, |_, _| Ret {
        eax: 55,
        ..Ret::default()
    });
    quiet(e, &[BS_TIMER_TICK, NI_AV_OBJECT_UPDATE]);
}
