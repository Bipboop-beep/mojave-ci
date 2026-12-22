use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{layout::ShadowSceneNode, shadow_rooms, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const SHADOW_SCENE_NODE_VTABLE: u32 = 0x010a_dcf8;

const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;

const COMPOUND_FRUSTUM_CONSTRUCT: u32 = 0x00c4_7660;

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;

const SET_NAME: u32 = 0x00a5_b950;

const FIXED_STRING_NONE: u32 = 0x0109_b220;

const LIST_REMOVE_ALL: u32 = 0x00e7_4d40;

const NEW_OBJECT: u32 = 0x00aa_13e0;

const SHADOW_SCENE_LIGHT_CONSTRUCT: u32 = 0x00b9_fda0;

const SHADOW_SCENE_LIGHT_SET_LIGHT: u32 = 0x00b9_dda0;

const DIRECTIONAL_LIGHT_CONSTRUCT: u32 = 0x00a7_5c20;

const FOG_PROPERTY_CONSTRUCT: u32 = 0x00bb_8180;

const POINT_011F426C: u32 = 0x011f_426c;

const COLOR_011F4998: u32 = 0x011f_4998;

const FOG_DISTANCE_010AD6E0: u32 = 0x010a_d6e0;

const FOG_COLOR_01016248: u32 = 0x0101_6248;

const SET_BOUND: u32 = 0x0f00_2000;

const OBJECT_VTABLE: u32 = 0x0f00_3000;

const DELETE: u32 = 0x0f00_4000;

fn rig(e: &mut Engine, with_bound: bool) -> (Ptr<ShadowSceneNode>,) {
    for page in [0x0101_6000, 0x0109_b000, 0x010a_d000, 0x011f_4000] {
        e.map(page, 0x1000);
    }
    e.set_global(FOG_DISTANCE_010AD6E0, 0x7f80_0001u32);
    e.set_global(FOG_COLOR_01016248, 0.5f32);
    for i in 0..3u32 {
        e.set_global(POINT_011F426C + 4 * i, 0x100 + i);
        e.set_global(COLOR_011F4998 + 4 * i, 0x200 + i);
    }
    e.set_global(FIXED_STRING_NONE, 0x0bad_0000u32);
    let mut slots = vec![0u32; 0x20];
    slots[0x78 / 4] = SET_BOUND;
    e.put_vtable(SHADOW_SCENE_NODE_VTABLE, &slots);
    e.put_vtable(OBJECT_VTABLE, &[0, DELETE]);
    e.register(DELETE, |_, _| Ret::default());
    e.register_double(NI_NODE_CONSTRUCT, move |e, a| {
        if with_bound {
            let bound = e.mem.alloc(0x10);
            e.mem.set_u32(a[0] + 0x20, bound);
        }
        a[0].into_ret()
    });
    e.register(SET_BOUND, |e, a| {
        e.mem.set_u32(a[0] + 0x20, a[1]);
        Ret::default()
    });
    e.register(NEW_OBJECT, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    for constructor in [
        SHADOW_SCENE_LIGHT_CONSTRUCT,
        DIRECTIONAL_LIGHT_CONSTRUCT,
        FOG_PROPERTY_CONSTRUCT,
    ] {
        e.register(constructor, |e, a| {
            e.mem.set_u32(a[0], OBJECT_VTABLE);
            a[0].into_ret()
        });
    }
    e.register(FIXED_STRING_MAKE, |e, _| {
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(block, 2);
        (block + 8).into_ret()
    });
    e.register(SET_NAME, |_, _| Ret::default());
    e.register(COMPOUND_FRUSTUM_CONSTRUCT, |_, _| Ret::default());
    e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
    e.register(SHADOW_SCENE_LIGHT_SET_LIGHT, |_, _| Ret::default());
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    let this: Ptr<ShadowSceneNode> = e.new_object();

    for offset in (0xb4..0x200).step_by(4) {
        e.mem.set_u32(this.addr() + offset, 0xdddd_dddd);
    }
    (this,)
}

const SPIN_LOCK_LOCK: u32 = 0x0040_fbf0;

const LIST_ADD_TAIL_00A5A310: u32 = 0x00a5_a310;

const FRUSTUM_SET_CAMERA: u32 = 0x00c4_7980;

const FRUSTUM_00C47A00: u32 = 0x00c4_7a00;

const FRUSTUM_00C47AE0: u32 = 0x00c4_7ae0;

const FRUSTUM_00C48B90: u32 = 0x00c4_8b90;

const FRUSTUM_00C49850: u32 = 0x00c4_9850;

const FRUSTUM_ADD_OCCLUDER: u32 = 0x00c4_7d20;

const FRUSTUM_ADD_PORTAL: u32 = 0x00c4_7b50;

const FRUSTUM_MERGE: u32 = 0x00c4_8800;

const FRUSTUM_TEST: u32 = 0x00c4_9560;

const ROOM_SET_FRUSTUM_0045C4E0: u32 = 0x0045_c4e0;

const PORTAL_00B5AA00: u32 = 0x00b5_aa00;

const ITEM_FREE_LIST: u32 = 0x011c_5f58;

const ITEM_REFILL_0043A080: u32 = 0x0043_a080;

const ITEM_NEW_0043A010: u32 = 0x0043_a010;

const LIST_DESTRUCT_00B71300: u32 = 0x00b7_1300;

const B064_DELETE: u32 = 0x0f10_0000;

const IS_NODE: u32 = 0x0f10_0004;

const IS_GEOM: u32 = 0x0f10_0008;

const GET_RTTI: u32 = 0x0f10_000c;

fn b064_rig(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0102_1000,
        0x0102_2000,
        0x0103_c000,
        0x0106_b000,
        0x0101_f000,
        0x010a_2000,
        0x011a_d000,
        0x011c_5000,
        0x011f_4000,
        0x011f_9000,
        0x011f_a000,
        0x0120_0000,
        0x0120_2000,
        0x0120_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(SPIN_LOCK_LOCK, |e, a| {
        e.mem.set_u32(a[0], 1);
        let v = e.mem.u32(a[0] + 4) + 1;
        e.mem.set_u32(a[0] + 4, v);
        Ret::default()
    });
    e.register(LIST_ADD_TAIL_00A5A310, |e, a| {
        let value = e.mem.u32(a[1]);
        append(e, a[0], value);
        Ret::default()
    });
    e.register(LIST_REMOVE_ALL, |e, a| {
        for word in 0..3 {
            e.mem.set_u32(a[0] + 4 * word, 0);
        }
        Ret::default()
    });
    e.register(B064_DELETE, |_, _| Ret::default());
}

fn append(e: &mut Engine, list: u32, value: u32) -> u32 {
    let item = e.mem.alloc(12);
    let tail = e.mem.u32(list + 4);
    e.mem.set_u32(item + 8, value);
    e.mem.set_u32(item + 4, tail);
    if tail != 0 {
        e.mem.set_u32(tail, item);
    } else {
        e.mem.set_u32(list, item);
    }
    e.mem.set_u32(list + 4, item);
    let count = e.mem.u32(list + 8) + 1;
    e.mem.set_u32(list + 8, count);
    item
}

fn object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + 4, B064_DELETE);
    e.mem.set_u32(vtable + 8, GET_RTTI);
    e.mem.set_u32(vtable + 0xc, IS_NODE);
    e.mem.set_u32(vtable + 0x1c, IS_GEOM);
    let object = e.mem.alloc(size.max(0x250));
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, 1);
    object
}

