use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
type Proxy = Ptr<HkpCharacterProxy>;
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::world_queries;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use world_queries::{BhkNiCollisionObject, BhkPickData, BhkWorld, HkpCharacterProxy};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABS_MASK: u32 = 0x0101_7d10;
const ACOS: u32 = 0x00ec_a1d0;
const ACQUIRE_MT_RESOURCES: u32 = 0x00cb_f6b0;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ALLOCATE: u32 = 0x00aa_13e0;
const ALLOC_D: u32 = 0x0900_0100;
const ARRAY_GROW: u32 = 0x00c9_0940;
const ATTACH_BODY: u32 = 0x0053_80d0;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const BODY2_D: u32 = 0x0900_0508;
const BODY_D: u32 = 0x0900_0504;
const BODY_POINT_VELOCITY: u32 = 0x00ca_0c40;
const CALLBACK_D: u32 = 0x0900_051c;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CAPSULE_CONSTRUCT: u32 = 0x0066_d6a0;
const CAST: u32 = 0x0065_3290;
const CAST_CDECL: u32 = 0x0065_3270;
const CAST_RAY: u32 = 0x00c9_1f70;
const CAST_RAY_OV2: u32 = 0x00c9_2040;
const CAST_RAY_WITH_FILTER: u32 = 0x00cb_f860;
const CAST_TEST: u32 = 0x0043_b300;
const CHILDREN_D: u32 = 0x0900_0200;
const CINFO_CREATE_DATA: u32 = 0x00cc_5ae0;
const CINFO_SET_DATA: u32 = 0x00c8_9ac0;
const CLEANUP_DIRTY_ISLANDS: u32 = 0x00cb_55d0;
const COLOUR_CALLBACK: u32 = 0x0126_7b64;
const COLOUR_HOOK: u32 = 0x00c8_4cd0;
const COLOUR_HOOK_FLAG: u32 = 0x0126_80fc;
const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;
const COPY_ELEMENTS: u32 = 0x00c7_f900;
const COS: u32 = 0x00ec_9f70;
const DELETE_D: u32 = 0x0900_0518;
const DISABLE_CONSTRAINT: u32 = 0x00cd_ff60;
const DOUBLE_FOUR_TENTHS: u32 = 0x0102_90c0;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_NEAR_ONE: u32 = 0x0106_d508;
const DOUBLE_NINE_TENTHS: u32 = 0x0106_b9e8;
const DOUBLE_TEN: u32 = 0x0102_0758;
const DOUBLE_TENTH: u32 = 0x0101_ffa0;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const ENABLE_CONSTRAINT: u32 = 0x00ce_0020;
const ENTITY_ACTIVATE: u32 = 0x00c9_c1d0;
const ENTITY_IS_ACTIVE: u32 = 0x00c9_bff0;
const ENTITY_REMOVE_LISTENER: u32 = 0x00c9_c670;
const EPSILON: u32 = 0x0104_da4c;
const FAR_DISTANCE: u32 = 0x0104_da48;
const FILL_D: u32 = 0x0900_0300;
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_ONE: u32 = 0x0101_2068;
const FLOAT_PI: u32 = 0x0102_b3c8;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FREE: u32 = 0x0900_0000;
const FREE_D: u32 = 0x0900_0104;
const GETTER: u32 = 0x0400_0094;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const GET_MOTION: u32 = 0x0900_0d00;
const GLOBAL_ABSOLUTE_MASK: u32 = 0x0101_7d10;
const GLOBAL_ACQUIRE_FLAG: u32 = 0x0126_7b2c;
const GLOBAL_ENTITY_FLUSH_LIMIT: u32 = 0x011a_fe80;
const GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT: u32 = 0x011a_fe7c;
const GLOBAL_ISLAND_SPLIT_FLAG: u32 = 0x0126_7b44;
const GLOBAL_MULTITHREADED_SYSTEM: u32 = 0x0126_77d0;
const GLOBAL_PARTIAL_FLUSH_DONE: u32 = 0x0126_77a2;
const GLOBAL_PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;
const GLOBAL_PICK_LIMIT_ALTERNATE: u32 = 0x011a_fe78;
const GLOBAL_PICK_LIMIT_NORMAL: u32 = 0x011a_fe74;
const GLOBAL_PICK_LIMIT_SELECTOR: u32 = 0x0126_77cc;
const GLOBAL_PROFILE_SLOT: u32 = 0x0126_835c;
const GLOBAL_SCHEDULED_DEBUGGER: u32 = 0x0126_77cd;
const GLOBAL_STEP_FACTOR: u32 = 0x011a_c3a0;
const GLOBAL_STEP_LENGTH: u32 = 0x011a_fe68;
const GLOBAL_STEP_SCALE: u32 = 0x0126_7b38;
const GLOBAL_STEP_TIME: u32 = 0x011a_fe64;
const GLOBAL_TOLERANCE: u32 = 0x0101_7d00;
const GLOBAL_WORLD_COUNT: u32 = 0x0126_77a4;
const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
const GLOBAL_WORLD_INTEGER: u32 = 0x0126_77c8;
const GLOBAL_ZERO_VECTOR: u32 = 0x0126_7e30;
const HALF: u32 = 0x0126_7e44;
const HAVOK_ADD_REFERENCE: u32 = 0x00c9_0510;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
const HEAP_ALLOC: u32 = 0x00aa_3e40;
const HEAP_FREE: u32 = 0x00aa_4060;
const HIT_COPY_FROM_INPUT: u32 = 0x009c_1a70;
const HIT_COPY_FROM_OUTPUT: u32 = 0x009c_1aa0;
const HOLDER_D: u32 = 0x0900_0510;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INIT_THREAD: u32 = 0x00cb_b930;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IS_SCALED: u32 = 0x008c_ffa0;
const KIND_D: u32 = 0x0900_010c;
const LIST_ASSIGN: u32 = 0x006e_5cc0;
const LIST_NODE_DESTRUCT: u32 = 0x004e_e840;
const MARK_ISLAND_INACTIVE: u32 = 0x00cb_5420;
const MATERIAL_CONSTRUCT: u32 = 0x00a7_5650;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const MEMORY_SYSTEM: u32 = 0x00cb_bfc0;
const MEMSET: u32 = 0x00ec_61c0;
const MINIMUM_LENGTH: u32 = 0x0101_7d00;
const MONITOR_SLOT: u32 = 0x0126_835c;
const NEAREST_LIMIT: u32 = 0x0105_6528;
const NEGATIVE_EPSILON: u32 = 0x010c_8440;
const NI_TO_HAVOK: u32 = 0x0056_df80;
const NO_OP: u32 = 0x00a2_9680;
const NO_STORAGE: u32 = 0x8000_0000;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const ONE_HUNDREDTH: u32 = 0x0101_3ea4;
const PHANTOM_CAST: u32 = 0x0900_0d10;
const PHANTOM_REMOVE_LISTENER: u32 = 0x00d0_7c10;
const PHYSICS_CONTEXT_ADD_WORLD: u32 = 0x00cd_2530;
const PHYSICS_CONTEXT_CREATE: u32 = 0x00cd_25d0;
const PHYSICS_REGISTER_PROCESSES: u32 = 0x00cd_1ed0;
const PICK_CALC_TO: u32 = 0x0045_8840;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_FREE: u32 = 0x00aa_4060;
const PROXY_ALLOCATOR_VTABLE: u32 = 0x0200_0000;
const PROXY_MEMORY_ROUTER: u32 = 0x00c8_5750;
const PROXY_PROPERTY_KEY: u32 = 0x1300;
const PROXY_SORT_HITS: u32 = 0x00ca_bad0;
const PROXY_TLS_GET_VALUE: u32 = 0x00fd_f044;
const PROXY_VTABLE: u32 = 0x010c_84a4;
const QUERY_SHAPE: u32 = 0x004a_e6a0;
const RAY_CAST: u32 = 0x00ca_b3c0;
const REALLOC_D: u32 = 0x0900_0108;
const RECORD_D: u32 = 0x0900_0304;
const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
const RELEASE_SLOT: u32 = 0x0045_cec0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const RESET: u32 = 0x0900_0d30;
const RIGID_BODY_CINFO_CONSTRUCT: u32 = 0x00c8_f510;
const RIGID_BODY_CONSTRUCT: u32 = 0x0056_d380;
const ROOT_CD_POINT_SIZE: u32 = 0x70;
const ROUTER_CONSTRUCT: u32 = 0x00c8_5770;
const RTTI_D: u32 = 0x0900_0500;
const SAME_POINT_DISTANCE: u32 = 0x0101_e2bc;
const SAVED: u32 = 0x0126_7f00;
const SCOPE_WORD: u32 = 0x2b4;
const SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;
const SET_FILTER_INFO: u32 = 0x0062_6cb0;
const SET_ID_D: u32 = 0x0900_050c;
const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
const SHAPE_PHANTOM_SET_POSITION: u32 = 0x00c9_e990;
const SIMPLEX_SOLVE: u32 = 0x00d2_4360;
const SOLVER_TIME_STEP: u32 = 0x010c_42e8;
const SORT_HITS: u32 = 0x00c8_55f0;
const SPRING_SLOTS: usize = 0x28;
const SUPPORT_LIMIT: u32 = 0x010c_851c;
const SURFACE_RECORD_SIZE: u32 = 0x30;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TOLERANCE: u32 = 0x0101_7d00;
const TRACKER_D: u32 = 0x0900_0404;
const TRACKER_QUERY: u32 = 0x00c4_3490;
const TRANSFORM_COPY: u32 = 0x00cb_2d90;
const TRANSFORM_D: u32 = 0x0900_0514;
const TRANSFORM_MUL: u32 = 0x00cb_2240;
const TREE_DOUBLE: u32 = 0x0101_2070;
const TREE_FLOAT: u32 = 0x0101_8180;
const TYPE_CONSTRAINT: u32 = 0x0126_818c;
const TYPE_ENTITY_HOLDER: u32 = 0x0126_81c0;
const TYPE_HOLDER: u32 = 0x0120_43f8;
const TYPE_RAY_SHAPE: u32 = 0x0126_832c;
const UPDATE: u32 = 0x0900_0d20;
const VISUAL_DEBUGGER_CREATE: u32 = 0x00cd_1780;
const VISUAL_DEBUGGER_SERVE: u32 = 0x00cd_0d00;
const VTABLE_ARRAY: u32 = 0x010c_53b4;
const VTABLE_STIFF_SPRING: u32 = 0x010c_52bc;
const WORLD_ADD_ACTION: u32 = 0x00c9_7370;
const WORLD_ADD_CONSTRAINT: u32 = 0x00c9_7d30;
const WORLD_ADD_ENTITY: u32 = 0x00c9_14d0;
const WORLD_ADD_PHANTOM: u32 = 0x00c9_36a0;
const WORLD_BEFORE_STEP_A: u32 = 0x00c9_1120;
const WORLD_BEFORE_STEP_B: u32 = 0x00c9_1140;
const WORLD_DESTRUCTOR_VTABLE: u32 = 0x010c_40b4;
const WORLD_GET_CURRENT_PSI_TIME: u32 = 0x00c9_1030;
const WORLD_GET_CURRENT_TIME: u32 = 0x00c9_1020;
const WORLD_LINEAR_CAST: u32 = 0x00c9_2430;
const WORLD_OBJECT_ADD_PROPERTY: u32 = 0x00cd_2be0;
const WORLD_OBJECT_REMOVE_PROPERTY: u32 = 0x00cd_2a50;
const WORLD_PREPARE_STEP: u32 = 0x00c9_1bd0;
const WORLD_SET_CURRENT_TIME: u32 = 0x00c9_1040;
const WORLD_STEP_DELTA_TIME: u32 = 0x00c9_1b10;
const WORLD_STEP_DONE: u32 = 0x00c9_1060;
const WORLD_STEP_MULTITHREADED: u32 = 0x00c9_3ae0;
const WRAPPED_CONSTRAINT_DATA: u32 = 0x00cd_f6c0;
const WORLD_CALLS: &[u32] = &[
    COPY_ELEMENTS,
    0x0040_3e20,
    0x0040_ebd0,
    0x0043_9410,
    0x0043_b300,
    0x0043_b4f0,
    0x0045_8840,
    0x0045_cec0,
    0x004a_e6a0,
    0x004e_e840,
    0x0056_0d80,
    0x0056_0e10,
    0x0056_16d0,
    0x0056_1800,
    0x0056_d380,
    0x0065_3270,
    0x0065_3290,
    0x0066_d6a0,
    0x006e_5cc0,
    0x008c_ffa0,
    0x0096_ae90,
    0x009c_1a70,
    0x009c_1aa0,
    0x00a2_9680,
    0x00aa_13e0,
    0x00c6_63d0,
    0x00c6_6a00,
    0x00c6_6e20,
    0x00c6_6f10,
    0x00c6_74d0,
    0x00c6_76e0,
    0x00c6_7850,
    0x00c6_7aa0,
    0x00c6_7f20,
    0x00c6_8a00,
    0x00c6_8ae0,
    0x00c6_8b50,
    0x00c6_8de0,
    0x00c6_8f50,
    0x00c6_a640,
    0x00c6_aac0,
    0x00c7_f640,
    0x00c7_f750,
    0x00c7_f9e0,
    0x00c7_fcc0,
    0x00c7_ff40,
    0x00c8_02d0,
    0x00c8_0330,
    0x00c8_03a0,
    0x00c8_04d0,
    0x00c8_0570,
    0x00c8_0700,
    0x00c8_0930,
    0x00c8_0a30,
    0x00c8_0aa0,
    0x00c8_0c00,
    0x00c8_0ce0,
    0x00c8_28f0,
    0x00c8_55f0,
    0x00c8_5750,
    0x00c8_5770,
    0x00c8_5ce0,
    0x00c8_5ef0,
    0x00c8_76a0,
    0x00c8_7c30,
    0x00c8_9ac0,
    0x00c8_f510,
    0x00c9_08c0,
    0x00c9_0940,
    0x00c9_0b80,
    0x00c9_1020,
    0x00c9_1030,
    0x00c9_1040,
    0x00c9_1060,
    0x00c9_1120,
    0x00c9_1140,
    0x00c9_14d0,
    0x00c9_1620,
    0x00c9_1b10,
    0x00c9_1bd0,
    0x00c9_1f70,
    0x00c9_2040,
    0x00c9_2430,
    0x00c9_2a80,
    0x00c9_2c70,
    0x00c9_36a0,
    0x00c9_3ae0,
    0x00c9_51b0,
    0x00c9_54e0,
    0x00c9_7370,
    0x00c9_7d30,
    0x00c9_7e80,
    0x00c9_7f50,
    0x00c9_c1d0,
    0x00ca_b3c0,
    0x00ca_c910,
    0x00ca_dca0,
    0x00ca_e7f0,
    0x00ca_e900,
    0x00ca_fd90,
    0x00cb_2240,
    0x00cb_2d90,
    0x00cb_b930,
    0x00cb_bfa0,
    0x00cb_bfb0,
    0x00cb_bfc0,
    0x00cb_f400,
    0x00cb_f6b0,
    0x00cb_f860,
    0x00cb_fba0,
    0x00cc_00e0,
    0x00cc_04d0,
    0x00cc_0d60,
    0x00cd_06c0,
    0x00cd_25d0,
    0x00cd_2a50,
    0x00cd_2be0,
    0x00cd_f6c0,
    0x00cd_ff60,
    0x00ce_0020,
    0x00d0_6f80,
    0x00ec_61c0,
    0x00ec_62c0,
    0x00ec_658f,
    0x00ec_9e10,
    0x00ec_9f70,
    0x00ec_a1d0,
];

fn copy_bytes(e: &mut Engine, dst: u32, src: u32, n: u32) {
    let bytes = e.mem.bytes(src, n);
    e.mem.write(dst, &bytes);
}
fn store4(e: &mut Engine, addr: u32, v: [f32; 4]) {
    for (i, lane) in v.iter().enumerate() {
        e.mem.set_f32(addr.wrapping_add(4 * i as u32), *lane);
    }
}
fn load4(e: &Engine, addr: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.f32(addr.wrapping_add(o)))
}
type CallLog = Rc<RefCell<Vec<Vec<u32>>>>;
type Log = Vec<Vec<u32>>;
struct Rig {
    proxy: Proxy,
}
struct Integration {
    proxy: Proxy,
    step: u32,
    velocity: u32,
}
fn body_object(e: &mut Engine, id: u32) -> u32 {
    let holder = e.mem.alloc(0x400);
    e.mem.set_u32(holder + 0x350, id);
    let body = object(e, &[(0x94, HOLDER_D), (0xf4, TRANSFORM_D)]);
    e.mem.set_u32(body + 0x50, holder);
    e.mem.set_u32(body + 8, id + 0x1000);
    body
}

fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x200);
    for (offset, target) in slots {
        e.mem.set_u32(vtable + offset, *target);
    }
    let object = e.mem.alloc(0x200);
    e.mem.set_u32(object, vtable);
    object
}

fn constructor_doubles(e: &mut Engine, hk_world: u32, expected_cinfo: u32) -> u32 {
    let created = e.mem.alloc(0x360);
    let allocator = counted_object(e, 0x0400_d100, 0x0400_d200);
    e.register_double(0x0400_d200, move |_, a| {
        assert_eq!(a[1], 0x360);
        ret(created)
    });
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(TLS_GET_VALUE, move |_, _| ret(router));
    let mut slots = vec![0; 0x30];
    slots[0x8c / 4] = 0x0400_d28c;
    slots[0x94 / 4] = GETTER;
    slots[0xbc / 4] = 0x0400_d2bc;
    e.put_vtable(0x010c_40b4, &slots);
    e.register_double(GETTER, move |_, _| ret(hk_world));
    quiet(e, &[0x00a5_d3a0]);
    e.register_double(0x0400_d2bc, move |_, a| {
        assert_eq!(a[1], expected_cinfo);
        Ret::default()
    });
    quiet(
        e,
        &[0x0400_d28c, 0x00c9_5a80, HAVOK_RELEASE, 0x00cb_fd20, MEMSET],
    );
    created
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn counted_object(e: &mut Engine, table: u32, delete_address: u32) -> u32 {
    e.put_vtable(table, &[0, delete_address]);
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object, table);
    e.mem.set_u32(object + 4, 1);
    object
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn memset_double(e: &mut Engine) {
    e.register_double(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![0; a[2] as usize]);
        Ret::default()
    });
}

fn link_to(e: &mut Engine, body: u32) -> u32 {
    let link = e.mem.alloc(0x20);
    e.mem.set_u32(link + 0xc, body);
    link
}

fn phantom(e: &mut Engine, proxy: Proxy, vt: u32) -> u32 {
    let phantom = proxy_object(e, 0x400, vt);
    let motion_state = e.mem.alloc(0x100);
    let world = e.mem.alloc(0x200);
    let input = e.mem.alloc(0x100);
    e.mem.set_u32(phantom + 0x18, motion_state);
    e.mem.set_u32(phantom + 8, world);
    e.mem.set_u32(world + 0x78, input);
    e.mem.set_u32(proxy.addr() + 0x30, phantom);
    phantom
}

fn proxy_object(e: &mut Engine, size: u32, vt: u32) -> u32 {
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn setup_callees(e: &mut Engine) {
    noop(
        e,
        &[
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            ENTITY_REMOVE_LISTENER,
            PHANTOM_REMOVE_LISTENER,
            WORLD_OBJECT_ADD_PROPERTY,
        ],
    );
    e.register_double(COS, |_, a| f64_arg(a).cos().into_ret());
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| 0u32.into_ret());
    }
}

fn f64_arg(words: &[u32]) -> f64 {
    f64::from_bits(words[0] as u64 | (words[1] as u64) << 32)
}

fn movement_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn removal_entity(e: &mut Engine, flags: u32) -> (u32, u32) {
    let owner = e.mem.alloc(0x20);
    e.mem.set_u32(owner + 0x10, flags);
    let entity = e.mem.alloc(0x100);
    e.mem.set_u8(entity + 0x28, 1);
    e.mem.set_u8(entity + 0x20, 0x20);
    e.mem.set_u32(entity + 0x30 + 0xc, owner);
    (entity, owner)
}

fn proxy_array(e: &mut Engine, at: u32, elems: &[u32], capacity: u32) -> u32 {
    let data = e.mem.alloc((capacity & CAPACITY_MASK).max(1) * 4);
    for (i, word) in elems.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *word);
    }
    e.mem.set_u32(at, data);
    e.mem.set_u32(at + 4, elems.len() as u32);
    e.mem.set_u32(at + 8, capacity);
    data
}

fn pointer_array(e: &mut Engine, items: &[u32]) -> u32 {
    let array = e.mem.alloc(items.len() as u32 * 4 + 16);
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(array + i as u32 * 4, *item);
    }
    array
}

fn movement_calls_to(e: &Engine, addr: u32) -> Log {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|call| call.0 == addr)
        .map(|call| call.1.clone())
        .collect()
}

fn addresses(calls: &[(u32, Vec<u32>)]) -> Vec<u32> {
    calls.iter().map(|(address, _)| *address).collect()
}

fn pick_fixture(e: &mut Engine, world: u32) -> (Ptr<BhkWorld>, u32, u32) {
    let this = world_with(e, world);
    let pick = e.mem.alloc(0xb0);
    e.set_global(GLOBAL_PICK_COUNT_OVERRIDE, 0u8);
    e.set_global(GLOBAL_PICK_LIMIT_SELECTOR, 0u8);
    e.set_global(GLOBAL_PICK_LIMIT_NORMAL, 1.0f32);
    e.set_global(GLOBAL_WORLD_FLOAT, 0.5f32);
    let stream = e.mem.alloc(0x40);
    e.mem.set_u32(stream + 4, stream + 0x20);
    // RDTSC records use the host clock; compare the no-room path (agent_world precedent).
    e.mem.set_u32(stream + 0xc, stream + 0x20);
    e.set_global(GLOBAL_PROFILE_SLOT, 3u32);
    e.register_double(TLS_GET_VALUE, move |_, a| {
        assert_eq!(a, [3]);
        ret(stream)
    });
    quiet(e, &[PICK_CALC_TO]);
    (this, pick, stream)
}

fn world_with(e: &mut Engine, hk_world: u32) -> Ptr<BhkWorld> {
    let this: Ptr<BhkWorld> = e.new_object();
    let mut slots = vec![0; 0x30];
    slots[0x94 / 4] = GETTER;
    e.put_vtable(0x0400_0000, &slots);
    e.mem.set_u32(this.addr(), 0x0400_0000);
    e.mem.set_u32(this.addr() + 0x98, hk_world);
    e.register_double(GETTER, |e, a| ret(e.mem.u32(a[0] + 0x98)));
    this
}

fn manifold(e: &mut Engine, proxy: Proxy, entries: &[u32]) {
    let me = proxy.addr();
    let data = e.mem.alloc(ROOT_CD_POINT_SIZE * 4);
    for (i, entry) in entries.iter().enumerate() {
        copy_bytes(
            e,
            data + ROOT_CD_POINT_SIZE * i as u32,
            *entry,
            ROOT_CD_POINT_SIZE,
        );
    }
    e.mem.set_u32(me + 0x74, data);
    e.mem.set_u32(me + 0x78, entries.len() as u32);
    e.mem.set_u32(me + 0x7c, 4);
}

fn list_item(e: &mut Engine) -> u32 {
    object(e, &[(4, RECORD_D)])
}

fn chain(e: &mut Engine, entries: &[u32]) -> u32 {
    let block = e.mem.alloc(0x200);
    let table = e.mem.alloc(0x100 * 0x30);
    for (index, entry) in entries.iter().enumerate() {
        e.mem.set_u32(table + 0x30 * index as u32, *entry);
    }
    e.mem.set_u32(block + 0xac, table);
    e.mem.set_u16(block + 0xb0, entries.len() as u16);
    block
}

fn once_world(e: &mut Engine, this: Ptr<BhkWorld>, world: u32) {
    e.mem.set_u32(this.addr() + 0x9c, 0);
    e.register_double(GETTER, move |e, a| {
        let calls = e.mem.u32(a[0] + 0x9c);
        e.mem.set_u32(a[0] + 0x9c, calls + 1);
        ret(if calls == 0 { world } else { 0 })
    });
}

fn install_cast(e: &mut Engine) {
    e.register_double(CAST, |e, a| match a[1] {
        TYPE_HOLDER | TYPE_ENTITY_HOLDER => movement_ret(e.mem.u32(a[0] + 8)),
        TYPE_CONSTRAINT => movement_ret(a[0]),
        _ => movement_ret(0),
    });
}

fn contact(e: &mut Engine, collidable: u32, normal: [f32; 3], distance: f32) -> u32 {
    let c = e.mem.alloc(ROOT_CD_POINT_SIZE);
    store4(e, c + 0x10, [normal[0], normal[1], normal[2], distance]);
    e.mem.set_u32(c + 0x48, collidable);
    c
}

fn adopt(e: &mut Engine, parent: u32, children: &[u32]) {
    let block = e.mem.alloc(0x100);
    let list = e.mem.alloc(0x100);
    for (index, child) in children.iter().enumerate() {
        e.mem.set_u32(list + 4 * index as u32, *child);
    }
    e.mem.set_u32(block + 0xa0, list);
    e.mem.set_u16(block + 0xa6, children.len() as u16);
    e.mem.set_u32(parent + 0x60, block);
}

fn list_doubles(e: &mut Engine) {
    e.register_double(LIST_ASSIGN, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        Ret::default()
    });
    movement_quiet(e, &[LIST_NODE_DESTRUCT, POOL_FREE, RECORD_D]);
    answer(e, IMPORT_INTERLOCKED_DECREMENT, 0);
}

fn answer(e: &mut Engine, addr: u32, value: u32) {
    e.register_double(addr, move |_, _| movement_ret(value));
}

fn movement_quiet(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register_double(*addr, |_, _| Ret::default());
    }
}

fn calls_to(calls: &[(u32, Vec<u32>)], address: u32) -> Vec<Vec<u32>> {
    calls
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, args)| args.clone())
        .collect()
}

fn cinfo_block(e: &mut Engine, phantom: u32) -> u32 {
    let cinfo = e.mem.alloc(0x80);
    store4(e, cinfo + 0x10, [1.0, 2.0, 3.0, 4.0]);
    store4(e, cinfo + 0x30, [0.0, 2.0, 0.0, 0.0]);
    for (offset, value) in [
        (0x20u32, 1.5f32),
        (0x24, 2.5),
        (0x28, 3.5),
        (0x40, 4.5),
        (0x44, 5.5),
        (0x4c, 6.5),
        (0x50, 7.5),
        (0x58, 8.5),
        (0x5c, 9.5),
        (0x60, 10.5),
        (0x64, 1.0),
        (0x68, 11.5),
    ] {
        e.mem.set_f32(cinfo + offset, value);
    }
    e.mem.set_u32(cinfo + 0x48, phantom);
    e.mem.set_u32(cinfo + 0x54, 9);
    e.mem.set_u32(cinfo + 0x6c, 12);
    e.mem.set_u8(cinfo + 0x70, 1);
    cinfo
}

