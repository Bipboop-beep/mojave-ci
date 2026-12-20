const VIEW_011F9684: u32 = 0x011f_9684;

const MEMCPY_00EC44D0: u32 = 0x00ec_44d0;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const HALF_DOUBLE_01011588: u32 = 0x0101_1588;

const SCALE_01017870: u32 = 0x0101_7870;

const SQRT_00EC6040: u32 = 0x00ec_6040;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{projection, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const VECTOR_CONSTRUCT_00EC782F: u32 = 0x00ec_782f;

const HALF_01016248: u32 = 0x0101_6248;

const CONSTANT_01013974: u32 = 0x0101_3974;

const CONSTANT_012023E0: u32 = 0x0120_23e0;

const CONSTANT_0101786C: u32 = 0x0101_786c;

fn engine(e: &mut Engine) {
    for target in [
        EFFECT_CONSTRUCT_00BA4080,
        ARRAY_SET_SIZE_00A90180,
        VECTOR_CONSTRUCT_00EC782F,
    ] {
        e.register(target, |_, a| a[0].into_ret());
    }
    for page in [0x0101_6000u32, 0x0101_3000, 0x0120_2000, 0x0101_7000] {
        e.map(page, 0x1000);
    }
    e.set_global(HALF_01016248, 0.5f32);
    e.set_global(CONSTANT_01013974, 1000.0f32);
    e.set_global(CONSTANT_012023E0, 0x7f80_0001u32);
    e.set_global(CONSTANT_0101786C, 600.0f32);
}

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const FIRST_MAP_00B585C0: u32 = 0x00b5_85c0;

const SECOND_MAP_00B58670: u32 = 0x00b5_8670;

const FIRST_MAP_STEP_00B57F20: u32 = 0x00b5_7f20;

const SECOND_MAP_STEP_00E6E630: u32 = 0x00e6_e630;

const MAP_AFTER_WALK_00B601A0: u32 = 0x00b6_01a0;

const VALUE_DESTRUCT_00B595B0: u32 = 0x00b5_95b0;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;

const CLEARED_011F963C: u32 = 0x011f_963c;

const CLEARED_011F9640: u32 = 0x011f_9640;

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const PARAM_SET_PIXEL_CONSTANT_00B8A790: u32 = 0x00b8_a790;

const ENABLED_011F968C: u32 = 0x011f_968c;

const VECTOR_DESTRUCT_00EC5FCE: u32 = 0x00ec_5fce;

const SIZE_ARRAYS_00BA3F90: u32 = 0x00ba_3f90;

const PARAM_CONSTRUCT_00B8A9E0: u32 = 0x00b8_a9e0;

const PARAM_INIT_CONSTANT_MAP_00B8AB10: u32 = 0x00b8_ab10;

const SET_INPUT_00BA3B10: u32 = 0x00ba_3b10;

const SET_INPUTS_00BA3BA0: u32 = 0x00ba_3ba0;

const SET_EFFECT_00BA3C70: u32 = 0x00ba_3c70;

const EFFECT_INDEX_011F9698: u32 = 0x011f_9698;

const CONSTANT_0101E2BC: u32 = 0x0101_e2bc;

const CONSTANT_01013D84: u32 = 0x0101_3d84;

const MEMBER_RESET_00B58530: u32 = 0x00b5_8530;

const ITEM_DESTRUCT_00BD6570: u32 = 0x00bd_6570;

const LIST_REMOVE_ALL_00B71300: u32 = 0x00b7_1300;

fn map(e: &mut Engine, size: u32, heads: &[(u32, u32)], count: u32) -> u32 {
    let map = e.mem.alloc(0x10);
    let buckets = e.mem.alloc(4 * size.max(1));
    for (index, head) in heads {
        e.mem.set_u32(buckets + 4 * index, *head);
    }
    e.mem.set_u32(map + 4, size);
    e.mem.set_u32(map + 8, buckets);
    e.mem.set_u32(map + 0xc, count);
    map
}

fn walker(e: &mut Engine, next: u32, values: Vec<u32>) {
    let mut index = 0usize;
    e.register_double(next, move |e, a| {
        e.mem.set_u32(a[3], values[index]);
        index += 1;
        let position = if index < values.len() { 1 } else { 0 };
        e.mem.set_u32(a[1], position);
        Ret::default()
    });
}

fn first_rig(e: &mut Engine, heads: &[(u32, u32)], count: u32, values: Vec<u32>) -> (u32,) {
    rig(e);
    e.map(0x011f_9000, 0x1000);
    e.set_global(CLEARED_011F963C, 7u32);
    e.set_global(CLEARED_011F9640, 8u32);
    let first = map(e, 4, heads, count);
    e.register_double(FIRST_MAP_00B585C0, move |_, _| first.into_ret());
    walker(e, FIRST_MAP_STEP_00B57F20, values);
    for callee in [
        MAP_AFTER_WALK_00B601A0,
        VALUE_DESTRUCT_00B595B0,
        MEMORY_DEALLOCATE_00AA4060,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    (first,)
}

fn second_rig(e: &mut Engine, heads: &[(u32, u32)], count: u32, values: Vec<u32>) -> (u32,) {
    let (_,) = first_rig(e, &[], 0, vec![]);
    let second = map(e, 2, heads, count);
    e.register_double(SECOND_MAP_00B58670, move |_, _| second.into_ret());
    walker(e, SECOND_MAP_STEP_00E6E630, values);
    (second,)
}

const PARAM_DELETE: u32 = 0x0e0a_0000;

const PARAM_VTABLE: u32 = 0x0e0b_0000;

fn effect_rig(e: &mut Engine, params: bool) -> (u32, [u32; 2]) {
    rig(e);
    for callee in [
        ARRAY_SET_AT_00BA3AA0,
        EFFECT_DESTRUCT_00BA3D30,
        MEMORY_DEALLOCATE_00AA4060,
        TEXTURE_DESTRUCT_00BA3A00,
        VECTOR_DESTRUCT_00EC5FCE,
        PARAM_DELETE,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    e.put_vtable(PARAM_VTABLE, &[PARAM_DELETE]);
    let this = e.mem.alloc(0xd4);
    let list = e.mem.alloc(8);
    let mut made = [0u32; 2];
    if params {
        for (index, slot) in made.iter_mut().enumerate() {
            let param = e.mem.alloc(8);
            e.mem.set_u32(param, PARAM_VTABLE);
            e.mem.set_u32(list + 4 * index as u32, param);
            *slot = param;
        }
    }
    e.mem.set_u32(this + 0x1c, list);
    let textures = e.mem.alloc(0xc);
    e.mem.set_u32(this + 0x2c, textures);
    (this, made)
}

fn setup_rig(e: &mut Engine) -> (u32, u32) {
    rig(e);
    for page in [
        0x0101_e000u32,
        0x0101_3000,
        0x0120_2000,
        0x011f_9000,
        0x0e0d_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.write(0x0e0d_0000, &[0xcc; 0x1000]);
    e.set_global(CONSTANT_0101E2BC, 0.1f32);
    e.set_global(CONSTANT_01013974, 1000.0f32);
    e.set_global(CONSTANT_01013D84, 0.25f32);
    e.set_global(CONSTANT_012023E0, 0x7f80_0001u32);
    e.set_global(EFFECT_INDEX_011F9698, 2u32);
    let mut next = 0x0e0d_0000u32;
    e.register_double(PARAM_CONSTRUCT_00B8A9E0, move |_, _| {
        next += 0x100;
        next.into_ret()
    });
    for callee in [
        SIZE_ARRAYS_00BA3F90,
        PARAM_INIT_CONSTANT_MAP_00B8AB10,
        PARAM_SET_PIXEL_CONSTANT_00B8A790,
        SET_EFFECT_00BA3C70,
        ARRAY_SET_AT_00BA3AA0,
        SET_INPUT_00BA3B10,
        SET_INPUTS_00BA3BA0,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    let this = e.mem.alloc(0xd4);
    let manager = e.mem.alloc(0x10);
    let effects = e.mem.alloc(0x100);
    e.mem.set_u32(effects + 0xd8 + 8, 0x0e0e_0000);
    e.mem.set_u32(effects + 0xcc, 0x0e0f_0000);
    e.mem.set_u32(manager + 8, effects);
    (this, manager)
}

const CACHED_GEOMETRY_00B587C0: u32 = 0x00b5_87c0;

const MAP_FIND_00A53C30: u32 = 0x00a5_3c30;

const MAP_INSERT_00B57EA0: u32 = 0x00b5_7ea0;

const VALUE_SET_00A5F860: u32 = 0x00a5_f860;

const BATCH_CONSTRUCT_00BD6190: u32 = 0x00bd_6190;

const BATCH_ATTACH_00BD5DD0: u32 = 0x00bd_5dd0;

const LIST_ADD_00B58570: u32 = 0x00b5_8570;

const BATCH_ADD_00BD5D70: u32 = 0x00bd_5d70;

const BATCH_FINISH_00BD5E40: u32 = 0x00bd_5e40;

const LIST_ADD_00B584E0: u32 = 0x00b5_84e0;

const GRID_SIZE_011F9654: u32 = 0x011f_9654;

const RENDERER_011F9644: u32 = 0x011f_9644;

const CAMERA_011F917C: u32 = 0x011f_917c;

const BORROW_RENDERED_TEXTURE_00BA3840: u32 = 0x00ba_3840;

const RETURN_RENDERED_TEXTURE_00BA39A0: u32 = 0x00ba_39a0;

const TEXTURE_SET_00BA37F0: u32 = 0x00ba_37f0;

const MANAGER_TEXTURE_00B54090: u32 = 0x00b5_4090;

const MAP: u32 = 0x0e10_0000;

const RENDERER_VTABLE: u32 = 0x0e11_0000;

const RENDERER_SLOT: u32 = 0x0e12_0000;

const OBJECT_SLOT: u32 = 0x0e13_0000;

fn batch_rig(e: &mut Engine, geometry: u32, grid: u32) {
    e.map(0x011f_9000, 0x1000);
    e.set_global(GRID_SIZE_011F9654, grid);
    e.mem.map(MAP, 0x100);
    e.register_double(CACHED_GEOMETRY_00B587C0, move |_, _| geometry.into_ret());
    e.register(FIRST_MAP_00B585C0, |_, _| MAP.into_ret());
    e.register(MAP_FIND_00A53C30, |_, _| 0u32.into_ret());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    for target in [
        VALUE_SET_00A5F860,
        MAP_INSERT_00B57EA0,
        BATCH_ATTACH_00BD5DD0,
        LIST_ADD_00B58570,
        RENDERER_SLOT,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(BATCH_CONSTRUCT_00BD6190, |e, a| {
        e.mem.set_u32(a[0], 0x77);
        e.mem.set_u16(a[0] + 0xc, 3);
        e.mem.set_u16(a[0] + 0xe, 0);
        a[0].into_ret()
    });
    let renderer = e.mem.alloc(4);
    e.mem.set_u32(renderer, RENDERER_VTABLE);
    e.mem.map(RENDERER_VTABLE, 0x100);
    e.mem.set_u32(RENDERER_VTABLE + 0xdc, RENDERER_SLOT);
    e.set_global(RENDERER_011F9644, renderer);
}

fn finds(e: &mut Engine, value: u32) {
    e.register_double(MAP_FIND_00A53C30, move |e, a| {
        e.mem.set_u32(a[2], value);
        1u32.into_ret()
    });
}

fn key(e: &mut Engine) -> u32 {
    let key = e.mem.alloc(0xc);
    for (i, word) in [0x11u32, 0x22, 0x33].iter().enumerate() {
        e.mem.set_u32(key + 4 * i as u32, *word);
    }
    key
}

fn batch(e: &mut Engine, cell: u32, size: u16, used: u16) -> u32 {
    let batch = e.mem.alloc(0x28);
    e.mem.set_u16(batch + 0xc, size);
    e.mem.set_u16(batch + 0xe, used);
    e.mem.set_u32(batch + 0x24, cell);
    batch
}

fn list(e: &mut Engine, slot: u32, items: &[u32]) {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, next);
        e.mem.set_u32(node + 8, *item);
        next = node;
    }
    e.mem.set_u32(slot, next);
}

fn points_rig(e: &mut Engine, room: u16) -> (u32, u32, u32) {
    batch_rig(e, 0x500, 1);
    let batch = batch(e, 1, room, 0);
    let value = e.mem.alloc(0x28);
    list(e, value + 0xc, &[batch]);
    finds(e, value);
    for target in [
        BATCH_ADD_00BD5D70,
        BATCH_FINISH_00BD5E40,
        LIST_ADD_00B584E0,
        OBJECT_SLOT,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 0xbc, OBJECT_SLOT);
    let object = e.mem.alloc(4);
    e.mem.set_u32(object, vtable);
    (value, batch, object)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::animation::ANIMATION)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::misc_arrays::MISC_ARRAYS)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b5_a410, projection::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.set_global(HALF_01016248, 0x7fa0_0000u32);
            let this = e.mem.alloc(0x74);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_pair() {
    Diff::new(entry!(0x00b5_a590, projection::construct_pair(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0xd4);
            e.mem.write(this, &[0xcc; 0xd4]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear() {
    Diff::new(entry!(0x00b5_9890, projection::clear()))
        .with(check)
        .setup(|e, _| {
            let (_first,) = first_rig(e, &[(2, 0x99)], 3, vec![0x1000, 0, 0x3000]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_9890, projection::clear()))
        .with(check)
        .setup(|e, _| {
            let (_first,) = first_rig(e, &[], 5, vec![]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_9890, projection::clear()))
        .with(check)
        .setup(|e, _| {
            let (_,) = first_rig(e, &[(0, 0x99)], 0, vec![]);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn update_entries() {
    Diff::new(entry!(0x00b5_9940, projection::update_entries()))
        .with(check)
        .setup(|e, _| {
            let (_second,) = second_rig(e, &[(1, 0x99)], 1, vec![]);
            let value = object(e, 1);
            let members: Vec<u32> = (0..5).map(|_| object(e, 1)).collect();
            for (offset, member) in [0x08u32, 0x18, 0x20, 0x1c, 0x24].iter().zip(&members) {
                e.mem.set_u32(value + offset, *member);
            }
            e.mem.set_u32(value + 0x10, 0x5555);
            walker(e, SECOND_MAP_STEP_00E6E630, vec![value]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_9940, projection::update_entries()))
        .with(check)
        .setup(|e, _| {
            let (_,) = second_rig(e, &[(0, 0x99)], 0, vec![]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_9940, projection::update_entries()))
        .with(check)
        .setup(|e, _| {
            let (_second,) = second_rig(e, &[], 2, vec![]);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b5_9c20, projection::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _params) = effect_rig(e, true);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_pair() {
    Diff::new(entry!(0x00b5_a110, projection::destroy_pair(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _params) = effect_rig(e, true);
            let texture = e.mem.alloc(0x10);
            let textures = e.mem.u32(this + 0x2c);
            e.mem.set_u32(textures + 8, texture);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(0x00b5_9cb0, projection::update(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(PARAM_SET_PIXEL_CONSTANT_00B8A790, |_, _| Ret::default());
            let this = e.mem.alloc(0x74);
            let list = e.mem.alloc(4);
            e.mem.set_u32(list, 0x0e0c_0000);
            e.mem.set_u32(this + 0x1c, list);
            for (index, offset) in (0x58u32..=0x70).step_by(4).enumerate() {
                e.mem.set_f32(this + offset, index as f32 + 1.0);
            }
            e.mem.set_u32(this + 0x70, 0x7f80_0003);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn active() {
    Diff::new(entry!(0x00b5_9d10, projection::active(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            let this = e.mem.alloc(0x74);
            e.mem.set_f32(this + 0x58, 0.5);
            e.mem.set_f32(this + 0x6c, 0.5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_9d10, projection::active(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            let this = e.mem.alloc(0x74);
            e.mem.set_f32(this + 0x58, 0.5);
            e.mem.set_f32(this + 0x6c, 0.5);
            e.set_global(ENABLED_011F968C, 1u8);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn active_pair() {
    Diff::new(entry!(0x00b5_a3f0, projection::active_pair(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            let this = e.mem.alloc(0x74);
            e.mem.set_f32(this + 0x58, 0.5);
            e.mem.set_f32(this + 0x6c, 0.5);
            e.set_global(ENABLED_011F968C, 1u8);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00b5_a4a0, projection::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, manager) = setup_rig(e);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_pair() {
    Diff::new(entry!(0x00b5_a720, projection::setup_pair(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, manager) = setup_rig(e);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_entries() {
    Diff::new(entry!(0x00b5_95b0, projection::destroy_entries(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            for callee in [
                MEMBER_RESET_00B58530,
                ITEM_DESTRUCT_00BD6570,
                LIST_REMOVE_ALL_00B71300,
                MEMORY_DEALLOCATE_00AA4060,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x20);
            let pointer = object(e, 1);
            e.mem.set_u32(this + 0x18, pointer);
            let second = e.mem.alloc(0xc);
            let first = e.mem.alloc(0xc);
            e.mem.set_u32(first, second);
            e.mem.set_u32(first + 8, 0x5000);
            e.mem.set_u32(this + 0xc, first);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_95b0, projection::destroy_entries(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let later = object(e, 2);
            e.register_double(MEMBER_RESET_00B58530, move |e, a| {
                e.mem.set_u32(a[0] - 4, later);
                Ret::default()
            });
            e.register(LIST_REMOVE_ALL_00B71300, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn insert() {
    Diff::new(entry!(0x00b5_96a0, projection::insert(Ptr, u32, Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            batch_rig(e, 0, 4);
            let key = key(e);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x1234);
            args![key, 0u32, out, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_96a0, projection::insert(Ptr, u32, Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            batch_rig(e, 0x500, 4);
            let cell = 0x0006_0002u32;
            let full = batch(e, cell, 2, 2);
            let other = batch(e, 0x0006_0006, 5, 1);
            let roomy = batch(e, cell, 5, 1);
            let value = e.mem.alloc(0x28);
            list(e, value + 0xc, &[full, other, roomy]);
            finds(e, value);
            let key = key(e);
            let out = e.mem.alloc(4);
            let position = 0x0005_fffdu32;
            args![key, position, out, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_96a0, projection::insert(Ptr, u32, Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            batch_rig(e, 0x500, 1);
            let key = key(e);
            let out = e.mem.alloc(4);
            e.set_global(CLEARED_011F963C, 7u32);
            args![key, 0x0009_0009u32, out, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_96a0, projection::insert(Ptr, u32, Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            batch_rig(e, 0x500, 1);
            let full = batch(e, 1, 4, 4);
            let value = e.mem.alloc(0x28);
            list(e, value + 0xc, &[full]);
            finds(e, value);
            let key = key(e);
            let out = e.mem.alloc(4);
            args![key, 0u32, out, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn append() {
    Diff::new(entry!(
        0x00b5_9ae0,
        projection::append(u32, u32, u32, Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (_value, _batch, object) = points_rig(e, 5);
        let key = key(e);
        let points = e.mem.alloc(24);
        for (i, v) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
            e.mem.set_f32(points + 4 * i as u32, *v);
        }
        let values = e.mem.alloc(8);
        e.mem.set_f32(values, 7.0);
        e.mem.set_f32(values + 4, 8.0);
        e.register_double(BATCH_ADD_00BD5D70, |e, a| {
            let first = e.mem.u32(a[1]);
            let last = e.mem.u32(a[1] + 12);
            e.mem.set_u32(0x011f_9f00, first);
            e.mem.set_u32(0x011f_9f04, last);
            Ret::default()
        });
        e.set_global(CLEARED_011F9640, 1u32);
        args![0u32, 0x99u32, object, key, points, values, 0x0001_0002u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_9ae0,
        projection::append(u32, u32, u32, Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (value, _, object) = points_rig(e, 5);
        let key = key(e);
        let points = e.mem.alloc(12);
        let values = e.mem.alloc(4);
        e.mem.set_u32(values, 0x7f80_0001);
        e.register_double(BATCH_ADD_00BD5D70, |e, a| {
            let word = e.mem.u32(a[1] + 12);
            e.mem.set_u32(0x011f_9f04, word);
            Ret::default()
        });
        list(e, value + 0x1c, &[0x98, 0x99]);
        args![0u32, 0x99u32, object, key, points, values, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b5_9ae0,
        projection::append(u32, u32, u32, Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        batch_rig(e, 0, 1);
        let key = key(e);
        args![0u32, 0u32, 0u32, key, 0u32, 0u32, 3u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn update_pair() {
    Diff::new(entry!(0x00b5_a220, projection::update_pair(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x0101_6000, 0x1000);
            e.set_global(HALF_01016248, 0.5f32);
            let camera = e.mem.alloc(0x100);
            e.mem.set_f32(camera + 0xec, 2.0);
            e.mem.set_f32(camera + 0xf0, 10.0);
            e.set_global(CAMERA_011F917C, camera);
            let this = e.mem.alloc(0xa0);
            let params = e.mem.alloc(8);
            e.mem.set_u32(params, 0x100);
            e.mem.set_u32(params + 4, 0x200);
            e.mem.set_u32(this + 0x1c, params);
            for i in 0..16u32 {
                e.mem.set_f32(this + 0x5c + 4 * i, i as f32);
            }
            e.mem.set_u32(this + 0x8c, 0x7f80_0001);
            e.register(PARAM_SET_PIXEL_CONSTANT_00B8A790, |_, _| Ret::default());
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn borrow() {
    Diff::new(entry!(0x00b5_a340, projection::borrow(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0xd4);
            let textures = e.mem.alloc(0x10);
            e.mem.set_u32(textures + 8, 0x4242);
            e.mem.set_u32(this + 0x2c, textures);
            for target in [
                BORROW_RENDERED_TEXTURE_00BA3840,
                RETURN_RENDERED_TEXTURE_00BA39A0,
                TEXTURE_SET_00BA37F0,
            ] {
                e.register(target, |_, _| Ret::default());
            }
            e.register(MANAGER_TEXTURE_00B54090, |_, _| 0x5150u32.into_ret());
            e.mem.map(0x0e20_0000, 0x10);
            e.register(ARRAY_SET_AT_00BA3AA0, |e, a| {
                let word = e.mem.u32(a[2]);
                e.mem.set_u32(0x0e20_0000 + 4 * a[1], word);
                Ret::default()
            });
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn give_back() {
    Diff::new(entry!(0x00b5_a3a0, projection::give_back(Ptr)))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0xd4);
            let textures = e.mem.alloc(0x10);
            e.mem.set_u32(textures + 8, 0x4242);
            e.mem.set_u32(this + 0x2c, textures);
            for target in [
                BORROW_RENDERED_TEXTURE_00BA3840,
                RETURN_RENDERED_TEXTURE_00BA39A0,
                TEXTURE_SET_00BA37F0,
            ] {
                e.register(target, |_, _| Ret::default());
            }
            e.register(MANAGER_TEXTURE_00B54090, |_, _| 0x5150u32.into_ret());
            e.mem.map(0x0e20_0000, 0x10);
            e.register(ARRAY_SET_AT_00BA3AA0, |e, a| {
                let word = e.mem.u32(a[2]);
                e.mem.set_u32(0x0e20_0000 + 4 * a[1], word);
                Ret::default()
            });
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn unused() {
    Diff::new(entry!(
        0x00b5_a8c0,
        projection::unused(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .setup(|_, _| args![0u32, 1u32, 2u32, 3u32, 4u32, 5u32, 6u32].to_vec())
    .with(check)
    .run()
    .assert_same();
}

fn view_rig(e: &mut Engine, depth: f32, corners: [f32; 4]) {
    for page in [
        0x011f_9000u32,
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(MINUS_ONE_01012054, -1.0f32);
    e.set_global(HALF_DOUBLE_01011588, 0.5f64);
    e.set_global(HALF_01016248, 0.5f32);
    e.set_global(SCALE_01017870, 0.3f32);
    let view = e.mem.alloc(0x110);
    let matrix = [
        1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, depth,
    ];
    for (i, v) in matrix.iter().enumerate() {
        e.mem.set_f32(view + 0x9c + 4 * i as u32, *v);
    }
    for (i, v) in corners.iter().enumerate() {
        e.mem.set_f32(view + 0x100 + 4 * i as u32, *v);
    }
    e.set_global(VIEW_011F9684, view);
    e.register(MEMCPY_00EC44D0, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.register(SQRT_00EC6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
}

#[test]
fn project() {
    for (y, height) in [(-4.0f32, 3.0f32), (3.0, 2.0), (0.25, 0.125)] {
        Diff::new(entry!(0x00b5_9d30, projection::project(Ptr, Ptr, Ptr)))
            .with(check)
            .setup(move |e, _| {
                view_rig(e, 1.3, [0.12, 0.83, 0.94, 0.07]);
                let view = e.global::<u32>(VIEW_011F9684);
                for (row, values) in [
                    (0, [0.91f32, -0.13, 1.37, 0.21]),
                    (1, [-0.17, 1.21, -0.82, 0.32]),
                    (3, [0.11, -0.09, 0.18, 1.3]),
                ] {
                    for (i, value) in values.into_iter().enumerate() {
                        e.mem.set_f32(view + 0x9c + 16 * row + 4 * i as u32, value);
                    }
                }
                let p = e.mem.alloc(16);
                for (i, value) in [0.29, y, -0.31, height].into_iter().enumerate() {
                    e.mem.set_f32(p + 4 * i as u32, value);
                }
                vec![p, e.mem.alloc(8), e.mem.alloc(4)]
            })
            .run()
            .assert_same();
    }
    for (depth, x) in [
        (1.17f32, 0.517f32),
        (-1.0, 2.0),
        (-1.0, -3.0),
        (-1.0, 0.0),
        (1.0, 4.0),
    ] {
        Diff::new(entry!(0x00b5_9d30, projection::project(Ptr, Ptr, Ptr)))
            .with(check)
            .setup(move |e, _| {
                view_rig(e, depth, [0.0, 1.0, 1.0, 0.0]);
                let view = e.global::<u32>(VIEW_011F9684);
                e.mem.set_f32(view + 0xa4, 0.713);
                let p = e.mem.alloc(16);
                for (i, v) in [x, -0.553, 0.247, 0.581].iter().enumerate() {
                    e.mem.set_f32(p + 4 * i as u32, *v);
                }
                vec![p, e.mem.alloc(8), e.mem.alloc(4)]
            })
            .run()
            .assert_same();
    }
}