fn scene(e: &mut Engine) -> Ptr<ShadowSceneNode> {
    e.new_object()
}

const LIGHT_LIST: u32 = 0xb4;

const LIGHT_SP_LIGHT: u32 = 0xf8;

const LIGHT_CAST_SHADOW: u32 = 0xec;

const POINT_NORMALIZE_004A0C10: u32 = 0x004a_0c10;

const LIGHT_00B9BDF0: u32 = 0x00b9_bdf0;

const QUARTER_010290B0: u32 = 0x0102_90b0;

const THREE_QUARTERS_0101DE30: u32 = 0x0101_de30;

const NI_NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

const VIEWER_STRING_NAME: u32 = 0x00a7_d330;

const VIEWER_STRING_SHORT: u32 = 0x00a7_d490;

const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;

const SHADOW_SCENE_NODE_RTTI: u32 = 0x011f_9e80;

fn fill_list(e: &mut Engine, list: u32, elements: &[u32]) {
    let mut next = 0u32;
    let mut items = vec![];
    for element in elements.iter().rev() {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item, next);
        e.mem.set_u32(item + 8, *element);
        next = item;
        items.push(item);
    }
    e.mem.set_u32(list, next);
    e.mem.set_u32(list + 4, items.first().copied().unwrap_or(0));
    e.mem.set_u32(list + 8, elements.len() as u32);
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::geometry::GEOMETRY)
        .family_with_doubles(&engine_typed::lights::LIGHTS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
        .goes_by_address(&[ITEM_REFILL_0043A080])
}
#[test]
fn construct() {
    Diff::new(entry!(
        0x00b5_e0f0,
        shadow_rooms::construct(Ptr<ShadowSceneNode>) -> Ptr<ShadowSceneNode>
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = rig(e, false);
        let map = e.mem.alloc(8);
        e.mem.set_u32(map, OBJECT_VTABLE);
        e.mem.set_u32(map + 4, 1);
        e.register_double(SET_NAME, move |e, a| {
            e.mem.set_u32(a[0] + 0x124, map);
            Ret::default()
        });
        let _base = this.addr();
        args![this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_e0f0,
        shadow_rooms::construct(Ptr<ShadowSceneNode>) -> Ptr<ShadowSceneNode>
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = rig(e, true);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn visit_rooms() {
    for (inside, planes, visible, mask) in [
        (false, 0u32, true, 0u32),
        (false, 0, true, 0xf),
        (false, 25, true, 0),
        (false, 26, true, 0),
        (false, 0, false, 0),
        (true, 0, true, 0xf),
    ] {
        Diff::new(entry!(
            0x00b5_f170,
            shadow_rooms::visit_rooms(Ptr<ShadowSceneNode>, u32, u32, u32, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            b064_rig(e);
            let this = scene(e);
            e.mem.set_u32(this.addr() + 0x160, planes);
            let graph = e.mem.alloc(0x80);
            e.set(this, ShadowSceneNode::pBSPortalGraph, graph);
            let room = object(e, 0x100);
            let holder = e.mem.alloc(0x10);
            let shape = e.mem.alloc(0x10);
            e.mem.set_u32(holder + 0xc, shape);
            e.mem.set_u32(room + 0xac, holder);
            let portal = e.mem.alloc(0x110);
            e.mem.set_u32(portal + 0xfc, room);
            append(e, graph + 0x14, portal);
            append(e, room + 0xb4, portal);
            let camera = e.mem.alloc(0x100);
            for f in [
                FRUSTUM_SET_CAMERA,
                FRUSTUM_00C47A00,
                FRUSTUM_00C47AE0,
                FRUSTUM_00C48B90,
                FRUSTUM_00C49850,
                FRUSTUM_ADD_OCCLUDER,
                FRUSTUM_ADD_PORTAL,
                FRUSTUM_MERGE,
                0x00c4_8db0,
                0x00c4_7770,
                LIST_DESTRUCT_00B71300,
            ] {
                e.register(f, |_, _| Ret::default());
            }
            e.register(ROOM_SET_FRUSTUM_0045C4E0, |e, a| {
                e.mem.set_u32(a[0] + 0xcc, a[1]);
                Ret::default()
            });
            e.register_double(FRUSTUM_TEST, move |_, _| u32::from(visible).into_ret());
            e.register_double(PORTAL_00B5AA00, move |_, _| mask.into_ret());
            e.register(ITEM_NEW_0043A010, |e, _| e.mem.alloc(12).into_ret());
            e.register(ITEM_REFILL_0043A080, |e, _| {
                let item = e.mem.alloc(12);
                e.set_global(ITEM_FREE_LIST, item);
                Ret::default()
            });
            e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(COMPOUND_FRUSTUM_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0x28, 0);
                a[0].into_ret()
            });
            let start = if inside { room } else { 0 };
            args![this, start, camera, 0u32, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
#[test]
fn clip_edge() {
    Diff::new(entry!(
        0x00b5_b610,
        shadow_rooms::clip_edge(
            Ptr<ShadowSceneNode>,
            u32,
            u32,
            u32,
            Ptr,
            Ptr,
            Ptr,
            u32,
            u32,
            u32,
            u32,
        ) -> f32
    ))
    .with(check)
    .setup(|e, _| {
        e.mem.map(QUARTER_010290B0, 8);
        e.mem.set_u64(QUARTER_010290B0, 0.25f64.to_bits());
        e.mem.map(THREE_QUARTERS_0101DE30, 8);
        e.mem.set_u64(THREE_QUARTERS_0101DE30, 0.75f64.to_bits());
        e.register(LIGHT_00B9BDF0, |e, a| {
            assert_eq!(a[1..], [1.0f32.to_bits(), 0, 0, 0, 0, 0, 0x99]);
            Ret {
                st0: f64::from(e.mem.f32(a[0])),
                ..Ret::default()
            }
        });
        e.register(POINT_NORMALIZE_004A0C10, |_, _| Ret::default());
        let this = e.mem.alloc(0x200);
        let lights: Vec<u32> = [2.0f32, -1.0, 3.0]
            .iter()
            .map(|v| {
                let light = e.mem.alloc(0x120);
                e.mem.set_f32(light, *v);
                light
            })
            .collect();
        fill_list(e, this + LIGHT_LIST, &[lights[0], 0, lights[1], lights[2]]);
        let ni_light = e.mem.alloc(0x100);
        for (offset, value) in [
            (0xc8u32, 0.5f32),
            (0xcc, 2.0),
            (0xd0, 1.0),
            (0xd4, 4.0),
            (0xd8, 1.0),
            (0xdc, 3.0),
            (0xf0, -1.0),
            (0xf4, 0.0),
            (0xf8, 0.0),
        ] {
            e.mem.set_f32(ni_light + offset, value);
        }
        let sun = e.mem.alloc(0x100);
        e.mem.set_u32(sun + LIGHT_SP_LIGHT, ni_light);
        e.mem.set_u32(this + 0xe0, sun);
        let outputs = e.mem.alloc(12);
        let one = 1.0f32.to_bits();
        args![
            this,
            one,
            0u32,
            0u32,
            outputs,
            outputs + 4,
            outputs + 8,
            0u32,
            0u32,
            0u32,
            0x99u32
        ]
        .to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn viewer_strings() {
    for (overwrite, null_text) in [(false, false), (false, true), (true, false), (true, true)] {
        Diff::new(entry!(
            0x00b5_c7d0,
            shadow_rooms::viewer_strings(Ptr<ShadowSceneNode>, Ptr)
        ))
        .with(check)
        .setup(move |e, _| {
            e.mem.map(SHADOW_SCENE_NODE_RTTI, 4);
            e.mem.set_u32(SHADOW_SCENE_NODE_RTTI, 0x0109_0000);
            e.register(NI_NODE_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(VIEWER_STRING_NAME, |_, a| (a[0] + 1).into_ret());
            e.register(VIEWER_STRING_SHORT, |_, a| (a[0] + a[1]).into_ret());
            e.register_double(VIEWER_STRING_INT, move |_, a| {
                (if null_text { 0 } else { a[0] + a[1] }).into_ret()
            });
            e.register_double(STRING_ARRAY_SET_SIZE, move |e, a| {
                let base = e.mem.alloc(4 * a[1]);
                let old = e.mem.u32(a[0] + 4);
                for i in 0..u32::from(e.mem.u16(a[0] + 0xa)) {
                    let value = e.mem.u32(old + 4 * i);
                    e.mem.set_u32(base + 4 * i, value);
                }
                if overwrite && a[1] == 4 {
                    e.mem.set_u16(a[0] + 0xa, 3);
                    e.mem.set_u16(a[0] + 0xc, 2 + u16::from(null_text));
                    if null_text {
                        e.mem.set_u32(base + 8, 0x1234);
                    }
                }
                e.mem.set_u32(a[0] + 4, base);
                e.mem.set_u16(a[0] + 8, a[1] as u16);
                Ret::default()
            });
            e.register(STRING_ARRAY_SET_AT, |e, a| {
                let base = e.mem.u32(a[0] + 4);
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(base + 4 * a[1], value);
                e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x200);
            let lights: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x120)).collect();
            e.mem.set_u8(lights[0] + LIGHT_CAST_SHADOW, 1);
            e.mem.set_u8(lights[2] + LIGHT_CAST_SHADOW, 1);
            fill_list(e, this + LIGHT_LIST, &lights);
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 0xe, if overwrite { 2 } else { 4 });
            args![this, strings].to_vec()
        })
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