fn allocator_with_log(e: &mut Engine) -> (u32, u32) {
    let router = e.mem.alloc(0x20);
    let allocator = e.mem.alloc(0x10);
    let record = e.mem.alloc(0x40);
    vtable_at(
        e,
        0x0400_e000,
        &[(4, 0x0400_e0f0), (0xc, 0x0400_e0f4), (0x10, 0x0400_e0f8)],
    );
    e.mem.set_u32(allocator, 0x0400_e000);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(TLS_GET_VALUE, move |_, _| ret(router));
    e.register_double(0x0400_e0f0, |e, a| ret(e.mem.alloc(a[1].max(0x100))));
    e.register_double(0x0400_e0f4, |e, a| {
        ret(e.mem.alloc(e.mem.u32(a[1]).max(16)))
    });
    e.register_double(0x0400_e0f8, move |e, a| {
        let count = e.mem.u32(record);
        e.mem.set_u32(record + 4 + count * 8, a[1]);
        e.mem.set_u32(record + 8 + count * 8, a[2]);
        e.mem.set_u32(record, count + 1);
        Ret::default()
    });
    (allocator, record)
}

fn vtable_at(e: &mut Engine, address: u32, slots: &[(u32, u32)]) {
    let mut table = vec![0u32; 0x80];
    for &(offset, target) in slots {
        table[(offset / 4) as usize] = target;
    }
    e.put_vtable(address, &table);
}

fn mark_scope(e: &mut Engine) {
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x77);
}

fn scope_marker(e: &mut Engine) -> u32 {
    let tls = e.tls();
    e.mem.set_u32(tls + SCOPE_WORD, 7);
    tls
}

fn put_vector(e: &mut Engine, at: u32, lanes: [f32; 4]) {
    for (index, lane) in lanes.iter().enumerate() {
        e.mem.set_u32(at + 4 * index as u32, lane.to_bits());
    }
}

fn replacement_scene(
    e: &mut Engine,
    kind: u32,
    pivots: ([f32; 4], [f32; 4]),
) -> (u32, u32, u32, u32, u32) {
    replacement_doubles(e);
    let first = body_object(e, 0x11);
    let second = body_object(e, 0x22);
    let links = (link_to(e, first), link_to(e, second));
    let data = data_object(e, kind, pivots.0, pivots.1);
    let item = constraint_object(e, data, 0, links.0, links.1);
    let (root, _) = constrained_node(e, &[item]);
    let created = e.mem.alloc(0x40);
    answer(e, ALLOCATE, created);
    (root, item, first, second, created)
}

fn replacement_doubles(e: &mut Engine) {
    constraint_doubles(e);
    movement_quiet(
        e,
        &[
            REF_OBJECT_CONSTRUCT,
            RELEASE_SLOT,
            DISABLE_CONSTRAINT,
            SET_ID_D,
            IMPORT_INTERLOCKED_INCREMENT,
        ],
    );
    e.register_double(CINFO_SET_DATA, |e, a| {
        let cinfo = e.mem.bytes(a[0], 0x14);
        e.mem.write(SAVED + 0x10, &cinfo);
        Ret::default()
    });
    e.register_double(CINFO_CREATE_DATA, |e, a| {
        let spring = e.mem.alloc(0x100);
        e.mem.set_u32(a[0] + 4, spring);
        e.mem.set_u32(SAVED, spring);
        Ret::default()
    });
    e.register_double(SET_TRANSFORMED_POS, |e, a| {
        let pivot = e.mem.bytes(a[2], 16);
        e.mem.write(a[0], &pivot);
        Ret::default()
    });
    e.register_double(CONSTRAINT_INIT, |e, a| {
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0x20, KIND_D);
        let data = e.mem.alloc(0x100);
        e.mem.set_u32(data, vtable);
        e.mem.set_u32(data + 0x40, 3);
        let havok = e.mem.alloc(0x40);
        e.mem.set_u32(havok + 0xc, data);
        e.mem.set_u32(a[0] + 8, havok);
        Ret::default()
    });
    adding_doubles(e);
    let mut slots = vec![0; SPRING_SLOTS];
    slots[0x9c / 4] = SET_ID_D;
    e.put_vtable(VTABLE_STIFF_SPRING, &slots);
}

fn adding_doubles(e: &mut Engine) {
    e.register_double(POOL_ALLOCATE, |e, _| movement_ret(e.mem.alloc(8)));
    movement_quiet(e, &[IMPORT_INTERLOCKED_INCREMENT]);
    e.register_double(LIST_ASSIGN, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        Ret::default()
    });
}

fn constraint_doubles(e: &mut Engine) {
    e.register_double(RTTI_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x44)));
    e.register_double(BODY_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x48)));
    e.register_double(BODY2_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x4c)));
    e.register_double(HOLDER_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x50)));
    e.register_double(KIND_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x40)));
    movement_quiet(e, &[TRANSFORM_D, DELETE_D]);
}

fn constrained_node(e: &mut Engine, items: &[u32]) -> (u32, u32) {
    install_cast(e);
    let root = node(e);
    let (_, wrapper, _) = collision(e, root, 0, &[]);
    constraint_list(e, wrapper, items);
    (root, wrapper)
}

fn constraint_list(e: &mut Engine, wrapper: u32, items: &[u32]) -> u32 {
    let mut cell = wrapper + 0x14;
    for (index, item) in items.iter().enumerate() {
        e.mem.set_u32(cell, *item);
        if index + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(cell + 4, next);
            cell = next;
        }
    }
    wrapper + 0x14
}

fn collision(e: &mut Engine, node: u32, filter: u32, slots: &[(u32, u32)]) -> (u32, u32, u32) {
    let tracker = e.mem.alloc(0x40);
    let holder = e.mem.alloc(0x40);
    let wrapper = object(e, slots);
    let body = e.mem.alloc(0x400);
    e.mem.set_u32(node + 0x1c, tracker);
    e.mem.set_u32(tracker + 8, holder);
    e.mem.set_u32(holder + 0x10, wrapper);
    e.mem.set_u32(wrapper + 8, body);
    e.mem.set_u32(body + 0x2c, filter);
    (holder, wrapper, body)
}

fn node(e: &mut Engine) -> u32 {
    e.register_double(CHILDREN_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x60)));
    object(e, &[(0xc, CHILDREN_D)])
}

fn data_object(e: &mut Engine, kind: u32, pivot_a: [f32; 4], pivot_b: [f32; 4]) -> u32 {
    let data = object(e, &[(0x20, KIND_D)]);
    e.mem.set_u32(data + 0x40, kind);
    put_vector(e, data + 0x50, pivot_a);
    put_vector(e, data + 0x90, pivot_b);
    data
}

fn constraint_object(e: &mut Engine, data: u32, owner: u32, first: u32, second: u32) -> u32 {
    let chain = e.mem.alloc(8);
    e.mem.set_u32(chain + 4, TYPE_CONSTRAINT);
    let havok = e.mem.alloc(0x40);
    e.mem.set_u32(havok + 0xc, data);
    e.mem.set_u32(havok + 8, owner);
    let item = object(
        e,
        &[
            (4, DELETE_D),
            (8, RTTI_D),
            (0x9c, SET_ID_D),
            (0xcc, BODY_D),
            (0xd0, BODY2_D),
        ],
    );
    e.mem.set_u32(item + 8, havok);
    e.mem.set_u32(item + 0x44, chain);
    e.mem.set_u32(item + 0x48, first);
    e.mem.set_u32(item + 0x4c, second);
    item
}

fn engine(e: &mut Engine) {
    e.call_log = Some(Vec::new());
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn moving_copy(e: &mut Engine) {
    e.register_double(COPY_ELEMENTS, |e, a| {
        if a[2] != 0 {
            let moved = e.mem.bytes(a[1], a[2] * 8);
            e.mem.write(a[0], &moved);
        }
        Ret::default()
    });
}

fn interlocked_doubles(e: &mut Engine) {
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register_double(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
}

fn array_table(e: &mut Engine) {
    e.put_vtable(VTABLE_ARRAY, &[0, ALLOC_D, FREE_D, 0]);
}

fn integration(e: &mut Engine, iterations: i32) -> Integration {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    e.mem.set_f32(me + 0x5c, 0.25);
    e.mem.set_f32(me + 0x58, 0.5);
    e.mem.set_i32(me + 0xac, iterations);
    vtable(e, PROXY_VTABLE, &[(0xc, UPDATE)]);
    e.mem.set_u32(me, PROXY_VTABLE);
    let phantom_vt = 0x0200_0900;
    vtable(e, phantom_vt, &[(0x10, GET_MOTION), (0x38, PHANTOM_CAST)]);
    let phantom = phantom(e, proxy, phantom_vt);
    let motion_state = e.mem.u32(phantom + 0x18);
    store4(e, motion_state + 0x30, [1.0, 2.0, 3.0, 4.0]);
    let motion = e.mem.alloc(0x100);
    e.register_double(GET_MOTION, move |_, _| motion.into_ret());
    let collector_vt = 0x0200_0a00;
    vtable(e, collector_vt, &[(8, RESET)]);
    let _c1 = proxy_object(e, 0x40, collector_vt);
    let _c2 = proxy_object(e, 0x40, collector_vt);
    noop(
        e,
        &[
            PHANTOM_CAST,
            UPDATE,
            RESET,
            PROXY_SORT_HITS,
            SHAPE_PHANTOM_SET_POSITION,
        ],
    );
    let step = e.mem.alloc(0x10);
    e.mem.set_f32(step + 8, 1.0 / 60.0);
    let velocity = e.mem.alloc(16);
    Integration {
        proxy,
        step,
        velocity,
    }
}

fn rig(e: &mut Engine) -> Rig {
    e.call_log = Some(Vec::new());
    e.map(0x0100_0000, 0x0030_0000);
    for (addr, value) in [
        (FLOAT_ZERO, 0.0f32),
        (FLOAT_ONE, 1.0),
        (FLOAT_THREE, 3.0),
        (FLOAT_HALF, 0.5),
        (FLOAT_PI, std::f32::consts::PI),
        (ONE_HUNDREDTH, 0.01),
        (EPSILON, 1.192_092_9e-7),
        (NEGATIVE_EPSILON, -1.192_092_9e-7),
        (TOLERANCE, 0.001),
        (SUPPORT_LIMIT, -0.08),
        (SAME_POINT_DISTANCE, 0.1),
        (SOLVER_TIME_STEP, 1.0 / 60.0),
        (NEAREST_LIMIT, 1.1),
    ] {
        e.set_global(addr, value);
    }
    e.mem.set_u32(FAR_DISTANCE, 0x7f7f_ffee);
    for (addr, value) in [
        (DOUBLE_ZERO, 0.0f64),
        (DOUBLE_NINE_TENTHS, 0.9f32 as f64),
        (DOUBLE_FOUR_TENTHS, 0.4f32 as f64),
        (DOUBLE_HALF, 0.5),
        (DOUBLE_TENTH, 0.1f32 as f64),
        (DOUBLE_TEN, 10.0),
        (DOUBLE_NEAR_ONE, 0.99f32 as f64),
    ] {
        e.mem.set_f64(addr, value);
    }
    for lane in 0..4 {
        e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
        e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
    }
    let stack = e.mem.alloc(0x2_0000);
    let allocator = e.mem.alloc(8);
    vtable(e, PROXY_ALLOCATOR_VTABLE, &[(0x10, FREE)]);
    e.mem.set_u32(allocator, PROXY_ALLOCATOR_VTABLE);
    let router = e.mem.alloc(0x40);
    e.mem.set_u32(router, stack);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(PROXY_MEMORY_ROUTER, move |_, _| router.into_ret());
    let stream = e.mem.alloc(0x400);
    e.mem.set_u32(stream + 4, stream + 0x40);
    e.mem.set_u32(stream + 0xc, stream + 0x40);
    e.mem.set_u32(MONITOR_SLOT, 5);
    e.register_double(PROXY_TLS_GET_VALUE, move |_, _| stream.into_ret());
    noop(e, &[FREE]);
    let proxy = e.new_object::<HkpCharacterProxy>();
    Rig { proxy }
}

fn vtable(e: &mut Engine, at: u32, slots: &[(u32, u32)]) {
    let count = slots.iter().map(|(o, _)| o / 4 + 1).max().unwrap_or(1);
    let mut words = vec![0u32; count as usize];
    for (offset, target) in slots {
        words[(*offset / 4) as usize] = *target;
    }
    e.put_vtable(at, &words);
}

fn log(e: &mut Engine) {
    e.call_log = Some(vec![]);
}

fn ray(e: &mut Engine, distance: f32, tag: u32) -> u32 {
    let block = e.mem.alloc(0x10);
    e.mem.set_u32(block, distance.to_bits());
    e.mem.set_u32(block + 4, tag);
    block
}

fn array(e: &mut Engine) -> u32 {
    e.register_double(ALLOC_D, |e, _| movement_ret(e.mem.alloc(0x400)));
    movement_quiet(e, &[FREE_D]);
    answer(e, REALLOC_D, 0x00c0_ffee);
    object(e, &[(4, ALLOC_D), (8, FREE_D), (0xc, REALLOC_D)])
}

fn dying_world(e: &mut Engine) -> (Ptr<BhkWorld>, u32) {
    world_with(e, 0);
    let this: Ptr<BhkWorld> = Ptr::new(e.mem.alloc(0xb0) + 0x10);
    e.mem.set_u32(this.addr(), 0x0400_0000);

    const KILL_SLOT: u32 = 0x0400_d38c;
    const FREE_SLOT: u32 = 0x0400_d3a4;
    vtable_at(
        e,
        WORLD_DESTRUCTOR_VTABLE,
        &[(0x8c, KILL_SLOT), (0x94, GETTER), (0xa4, FREE_SLOT)],
    );
    let (_, record) = allocator_with_log(e);
    quiet(e, &[HEAP_FREE, KILL_SLOT, FREE_SLOT, HAVOK_RELEASE]);
    interlocked_doubles(e);
    for (i, field) in [0x2cu32, 0x34, 0x3c, 0x44, 0x4c].into_iter().enumerate() {
        e.mem.set_u32(this.addr() + field, 0x0800_0000 + i as u32);
    }
    (this, record)
}

fn support_rig(e: &mut Engine, solved: [f32; 4], flag_offset: u32, velocity_offset: u32) -> Rig {
    let rig = rig(e);
    let me = rig.proxy.addr();
    let extract = 0x0900_0e00;
    vtable(e, PROXY_VTABLE, &[(0x10, extract)]);
    e.mem.set_u32(me, PROXY_VTABLE);
    e.register_double(extract, |e, a| {
        store4(e, a[2], [0.0, 1.0, 0.0, 0.0]);
        store4(e, a[2] + 0x10, [3.0, 0.0, 0.0, 0.0]);
        0u32.into_ret()
    });
    e.register_double(SIMPLEX_SOLVE, move |e, a| {
        let flags = e.mem.u32(a[0] + flag_offset);
        e.mem.set_u8(flags, 1);
        store4(e, a[1] + velocity_offset, solved);
        0u32.into_ret()
    });
    store4(e, me + 0x40, [0.0, 1.0, 0.0, 0.0]);
    e.mem.set_f32(me + 0xa4, 0.5);
    let (_, collidable) = owner_block(e, 0);
    let entry = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
    manifold(e, rig.proxy, &[entry]);
    rig
}

fn owner_block(e: &mut Engine, kind: u8) -> (u32, u32) {
    let owner = e.mem.alloc(0x200);
    let collidable = owner + 0x40;
    e.mem.set_u8(collidable + 0x10, 0xc0);
    e.mem.set_u8(collidable + 0x18, kind);
    (owner, collidable)
}

fn entity_with_owner(e: &mut Engine, flags: u32) -> (u32, u32) {
    let entity = e.mem.alloc(0x40);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u8(entity + 0x28, 1);
    e.mem.set_u32(entity + 0xc, owner);
    e.mem.set_u32(owner + 0x10, flags);
    (entity, owner)
}

fn chain_entry(e: &mut Engine, kind: u32) -> u32 {
    e.register_double(KIND_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x40)));
    let inner = object(e, &[(0x20, KIND_D)]);
    e.mem.set_u32(inner + 0x40, kind);
    let entry = e.mem.alloc(0x40);
    e.mem.set_u32(entry + 0xc, inner);
    entry
}

fn removal_object(e: &mut Engine, flags_at: u32, flags: u32) -> (u32, u32) {
    let body = e.mem.alloc(0x20);
    match flags_at {
        0x10 => e.mem.set_u32(body + 0x10, flags),
        _ => e.mem.set_u8(body + flags_at, flags as u8),
    }
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object + 0xc, body);
    (object, body)
}

fn assert_scope_restored(e: &mut Engine, tls: u32) {
    assert_eq!(e.mem.u32(tls + SCOPE_WORD), 7);
}

fn record_velocities(e: &mut Engine) {
    e.register_double(SET_LINEAR_VELOCITY, |e, a| {
        let vector = e.mem.bytes(a[1], 16);
        e.mem.write(SAVED, &vector);
        Ret::default()
    });
    e.register_double(SET_ANGULAR_VELOCITY, |e, a| {
        let vector = e.mem.bytes(a[1], 16);
        e.mem.write(SAVED + 0x10, &vector);
        Ret::default()
    });
    movement_quiet(e, &[NO_OP]);
}

fn recording_double(e: &mut Engine, address: u32, answer: u32) -> CallLog {
    let log: CallLog = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&log);
    e.register_double(address, move |_, a| {
        seen.borrow_mut().push(a.to_vec());
        Ret {
            eax: answer,
            ..Ret::default()
        }
    });
    log
}

fn stepping_world(e: &mut Engine, mode: u32) -> (Ptr<BhkWorld>, u32) {
    let world = e.mem.alloc(0x400);
    e.mem.set_u32(world + 0xf0, mode);
    let this = world_with(e, world);
    e.set(this, BhkWorld::bEnabled, true);
    e.set_global(GLOBAL_STEP_LENGTH, 0.5f32);
    e.set_global(GLOBAL_STEP_TIME, 0.25f32);
    e.set_global(GLOBAL_STEP_SCALE, 60.0f32);
    e.set_global(GLOBAL_STEP_FACTOR, 0.5f32);
    quiet(
        e,
        &[
            WORLD_BEFORE_STEP_A,
            WORLD_BEFORE_STEP_B,
            WORLD_GET_CURRENT_TIME,
            WORLD_SET_CURRENT_TIME,
            WORLD_PREPARE_STEP,
            WORLD_GET_CURRENT_PSI_TIME,
            WORLD_STEP_DELTA_TIME,
            WORLD_STEP_MULTITHREADED,
            ACQUIRE_MT_RESOURCES,
            0x00ec_62c0,
        ],
    );

    let steps = e.mem.alloc(8);
    e.register_double(WORLD_STEP_DONE, move |e, _| {
        let n = e.mem.u32(steps);
        e.mem.set_u32(steps, n + 1);
        ret((n >= 2) as u32)
    });
    (this, world)
}

fn calls(e: &mut Engine) -> Vec<(u32, Vec<u32>)> {
    e.call_log.take().unwrap()
}

fn tree_doubles(e: &mut Engine) {
    e.mem.set_u32(HALF, 0.5f32.to_bits());
    e.mem.set_u32(TREE_FLOAT, 0.75f32.to_bits());
    e.mem.set_f64(TREE_DOUBLE, 0.25);
    e.register_double(ALLOCATE, |e, a| {
        if a[0] == 0x14 && e.mem.u32(SAVED + 0x200) != 0 {
            return movement_ret(0);
        }
        movement_ret(e.mem.alloc(0x40))
    });
    e.register_double(CAPSULE_CONSTRUCT, |e, a| {
        let description = e.mem.bytes(a[1], 0x30);
        e.mem.write(SAVED, &description);
        e.mem.set_u32(a[0] + 8, 0x1234);
        movement_ret(a[0])
    });
    e.register_double(RIGID_BODY_CINFO_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0xd000);
        e.mem.set_u32(a[0] + 0x14, 3);
        Ret::default()
    });
    e.register_double(RIGID_BODY_CONSTRUCT, |e, a| {
        let cinfo = e.mem.bytes(a[1], 0xe0);
        e.mem.write(SAVED + 0x100, &cinfo);
        movement_ret(a[0])
    });
    let allocator = object(e, &[(0x10, FREE_D)]);
    let router = e.mem.alloc(0x40);
    e.mem.set_u32(router + 0x10, allocator);
    answer(e, MEMORY_ROUTER, router);
    movement_quiet(e, &[FREE_D]);
}

fn growing_array(e: &mut Engine) {
    e.register_double(ARRAY_GROW, |e, a| {
        let array = a[1];
        let old = e.mem.u32(array);
        let count = e.mem.u32(array + 4);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let fresh = e.mem.alloc(0x100);
        if count != 0 {
            let kept = e.mem.bytes(old, count * 4);
            e.mem.write(fresh, &kept);
        }
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity + a[2]);
        Ret::default()
    });
}

fn order(e: &Engine) -> Vec<u32> {
    e.call_log.as_ref().unwrap().iter().map(|c| c.0).collect()
}

fn action_list(e: &mut Engine) -> (u32, [u32; 3], [u32; 2]) {
    let items = [
        counted_object(e, 0x0400_2000, 0x0400_2100),
        counted_object(e, 0x0400_2200, 0x0400_2300),
        counted_object(e, 0x0400_2400, 0x0400_2500),
    ];
    let list = e.mem.alloc(8);
    let first = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    e.mem.set_u32(list, items[0]);
    e.mem.set_u32(list + 4, first);
    e.mem.set_u32(first, items[1]);
    e.mem.set_u32(first + 4, second);
    e.mem.set_u32(second, items[2]);
    (list, items, [first, second])
}

fn removal_setup(e: &mut Engine, proxy: Proxy, kind: u8, list: u32) -> (u32, u32, u32) {
    let (owner_x, collidable_x) = owner_block(e, kind);
    let (owner_y, collidable_y) = owner_block(e, kind);
    let entry_x = contact(e, collidable_x, [0.0, 1.0, 0.0], 0.5);
    let entry_y = contact(e, collidable_y, [0.0, 1.0, 0.0], 0.5);
    manifold(e, proxy, &[entry_x, entry_y]);
    proxy_array(e, proxy.addr() + list, &[owner_x, owner_y], 2);
    (owner_x, owner_y, collidable_y)
}

fn list_node(e: &mut Engine, item: u32, next: u32) -> u32 {
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, item);
    e.mem.set_u32(node + 4, next);
    node
}

fn ray_scene(e: &mut Engine, filter: u32) -> (u32, u32, u32, u32) {
    install_cast(e);
    e.register_double(FILL_D, |e, a| {
        e.mem.write(a[1], &[0xab; 64]);
        Ret::default()
    });
    answer(e, QUERY_SHAPE, 0x5000);
    e.register_double(CAST_CDECL, |_, a| {
        movement_ret(if a[0] == TYPE_RAY_SHAPE { 0x6000 } else { 0 })
    });
    e.register_double(RAY_CAST, |e, a| {
        let distance = e.mem.u32(a[1]);
        let tag = e.mem.u32(a[1] + 4);
        e.mem.set_u32(a[3] + 0x1c, distance);
        e.mem.set_u32(a[3], tag);
        movement_ret(1)
    });
    let node = node(e);
    let (holder, wrapper, body) = collision(e, node, filter, &[(0xf4, FILL_D)]);
    (node, holder, wrapper, body)
}

fn adding_world(e: &mut Engine, batching: bool) -> (Ptr<BhkWorld>, u32) {
    let world = 0x0500_0000;
    let this = world_with(e, world);
    if batching {
        e.set(this, BhkWorld::iBatchAdd, 1);
    }
    let entities = e.mem.alloc(0x3000 * 4);
    let phantoms = e.mem.alloc(0x400 * 4);
    let constraints = e.mem.alloc(0x400 * 4);
    let actions = e.mem.alloc(0x200 * 4);
    e.set(this, BhkWorld::pEntityBatch, Ptr::new(entities));
    e.set(this, BhkWorld::pPhantomBatch, Ptr::new(phantoms));
    e.set(
        this,
        BhkWorld::pConstraintInstanceBatch,
        Ptr::new(constraints),
    );
    e.set(this, BhkWorld::pActionBatch, Ptr::new(actions));
    quiet(
        e,
        &[
            HAVOK_ADD_REFERENCE,
            WORLD_ADD_ENTITY,
            WORLD_ADD_PHANTOM,
            WORLD_ADD_CONSTRAINT,
            WORLD_ADD_ACTION,
        ],
    );
    (this, world)
}

fn entity_batch_fixture(e: &mut Engine) -> (u32, u32, u32, u32, u32) {
    for lane in 0..4 {
        e.mem.set_u32(GLOBAL_ABSOLUTE_MASK + lane * 4, 0x7fff_ffff);
    }
    e.set_global(GLOBAL_TOLERANCE, 0.001f32);
    e.set_global(GLOBAL_ISLAND_SPLIT_FLAG, 1u8);
    let rigid = e.mem.alloc(0x200);
    let owner = e.mem.alloc(0x20);
    e.mem.set_u32(owner + 8, rigid);
    e.mem.set_u32(owner + 0x10, 0x1f);
    let island = e.mem.alloc(0x60);
    e.mem.set_u16(island + 0x20, 5);
    e.mem.set_u32(island + 0x48, 11);
    e.mem.set_u32(island + 0x4c, 22);

    let entity_a = e.mem.alloc(0x100);
    e.mem.set_u8(entity_a + 0x28, 1);
    e.mem.set_u8(entity_a + 0x20, 0x20);
    e.mem.set_u32(entity_a + 0x30 + 0xc, owner);
    e.mem.set_u32(entity_a + 0xcc, island);
    let entity_b = e.mem.alloc(0x100);
    e.mem.set_u32(entity_b + 0xcc, island);
    (rigid, owner, island, entity_a, entity_b)
}

fn object_with_slots(e: &mut Engine, slots: &[u32]) -> u32 {
    let table = e.mem.alloc(0x100);
    for slot in slots {
        e.mem.set_u32(table + slot, 0x7000_0000 + slot);
    }
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object, table);
    object
}

fn movement_engine(e: &mut Engine) {
    log(e);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_7000, 0x2000);
    e.map(0x0126_7000, 0x2000);
}

fn search_scene(e: &mut Engine) -> (u32, u32, u32, u32) {
    install_cast(e);
    moving_copy(e);
    let root = node(e);
    let a = node(e);
    let b = node(e);
    let c = node(e);
    let (holder_c, _, _) = collision(e, c, 0, &[]);
    adopt(e, b, &[c]);
    adopt(e, root, &[a, 0, b]);
    (root, a, b, holder_c)
}

