use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{accumulator_passes, SHADER};

use accumulator_passes::BSShaderAccumulator;
use engine_core::types::NiTPointerMap;
use std::cell::RefCell;
use std::rc::Rc;
const PERSISTENT_LIST_VTABLE: u32 = 0x010b_7dc0;

const PERSISTENT_LIST_CLEAR: u32 = 0x00b6_3e90;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const BASE_CONSTRUCTOR: u32 = 0x00a9_b480;

const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;

const RENDER_PASS_CONSTRUCTOR: u32 = 0x00ba_8ec0;

const ALLOCATE_BUCKETS: u32 = 0x00aa_1070;

const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;

const OPERATOR_NEW: u32 = 0x00aa_13e0;

const INSTANCE_RENDERER_CONSTRUCTOR: u32 = 0x00bd_9120;

const BATCH_RENDERER_CONSTRUCTOR: u32 = 0x00b9_a5b0;

const POINTER_LIST_REMOVE_ALL: u32 = 0x00b7_1300;

const SILHOUETTE_CHANNEL: u32 = 0x0101_7870;

const TLS_WORD_2BC: u32 = 0x2bc;

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn accumulator_engine(e: &mut Engine, fail: u32) {
    e.register(BASE_CONSTRUCTOR, |_, _| ret(0));
    e.register(VECTOR_CONSTRUCTOR_ITERATOR, |_, _| ret(0));
    e.register(RENDER_PASS_CONSTRUCTOR, |_, _| ret(0));
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(IMPORT_INITIALIZE_CRITICAL_SECTION, |_, _| ret(0));
    e.register(ALLOCATE_BUCKETS, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(MEMORY_ALLOCATE, move |e, a| {
        if a[1] == fail {
            ret(0)
        } else {
            ret(e.mem.alloc(a[1]))
        }
    });
    e.register_double(OPERATOR_NEW, move |e, a| {
        if a[0] == fail {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0]))
        }
    });
    e.register(INSTANCE_RENDERER_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(BATCH_RENDERER_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(POINTER_LIST_REMOVE_ALL, |_, _| ret(0));
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
    e.map(0x0101_7000, 0x1000);
    e.mem.set_u32(SILHOUETTE_CHANNEL, 0x3e99_999a);
}

const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;

const LOCK_ENTER: u32 = 0x0040_fbf0;

const RENDER_HOLDER: u32 = 0x011f_4748;

const TEXTURE_MANAGER: u32 = 0x011f_91a8;

const IMAGE_SPACE_MANAGER: u32 = 0x011f_91ac;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const BATCH_STOP_GROUPING_ALPHAS: u32 = 0x00b9_aec0;

const BATCH_START_GROUPING_ALPHAS: u32 = 0x00b9_ac80;

const BATCH_CLEAR_PASSES: u32 = 0x00b9_9bc0;

const BATCH_HAS_LISTED_PASS: u32 = 0x00b9_8970;

const BATCH_NEXT_LIST: u32 = 0x00b9_a090;

const BATCH_RENDER_LIST: u32 = 0x00b9_a120;

const BATCH_RENDER_LIST_00B9A3C0: u32 = 0x00b9_a3c0;

const BATCH_SORT_ALPHAS: u32 = 0x00b9_9a10;

const BATCH_END_PASS: u32 = 0x00b9_88e0;

const BATCH_RENDER_PASS_IMMEDIATELY: u32 = 0x00b9_94f0;

const BATCH_GROUP_DISTANCE: u32 = 0x00b9_8c80;

const BATCH_RENDER_NEXT_ALPHA: u32 = 0x00b9_af60;

const GEOMETRY_GROUP_DESTRUCTOR: u32 = 0x00b9_a410;

const GEOMETRY_GROUP_RESET: u32 = 0x00b9_a490;

const GEOMETRY_GROUP_RENDER_00B9A4D0: u32 = 0x00b9_a4d0;

const SHORT_LIST_CLEAR: u32 = 0x00b6_4ec0;

const QUERY_DESTRUCTOR: u32 = 0x00c4_ed40;

const QUERY_RESULT_00C4EE40: u32 = 0x00c4_ee40;

const QUERY_RESULT_00C4EDF0: u32 = 0x00c4_edf0;

const QUERY_CONSTRUCTOR: u32 = 0x00c4_ecf0;

const QUERY_BEGIN: u32 = 0x00c4_ed70;

const QUERY_END: u32 = 0x00c4_edb0;

const SUN_PIXELS_010737C8: u32 = 0x0107_37c8;

const LIGHTING_00BBB840: u32 = 0x00bb_b840;

const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const IMPORT_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

const ROOM_MAP_REMOVE_ALL: u32 = 0x00b6_01a0;

const IMAGE_SPACE_TEXTURE_GET_RENDERED: u32 = 0x00ba_3770;

const IMAGE_SPACE_TEXTURE_SET: u32 = 0x00ba_37a0;

const TEXTURE_MANAGER_RETURN_RENDERED: u32 = 0x00b6_da10;

const GET_NORMALS_TEXTURE: u32 = 0x00bd_9380;

const RENDER_TARGET_OF: u32 = 0x00b6_b260;

const SET_RENDER_TARGET: u32 = 0x00b6_b8d0;

const RENDERER_CLEAR: u32 = 0x00b6_b790;

const STATE_RESET_00B98380: u32 = 0x00b9_8380;

const CURRENT_RENDERED_TEXTURE: u32 = 0x00b4_f530;

const HALF: u32 = 0x0101_6248;

const GET_SHADER: u32 = 0x00b5_5560;

const DEBUG_SET_TEXTURE: u32 = 0x00bd_22c0;

const SHADER_SETUP_00B7A870: u32 = 0x00b7_a870;

const HOLDER_METHOD_004E9BB0: u32 = 0x004e_9bb0;

const RENDER_PASS_DESTRUCTOR: u32 = 0x00ba_8cd0;

const NO_DISTANCE: u32 = 0x0101_5f5c;

const NO_DISTANCE_DOUBLE: u32 = 0x0102_41b0;

const ACCUMULATOR_BASE_DESTRUCTOR: u32 = 0x00a9_b4a0;

const FREE_BUCKETS: u32 = 0x00aa_10f0;

const INSTANCE_RENDERER_DESTRUCTOR: u32 = 0x00bd_9150;

const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;

const VOLUME_LIST_REMOVE: u32 = 0x00e7_db70;

const LIST_NODE_ALLOCATE: u32 = 0x0043_a010;

const CREATE_RENDER_PASS_TREE: u32 = 0x00b6_3420;

const PASS_TREE_TAKE: u32 = 0x0066_b0d0;

const DECAL_PASS: u32 = 0x00b6_4e30;

const SET_ALPHA_BLEND_ENABLE: u32 = 0x00b9_7fa0;

const SET_CLIP_PLANES: u32 = 0x00b9_8280;

const TEXTURE_MANAGER_BORROW: u32 = 0x00b6_e110;

const IMAGE_SPACE_RENDER_EFFECT: u32 = 0x00b9_7550;

const QUIET: &[u32] = &[
    BATCH_STOP_GROUPING_ALPHAS,
    BATCH_START_GROUPING_ALPHAS,
    BATCH_CLEAR_PASSES,
    BATCH_HAS_LISTED_PASS,
    BATCH_NEXT_LIST,
    BATCH_RENDER_LIST,
    BATCH_RENDER_LIST_00B9A3C0,
    BATCH_SORT_ALPHAS,
    BATCH_END_PASS,
    BATCH_RENDER_PASS_IMMEDIATELY,
    BATCH_RENDER_NEXT_ALPHA,
    GEOMETRY_GROUP_DESTRUCTOR,
    GEOMETRY_GROUP_RESET,
    GEOMETRY_GROUP_RENDER_00B9A4D0,
    SHORT_LIST_CLEAR,
    QUERY_DESTRUCTOR,
    QUERY_RESULT_00C4EE40,
    QUERY_RESULT_00C4EDF0,
    QUERY_BEGIN,
    QUERY_END,
    MEMORY_DEALLOCATE,
    LIGHTING_00BBB840,
    IMPORT_ENTER_CRITICAL_SECTION,
    IMPORT_LEAVE_CRITICAL_SECTION,
    IMPORT_DELETE_CRITICAL_SECTION,
    ROOM_MAP_REMOVE_ALL,
    IMAGE_SPACE_TEXTURE_GET_RENDERED,
    IMAGE_SPACE_TEXTURE_SET,
    TEXTURE_MANAGER_RETURN_RENDERED,
    GET_NORMALS_TEXTURE,
    RENDER_TARGET_OF,
    SET_RENDER_TARGET,
    RENDERER_CLEAR,
    STATE_RESET_00B98380,
    CURRENT_RENDERED_TEXTURE,
    GET_SHADER,
    DEBUG_SET_TEXTURE,
    SHADER_SETUP_00B7A870,
    HOLDER_METHOD_004E9BB0,
    RENDER_PASS_DESTRUCTOR,
    RENDER_PASS_CONSTRUCTOR,
    POINTER_LIST_REMOVE_ALL,
    FREE_BUCKETS,
    INSTANCE_RENDERER_DESTRUCTOR,
    VECTOR_DESTRUCTOR_ITERATOR,
    VOLUME_LIST_REMOVE,
    ACCUMULATOR_BASE_DESTRUCTOR,
    CREATE_RENDER_PASS_TREE,
    PASS_TREE_TAKE,
    DECAL_PASS,
    SET_ALPHA_BLEND_ENABLE,
    SET_CLIP_PLANES,
    TEXTURE_MANAGER_BORROW,
    IMAGE_SPACE_RENDER_EFFECT,
    QUERY_CONSTRUCTOR,
    MEMORY_ALLOCATE,
    LIST_NODE_ALLOCATE,
    LOCK_ENTER,
    IMPORT_INTERLOCKED_DECREMENT,
    BATCH_GROUP_DISTANCE,
    0x0066_00a4,
    0x0066_0004,
];

fn engine(e: &mut Engine, count: u32) -> (Ptr<BSShaderAccumulator>,) {
    for (page, size) in [
        (0x0101_5000, 0x2000),
        (0x0102_4000, 0x1000),
        (0x0107_3000, 0x1000),
        (0x0109_9000, 0x1000),
        (0x011a_9000, 0x1000),
        (0x011c_5000, 0x1000),
        (0x011f_4000, 0xc000),
    ] {
        e.map(page, size);
    }
    for &addr in QUIET {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(LIST_NODE_ALLOCATE, |e, _| e.mem.alloc(0xc).into_ret());
    e.register(LOCK_ENTER, |e, _| {
        let count = e.mem.u32(NODE_POOL_LOCK_COUNT) + 1;
        e.mem.set_u32(NODE_POOL_LOCK_COUNT, count);
        Ret::default()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(BATCH_GROUP_DISTANCE, |_, _| f64::from(f32::MIN).into_ret());
    e.mem.set_u32(NO_DISTANCE, f32::MIN.to_bits());
    e.mem.set_f64(NO_DISTANCE_DOUBLE, f64::from(f32::MIN));
    let this = e.new_object::<BSShaderAccumulator>();
    let base = this.addr();
    for i in 0..count {
        let renderer = e.mem.alloc(0x98);
        e.mem.set_u32(base + 0x174 + i * 4, renderer);
    }
    e.set(this, BSShaderAccumulator::uiBatchRendererCount, count);
    for slot in [0x17c, 0x180, 0x184, 0x188] {
        let block = e.mem.alloc(8);
        e.mem.set_u32(base + slot, block);
    }
    let camera = e.mem.alloc(0x110);
    e.mem.set_u32(base + 8, camera);
    let holder = e.mem.alloc(0x210);
    let vtable = e.mem.alloc(0x190);
    for slot in [0xac, 0xb4, 0x18c] {
        e.mem.set_u32(vtable + slot, 0x0069_0000 + slot);
        e.register(0x0069_0000 + slot, |_, _| Ret::default());
    }
    e.mem.set_u32(holder, vtable);
    e.mem.set_u32(RENDER_HOLDER, holder);
    let accumulator_vtable = e.mem.alloc(0xa8);
    e.mem.set_u32(accumulator_vtable + 0xa4, 0x0066_00a4);
    e.mem.set_u32(base, accumulator_vtable);
    (this,)
}

fn renderer(e: &Engine, this: Ptr<BSShaderAccumulator>, i: u32) -> u32 {
    e.mem.u32(this.addr() + 0x174 + i * 4)
}

fn sun_query(
    e: &mut Engine,
    this: Ptr<BSShaderAccumulator>,
    index: u32,
    state: u8,
    count: u32,
) -> u32 {
    let test = this.addr() + index * 0x14;
    e.mem.set_u32(test + 0x48, 0x7700);
    e.mem.set_u8(test + 0x4c, 1);
    e.register_double(QUERY_RESULT_00C4EE40, move |e, a| {
        e.mem.set_u32(a[1], count);
        u32::from(state).into_ret()
    });

    test
}

fn volume(e: &mut Engine, this: Ptr<BSShaderAccumulator>, reference: u32) -> u32 {
    let volume = e.mem.alloc(0x20);
    e.mem.set_u32(volume + 0x10, reference);
    let node = e.mem.alloc(0xc);
    e.mem.set_u32(node + 8, volume);
    let head = e.mem.u32(this.addr() + 0x140);
    e.mem.set_u32(node, head);
    if head != 0 {
        e.mem.set_u32(head + 4, node);
    } else {
        e.mem.set_u32(this.addr() + 0x144, node);
    }
    e.mem.set_u32(this.addr() + 0x140, node);
    let count = e.mem.u32(this.addr() + 0x148) + 1;
    e.mem.set_u32(this.addr() + 0x148, count);
    volume
}

const MAP_BASE_VTABLE: u32 = 0x010a_dfbc;

const MAP_VTABLE: u32 = 0x010a_dfd8;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;

const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;

const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;

const SET_NAME: u32 = 0x00a5_b950;

const UPDATE_00A59C60: u32 = 0x00a5_9c60;

const FIXED_STRING_EMPTY_0109B220: u32 = 0x0109_b220;

const ROOM_MAP_GET_AT: u32 = 0x00b6_3170;

const ROOM_MAP_SET_AT: u32 = 0x00a5_d320;

const REGISTER_00B64020: u32 = 0x00b6_4020;

const LIMIT_0101E2C0: u32 = 0x0101_e2c0;

const PASS_STATE_00B97FA0: u32 = 0x00b9_7fa0;

const COUNTER_011FF9F0: u32 = 0x011f_f9f0;

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const FLAG_011AD80E: u32 = 0x011a_d80e;

const LIST_NEW_NODE: u32 = 0x0043_a010;

const SHADER_FLAGS_011F91D8: u32 = 0x011f_91d8;

fn rig(e: &mut Engine) {
    e.map(0x011f_4000, 0x1000);
    e.map(0x011f_9000, 0x1000);
    e.map(0x011a_d000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    e.map(0x011f_f000, 0x1000);
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
}

fn accumulator(e: &mut Engine) -> (u32, u32) {
    let this = e.mem.alloc(0x210);
    let renderer = e.mem.alloc(0x98);
    e.mem.set_u32(this + 0x174, renderer);
    e.mem.set_u32(this + 0x18c, 1);
    for offset in [0x17cu32, 0x180, 0x184, 0x188] {
        let array = e.mem.alloc(8);
        e.mem.set_u32(this + offset, array);
    }
    e.register(BATCH_NEXT_LIST, |_, _| Ret::default());
    e.register(BATCH_END_PASS, |_, _| Ret::default());
    e.register(SHORT_LIST_CLEAR, |_, _| Ret::default());
    (this, renderer)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::draw_f::DRAW_F)
        .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn destroy_cache() {
    Diff::new(entry!(0x00b6_56b0, accumulator_passes::destroy_cache(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0x14);
            for (off, value) in [(0, 1u32), (4, 0x40), (8, 0x80), (0xc, 0xc0), (0x10, 0x100)] {
                e.mem.set_u32(this + off, value);
            }
            e.register_double(PERSISTENT_LIST_CLEAR, |e, a| {
                assert_eq!(e.mem.u32(a[0]), PERSISTENT_LIST_VTABLE);
                (e.mem.u32(a[0] + 0xc) + e.mem.u32(a[0] + 4)).into_ret()
            });
            [this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(
        0x00b6_60d0,
        accumulator_passes::construct(
            Ptr<BSShaderAccumulator>,
            u32,
            u32,
            u32,
        ) -> Ptr<BSShaderAccumulator>
    ))
    .with(check)
    .setup(|e, _| {
        accumulator_engine(e, u32::MAX);
        let this = e.new_object::<BSShaderAccumulator>();
        let base = this.addr();
        for off in (0x04..0x280).step_by(4) {
            e.mem.set_u32(base + off, 0xdead_beef);
        }
        e.mem.set_u32(base + 0x198, 0);
        e.mem.set_u32(base + 0x1a0, 0);
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_WORD_2BC, 7);
        [base, 0x55, 1, 9].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_60d0,
        accumulator_passes::construct(
            Ptr<BSShaderAccumulator>,
            u32,
            u32,
            u32,
        ) -> Ptr<BSShaderAccumulator>
    ))
    .with(check)
    .setup(|e, _| {
        accumulator_engine(e, 0x98);
        let this = e.new_object::<BSShaderAccumulator>();
        let base = this.addr();
        let light = e.mem.alloc(8);
        let target = e.mem.alloc(8);
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable + 4, 0x0077_0001);
        e.register(0x0077_0001, |_, _| ret(0));
        e.mem.set_u32(light, vtable);
        e.mem.set_u32(light + 4, 1);
        e.mem.set_u32(target, vtable);
        e.mem.set_u32(target + 4, 3);
        e.register_double(INSTANCE_RENDERER_CONSTRUCTOR, move |e, a| {
            e.mem.set_u32(base + 0x1a0, light);
            e.mem.set_u32(base + 0x198, target);
            ret(a[0])
        });
        e.mem.set_u32(SILHOUETTE_CHANNEL, 0x7f80_0001);
        [base, 0x55, 2, 3].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_60d0,
        accumulator_passes::construct(
            Ptr<BSShaderAccumulator>,
            u32,
            u32,
            u32,
        ) -> Ptr<BSShaderAccumulator>
    ))
    .with(check)
    .setup(|e, _| {
        accumulator_engine(e, u32::MAX);
        let this = e.new_object::<BSShaderAccumulator>();
        let base = this.addr();
        [base, 0x66, 2, 5].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_60d0,
        accumulator_passes::construct(
            Ptr<BSShaderAccumulator>,
            u32,
            u32,
            u32,
        ) -> Ptr<BSShaderAccumulator>
    ))
    .with(check)
    .setup(|e, _| {
        accumulator_engine(e, 4);
        let this = e.new_object::<BSShaderAccumulator>();
        [this.addr(), 0, 3, 1].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn stop_grouping() {
    Diff::new(entry!(
        0x00b6_3090,
        accumulator_passes::stop_grouping(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 2);
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_WORD_2BC, 3);
        [this.addr()].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn start_grouping() {
    Diff::new(entry!(
        0x00b6_3500,
        accumulator_passes::start_grouping(Ptr<BSShaderAccumulator>, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        e.mem.set_u8(this.addr() + 0x31, 1);
        [this.addr(), 0x5000, 1].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn collect_query() {
    for (index, state, count) in [
        (1, 1, 751),
        (2, 1, 3000),
        (0, 1, 0),
        (0, 0, 5),
        (0, 2, 5),
        (3, 1, 3),
    ] {
        Diff::new(entry!(
            0x00b6_3540,
            accumulator_passes::collect_query(Ptr<BSShaderAccumulator>, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            let (this,) = engine(e, 1);
            e.mem.set_f64(SUN_PIXELS_010737C8, 1500.27);
            if index < 3 {
                sun_query(e, this, index, state, count);
            }
            vec![this.addr(), index]
        })
        .run()
        .assert_same();
    }
}
#[test]
fn reset_groups() {
    Diff::new(entry!(
        0x00b6_3b90,
        accumulator_passes::reset_groups(Ptr<BSShaderAccumulator>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 2);
        let (a, b) = (renderer(e, this, 0), renderer(e, this, 1));
        e.mem.set_u32(a + 0x3c + 8, 0xa0);
        e.mem.set_u32(b + 0x3c + 8, 0xb0);
        [this.addr(), 2].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn return_fog_texture() {
    Diff::new(entry!(
        0x00b6_3d10,
        accumulator_passes::return_fog_texture(Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_,) = engine(e, 1);
        let this = e.mem.alloc(0x9c);
        let holder = e.mem.alloc(0xc);
        e.mem.set_u32(this + 0x98, holder);
        e.mem.set_u32(TEXTURE_MANAGER, 0x7777);
        [this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_3d10,
        accumulator_passes::return_fog_texture(Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_,) = engine(e, 1);
        let this = e.mem.alloc(0x9c);
        let holder = e.mem.alloc(0xc);
        e.mem.set_u32(this + 0x98, holder);
        e.mem.set_u32(TEXTURE_MANAGER, 0x7777);
        e.mem.set_u32(holder + 8, 0x5500);
        [this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_3d10,
        accumulator_passes::return_fog_texture(Ptr)
    ))
    .with(check)
    .setup(|e, _| {
        let (_,) = engine(e, 1);
        let this = e.mem.alloc(0x9c);
        let holder = e.mem.alloc(0xc);
        e.mem.set_u32(this + 0x98, holder);
        e.mem.set_u32(TEXTURE_MANAGER, 0x7777);
        e.mem.set_u32(holder + 8, 0x5500);
        e.register(IMAGE_SPACE_TEXTURE_GET_RENDERED, |_, _| {
            0x6600u32.into_ret()
        });
        [this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn normals() {
    Diff::new(entry!(
        0x00b6_4570,
        accumulator_passes::normals(Ptr<BSShaderAccumulator>, u32, u32) -> bool
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_39e0, 0x00b6_3770])
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let camera = e.mem.alloc(0x110);
        for i in 0..9 {
            e.mem.set_f32(camera + 0x68 + i * 4, i as f32);
        }
        [base, camera, 0].to_vec()
    })
    .run()
    .assert_same();
    for (first, second, create, show) in [
        (2u16, 0u16, false, false),
        (2, 1, false, true),
        (0, 1, false, false),
        (0, 1, true, true),
    ] {
        Diff::new(entry!(
            0x00b6_4570,
            accumulator_passes::normals(Ptr<BSShaderAccumulator>, u32, u32) -> bool
        ))
        .with(check)
        .translation_calls_plainly(&[0x00b6_39e0, 0x00b6_3770])
        .setup(move |e, _| {
            let (this,) = engine(e, 1);
            let base = this.addr();
            let camera = e.mem.alloc(0x110);
            for i in 0..9 {
                e.mem.set_f32(camera + 0x68 + i * 4, i as f32);
            }
            let holder = e.mem.u32(RENDER_HOLDER);
            e.mem.set_u32(holder + 0x200, 1);
            e.mem.set_u8(holder + 0x208, 1);
            e.register(0x0069_018c, |e, a| {
                for column in 0..3 {
                    for row in 0..3 {
                        assert_eq!(
                            e.mem.f32(a[2 + column] + 4 * row),
                            (3 * row + column as u32) as f32
                        );
                    }
                }
                Ret::default()
            });
            let r = renderer(e, this, 0);
            let group = e.mem.alloc(0x24);
            e.mem.set_u16(group + 2, first);
            e.mem.set_u32(r + 0x5c, group);
            let other = e.mem.alloc(0x24);
            e.mem.set_u16(other + 2, second);
            e.mem.set_u32(r + 0x54, other);
            let texture = e.mem.alloc(0x34);
            e.mem.set_u32(texture + 0x30, 0x7180);
            e.register_double(GET_NORMALS_TEXTURE, move |_, a| {
                (if create && a[1] == 0 { 0 } else { texture }).into_ret()
            });
            e.mem.set_u8(0x011f_9fc2, u8::from(show));
            e.register(GET_SHADER, |_, a| {
                assert_eq!(a[0], 9);
                0x7190u32.into_ret()
            });
            e.register(DEBUG_SET_TEXTURE, |_, a| {
                assert_eq!(a, &[0x7190, 0x7180]);
                Ret::default()
            });
            let rt = e.mem.alloc(4);
            let vtable = e.mem.alloc(0xb8);
            for slot in [0xac, 0xb4] {
                e.mem.set_u32(vtable + slot, 0x006a_0000 + slot);
                e.register(0x006a_0000 + slot, |_, _| 0x99u32.into_ret());
            }
            e.mem.set_u32(rt, vtable);
            e.register_double(RENDER_TARGET_OF, move |_, _| rt.into_ret());
            let target = 0x7300;
            let manager = e.mem.alloc(0xc);
            let inner = e.mem.alloc(0xc);
            e.mem.set_u32(manager + 8, inner);
            e.mem.set_u32(inner + 8, 0x4400);
            e.mem.set_u32(IMAGE_SPACE_MANAGER, manager);
            e.mem.set_f32(HALF, 0.5);
            [base, camera, target].to_vec()
        })
        .run()
        .assert_same();
    }
}
#[test]
fn render_group() {
    Diff::new(entry!(
        0x00b6_4a00,
        accumulator_passes::render_group(Ptr<BSShaderAccumulator>, u32, u32)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_39e0, 0x00b6_3770])
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let holder = e.mem.u32(RENDER_HOLDER);
        e.mem.set_u32(holder + 0x200, 1);
        e.mem.set_u8(holder + 0x208, 1);
        e.register(CURRENT_RENDERED_TEXTURE, |_, _| 0x7200u32.into_ret());
        e.register(RENDER_TARGET_OF, |_, a| (a[0] + 1).into_ret());
        let camera = e.mem.alloc(0x110);
        let second = e.mem.alloc(0x110);
        [base, camera, second].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_4a00,
        accumulator_passes::render_group(Ptr<BSShaderAccumulator>, u32, u32)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_39e0, 0x00b6_3770])
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let holder = e.mem.u32(RENDER_HOLDER);
        e.mem.set_u32(holder + 0x200, 1);
        e.mem.set_u8(holder + 0x208, 1);
        e.register(CURRENT_RENDERED_TEXTURE, |_, _| 0x7200u32.into_ret());
        e.register(RENDER_TARGET_OF, |_, a| (a[0] + 1).into_ret());
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        for addr in [SET_RENDER_TARGET, RENDERER_CLEAR, 0x0069_018c] {
            let seen = seen.clone();
            e.register_double(addr, move |_, _| {
                seen.borrow_mut()
                    .push((addr, engine_core::native_draw::pass_now()));
                Ret::default()
            });
        }
        let camera = e.mem.alloc(0x110);

        [base, camera, 0].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn register_object() {
    Diff::new(entry!(
        0x00b6_5550,
        accumulator_passes::register_object(Ptr<BSShaderAccumulator>, u32, u32, u32)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_39e0, 0x00b6_3770])
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let holder = e.mem.u32(RENDER_HOLDER);
        e.mem.set_u32(holder + 0x200, 1);
        e.mem.set_u8(holder + 0x208, 1);
        e.register(CURRENT_RENDERED_TEXTURE, |_, _| 0x7200u32.into_ret());
        e.register(RENDER_TARGET_OF, |_, a| (a[0] + 1).into_ret());
        let camera = e.mem.alloc(0x110);

        [base, camera, 0, 0xdead].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_5550,
        accumulator_passes::register_object(Ptr<BSShaderAccumulator>, u32, u32, u32)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_39e0, 0x00b6_3770])
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let holder = e.mem.u32(RENDER_HOLDER);
        e.mem.set_u32(holder + 0x200, 1);
        e.mem.set_u8(holder + 0x208, 1);
        e.register(CURRENT_RENDERED_TEXTURE, |_, _| 0x7200u32.into_ret());
        e.register(RENDER_TARGET_OF, |_, a| (a[0] + 1).into_ret());
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        for addr in [SET_RENDER_TARGET, RENDERER_CLEAR, 0x0069_018c] {
            let seen = seen.clone();
            e.register_double(addr, move |_, _| {
                seen.borrow_mut()
                    .push((addr, engine_core::native_draw::pass_now()));
                Ret::default()
            });
        }
        let camera = e.mem.alloc(0x110);
        [base, camera, 0, 0xdead].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn sun_occlusion() {
    Diff::new(entry!(
        0x00b6_4bf0,
        accumulator_passes::sun_occlusion(Ptr<BSShaderAccumulator>, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let shader = e.mem.alloc(0x38);
        let object = e.mem.alloc(4);
        let vtable = e.mem.alloc(0x28);
        e.mem.set_u32(vtable + 0x24, 0x0066_0024);
        e.register(0x0066_0024, |_, _| Ret::default());
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(shader + 0x30, object);
        e.mem.set_u32(shader + 0x34, object);
        e.register_double(GET_SHADER, move |_, _| shader.into_ret());
        e.register(QUERY_CONSTRUCTOR, |_, a| a[0].into_ret());
        [base, 0x6000, 1, 0x77].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_4bf0,
        accumulator_passes::sun_occlusion(Ptr<BSShaderAccumulator>, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let shader = e.mem.alloc(0x38);
        let object = e.mem.alloc(4);
        let vtable = e.mem.alloc(0x28);
        e.mem.set_u32(vtable + 0x24, 0x0066_0024);
        e.register(0x0066_0024, |_, _| Ret::default());
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(shader + 0x30, object);
        e.mem.set_u32(shader + 0x34, object);
        e.register_double(GET_SHADER, move |_, _| shader.into_ret());
        e.register(QUERY_CONSTRUCTOR, |_, a| a[0].into_ret());

        [base, 0x6000, 1, 0x77].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_4bf0,
        accumulator_passes::sun_occlusion(Ptr<BSShaderAccumulator>, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let shader = e.mem.alloc(0x38);
        let object = e.mem.alloc(4);
        let vtable = e.mem.alloc(0x28);
        e.mem.set_u32(vtable + 0x24, 0x0066_0024);
        e.register(0x0066_0024, |_, _| Ret::default());
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(shader + 0x30, object);
        e.mem.set_u32(shader + 0x34, object);
        e.register_double(GET_SHADER, move |_, _| shader.into_ret());
        e.register(QUERY_CONSTRUCTOR, |_, a| a[0].into_ret());

        e.register(MEMORY_ALLOCATE, |_, _| 0u32.into_ret());
        e.mem.set_u32(base + 0x50, 0x3f80_0000);
        [base, 0x6000, 0, 0x77].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn remove_all() {
    Diff::new(entry!(
        0x00b6_5570,
        accumulator_passes::remove_all(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 2);
        let base = this.addr();
        [base].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clear_volumes() {
    Diff::new(entry!(
        0x00b6_55b0,
        accumulator_passes::clear_volumes(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let v1 = volume(e, this, 1);
        let _v2 = volume(e, this, 2);
        e.mem.set_u32(v1 + 0x14, 0x7700);
        [base].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clear_caches() {
    Diff::new(entry!(
        0x00b6_5660,
        accumulator_passes::clear_caches(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_3e90])
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        for offset in [0x9c, 0xec + 3 * 0x14] {
            e.mem.set_u32(base + offset + 4, 0x40);
            e.mem.set_u32(base + offset + 0x10, 3);
        }
        [base].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(
        0x00b6_56e0,
        accumulator_passes::destroy(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_3e90])
    .setup(|e, _| {
        let (this,) = engine(e, 2);
        let base = this.addr();
        let (a, b) = (renderer(e, this, 0), renderer(e, this, 1));
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable, 0x0066_0000);
        e.mem.set_u32(vtable + 4, 0x0066_0004);
        e.register(0x0066_0000, |_, _| Ret::default());
        for r in [a, b] {
            e.mem.set_u32(r, vtable);
        }
        let light = e.mem.alloc(8);
        e.mem.set_u32(light, vtable);
        e.mem.set_u32(light + 4, 1);
        e.mem.set_u32(base + 0x1a0, light);
        e.mem.set_u32(base + 0x48 + 0x14, 0x7700);
        e.mem.set_u32(base + 0x170, 0x1700);
        e.mem.set_u32(base + 0x8c, 0x8c00);
        e.mem.set_u32(base + 0x1b4 + 8, 0xb0c0);
        [base].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn render_mode() {
    Diff::new(entry!(
        0x00b6_5dc0,
        accumulator_passes::render_mode(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .translation_calls_plainly(&[
        0x00b6_3770,
        0x00b6_3a50,
        0x00b6_50c0,
        0x00b6_4f20,
        0x00b6_5580,
    ])
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        e.mem.set_u32(base + 0x18, 9);
        [base].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_5dc0,
        accumulator_passes::render_mode(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        e.mem.set_u32(base + 0x18, 9);

        e.mem.set_u32(base + 8, 0);
        [base].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn remove_reference() {
    Diff::new(entry!(
        0x00b6_6050,
        accumulator_passes::remove_reference(Ptr<BSShaderAccumulator>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let v = volume(e, this, 0x42);
        e.mem.set_u32(v + 0x14, 0x7700);
        [base, 0x43].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_6050,
        accumulator_passes::remove_reference(Ptr<BSShaderAccumulator>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (this,) = engine(e, 1);
        let base = this.addr();
        let v = volume(e, this, 0x42);
        e.mem.set_u32(v + 0x14, 0x7700);
        [base, 0x42].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn create_tree() {
    Diff::new(entry!(0x00b6_3420, accumulator_passes::create_tree() -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0109_b000, 0x1000);
            e.mem.set_u32(FIXED_STRING_EMPTY_0109B220, 0x5555);
            e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(NI_NODE_CONSTRUCTOR, |_, a| a[0].into_ret());
            e.register(FIXED_STRING_MAKE, |_, _| 0x7008u32.into_ret());
            e.register(SET_NAME, |_, _| Ret::default());
            e.register(IMPORT_INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            e.register(UPDATE_00A59C60, |e, a| {
                assert_eq!(e.mem.f32(a[1]), 0.0);
                assert_eq!(e.mem.bytes(a[1] + 4, 5), vec![0; 5]);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_3420, accumulator_passes::create_tree() -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0109_b000, 0x1000);
            e.mem.set_u32(FIXED_STRING_EMPTY_0109B220, 0x5555);
            e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(NI_NODE_CONSTRUCTOR, |_, a| a[0].into_ret());
            e.register(SET_NAME, |_, _| Ret::default());
            e.register(IMPORT_INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
            e.register(UPDATE_00A59C60, |e, a| {
                assert_eq!(e.mem.f32(a[1]), 0.0);
                assert_eq!(e.mem.bytes(a[1] + 4, 5), vec![0; 5]);
                Ret::default()
            });
            e.register(FIXED_STRING_MAKE, |_, _| 0x5555u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn render_groups() {
    Diff::new(entry!(
        0x00b6_3620,
        accumulator_passes::render_groups(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(QUERY_RESULT_00C4EDF0, |e, a| {
            assert_eq!((e.mem.u32(a[1]), a[2]), (0, 1));
            e.mem.set_u32(a[1], 9);
            Ret::default()
        });
        e.register(QUERY_DESTRUCTOR, |_, _| Ret::default());
        let this = e.mem.alloc(0x210);
        e.mem.set_u32(this + 0x48, 0x6000);
        e.mem.set_u8(this + 0x4c, 1);
        e.mem.set_u32(this + 0x70, 0x6100);
        e.mem.set_u8(this + 0x74, 1);
        e.mem.set_u8(this + 0x60, 1);
        e.mem.set_u8(this + 0x40, 1);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn find_group() {
    Diff::new(entry!(
        0x00b6_3b10,
        accumulator_passes::find_group(Ptr<BSShaderAccumulator>, u32) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(IMPORT_ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(IMPORT_LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(ROOM_MAP_GET_AT, |e, a| {
            assert_eq!(e.mem.u32(a[2]), a[1]);
            u32::from(a[1] == 7).into_ret()
        });
        e.register(ROOM_MAP_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0x210);
        args![this, 3u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_3b10,
        accumulator_passes::find_group(Ptr<BSShaderAccumulator>, u32) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(IMPORT_ENTER_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(IMPORT_LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
        e.register(ROOM_MAP_GET_AT, |e, a| {
            assert_eq!(e.mem.u32(a[2]), a[1]);
            u32::from(a[1] == 7).into_ret()
        });
        e.register(ROOM_MAP_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0x210);
        args![this, 7u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_group() {
    Diff::new(entry!(0x00b6_3bf0, accumulator_passes::add_group(u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let list = e.mem.alloc(8);
            let value = e.mem.alloc(4);
            e.mem.set_u16(value, 0);
            args![list, value].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_3bf0, accumulator_passes::add_group(u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let list = e.mem.alloc(8);
            let value = e.mem.alloc(4);
            e.mem.set_u16(value, 0x2f0);
            args![list, value].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_3bf0, accumulator_passes::add_group(u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let list = e.mem.alloc(8);
            let value = e.mem.alloc(4);
            e.mem.set_u16(value, 0x2f1);
            args![list, value].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_3bf0, accumulator_passes::add_group(u32, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let list = e.mem.alloc(8);
            let value = e.mem.alloc(4);
            e.mem.set_u16(value, 0x2f2);
            args![list, value].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn release_groups() {
    Diff::new(entry!(0x00b6_3c60, accumulator_passes::release_groups(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0xa0);
            let holder = e.mem.alloc(0xc);
            e.mem.set_u32(this + 0x98, holder);
            e.register(ARRAY_SET_AT_00BA3AA0, |e, a| {
                let holder = e.mem.u32(a[0] + 4);
                let v = e.mem.u32(a[2]);
                e.mem.set_u32(holder + 4 * a[1], v);
                Ret::default()
            });
            e.register(IMAGE_SPACE_TEXTURE_GET_RENDERED, |e, a| {
                e.mem.u32(a[0] + 0xc).into_ret()
            });
            e.register(IMAGE_SPACE_TEXTURE_SET, |e, a| {
                e.mem.set_u32(a[0] + 0xc, a[1]);
                Ret::default()
            });
            e.register(TEXTURE_MANAGER_BORROW, |_, _| 0x8800u32.into_ret());
            e.mem.set_u32(RENDER_HOLDER, 0x4747);
            e.mem.set_u32(TEXTURE_MANAGER, 0x91a8);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_3c60, accumulator_passes::release_groups(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0xa0);
            let holder = e.mem.alloc(0xc);
            e.mem.set_u32(this + 0x98, holder);
            e.register(ARRAY_SET_AT_00BA3AA0, |e, a| {
                let holder = e.mem.u32(a[0] + 4);
                let v = e.mem.u32(a[2]);
                e.mem.set_u32(holder + 4 * a[1], v);
                Ret::default()
            });
            e.register(IMAGE_SPACE_TEXTURE_GET_RENDERED, |e, a| {
                e.mem.u32(a[0] + 0xc).into_ret()
            });
            e.register(IMAGE_SPACE_TEXTURE_SET, |e, a| {
                e.mem.set_u32(a[0] + 0xc, a[1]);
                Ret::default()
            });
            e.register(TEXTURE_MANAGER_BORROW, |_, _| 0x8800u32.into_ret());
            e.mem.set_u32(RENDER_HOLDER, 0x4747);
            e.mem.set_u32(TEXTURE_MANAGER, 0x91a8);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn init_room() {
    Diff::new(entry!(
        0x00b6_3d60,
        accumulator_passes::init_room(Ptr<NiTPointerMap>)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(ROOM_MAP_REMOVE_ALL, |e, a| {
            assert!(e.mem.u32(a[0]) == MAP_VTABLE || e.mem.u32(a[0]) == MAP_BASE_VTABLE);
            Ret::default()
        });
        e.register(FREE_BUCKETS, |_, _| Ret::default());
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 8, 0x9900);
        args![map].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy_room() {
    Diff::new(entry!(
        0x00b6_3d80,
        accumulator_passes::destroy_room(Ptr<NiTPointerMap>)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(ROOM_MAP_REMOVE_ALL, |e, a| {
            assert!(e.mem.u32(a[0]) == MAP_VTABLE || e.mem.u32(a[0]) == MAP_BASE_VTABLE);
            Ret::default()
        });
        e.register(FREE_BUCKETS, |_, _| Ret::default());
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 8, 0x9900);
        args![map].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn delete_room() {
    Diff::new(entry!(
        0x00b6_3e30,
        accumulator_passes::delete_room(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(ROOM_MAP_REMOVE_ALL, |e, a| {
            assert!(e.mem.u32(a[0]) == MAP_VTABLE || e.mem.u32(a[0]) == MAP_BASE_VTABLE);
            Ret::default()
        });
        e.register(FREE_BUCKETS, |_, _| Ret::default());
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 8, 0x9900);
        args![map, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_3e30,
        accumulator_passes::delete_room(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(ROOM_MAP_REMOVE_ALL, |e, a| {
            assert!(e.mem.u32(a[0]) == MAP_VTABLE || e.mem.u32(a[0]) == MAP_BASE_VTABLE);
            Ret::default()
        });
        e.register(FREE_BUCKETS, |_, _| Ret::default());
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 8, 0x9900);
        args![map, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn release_room() {
    Diff::new(entry!(
        0x00b6_3df0,
        accumulator_passes::release_room(u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(LOCK_ENTER, |e, _| {
            let n = e.mem.u32(NODE_POOL_LOCK_COUNT);
            e.mem.set_u32(NODE_POOL_LOCK_COUNT, n + 1);
            e.mem.set_u32(NODE_POOL_LOCK, 0x1111);
            Ret::default()
        });
        e.mem.set_u32(NODE_POOL_FREE_LIST, 0x2222);
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, 5);
        e.mem.set_u8(item + 8, 1);
        args![0u32, item].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_3df0,
        accumulator_passes::release_room(u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(LOCK_ENTER, |e, _| {
            let n = e.mem.u32(NODE_POOL_LOCK_COUNT);
            e.mem.set_u32(NODE_POOL_LOCK_COUNT, n + 1);
            e.mem.set_u32(NODE_POOL_LOCK, 0x1111);
            Ret::default()
        });
        e.mem.set_u32(NODE_POOL_FREE_LIST, 0x2222);
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, 5);
        e.mem.set_u8(item + 8, 1);
        e.mem.set_u32(NODE_POOL_LOCK_COUNT, 1);
        args![0u32, item].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn register_depth() {
    Diff::new(
        entry!(0x00b6_4440, accumulator_passes::register_depth(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0101_e000, 0x1000);
        e.mem.set_f64(LIMIT_0101E2C0, 50.0);
        e.register(REGISTER_00B64020, |_, _| 0x100u32.into_ret());
        let geometry = e.mem.alloc(0xc0);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 0xb8, object);
        let shader = e.mem.alloc(0x70);
        let property = e.mem.alloc(0x60);
        e.mem.set_u32(property + 0x24, 0x40000);
        let words = |state: u32| args![0x10u32, geometry, state, property, shader];
        e.mem.set_f32(object + 0x1c, 49.5);
        words(1).to_vec()
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00b6_4440, accumulator_passes::register_depth(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0101_e000, 0x1000);
        e.mem.set_f64(LIMIT_0101E2C0, 50.0);
        e.register(REGISTER_00B64020, |_, _| 0x100u32.into_ret());
        let geometry = e.mem.alloc(0xc0);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 0xb8, object);
        let shader = e.mem.alloc(0x70);
        let property = e.mem.alloc(0x60);
        e.mem.set_u32(property + 0x24, 0x40000);
        let words = |state: u32| args![0x10u32, geometry, state, property, shader];
        e.mem.set_f32(object + 0x1c, f32::NAN);
        words(2).to_vec()
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00b6_4440, accumulator_passes::register_depth(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0101_e000, 0x1000);
        e.mem.set_f64(LIMIT_0101E2C0, 50.0);
        e.register(REGISTER_00B64020, |_, _| 0x100u32.into_ret());
        let geometry = e.mem.alloc(0xc0);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 0xb8, object);
        let shader = e.mem.alloc(0x70);
        let property = e.mem.alloc(0x60);
        e.mem.set_u32(property + 0x24, 0x40000);
        let words = |state: u32| args![0x10u32, geometry, state, property, shader];
        e.mem.set_f32(object + 0x1c, 50.0);
        e.mem.set_u32(shader + 0x68, 0x16);
        words(3).to_vec()
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00b6_4440, accumulator_passes::register_depth(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0101_e000, 0x1000);
        e.mem.set_f64(LIMIT_0101E2C0, 50.0);
        e.register(REGISTER_00B64020, |_, _| 0x100u32.into_ret());
        let geometry = e.mem.alloc(0xc0);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 0xb8, object);
        let shader = e.mem.alloc(0x70);
        let property = e.mem.alloc(0x60);
        let words = |state: u32| args![0x10u32, geometry, state, property, shader];
        e.mem.set_f32(object + 0x1c, 50.0);
        e.mem.set_u32(shader + 0x68, 0x15);
        e.mem.set_u32(property + 0x24, 0x3ffff);
        words(5).to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn register_color() {
    Diff::new(
        entry!(0x00b6_4490, accumulator_passes::register_color(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0101_e000, 0x1000);
        e.mem.set_f64(LIMIT_0101E2C0, 50.0);
        e.register(REGISTER_00B64020, |_, _| 0x100u32.into_ret());
        let geometry = e.mem.alloc(0xc0);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 0xb8, object);
        let shader = e.mem.alloc(0x70);
        let property = e.mem.alloc(0x60);
        e.mem.set_u32(property + 0x24, 0x40000);
        let words = |state: u32| args![0x10u32, geometry, state, property, shader];
        e.mem.set_f32(object + 0x1c, 50.0);
        e.mem.set_u32(shader + 0x68, 0x16);
        words(4).to_vec()
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00b6_4490, accumulator_passes::register_color(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0101_e000, 0x1000);
        e.mem.set_f64(LIMIT_0101E2C0, 50.0);
        e.register(REGISTER_00B64020, |_, _| 0x100u32.into_ret());
        let geometry = e.mem.alloc(0xc0);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(geometry + 0xb8, object);
        let shader = e.mem.alloc(0x70);
        let property = e.mem.alloc(0x60);
        let words = |state: u32| args![0x10u32, geometry, state, property, shader];
        e.mem.set_f32(object + 0x1c, 50.0);
        e.mem.set_u32(shader + 0x68, 0x15);
        e.mem.set_u32(property + 0x24, 0x3ffff);
        words(6).to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn register_mode_13() {
    Diff::new(entry!(
        0x00b6_3f90,
        accumulator_passes::register_mode_13(Ptr<BSShaderAccumulator>, u32, u32, u32, u32) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let (this, renderer) = accumulator(e);
        let other = e.mem.alloc(0x98);
        e.mem.set_u32(this + 0x178, other);
        e.mem.set_u32(this + 0x18c, 2);
        e.mem.set_u32(this + 0x19c, 6);
        e.mem.set_u32(SHADER_FLAGS_011F91D8, 0x2f);
        let mut slots = [0u32; 0x30];
        slots[0x8c / 4] = 0x0f00_008c;
        slots[0xa0 / 4] = 0x0f00_00a0;
        slots[0xb8 / 4] = 0x0f00_00b8;
        e.put_vtable(0x0f00_1000, &slots);
        e.mem.set_u32(renderer, 0x0f00_1000);
        e.mem.set_u32(other, 0x0f00_1000);
        e.register(0x0f00_008c, |_, _| Ret::default());
        let list = e.mem.alloc(0x14);
        let passes = e.mem.alloc(8);
        let zero = e.mem.alloc(0x10);
        let lit = e.mem.alloc(0x10);
        e.mem.set_u16(lit + 4, 0x2d);
        e.mem.set_u32(passes, zero);
        e.mem.set_u32(passes + 4, lit);
        e.mem.set_u32(list + 4, passes);
        e.mem.set_u32(list + 0x10, 2);
        let property = e.mem.alloc(0x60);
        e.mem.set_u32(property, 0x0f00_1000);
        e.register_double(0x0f00_00a0, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0);
            list.into_ret()
        });
        e.register_double(0x0f00_00b8, move |_, _| list.into_ret());
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_WORD_2BC, 1);
        args![this, 0x77u32, 0u32, property, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn register_normal() {
    Diff::new(
        entry!(0x00b6_44b0, accumulator_passes::register_normal(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        let (this, renderer) = accumulator(e);
        let other = e.mem.alloc(0x98);
        e.mem.set_u32(this + 0x178, other);
        e.mem.set_u32(this + 0x18c, 2);
        e.mem.set_u32(this + 0x19c, 6);
        e.mem.set_u32(SHADER_FLAGS_011F91D8, 0x2f);
        let mut slots = [0u32; 0x30];
        slots[0x8c / 4] = 0x0f00_008c;
        slots[0xa0 / 4] = 0x0f00_00a0;
        slots[0xb8 / 4] = 0x0f00_00b8;
        e.put_vtable(0x0f00_1000, &slots);
        e.mem.set_u32(renderer, 0x0f00_1000);
        e.mem.set_u32(other, 0x0f00_1000);
        e.register(0x0f00_008c, |_, _| Ret::default());
        let list = e.mem.alloc(0x14);
        let passes = e.mem.alloc(8);
        let zero = e.mem.alloc(0x10);
        let lit = e.mem.alloc(0x10);
        e.mem.set_u16(lit + 4, 0x2d);
        e.mem.set_u32(passes, zero);
        e.mem.set_u32(passes + 4, lit);
        e.mem.set_u32(list + 4, passes);
        e.mem.set_u32(list + 0x10, 2);
        let property = e.mem.alloc(0x60);
        e.mem.set_u32(property, 0x0f00_1000);
        e.register_double(0x0f00_00a0, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0);
            list.into_ret()
        });
        e.register_double(0x0f00_00b8, move |_, _| list.into_ret());
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_WORD_2BC, 1);
        args![this, 0x77u32, 0u32, property, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00b6_44b0, accumulator_passes::register_normal(u32, u32, u32, u32, u32) -> bool),
    )
    .with(check)
    .setup(|e, _| {
        rig(e);
        let (this, renderer) = accumulator(e);
        let other = e.mem.alloc(0x98);
        e.mem.set_u32(this + 0x178, other);
        e.mem.set_u32(this + 0x18c, 2);
        e.mem.set_u32(this + 0x19c, 6);
        e.mem.set_u32(SHADER_FLAGS_011F91D8, 0x2f);
        let mut slots = [0u32; 0x30];
        slots[0x8c / 4] = 0x0f00_008c;
        slots[0xa0 / 4] = 0x0f00_00a0;
        slots[0xb8 / 4] = 0x0f00_00b8;
        e.put_vtable(0x0f00_1000, &slots);
        e.mem.set_u32(renderer, 0x0f00_1000);
        e.mem.set_u32(other, 0x0f00_1000);
        e.register(0x0f00_008c, |_, _| Ret::default());
        let list = e.mem.alloc(0x14);
        let passes = e.mem.alloc(8);
        let zero = e.mem.alloc(0x10);
        let lit = e.mem.alloc(0x10);
        e.mem.set_u16(lit + 4, 0x2d);
        e.mem.set_u32(passes, zero);
        e.mem.set_u32(passes + 4, lit);
        e.mem.set_u32(list + 4, passes);
        e.mem.set_u32(list + 0x10, 2);
        let property = e.mem.alloc(0x60);
        e.mem.set_u32(property, 0x0f00_1000);
        e.register_double(0x0f00_00a0, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), 0);
            list.into_ret()
        });
        e.register_double(0x0f00_00b8, move |_, _| list.into_ret());
        let tls = e.tls();
        e.mem.set_u8(this + 0x165, 1);
        e.mem.set_u32(tls + TLS_WORD_2BC, 0);
        args![this, 0x77u32, 0u32, property, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn apply_mode() {
    Diff::new(entry!(
        0x00b6_4530,
        accumulator_passes::apply_mode(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_3770])
    .setup(|e, _| {
        rig(e);
        let (this, _renderer) = accumulator(e);
        e.register(PASS_STATE_00B97FA0, |_, _| Ret::default());
        e.mem.set_u32(COUNTER_011FF9F0, 3);
        args![this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_4530,
        accumulator_passes::apply_mode(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_3770])
    .setup(|e, _| {
        rig(e);
        let (this, _renderer) = accumulator(e);
        e.register(PASS_STATE_00B97FA0, |_, _| Ret::default());
        e.mem.set_u32(COUNTER_011FF9F0, 3);
        e.mem.set_u32(this + 8, 1);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_pass() {
    Diff::new(entry!(
        0x00b6_5ec0,
        accumulator_passes::add_pass(Ptr<BSShaderAccumulator>)
    ))
    .with(check)
    .translation_calls_plainly(&[0x00b6_3770])
    .setup(|e, _| {
        rig(e);
        let (this, _renderer) = accumulator(e);
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_reference() {
    Diff::new(entry!(
        0x00b6_5f60,
        accumulator_passes::add_reference(Ptr<BSShaderAccumulator>, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(LIST_NEW_NODE, |e, _| e.mem.alloc(0xc).into_ret());
        let this = e.mem.alloc(0x210);
        let point = e.mem.alloc(0x10);
        for (k, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            e.mem.set_f32(point + 4 * k as u32, *v);
        }
        e.mem.set_u32(point + 0xc, 0x7f80_0001);
        args![this, 0x500u32, point, 0u8].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_5f60,
        accumulator_passes::add_reference(Ptr<BSShaderAccumulator>, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(LIST_NEW_NODE, |e, _| e.mem.alloc(0xc).into_ret());
        let this = e.mem.alloc(0x210);
        let point = e.mem.alloc(0x10);
        for (k, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            e.mem.set_f32(point + 4 * k as u32, *v);
        }
        e.mem.set_u32(point + 0xc, 0x7f80_0001);

        args![this, 0x600u32, point, 0u8].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_5f60,
        accumulator_passes::add_reference(Ptr<BSShaderAccumulator>, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.register(LIST_NEW_NODE, |e, _| e.mem.alloc(0xc).into_ret());
        let this = e.mem.alloc(0x210);
        let point = e.mem.alloc(0x10);
        for (k, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
            e.mem.set_f32(point + 4 * k as u32, *v);
        }
        e.mem.set_u32(point + 0xc, 0x7f80_0001);

        e.mem.set_f32(point, 9.0);
        args![this, 0x500u32, point, 0u8].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn draw_scene() {
    Diff::new(entry!(
        0x00b6_51e0,
        accumulator_passes::draw_scene(Ptr<BSShaderAccumulator>, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0x210);
        let renderer = e.mem.alloc(0x210);
        e.mem.set_u32(RENDER_HOLDER, renderer);
        let mut slots = [0u32; 0x70];
        for slot in [0xa4u32, 0xac, 0xb4, 0xdc, 0x18c] {
            slots[slot as usize / 4] = 0x0f00_0000 + slot;
            e.register(0x0f00_0000 + slot, |_, _| Ret::default());
        }
        e.put_vtable(0x0f00_1000, &slots);
        e.mem.set_u32(this, 0x0f00_1000);
        e.mem.set_u32(renderer, 0x0f00_1000);
        let manager = e.mem.alloc(0x10);
        let inner = e.mem.alloc(0xb0);
        let effect = e.mem.alloc(0x70);
        let owner = e.mem.alloc(0xa0);
        let holder = e.mem.alloc(0xc);
        e.mem.set_u32(holder + 8, 0x3330);
        e.mem.set_u32(owner + 0x98, holder);
        e.mem.set_u32(inner + 0xa8, owner + 0x6c);
        e.mem.set_u32(inner + 0x34, effect);
        e.mem.set_u32(manager + 8, inner);
        e.mem.set_u32(IMAGE_SPACE_MANAGER, manager);
        for addr in [
            RENDERER_CLEAR,
            RENDER_PASS_CONSTRUCTOR,
            RENDER_PASS_DESTRUCTOR,
            SET_RENDER_TARGET,
            POINTER_LIST_REMOVE_ALL,
            IMAGE_SPACE_RENDER_EFFECT,
            TEXTURE_MANAGER_RETURN_RENDERED,
            IMAGE_SPACE_TEXTURE_SET,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(IMAGE_SPACE_TEXTURE_GET_RENDERED, |_, a| {
            (a[0] + 1).into_ret()
        });
        e.register(RENDER_TARGET_OF, |_, a| (a[0] + 0x10).into_ret());
        args![this, 0x40u32, 0x50u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_51e0,
        accumulator_passes::draw_scene(Ptr<BSShaderAccumulator>, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0x210);
        let renderer = e.mem.alloc(0x210);
        e.mem.set_u32(RENDER_HOLDER, renderer);
        let mut slots = [0u32; 0x70];
        for slot in [0xa4u32, 0xac, 0xb4, 0xdc, 0x18c] {
            slots[slot as usize / 4] = 0x0f00_0000 + slot;
            e.register(0x0f00_0000 + slot, |_, _| Ret::default());
        }
        e.put_vtable(0x0f00_1000, &slots);
        e.mem.set_u32(this, 0x0f00_1000);
        e.mem.set_u32(renderer, 0x0f00_1000);
        let manager = e.mem.alloc(0x10);
        let inner = e.mem.alloc(0xb0);
        let effect = e.mem.alloc(0x70);
        let owner = e.mem.alloc(0xa0);
        let holder = e.mem.alloc(0xc);
        e.mem.set_u32(holder + 8, 0x3330);
        e.mem.set_u32(owner + 0x98, holder);
        e.mem.set_u32(inner + 0xa8, owner + 0x6c);
        e.mem.set_u32(inner + 0x34, effect);
        e.mem.set_u32(manager + 8, inner);
        e.mem.set_u32(IMAGE_SPACE_MANAGER, manager);
        for addr in [
            RENDERER_CLEAR,
            RENDER_PASS_CONSTRUCTOR,
            RENDER_PASS_DESTRUCTOR,
            SET_RENDER_TARGET,
            POINTER_LIST_REMOVE_ALL,
            IMAGE_SPACE_RENDER_EFFECT,
            TEXTURE_MANAGER_RETURN_RENDERED,
            IMAGE_SPACE_TEXTURE_SET,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(IMAGE_SPACE_TEXTURE_GET_RENDERED, |_, a| {
            (a[0] + 1).into_ret()
        });
        e.register(RENDER_TARGET_OF, |_, a| (a[0] + 0x10).into_ret());
        e.mem.set_u32(this + 0x98, 2);
        let geometry = |e: &mut Engine, kind: u32| {
            let g = e.mem.alloc(0xb0);
            e.mem.set_u32(g, 0x0f00_1000);
            let p = e.mem.alloc(0x70);
            e.mem.set_u32(p + 0x1c, kind);
            for k in 0..4 {
                e.mem.set_u32(p + 0x60 + 4 * k, 0x60 + k);
            }
            e.mem.set_u32(g + 0xa8, p);
            g
        };
        let fog = geometry(e, 0x16);
        let plain = geometry(e, 0x15);
        let second = e.mem.alloc(0xc);
        e.mem.set_u32(second + 8, plain);
        let first = e.mem.alloc(0xc);
        e.mem.set_u32(first, second);
        e.mem.set_u32(first + 8, fog);
        e.mem.set_u32(this + 0x90, first);
        let camera = e.mem.alloc(0x110);
        e.mem.set_u32(this + 8, 0x7777);
        args![this, camera, 0x50u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b6_51e0,
        accumulator_passes::draw_scene(Ptr<BSShaderAccumulator>, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0x210);
        let renderer = e.mem.alloc(0x210);
        e.mem.set_u32(RENDER_HOLDER, renderer);
        let mut slots = [0u32; 0x70];
        for slot in [0xa4u32, 0xac, 0xb4, 0xdc, 0x18c] {
            slots[slot as usize / 4] = 0x0f00_0000 + slot;
            e.register(0x0f00_0000 + slot, |_, _| Ret::default());
        }
        e.put_vtable(0x0f00_1000, &slots);
        e.mem.set_u32(this, 0x0f00_1000);
        e.mem.set_u32(renderer, 0x0f00_1000);
        let manager = e.mem.alloc(0x10);
        let inner = e.mem.alloc(0xb0);
        let effect = e.mem.alloc(0x70);
        let owner = e.mem.alloc(0xa0);
        let holder = e.mem.alloc(0xc);
        e.mem.set_u32(holder + 8, 0x3330);
        e.mem.set_u32(owner + 0x98, holder);
        e.mem.set_u32(inner + 0xa8, owner + 0x6c);
        e.mem.set_u32(inner + 0x34, effect);
        e.mem.set_u32(manager + 8, inner);
        e.mem.set_u32(IMAGE_SPACE_MANAGER, manager);
        for addr in [
            RENDERER_CLEAR,
            RENDER_PASS_CONSTRUCTOR,
            RENDER_PASS_DESTRUCTOR,
            SET_RENDER_TARGET,
            POINTER_LIST_REMOVE_ALL,
            IMAGE_SPACE_RENDER_EFFECT,
            TEXTURE_MANAGER_RETURN_RENDERED,
            IMAGE_SPACE_TEXTURE_SET,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(IMAGE_SPACE_TEXTURE_GET_RENDERED, |_, a| {
            (a[0] + 1).into_ret()
        });
        e.register(RENDER_TARGET_OF, |_, a| (a[0] + 0x10).into_ret());
        e.mem.set_u32(this + 0x98, 2);
        let geometry = |e: &mut Engine, kind: u32| {
            let g = e.mem.alloc(0xb0);
            e.mem.set_u32(g, 0x0f00_1000);
            let p = e.mem.alloc(0x70);
            e.mem.set_u32(p + 0x1c, kind);
            for k in 0..4 {
                e.mem.set_u32(p + 0x60 + 4 * k, 0x60 + k);
            }
            e.mem.set_u32(g + 0xa8, p);
            g
        };
        let fog = geometry(e, 0x16);
        let plain = geometry(e, 0x15);
        let second = e.mem.alloc(0xc);
        e.mem.set_u32(second + 8, plain);
        let first = e.mem.alloc(0xc);
        e.mem.set_u32(first, second);
        e.mem.set_u32(first + 8, fog);
        e.mem.set_u32(this + 0x90, first);
        let camera = e.mem.alloc(0x110);
        e.mem.set_u32(this + 8, 0x7777);
        e.mem.set_u8(FLAG_011AD80E, 1);
        args![this, camera, 0x50u32].to_vec()
    })
    .run()
    .assert_same();
}