fn phantom_with_owner(e: &mut Engine, flags: u8) -> (u32, u32) {
    let phantom = e.mem.alloc(0x40);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u8(phantom + 0x28, 2);
    e.mem.set_i8(phantom + 0x20, 0);
    e.mem.set_u32(phantom + 0x10 + 0xc, owner);
    e.mem.set_u8(owner + 0x14, flags);
    (phantom, owner)
}

fn proxy_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

fn new_collision_object(e: &mut Engine, flags: u16, world_object: u32) -> u32 {
    let object = e.mem.alloc(0x14);
    e.mem.set_u16(object + 0xc, flags);
    e.mem.set_u32(object + 0x10, world_object);
    object
}

fn kind_object(e: &mut Engine, kind: u32, vtable: u32) -> (Ptr, u32) {
    let inner = e.mem.alloc(0x20);
    e.mem.set_u32(inner, vtable);
    e.mem.set_u32(inner + 0xc, kind);
    e.mem.set_u32(inner + 8, 0x1111);
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object, inner);
    (Ptr::<()>::new(object), inner)
}

fn prepare_array_release_frees_the_data_and_clears_the_fields(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    movement_quiet(e, &[FREE_D]);
    array_table(e);
    let this = e.mem.alloc(0x10);
    e.mem.set_u32(this + 4, 0xd47a);
    e.mem.set_u32(this + 8, 3);
    e.mem.set_u32(this + 0xc, 4);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c8_0630, &args![this]);

    e.mem.set_u32(this, 0);
    e.mem.set_u32(this + 8, 3);
    args![this].to_vec()
}

fn prepare_array_scalar_deleting_destructor_frees_the_block_on_bit_zero(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    movement_quiet(e, &[FREE_D, POOL_FREE]);
    array_table(e);
    let this = e.mem.alloc(0x10);
    e.mem.set_u32(this + 4, 0xd47a);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c8_0660, &args![this, 0u32]);

    args![this, 3u32].to_vec()
}

fn prepare_proxy_checks_the_support_without_the_collector(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = support_rig(e, [0.0, -0.5, 0.0, 0.0], 0x74, 0x10);
    let direction = e.mem.alloc(16);
    store4(e, direction, [0.0, -1.0, 0.0, 0.0]);
    let info = e.mem.alloc(0x40);
    args![proxy, direction, info].to_vec()
}

fn prepare_proxy_removes_a_listener_by_moving_the_last_one_in(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    let _ = proxy_array(e, me + 0x80, &[0xa1, 0xb2, 0xc3], 4);
    args![proxy, 0xb2u32].to_vec()
}

fn prepare_proxy_checks_the_support_with_a_collector(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Rig { proxy } = support_rig(e, [1.0, 0.0, 0.0, 0.0], 0x84, 0x10);
    let direction = e.mem.alloc(16);
    store4(e, direction, [0.0, -1.0, 0.0, 0.0]);
    let info = e.mem.alloc(0x40);
    e.mem.set_u32(info, 9);
    let collector = e.mem.alloc(0x40);
    if stage == 0 {
        return args![proxy, direction, info, collector].to_vec();
    }

    e.call(0x00ca_e900, &args![proxy, direction, info, collector]);

    let _ = load4(e, info + 0x10);

    e.register_double(SIMPLEX_SOLVE, |e, a| {
        store4(e, a[1] + 0x10, [0.0, -1.0, 0.0, 0.0]);
        0u32.into_ret()
    });
    args![proxy, direction, info, collector].to_vec()
}

fn prepare_proxy_entity_removed_forgets_the_entity(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    noop(e, &[ENTITY_REMOVE_LISTENER]);
    let (owner_x, _owner_y, _collidable_y) = removal_setup(e, proxy, 1, 0x8c);
    args![me + 8, owner_x].to_vec()
}

fn prepare_proxy_phantom_removed_forgets_the_phantom(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    noop(e, &[PHANTOM_REMOVE_LISTENER]);
    let (owner_x, _owner_y, _collidable_y) = removal_setup(e, proxy, 2, 0x98);
    args![me + 0xc, owner_x].to_vec()
}

fn prepare_proxy_checks_the_support_with_its_own_collector(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    e.register_double(SIMPLEX_SOLVE, |e, a| {
        store4(e, a[1] + 0x10, [1.0, 0.0, 0.0, 0.0]);
        0u32.into_ret()
    });
    let direction = e.mem.alloc(16);
    store4(e, direction, [1.0, 0.0, 0.0, 0.0]);
    let info = e.mem.alloc(0x40);
    e.mem.set_u32(info, 9);
    e.mem.set_f32(info + 0x30, 5.0);
    args![proxy, direction, info].to_vec()
}

fn prepare_block_alloc_adds_slack_and_stores_the_alignment_distance(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let raw = 0x0300_0003;
    e.map(0x0300_0000, 0x1000);
    e.register_double(HEAP_ALLOC, move |_, _| ret(raw));
    args![0x5555u32, 0x20u32].to_vec()
}

fn prepare_pick_data_rigid_body_uses_signed_embedded_offset_and_type_byte(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this: Ptr<BhkPickData> = e.new_object();
    let collidable = e.mem.alloc(0x20);
    e.set(this, BhkPickData::rootCollidable, Ptr::new(collidable));
    e.mem.set_u8(collidable + 0x18, 1);
    e.mem.set_i8(collidable + 0x10, 4);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_6fd0, &args![this]);
    e.mem.set_u8(collidable + 0x18, 0);
    args![this].to_vec()
}

fn prepare_entity_listener_update_skips_zero_and_calls_each_non_null_entry(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let this: Ptr<BhkWorld> = e.new_object();
    let listeners = e.mem.alloc(12);
    let a = e.mem.alloc(4);
    let b = e.mem.alloc(4);
    e.mem.set_u32(this.addr() + 8, 1);
    e.set(this, BhkWorld::entityListeners, Ptr::new(listeners));
    e.set(this, BhkWorld::entityListenerCount, 3);
    e.mem.set_u32(listeners, a);
    e.mem.set_u32(listeners + 4, 0);
    e.mem.set_u32(listeners + 8, b);
    let mut listener_slots = vec![0; 7];
    listener_slots[0x18 / 4] = 0x0400_0100;
    e.put_vtable(0x0400_0000, &listener_slots);
    e.mem.set_u32(a, 0x0400_0000);
    e.mem.set_u32(b, 0x0400_0000);
    e.register_double(0x0400_0100, move |_, _a| Ret::default());
    args![this, 2.5f32].to_vec()
}

fn prepare_solver_value_reads_the_listener_list_again_each_pass(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this: Ptr<BhkWorld> = e.new_object();
    e.mem.set_u32(this.addr() + 8, 1);
    let first = e.mem.alloc(4);
    let second = e.mem.alloc(4);
    let longer = e.mem.alloc(8);
    let array = e.mem.alloc(4);
    let mut slots = vec![0; 7];
    slots[0x18 / 4] = 0x0400_0100;
    e.put_vtable(0x0400_0000, &slots);
    e.mem.set_u32(first, 0x0400_0000);
    e.mem.set_u32(second, 0x0400_0000);
    e.mem.set_u32(array, first);
    e.mem.set_u32(longer + 4, second);
    e.set(this, BhkWorld::entityListeners, Ptr::new(array));
    e.set(this, BhkWorld::entityListenerCount, 1);
    e.register_double(0x0400_0100, move |e, a| {
        if a[0] == first {
            e.set(this, BhkWorld::entityListeners, Ptr::new(longer));
            e.set(this, BhkWorld::entityListenerCount, 2);
        }
        Ret::default()
    });
    args![this, 2.5f32].to_vec()
}

fn prepare_proxy_integrates_and_moves_the_motion_state(e: &mut Engine) -> Vec<u32> {
    let Integration {
        proxy,
        step,
        velocity,
        ..
    } = integration(e, 0);
    let out = e.mem.alloc(0x100);
    let cursor = e.mem.alloc(8);
    e.mem.set_u32(cursor, out);
    args![proxy, step, velocity, cursor, 2i32].to_vec()
}

fn prepare_proxy_integrates_with_its_own_collectors(e: &mut Engine) -> Vec<u32> {
    let Integration {
        proxy,
        step,
        velocity,
        ..
    } = integration(e, 0);
    args![proxy, step, velocity].to_vec()
}

fn prepare_snapshot_save_returns_the_result_byte_and_closes_the_stream(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = world_with(e, 0x0500_0000);
    e.register_double(0x00cc_04d0, |e, a| {
        e.mem.set_u32(a[0] + 8, 0x77);
        Ret::default()
    });
    e.register_double(0x00cc_0d60, |e, a| {
        e.mem.set_u8(a[0], 1);
        Ret::default()
    });
    quiet(e, &[0x00cc_00e0]);
    log(e);
    if stage == 0 {
        return args![this, 0x1201u32].to_vec();
    }

    e.call(0x00c6_7430, &args![this, 0x1201u32]);

    quiet(e, &[0x00cc_0d60]);
    if stage == 1 {
        return args![this, 0x1201u32].to_vec();
    }

    e.call(0x00c6_7430, &args![this, 0x1201u32]);
    args![this, 0x1200u32].to_vec()
}

fn prepare_next_collision_object_is_found_depth_first(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    let root = node(e);
    let empty = node(e);
    let deep = node(e);
    let hit = node(e);
    let later = node(e);
    e.mem.set_u32(hit + 0x1c, 0x5555);
    e.mem.set_u32(later + 0x1c, 0x6666);
    adopt(e, deep, &[hit]);
    adopt(e, root, &[0, empty, deep, later]);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x00c8_02d0, &args![root]);

    let _ = movement_calls_to(e, CHILDREN_D).len();
    if stage == 1 {
        return args![later].to_vec();
    }

    e.call(0x00c8_02d0, &args![later]);
    args![empty].to_vec()
}

fn prepare_kind_payload_reads_the_word_at_8_for_kind_9(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (object, _) = kind_object(e, 9, 0);
    if stage == 0 {
        return args![object].to_vec();
    }

    e.call(0x00c7_ffd0, &args![object]);
    let (other, _) = kind_object(e, 7, 0);
    args![other].to_vec()
}

fn prepare_kind_payload_follows_the_holder_word_and_the_virtual_result(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    e.put_vtable(0x0090_2000, &[0, 0, 0, 0, 0x0090_3000]);
    e.register_double(0x0090_3000, |e, _| Ret {
        eax: e.global::<u32>(0x0090_4000),
        ..Ret::default()
    });
    e.map(0x0090_4000, 0x10);
    let (outer, inner) = kind_object(e, 8, 0x0090_2000);

    let holder = e.mem.alloc(0x20);
    e.mem.set_u32(holder, inner);
    e.mem.set_u32(outer.addr() + 0xc, holder);
    let record = e.mem.alloc(0x20);
    e.mem.set_u32(record + 0x8, 0x3333);

    e.set_global(0x0090_4000, record + 0x10);
    if stage == 0 {
        return args![outer].to_vec();
    }

    e.call(0x00c7_ffd0, &args![outer]);
    e.set_global(0x0090_4000, 0u32);
    if stage == 1 {
        return args![outer].to_vec();
    }

    e.call(0x00c7_ffd0, &args![outer]);
    e.set_global(0x0090_4000, 0x10u32);
    args![outer].to_vec()
}

fn prepare_rigid_body_gathering_appends_the_bodies_in_tree_order(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    install_cast(e);
    growing_array(e);
    let allocator = 0x00a1_10c0;
    let router = e.mem.alloc(0x40);
    e.mem.set_u32(router + 0x10, allocator);
    answer(e, MEMORY_ROUTER, router);
    let root = node(e);
    let plain = node(e);
    let child = node(e);
    let (_, _, _root_body) = collision(e, root, 0, &[]);
    let (_, _, _child_body) = collision(e, child, 0, &[]);
    adopt(e, root, &[plain, child]);
    let array = e.mem.alloc(0x10);
    if stage == 0 {
        return args![root, array].to_vec();
    }

    e.call(0x00c8_0930, &args![root, array]);
    let _ = e.mem.u32(array);

    args![0u32, array].to_vec()
}

fn prepare_holder_search_with_its_own_array_frees_the_block(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    let (root, _, _, _holder_c) = search_scene(e);
    array_table(e);
    let block = e.mem.alloc(0x400);
    answer(e, ALLOC_D, block);
    movement_quiet(e, &[FREE_D]);
    if stage == 0 {
        return args![root, 5u32].to_vec();
    }

    e.call(0x00c8_12d0, &args![root, 5u32]);
    let _ = movement_calls_to(e, ALLOC_D);

    args![root, 0u32].to_vec()
}

fn prepare_proxy_reweights_the_hits_against_the_vector(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let hits = e.mem.alloc(2 * ROOT_CD_POINT_SIZE);
    for i in 0..2u32 {
        let hit = hits + ROOT_CD_POINT_SIZE * i;
        store4(e, hit + 0x10, [0.0, 1.0, 0.0, 0.0]);
        e.mem.set_f32(hit + 0x1c, 2.0 + i as f32);
    }
    let vector = e.mem.alloc(16);
    store4(e, vector, [0.0, -3.0, 0.0, 0.0]);
    args![proxy, hits, 2i32, vector].to_vec()
}

fn prepare_proxy_finds_the_closest_manifold_point(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    e.mem.set_f32(proxy.addr() + 0x60, 1.0);
    let (_, collidable) = owner_block(e, 0);
    let hit = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
    let far = contact(e, collidable, [1.0, 0.0, 0.0], 0.5);
    let near_one = contact(e, collidable, [0.0, 1.0, 0.0], 0.45);
    manifold(e, proxy, &[far, near_one]);
    if stage == 0 {
        return args![proxy, hit].to_vec();
    }

    e.call(0x00ca_cf10, &args![proxy, hit]);
    manifold(e, proxy, &[far]);
    args![proxy, hit].to_vec()
}

fn prepare_collision_flag_bit_is_set_or_cleared_down_the_tree(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    let root = node(e);
    let child = node(e);
    let bare = node(e);
    let first = e.mem.alloc(0x40);
    let second = e.mem.alloc(0x40);
    e.mem.set_u32(root + 0x1c, first);
    e.mem.set_u32(child + 0x1c, second);
    e.mem.set_u16(first + 0xc, 0x0100);
    e.mem.set_u16(second + 0xc, 0x0001);
    adopt(e, root, &[child, 0, bare]);
    if stage == 0 {
        return args![0x101u32, root].to_vec();
    }

    e.call(0x00c8_0330, &args![0x101u32, root]);

    args![0x100u32, root].to_vec()
}

fn prepare_debug_color_update_pops_pairs_from_the_back(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let this = world_with(e, 0);
    let pairs = pointer_array(e, &[1, 2, 3, 4, 5, 6]);
    e.set(this, BhkWorld::debugColorData, Ptr::new(pairs));
    e.set(this, BhkWorld::debugColorCount, 3);
    e.set_global(0x0126_81e0, 0x0777_0000u32);
    quiet(e, &[0x00c9_84a0]);

    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_88b0, &args![this]);

    e.set(this, BhkWorld::debugColorCount, 3);
    e.set(this, BhkWorld::pDebugger, Ptr::new(0x0700_0000));
    log(e);
    args![this].to_vec()
}

fn prepare_constraint_enabling_leaves_owned_and_other_constraints_alone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    constraint_doubles(e);
    movement_quiet(e, &[SET_ID_D, ENABLE_CONSTRAINT]);
    let body = body_object(e, 0x55);
    let link = link_to(e, body);

    let data = data_object(e, 2, [0.0; 4], [0.0; 4]);
    let owned = constraint_object(e, data, 0x5555, link, 0);

    let other_data = data_object(e, 3, [0.0; 4], [0.0; 4]);
    let other = constraint_object(e, other_data, 0, link, 0);

    let plain = object(e, &[(8, RTTI_D)]);
    let (root, _) = constrained_node(e, &[plain, owned, other]);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x00c8_0700, &args![root]);

    let _ = e.mem.u32(owned + 8);
    args![0u32].to_vec()
}

fn prepare_constraint_enabling_hands_kind_eight_constraints_to_the_body_and_drops_them(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    constraint_doubles(e);
    list_doubles(e);
    movement_quiet(e, &[ATTACH_BODY, IMPORT_INTERLOCKED_INCREMENT]);
    let body = body_object(e, 0x66);
    let link = link_to(e, body);
    let data = data_object(e, 8, [0.0; 4], [0.0; 4]);
    let item = constraint_object(e, data, 0, link, 0);
    let (root, wrapper) = constrained_node(e, &[item]);
    if stage == 0 {
        return args![root].to_vec();
    }

    e.call(0x00c8_0700, &args![root]);

    let again = constraint_object(e, data, 0, link, 0);
    constraint_list(e, wrapper, &[again]);
    answer(e, IMPORT_INTERLOCKED_DECREMENT, 1);
    args![root].to_vec()
}

fn prepare_constraint_enabling_walks_the_children(e: &mut Engine) -> Vec<u32> {
    movement_engine(e);
    constraint_doubles(e);
    movement_quiet(e, &[SET_ID_D, ENABLE_CONSTRAINT]);
    let body = body_object(e, 0x55);
    let link = link_to(e, body);
    let data = data_object(e, 2, [0.0; 4], [0.0; 4]);
    let item = constraint_object(e, data, 0, link, 0);
    let (child, _) = constrained_node(e, &[item]);
    let parent = node(e);
    adopt(e, parent, &[child]);
    args![parent].to_vec()
}

fn prepare_constraint_enabling_sets_the_body_id_and_enables_the_havok_constraint_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let kind = [2, 7, 13][0];

    movement_engine(e);
    constraint_doubles(e);
    e.register_double(SET_ID_D, |e, a| {
        let havok = e.mem.u32(a[0] + 8);
        e.mem.set_u32(havok + 8, 0x7777);
        Ret::default()
    });
    movement_quiet(e, &[ENABLE_CONSTRAINT]);
    let body = body_object(e, 0x55);
    let link = link_to(e, body);
    let data = data_object(e, kind, [0.0; 4], [0.0; 4]);
    let item = constraint_object(e, data, 0, link, 0);
    let (root, _) = constrained_node(e, &[item]);
    args![root].to_vec()
}

fn prepare_constraint_enabling_sets_the_body_id_and_enables_the_havok_constraint_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let kind = [2, 7, 13][1];

    movement_engine(e);
    constraint_doubles(e);
    e.register_double(SET_ID_D, |e, a| {
        let havok = e.mem.u32(a[0] + 8);
        e.mem.set_u32(havok + 8, 0x7777);
        Ret::default()
    });
    movement_quiet(e, &[ENABLE_CONSTRAINT]);
    let body = body_object(e, 0x55);
    let link = link_to(e, body);
    let data = data_object(e, kind, [0.0; 4], [0.0; 4]);
    let item = constraint_object(e, data, 0, link, 0);
    let (root, _) = constrained_node(e, &[item]);
    args![root].to_vec()
}

fn prepare_constraint_enabling_sets_the_body_id_and_enables_the_havok_constraint_variant_2(
    e: &mut Engine,
) -> Vec<u32> {
    let kind = [2, 7, 13][2];

    movement_engine(e);
    constraint_doubles(e);
    e.register_double(SET_ID_D, |e, a| {
        let havok = e.mem.u32(a[0] + 8);
        e.mem.set_u32(havok + 8, 0x7777);
        Ret::default()
    });
    movement_quiet(e, &[ENABLE_CONSTRAINT]);
    let body = body_object(e, 0x55);
    let link = link_to(e, body);
    let data = data_object(e, kind, [0.0; 4], [0.0; 4]);
    let item = constraint_object(e, data, 0, link, 0);
    let (root, _) = constrained_node(e, &[item]);
    args![root].to_vec()
}

fn prepare_release_held_object_leaves_an_empty_scene_object_and_a_null_scene_object_alone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let scene_object = e.mem.alloc(0x40);
    let collision_object = new_collision_object(e, 0, 0);
    e.mem.set_u32(collision_object + 8, scene_object);
    if stage == 0 {
        return args![collision_object, 0u32].to_vec();
    }

    e.call(0x00c6_71f0, &args![collision_object, 0u32]);

    e.mem.set_u32(collision_object + 8, 0);
    args![collision_object, 0u32].to_vec()
}

fn prepare_release_held_object_releases_the_object_held_by_the_scene_object_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (count, _deleted) = [(1u32, true), (2, false)][0];

    e.register_double(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
    let held = object_with_slots(e, &[4]);
    e.mem.set_u32(held + 4, count);
    let _ = recording_double(e, 0x7000_0004, 0);
    let scene_object = e.mem.alloc(0x40);
    e.mem.set_u32(scene_object + 0x1c, held);
    let collision_object = new_collision_object(e, 0, 0);
    e.mem.set_u32(collision_object + 8, scene_object);
    args![collision_object, 0u32].to_vec()
}

fn prepare_release_held_object_releases_the_object_held_by_the_scene_object_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (count, _deleted) = [(1u32, true), (2, false)][1];

    e.register_double(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
    let held = object_with_slots(e, &[4]);
    e.mem.set_u32(held + 4, count);
    let _ = recording_double(e, 0x7000_0004, 0);
    let scene_object = e.mem.alloc(0x40);
    e.mem.set_u32(scene_object + 0x1c, held);
    let collision_object = new_collision_object(e, 0, 0);
    e.mem.set_u32(collision_object + 8, scene_object);
    args![collision_object, 0u32].to_vec()
}

fn prepare_list_add_head_pushes_the_old_head_into_a_new_second_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    interlocked_doubles(e);
    let item = counted_object(e, 0x0400_7000, 0x0400_7100);
    let old = counted_object(e, 0x0400_7200, 0x0400_7300);
    let list = e.mem.alloc(8);
    let slot = e.mem.alloc(4);
    if stage == 0 {
        return args![list, slot].to_vec();
    }

    e.call(0x00c6_8b50, &args![list, slot]);

    e.mem.set_u32(slot, item);
    if stage == 1 {
        return args![list, slot].to_vec();
    }

    e.call(0x00c6_8b50, &args![list, slot]);

    let node = e.mem.alloc(8);
    e.register_double(HEAP_ALLOC, move |_, _a| ret(node));
    e.mem.set_u32(list, old);
    e.mem.set_u32(list + 4, 0x0999_0000);
    args![list, slot].to_vec()
}

fn prepare_adding_at_the_head_links_a_new_node_behind_the_head(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    adding_doubles(e);
    let (a, x) = (list_item(e), list_item(e));
    let tail = list_node(e, 0x77, 0);
    let head = list_node(e, a, tail);
    let slot = e.mem.alloc(4);
    if stage == 0 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0a30, &args![head, slot]);

    e.mem.set_u32(slot, x);
    if stage == 1 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0a30, &args![head, slot]);
    let _ = e.mem.u32(head + 4);

    let empty = list_node(e, 0, 0);
    args![empty, slot].to_vec()
}

fn prepare_adding_at_the_tail_appends_a_node_after_the_last(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    adding_doubles(e);
    let (a, b, x) = (list_item(e), list_item(e), list_item(e));
    let last = list_node(e, b, 0);
    let head = list_node(e, a, last);
    let slot = e.mem.alloc(4);
    if stage == 0 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0aa0, &args![head, slot]);

    e.mem.set_u32(slot, x);
    if stage == 1 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0aa0, &args![head, slot]);
    let _ = e.mem.u32(last + 4);

    let empty = list_node(e, 0, 0);
    if stage == 2 {
        return args![empty, slot].to_vec();
    }

    e.call(0x00c8_0aa0, &args![empty, slot]);

    e.register_double(POOL_ALLOCATE, |_, _| movement_ret(0));
    args![head, slot].to_vec()
}

fn prepare_list_clear_destroys_following_nodes_then_releases_the_head(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    interlocked_doubles(e);
    let (list, _items, _nodes) = action_list(e);
    quiet(e, &[0x0400_2100, 0x0400_2300, 0x0400_2500, HEAP_FREE]);
    log(e);
    if stage == 0 {
        return args![list].to_vec();
    }

    e.call(0x00c6_7f20, &args![list]);
    let seen = calls(e);

    let _deletes: Vec<u32> = addresses(&seen)
        .into_iter()
        .filter(|a| (0x0400_2000..0x0400_3000).contains(a))
        .collect();

    log(e);
    args![list].to_vec()
}

fn prepare_ray_test_keeps_the_nearest_hit(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    let (node, _, _wrapper, _) = ray_scene(e, 0x208);
    answer(e, CAST_TEST, 0);
    let best = e.mem.alloc(0x40);
    let far = ray(e, 5.0, 0x1111);
    if stage == 0 {
        return args![node, far, best, 0u32].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, far, best, 0u32]);

    let _ = movement_calls_to(e, RAY_CAST);

    let farther = ray(e, 7.0, 0x2222);
    if stage == 1 {
        return args![node, farther, best, 0u32].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, farther, best, 0u32]);

    let equal = ray(e, 5.0, 0x3333);
    if stage == 2 {
        return args![node, equal, best, 0u32].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, equal, best, 0u32]);

    let near = ray(e, 2.0, 0x4444);
    if stage == 3 {
        return args![node, near, best, 0u32].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, near, best, 0u32]);

    let unordered = ray(e, f32::NAN, 0x5555);
    args![node, unordered, best, 0u32].to_vec()
}

fn prepare_ray_test_filters_by_kind_and_layer(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    let (node, _, _, body) = ray_scene(e, 0x208);
    answer(e, CAST_TEST, 0);
    let best = e.mem.alloc(0x40);
    let probe = ray(e, 1.0, 1);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][0];

    e.mem.set_u32(body + 0x2c, filter);
    let _before = movement_calls_to(e, RAY_CAST).len();
    if stage == 0 {
        return args![node, probe, best, flag].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, flag]);

    e.mem.set_u32(best, 0);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][1];

    e.mem.set_u32(body + 0x2c, filter);
    let _before = movement_calls_to(e, RAY_CAST).len();
    if stage == 1 {
        return args![node, probe, best, flag].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, flag]);

    e.mem.set_u32(best, 0);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][2];

    e.mem.set_u32(body + 0x2c, filter);
    let _before = movement_calls_to(e, RAY_CAST).len();
    if stage == 2 {
        return args![node, probe, best, flag].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, flag]);

    e.mem.set_u32(best, 0);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][3];

    e.mem.set_u32(body + 0x2c, filter);
    let _before = movement_calls_to(e, RAY_CAST).len();
    if stage == 3 {
        return args![node, probe, best, flag].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, flag]);

    e.mem.set_u32(best, 0);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][4];

    e.mem.set_u32(body + 0x2c, filter);
    let _before = movement_calls_to(e, RAY_CAST).len();
    if stage == 4 {
        return args![node, probe, best, flag].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, flag]);

    e.mem.set_u32(best, 0);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][5];

    e.mem.set_u32(body + 0x2c, filter);
    let _before = movement_calls_to(e, RAY_CAST).len();
    if stage == 5 {
        return args![node, probe, best, flag].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, flag]);

    e.mem.set_u32(best, 0);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][6];

    e.mem.set_u32(body + 0x2c, filter);
    let _before = movement_calls_to(e, RAY_CAST).len();
    if stage == 6 {
        return args![node, probe, best, flag].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, flag]);

    e.mem.set_u32(best, 0);

    let (filter, flag, _tested) = [
        (0x0208u32, 0u32, true),
        (0x021d, 0, true),
        (0x1008, 0, true),
        (0x1108, 0, false),
        (0x0108, 0, true),
        (0x0108, 1, false),
        (0x0008, 0, false),
        (0x0203, 0, false),
    ][7];

    e.mem.set_u32(body + 0x2c, filter);
    let _ = movement_calls_to(e, RAY_CAST).len();
    args![node, probe, best, flag].to_vec()
}

fn prepare_ray_test_combines_the_transforms_of_transformed_holders(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    let (node, holder, _wrapper, _) = ray_scene(e, 0x208);
    answer(e, CAST_TEST, 1);
    answer(e, IS_SCALED, 0);
    movement_quiet(e, &[NI_TO_HAVOK, TRANSFORM_COPY, TRANSFORM_MUL]);
    let best = e.mem.alloc(0x40);
    let probe = ray(e, 3.0, 9);
    if stage == 0 {
        return args![node, probe, best, 0u32].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, 0u32]);

    let _ = movement_calls_to(e, NI_TO_HAVOK)[0].clone();

    answer(e, IS_SCALED, 1);
    e.mem.set_u32(holder + 0x18, 2.0f32.to_bits());
    if stage == 1 {
        return args![node, probe, best, 0u32].to_vec();
    }

    e.call(0x00c7_fcc0, &args![node, probe, best, 0u32]);

    e.mem.set_u32(holder + 0x18, 1.0f32.to_bits());
    args![node, probe, best, 0u32].to_vec()
}

fn prepare_ray_test_visits_the_children(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    let (child, _, _wrapper, _) = ray_scene(e, 0x208);
    answer(e, CAST_TEST, 0);
    let parent = node(e);
    adopt(e, parent, &[child]);
    let best = e.mem.alloc(0x40);
    let probe = ray(e, 3.0, 9);
    if stage == 0 {
        return args![parent, probe, best, 0u32].to_vec();
    }

    args![0u32, probe, best, 0u32].to_vec()
}

fn prepare_replacing_a_constraint_builds_a_stiff_spring_between_the_bodies(
    e: &mut Engine,
) -> Vec<u32> {
    movement_engine(e);
    mark_scope(e);
    let pivots = ([4.0, 0.0, 0.0, 1.0], [1.0, 0.0, 4.0, 1.0]);
    let (root, _item, _first, _second, _created) = replacement_scene(e, 2, pivots);
    args![root, 8u32].to_vec()
}

fn prepare_replacing_a_constraint_uses_the_minimum_length_for_coincident_pivots(
    e: &mut Engine,
) -> Vec<u32> {
    movement_engine(e);
    e.mem.set_u32(MINIMUM_LENGTH, 0.001f32.to_bits());
    let pivots = ([1.0, 2.0, 3.0, 1.0], [1.0, 2.0, 3.0, 1.0]);
    let (root, _, _, _, _) = replacement_scene(e, 7, pivots);
    args![root, 8u32].to_vec()
}

fn prepare_replacing_a_constraint_disables_an_owned_havok_constraint_and_inserts_after_it(
    e: &mut Engine,
) -> Vec<u32> {
    movement_engine(e);
    let pivots = ([4.0, 0.0, 0.0, 1.0], [1.0, 0.0, 4.0, 1.0]);
    let (root, item, _, _, _created) = replacement_scene(e, 2, pivots);

    let other_data = data_object(e, 3, [0.0; 4], [0.0; 4]);
    let other = constraint_object(e, other_data, 0, 0, 0);
    let wrapper = {
        let tracker = e.mem.u32(root + 0x1c);
        let holder = e.mem.u32(tracker + 8);
        e.mem.u32(holder + 0x10)
    };
    constraint_list(e, wrapper, &[item, other]);
    let havok = e.mem.u32(item + 8);
    e.mem.set_u32(havok + 8, 0x4242);
    args![root, 8u32].to_vec()
}

fn prepare_replacing_constraints_ignores_other_modes_and_incomplete_pairs(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    mark_scope(e);
    let pivots = ([4.0, 0.0, 0.0, 1.0], [1.0, 0.0, 4.0, 1.0]);
    let (root, _, _, _, _) = replacement_scene(e, 2, pivots);
    if stage == 0 {
        return args![root, 7u32].to_vec();
    }

    e.call(0x00c8_0ce0, &args![root, 7u32]);
    if stage == 1 {
        return args![0u32, 8u32].to_vec();
    }

    e.call(0x00c8_0ce0, &args![0u32, 8u32]);

    let first = body_object(e, 0x11);
    let link = link_to(e, first);
    let data = data_object(e, 2, pivots.0, pivots.1);
    let single = constraint_object(e, data, 0, link, 0);
    let (lonely, _) = constrained_node(e, &[single]);
    if stage == 2 {
        return args![lonely, 8u32].to_vec();
    }

    e.call(0x00c8_0ce0, &args![lonely, 8u32]);

    let parent = node(e);
    adopt(e, parent, &[root]);
    args![parent, 8u32].to_vec()
}

fn prepare_replacing_a_malleable_constraint_looks_at_the_wrapped_data_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let (wrapped_kind, _expected) = [(7, 1), (2, 1), (5, 0)][0];

    movement_engine(e);
    let pivots = ([4.0, 0.0, 0.0, 1.0], [1.0, 0.0, 4.0, 1.0]);
    let (root, _, _, _, _) = replacement_scene(e, 13, pivots);
    let wrapped = data_object(e, wrapped_kind, pivots.0, pivots.1);
    e.mem.set_u32(SAVED + 0x40, wrapped);
    e.register_double(WRAPPED_CONSTRAINT_DATA, |e, _| {
        movement_ret(e.mem.u32(SAVED + 0x40))
    });
    args![root, 8u32].to_vec()
}

fn prepare_replacing_a_malleable_constraint_looks_at_the_wrapped_data_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let (wrapped_kind, _expected) = [(7, 1), (2, 1), (5, 0)][1];

    movement_engine(e);
    let pivots = ([4.0, 0.0, 0.0, 1.0], [1.0, 0.0, 4.0, 1.0]);
    let (root, _, _, _, _) = replacement_scene(e, 13, pivots);
    let wrapped = data_object(e, wrapped_kind, pivots.0, pivots.1);
    e.mem.set_u32(SAVED + 0x40, wrapped);
    e.register_double(WRAPPED_CONSTRAINT_DATA, |e, _| {
        movement_ret(e.mem.u32(SAVED + 0x40))
    });
    args![root, 8u32].to_vec()
}

fn prepare_replacing_a_malleable_constraint_looks_at_the_wrapped_data_variant_2(
    e: &mut Engine,
) -> Vec<u32> {
    let (wrapped_kind, _expected) = [(7, 1), (2, 1), (5, 0)][2];

    movement_engine(e);
    let pivots = ([4.0, 0.0, 0.0, 1.0], [1.0, 0.0, 4.0, 1.0]);
    let (root, _, _, _, _) = replacement_scene(e, 13, pivots);
    let wrapped = data_object(e, wrapped_kind, pivots.0, pivots.1);
    e.mem.set_u32(SAVED + 0x40, wrapped);
    e.register_double(WRAPPED_CONSTRAINT_DATA, |e, _| {
        movement_ret(e.mem.u32(SAVED + 0x40))
    });
    args![root, 8u32].to_vec()
}

fn prepare_proxy_applies_the_surface_interactions(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    store4(e, me + 0x10, [0.0, 1.0, 0.0, 0.0]);
    e.mem.set_f32(me + 0x70, 3.0);
    let (owner, collidable) = owner_block(e, 1);
    e.mem.set_u8(owner + 0xe8, 1);
    let motion_vt = 0x0200_0300;
    let apply = 0x0900_0500;
    vtable(e, motion_vt, &[(0x50, apply)]);
    e.mem.set_u32(owner + 0xe0, motion_vt);
    let entry = contact(e, collidable, [0.0, 1.0, 0.0], 0.0);
    manifold(e, proxy, &[entry]);
    let step = e.mem.alloc(0x10);
    e.mem.set_f32(step + 8, 0.5);
    e.mem.set_f32(step + 0xc, 0.25);
    let velocity = e.mem.alloc(16);
    store4(e, velocity, [0.0, -4.0, 0.0, 0.0]);

    let buffer = e.mem.alloc(4 * SURFACE_RECORD_SIZE);
    e.mem
        .set_u32(buffer + SURFACE_RECORD_SIZE + 0x20, 0xffff_ffff);
    let cursor = e.mem.alloc(8);
    e.mem.set_u32(cursor, buffer);
    if stage == 0 {
        return args![proxy, step, velocity, cursor, 4i32].to_vec();
    }

    e.call(0x00ca_cf80, &args![proxy, step, velocity, cursor, 4i32]);

    let properties = e.mem.alloc(32);
    e.mem.set_u32(properties + 16, PROXY_PROPERTY_KEY);
    e.mem.set_u32(properties + 16 + 8, 0xcafe);
    e.mem.set_u32(owner + 0x78, properties);
    e.mem.set_u32(owner + 0x7c, 2);
    let listener_vt = 0x0200_0400;
    let found = 0x0900_0600;
    let altered = 0x0900_0700;
    vtable(e, listener_vt, &[(0x10, found), (0x14, altered)]);
    let listener = proxy_object(e, 8, listener_vt);
    proxy_array(e, me + 0x80, &[listener], 2);
    let pushed = Rc::new(RefCell::new(Vec::new()));
    let log = pushed.clone();
    e.register_double(apply, move |e, a| {
        log.borrow_mut().push(e.mem.f32(a[1] + 4));
        0u32.into_ret()
    });
    noop(e, &[found, altered, ENTITY_ACTIVATE]);
    args![proxy, step, velocity, 0u32, 0i32].to_vec()
}

fn prepare_world_cinfo_constructor_sets_defaults_from_the_executable_constants(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    e.set_global(0x0101_1d78, 1.5f32);
    e.set_global(0x011a_fed4, 2.5f32);
    e.set_global(0x0101_e2bc, 3.5f32);
    e.set_global(0x0104_da48, 4.5f32);
    e.set_global(0x011a_fe5c, 1u8);
    e.set_global(0x0126_7b38, 5.5f32);
    let this = e.mem.alloc(0xf0);
    e.register_double(0x00c9_0b80, move |_, _a| Ret::default());
    args![this].to_vec()
}

fn prepare_proxy_reports_the_arrays_to_the_statistics_collector(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    let report = 0x0900_0c00;
    let collector_vt = 0x0200_0800;
    vtable(e, collector_vt, &[(0x14, report)]);
    noop(e, &[report]);
    e.register_double(GET_ALLOCATED_SIZE, |_, a| (a[1] + 8).into_ret());
    proxy_array(e, me + 0x74, &[0, 0], 4);
    proxy_array(e, me + 0x8c, &[0], NO_STORAGE | 1);
    proxy_array(e, me + 0x98, &[0, 0, 0], 4);
    proxy_array(e, me + 0x80, &[0], 2);
    let collector = proxy_object(e, 0x20, collector_vt);
    let _ = |e: &Engine, offset: u32| e.mem.u32(me + offset);
    if stage == 0 {
        return args![proxy, collector, 0u32].to_vec();
    }

    e.call(0x00ca_d900, &args![proxy, collector, 0u32]);

    e.mem.set_u8(collector + 0x10, 1);
    args![proxy, collector, 0u32].to_vec()
}

fn prepare_remove_constraint_queues_or_removes_at_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let object = e.mem.alloc(0x20);
    let array = e.mem.alloc(0x40);
    e.set(this, BhkWorld::pConstraintInstanceBatch, Ptr::new(array));
    quiet(e, &[HAVOK_ADD_REFERENCE, 0x00c9_7e80]);
    log(e);
    if stage == 0 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8d50, &args![this, object]);
    let _ = calls_to(&calls(e), 0x00c9_7e80);

    e.set(this, BhkWorld::iBatchRemove, 2);
    log(e);
    if stage == 1 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8d50, &args![this, object]);

    if stage == 2 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c6_8d50, &args![this, 0u32]);
    let bare = world_with(e, 0);
    args![bare, object].to_vec()
}

fn prepare_layer_search_finds_the_first_wrapper_with_the_layer(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    install_cast(e);
    let root = node(e);
    let first = node(e);
    let second = node(e);
    let plain = node(e);
    let (_, _wrapper_a, _) = collision(e, first, 3 << 8, &[]);
    let (_, _wrapper_b, _) = collision(e, second, 5 << 8 | 0x2008, &[]);
    adopt(e, root, &[plain, first, second]);
    if stage == 0 {
        return args![root, 5u32].to_vec();
    }

    e.call(0x00c7_ff40, &args![root, 5u32]);
    if stage == 1 {
        return args![root, 3u32].to_vec();
    }

    e.call(0x00c7_ff40, &args![root, 3u32]);
    if stage == 2 {
        return args![root, 9u32].to_vec();
    }

    e.call(0x00c7_ff40, &args![root, 9u32]);
    if stage == 3 {
        return args![0u32, 9u32].to_vec();
    }

    e.call(0x00c7_ff40, &args![0u32, 9u32]);

    let _ = movement_calls_to(e, CHILDREN_D).len();
    args![first, 3u32].to_vec()
}

fn prepare_filter_word_low_bits_are_replaced(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    install_cast(e);
    movement_quiet(e, &[SET_FILTER_INFO]);
    let root = node(e);
    let child = node(e);
    let (_, wrapper, _) = collision(e, root, 0x8d, &[]);
    let (_, _other, _) = collision(e, child, 0x1f00, &[]);
    adopt(e, root, &[child]);
    if stage == 0 {
        return args![root, 0x72u32].to_vec();
    }

    e.call(0x00c8_04d0, &args![root, 0x72u32]);

    e.mem.set_u32(wrapper + 8, 0);
    args![root, 0x7fu32].to_vec()
}

fn prepare_collision_filter_reuses_existing_group_and_assigns_encoded_group(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let collidable = e.mem.alloc(0x30);
    let filter = e.mem.alloc(0x14);
    let world = e.mem.alloc(0x30);
    e.mem.set_u32(collidable + 8, world);
    e.mem.set_u32(world + 0x2c, 0x1234_0000);
    e.mem.set_u32(filter + 0x10, 77);
    e.register_double(0x00c8_5ce0, move |_, _a| Ret::default());
    if stage == 0 {
        return args![collidable, filter].to_vec();
    }

    e.call(0x00c6_6f10, &args![collidable, filter]);

    e.mem.set_u32(filter + 0x10, 0);
    args![collidable, filter].to_vec()
}

fn prepare_remove_phantom_queues_or_removes_at_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let (object, body) = removal_object(e, 0x14, 0x01);
    let array = e.mem.alloc(0x40);
    e.set(this, BhkWorld::pPhantomBatch, Ptr::new(array));
    quiet(e, &[HAVOK_ADD_REFERENCE, 0x00c9_2c70]);
    log(e);
    if stage == 0 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8cb0, &args![this, object]);

    e.mem.set_u8(body + 0x14, 0x10);
    log(e);
    if stage == 1 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8cb0, &args![this, object]);

    e.mem.set_u8(body + 0x14, 0x01);
    e.set(this, BhkWorld::iBatchRemove, 1);
    if stage == 2 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8cb0, &args![this, object]);

    let bodiless = e.mem.alloc(0x20);
    if stage == 3 {
        return args![this, bodiless].to_vec();
    }

    e.call(0x00c6_8cb0, &args![this, bodiless]);
    if stage == 4 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c6_8cb0, &args![this, 0u32]);
    let bare = world_with(e, 0);
    args![bare, object].to_vec()
}

fn prepare_debug_geometry_gets_a_coloured_material(e: &mut Engine) -> Vec<u32> {
    movement_engine(e);
    movement_quiet(e, &[ATTACH_PROPERTY]);
    e.register_double(ALLOCATE, |e, _| movement_ret(e.mem.alloc(0x60)));
    e.register_double(MATERIAL_CONSTRUCT, |_, a| movement_ret(a[0]));
    let owner = object(e, &[(0xdc, RECORD_D)]);
    movement_quiet(e, &[RECORD_D]);
    let colour = e.mem.alloc(0xc);
    for (index, word) in [0x3f80_0000u32, 0x4000_0000, 0x4040_0000]
        .iter()
        .enumerate()
    {
        e.mem.set_u32(colour + 4 * index as u32, *word);
    }
    args![0x1000u32, owner, 0x2000u32, colour].to_vec()
}

fn prepare_debug_geometry_colour_goes_through_the_hook_and_the_callback(
    e: &mut Engine,
) -> Vec<u32> {
    movement_engine(e);
    movement_quiet(e, &[ATTACH_PROPERTY, RECORD_D]);
    e.register_double(ALLOCATE, |e, _| movement_ret(e.mem.alloc(0x60)));
    e.register_double(MATERIAL_CONSTRUCT, |_, a| movement_ret(a[0]));
    e.register_double(COLOUR_HOOK, |e, a| {
        e.mem.set_u32(a[1], 0x4120_0000);
        Ret::default()
    });
    e.register_double(CALLBACK_D, |e, a| {
        let seen = e.mem.bytes(a[1], 12);
        e.mem.write(SAVED, &seen);
        Ret::default()
    });
    e.mem.set_u8(COLOUR_HOOK_FLAG, 1);
    e.mem.set_u32(COLOUR_CALLBACK, CALLBACK_D);
    let owner = object(e, &[(0xdc, RECORD_D)]);
    let colour = e.mem.alloc(0xc);
    e.mem.set_u32(colour, 0x3f80_0000);
    e.mem.set_u32(colour + 4, 0x4000_0000);
    args![0x1000u32, owner, 0x2000u32, colour].to_vec()
}

fn prepare_proxy_refreshes_the_manifold_around_the_phantom(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    e.mem.set_f32(me + 0x5c, 0.25);
    e.mem.set_f32(me + 0x58, 0.5);
    vtable(e, PROXY_VTABLE, &[(0xc, UPDATE)]);
    e.mem.set_u32(me, PROXY_VTABLE);
    let phantom_vt = 0x0200_0b00;
    vtable(e, phantom_vt, &[(0x40, PHANTOM_CAST)]);
    let phantom = phantom(e, proxy, phantom_vt);
    let input = e.mem.u32(e.mem.u32(phantom + 8) + 0x78);
    e.mem.set_u32(input, 0x11);
    e.mem.set_u32(input + 4, 0x22);
    e.mem.set_f32(input + 8, 5.0);
    e.mem.set_u32(input + 0x14, 0x55);
    store4(e, input + 0x20, [1.0, 2.0, 3.0, 4.0]);
    let collector_vt = 0x0200_0c00;
    vtable(e, collector_vt, &[(8, RESET)]);
    let collector = proxy_object(e, 0x40, collector_vt);
    noop(e, &[RESET]);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    e.register_double(PHANTOM_CAST, move |e, a| {
        log.borrow_mut().push((
            e.mem.u32(a[2]),
            e.mem.u32(a[2] + 4),
            e.mem.f32(a[2] + 8),
            e.mem.u32(a[2] + 0x14),
            load4(e, a[2] + 0x20),
        ));
        0u32.into_ret()
    });
    let local = Rc::new(RefCell::new(Vec::new()));
    let log = local.clone();
    e.register_double(UPDATE, move |e, a| {
        log.borrow_mut()
            .push((a[1], e.mem.u32(a[2] + 0x14), e.mem.u32(a[2] + 0x18), a[3]));
        0u32.into_ret()
    });
    args![proxy, collector].to_vec()
}

fn prepare_add_ov2_adds_a_constraint_whose_entities_have_islands(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, _world) = adding_world(e, false);
    let constraint = e.mem.alloc(0x40);
    let first = e.mem.alloc(0xd0);
    let second = e.mem.alloc(0xd0);
    e.mem.set_u32(constraint + 0x14, first);
    e.mem.set_u32(constraint + 0x18, second);
    e.mem.set_u32(first + 0xcc, 1);
    e.mem.set_u32(second + 0xcc, 1);
    log(e);
    if stage == 0 {
        return args![this, constraint].to_vec();
    }

    e.call(0x00c6_b320, &args![this, constraint]);

    e.mem.set_u32(second + 0xcc, 0);
    log(e);
    if stage == 1 {
        return args![this, constraint].to_vec();
    }

    e.call(0x00c6_b320, &args![this, constraint]);
    e.mem.set_u32(constraint + 0x18, 0);
    if stage == 2 {
        return args![this, constraint].to_vec();
    }

    e.call(0x00c6_b320, &args![this, constraint]);

    e.mem.set_u32(constraint + 8, 5);
    log(e);
    if stage == 3 {
        return args![this, constraint].to_vec();
    }

    e.call(0x00c6_b320, &args![this, constraint]);
    if stage == 4 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c6_b320, &args![this, 0u32]);
    args![0u32, constraint].to_vec()
}

fn prepare_add_ov2_queues_constraints_when_batching(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (this, _) = adding_world(e, true);
    let constraint = e.mem.alloc(0x40);
    log(e);
    if stage == 0 {
        return args![this, constraint].to_vec();
    }

    e.call(0x00c6_b320, &args![this, constraint]);
    let _ = calls(e);

    let _ = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();

    once_world(e, this, 0x0500_0000);
    e.set(this, BhkWorld::iConstraintInstanceBatchCount, 200);
    e.set(this, BhkWorld::iEntityBatchCount, 4000);
    args![this, constraint].to_vec()
}

fn prepare_action_removal_flush_removes_only_actions_with_a_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let live = e.mem.alloc(0x20);
    e.mem.set_u32(live + 8, 1);
    let dead = e.mem.alloc(0x20);
    let array = pointer_array(e, &[live, dead, 0]);
    e.set(this, BhkWorld::pActionBatch, Ptr::new(array));
    e.set(this, BhkWorld::iActionBatchCount, 3);
    quiet(e, &[0x00c9_7f50, HAVOK_RELEASE]);
    memset_double(e);
    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_7cd0, &args![this]);
    let _ = calls(e);

    let bare = world_with(e, 0);
    e.set(bare, BhkWorld::iActionBatchCount, 150);
    args![bare].to_vec()
}

fn prepare_activity_follows_the_tracker_or_the_first_child(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    install_cast(e);
    e.register_double(TRACKER_D, |e, a| movement_ret(e.mem.u32(a[0] + 0x40)));

    e.register_double(ENTITY_IS_ACTIVE, |e, a| {
        movement_ret(e.mem.u32(a[0] + 0x40))
    });
    let flag = e.mem.alloc(0x10);
    let body = e.mem.alloc(0x100);
    e.mem.set_u32(body + 0x40, flag);
    let entity = e.mem.alloc(0x40);
    e.mem.set_u32(entity + 8, body);
    let cast_from = e.mem.alloc(0x40);
    e.mem.set_u32(cast_from + 8, entity);
    let found = e.mem.alloc(0x40);
    e.mem.set_u32(found + 0x10, cast_from);
    let tracker = object(e, &[(0x38, TRACKER_D)]);
    e.mem.set_u32(tracker + 0x40, found);
    let target = e.mem.alloc(0x200);
    e.mem.set_u32(target + 0x1c, tracker);
    if stage == 0 {
        return args![target].to_vec();
    }

    e.call(0x00c8_0090, &args![target]);
    e.mem.set_u8(flag, 1);
    if stage == 1 {
        return args![target].to_vec();
    }

    e.call(0x00c8_0090, &args![target]);

    e.mem.set_u32(tracker + 0x40, 0);
    let record = e.mem.alloc(0x20);
    answer(e, TRACKER_QUERY, record);
    if stage == 2 {
        return args![target].to_vec();
    }

    e.call(0x00c8_0090, &args![target]);
    e.mem.set_u32(record + 0xc, 2);
    let kid = e.mem.alloc(0x200);
    let tracker_two = object(e, &[(0x38, TRACKER_D)]);
    e.mem.set_u32(tracker_two + 0x40, found);
    e.mem.set_u32(kid + 0x1c, tracker_two);
    let list = e.mem.alloc(0x10);
    e.mem.set_u32(list, kid);
    e.mem.set_u32(target + 0xa0, list);
    e.mem.set_u16(target + 0xa6, 1);
    if stage == 3 {
        return args![target].to_vec();
    }

    e.call(0x00c8_0090, &args![target]);

    e.mem.set_u32(target + 0x1c, 0);
    e.mem.set_u32(record + 0xc, 1);
    if stage == 4 {
        return args![target].to_vec();
    }

    e.call(0x00c8_0090, &args![target]);
    answer(e, TRACKER_QUERY, 0);
    args![target].to_vec()
}

fn prepare_holder_search_goes_breadth_first_within_the_depth_limit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    let (root, a, _, _holder_c) = search_scene(e);
    let this = array(e);
    if stage == 0 {
        return args![root, this, 5u32, 0u32].to_vec();
    }

    e.call(0x00c8_0c00, &args![root, this, 5u32, 0u32]);
    if stage == 1 {
        return args![root, this, 1u32, 0u32].to_vec();
    }

    e.call(0x00c8_0c00, &args![root, this, 1u32, 0u32]);
    if stage == 2 {
        return args![root, this, 0u32, 0u32].to_vec();
    }

    e.call(0x00c8_0c00, &args![root, this, 0u32, 0u32]);
    if stage == 3 {
        return args![root, this, 2u32, 0u32].to_vec();
    }

    e.call(0x00c8_0c00, &args![root, this, 2u32, 0u32]);
    if stage == 4 {
        return args![root, this, 2u32, 1u32].to_vec();
    }

    e.call(0x00c8_0c00, &args![root, this, 2u32, 1u32]);

    let (_own, _, _) = collision(e, a, 0, &[]);
    let _ = e.mem.u32(this + 8);
    args![a, this, 5u32, 0u32].to_vec()
}

fn prepare_holder_search_leaves_the_unvisited_entries_in_the_array(e: &mut Engine) -> Vec<u32> {
    movement_engine(e);
    install_cast(e);
    moving_copy(e);
    let root = node(e);
    let a = node(e);
    let b = node(e);
    let (_holder_a, _, _) = collision(e, a, 0, &[]);
    adopt(e, root, &[a, b]);
    let this = array(e);
    args![root, this, 5u32, 0u32].to_vec()
}

fn prepare_list_removal_handles_middle_head_and_sole_nodes(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    list_doubles(e);
    let (a, b, c) = (list_item(e), list_item(e), list_item(e));
    let last = list_node(e, c, 0);
    let middle = list_node(e, b, last);
    let head = list_node(e, a, middle);
    let slot = e.mem.alloc(8);

    e.mem.set_u32(slot, b);
    if stage == 0 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0570, &args![head, slot]);

    e.mem.set_u32(slot, a);
    if stage == 1 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0570, &args![head, slot]);

    e.mem.set_u32(slot, c);
    args![head, slot].to_vec()
}

fn prepare_list_removal_leaves_the_list_alone_when_there_is_nothing_to_remove(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    list_doubles(e);
    let (a, b) = (list_item(e), list_item(e));
    let head = list_node(e, a, 0);
    let slot = e.mem.alloc(8);

    e.mem.set_u32(slot, b);
    if stage == 0 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0570, &args![head, slot]);
    e.mem.set_u32(slot, 0);
    if stage == 1 {
        return args![head, slot].to_vec();
    }

    e.call(0x00c8_0570, &args![head, slot]);
    let empty = list_node(e, 0, 0);
    e.mem.set_u32(slot, a);
    if stage == 2 {
        return args![empty, slot].to_vec();
    }

    e.call(0x00c8_0570, &args![empty, slot]);

    answer(e, IMPORT_INTERLOCKED_DECREMENT, 2);
    args![head, slot].to_vec()
}

fn prepare_remove_entity_queues_or_removes_at_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let (object, body) = removal_object(e, 0x10, 0x01);
    let array = e.mem.alloc(0x40);
    e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
    quiet(e, &[HAVOK_ADD_REFERENCE]);

    e.register_double(0x00c9_1620, |e, a| {
        e.mem.set_u8(a[1], 1);
        ret(a[1])
    });
    if stage == 0 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8bf0, &args![this, object]);
    e.register_double(0x00c9_1620, |e, a| {
        e.mem.set_u8(a[1], 0);
        ret(a[1])
    });
    if stage == 1 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8bf0, &args![this, object]);

    e.mem.set_u32(body + 0x10, 0x10);
    if stage == 2 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8bf0, &args![this, object]);

    e.mem.set_u32(body + 0x10, 0x01);
    e.set(this, BhkWorld::iBatchRemove, 1);
    log(e);
    if stage == 3 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8bf0, &args![this, object]);

    if stage == 4 {
        return args![this, object].to_vec();
    }

    e.call(0x00c6_8bf0, &args![this, object]);
    if stage == 5 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c6_8bf0, &args![this, 0u32]);
    let bare = world_with(e, 0);
    args![bare, object].to_vec()
}

fn prepare_remove_entity_flushes_a_full_batch_first(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let this = world_with(e, 0x0500_0000);
    let (object, _) = removal_object(e, 0x10, 0x01);
    let array = e.mem.alloc(0x4000);
    e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
    e.set(this, BhkWorld::iBatchRemove, 1);
    e.set(this, BhkWorld::iEntityRemoveBatchCount, 0xbb8);
    quiet(e, &[HAVOK_ADD_REFERENCE, 0x00c9_51b0, HAVOK_RELEASE]);
    memset_double(e);
    log(e);
    args![this, object].to_vec()
}

fn prepare_proxy_copies_a_plane_that_faces_the_displacement(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    rig(e);
    let planes = e.mem.alloc(0x100);
    store4(e, planes, [0.0, 1.0, 0.0, 0.0]);
    store4(e, planes + 0x10, [7.0, 8.0, 9.0, 10.0]);
    e.mem.set_u32(planes + 0x30, 0x1234);
    let proxy_array = e.mem.alloc(16);
    e.mem.set_u32(proxy_array, planes);
    e.mem.set_u32(proxy_array + 4, 1);
    e.mem.set_u32(proxy_array + 8, 4);
    let vector = e.mem.alloc(16);
    store4(e, vector, [0.0, 0.5, 0.0, 0.0]);
    if stage == 0 {
        return args![proxy_array, 0u32, 0.25f32, vector].to_vec();
    }

    args![proxy_array, 0u32, 1.0f32, vector].to_vec()
}

fn prepare_proxy_blends_the_result_toward_the_start(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    e.mem.set_f32(proxy.addr() + 0x58, 0.25);
    let displacement = e.mem.alloc(0x30);
    store4(e, displacement, [0.0, -2.0, 0.0, 0.0]);
    e.mem.set_f32(displacement + 0x20, 8.0);
    let hit = e.mem.alloc(0x30);
    store4(e, hit + 0x10, [0.0, 1.0, 0.0, 0.0]);
    e.mem.set_f32(hit + 0xc, 0.75);
    let cast = e.mem.alloc(0x20);
    e.mem.set_u32(cast + 0x10, hit);
    let start = e.mem.alloc(16);
    store4(e, start, [4.0; 4]);
    let result = e.mem.alloc(16);
    store4(e, result, [2.0; 4]);
    args![proxy, displacement, cast, start, result].to_vec()
}

fn prepare_thread_setup_builds_the_router_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    movement_engine(e);
    mark_scope(e);
    e.register_double(ALLOC_D, |e, _| movement_ret(e.mem.alloc(0x6000)));
    let allocator = object(e, &[(4, ALLOC_D)]);
    e.register_double(ROUTER_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0] + 0x10, allocator);
        movement_ret(a[0])
    });
    e.register_double(POOL_ALLOCATE, |e, _| movement_ret(e.mem.alloc(0x40)));
    let system = object(e, &[(0xc, RECORD_D)]);
    answer(e, MEMORY_SYSTEM, system);
    movement_quiet(
        e,
        &[
            RECORD_D,
            IMPORT_ENTER_CRITICAL_SECTION,
            IMPORT_LEAVE_CRITICAL_SECTION,
            INIT_THREAD,
        ],
    );
    let slot = e.mem.alloc(0x20);
    if stage == 0 {
        return args![slot].to_vec();
    }

    e.call(0x00c8_0130, &args![slot]);
    let _ = e.mem.u32(slot);
    let _ = e.mem.u32(slot + 4);

    let _ = order(e).len();
    args![slot].to_vec()
}

fn prepare_entity_removal_flush_clears_flag_five_releases_and_empties(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let tls = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let (marked, _owner) = removal_entity(e, 0xff);
    let plain = e.mem.alloc(0x100);
    let array = pointer_array(e, &[marked, plain]);
    e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
    e.set(this, BhkWorld::iEntityRemoveBatchCount, 2);
    quiet(e, &[0x00c9_51b0, HAVOK_RELEASE]);
    memset_double(e);
    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_79a0, &args![this]);
    let _ = calls(e);

    assert_scope_restored(e, tls);

    let bare = world_with(e, 0);
    e.set(bare, BhkWorld::iEntityRemoveBatchCount, 5000);
    args![bare].to_vec()
}

fn prepare_remove_action_updates_the_list_then_queues_or_removes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    interlocked_doubles(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let reference = counted_object(e, 0x0400_e000, 0x0400_e100);
    let action = e.mem.alloc(0x20);
    e.mem.set_u32(action + 0x10, reference);
    let array = e.mem.alloc(0x400);
    e.set(this, BhkWorld::pActionBatch, Ptr::new(array));

    e.mem.set_u32(this.addr() + 0x90, reference);
    e.mem.set_u32(reference + 4, 1);
    quiet(
        e,
        &[0x0400_e100, HAVOK_ADD_REFERENCE, 0x00c9_7f50, HEAP_FREE],
    );
    log(e);
    if stage == 0 {
        return args![this, action].to_vec();
    }

    e.call(0x00c6_9580, &args![this, action]);
    let _seen = calls(e);

    e.set(this, BhkWorld::iBatchRemove, 1);
    e.mem.set_u32(action + 0x10, 0);
    log(e);
    if stage == 1 {
        return args![this, action].to_vec();
    }

    e.call(0x00c6_9580, &args![this, action]);
    let _ = calls(e);

    if stage == 2 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c6_9580, &args![this, 0u32]);
    let bare = world_with(e, 0);
    args![bare, action].to_vec()
}

fn prepare_constraint_removal_flush_removes_only_constraints_with_a_world(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let live = e.mem.alloc(0x20);
    e.mem.set_u32(live + 8, 1);
    let dead = e.mem.alloc(0x20);
    let array = pointer_array(e, &[live, dead]);
    e.set(this, BhkWorld::pConstraintInstanceBatch, Ptr::new(array));
    e.set(this, BhkWorld::iConstraintInstanceBatchCount, 2);
    quiet(e, &[0x00c9_7e80, HAVOK_RELEASE]);
    memset_double(e);
    log(e);
    args![this].to_vec()
}

fn prepare_list_remove_handles_head_middle_and_missing_items(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    interlocked_doubles(e);
    quiet(e, &[0x0400_2100, 0x0400_2300, 0x0400_2500, HEAP_FREE]);

    let (list, items, _nodes) = action_list(e);
    let stranger = counted_object(e, 0x0400_c000, 0x0400_c100);
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, stranger);
    log(e);
    if stage == 0 {
        return args![list, slot].to_vec();
    }

    e.call(0x00c6_8f50, &args![list, slot]);

    e.mem.set_u32(slot, items[1]);
    log(e);
    if stage == 1 {
        return args![list, slot].to_vec();
    }

    e.call(0x00c6_8f50, &args![list, slot]);
    let _seen = calls(e);

    e.mem.set_u32(slot, items[0]);
    log(e);
    if stage == 2 {
        return args![list, slot].to_vec();
    }

    e.call(0x00c6_8f50, &args![list, slot]);
    let _ = calls(e);

    e.mem.set_u32(slot, items[2]);
    log(e);
    if stage == 3 {
        return args![list, slot].to_vec();
    }

    e.call(0x00c6_8f50, &args![list, slot]);
    if stage == 4 {
        return args![list, slot].to_vec();
    }

    e.call(0x00c6_8f50, &args![list, slot]);
    e.mem.set_u32(slot, 0);
    args![list, slot].to_vec()
}

fn prepare_phantom_removal_flush_clears_flag_five(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let body = e.mem.alloc(0x20);
    e.mem.set_u8(body + 0x14, 0xff);
    let phantom = e.mem.alloc(0x20);
    e.mem.set_u32(phantom + 0xc, body);
    let bare = e.mem.alloc(0x20);
    let array = pointer_array(e, &[phantom, 0, bare]);
    e.set(this, BhkWorld::pPhantomBatch, Ptr::new(array));
    e.set(this, BhkWorld::iPhantomBatchCount, 3);
    quiet(e, &[0x00c9_5800, HAVOK_RELEASE]);
    memset_double(e);
    log(e);
    args![this].to_vec()
}

fn prepare_partial_entity_removal_takes_the_last_entries_up_to_the_limit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    e.set_global(GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT, 2u32);
    let (marked, _owner) = removal_entity(e, 0xff);
    let plain: Vec<u32> = (0..4).map(|_| e.mem.alloc(0x100)).collect();
    let array = pointer_array(e, &[plain[0], plain[1], plain[2], marked, plain[3]]);
    e.set(this, BhkWorld::pEntityRemoveBatch, Ptr::new(array));
    e.set(this, BhkWorld::iEntityRemoveBatchCount, 5);
    quiet(e, &[0x00c9_51b0, HAVOK_RELEASE]);
    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_7aa0, &args![this]);
    let _ = calls(e);

    e.set_global(GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT, 10u32);
    log(e);
    args![this].to_vec()
}

fn prepare_add_ov3_adds_an_action_and_registers_its_object(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (this, _world) = adding_world(e, false);
    let scope = scope_marker(e);
    interlocked_doubles(e);
    let inner = e.mem.alloc(0x20);
    e.mem.set_u32(inner + 4, 1);
    let action = e.mem.alloc(0x40);
    e.mem.set_u32(action + 0x10, inner);
    log(e);
    if stage == 0 {
        return args![this, action].to_vec();
    }

    e.call(0x00c6_b3c0, &args![this, action]);
    let _ = calls(e);

    assert_scope_restored(e, scope);

    let bare = world_with(e, 0);
    log(e);
    if stage == 1 {
        return args![bare, action].to_vec();
    }

    e.call(0x00c6_b3c0, &args![bare, action]);
    args![0u32, action].to_vec()
}

fn prepare_add_ov3_queues_actions_when_batching(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (this, _) = adding_world(e, true);
    let action = e.mem.alloc(0x40);
    log(e);
    if stage == 0 {
        return args![this, action].to_vec();
    }

    e.call(0x00c6_b3c0, &args![this, action]);
    let _ = calls(e);

    let _ = e.get(this, BhkWorld::pActionBatch).addr();

    once_world(e, this, 0x0500_0000);
    e.set(this, BhkWorld::iActionBatchCount, 100);
    e.set(this, BhkWorld::iEntityBatchCount, 9);
    e.set_global(GLOBAL_ENTITY_FLUSH_LIMIT, 4u32);
    args![this, action].to_vec()
}

fn prepare_broad_phase_shift_updates_origin_from_the_shifted_delta(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this: Ptr<BhkWorld> = e.new_object();
    let requested = e.mem.alloc(16);
    let world = e.mem.alloc(4);
    let world_table = 0x0400_0000;
    let bhk_table = 0x0400_1000;
    e.put_vtable(world_table, &[0; 0x26]);
    let mut bhk_slots = vec![0; 0x26];
    bhk_slots[0x94 / 4] = 0x0400_0094;
    e.put_vtable(bhk_table, &bhk_slots);
    e.mem.set_u32(this.addr(), bhk_table);
    for i in 0..4 {
        e.mem.set_f32(this.addr() + 0x60 + i * 4, i as f32);
        e.mem.set_f32(requested + i * 4, (i + 10) as f32);
    }
    e.register_double(0x0400_0094, move |_, _| ret(world));
    e.register_double(0x00c9_6a20, move |e, a| {
        for i in 0..4 {
            e.mem.set_f32(a[2] + i * 4, 2.0);
        }

        Ret::default()
    });
    if stage == 0 {
        return args![this, requested].to_vec();
    }

    e.call(0x00c6_6c00, &args![this, requested]);
    for _i in 0..4 {}

    let _order: Vec<u32> = e
        .call_log
        .take()
        .unwrap()
        .into_iter()
        .map(|(a, _)| a)
        .collect();

    e.register_double(0x00c9_6a20, move |e, a| {
        for i in 0..4 {
            e.mem.set_f32(a[2] + i * 4, 2.0);
            e.mem.set_f32(this.addr() + 0x60 + i * 4, 100.0);
        }
        Ret::default()
    });
    args![this, requested].to_vec()
}

fn prepare_proxy_destroys_the_proxy(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    noop(
        e,
        &[
            ENTITY_REMOVE_LISTENER,
            PHANTOM_REMOVE_LISTENER,
            WORLD_OBJECT_REMOVE_PROPERTY,
            REMOVE_REFERENCE,
        ],
    );
    let phantom = e.mem.alloc(0x200);
    e.mem.set_u32(me + 0x30, phantom);
    proxy_array(e, me + 0x8c, &[0xb1], 1);
    proxy_array(e, me + 0x98, &[0xc1, 0xc2], 2);
    proxy_array(e, me + 0x80, &[0xd1], 2);
    manifold(e, proxy, &[]);
    let (_bodies, _phantoms, _listeners, _points) = (
        e.mem.u32(me + 0x8c),
        e.mem.u32(me + 0x98),
        e.mem.u32(me + 0x80),
        e.mem.u32(me + 0x74),
    );
    args![proxy].to_vec()
}

fn prepare_add_constraint_batch_waits_for_entities_and_checks_islands(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let placed = e.mem.alloc(0xd0);
    e.mem.set_u32(placed + 0xcc, 1);
    let unplaced = e.mem.alloc(0xd0);
    let ok = e.mem.alloc(0x20);
    e.mem.set_u32(ok + 0x14, placed);
    let already_added = e.mem.alloc(0x20);
    e.mem.set_u32(already_added + 8, 1);
    let blocked = e.mem.alloc(0x20);
    e.mem.set_u32(blocked + 0x18, unplaced);
    let array = pointer_array(e, &[ok, already_added, blocked]);
    e.set(this, BhkWorld::pConstraintInstanceBatch, Ptr::new(array));
    e.set(this, BhkWorld::iConstraintInstanceBatchCount, 3);
    e.set(this, BhkWorld::iEntityBatchCount, 1);
    quiet(e, &[0x00c9_7d30, HAVOK_RELEASE]);
    memset_double(e);
    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_7850, &args![this]);

    e.set(this, BhkWorld::iEntityBatchCount, 0);
    log(e);
    args![this].to_vec()
}

fn prepare_damping_scales_the_velocities_of_every_body(e: &mut Engine) -> Vec<u32> {
    movement_engine(e);
    install_cast(e);
    record_velocities(e);
    let root = node(e);
    let child = node(e);
    let (_, _wrapper, body) = collision(e, root, 0, &[]);
    let (_, _other, other_body) = collision(e, child, 0, &[]);
    adopt(e, root, &[child]);
    put_vector(e, body + 0x1b0, [1.0, 2.0, 3.0, 4.0]);
    put_vector(e, body + 0x1c0, [5.0, 6.0, 7.0, 8.0]);
    put_vector(e, other_body + 0x1b0, [1.0; 4]);
    put_vector(e, other_body + 0x1c0, [2.0; 4]);
    args![root, 0.5f32.to_bits()].to_vec()
}

fn prepare_damping_keeps_nan_payloads_and_handles_a_missing_body(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    install_cast(e);
    record_velocities(e);
    let root = node(e);
    let (_, wrapper, body) = collision(e, root, 0, &[]);
    put_vector(e, body + 0x1b0, [1.0, 2.0, 3.0, 4.0]);
    if stage == 0 {
        return args![root, 0x7f80_0001u32].to_vec();
    }

    e.call(0x00c8_03a0, &args![root, 0x7f80_0001u32]);

    e.mem.set_u32(body + 0x1b0, 0x7f80_0003);
    if stage == 1 {
        return args![root, 2.0f32.to_bits()].to_vec();
    }

    e.call(0x00c8_03a0, &args![root, 2.0f32.to_bits()]);

    e.mem.set_u32(wrapper + 8, 0);
    let _ = movement_calls_to(e, SET_LINEAR_VELOCITY).len();
    if stage == 2 {
        return args![root, 2.0f32.to_bits()].to_vec();
    }

    e.call(0x00c8_03a0, &args![root, 2.0f32.to_bits()]);
    args![0u32, 2.0f32.to_bits()].to_vec()
}

fn prepare_proxy_fills_the_cinfo_from_the_proxy(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    let phantom = phantom(e, proxy, 0);
    let motion_state = e.mem.u32(phantom + 0x18);
    store4(e, motion_state + 0x30, [1.0, 2.0, 3.0, 4.0]);
    store4(e, me + 0x10, [5.0, 6.0, 7.0, 8.0]);
    store4(e, me + 0x40, [0.0, 1.0, 0.0, 0.0]);
    for (offset, value) in [
        (0x34u32, 1.5f32),
        (0x38, 2.5),
        (0x5c, 3.5),
        (0x50, 4.5),
        (0x54, 5.5),
        (0x58, 6.5),
        (0x60, 7.5),
        (0x68, 8.5),
        (0x6c, 9.5),
        (0x70, 10.5),
        (0xa4, 0.5),
        (0xa8, 11.5),
    ] {
        e.mem.set_f32(me + offset, value);
    }
    e.mem.set_u32(me + 0x64, 9);
    e.mem.set_u32(me + 0xac, 12);
    e.mem.set_u8(me + 0xb0, 1);
    e.register_double(ACOS, |_, a| f64_arg(a).acos().into_ret());
    let cinfo = e.mem.alloc(0x80);
    if stage == 0 {
        return args![proxy, cinfo].to_vec();
    }

    e.call(0x00ca_c9a0, &args![proxy, cinfo]);

    for (_offset, _value) in [
        (0x20u32, 1.5f32),
        (0x24, 2.5),
        (0x28, 3.5),
        (0x40, 4.5),
        (0x44, 5.5),
        (0x4c, 6.5),
        (0x50, 7.5),
        (0x58, 8.5),
        (0x5c, 9.5),
        (0x60, 10.5),
        (0x68, 11.5),
    ] {}

    e.mem.set_f32(me + 0xa4, 2.0);
    if stage == 1 {
        return args![proxy, cinfo].to_vec();
    }

    e.call(0x00ca_c9a0, &args![proxy, cinfo]);

    e.mem.set_f32(me + 0xa4, -2.0);
    args![proxy, cinfo].to_vec()
}

fn prepare_shape_transform_early_return_when_no_shape_owner_exists(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let agent = e.mem.alloc(0x14);
    let transform = e.mem.alloc(0x10);
    let mut slots = vec![0; 0x10];
    slots[0x3c / 4] = 0x0400_0100;
    e.put_vtable(0x0400_0000, &slots);
    e.mem.set_u32(agent, 0x0400_0000);
    e.register_double(0x0400_0100, move |_, _| ret(0));
    args![agent, transform].to_vec()
}

fn prepare_shape_transform_scales_offset_and_calls_shape_get_then_set_in_order(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let agent = e.mem.alloc(0x14);
    let owner = e.mem.alloc(4);
    let transform = e.mem.alloc(0x10);
    let material = e.mem.alloc(0x20);
    let vector = e.mem.alloc(16);
    let shape = e.mem.alloc(4);
    let agent_table = 0x0400_0000;
    let owner_table = 0x0400_1000;
    let shape_table = 0x0400_2000;
    let mut slots = vec![0; 0x10];
    slots[0x3c / 4] = 0x0400_0100;
    e.put_vtable(agent_table, &slots);
    let mut slots = vec![0; 0x11];
    slots[0x40 / 4] = 0x0400_0104;
    e.put_vtable(owner_table, &slots);
    let mut slots = vec![0; 0x38];
    slots[0xd4 / 4] = 0x0400_0108;
    slots[0xdc / 4] = 0x0400_010c;
    e.put_vtable(shape_table, &slots);
    e.mem.set_u32(agent, agent_table);
    e.mem.set_u32(agent + 0x10, owner);
    e.mem.set_u32(owner, owner_table);
    e.mem.set_u32(shape, shape_table);
    e.mem.set_u32(transform + 0xc, vector);
    e.mem.set_f32(material + 0x18, 0.5);
    e.mem.set_f32(material + 0x1c, 2.0);
    e.mem.set_f32(vector, 1.0);
    e.mem.set_f32(vector + 4, 2.0);
    e.mem.set_f32(vector + 8, 3.0);
    e.mem.set_f32(vector + 12, 4.0);
    e.register_double(0x0400_0100, move |_, _a| ret(material));
    e.register_double(0x0400_0104, move |_, _a| ret(shape));
    e.register_double(0x0400_0108, move |e, a| {
        for (i, value) in [10.0f32, 20.0, 30.0, 40.0].into_iter().enumerate() {
            e.mem.set_f32(a[1] + i as u32 * 4, value);
        }
        Ret::default()
    });
    e.register_double(0x0400_010c, move |_e, _a| Ret::default());
    args![agent, transform].to_vec()
}

fn prepare_viewer_strings_append_the_flags_and_counters_in_order(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let this: Ptr<BhkWorld> = e.new_object();
    e.set(this, BhkWorld::bEnabled, true);
    e.set(this, BhkWorld::pDebugger, Ptr::new(0x0700_0000));
    e.mem.set_u32(0x0126_7824, 0x0abc_0001);
    let counters = [
        0x0126_77a4u32,
        0x0126_8154,
        0x0126_8188,
        0x0126_81fc,
        0x0126_81bc,
        0x0126_80f8,
        0x0126_8238,
        0x0126_8654,
    ];
    for (i, counter) in counters.into_iter().enumerate() {
        e.mem.set_u32(counter, 100 + i as u32);
    }

    let strings = e.mem.alloc(0x20);
    e.mem.set_u16(strings + 8, 2);
    e.mem.set_u16(strings + 0xa, 0);
    e.mem.set_u16(strings + 0xe, 4);
    quiet(e, &[0x00c8_78c0]);
    e.register_double(0x00a7_d330, |_, _a| ret(0x1000));
    e.register_double(0x00a7_d370, |_, a| ret(a[0] ^ (a[1] & 0xff)));
    e.register_double(0x00a7_d510, |_, a| ret(a[0] + a[1]));
    let pushed = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let seen_pushed = pushed.clone();
    e.register_double(0x0096_ae90, move |e, a| {
        seen_pushed.borrow_mut().push((a[1], e.mem.u32(a[2])));
        let count = e.mem.u16(a[0] + 0xa) + 1;
        e.mem.set_u16(a[0] + 0xa, count);
        Ret::default()
    });
    let grown = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let seen_grown = grown.clone();
    e.register_double(0x0096_ad30, move |e, a| {
        seen_grown.borrow_mut().push(a[1]);
        let capacity = e.mem.u16(a[0] + 8) + 4;
        e.mem.set_u16(a[0] + 8, capacity);
        Ret::default()
    });
    log(e);

    e.mem.set_u8(this.addr() + BhkWorld::bEnabled.off, 2);
    args![this, strings].to_vec()
}

fn prepare_proxy_measures_how_far_apart_two_contacts_are(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    e.mem.set_f32(proxy.addr() + 0x60, 0.5);
    let (_owner, owned) = owner_block(e, 1);
    let (_, plain) = owner_block(e, 0);
    let first = contact(e, plain, [0.0, 1.0, 0.0], 0.5);
    let second = contact(e, plain, [1.0, 0.0, 0.0], 0.25);
    if stage == 0 {
        return args![proxy, first, second].to_vec();
    }

    let _ = e.call(0x00ca_fd90, &args![proxy, first, second]).f32();

    e.register_double(BODY_POINT_VELOCITY, |e, a| {
        store4(e, a[2], [3.0, 0.0, 0.0, 0.0]);
        0u32.into_ret()
    });
    e.mem.set_u32(first + 0x48, owned);
    args![proxy, first, second].to_vec()
}

fn prepare_chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);

    let eleven = chain_entry(e, 0xb);
    let last = chain(e, &[eleven]);
    if stage == 0 {
        return args![last].to_vec();
    }

    e.call(0x00c7_fb50, &args![last]);
    if stage == 1 {
        return args![0u32].to_vec();
    }

    e.call(0x00c7_fb50, &args![0u32]);
    let empty = chain(e, &[]);
    if stage == 2 {
        return args![empty].to_vec();
    }

    e.call(0x00c7_fb50, &args![empty]);

    let five = chain_entry(e, 5);
    let first = chain(e, &[eleven, five]);
    e.mem.set_u32(five + 0x14, first);
    e.mem.set_u32(five + 0x18, last);
    if stage == 3 {
        return args![first].to_vec();
    }

    e.call(0x00c7_fb50, &args![first]);

    e.mem.set_u32(five + 0x14, last);
    if stage == 4 {
        return args![first].to_vec();
    }

    e.call(0x00c7_fb50, &args![first]);

    e.mem.set_u32(five + 0x14, first);
    e.mem.set_u32(five + 0x18, 0);
    args![first].to_vec()
}

fn prepare_chain_walk_skips_kind_twelve_entries_whose_flag_is_set(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    let twelve = chain_entry(e, 0xc);
    let five = chain_entry(e, 5);
    let end = chain(e, &[]);

    let inner = e.mem.u32(twelve + 0xc);
    e.mem.set_u16(inner + 0x1c, 3);
    let owner = e.mem.alloc(0x40);
    let flags = e.mem.alloc(0x40);
    e.mem.set_u32(owner + 0x1c, flags);
    e.mem.set_u32(twelve + 0x30, owner);
    let first = chain(e, &[twelve, five]);
    e.mem.set_u32(five + 0x14, end);
    e.mem.set_u32(twelve + 0x14, first);
    e.mem.set_u32(twelve + 0x18, 0);
    if stage == 0 {
        return args![first].to_vec();
    }

    e.call(0x00c7_fb50, &args![first]);

    e.mem.set_u8(flags + 3, 1);
    args![first].to_vec()
}

fn prepare_add_phantom_batch_clears_pending_bits_and_resets_properties(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let body = e.mem.alloc(0x20);
    e.mem.set_u8(body + 0x14, 0xff);
    let with_body = e.mem.alloc(0x20);
    e.mem.set_u32(with_body + 0xc, body);
    let without_body = e.mem.alloc(0x20);
    let array = pointer_array(e, &[with_body, without_body]);
    e.set(this, BhkWorld::pPhantomBatch, Ptr::new(array));
    e.set(this, BhkWorld::iPhantomBatchCount, 2);
    let property = e.mem.alloc(0x20);
    e.put_vtable(0x0400_1000, &[0; 0x25]);
    e.mem.set_u32(property, 0x0400_1000);
    e.mem.set_u32(0x0400_1000 + 0x90, 0x0400_1090);
    e.register_double(0x0400_1090, move |_e, _a| Ret::default());
    e.register_double(0x00c8_5ef0, move |e, a| {
        e.mem
            .set_u32(a[0], if a[1] == with_body { property } else { 0 });
        ret(a[0])
    });
    quiet(e, &[0x00c9_54e0, 0x00c9_2c70, HAVOK_RELEASE]);
    memset_double(e);
    log(e);
    args![this].to_vec()
}

fn prepare_add_phantom_batch_clamps_the_count_even_without_a_world(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let this = world_with(e, 0);
    e.set(this, BhkWorld::iPhantomBatchCount, 250);
    args![this].to_vec()
}

fn prepare_collision_agent_empty_branch_clears_filter_active_bit_and_counts_contact(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let agent = e.mem.alloc(0x20);
    let filter = e.mem.alloc(0x20);
    e.mem.set_u32(agent + 0x10, 0);
    e.mem.set_u32(filter + 0xc, 5);
    e.mem.set_u32(filter + 0x14, 8);
    args![agent, filter].to_vec()
}

fn prepare_collision_agent_applies_world_flags_then_forwards_contact_and_activation(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let agent = e.mem.alloc(0x20);
    let filter = e.mem.alloc(0x20);
    let collidable = e.mem.alloc(0x20);
    let property = e.mem.alloc(0x10);
    let filter_object = e.mem.alloc(0x20);
    let data_owner = e.mem.alloc(4);
    let filter_world = 0x0700_1000;
    let collidable_world = 0x0700_2000;
    let agent_table = 0x0400_0000;
    let filter_table = 0x0400_1000;
    let collidable_table = 0x0400_2000;
    let data_table = 0x0400_3000;
    let mut slots = vec![0; 0x31];
    slots[0x3c / 4] = 0x0400_0100;
    slots[0xc0 / 4] = 0x0400_0114;
    e.put_vtable(agent_table, &slots);
    let mut slots = vec![0; 0x26];
    slots[0x94 / 4] = 0x0400_0104;
    e.put_vtable(filter_table, &slots);
    let mut slots = vec![0; 0x28];
    slots[0x94 / 4] = 0x0400_0108;
    slots[0x9c / 4] = 0x0400_010c;
    e.put_vtable(collidable_table, &slots);
    let mut slots = vec![0; 0x2f];
    slots[0xb8 / 4] = 0x0400_0110;
    e.put_vtable(data_table, &slots);
    e.mem.set_u32(agent, agent_table);
    e.mem.set_u32(agent + 8, data_owner);
    e.mem.set_u32(agent + 0x10, collidable);
    e.mem.set_u32(filter, filter_object);
    e.mem.set_u32(filter + 0xc, 1);
    e.mem.set_u32(filter + 0x14, 0);
    e.mem.set_u32(filter + 0x18, 1);
    e.mem.set_u32(collidable, collidable_table);
    e.mem.set_u32(filter_object, filter_table);
    e.mem.set_u32(data_owner, data_table);
    e.mem.set_u8(filter_object + 0x16, 1);
    e.register_double(0x0400_0100, move |_, _a| ret(property));
    e.register_double(0x0400_0104, move |_, _a| ret(filter_world));
    e.register_double(0x0400_0108, move |_, _a| ret(collidable_world));
    e.register_double(0x0400_010c, move |_, _a| Ret::default());
    e.register_double(0x0400_0110, move |_e, _a| Ret::default());
    e.register_double(0x0400_0114, move |_, _a| Ret::default());
    args![agent, filter].to_vec()
}

fn prepare_add_puts_an_entity_straight_into_the_world(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (this, _world) = adding_world(e, false);
    let (entity, owner) = entity_with_owner(e, 0);
    log(e);
    if stage == 0 {
        return args![this, entity].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, entity]);
    let _ = calls(e);

    e.mem.set_u32(owner + 0x10, 0x20);
    log(e);
    if stage == 1 {
        return args![this, entity].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, entity]);

    e.mem.set_u32(entity + 0xc, 0);
    if stage == 2 {
        return args![this, entity].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, entity]);
    e.mem.set_u8(entity + 0x28, 3);
    if stage == 3 {
        return args![this, entity].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, entity]);
    if stage == 4 {
        return args![0u32, entity].to_vec();
    }

    e.call(0x00c6_b0a0, &args![0u32, entity]);
    let bare = world_with(e, 0);
    args![bare, entity].to_vec()
}

fn prepare_add_queues_entities_when_batching_and_flushes_a_full_batch(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, _) = adding_world(e, true);
    let _ = scope_marker(e);
    let (entity, owner) = entity_with_owner(e, 0x01);
    log(e);
    if stage == 0 {
        return args![this, entity].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, entity]);
    let _ = calls(e);

    let _ = e.get(this, BhkWorld::pEntityBatch).addr();

    once_world(e, this, 0x0500_0000);

    e.mem.set_u32(owner + 0x10, 0x01);
    e.set(this, BhkWorld::iEntityBatchCount, 3000);
    e.set_global(GLOBAL_ENTITY_FLUSH_LIMIT, 1000u32);
    args![this, entity].to_vec()
}

fn prepare_add_handles_phantoms_directly_and_in_batches(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (this, _world) = adding_world(e, false);
    let (phantom, owner) = phantom_with_owner(e, 0);
    log(e);
    if stage == 0 {
        return args![this, phantom].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, phantom]);

    e.mem.set_u8(owner + 0x14, 0x10);
    log(e);
    if stage == 1 {
        return args![this, phantom].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, phantom]);

    e.mem.set_u8(owner + 0x14, 0);
    e.mem.set_u8(phantom + 0x28, 3);
    log(e);
    if stage == 2 {
        return args![this, phantom].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, phantom]);

    e.mem.set_u8(phantom + 0x28, 2);

    e.set(this, BhkWorld::iBatchAdd, 1);
    log(e);
    args![this, phantom].to_vec()
}

fn prepare_add_flushes_before_queueing_a_phantom_into_a_full_batch(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, _) = adding_world(e, true);
    let (phantom, _) = phantom_with_owner(e, 0);
    once_world(e, this, 0x0500_0000);
    e.set(this, BhkWorld::iPhantomBatchCount, 200);

    e.set(this, BhkWorld::iEntityBatchCount, 7);
    e.set_global(GLOBAL_ENTITY_FLUSH_LIMIT, 3u32);
    if stage == 0 {
        return args![this, phantom].to_vec();
    }

    e.call(0x00c6_b0a0, &args![this, phantom]);

    let owner_word = e.mem.u32(phantom + 0x1c);
    e.mem.set_u8(owner_word + 0x14, 0);
    e.mem.set_u32(this.addr() + 0x9c, 0);
    args![this, phantom].to_vec()
}

fn prepare_deactivate_all_islands_marks_only_the_still_islands(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let world = e.mem.alloc(0x100);
    let this = world_with(e, world);
    let (_, _record) = allocator_with_log(e);
    e.set_global(GLOBAL_TOLERANCE, 0.001f32);
    for lane in 0..4 {
        e.mem.set_u32(GLOBAL_ABSOLUTE_MASK + lane * 4, 0x7fff_ffff);
        e.mem.set_u32(GLOBAL_ZERO_VECTOR + lane * 4, 0);
    }
    let still_body = e.mem.alloc(0x200);
    let moving_body = e.mem.alloc(0x200);
    let spinning_body = e.mem.alloc(0x200);
    e.mem.set_f32(moving_body + 0x1b0, 1.0);
    e.mem.set_f32(spinning_body + 0x1c0 + 8, -2.0);
    let island = |e: &mut Engine, bodies: &[u32]| {
        let island = e.mem.alloc(0x60);
        let array = pointer_array(e, bodies);
        e.mem.set_u32(island + 0x48, array);
        e.mem.set_u32(island + 0x4c, bodies.len() as u32);
        island
    };
    let quiet_island = island(e, &[still_body, still_body]);
    let moving_island = island(e, &[still_body, moving_body]);
    let spinning_island = island(e, &[spinning_body]);
    let empty_island = island(e, &[]);
    let islands = pointer_array(
        e,
        &[quiet_island, moving_island, spinning_island, empty_island],
    );
    e.mem.set_u32(world + 0x28, islands);
    e.mem.set_u32(world + 0x2c, 4);
    quiet(e, &[CLEANUP_DIRTY_ISLANDS, MARK_ISLAND_INACTIVE]);
    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_a870, &args![this]);
    let _ = calls(e);

    let bare = world_with(e, 0);
    log(e);
    args![bare].to_vec()
}

fn prepare_deactivate_all_islands_with_no_islands_allocates_nothing(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let world = e.mem.alloc(0x100);
    let this = world_with(e, world);
    let (_, _record) = allocator_with_log(e);
    quiet(e, &[CLEANUP_DIRTY_ISLANDS, MARK_ISLAND_INACTIVE]);
    args![this].to_vec()
}

pub(super) fn prepare_world_constructor_initialises_fields_and_arrays(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let this: Ptr<BhkWorld> = Ptr::new(e.mem.alloc(0x100));
    let hk_world = e.mem.alloc(0x304);
    e.mem.set_f32(hk_world + 0x1e4, 0.25);
    e.mem.set_f32(hk_world + 0x1e8, 0.75);
    constructor_doubles(e, hk_world, 0x0900_00f0);
    e.set_global(GLOBAL_WORLD_COUNT, 4u32);
    e.set_global(0x0126_7b38, 3.0f32);
    for lane in 0..4 {
        e.mem
            .set_f32(GLOBAL_ZERO_VECTOR + lane * 4, lane as f32 + 1.0);
    }
    let blocks: Vec<u32> = (0..5).map(|_| e.mem.alloc(12000)).collect();
    let sizes = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let seen_sizes = sizes.clone();
    let mut next = 0;
    let handed = blocks.clone();
    e.register_double(HEAP_ALLOC, move |_, a| {
        seen_sizes.borrow_mut().push(a[1]);
        next += 1;
        ret(handed[next - 1])
    });
    let cinfo = Ptr::<()>::new(0x0900_0000);
    args![this, cinfo].to_vec()
}

fn prepare_world_constructor_keeps_a_smaller_tau_ratio_and_a_null_cinfo(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let this: Ptr<BhkWorld> = e.new_object();
    let hk_world = e.mem.alloc(0x304);
    constructor_doubles(e, hk_world, 0);
    e.set_global(0x0126_7b38, 0.5f32);
    e.register_double(HEAP_ALLOC, |e, _| ret(e.mem.alloc(12000)));
    args![this, 0u32].to_vec()
}

fn prepare_action_batch_flush_adds_actions_whose_entities_are_in_this_world(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let _ = scope_marker(e);
    let (_, _record) = allocator_with_log(e);
    memset_double(e);
    quiet(e, &[WORLD_ADD_ACTION, HAVOK_RELEASE]);

    let entity_here = e.mem.alloc(0x20);
    let entity_elsewhere = e.mem.alloc(0x20);
    e.mem.set_u32(entity_here + 8, world);
    e.mem.set_u32(entity_elsewhere + 8, 0x0600_0000);
    let list_a = pointer_array(e, &[entity_here]);
    let list_b = pointer_array(e, &[entity_here, entity_elsewhere]);
    vtable_at(e, 0x0400_f000, &[(0x10, 0x0400_f0f0)]);
    e.register_double(0x0400_f0f0, move |e, a| {
        let list = e.mem.u32(a[0] + 0x60);
        let (data, size) = match list {
            1 => (list_a, 1),
            2 => (list_b, 2),
            _ => (0, 0),
        };
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 4, size);

        e.mem.set_u32(a[1] + 8, 0x8000_0000);
        Ret::default()
    });
    let make_action = |e: &mut Engine, list: u32, owner_world: u32| {
        let action = e.mem.alloc(0x80);
        e.mem.set_u32(action, 0x0400_f000);
        e.mem.set_u32(action + 8, owner_world);
        e.mem.set_u32(action + 0x60, list);
        action
    };
    let plain = make_action(e, 0, 0);
    let here = make_action(e, 1, 0);
    let mixed = make_action(e, 2, 0);
    let owned = make_action(e, 0, 0x0700_0000);
    let batch = pointer_array(e, &[plain, here, mixed, owned, 0]);
    e.set(this, BhkWorld::pActionBatch, Ptr::new(batch));
    e.set(this, BhkWorld::iActionBatchCount, 5);
    log(e);
    args![this].to_vec()
}

fn prepare_action_batch_flush_clamps_and_skips_without_a_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let this = world_with(e, 0);
    memset_double(e);

    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_aac0, &args![this]);

    e.set(this, BhkWorld::iActionBatchCount, 150);
    args![this].to_vec()
}

fn prepare_proxy_extracts_the_surface_constraint_info(e: &mut Engine, stage: u32) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    e.mem.set_f32(me + 0x58, 0.25);
    e.mem.set_f32(me + 0x38, 2.5);
    e.mem.set_f32(me + 0x34, 1.5);
    e.mem.set_f32(me + 0x50, 4.5);
    e.mem.set_f32(me + 0x54, 5.5);
    e.mem.set_f32(me + 0xa8, 0.5);

    let (owner, collidable) = owner_block(e, 1);
    e.mem.set_u8(owner + 0xe8, 1);
    store4(e, owner + 0x140, [0.0, 2.0, 0.0, 0.0]);
    e.mem.set_f32(owner + 0x14c, 2.0);
    let hit = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
    let info = e.mem.alloc(0x40);
    if stage == 0 {
        return args![proxy, hit, info, 0.5f32].to_vec();
    }

    e.call(0x00ca_cd60, &args![proxy, hit, info, 0.5f32]);

    let (fixed, collidable) = owner_block(e, 1);
    e.mem.set_u8(fixed + 0xe8, 5);
    e.register_double(BODY_POINT_VELOCITY, |e, a| {
        store4(e, a[2], [1.0, 2.0, 3.0, 0.0]);
        0u32.into_ret()
    });
    let hit = contact(e, collidable, [0.0, 1.0, 0.0], 0.5);
    args![proxy, hit, info, 0.5f32].to_vec()
}

fn prepare_proxy_linear_cast_goes_to_the_world_or_to_the_agents(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    let phantom_vt = 0x0200_0100;
    let kind_fn = 0x0900_0200;
    let cast_fn = 0x0900_0300;
    vtable(e, phantom_vt, &[(0x14, kind_fn)]);
    let phantom = phantom(e, proxy, phantom_vt);
    let world = e.mem.u32(phantom + 8);
    let input = e.mem.alloc(0x20);
    e.mem.set_u32(input + 0x10, 0.5f32.to_bits());
    e.mem.set_u32(input + 0x14, 2.0f32.to_bits());
    let c1 = e.mem.alloc(0x20);
    let c2 = e.mem.alloc(0x20);

    noop(e, &[WORLD_LINEAR_CAST]);
    if stage == 0 {
        return args![proxy, true, input, c1, c2].to_vec();
    }

    e.call(0x00ca_caa0, &args![proxy, true, input, c1, c2]);

    store4(e, me + 0x20, [3.0, 4.0, 0.0, 0.0]);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    e.register_double(cast_fn, move |e, a| {
        log.borrow_mut().push((
            e.mem.f32(a[3] + 0x64),
            e.mem.u32(a[3] + 0x60),
            e.mem.u32(a[3] + 8),
        ));
        0u32.into_ret()
    });
    e.register_double(kind_fn, |_, _| 2u32.into_ret());
    let object_vt = 0x0200_0200;
    vtable(e, object_vt, &[(0x14, cast_fn)]);
    let object_a = proxy_object(e, 8, object_vt);
    let data = e.mem.alloc(16);
    e.mem.set_u32(data, object_a);
    e.mem.set_u32(data + 4, 0x1111);
    e.mem.set_u32(phantom + 0x160, data);
    e.mem.set_u32(phantom + 0x164, 1);
    if stage == 1 {
        return args![proxy, false, input, c1, c2].to_vec();
    }

    e.call(0x00ca_caa0, &args![proxy, false, input, c1, c2]);

    let _ = proxy_calls(e, cast_fn);

    e.register_double(kind_fn, |_, _| 1u32.into_ret());
    let shape_a = e.mem.alloc(0x20);
    e.mem.set_u32(shape_a + 0xc, 1);
    e.mem.set_u32(phantom + 0x10, shape_a);
    let shape_b = e.mem.alloc(0x20);
    e.mem.set_u32(shape_b + 0xc, 2);
    let other = e.mem.alloc(0x20);
    e.mem.set_u32(other, shape_b);
    let table = e.mem.alloc(0xa00);
    e.mem.set_u8(table + (1 + 13) * 32 + 2, 3);
    e.mem.set_u32(table + 0x9ac + 3 * 0x14, cast_fn);
    e.mem.set_u32(world + 0x80, table);
    e.mem.set_u32(data, other);
    args![proxy, false, input, c1, c2].to_vec()
}

fn prepare_set_visual_debugger_creates_and_releases_the_debugger(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let scope = scope_marker(e);
    let (_, _record) = allocator_with_log(e);
    quiet(
        e,
        &[
            PHYSICS_REGISTER_PROCESSES,
            VISUAL_DEBUGGER_SERVE,
            HAVOK_RELEASE,
        ],
    );
    e.register_double(PHYSICS_CONTEXT_CREATE, |_, a| ret(a[0]));

    e.register_double(PHYSICS_CONTEXT_ADD_WORLD, move |e, a| {
        e.mem.set_u32(0x0126_9000, a[0]);
        Ret::default()
    });
    e.register_double(ARRAY_GROW, |e, a| {
        let data = e.mem.alloc(16);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 8, 4);
        Ret::default()
    });
    e.register_double(VISUAL_DEBUGGER_CREATE, |e, a| {
        let _ = e.mem.u32(e.mem.u32(a[1]));

        ret(a[0])
    });
    log(e);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00c6_a640, &args![this, 1u32]);
    let _seen = calls(e);
    let _ = e.get(this, BhkWorld::pDebugger);

    assert_scope_restored(e, scope);

    log(e);
    if stage == 1 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00c6_a640, &args![this, 1u32]);

    log(e);
    if stage == 2 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00c6_a640, &args![this, 0u32]);
    let _ = calls(e);

    log(e);
    args![this, 0u32].to_vec()
}

fn prepare_destructor_body_tears_the_world_down_in_order(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _record) = dying_world(e);
    let _ = scope_marker(e);
    e.set_global(GLOBAL_WORLD_COUNT, 5u32);
    let debugger = e.mem.alloc(0x10);
    e.set(this, BhkWorld::pDebugger, Ptr::new(debugger));

    vtable_at(e, 0x0400_9400, &[(0, 0x0400_94f0)]);
    let listener = e.mem.alloc(0x10);
    e.mem.set_u32(listener, 0x0400_9400);
    e.register_double(0x0400_94f0, move |_, _a| Ret::default());
    let listeners = pointer_array(e, &[listener, 0]);
    e.set(this, BhkWorld::entityListeners, Ptr::new(listeners));
    e.set(this, BhkWorld::entityListenerCount, 2);
    e.mem.set_u32(this.addr() + 0x78, 4);

    let colors = e.mem.alloc(0x20);
    e.set(this, BhkWorld::debugColorData, Ptr::new(colors));
    e.set(this, BhkWorld::debugColorCount, 2);
    e.mem.set_u32(this.addr() + 0x84, 3);
    log(e);
    args![this].to_vec()
}

pub(super) fn prepare_destructor_body_does_not_free_borrowed_buffers(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _record) = dying_world(e);
    e.mem.set_u32(this.addr() + 0x78, 0x8000_0000);
    e.mem.set_u32(this.addr() + 0x84, 0x8000_0000);
    log(e);
    args![this].to_vec()
}

fn prepare_add_entity_batch_updates_owners_removes_ownerless_and_splits_once(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let world = 0x0500_0000;
    let this = world_with(e, world);
    let (rigid, _owner, _island, entity_a, entity_b) = entity_batch_fixture(e);
    e.mem.set_f32(rigid + 0x1b0, 1.0);
    let entities = pointer_array(e, &[entity_a, entity_b]);
    quiet(
        e,
        &[
            0x00c9_4bd0,
            0x00c9_1620,
            0x00c9_2a80,
            0x00cb_6e70,
            0x00c9_c1d0,
            HAVOK_RELEASE,
        ],
    );
    memset_double(e);
    log(e);
    args![this, entities, 2u32].to_vec()
}

fn prepare_add_entity_batch_leaves_quiet_owners_asleep_and_needs_a_world(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = scope_marker(e);
    let this = world_with(e, 0x0500_0000);
    let (rigid, _, _, entity_a, _) = entity_batch_fixture(e);
    e.mem.set_f32(rigid + 0x1c0, 0.5);
    let entities = pointer_array(e, &[entity_a]);
    quiet(
        e,
        &[
            0x00c9_4bd0,
            0x00c9_2a80,
            0x00cb_6e70,
            0x00c9_c1d0,
            HAVOK_RELEASE,
        ],
    );
    memset_double(e);
    log(e);
    if stage == 0 {
        return args![this, entities, 1u32].to_vec();
    }

    e.call(0x00c6_74d0, &args![this, entities, 1u32]);

    e.mem.set_f32(rigid + 0x1c0, 0.0);
    let entities = pointer_array(e, &[entity_a]);
    log(e);
    if stage == 1 {
        return args![this, entities, 1u32].to_vec();
    }

    e.call(0x00c6_74d0, &args![this, entities, 1u32]);

    let bare = world_with(e, 0);
    log(e);
    args![bare, entities, 1u32].to_vec()
}

fn prepare_pick_object_skips_the_cast_when_the_limit_is_below_the_world_float(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, pick, stream) = pick_fixture(e, 0);
    e.set_global(GLOBAL_WORLD_FLOAT, 2.0f32);
    e.set_global(GLOBAL_PICK_LIMIT_ALTERNATE, 5.0f32);
    for offset in [0x70, 0x80] {
        e.mem.set_u32(pick + offset, 5);
    }
    if stage == 0 {
        return args![this, pick].to_vec();
    }

    e.call(0x00c6_96d0, &args![this, pick]);

    e.set_global(GLOBAL_PICK_LIMIT_SELECTOR, 1u8);
    if stage == 1 {
        return args![this, pick].to_vec();
    }

    e.call(0x00c6_96d0, &args![this, pick]);

    e.set_global(GLOBAL_PICK_LIMIT_SELECTOR, 0u8);
    e.set_global(GLOBAL_PICK_COUNT_OVERRIDE, 1u8);
    e.mem.set_u32(stream + 4, stream + 0x20);
    if stage == 2 {
        return args![this, pick].to_vec();
    }

    e.call(0x00c6_96d0, &args![this, pick]);

    e.mem.set_u32(stream + 4, stream + 0x38);
    e.mem.set_u32(stream + 0x20, 0);
    args![this, pick].to_vec()
}

fn prepare_pick_object_casts_into_the_output_and_copies_the_best_hit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let world = e.mem.alloc(0x100);
    e.mem.set_u32(world + 0x58, 0x58);
    e.mem.set_u32(world + 0x7c, 0x7c);
    let (this, pick, _) = pick_fixture(e, world);
    let output = e.mem.alloc(0x80);
    let best = e.mem.alloc(0x80);
    e.mem.set_u32(pick + 0xa8, output);
    e.mem.set_u32(output + 0x14, 2);
    e.mem.set_u32(output + 0x10, best);
    e.mem.set_u32(best + 0x50, 0x77);
    quiet(e, &[CAST_RAY, SORT_HITS, HIT_COPY_FROM_OUTPUT]);
    log(e);
    if stage == 0 {
        return args![this, pick].to_vec();
    }

    e.call(0x00c6_96d0, &args![this, pick]);
    let seen = calls(e);
    let of = [PICK_CALC_TO, CAST_RAY, SORT_HITS, HIT_COPY_FROM_OUTPUT];
    let _order: Vec<u32> = addresses(&seen)
        .into_iter()
        .filter(|a| of.contains(a))
        .collect();

    e.mem.set_u32(output + 0x14, 0);
    log(e);
    args![this, pick].to_vec()
}

fn prepare_pick_object_uses_the_filtered_caster_when_a_filter_is_set(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let world = e.mem.alloc(0x100);
    e.mem.set_u32(world + 0x58, 0x58);
    e.mem.set_u32(world + 0x7c, 0x7c);
    let (this, pick, _) = pick_fixture(e, world);
    let output = e.mem.alloc(0x80);
    e.mem.set_u32(pick + 0xa8, output);
    e.mem.set_u32(pick + 0xa0, 0x0f17);
    e.register_double(CAST_RAY_WITH_FILTER, move |_e, _a| Ret::default());
    quiet(e, &[CAST_RAY]);
    log(e);
    args![this, pick].to_vec()
}

fn prepare_pick_object_casts_into_the_input_and_copies_its_hit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let world = e.mem.alloc(0x100);
    let (this, pick, _) = pick_fixture(e, world);
    let input = e.mem.alloc(0x80);
    e.mem.set_u32(pick + 0xa4, input);
    e.register_double(CAST_RAY, move |e, _a| {
        e.mem.set_u32(input + 0x60, 1);
        Ret::default()
    });
    quiet(e, &[HIT_COPY_FROM_INPUT]);
    log(e);
    if stage == 0 {
        return args![this, pick].to_vec();
    }

    e.call(0x00c6_96d0, &args![this, pick]);

    e.mem.set_u32(pick + 0xa0, 0x0f17);
    e.register_double(CAST_RAY_WITH_FILTER, move |_, _a| Ret::default());
    log(e);
    args![this, pick].to_vec()
}

fn prepare_pick_object_falls_back_to_the_second_cast_overload(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let world = e.mem.alloc(0x100);
    let (this, pick, _) = pick_fixture(e, world);
    e.register_double(CAST_RAY_OV2, move |e, _a| {
        e.mem.set_u32(pick + 0x80, 3);
        Ret::default()
    });
    if stage == 0 {
        return args![this, pick].to_vec();
    }

    e.call(0x00c6_96d0, &args![this, pick]);
    e.register_double(CAST_RAY_OV2, |_, _| Ret::default());
    args![this, pick].to_vec()
}

fn prepare_init_system_builds_the_havok_system_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let tls = scope_marker(e);
    e.set_global(0x0126_8414, 0u8);
    e.set_global(0x0126_7b58, 0u32);
    let system = counted_object(e, 0x0400_4000, 0x0400_4100);
    e.register_double(0x00cb_bfa0, |e, a| {
        e.mem.set_u32(a[0], 0x32000);
        e.mem.set_u32(a[0] + 4, 0x0060_0000);
        Ret::default()
    });
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, 0x0099_0000);
    e.register_double(0x0400_4100, move |_e, _a| ret(router));
    e.register_double(0x00cd_0a60, move |_, _a| ret(system));
    let filter = e.mem.alloc(0x30);
    let allocator_object = e.mem.alloc(8);
    let allocator_table = 0x0400_4200;
    e.put_vtable(allocator_table, &[0, 0x0400_4300]);
    e.mem.set_u32(allocator_object, allocator_table);
    e.register_double(0x0400_4300, move |_, _a| ret(filter));
    let memory_router = e.mem.alloc(0x20);
    e.mem.set_u32(memory_router + 0x10, allocator_object);
    e.register_double(MEMORY_ROUTER, move |_, _| ret(memory_router));
    e.register_double(HEAP_ALLOC, |e, _a| ret(e.mem.alloc(0x20)));
    e.register_double(0x00cb_f400, |_, a| ret(a[0]));
    quiet(
        e,
        &[
            0x00ec_658f,
            0x00cd_06c0,
            0x00cb_bfb0,
            0x00cb_bb10,
            0x00c8_28f0,
            0x00cb_fba0,
            0x00a6_4900,
        ],
    );
    log(e);
    if stage == 0 {
        return ([]).to_vec();
    }

    e.call(0x00c6_8230, &[]);
    let seen = calls(e);

    let _ = calls_to(&seen, 0x00a6_4900);

    assert_scope_restored(e, tls);

    e.set_global(0x0126_8414, 1u8);
    log(e);
    ([]).to_vec()
}

fn prepare_tree_building_describes_a_capsule_and_wraps_it_in_a_rigid_body(
    e: &mut Engine,
) -> Vec<u32> {
    movement_engine(e);
    tree_doubles(e);
    args![4.0f32, 1.0f32].to_vec()
}

fn prepare_tree_building_lengthens_a_short_shaft_and_keeps_nan_heights(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    movement_engine(e);
    tree_doubles(e);
    if stage == 0 {
        return args![1.0f32, 1.0f32].to_vec();
    }

    e.call(0x00c8_1380, &args![1.0f32, 1.0f32]);
    args![f32::NAN, 1.0f32].to_vec()
}

fn prepare_tree_building_gives_up_without_a_capsule_block(e: &mut Engine) -> Vec<u32> {
    movement_engine(e);
    tree_doubles(e);
    e.mem.set_u32(SAVED + 0x200, 1);
    args![4.0f32, 1.0f32].to_vec()
}

fn prepare_tree_building_keeps_an_array_with_a_negative_capacity_word(e: &mut Engine) -> Vec<u32> {
    movement_engine(e);
    tree_doubles(e);
    e.register_double(RIGID_BODY_CINFO_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0xd000);
        e.mem.set_u32(a[0] + 0x14, 0x8000_0003);
        Ret::default()
    });
    args![4.0f32, 1.0f32].to_vec()
}

fn prepare_proxy_sets_the_proxy_up_from_the_cinfo(e: &mut Engine) -> Vec<u32> {
    let Rig { proxy } = rig(e);
    let me = proxy.addr();
    setup_callees(e);
    let old = e.mem.alloc(0x10);
    e.mem.set_u32(me + 0x30, old);
    let new_phantom = e.mem.alloc(0x200);
    let cinfo = cinfo_block(e, new_phantom);
    proxy_array(e, me + 0x8c, &[0xb1, 0xb2], 2);
    proxy_array(e, me + 0x98, &[0xc1], 1);
    e.mem.set_u32(me + 0x78, 5);
    args![proxy, cinfo].to_vec()
}

fn prepare_update_steps_a_single_threaded_world(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, world) = stepping_world(e, 0);
    e.set_global(GLOBAL_WORLD_FLOAT, 9.0f32);
    e.set_global(GLOBAL_WORLD_INTEGER, 9u32);
    e.mem.set_u32(world + 0x8c, 1);
    e.mem.set_u32(world + 0xa4, 1);
    e.mem.set_u32(world + 0x90, 1);
    log(e);
    args![this].to_vec()
}

fn prepare_update_steps_a_multithreaded_world_through_the_system(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, _world) = stepping_world(e, 3);
    let system = e.mem.alloc(0x40);
    e.mem.set_u32(system + 0x14, 0x1111);
    e.mem.set_u32(system + 0x18, 0x2222);
    e.set_global(GLOBAL_MULTITHREADED_SYSTEM, system);
    e.set_global(GLOBAL_ACQUIRE_FLAG, 1u8);
    log(e);
    args![this].to_vec()
}

fn prepare_update_skips_the_hooks_when_the_world_is_busy(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, world) = stepping_world(e, 0);
    e.mem.set_u32(world + 0x8c, 1);
    e.mem.set_u32(world + 0x94, 1);
    log(e);
    args![this].to_vec()
}

fn prepare_update_does_not_step_a_disabled_world_or_a_zero_length_step(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, _) = stepping_world(e, 0);
    e.set(this, BhkWorld::bEnabled, false);
    log(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_ae70, &args![this]);

    e.set(this, BhkWorld::bEnabled, true);
    e.set_global(GLOBAL_STEP_LENGTH, 0.0f32);
    log(e);
    args![this].to_vec()
}

fn prepare_update_flushes_an_entity_tail_once_and_runs_a_scheduled_debugger(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let this = world_with(e, 0);
    let array = e.mem.alloc(0x100);
    e.set(this, BhkWorld::pEntityBatch, Ptr::new(array));
    e.set(this, BhkWorld::iEntityBatchCount, 5);
    e.set_global(GLOBAL_ENTITY_FLUSH_LIMIT, 2u32);

    let debugger = e.mem.alloc(0x10);
    e.set(this, BhkWorld::pDebugger, Ptr::new(debugger));
    e.set_global(GLOBAL_SCHEDULED_DEBUGGER, 1u8);

    e.set(this, BhkWorld::iEntityRemoveBatchCount, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6_ae70, &args![this]);

    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00c6_ae70, &args![this]);

    e.set_global(GLOBAL_PARTIAL_FLUSH_DONE, 0u8);
    e.set(this, BhkWorld::iEntityBatchCount, 4000);
    e.set_global(GLOBAL_ENTITY_FLUSH_LIMIT, 100u32);
    args![this].to_vec()
}

fn prepare_scale_solver_info_mode_two_passes_the_scale_on(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let bhk: Ptr = Ptr::new(e.mem.alloc(0x100));
    let world = e.mem.alloc(0x304);
    let table = 0x0400_0000;
    let mut bhk_slots = vec![0; 0x26];
    bhk_slots[0x94 / 4] = 0x0400_0094;
    e.put_vtable(table, &bhk_slots);
    e.mem.set_u32(bhk.addr(), table);
    e.register_double(0x0400_0094, move |_, _| ret(world));
    e.set_global(0x0126_77b8, 2u32);

    let third = 1.0f32 / 3.0;
    e.set_global(0x011a_fe68, 1.0f32);
    e.set_global(0x0126_7b14, third);
    e.set_global(0x0126_7b20, 5.0f32);
    e.register_double(0x00ec_9e10, |_, _| Ret {
        st0: 3.0,
        ..Ret::default()
    });
    let passed: Rc<Cell<u32>> = Rc::default();
    let sink = Rc::clone(&passed);
    e.register_double(0x00cb_fef0, move |_, a| {
        sink.set(a[0]);
        ret(5)
    });

    let tau = 0.3f32;
    let damping = 1.0e8f32;
    e.mem.set_f32(world + 0x1e4, tau);
    e.mem.set_f32(world + 0x1e8, damping);
    args![bhk].to_vec()
}

fn prepare_scale_solver_info_uses_mode_one_and_writes_solver_fields(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let bhk: Ptr = Ptr::new(e.mem.alloc(4));
    let world = e.mem.alloc(0x304);
    let table = 0x0400_0000;
    let mut bhk_slots = vec![0; 0x26];
    bhk_slots[0x94 / 4] = 0x0400_0094;
    e.put_vtable(table, &bhk_slots);
    e.mem.set_u32(bhk.addr(), table);
    e.register_double(0x0400_0094, move |_, _| ret(world));
    e.set_global(0x0126_77b8, 0u32);
    e.set_global(0x0126_77ac, 0.5f32);
    e.set_global(0x0126_7b38, 1.0f32);
    e.set_global(0x011a_fe60, 0.5f32);
    e.set_global(0x0101_db80, 4.0f64);
    e.set_global(0x0101_1590, 2.0f64);
    e.set_global(0x0101_62c0, 2.0f32);

    e.set_global(0x0102_90b8, f64::from(0.6f32));

    e.register_double(0x00ec_62c0, move |_, _a| ret(2));
    e.mem.set_f32(world + 0x1e8, 0.75);
    args![bhk].to_vec()
}

fn prepare_scale_solver_info_mode_two_keeps_the_count_when_the_maximum_is_not_above_it_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let maximum = [2.0f32, f32::NAN][0];

    engine(e);
    let bhk: Ptr = Ptr::new(e.mem.alloc(0x100));
    let world = e.mem.alloc(0x304);
    let table = 0x0400_0000;
    let mut bhk_slots = vec![0; 0x26];
    bhk_slots[0x94 / 4] = 0x0400_0094;
    e.put_vtable(table, &bhk_slots);
    e.mem.set_u32(bhk.addr(), table);
    e.register_double(0x0400_0094, move |_, _| ret(world));
    e.set_global(0x0126_77b8, 2u32);
    e.set_global(0x011a_fe68, 1.0f32);
    e.set_global(0x0126_7b14, 0.25f32);
    e.set_global(0x0126_7b20, maximum);
    e.register_double(0x00ec_9e10, |_, _| Ret {
        st0: 4.0,
        ..Ret::default()
    });
    let passed: Rc<Cell<u32>> = Rc::default();
    let sink = Rc::clone(&passed);
    e.register_double(0x00cb_fef0, move |_, a| {
        sink.set(a[0]);
        ret(4)
    });
    e.mem.set_f32(world + 0x1e4, 0.5);
    e.mem.set_f32(world + 0x1e8, 0.75);
    args![bhk].to_vec()
}

fn prepare_scale_solver_info_mode_two_keeps_the_count_when_the_maximum_is_not_above_it_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let maximum = [2.0f32, f32::NAN][1];

    engine(e);
    let bhk: Ptr = Ptr::new(e.mem.alloc(0x100));
    let world = e.mem.alloc(0x304);
    let table = 0x0400_0000;
    let mut bhk_slots = vec![0; 0x26];
    bhk_slots[0x94 / 4] = 0x0400_0094;
    e.put_vtable(table, &bhk_slots);
    e.mem.set_u32(bhk.addr(), table);
    e.register_double(0x0400_0094, move |_, _| ret(world));
    e.set_global(0x0126_77b8, 2u32);
    e.set_global(0x011a_fe68, 1.0f32);
    e.set_global(0x0126_7b14, 0.25f32);
    e.set_global(0x0126_7b20, maximum);
    e.register_double(0x00ec_9e10, |_, _| Ret {
        st0: 4.0,
        ..Ret::default()
    });
    let passed: Rc<Cell<u32>> = Rc::default();
    let sink = Rc::clone(&passed);
    e.register_double(0x00cb_fef0, move |_, a| {
        sink.set(a[0]);
        ret(4)
    });
    e.mem.set_f32(world + 0x1e4, 0.5);
    e.mem.set_f32(world + 0x1e8, 0.75);
    args![bhk].to_vec()
}

fn prepare_step_accumulator_handles_negative_and_manual_modes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.set_global(0x010c_3c28, 166.66667f32);
    e.set_global(0x010c_3c24, 0.008333334f32);
    e.set_global(0x0126_77b8, 2u32);
    e.set_global(0x0126_77b0, 0.0f32);
    if stage == 0 {
        return args![-1.0f32, 0u32, 0u32].to_vec();
    }

    e.call(0x00c6_6760, &args![-1.0f32, 0u32, 0u32]);

    args![0.25f32, 1u32, 0u32].to_vec()
}

#[test]
fn world_free_array() {
    Diff::new(entry!(0x00c8_0630, world_queries::free_array(Ptr)))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_array_release_frees_the_data_and_clears_the_fields(e, 0),
            1 => prepare_array_release_frees_the_data_and_clears_the_fields(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_bs_simple_array_av_level_scalar_deleting_destructor() {
    Diff::new(entry!(0x00c8_0660, world_queries::bs_simple_array_av_level_scalar_deleting_destructor(Ptr, u32) -> u32))
       .goes_by_address(WORLD_CALLS)


       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_array_scalar_deleting_destructor_frees_the_block_on_bit_zero(e, 0),
1=>prepare_array_scalar_deleting_destructor_frees_the_block_on_bit_zero(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn world_check_proxy_support() {
    Diff::new(entry!(
        0x00ca_efd0,
        world_queries::check_proxy_support(Ptr<HkpCharacterProxy>, Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .goes_by_address(&[0x00ca_d440])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_checks_the_support_without_the_collector(e))
    .goes_by_address(&[0x00d2_4360])
    .run()
    .assert_same();
}

#[test]
fn world_remove_proxy_listener() {
    Diff::new(entry!(
        0x00ca_d6f0,
        world_queries::remove_proxy_listener(Ptr<HkpCharacterProxy>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_removes_a_listener_by_moving_the_last_one_in(e))
    .run()
    .assert_same();
}

#[test]
fn world_hkp_character_proxy_check_support_with_collector() {
    Diff::new(entry!(
        0x00ca_e900,
        world_queries::hkp_character_proxy_check_support_with_collector(
            Ptr<HkpCharacterProxy>,
            Ptr,
            Ptr,
            Ptr,
        )
    ))
    .goes_by_address(WORLD_CALLS)
    .goes_by_address(&[0x00ca_d440])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_checks_the_support_with_a_collector(e, 0),
        1 => prepare_proxy_checks_the_support_with_a_collector(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d2_4360])
    .run()
    .assert_same();
}

#[test]
fn world_hkp_character_proxy_entity_removed_callback() {
    Diff::new(entry!(
        0x00ca_d740,
        world_queries::hkp_character_proxy_entity_removed_callback(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00c9_c670])
    .setup(|e, _| prepare_proxy_entity_removed_forgets_the_entity(e))
    .run()
    .assert_same();
}

#[test]
fn world_hkp_character_proxy_phantom_removed_callback() {
    Diff::new(entry!(
        0x00ca_d820,
        world_queries::hkp_character_proxy_phantom_removed_callback(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_phantom_removed_forgets_the_phantom(e))
    .goes_by_address(&[0x00d0_7c10])
    .run()
    .assert_same();
}

#[test]
fn world_hkp_character_proxy_check_support() {
    Diff::new(entry!(
        0x00ca_fd00,
        world_queries::hkp_character_proxy_check_support(Ptr<HkpCharacterProxy>, Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .goes_by_address(&[0x00ca_d440])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_checks_the_support_with_its_own_collector(e))
    .run()
    .assert_same();
}

#[test]
fn world_bhk_memory_allocator_block_alloc() {
    Diff::new(
        entry!(0x00c6_6170, world_queries::bhk_memory_allocator_block_alloc(Ptr, u32) -> Ptr),
    )
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_block_alloc_adds_slack_and_stores_the_alignment_distance(e))
    .run()
    .assert_same();
}

#[test]
fn world_bhk_pick_data_get_hk_rigid_body() {
    Diff::new(entry!(
        0x00c6_6fd0,
        world_queries::bhk_pick_data_get_hk_rigid_body(Ptr<BhkPickData>) -> Ptr
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_pick_data_rigid_body_uses_signed_embedded_offset_and_type_byte(e, 0),
        1 => prepare_pick_data_rigid_body_uses_signed_embedded_offset_and_type_byte(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_set_solver_value() {
    Diff::new(entry!(
        0x00c6_6e20,
        world_queries::bhk_world_set_solver_value(Ptr<BhkWorld>, f32)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_entity_listener_update_skips_zero_and_calls_each_non_null_entry(e),
        1 => prepare_solver_value_reads_the_listener_list_again_each_pass(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_integrate_and_move_proxy() {
    Diff::new(entry!(
        0x00ca_fbf0,
        world_queries::integrate_and_move_proxy(Ptr<HkpCharacterProxy>, Ptr, Ptr, Ptr, i32)
    ))
    .goes_by_address(WORLD_CALLS)
    .goes_by_address(&[0x00ca_de20])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_integrates_and_moves_the_motion_state(e))
    .run()
    .assert_same();
}

#[test]
fn world_integrate_proxy() {
    Diff::new(entry!(
        0x00ca_fad0,
        world_queries::integrate_proxy(Ptr<HkpCharacterProxy>, Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .goes_by_address(&[0x00ca_de20])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_integrates_with_its_own_collectors(e))
    .run()
    .assert_same();
}

#[test]
fn world_save_snapshot() {
    Diff::new(entry!(0x00c6_7430, world_queries::save_snapshot(Ptr, u32) -> bool))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_snapshot_save_returns_the_result_byte_and_closes_the_stream(e, 0),
            1 => prepare_snapshot_save_returns_the_result_byte_and_closes_the_stream(e, 1),
            2 => prepare_snapshot_save_returns_the_result_byte_and_closes_the_stream(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_bhk_util_functions_find_next_collision_object() {
    Diff::new(entry!(0x00c8_02d0, world_queries::bhk_util_functions_find_next_collision_object(Ptr) -> u32))
       .goes_by_address(WORLD_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_next_collision_object_is_found_depth_first(e, 0),
1=>prepare_next_collision_object_is_found_depth_first(e, 1),
2=>prepare_next_collision_object_is_found_depth_first(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn world_kind_payload() {
    Diff::new(entry!(0x00c7_ffd0, world_queries::kind_payload(Ptr) -> u32))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_kind_payload_reads_the_word_at_8_for_kind_9(e, 0),
            1 => prepare_kind_payload_reads_the_word_at_8_for_kind_9(e, 1),
            2 => prepare_kind_payload_follows_the_holder_word_and_the_virtual_result(e, 0),
            3 => prepare_kind_payload_follows_the_holder_word_and_the_virtual_result(e, 1),
            4 => prepare_kind_payload_follows_the_holder_word_and_the_virtual_result(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_bhk_util_functions_gather_rigid_bodies() {
    Diff::new(entry!(
        0x00c8_0930,
        world_queries::bhk_util_functions_gather_rigid_bodies(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_rigid_body_gathering_appends_the_bodies_in_tree_order(e, 0),
        1 => prepare_rigid_body_gathering_appends_the_bodies_in_tree_order(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_find_holder_with_scratch() {
    Diff::new(entry!(0x00c8_12d0, world_queries::find_holder_with_scratch(Ptr, u32) -> u32))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_holder_search_with_its_own_array_frees_the_block(e, 0),
            1 => prepare_holder_search_with_its_own_array_frees_the_block(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_reweight_hits() {
    Diff::new(entry!(
        0x00ca_c890,
        world_queries::reweight_hits(Ptr<HkpCharacterProxy>, Ptr, i32, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_reweights_the_hits_against_the_vector(e))
    .run()
    .assert_same();
}

#[test]
fn world_nearest_manifold_point() {
    Diff::new(entry!(
        0x00ca_cf10,
        world_queries::nearest_manifold_point(Ptr<HkpCharacterProxy>, Ptr) -> i32
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_finds_the_closest_manifold_point(e, 0),
        1 => prepare_proxy_finds_the_closest_manifold_point(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_util_functions_set_c_o_use_vel() {
    Diff::new(entry!(
        0x00c8_0330,
        world_queries::bhk_util_functions_set_c_o_use_vel(u32, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collision_flag_bit_is_set_or_cleared_down_the_tree(e, 0),
        1 => prepare_collision_flag_bit_is_set_or_cleared_down_the_tree(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_update_debug_color() {
    Diff::new(entry!(
        0x00c6_88b0,
        world_queries::bhk_world_update_debug_color(Ptr<BhkWorld>)
    ))
    .goes_by_address(&[0x00c9_84a0])
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_debug_color_update_pops_pairs_from_the_back(e, 0),
        1 => prepare_debug_color_update_pops_pairs_from_the_back(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_enable_constraint() {
    Diff::new(entry!(0x00c8_0700, world_queries::enable_constraint(Ptr)))
        .family_with_doubles(&engine_typed::forms::FORMS)
       .goes_by_address(WORLD_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_constraint_enabling_leaves_owned_and_other_constraints_alone(e, 0),
1=>prepare_constraint_enabling_leaves_owned_and_other_constraints_alone(e, 1),
2=>prepare_constraint_enabling_hands_kind_eight_constraints_to_the_body_and_drops_them(e, 0),
3=>prepare_constraint_enabling_hands_kind_eight_constraints_to_the_body_and_drops_them(e, 1),
4=>prepare_constraint_enabling_walks_the_children(e),
5=>prepare_constraint_enabling_sets_the_body_id_and_enables_the_havok_constraint_variant_0(e),
6=>prepare_constraint_enabling_sets_the_body_id_and_enables_the_havok_constraint_variant_1(e),
7=>prepare_constraint_enabling_sets_the_body_id_and_enables_the_havok_constraint_variant_2(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn world_release_held_object() {
    Diff::new(entry!(
        0x00c6_71f0,
        world_queries::release_held_object(Ptr<BhkNiCollisionObject>, u32)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_release_held_object_leaves_an_empty_scene_object_and_a_null_scene_object_alone(
                e, 0,
            )
        }
        1 => {
            prepare_release_held_object_leaves_an_empty_scene_object_and_a_null_scene_object_alone(
                e, 1,
            )
        }
        2 => prepare_release_held_object_releases_the_object_held_by_the_scene_object_variant_0(e),
        3 => prepare_release_held_object_releases_the_object_held_by_the_scene_object_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_push_world_list() {
    Diff::new(entry!(
        0x00c6_8b50,
        world_queries::push_world_list(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_list_add_head_pushes_the_old_head_into_a_new_second_node(e, 0),
        1 => prepare_list_add_head_pushes_the_old_head_into_a_new_second_node(e, 1),
        2 => prepare_list_add_head_pushes_the_old_head_into_a_new_second_node(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bs_simple_list_ni_pointer_bhk_serializable_add_head() {
    Diff::new(entry!(
        0x00c8_0a30,
        world_queries::bs_simple_list_ni_pointer_bhk_serializable_add_head(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_adding_at_the_head_links_a_new_node_behind_the_head(e, 0),
        1 => prepare_adding_at_the_head_links_a_new_node_behind_the_head(e, 1),
        2 => prepare_adding_at_the_head_links_a_new_node_behind_the_head(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bs_simple_list_ni_pointer_bhk_serializable_add_tail() {
    Diff::new(entry!(
        0x00c8_0aa0,
        world_queries::bs_simple_list_ni_pointer_bhk_serializable_add_tail(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_adding_at_the_tail_appends_a_node_after_the_last(e, 0),
        1 => prepare_adding_at_the_tail_appends_a_node_after_the_last(e, 1),
        2 => prepare_adding_at_the_tail_appends_a_node_after_the_last(e, 2),
        3 => prepare_adding_at_the_tail_appends_a_node_after_the_last(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_clear_world_list() {
    Diff::new(entry!(0x00c6_7f20, world_queries::clear_world_list(Ptr)))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_list_clear_destroys_following_nodes_then_releases_the_head(e, 0),
            1 => prepare_list_clear_destroys_following_nodes_then_releases_the_head(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_nearest_ray_hit() {
    Diff::new(entry!(0x00c7_fcc0, world_queries::nearest_ray_hit(Ptr, u32, Ptr, u32) -> bool))
        .goes_by_address(WORLD_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
        ])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_ray_test_keeps_the_nearest_hit(e, 0),
            1 => prepare_ray_test_keeps_the_nearest_hit(e, 1),
            2 => prepare_ray_test_keeps_the_nearest_hit(e, 2),
            3 => prepare_ray_test_keeps_the_nearest_hit(e, 3),
            4 => prepare_ray_test_keeps_the_nearest_hit(e, 4),
            5 => prepare_ray_test_filters_by_kind_and_layer(e, 0),
            6 => prepare_ray_test_filters_by_kind_and_layer(e, 1),
            7 => prepare_ray_test_filters_by_kind_and_layer(e, 2),
            8 => prepare_ray_test_filters_by_kind_and_layer(e, 3),
            9 => prepare_ray_test_filters_by_kind_and_layer(e, 4),
            10 => prepare_ray_test_filters_by_kind_and_layer(e, 5),
            11 => prepare_ray_test_filters_by_kind_and_layer(e, 6),
            12 => prepare_ray_test_filters_by_kind_and_layer(e, 7),
            13 => prepare_ray_test_combines_the_transforms_of_transformed_holders(e, 0),
            14 => prepare_ray_test_combines_the_transforms_of_transformed_holders(e, 1),
            15 => prepare_ray_test_combines_the_transforms_of_transformed_holders(e, 2),
            16 => prepare_ray_test_visits_the_children(e, 0),
            17 => prepare_ray_test_visits_the_children(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x0056_df80])
        .run()
        .assert_same();
}

#[test]
fn world_bhk_util_functions_replace_constraints() {
    Diff::new(entry!(
        0x00c8_0ce0,
        world_queries::bhk_util_functions_replace_constraints(Ptr, u32)
    ))
    .goes_by_address(&[0x00cc_5ae0])
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_replacing_a_constraint_builds_a_stiff_spring_between_the_bodies(e),
        1 => prepare_replacing_a_constraint_uses_the_minimum_length_for_coincident_pivots(e),
        2 => {
            prepare_replacing_a_constraint_disables_an_owned_havok_constraint_and_inserts_after_it(
                e,
            )
        }
        3 => prepare_replacing_constraints_ignores_other_modes_and_incomplete_pairs(e, 0),
        4 => prepare_replacing_constraints_ignores_other_modes_and_incomplete_pairs(e, 1),
        5 => prepare_replacing_constraints_ignores_other_modes_and_incomplete_pairs(e, 2),
        6 => prepare_replacing_constraints_ignores_other_modes_and_incomplete_pairs(e, 3),
        7 => prepare_replacing_a_malleable_constraint_looks_at_the_wrapped_data_variant_0(e),
        8 => prepare_replacing_a_malleable_constraint_looks_at_the_wrapped_data_variant_1(e),
        9 => prepare_replacing_a_malleable_constraint_looks_at_the_wrapped_data_variant_2(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_hkp_character_proxy_apply_surface_interactions() {
    Diff::new(entry!(
        0x00ca_cf80,
        world_queries::hkp_character_proxy_apply_surface_interactions(
            Ptr<HkpCharacterProxy>,
            Ptr,
            Ptr,
            Ptr,
            i32,
        )
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_applies_the_surface_interactions(e, 0),
        1 => prepare_proxy_applies_the_surface_interactions(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_initialize_world_info() {
    Diff::new(entry!(0x00c6_81c0, world_queries::initialize_world_info(Ptr) -> Ptr))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| {
            prepare_world_cinfo_constructor_sets_defaults_from_the_executable_constants(e)
        })
        .run()
        .assert_same();
}

#[test]
fn world_hkp_character_proxy_calc_content_statistics() {
    Diff::new(entry!(
        0x00ca_d900,
        world_queries::hkp_character_proxy_calc_content_statistics(
            Ptr<HkpCharacterProxy>,
            Ptr,
            u32,
        )
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_reports_the_arrays_to_the_statistics_collector(e, 0),
        1 => prepare_proxy_reports_the_arrays_to_the_statistics_collector(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_remove_ov3() {
    Diff::new(entry!(
        0x00c6_8d50,
        world_queries::bhk_world_remove_ov3(Ptr<BhkWorld>, Ptr) -> bool
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_constraint_queues_or_removes_at_once(e, 0),
        1 => prepare_remove_constraint_queues_or_removes_at_once(e, 1),
        2 => prepare_remove_constraint_queues_or_removes_at_once(e, 2),
        3 => prepare_remove_constraint_queues_or_removes_at_once(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_find_layer() {
    Diff::new(entry!(0x00c7_ff40, world_queries::find_layer(Ptr, u32) -> u32))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_layer_search_finds_the_first_wrapper_with_the_layer(e, 0),
            1 => prepare_layer_search_finds_the_first_wrapper_with_the_layer(e, 1),
            2 => prepare_layer_search_finds_the_first_wrapper_with_the_layer(e, 2),
            3 => prepare_layer_search_finds_the_first_wrapper_with_the_layer(e, 3),
            4 => prepare_layer_search_finds_the_first_wrapper_with_the_layer(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_set_filter_layer() {
    Diff::new(entry!(
        0x00c8_04d0,
        world_queries::set_filter_layer(Ptr, u32)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_filter_word_low_bits_are_replaced(e, 0),
        1 => prepare_filter_word_low_bits_are_replaced(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0062_6cb0])
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_assign_collision_group() {
    Diff::new(
        entry!(0x00c6_6f10, world_queries::bhk_world_assign_collision_group(Ptr, Ptr) -> bool),
    )
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collision_filter_reuses_existing_group_and_assigns_encoded_group(e, 0),
        1 => prepare_collision_filter_reuses_existing_group_and_assigns_encoded_group(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_remove_ov2() {
    Diff::new(entry!(
        0x00c6_8cb0,
        world_queries::bhk_world_remove_ov2(Ptr<BhkWorld>, Ptr) -> bool
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_phantom_queues_or_removes_at_once(e, 0),
        1 => prepare_remove_phantom_queues_or_removes_at_once(e, 1),
        2 => prepare_remove_phantom_queues_or_removes_at_once(e, 2),
        3 => prepare_remove_phantom_queues_or_removes_at_once(e, 3),
        4 => prepare_remove_phantom_queues_or_removes_at_once(e, 4),
        5 => prepare_remove_phantom_queues_or_removes_at_once(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_util_functions_prepare_debug_geom() {
    Diff::new(entry!(
        0x00c8_11f0,
        world_queries::bhk_util_functions_prepare_debug_geom(u32, u32, u32, Ptr)
    ))
    .goes_by_address(&[0x00c8_4cd0])
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_debug_geometry_gets_a_coloured_material(e),
        1 => prepare_debug_geometry_colour_goes_through_the_hook_and_the_callback(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a7_5650])
    .run()
    .assert_same();
}

#[test]
fn world_refresh_manifold() {
    Diff::new(entry!(
        0x00ca_e7f0,
        world_queries::refresh_manifold(Ptr<HkpCharacterProxy>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_refreshes_the_manifold_around_the_phantom(e))
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_add_ov2() {
    Diff::new(entry!(
        0x00c6_b320,
        world_queries::bhk_world_add_ov2(Ptr<BhkWorld>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_ov2_adds_a_constraint_whose_entities_have_islands(e, 0),
        1 => prepare_add_ov2_adds_a_constraint_whose_entities_have_islands(e, 1),
        2 => prepare_add_ov2_adds_a_constraint_whose_entities_have_islands(e, 2),
        3 => prepare_add_ov2_adds_a_constraint_whose_entities_have_islands(e, 3),
        4 => prepare_add_ov2_adds_a_constraint_whose_entities_have_islands(e, 4),
        5 => prepare_add_ov2_adds_a_constraint_whose_entities_have_islands(e, 5),
        6 => prepare_add_ov2_queues_constraints_when_batching(e, 0),
        7 => prepare_add_ov2_queues_constraints_when_batching(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c6_8a40])
    .run()
    .assert_same();
}

#[test]
fn world_flush_action_removals() {
    Diff::new(entry!(
        0x00c6_7cd0,
        world_queries::flush_action_removals(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_action_removal_flush_removes_only_actions_with_a_world(e, 0),
        1 => prepare_action_removal_flush_removes_only_actions_with_a_world(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_object_is_active() {
    Diff::new(entry!(0x00c8_0090, world_queries::object_is_active(Ptr) -> bool))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .goes_by_address(&[0x00c9_bff0])
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_activity_follows_the_tracker_or_the_first_child(e, 0),
            1 => prepare_activity_follows_the_tracker_or_the_first_child(e, 1),
            2 => prepare_activity_follows_the_tracker_or_the_first_child(e, 2),
            3 => prepare_activity_follows_the_tracker_or_the_first_child(e, 3),
            4 => prepare_activity_follows_the_tracker_or_the_first_child(e, 4),
            5 => prepare_activity_follows_the_tracker_or_the_first_child(e, 5),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00c4_3490])
        .run()
        .assert_same();
}

#[test]
fn world_find_holder() {
    Diff::new(entry!(0x00c8_0c00, world_queries::find_holder(Ptr, Ptr, u32, u32) -> u32))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_holder_search_goes_breadth_first_within_the_depth_limit(e, 0),
            1 => prepare_holder_search_goes_breadth_first_within_the_depth_limit(e, 1),
            2 => prepare_holder_search_goes_breadth_first_within_the_depth_limit(e, 2),
            3 => prepare_holder_search_goes_breadth_first_within_the_depth_limit(e, 3),
            4 => prepare_holder_search_goes_breadth_first_within_the_depth_limit(e, 4),
            5 => prepare_holder_search_goes_breadth_first_within_the_depth_limit(e, 5),
            6 => prepare_holder_search_leaves_the_unvisited_entries_in_the_array(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_remove_list_entry() {
    Diff::new(entry!(
        0x00c8_0570,
        world_queries::remove_list_entry(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_list_removal_handles_middle_head_and_sole_nodes(e, 0),
        1 => prepare_list_removal_handles_middle_head_and_sole_nodes(e, 1),
        2 => prepare_list_removal_handles_middle_head_and_sole_nodes(e, 2),
        3 => prepare_list_removal_leaves_the_list_alone_when_there_is_nothing_to_remove(e, 0),
        4 => prepare_list_removal_leaves_the_list_alone_when_there_is_nothing_to_remove(e, 1),
        5 => prepare_list_removal_leaves_the_list_alone_when_there_is_nothing_to_remove(e, 2),
        6 => prepare_list_removal_leaves_the_list_alone_when_there_is_nothing_to_remove(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_remove() {
    Diff::new(entry!(
        0x00c6_8bf0,
        world_queries::bhk_world_remove(Ptr<BhkWorld>, Ptr) -> bool
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_entity_queues_or_removes_at_once(e, 0),
        1 => prepare_remove_entity_queues_or_removes_at_once(e, 1),
        2 => prepare_remove_entity_queues_or_removes_at_once(e, 2),
        3 => prepare_remove_entity_queues_or_removes_at_once(e, 3),
        4 => prepare_remove_entity_queues_or_removes_at_once(e, 4),
        5 => prepare_remove_entity_queues_or_removes_at_once(e, 5),
        6 => prepare_remove_entity_queues_or_removes_at_once(e, 6),
        7 => prepare_remove_entity_flushes_a_full_batch_first(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_copy_contact_plane() {
    Diff::new(entry!(0x00ca_dca0, world_queries::copy_contact_plane(Ptr, u32, f32, Ptr) -> bool))
        .goes_by_address(WORLD_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_proxy_copies_a_plane_that_faces_the_displacement(e, 0),
            1 => prepare_proxy_copies_a_plane_that_faces_the_displacement(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_blend_proxy_result() {
    Diff::new(entry!(
        0x00ca_cc50,
        world_queries::blend_proxy_result(Ptr<HkpCharacterProxy>, Ptr, Ptr, Ptr, Ptr) -> f32
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_proxy_blends_the_result_toward_the_start(e))
    .run()
    .assert_same();
}

#[test]
fn world_do_thread_setup() {
    Diff::new(entry!(0x00c8_0130, world_queries::do_thread_setup(Ptr)))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_thread_setup_builds_the_router_once(e, 0),
            1 => prepare_thread_setup_builds_the_router_once(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_flush_entity_removals() {
    Diff::new(entry!(
        0x00c6_79a0,
        world_queries::flush_entity_removals(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_entity_removal_flush_clears_flag_five_releases_and_empties(e, 0),
        1 => prepare_entity_removal_flush_clears_flag_five_releases_and_empties(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_remove_action() {
    Diff::new(entry!(
        0x00c6_9580,
        world_queries::remove_action(Ptr<BhkWorld>, Ptr) -> bool
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_action_updates_the_list_then_queues_or_removes(e, 0),
        1 => prepare_remove_action_updates_the_list_then_queues_or_removes(e, 1),
        2 => prepare_remove_action_updates_the_list_then_queues_or_removes(e, 2),
        3 => prepare_remove_action_updates_the_list_then_queues_or_removes(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_flush_constraint_removals() {
    Diff::new(entry!(
        0x00c6_7df0,
        world_queries::flush_constraint_removals(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_constraint_removal_flush_removes_only_constraints_with_a_world(e))
    .run()
    .assert_same();
}

#[test]
fn world_bs_simple_list_ni_pointer_bhk_action_remove() {
    Diff::new(entry!(
        0x00c6_8f50,
        world_queries::bs_simple_list_ni_pointer_bhk_action_remove(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_list_remove_handles_head_middle_and_missing_items(e, 0),
        1 => prepare_list_remove_handles_head_middle_and_missing_items(e, 1),
        2 => prepare_list_remove_handles_head_middle_and_missing_items(e, 2),
        3 => prepare_list_remove_handles_head_middle_and_missing_items(e, 3),
        4 => prepare_list_remove_handles_head_middle_and_missing_items(e, 4),
        5 => prepare_list_remove_handles_head_middle_and_missing_items(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_flush_phantom_removals() {
    Diff::new(entry!(
        0x00c6_7bc0,
        world_queries::flush_phantom_removals(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00c9_5800])
    .setup(|e, _| prepare_phantom_removal_flush_clears_flag_five(e))
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_remove_batched_entities_partial() {
    Diff::new(entry!(
        0x00c6_7aa0,
        world_queries::bhk_world_remove_batched_entities_partial(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_partial_entity_removal_takes_the_last_entries_up_to_the_limit(e, 0),
        1 => prepare_partial_entity_removal_takes_the_last_entries_up_to_the_limit(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_add_ov3() {
    Diff::new(entry!(
        0x00c6_b3c0,
        world_queries::bhk_world_add_ov3(Ptr<BhkWorld>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_ov3_adds_an_action_and_registers_its_object(e, 0),
        1 => prepare_add_ov3_adds_an_action_and_registers_its_object(e, 1),
        2 => prepare_add_ov3_adds_an_action_and_registers_its_object(e, 2),
        3 => prepare_add_ov3_queues_actions_when_batching(e, 0),
        4 => prepare_add_ov3_queues_actions_when_batching(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_shift_broad_phase() {
    Diff::new(entry!(
        0x00c6_6c00,
        world_queries::bhk_world_shift_broad_phase(Ptr<BhkWorld>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[0x00c9_6a20])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_broad_phase_shift_updates_origin_from_the_shifted_delta(e, 0),
        1 => prepare_broad_phase_shift_updates_origin_from_the_shifted_delta(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_destroy_proxy() {
    Diff::new(entry!(
        0x00ca_db00,
        world_queries::destroy_proxy(Ptr<HkpCharacterProxy>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00c9_c670])
    .setup(|e, _| prepare_proxy_destroys_the_proxy(e))
    .goes_by_address(&[0x00d0_7c10])
    .run()
    .assert_same();
}

#[test]
fn world_flush_constraint_additions() {
    Diff::new(entry!(
        0x00c6_7850,
        world_queries::flush_constraint_additions(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_constraint_batch_waits_for_entities_and_checks_islands(e, 0),
        1 => prepare_add_constraint_batch_waits_for_entities_and_checks_islands(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_util_functions_damp_bodies_velocity() {
    Diff::new(entry!(
        0x00c8_03a0,
        world_queries::bhk_util_functions_damp_bodies_velocity(Ptr, f32)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_damping_scales_the_velocities_of_every_body(e),
        1 => prepare_damping_keeps_nan_payloads_and_handles_a_missing_body(e, 0),
        2 => prepare_damping_keeps_nan_payloads_and_handles_a_missing_body(e, 1),
        3 => prepare_damping_keeps_nan_payloads_and_handles_a_missing_body(e, 2),
        4 => prepare_damping_keeps_nan_payloads_and_handles_a_missing_body(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_copy_proxy_info() {
    Diff::new(entry!(
        0x00ca_c9a0,
        world_queries::copy_proxy_info(Ptr<HkpCharacterProxy>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_fills_the_cinfo_from_the_proxy(e, 0),
        1 => prepare_proxy_fills_the_cinfo_from_the_proxy(e, 1),
        2 => prepare_proxy_fills_the_cinfo_from_the_proxy(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_collision_agent_update_shape_transform() {
    Diff::new(entry!(
        0x00c6_7320,
        world_queries::bhk_collision_agent_update_shape_transform(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_shape_transform_early_return_when_no_shape_owner_exists(e),
        1 => prepare_shape_transform_scales_offset_and_calls_shape_get_then_set_in_order(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_get_viewer_strings() {
    Diff::new(entry!(
        0x00c6_9240,
        world_queries::bhk_world_get_viewer_strings(Ptr<BhkWorld>, Ptr)
    ))
    .goes_by_address(&[0x00c8_78c0])
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_viewer_strings_append_the_flags_and_counters_in_order(e))
    .goes_by_address(&[0x00a7_d330, 0x00a7_d370, 0x00a7_d510])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn world_measure_contact_separation() {
    Diff::new(entry!(
        0x00ca_fd90,
        world_queries::measure_contact_separation(Ptr<HkpCharacterProxy>, Ptr, Ptr) -> f32
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_measures_how_far_apart_two_contacts_are(e, 0),
        1 => prepare_proxy_measures_how_far_apart_two_contacts_are(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ca_0c40])
    .run()
    .assert_same();
}

#[test]
fn world_visit_filter_chain() {
    Diff::new(entry!(0x00c7_fb50, world_queries::visit_filter_chain(Ptr) -> u32))
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(e, 0),
            1 => prepare_chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(e, 1),
            2 => prepare_chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(e, 2),
            3 => prepare_chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(e, 3),
            4 => prepare_chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(e, 4),
            5 => prepare_chain_walk_stops_at_an_all_eleven_object_and_follows_the_ends(e, 5),
            6 => prepare_chain_walk_skips_kind_twelve_entries_whose_flag_is_set(e, 0),
            7 => prepare_chain_walk_skips_kind_twelve_entries_whose_flag_is_set(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_flush_phantom_additions() {
    Diff::new(entry!(
        0x00c6_76e0,
        world_queries::flush_phantom_additions(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_phantom_batch_clears_pending_bits_and_resets_properties(e),
        1 => prepare_add_phantom_batch_clamps_the_count_even_without_a_world(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_collision_agent_update() {
    Diff::new(entry!(
        0x00c6_6ff0,
        world_queries::bhk_collision_agent_update(Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collision_agent_empty_branch_clears_filter_active_bit_and_counts_contact(e),
        1 => prepare_collision_agent_applies_world_flags_then_forwards_contact_and_activation(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_add() {
    Diff::new(entry!(
        0x00c6_b0a0,
        world_queries::bhk_world_add(Ptr<BhkWorld>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_puts_an_entity_straight_into_the_world(e, 0),
        1 => prepare_add_puts_an_entity_straight_into_the_world(e, 1),
        2 => prepare_add_puts_an_entity_straight_into_the_world(e, 2),
        3 => prepare_add_puts_an_entity_straight_into_the_world(e, 3),
        4 => prepare_add_puts_an_entity_straight_into_the_world(e, 4),
        5 => prepare_add_puts_an_entity_straight_into_the_world(e, 5),
        6 => prepare_add_queues_entities_when_batching_and_flushes_a_full_batch(e, 0),
        7 => prepare_add_queues_entities_when_batching_and_flushes_a_full_batch(e, 1),
        8 => prepare_add_handles_phantoms_directly_and_in_batches(e, 0),
        9 => prepare_add_handles_phantoms_directly_and_in_batches(e, 1),
        10 => prepare_add_handles_phantoms_directly_and_in_batches(e, 2),
        11 => prepare_add_handles_phantoms_directly_and_in_batches(e, 3),
        12 => prepare_add_flushes_before_queueing_a_phantom_into_a_full_batch(e, 0),
        13 => prepare_add_flushes_before_queueing_a_phantom_into_a_full_batch(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_deactivate_all_islands() {
    Diff::new(entry!(
        0x00c6_a870,
        world_queries::bhk_world_deactivate_all_islands(Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_deactivate_all_islands_marks_only_the_still_islands(e, 0),
        1 => prepare_deactivate_all_islands_marks_only_the_still_islands(e, 1),
        2 => prepare_deactivate_all_islands_with_no_islands_allocates_nothing(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cb_5420, 0x00cb_55d0])
    .run()
    .assert_same();
}

#[test]
fn world_create_world() {
    Diff::new(entry!(
        0x00c6_9010,
        world_queries::create_world(Ptr<BhkWorld>, Ptr) -> Ptr<BhkWorld>
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_constructor_initialises_fields_and_arrays(e),
        1 => prepare_world_constructor_keeps_a_smaller_tau_ratio_and_a_null_cinfo(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_flush_action_additions() {
    Diff::new(entry!(
        0x00c6_aac0,
        world_queries::flush_action_additions(Ptr<BhkWorld>)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_action_batch_flush_adds_actions_whose_entities_are_in_this_world(e),
        1 => prepare_action_batch_flush_clamps_and_skips_without_a_world(e, 0),
        2 => prepare_action_batch_flush_clamps_and_skips_without_a_world(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_hkp_character_proxy_extract_surface_constraint_info() {
    Diff::new(entry!(
        0x00ca_cd60,
        world_queries::hkp_character_proxy_extract_surface_constraint_info(
            Ptr<HkpCharacterProxy>,
            Ptr,
            Ptr,
            f32,
        )
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_extracts_the_surface_constraint_info(e, 0),
        1 => prepare_proxy_extracts_the_surface_constraint_info(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ca_0c40])
    .run()
    .assert_same();
}

#[test]
fn world_hkp_character_proxy_linear_cast() {
    Diff::new(entry!(
        0x00ca_caa0,
        world_queries::hkp_character_proxy_linear_cast(Ptr<HkpCharacterProxy>, bool, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_proxy_linear_cast_goes_to_the_world_or_to_the_agents(e, 0),
        1 => prepare_proxy_linear_cast_goes_to_the_world_or_to_the_agents(e, 1),
        2 => prepare_proxy_linear_cast_goes_to_the_world_or_to_the_agents(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_set_visual_debugger() {
    Diff::new(entry!(
        0x00c6_a640,
        world_queries::bhk_world_set_visual_debugger(Ptr<BhkWorld>, u8)
    ))
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_visual_debugger_creates_and_releases_the_debugger(e, 0),
        1 => prepare_set_visual_debugger_creates_and_releases_the_debugger(e, 1),
        2 => prepare_set_visual_debugger_creates_and_releases_the_debugger(e, 2),
        3 => prepare_set_visual_debugger_creates_and_releases_the_debugger(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[
        PHYSICS_REGISTER_PROCESSES,
        PHYSICS_CONTEXT_ADD_WORLD,
        VISUAL_DEBUGGER_CREATE,
        VISUAL_DEBUGGER_SERVE,
    ])
    .run()
    .assert_same();
}

#[test]
fn world_destroy_world() {
    Diff::new(entry!(
        0x00c6_aca0,
        world_queries::destroy_world(Ptr<BhkWorld>)
    ))
    .goes_by_address(&[0x00c8_77b0])
    .goes_by_address(WORLD_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destructor_body_tears_the_world_down_in_order(e),
        1 => prepare_destructor_body_does_not_free_borrowed_buffers(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_flush_entity_additions() {
    Diff::new(entry!(
        0x00c6_74d0,
        world_queries::flush_entity_additions(Ptr, Ptr, u32)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .goes_by_address(&[0x00c9_4bd0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_entity_batch_updates_owners_removes_ownerless_and_splits_once(e),
        1 => prepare_add_entity_batch_leaves_quiet_owners_asleep_and_needs_a_world(e, 0),
        2 => prepare_add_entity_batch_leaves_quiet_owners_asleep_and_needs_a_world(e, 1),
        3 => prepare_add_entity_batch_leaves_quiet_owners_asleep_and_needs_a_world(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cb_6e70])
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_pick_object() {
    Diff::new(entry!(
        0x00c6_96d0,
        world_queries::bhk_world_pick_object(Ptr<BhkWorld>, Ptr) -> bool
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_pick_object_skips_the_cast_when_the_limit_is_below_the_world_float(e, 0),
        1 => prepare_pick_object_skips_the_cast_when_the_limit_is_below_the_world_float(e, 1),
        2 => prepare_pick_object_skips_the_cast_when_the_limit_is_below_the_world_float(e, 2),
        3 => prepare_pick_object_skips_the_cast_when_the_limit_is_below_the_world_float(e, 3),
        4 => prepare_pick_object_casts_into_the_output_and_copies_the_best_hit(e, 0),
        5 => prepare_pick_object_casts_into_the_output_and_copies_the_best_hit(e, 1),
        6 => prepare_pick_object_uses_the_filtered_caster_when_a_filter_is_set(e),
        7 => prepare_pick_object_casts_into_the_input_and_copies_its_hit(e, 0),
        8 => prepare_pick_object_casts_into_the_input_and_copies_its_hit(e, 1),
        9 => prepare_pick_object_falls_back_to_the_second_cast_overload(e, 0),
        10 => prepare_pick_object_falls_back_to_the_second_cast_overload(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_init_system() {
    Diff::new(entry!(0x00c6_8230, world_queries::bhk_world_init_system()))
        .goes_by_address(&[0x00cb_bb10])
        .goes_by_address(WORLD_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_init_system_builds_the_havok_system_once(e, 0),
            1 => prepare_init_system_builds_the_havok_system_once(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cd_0a60, 0x00a6_4900])
        .run()
        .assert_same();
}

#[test]
fn world_bhk_util_functions_create_tree() {
    Diff::new(entry!(0x00c8_1380, world_queries::bhk_util_functions_create_tree(f32, f32) -> u32))
        .goes_by_address(WORLD_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_tree_building_describes_a_capsule_and_wraps_it_in_a_rigid_body(e),
            1 => prepare_tree_building_lengthens_a_short_shaft_and_keeps_nan_heights(e, 0),
            2 => prepare_tree_building_lengthens_a_short_shaft_and_keeps_nan_heights(e, 1),
            3 => prepare_tree_building_gives_up_without_a_capsule_block(e),
            4 => prepare_tree_building_keeps_an_array_with_a_negative_capacity_word(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn world_initialize_proxy() {
    Diff::new(entry!(
        0x00ca_d500,
        world_queries::initialize_proxy(Ptr<HkpCharacterProxy>, Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00c9_c670])
    .setup(|e, _| prepare_proxy_sets_the_proxy_up_from_the_cinfo(e))
    .goes_by_address(&[0x00d0_7c10])
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_update() {
    Diff::new(entry!(
        0x00c6_ae70,
        world_queries::bhk_world_update(Ptr<BhkWorld>) -> bool
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_steps_a_single_threaded_world(e),
        1 => prepare_update_steps_a_multithreaded_world_through_the_system(e),
        2 => prepare_update_skips_the_hooks_when_the_world_is_busy(e),
        3 => prepare_update_does_not_step_a_disabled_world_or_a_zero_length_step(e, 0),
        4 => prepare_update_does_not_step_a_disabled_world_or_a_zero_length_step(e, 1),
        5 => prepare_update_flushes_an_entity_tail_once_and_runs_a_scheduled_debugger(e, 0),
        6 => prepare_update_flushes_an_entity_tail_once_and_runs_a_scheduled_debugger(e, 1),
        7 => prepare_update_flushes_an_entity_tail_once_and_runs_a_scheduled_debugger(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c6_a540])
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_scale_solver_info() {
    Diff::new(entry!(
        0x00c6_6a00,
        world_queries::bhk_world_scale_solver_info(Ptr)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| {
        match c.word(0){0=>prepare_scale_solver_info_mode_two_passes_the_scale_on(e),
1=>prepare_scale_solver_info_uses_mode_one_and_writes_solver_fields(e),
2=>prepare_scale_solver_info_mode_two_keeps_the_count_when_the_maximum_is_not_above_it_variant_0(e),
3=>prepare_scale_solver_info_mode_two_keeps_the_count_when_the_maximum_is_not_above_it_variant_1(e),
_=>unreachable!(),
}
    })
    .goes_by_address(&[0x00cb_fef0])
    .run()
    .assert_same();
}

#[test]
fn world_bhk_world_accumulate_step() {
    Diff::new(entry!(
        0x00c6_6760,
        world_queries::bhk_world_accumulate_step(u32, u8, u8)
    ))
    .goes_by_address(WORLD_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_step_accumulator_handles_negative_and_manual_modes(e, 0),
        1 => prepare_step_accumulator_handles_negative_and_manual_modes(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
