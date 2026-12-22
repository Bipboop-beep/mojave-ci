use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::shape_resources;
use shape_resources::BhkLiquidAction;
use shape_resources::{BhkNiCollisionObject, BhkNiTriStripsShape, BhkPackedNiTriStripsShape};
use std::{cell::RefCell, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACTION_RTTI: u32 = 0x0126_8420;
const ACTIVATE: u32 = 0x00c9_c1d0;
const ADD_PROPERTY: u32 = 0x00cd_2be0;
const ARRAY_ALLOCATE: u32 = 0x00aa_1070;
const ARRAY_CLEAR: u32 = 0x00ca_4b20;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const ARRAY_SET_AT: u32 = 0x00ca_49a0;
const ARRAY_SET_SIZE: u32 = 0x00ca_47f0;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const BASE_ADD_VIEWER_STRINGS: u32 = 0x00a8_1160;
const BASE_DESTRUCT: u32 = 0x00cd_2de0;
const CINFO_FLOAT: u32 = 0x010c_72c0;
const CINFO_VECTOR_CONSTANT: u32 = 0x0101_2068;
const CLAMP_HIGH_DOUBLE: u32 = 0x0101_2070;
const CLAMP_LOW_DOUBLE: u32 = 0x0101_1598;
const CLASS_RTTI: u32 = 0x0126_82dc;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
const COLLISION_BASE_COPY_MEMBERS: u32 = 0x00aa_1000;
const COLLISION_BASE_LOAD_BINARY: u32 = 0x00a8_0fd0;
const COLLISION_BASE_SAVE_BINARY: u32 = 0x00a8_1040;
const COLLISION_CLASS_RTTI: u32 = 0x0126_7b70;
const COLLISION_EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const COLLISION_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const COLLISION_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const COLLISION_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const COLLISION_NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const COLLISION_OBJECT_COUNT: u32 = 0x0126_7b60;
const COLLISION_OPERATOR_NEW: u32 = 0x00aa_13e0;
const COLLISION_SET_NAME: u32 = 0x00a5_b950;
const COLLISION_STRINGS_GROW: u32 = 0x0096_ad30;
const COLLISION_STRINGS_SET_AT: u32 = 0x0096_ae90;
const COLLISION_STRING_BLOCK: u32 = 0x7800_0000;
const COLLISION_STRING_HANDLE: u32 = COLLISION_STRING_BLOCK + 8;
const COLLISION_THREAD_CONTEXT: u32 = 0x2b4;
const CONTACT_COUNT: u32 = 0x00c9_c380;
const CONTACT_GET: u32 = 0x00c9_c390;
const COPY_CINFO: u32 = 0x00cc_bce0;
const COPY_POINT: u32 = 0x0045_8620;
const COUNT_BASE_A: u32 = 0x0126_80f8;
const COUNT_BASE_B: u32 = 0x0126_86d0;
const COUNT_LIQUID_ACTION: u32 = 0x0126_841c;
const COUNT_SHAPE: u32 = 0x0126_8678;
const DATA_BASE_CONSTRUCT: u32 = 0x00a5_d3a0;
const DELETE: u32 = 0x7000_0004;
const DELETE_SLOT: u32 = 0x0900_1100;
const DISPLAY_SCALE: u32 = 0x011b_1864;
const EMPTY_LOCK: u32 = 0x00a2_9680;
const EXTENDED_MEMCPY: u32 = 0x00ec_44d0;
const EXTENDED_MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const EXTENDED_SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const FACTOR_FLOAT_MOVING: u32 = 0x011b_2184;
const FACTOR_FLOAT_RESTING: u32 = 0x011b_2180;
const FAKE_READER: u32 = 0x0900_0e08;
const FAKE_WRITER: u32 = 0x0900_0e0c;
const FIXED_STRING_CONSTRUCTOR: u32 = 0x0043_8170;
const FORCE_SCALE: u32 = 0x0126_8428;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FREE_TARGET: u32 = 0x0900_0010;
const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const GET_PROPERTY: u32 = 0x00c8_5ef0;
const GRAVITY_FLAG: u32 = 0x0126_842c;
const GRAVITY_SCALE_A: u32 = 0x011b_218c;
const GRAVITY_SCALE_B: u32 = 0x011b_217c;
const HALF_FLOAT: u32 = 0x0101_6248;
const HAVOK_COPY_CINFO: u32 = 0x00ca_3b20;
const HK_SHAPE_CONSTRUCT: u32 = 0x00d5_69c0;
const HK_SHAPE_FLOAT: u32 = 0x011b_153c;
const HK_SHAPE_SET_VECTOR: u32 = 0x00d5_54c0;
const INDEX_ARRAY_SET_SIZE: u32 = 0x00a5_b790;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const LIQUID_POOL_FREE: u32 = 0x00aa_4060;
const LIST_CLEAR: u32 = 0x00b4_df30;
const LIST_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const LIST_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const LIST_SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const LIST_SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
const LOGGER: u32 = 0x0126_8360;
const MAP_REMOVE_AT: u32 = 0x00e9_1fd0;
const MAP_SET_AT: u32 = 0x00b5_7ea0;
const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
const MESH_SHAPE_CONSTRUCT: u32 = 0x00ca_4bc0;
const MESH_SHAPE_COPY_SCALE: u32 = 0x00ca_4d20;
const MOPP_CONSTRUCT: u32 = 0x00cc_a4e0;
const NAME_GLOBAL: u32 = 0x0126_81a8;
const NEGATIVE_HALF_FLOAT: u32 = 0x0102_295c;
const NEIGHBOR_RANGE_SCALE: u32 = 0x011b_2178;
const NEIGHBOR_VELOCITY_SCALE: u32 = 0x011b_2188;
const NI_AV_OBJECT_GET_OBJECT_BY_NAME: u32 = 0x00a5_9e20;
const NI_AV_OBJECT_PREPARE_UPDATE: u32 = 0x00a6_8bf0;
const NI_AV_OBJECT_UPDATE: u32 = 0x00a5_9c60;
const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const NI_NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const NI_POINTER_ASSIGN: u32 = 0x00a5_f860;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const NI_TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1cc0;
const NI_TRI_STRIPS_RTTI: u32 = 0x011f_4a70;
const OBJECT_COUNT: u32 = 0x0126_82d8;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OSTREAM_CONSTRUCT: u32 = 0x00cc_0500;
const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
const OSTREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
const POINTER_WRAPPER_DESTRUCT: u32 = 0x00ca_5620;
const POINT_EQUAL: u32 = 0x0043_90c0;
const POINT_FROM_VECTOR: u32 = 0x004a_3970;
const PREPARE_DEBUG_GEOMETRY: u32 = 0x00c8_11f0;
const REMOVE_PROPERTY: u32 = 0x00cd_2a50;
const ROTATION_EPSILON: u32 = 0x0101_7d00;
const ROUTER_CELL: u32 = 0x0900_0f00;
const SCOPE: u32 = 0x2b4;
const SCOPE_WORD: u32 = 0x2b4;
const SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
const SET_DATA: u32 = 0x00a6_6b30;
const SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;
const SET_TRIANGLES: u32 = 0x00a7_b700;
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
const SHAPE_COUNT: u32 = 0x0126_86d0;
const SHAPE_RTTI: u32 = 0x0126_867c;
const SLOT_A: u32 = 0x0900_1000;
const SLOT_B: u32 = 0x0900_1004;
const SLOT_C: u32 = 0x0900_1008;
// The sub-part record 00ccc080 builds at esp+0x44 and passes to slot 0x34; its last field is at +0x50.
const MESH_PART_RECORD_SIZE: u32 = 0x54;
const SPEED_FACTOR_DOUBLE: u32 = 0x0101_a6b0;
const STATIC_ACCESSOR: u32 = 0x0065_3290;
const STICK_DECAY_DOUBLE: u32 = 0x0106_b9e8;
const STICK_DIRECTION: u32 = 0x011a_9484;
const STREAM_FINISH_BINARY: u32 = 0x00a6_45b0;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const STREAM_SAVE_ARRAY: u32 = 0x00cf_0e90;
const STRING_BLOCK: u32 = 0x7800_0000;
const STRING_HANDLE: u32 = STRING_BLOCK + 8;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRIPS_CLASS_RTTI: u32 = 0x0126_82e8;
const STRIPS_HAVOK_RELEASE: u32 = 0x00c9_05b0;
const STRIPS_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const STRIPS_MEMORY_ROUTER: u32 = 0x00c8_5750;
const STRIPS_NI_GET_VIEWER_STRING_MATERIAL: u32 = 0x00a7_d4d0;
const STRIPS_NI_GET_VIEWER_STRING_NUMBER: u32 = 0x00a7_d510;
const STRIPS_OBJECT_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
const STRIPS_OPERATOR_DELETE: u32 = 0x00aa_10f0;
const STRIPS_PART_ADD_VIEWER_STRINGS: u32 = 0x00c8_49b0;
const STRIPS_SERIALIZABLE_COUNT: u32 = 0x0126_80f8;
const STRIPS_SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
const STRIPS_SHAPE_COUNT: u32 = 0x0126_86d0;
const STRIPS_SHAPE_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
const STRIPS_SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;
const STRIPS_SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
const STRIPS_SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
const STRIPS_STRING_BLOCK: u32 = 0x7800_0000;
const STRIPS_STRING_HANDLE: u32 = STRIPS_STRING_BLOCK + 8;
const SUBPART_LOAD: u32 = 0x00cc_c440;
const SUB_FIRST_KEY: u32 = 0x0900_0108;
const SUB_NEXT_KEY: u32 = 0x0900_010c;
const SUB_WORD: u32 = 0x0900_0110;
const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
const TRANSLATION_EPSILON: u32 = 0x0101_3ea4;
const TRIANGLES: [(u16, u16, u16); 3] = [(0, 1, 2), (1, 2, 3), (4, 5, 6)];
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const TRI_SHAPE_DATA_CONSTRUCT: u32 = 0x00a7_b690;
const UNARY_COPY_CINFO: u32 = 0x00c8_67d0;
const UNARY_DESTRUCT: u32 = 0x00c8_6720;
const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
const UNARY_LOAD_BINARY: u32 = 0x00c8_6790;
const UNARY_SAVE_BINARY: u32 = 0x00c8_68b0;
const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
const UNIT_SCALE: u32 = 0x0101_2068;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const WARNING_DEFAULT_NAME: u32 = 0x010b_dd3c;
const WARNING_END: u32 = 0x010c_7878;
const WARNING_FILE: u32 = 0x010c_784c;
const WARNING_MIDDLE: u32 = 0x010c_7854;
const WRAPPER_RELEASE_DELETE: u32 = 0x0900_0204;
const X87_EXP: u32 = 0x00ec_ae6c;
const SHAPE_CALLS: &[u32] = &[
    0x0040_6d00,
    0x0043_8170,
    0x0043_9410,
    0x0045_7910,
    0x0045_8620,
    0x0045_cec0,
    0x004a_3970,
    0x0056_16d0,
    0x0065_3290,
    0x0096_ae90,
    0x00a2_9680,
    0x00a5_3c30,
    0x00a5_9c60,
    0x00a5_9e20,
    0x00a5_a040,
    0x00a5_b790,
    0x00a5_ecb0,
    0x00a5_f860,
    0x00a6_6b30,
    0x00a6_8bf0,
    0x00aa_0ad0,
    0x00aa_1000,
    0x00aa_1070,
    0x00aa_13e0,
    0x00c6_b980,
    0x00c6_bd00,
    0x00c6_c110,
    0x00c6_c210,
    0x00c8_49b0,
    0x00c8_4cc0,
    0x00c8_4dc0,
    0x00c8_4df0,
    0x00c8_4e20,
    0x00c8_5750,
    0x00c8_5ef0,
    0x00c8_6720,
    0x00c8_6790,
    0x00c8_67d0,
    0x00c8_68b0,
    0x00c8_6b80,
    0x00c8_76a0,
    0x00c9_08c0,
    0x00c9_0940,
    0x00c9_c1d0,
    0x00c9_c380,
    0x00c9_c390,
    0x00ca_49a0,
    0x00ca_4d20,
    0x00ca_5310,
    0x00ca_5360,
    0x00ca_5580,
    0x00ca_5620,
    0x00ca_6620,
    0x00ca_7310,
    0x00ca_73c0,
    0x00cb_0c10,
    0x00cb_c7b0,
    0x00cb_c8f0,
    0x00cb_cbd0,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cc_0500,
    0x00cc_a4e0,
    0x00cc_baa0,
    0x00cc_bce0,
    0x00cc_c440,
    0x00cd_2a50,
    0x00cd_2be0,
    0x00cd_2de0,
    0x00cf_0930,
    0x00ec_44d0,
    0x00ec_6040,
    0x00ec_ae6c,
    0x00ed_2795,
    0x00ed_2808,
];

type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Chunks = Rc<RefCell<Vec<Vec<u8>>>>;
type SlotLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type StripsWords = Vec<u32>;
type Transfers = Rc<RefCell<Vec<(u32, u32, u32)>>>;

type WrapperSeen = Rc<RefCell<Vec<u32>>>;
struct TestStream {
    stream: u32,
}
struct Scene {
    log: Calls,
    this: u32,
    holder: u32,
    body: u32,
}
fn strips_calls_to(e: &Engine, addr: u32) -> Vec<StripsWords> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|c| c.0 == addr)
        .map(|c| c.1.clone())
        .collect()
}

fn strips_havok_with_parts(e: &mut Engine, parts: &[(u32, u32)]) -> u32 {
    let havok = e.mem.alloc(0xb0);
    let array = e.mem.alloc(8 * parts.len() as u32 + 8);
    for (index, (data, word)) in parts.iter().enumerate() {
        e.mem.set_u32(array + 8 * index as u32, *data);
        e.mem.set_u32(array + 8 * index as u32 + 4, *word);
    }
    e.mem.set_u32(havok + 0x98, array);
    e.mem.set_u32(havok + 0xa0, parts.len() as u32);
    havok
}

fn collision_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn strings_fixture(e: &mut Engine, capacity: u16) -> u32 {
    let strings = e.mem.alloc(0x10);
    let data = e.mem.alloc(4 * u32::from(capacity) + 4);
    e.mem.set_u32(strings + 4, data);
    e.mem.set_u16(strings + 8, capacity);
    e.mem.set_u16(strings + 0xe, 4);
    strings
}

fn strips_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn scene(e: &mut Engine, body_velocity: [f32; 3]) -> Scene {
    liquid_engine(e);
    let log: Calls = Rc::default();
    e.set_global(HALF_FLOAT, 0.5f32);
    e.set_global(NEGATIVE_HALF_FLOAT, -0.5f32);
    e.set_global(CLAMP_HIGH_DOUBLE, 1.0f64);
    e.set_global(CLAMP_LOW_DOUBLE, -0.5f64);
    e.set_global(SPEED_FACTOR_DOUBLE, -1.0f64);
    e.set_global(STICK_DECAY_DOUBLE, 0.9f64);
    e.set_global(FACTOR_FLOAT_MOVING, 1.0f32);
    e.set_global(FACTOR_FLOAT_RESTING, 0.5f32);
    e.set_global(GRAVITY_SCALE_A, 2.0f32);
    e.set_global(GRAVITY_SCALE_B, 3.0f32);
    e.set_global(NEIGHBOR_VELOCITY_SCALE, 2.0f32);
    e.set_global(NEIGHBOR_RANGE_SCALE, 0.5f32);
    e.set_global(FORCE_SCALE, 2.0f32);
    e.set_global(STICK_DIRECTION + 8, 1.0f32);
    let holder = holder_with_vector(e, 0x0900_00d4, [0.0, 0.0, 0.0]);
    let this = action_for(e, holder);
    let body = e.mem.alloc(0x200);
    e.mem.set_u32(holder + 8, body);
    for (lane, value) in body_velocity.into_iter().enumerate() {
        e.mem.set_f32(body + 0x1b0 + 4 * lane as u32, value);
    }
    let property = e.mem.alloc(4);
    record(e, GET_PROPERTY, property, &log);
    record(e, CONTACT_COUNT, 0, &log);
    record(e, EMPTY_LOCK, 0, &log);
    record(e, ACTIVATE, 0, &log);
    record(e, CLONE_MAP_GET_AT, 0, &log);
    e.register_double(COPY_POINT, |e, a| {
        let bytes = e.mem.bytes(a[1], 12);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register_double(POINT_FROM_VECTOR, |e, a| {
        let bytes = e.mem.bytes(a[1], 12);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register_double(POINT_EQUAL, |e, a| {
        ret(u32::from((0..3).all(|lane| {
            e.mem.f32(a[0] + 4 * lane) == e.mem.f32(a[1] + 4 * lane)
        })))
    });
    e.register_double(X87_EXP, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        Ret {
            st0: value.exp(),
            ..Ret::default()
        }
    });
    e.register_double(UNITIZE_GET_LENGTH, |e, a| {
        let v: Vec<f32> = (0..3).map(|lane| e.mem.f32(a[0] + 4 * lane)).collect();
        let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(a[0] + 4 * lane as u32, value / length);
        }
        Ret {
            st0: f64::from(length),
            ..Ret::default()
        }
    });
    let velocity = Rc::new(RefCell::new(Vec::new()));
    let captured = Rc::clone(&velocity);
    e.register_double(SET_LINEAR_VELOCITY, move |e, a| {
        *captured.borrow_mut() = e.mem.bytes(a[1], 16);
        Ret::default()
    });
    Scene {
        log,
        this,
        holder,
        body,
    }
}

fn action_for(e: &mut Engine, holder: u32) -> u32 {
    let this = e.mem.alloc(0x40);
    let hk_object = e.mem.alloc(0x40);
    let world_object = e.mem.alloc(0x20);
    e.mem.set_u32(this + 8, hk_object);
    e.mem.set_u32(hk_object + 0x18, world_object);
    e.mem.set_u32(world_object + 0xc, holder);
    this
}

fn holder_with_vector(e: &mut Engine, slot_double: u32, vector: [f32; 3]) -> u32 {
    let holder = e.mem.alloc(0x20);
    let table = e.mem.alloc(0xe0);
    e.mem.set_u32(holder, table);
    e.mem.set_u32(table + 0xd4, slot_double);
    let block = e.mem.alloc(16);
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(block + 4 * lane as u32, value);
    }
    e.register_double(slot_double, move |_, _| ret(block));
    holder
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn liquid_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
}

fn collision_object(e: &mut Engine) -> Ptr<BhkNiCollisionObject> {
    e.new_object::<BhkNiCollisionObject>()
}

fn array_doubles(e: &mut Engine, log: &Calls) {
    let reserve_log = Rc::clone(log);
    e.register_double(ARRAY_RESERVE, move |e, a| {
        reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
        let buffer = e.mem.alloc(0x400);
        e.mem.set_u32(a[1], buffer);
        e.mem.set_u32(a[1] + 8, a[2]);
        Ret::default()
    });
    let more_log = Rc::clone(log);
    e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
        more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
        let buffer = e.mem.alloc(0x400);
        e.mem.set_u32(a[1], buffer);
        e.mem.set_u32(a[1] + 8, 0x40);
        Ret::default()
    });
}

fn conversion_doubles(e: &mut Engine) -> (WrapperSeen, Rc<RefCell<Vec<u32>>>) {
    noop(
        e,
        &[
            DATA_BASE_CONSTRUCT,
            VECTOR_CONSTRUCTOR_ITERATOR,
            POINTER_WRAPPER_DESTRUCT,
        ],
    );
    e.register_double(INDEX_ARRAY_SET_SIZE, |e, a| {
        let old = e.mem.u32(a[0] + 4);
        let size = u32::from(e.mem.u16(a[0] + 0xa));
        let block = e.mem.alloc(a[1] * 2 + 2);
        if old != 0 {
            let kept = e.mem.bytes(old, size * 2);
            e.mem.write(block, &kept);
        }
        e.mem.set_u32(a[0] + 4, block);
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        Ret::default()
    });
    e.register_double(EXTENDED_MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    let freed = Rc::new(RefCell::new(Vec::new()));
    let freed_log = freed.clone();
    e.register_double(STRIPS_OPERATOR_DELETE, move |_, a| {
        freed_log.borrow_mut().push(a[0]);
        Ret::default()
    });
    let seen = WrapperSeen::default();
    let seen_log = seen.clone();
    e.register_double(SLOT_A, move |e, a| {
        let wrapper = a[1];
        let mut kept = vec![e.mem.u32(wrapper + 4), e.mem.u32(wrapper + 8)];
        kept.extend((0..4).map(|i| e.mem.u32(wrapper + 0x10 + 4 * i)));
        *seen_log.borrow_mut() = kept;
        Ret::default()
    });
    (seen, freed)
}

fn noop(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| Ret::default());
    }
}

fn havok_with_parts(e: &mut Engine, parts: &[(u32, u32, u32)]) -> (u32, u32) {
    let havok = e.mem.alloc(0xb0);
    let data = e.mem.alloc(0x40);
    let table = e.mem.alloc(12 * parts.len() as u32 + 12);
    for (index, (word, vertices, material)) in parts.iter().enumerate() {
        let record = table + 12 * index as u32;
        e.mem.set_u32(record, *word);
        e.mem.set_u32(record + 4, *vertices);
        e.mem.set_u32(record + 8, *material);
    }
    e.mem.set_u16(data + 0x10, parts.len() as u16);
    e.mem.set_u32(data + 0x24, table);
    e.mem.set_u32(havok + 0x84, data);
    (havok, data)
}

fn mesh_engine(e: &mut Engine) {
    e.call_log = Some(vec![]);
    interlocked_doubles(e);
    allocator_doubles(e);
    viewer_doubles(e);
    for counter in [COUNT_BASE_A, COUNT_BASE_B, COUNT_SHAPE] {
        e.map(counter, 4);
    }
}

fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
    let stream = strips_object_with_slots(e, 0x260, &[(0x30, 0x7000_0030)]);
    let io = e.mem.alloc(0x20);
    e.mem.set_u32(stream + 4, version);
    e.mem.set_u32(stream + 0x24c, io);
    e.mem.set_u32(stream + 0x250, io);
    e.mem.set_u32(io + 4, 10);
    e.mem.set_u32(io + 8, read);
    e.mem.set_u32(io + 0xc, write);
    (stream, io)
}

fn strips_object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}

fn install_string_array_doubles(e: &mut Engine) {
    e.register_double(COLLISION_STRINGS_GROW, |_, _| ret(0));
    e.register_double(COLLISION_STRINGS_SET_AT, |e, a| {
        let text = e.mem.u32(a[2]);
        let data = e.mem.u32(a[0] + 4);
        e.mem.set_u32(data + 4 * a[1], text);
        e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
        let count = e.mem.u16(a[0] + 0xc);
        e.mem.set_u16(a[0] + 0xc, count + u16::from(text != 0));
        ret(0)
    });
}

fn ushort_array(e: &mut Engine, capacity: u16, elements: &[u16]) -> u32 {
    let array = e.mem.alloc(0x10);
    let data = e.mem.alloc(2 * u32::from(capacity) + 2);
    for (index, element) in elements.iter().enumerate() {
        e.mem.set_u16(data + 2 * index as u32, *element);
    }
    e.mem.set_u32(array + 4, data);
    e.mem.set_u16(array + 8, capacity);
    e.mem.set_u16(array + 0xa, elements.len() as u16);
    let count = elements.iter().filter(|element| **element != 0).count();
    e.mem.set_u16(array + 0xc, count as u16);
    e.mem.set_u16(array + 0xe, 1);
    array
}

fn strips_strings_fixture(e: &mut Engine, capacity: u16) -> u32 {
    let strings = e.mem.alloc(0x10);
    let data = e.mem.alloc(4 * u32::from(capacity) + 4);
    e.mem.set_u32(strings + 4, data);
    e.mem.set_u16(strings + 8, capacity);
    e.mem.set_u16(strings + 0xe, 4);
    strings
}

fn install_display_doubles(e: &mut Engine) {
    e.register_double(COLLISION_OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, |e, a| {
        ret(e.mem.alloc(a[1]))
    });
    e.register_double(TRI_SHAPE_DATA_CONSTRUCT, |_, a| ret(a[0]));
    e.register_double(TRI_SHAPE_CONSTRUCT, |_, a| ret(a[0]));
    e.register_double(MATERIAL_PROPERTY_CONSTRUCT, |_, a| ret(a[0]));
    e.register_double(SET_DATA, |_, _| ret(0));
    e.register_double(SET_TRIANGLES, |_, _| ret(0));
    e.register_double(COLLISION_FIXED_STRING_CREATE, |_, _| ret(STRING_HANDLE));
    e.register_double(COLLISION_SET_NAME, |_, _| ret(0));
    e.register_double(ATTACH_PROPERTY, |_, _| ret(0));
    e.register_double(0x7000_00dc, |_, _| ret(0));
}

fn strips_data(e: &mut Engine, material: u16, extra: u16) -> u32 {
    let data = e.mem.alloc(0x20);
    e.mem.set_u16(data + 0xc, (material << 6) | extra);
    data
}

fn cinfo_fixture(e: &mut Engine) -> u32 {
    let cinfo = e.mem.alloc(0x40);
    e.mem.set_u32(cinfo + 0x1c, 1);
    cinfo
}

fn install_resize_doubles(e: &mut Engine) {
    e.register_double(ARRAY_ALLOCATE, |e, a| {
        let block = e.mem.alloc(a[0]);
        for offset in (0..a[0]).step_by(2) {
            e.mem.set_u16(block + offset, 0xffff);
        }
        ret(block)
    });
    e.register_double(STRIPS_OPERATOR_DELETE, |_, _| ret(0));
}

fn strips_shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkNiTriStripsShape> {
    Ptr::new(strips_object_with_slots(e, 0x14, slots))
}

fn test_stream(e: &mut Engine, input: Vec<Vec<u8>>) -> TestStream {
    let stream = e.mem.alloc(0x260);
    let reader = e.mem.alloc(0x20);
    let writer = e.mem.alloc(0x20);
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(stream, vtable);
    e.mem.set_u32(stream + 0x24c, reader);
    e.mem.set_u32(stream + 0x250, writer);
    e.mem.set_u32(reader + 8, FAKE_READER);
    e.mem.set_u32(writer + 0xc, FAKE_WRITER);
    let input: Chunks = Rc::new(RefCell::new(input));
    let written = Chunks::default();
    let transfers = Transfers::default();
    let (reader_log, reader_input) = (transfers.clone(), input);
    e.register_double(FAKE_READER, move |e, a| {
        let cell = if a[3] != 0 { e.mem.u32(a[3]) } else { 0 };
        reader_log.borrow_mut().push((a[1], a[2], cell));
        let chunk = reader_input.borrow_mut().remove(0);
        e.mem.write(a[1], &chunk[..chunk.len().min(a[2] as usize)]);
        Ret {
            eax: a[2],
            ..Ret::default()
        }
    });
    let (writer_log, writer_out) = (transfers.clone(), written.clone());
    e.register_double(FAKE_WRITER, move |e, a| {
        let cell = if a[3] != 0 { e.mem.u32(a[3]) } else { 0 };
        writer_log.borrow_mut().push((a[1], a[2], cell));
        let bytes = e.mem.bytes(a[1], a[2]);
        writer_out.borrow_mut().push(bytes);
        Ret {
            eax: a[2],
            ..Ret::default()
        }
    });
    TestStream { stream }
}

fn collision_stream_fixture(e: &mut Engine) -> (u32, u32) {
    let stream = collision_object_with_slots(e, 0x300, &[(0x30, 0x7000_0030)]);
    let io = e.mem.alloc(0x20);
    e.mem.set_u32(stream + 0x24c, io);
    e.mem.set_u32(stream + 0x250, io);
    e.mem.set_u32(io + 4, 10);
    e.mem.set_u32(io + 8, 0x7000_0008);
    e.mem.set_u32(io + 0xc, 0x7000_000c);
    (stream, io)
}

fn collision_object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}

fn engine(e: &mut Engine) {
    e.map(SERIALIZABLE_COUNT, 4);
    e.map(SHAPE_COUNT, 4);
    e.map(OBJECT_COUNT, 0x10);
    e.map(UNIT_SCALE, 4);
    e.map(DISPLAY_SCALE, 4);
    e.map(0x0109_b220, 4);
    e.mem.set_u32(0x0109_b220, 0x9000);
    e.mem.set_f32(UNIT_SCALE, 1.0);
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
    e.register_double(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret(value)
    });
}

fn strips_shape(e: &mut Engine) -> Ptr<BhkNiTriStripsShape> {
    e.new_object::<BhkNiTriStripsShape>()
}

fn aligned_block(e: &mut Engine, size: u32) -> u32 {
    (e.mem.alloc(size + 16) + 15) & !15
}

fn extended_object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(0x40);
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    for &(slot, function) in slots {
        e.mem.set_u32(vtable + slot, function);
    }
    object
}

fn log_slots(e: &mut Engine, fakes: &[u32]) -> SlotLog {
    let log = SlotLog::default();
    for &fake in fakes {
        let log = log.clone();
        e.register_double(fake, move |_, a| {
            log.borrow_mut().push((fake, a.to_vec()));
            Ret::default()
        });
    }
    log
}

fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}

fn collision_calls_to(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|c| c.0 == addr)
        .map(|c| c.1.clone())
        .collect()
}

fn action_with_cinfo(e: &mut Engine, cinfo: u32) -> u32 {
    let this = e.mem.alloc(0x40);
    let table = e.mem.alloc(0xc0);
    e.mem.set_u32(this, table);
    e.mem.set_u32(table + 0xb4, 0x0900_00b4);
    e.register_double(0x0900_00b4, move |e, a| {
        e.mem.set_u8(a[1], 1);
        ret(cinfo)
    });
    this
}

fn list_fixture(e: &mut Engine, head: u32, link: u32, source: u32) -> (Ptr, Ptr) {
    let this = e.mem.alloc(8);
    e.mem.set_u32(this, head);
    e.mem.set_u32(this + 4, link);
    let word = e.mem.alloc(4);
    e.mem.set_u32(word, source);
    (Ptr::<()>::new(this), Ptr::<()>::new(word))
}

fn scope_word(e: &mut Engine) -> u32 {
    e.tls() + SCOPE_WORD
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn display_scene(e: &mut Engine) -> (Ptr<BhkPackedNiTriStripsShape>, u32) {
    e.map(STRING_BLOCK, 0x20);
    e.mem.set_u32(STRING_BLOCK, 5);
    e.mem.set_f32(DISPLAY_SCALE, 0.5);
    let (havok, data) = havok_with_parts(e, &[(0, 4, 0), (0, 3, 0)]);
    e.mem.set_f32(havok + 0x90, -3.0);
    let triangle_block = e.mem.alloc(8 * TRIANGLES.len() as u32);
    for (index, (a, b, c)) in TRIANGLES.iter().enumerate() {
        let record = triangle_block + 8 * index as u32;
        e.mem.set_u16(record, *a);
        e.mem.set_u16(record + 2, *b);
        e.mem.set_u16(record + 4, *c);
    }
    let vertex_block = e.mem.alloc(12 * 7);
    for n in 0..7u32 {
        e.mem.set_f32(vertex_block + 12 * n, n as f32);
        e.mem.set_f32(vertex_block + 12 * n + 4, 10.0 + n as f32);
        e.mem.set_f32(vertex_block + 12 * n + 8, 20.0);
    }
    e.mem.set_u32(data + 8, TRIANGLES.len() as u32);
    e.mem.set_u32(data + 0x14, triangle_block);
    e.mem.set_u32(data + 0x18, vertex_block);
    let this = shape(e);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    let node = object_with_slots(e, 0x40, &[(0xdc, 0x7000_00dc)]);
    (this, node)
}

fn shape(e: &mut Engine) -> Ptr<BhkPackedNiTriStripsShape> {
    e.new_object::<BhkPackedNiTriStripsShape>()
}

fn strips_install_string_array_doubles(e: &mut Engine) {
    e.register_double(COLLISION_STRINGS_GROW, |_, _| strips_ret(0));
    e.register_double(0x0096_ae90, |e, a| {
        let text = e.mem.u32(a[2]);
        let data = e.mem.u32(a[0] + 4);
        e.mem.set_u32(data + 4 * a[1], text);
        e.mem.set_u16(a[0] + 0xa, (a[1] + 1) as u16);
        let count = e.mem.u16(a[0] + 0xc);
        e.mem.set_u16(a[0] + 0xc, count + u16::from(text != 0));
        strips_ret(0)
    });
}

fn conversion_source(e: &mut Engine, mesh: u32) -> u32 {
    let source = e.mem.alloc(0x20);
    e.mem.set_u32(source + 4, mesh);
    e.mem.set_u32(source + 8, 0x7fa0_0000);
    for lane in 0..4 {
        e.mem.set_u32(source + 0x10 + 4 * lane, 0x20 + lane);
    }
    source
}

fn shape_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> Ptr<BhkPackedNiTriStripsShape> {
    Ptr::new(object_with_slots(e, 0x14, slots))
}

fn install_logging_doubles(e: &mut Engine) -> Rc<RefCell<Vec<String>>> {
    let texts = Rc::new(RefCell::new(Vec::new()));
    e.register_double(OSTREAM_CONSTRUCT, |_, _| strips_ret(0));
    e.register_double(OSTREAM_DESTRUCT, |_, _| strips_ret(0));
    let log = texts.clone();
    e.register_double(OSTREAM_WRITE_TEXT, move |e, a| {
        let text = String::from_utf8(e.mem.cstr(a[1])).unwrap();
        log.borrow_mut().push(text);
        strips_ret(a[0])
    });
    texts
}

fn install_entry_array_doubles(e: &mut Engine) {
    e.register_double(ARRAY_SET_SIZE, |e, a| {
        let data = e.mem.alloc(8 * a[1] + 8);
        let old = e.mem.u32(a[0] + 4);
        let size = e.mem.u32(a[0] + 0xc);
        for word in 0..2 * size.min(a[1]) {
            let value = e.mem.u32(old + 4 * word);
            e.mem.set_u32(data + 4 * word, value);
        }
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 8, a[1]);
        strips_ret(0)
    });
    e.register_double(ARRAY_SET_AT, |e, a| {
        let data = e.mem.u32(a[0] + 4);
        let first = e.mem.u32(a[2]);
        let second = e.mem.u32(a[2] + 4);
        e.mem.set_u32(data + 8 * a[1], first);
        e.mem.set_u32(data + 8 * a[1] + 4, second);
        e.mem.set_u32(a[0] + 0xc, a[1] + 1);
        strips_ret(0)
    });
}

fn rtti_object(e: &mut Engine, chain: &[u32], hk: u32) -> u32 {
    for pair in chain.windows(2) {
        e.mem.set_u32(pair[0] + 4, pair[1]);
    }
    let first = chain.first().copied().unwrap_or(0);
    let object = vobject(e, 0x20, &[]);
    let target = object | 0x4000_0000;
    let table = e.mem.u32(object);
    e.mem.set_u32(table + 8, target);
    e.register_double(target, move |_, _| ret(first));
    e.mem.set_u32(object + 8, hk);
    object
}

fn collision_engine(e: &mut Engine) {
    e.call_log = Some(vec![]);
    e.map(COLLISION_OBJECT_COUNT, 0x20);
    e.map(COLLISION_EMPTY_FIXED_STRING, 4);
    e.map(ROTATION_EPSILON, 4);
    e.map(TRANSLATION_EPSILON, 4);
    e.register_double(COLLISION_INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        collision_ret(value)
    });
    e.register_double(COLLISION_INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        collision_ret(value)
    });
}

fn collision_properties(e: &mut Engine) {
    e.register_double(ADD_PROPERTY, |e, a| {
        let old = e.mem.u32(a[0] + 0x78);
        let count = e.mem.u32(a[0] + 0x7c);
        if (0..count).any(|i| e.mem.u32(old + 0x10 * i) == a[1]) {
            return collision_ret(0);
        }
        let properties = e.mem.alloc(0x10 * (count + 1));
        for i in 0..4 * count {
            let word = e.mem.u32(old + 4 * i);
            e.mem.set_u32(properties + 4 * i, word);
        }
        let property = properties + 0x10 * count;
        e.mem.set_u32(property, a[1]);
        e.mem.set_u32(property + 8, a[2]);
        e.mem.set_u32(property + 0xc, a[3]);
        e.mem.set_u32(a[0] + 0x78, properties);
        e.mem.set_u32(a[0] + 0x7c, count + 1);
        collision_ret(0)
    });
}

fn list(e: &mut Engine, wrappers: &[u32]) -> (u32, u32) {
    let this = e.mem.alloc(0x20);
    let shape = e.mem.alloc(0x40);
    let table = e.mem.alloc(0x40);
    let count_function = shape | 0x4000_0000;
    e.mem.set_u32(table + 4, count_function);
    e.mem.set_u32(table + 8, SUB_FIRST_KEY);
    e.mem.set_u32(table + 0xc, SUB_NEXT_KEY);
    e.mem.set_u32(table + 0x10, SUB_WORD);
    e.mem.set_u32(shape + 0x10, table);
    let children = e.mem.alloc(0x10 * wrappers.len() as u32 + 0x10);
    for (i, wrapper) in wrappers.iter().enumerate() {
        let child = e.mem.alloc(0x10);
        e.mem.set_u32(child + 8, *wrapper);
        e.mem.set_u32(children + 0x10 * i as u32, child);
    }
    e.mem.set_u32(shape + 0x18, children);
    e.mem.set_u32(this + 8, shape);
    let count = wrappers.len() as u32;
    e.register_double(count_function, move |_, _| ret(count));
    (this, shape)
}

fn init_cinfo(e: &mut Engine, parts: &[[u32; 5]]) -> (u32, u32) {
    let cinfo = e.mem.alloc(0x40);
    let data = ni_object(e, 1, 0);
    let array = e.mem.alloc(0x14 * parts.len() as u32 + 0x14);
    for (index, part) in parts.iter().enumerate() {
        for (word, value) in part.iter().enumerate() {
            e.mem
                .set_u32(array + 0x14 * index as u32 + 4 * word as u32, *value);
        }
    }
    e.mem.set_u32(data + 8, parts.len() as u32);
    e.mem.set_u32(data + 0xc, array);
    e.mem.set_u32(cinfo + 4, data);
    e.mem.set_u32(cinfo + 8, 0x4000_0000);
    for lane in 0..4 {
        e.mem.set_u32(cinfo + 0x10 + 4 * lane, 0x10 + lane);
    }
    (cinfo, data)
}

fn build_mesh(
    e: &mut Engine,
    triangles: &[[u16; 3]],
    vertices: &[[u32; 3]],
    records: &[(u32, u32, u32)],
) -> u32 {
    let mesh = e.mem.alloc(0x40);
    let table = e.mem.alloc(8 * triangles.len() as u32 + 8);
    for (index, triangle) in triangles.iter().enumerate() {
        for (word, value) in triangle.iter().enumerate() {
            e.mem
                .set_u16(table + 8 * index as u32 + 2 * word as u32, *value);
        }
    }
    let vertex_table = e.mem.alloc(12 * vertices.len() as u32 + 12);
    for (index, vertex) in vertices.iter().enumerate() {
        for (lane, value) in vertex.iter().enumerate() {
            e.mem
                .set_u32(vertex_table + 12 * index as u32 + 4 * lane as u32, *value);
        }
    }
    let record_table = e.mem.alloc(0xc * records.len() as u32 + 0xc);
    for (index, record) in records.iter().enumerate() {
        let at = record_table + 0xc * index as u32;
        e.mem.set_u32(at, record.0);
        e.mem.set_u32(at + 4, record.1);
        e.mem.set_u32(at + 8, record.2);
    }
    e.mem.set_u16(mesh + 8, triangles.len() as u16);
    e.mem.set_u16(mesh + 0x10, records.len() as u16);
    e.mem.set_u32(mesh + 0x14, table);
    e.mem.set_u32(mesh + 0x18, vertex_table);
    e.mem.set_u32(mesh + 0x24, record_table);
    mesh
}

fn recording_wrapper(e: &mut Engine, slots: &[(u32, u32)], log: &Calls) -> u32 {
    for (_, target) in slots {
        record(e, *target, 1, log);
    }
    vobject(e, 0x20, slots)
}

fn strips_engine(e: &mut Engine) {
    e.call_log = Some(vec![]);
    e.map(STRIPS_SERIALIZABLE_COUNT, 4);
    e.map(STRIPS_SHAPE_COUNT, 4);
    e.map(0x0126_82e0, 0x20);
    e.map(CINFO_FLOAT, 4);
    e.map(LOGGER, 4);
    e.map(0x0109_b220, 4);
    e.mem.set_u32(0x0109_b220, 0x9000);
    e.mem.set_u32(CINFO_FLOAT, 0x3dcc_cccd);
    e.register_double(STRIPS_INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        strips_ret(value)
    });
    e.register_double(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        strips_ret(value)
    });
}

fn init_doubles(e: &mut Engine, log: &SlotLog) {
    e.map(HK_SHAPE_FLOAT, 4);
    e.mem.set_u32(HK_SHAPE_FLOAT, 0x3f00_0000);
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 0x34, SLOT_C);
    e.register_double(HK_SHAPE_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0], vtable);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    noop(e, &[HK_SHAPE_SET_VECTOR, STRIPS_HAVOK_RELEASE]);
    let log = log.clone();
    e.register_double(SLOT_C, move |_, a| {
        log.borrow_mut().push((SLOT_C, a.to_vec()));
        Ret::default()
    });
}

fn prepare_mesh_block_destructor_frees_owned_arrays_last_first(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    let allocator = strips_object_with_slots(e, 0x20, &[(0x10, 0x7000_0010)]);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(STRIPS_MEMORY_ROUTER, move |_, _| strips_ret(router));
    e.register_double(0x7000_0010, |_, _| strips_ret(0));
    let block = e.mem.alloc(0xc0);
    e.call(0x00ca7310, &args![block]);

    for (k, data, size, capacity) in [
        (0u32, 0x1000u32, 2u32, 3u32),
        (4, 0x2000, 1, 5),
        (7, 0x3000, 1, 0x8000_0002),
        (11, 0x4000, 4, 0x4000_0006),
    ] {
        let array = block + 0x24 + 12 * k;
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
    }
    args![block].to_vec()
}

fn prepare_face_up_reads_the_float_of_the_node_or_of_the_named_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    collision_engine(e);
    e.map(COLLISION_STRING_BLOCK, 0x20);
    e.mem.set_u32(COLLISION_STRING_BLOCK, 5);
    e.mem.set_u32(COLLISION_EMPTY_FIXED_STRING, 0x9000);
    e.register_double(COLLISION_FIXED_STRING_CREATE, |_, _| {
        collision_ret(COLLISION_STRING_HANDLE)
    });

    e.register_double(0x7000_009c, |e, a| collision_ret(e.mem.u32(a[0] + 0x24)));
    let node = collision_object_with_slots(e, 0x100, &[(0x9c, 0x7000_009c)]);
    let named = e.mem.alloc(0x100);
    e.mem.set_f32(named + 0x84, 2.0);
    e.mem.set_f32(node + 0x84, -1.0);
    if stage == 0 {
        return args![node, 0u32].to_vec();
    }

    e.call(0x00c6b7b0, &args![node, 0u32]);

    e.mem.set_f32(node + 0x84, 1.0);
    if stage == 1 {
        return args![node, 0u32].to_vec();
    }

    e.call(0x00c6b7b0, &args![node, 0u32]);

    e.mem.set_f32(node + 0x84, -1.0);
    if stage == 2 {
        return args![node, 0x5000u32].to_vec();
    }

    e.call(0x00c6b7b0, &args![node, 0x5000u32]);

    e.mem.set_u32(node + 0x24, named);
    if stage == 3 {
        return args![node, 0x5000u32].to_vec();
    }

    e.call(0x00c6b7b0, &args![node, 0x5000u32]);

    e.mem.set_u32(named + 0x84, 0x7fc0_0000);
    if stage == 4 {
        return args![node, 0x5000u32].to_vec();
    }

    e.call(0x00c6b7b0, &args![node, 0x5000u32]);
    args![0u32, 0x5000u32].to_vec()
}

fn prepare_the_second_lookup_reads_offset_0x88(e: &mut Engine, stage: u32) -> Vec<u32> {
    collision_engine(e);
    let node = e.mem.alloc(0x100);
    e.mem.set_f32(node + 0x84, -3.0);
    e.mem.set_f32(node + 0x88, 3.0);
    if stage == 0 {
        return args![node, 0u32].to_vec();
    }

    e.call(0x00c6b860, &args![node, 0u32]);
    if stage == 1 {
        return args![node, 0u32].to_vec();
    }

    e.call(0x00c6b7b0, &args![node, 0u32]);
    e.mem.set_f32(node + 0x88, 0.0);
    if stage == 2 {
        return args![node, 0u32].to_vec();
    }

    e.call(0x00c6b860, &args![node, 0u32]);
    args![0u32, 0u32].to_vec()
}

fn prepare_save_binary_moves_the_arrays_out_and_writes_the_shapes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_, _) = engine_with_allocator(e);
    let log: Calls = Rc::default();
    let stream = transfer_stream(e, &log);
    let _ = e.mem.u32(stream + 0x250);
    record(e, STRIPS_SHAPE_SAVE_BINARY, 0, &log);
    record(e, STREAM_SAVE_ARRAY, 0, &log);
    record(e, SWAP_HK_ARRAY, 0, &log);
    record(e, FREE_TARGET, 0, &log);
    record(e, 0x0900_03a0, 0, &log);
    let stream_table = e.mem.alloc(0x100);
    e.mem.set_u32(stream_table + 0x30, 0x0900_03a0);
    e.mem.set_u32(stream, stream_table);
    let hk_a = e.mem.alloc(0x10);
    let hk_b = e.mem.alloc(0x10);
    let shape_a = e.mem.alloc(0x10);
    e.mem.set_u32(shape_a + 8, hk_a);
    let shape_b = e.mem.alloc(0x10);
    e.mem.set_u32(shape_b + 8, hk_b);
    let data = e.mem.alloc(0x10);
    e.mem.set_u32(data, shape_a);
    e.mem.set_u32(data + 4, 0);
    e.mem.set_u32(data + 8, shape_b);
    let words = e.mem.alloc(0x10);
    let info = e.mem.alloc(0x20);
    e.mem.set_u32(info + 4, data);
    e.mem.set_u32(info + 8, 3);
    e.mem.set_u32(info + 0xc, 4);
    e.mem.set_u32(info + 0x10, words);
    e.mem.set_u32(info + 0x14, 3);
    e.mem.set_u32(info + 0x18, 0x8000_0003);
    e.register_double(0x0900_03a4, move |_, _| ret(info));
    let this = vobject(e, 0x14, &[(0xb4, 0x0900_03a4), (0xa8, 0x0900_03a8)]);
    record(e, 0x0900_03a8, 0x60, &log);
    let local = Rc::new(std::cell::Cell::new((0u32, 0u32, 0u32)));
    let seen = Rc::clone(&local);
    e.register_double(STREAM_SAVE_ARRAY, move |e, a| {
        seen.set((e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)));
        Ret::default()
    });
    if stage == 0 {
        return args![this, stream].to_vec();
    }

    e.call(0x00c8_baa0, &args![this, stream]);

    e.mem.set_u8(stream + 0x1e4, 0);
    e.mem.set_u32(info + 4, data);
    e.mem.set_u32(info + 8, 0);
    e.mem.set_u32(info + 0xc, 0x8000_0000);
    args![this, stream].to_vec()
}

fn prepare_save_binary_keeps_its_locals_at_the_exe_frame_offsets(e: &mut Engine) -> Vec<u32> {
    let (_, _) = engine_with_allocator(e);
    let log: Calls = Rc::default();
    let stream = transfer_stream(e, &log);
    let _ = e.mem.u32(stream + 0x250);
    record(e, STRIPS_SHAPE_SAVE_BINARY, 0, &log);
    record(e, STREAM_SAVE_ARRAY, 0, &log);
    let info = e.mem.alloc(0x20);
    e.mem.set_u32(info + 0xc, 0x8000_0000);
    e.mem.set_u32(info + 0x18, 0x8000_0000);
    record(e, 0x0900_03a4, info, &log);
    let this = vobject(e, 0x14, &[(0xb4, 0x0900_03a4)]);
    let _ = e.next_stack_local(0x50);
    args![this, stream].to_vec()
}

fn prepare_register_streamables_registers_the_shape_data_then_the_base(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(STRIPS_OBJECT_REGISTER_STREAMABLES, |_, _| ret(1));
    e.register_double(0x7000_0054, |_, _| ret(0));
    let data = object_with_slots(e, 0x40, &[(0x54, 0x7000_0054)]);
    let havok = e.mem.alloc(0xb0);
    e.mem.set_u32(havok + 0x84, data);
    let this = shape(e);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    if stage == 0 {
        return args![this, 0x6000u32].to_vec();
    }

    e.call(0x00ca54c0, &args![this, 0x6000u32]);

    e.register_double(STRIPS_OBJECT_REGISTER_STREAMABLES, |_, _| ret(0));
    args![this, 0x6000u32].to_vec()
}

fn prepare_load_binary_reads_the_flags_through_the_stream_function(e: &mut Engine) -> Vec<u32> {
    collision_engine(e);
    e.register_double(COLLISION_BASE_LOAD_BINARY, |_, _| collision_ret(0));
    e.register_double(STREAM_FINISH_BINARY, |_, _| collision_ret(0));
    e.register_double(0x7000_0008, |e, a| {
        e.mem.set_u16(a[1], 0x1234);
        collision_ret(2)
    });
    let (stream, _io) = collision_stream_fixture(e);
    let this = collision_object(e);
    args![this, stream].to_vec()
}

fn prepare_cinfo_destructor_releases_the_pointer_once_and_clears_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(0x7000_0004, |_, _| ret(0));
    let object = object_with_slots(e, 0x10, &[(4, 0x7000_0004)]);
    let block = e.mem.alloc(0x30);

    e.mem.set_u32(object + 4, 1);
    e.mem.set_u32(block + 4, object);
    if stage == 0 {
        return args![block].to_vec();
    }

    e.call(0x00ca5620, &args![block]);

    e.mem.set_u32(object + 4, 2);
    e.mem.set_u32(block + 4, object);
    if stage == 1 {
        return args![block].to_vec();
    }

    e.call(0x00ca5620, &args![block]);

    args![block].to_vec()
}

fn prepare_is_equal_compares_the_shape_data_after_the_base(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.register_double(STRIPS_SHAPE_IS_EQUAL, |_, _| ret(1));
    let (first_havok, _) = havok_with_parts(e, &[]);
    let (second_havok, _) = havok_with_parts(e, &[]);
    let this = shape(e);
    let other = shape(e);
    e.set(
        this,
        BhkPackedNiTriStripsShape::phkObject,
        Ptr::new(first_havok),
    );
    e.set(
        other,
        BhkPackedNiTriStripsShape::phkObject,
        Ptr::new(second_havok),
    );
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x00ca54f0, &args![this, other]);

    let shared = e.mem.u32(first_havok + 0x84);
    e.mem.set_u32(second_havok + 0x84, shared);
    if stage == 1 {
        return args![this, other].to_vec();
    }

    e.call(0x00ca54f0, &args![this, other]);

    e.register_double(STRIPS_SHAPE_IS_EQUAL, |_, _| ret(0));
    args![this, other].to_vec()
}

fn prepare_load_and_save_binary_swap_the_cinfo_words_only_for_a_foreign_stream(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log: Calls = Rc::default();
    record(e, UNARY_LOAD_BINARY, 0, &log);
    record(e, UNARY_SAVE_BINARY, 0, &log);
    let cinfo = e.mem.alloc(0x20);
    let this = action_with_cinfo(e, cinfo);
    let stream = e.mem.alloc(0x300);
    for offset in [8, 0xc, 0x10, 0x14] {
        e.mem.set_u32(cinfo + offset, 0x0102_0304);
    }

    e.mem.set_u8(stream + 0x1e5, 1);
    if stage == 0 {
        return args![this, stream].to_vec();
    }

    e.call(0x00cb_c650, &args![this, stream]);

    e.mem.set_u8(stream + 0x1e5, 0);
    if stage == 1 {
        return args![this, stream].to_vec();
    }

    e.call(0x00cb_c650, &args![this, stream]);

    e.mem.set_u8(stream + 0x1e4, 0);
    e.register_double(UNARY_SAVE_BINARY, |_, _| Ret::default());
    if stage == 2 {
        return args![this, stream].to_vec();
    }

    e.call(0x00cb_c6a0, &args![this, stream]);

    e.mem.set_u8(stream + 0x1e4, 1);
    e.register_double(UNARY_SAVE_BINARY, move |_e, _| Ret::default());
    args![this, stream].to_vec()
}

fn prepare_retain_wrappers_adds_a_reference_to_each_wrapper_last_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log: Calls = Rc::default();
    record(e, LIST_INTERLOCKED_INCREMENT, 2, &log);
    let first = e.mem.alloc(0x20);
    let second = e.mem.alloc(0x20);
    let (this, _) = list(e, &[first, 0, second]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c8_b2b0, &args![this]);

    e.mem.set_u32(this + 8, 0);
    args![this].to_vec()
}

fn prepare_build_display_geometry_passes_both_words_to_each_wrapper(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log: Calls = Rc::default();
    let first = recording_wrapper(e, &[(0xd4, 0x0900_0370)], &log);
    let second = recording_wrapper(e, &[(0xd4, 0x0900_0370)], &log);
    let (this, _) = list(e, &[first, second, 0]);
    if stage == 0 {
        return args![this, 0x11u32, 0x22u32].to_vec();
    }

    e.call(0x00c8_b4d0, &args![this, 0x11u32, 0x22u32]);

    e.mem.set_u32(this + 8, 0);
    args![this, 0x11u32, 0x22u32].to_vec()
}

fn prepare_is_equal_compares_the_part_counts_after_the_base(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    strips_engine(e);
    e.register_double(STRIPS_SHAPE_IS_EQUAL, |_, _| strips_ret(0));
    let this = strips_shape(e);
    let other = strips_shape(e);
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x00ca6880, &args![this, other]);

    e.register_double(STRIPS_SHAPE_IS_EQUAL, |_, _| strips_ret(1));
    if stage == 1 {
        return args![this, other].to_vec();
    }

    e.call(0x00ca6880, &args![this, other]);
    let three = strips_havok_with_parts(e, &[(0, 0), (0, 0), (0, 0)]);
    let two = strips_havok_with_parts(e, &[(0, 0), (0, 0)]);
    e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(three));
    if stage == 2 {
        return args![this, other].to_vec();
    }

    e.call(0x00ca6880, &args![this, other]);
    e.set(other, BhkNiTriStripsShape::phkObject, Ptr::new(two));
    if stage == 3 {
        return args![this, other].to_vec();
    }

    e.call(0x00ca6880, &args![this, other]);
    e.set(other, BhkNiTriStripsShape::phkObject, Ptr::new(three));
    if stage == 4 {
        return args![this, other].to_vec();
    }

    e.call(0x00ca6880, &args![this, other]);
    if stage == 5 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00ca6880, &args![this, 0u32]);
    let bare = strips_shape(e);
    args![bare, 0u32].to_vec()
}

fn prepare_set_debug_display_does_nothing_when_the_state_already_matches(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    collision_engine(e);
    let context = e.tls() + COLLISION_THREAD_CONTEXT;
    e.mem.set_u32(context, 0x33);
    let this = collision_object(e);
    if stage == 0 {
        return args![this, false].to_vec();
    }

    e.call(0x00c6bd60, &args![this, false]);
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x10);
    args![this, true].to_vec()
}

fn prepare_set_debug_display_does_not_show_for_a_layer_17_or_without_a_world_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    collision_engine(e);
    let this = collision_object(e);
    if stage == 0 {
        return args![this, true].to_vec();
    }

    e.call(0x00c6bd60, &args![this, true]);

    let havok = e.mem.alloc(0x40);
    e.mem.set_u32(havok + 0x2c, 0x8000_0000 | 0x11);
    let body = e.mem.alloc(0x20);
    e.mem.set_u32(body + 8, havok);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
    args![this, true].to_vec()
}

fn prepare_set_debug_display_hides_by_detaching_the_named_children(e: &mut Engine) -> Vec<u32> {
    collision_engine(e);
    e.mem.set_u32(COLLISION_EMPTY_FIXED_STRING, 0x9000);
    e.register_double(0x7000_000c, |_, a| collision_ret(a[0]));
    e.register_double(0x7000_00d0, |_, _| collision_ret(0));
    e.map(COLLISION_STRING_BLOCK, 0x20);
    e.mem.set_u32(COLLISION_STRING_BLOCK, 5);
    e.register_double(COLLISION_FIXED_STRING_CREATE, |_, _| {
        collision_ret(COLLISION_STRING_HANDLE)
    });
    e.register_double(DELETE, |_, _| collision_ret(0));

    e.register_double(NI_AV_OBJECT_GET_OBJECT_BY_NAME, |e, a| {
        collision_ret(e.mem.u32(a[0] + 0x24))
    });

    e.register_double(0x7000_00e4, |e, a| {
        e.mem.set_u32(a[2], a[1]);
        collision_ret(0)
    });
    let node = collision_object_with_slots(e, 0xc0, &[(0xc, 0x7000_000c), (0xe4, 0x7000_00e4)]);
    let detached = collision_object_with_slots(e, 0x20, &[(4, DELETE)]);
    e.mem.set_u32(detached + 4, 1);
    let with_display = e.mem.alloc(0x40);
    e.mem.set_u32(with_display + 0x24, detached);
    let without_display = e.mem.alloc(0x40);
    let array = e.mem.alloc(12);
    e.mem.set_u32(array, with_display);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, without_display);
    e.mem.set_u32(node + 0xa0, array);
    e.mem.set_u16(node + 0xa6, 3);
    let body = collision_object_with_slots(e, 0x20, &[(0xd0, 0x7000_00d0)]);
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::m_pkSceneObject, Ptr::new(node));
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x51);
    args![this, false].to_vec()
}

fn prepare_set_debug_display_shows_a_scaled_node_with_the_display_geometry_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let geometry_made = [true, false][0];

    collision_engine(e);
    let context = e.tls() + COLLISION_THREAD_CONTEXT;
    e.mem.set_u32(context, 0x33);
    e.mem.set_u32(COLLISION_EMPTY_FIXED_STRING, 0x9000);

    e.register_double(0x7000_000c, |_, a| collision_ret(a[0]));
    e.register_double(0x7000_00dc, |_, _| collision_ret(0));
    e.register_double(0x7000_00e4, |_, _| collision_ret(0));
    let geometry = e.mem.alloc(0x20);
    e.register_double(0x7000_00cc, move |_, _| {
        collision_ret(if geometry_made { geometry } else { 0 })
    });
    e.map(COLLISION_STRING_BLOCK, 0x20);
    e.mem.set_u32(COLLISION_STRING_BLOCK, 5);
    let display = e.mem.alloc(0xb0);
    e.register_double(COLLISION_OPERATOR_NEW, |e, a| {
        collision_ret(e.mem.alloc(a[0]))
    });
    e.register_double(NI_NODE_CONSTRUCTOR, move |_, _| collision_ret(display));
    e.register_double(FIXED_STRING_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], COLLISION_STRING_HANDLE);
        collision_ret(a[0])
    });
    e.register_double(COLLISION_SET_NAME, |_, _| collision_ret(0));
    e.register_double(NI_AV_OBJECT_UPDATE, |_, _| collision_ret(0));
    e.register_double(NI_AV_OBJECT_UPDATE_PROPERTIES, |_, _| collision_ret(0));
    e.register_double(NI_POINTER_RELEASE, |_, _| collision_ret(0));
    let node = collision_object_with_slots(
        e,
        0xc0,
        &[(0xc, 0x7000_000c), (0xdc, 0x7000_00dc), (0xe4, 0x7000_00e4)],
    );
    e.mem.set_f32(node + 0x98, -4.0);
    let havok = e.mem.alloc(0x40);
    e.mem.set_u32(havok + 0x2c, 0x1_0000 | 0x05);
    let body = collision_object_with_slots(e, 0x20, &[(0xcc, 0x7000_00cc)]);
    e.mem.set_u32(body + 8, havok);
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::m_pkSceneObject, Ptr::new(node));
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
    args![this, true].to_vec()
}

fn prepare_set_debug_display_shows_a_scaled_node_with_the_display_geometry_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let geometry_made = [true, false][1];

    collision_engine(e);
    let context = e.tls() + COLLISION_THREAD_CONTEXT;
    e.mem.set_u32(context, 0x33);
    e.mem.set_u32(COLLISION_EMPTY_FIXED_STRING, 0x9000);

    e.register_double(0x7000_000c, |_, a| collision_ret(a[0]));
    e.register_double(0x7000_00dc, |_, _| collision_ret(0));
    e.register_double(0x7000_00e4, |_, _| collision_ret(0));
    let geometry = e.mem.alloc(0x20);
    e.register_double(0x7000_00cc, move |_, _| {
        collision_ret(if geometry_made { geometry } else { 0 })
    });
    e.map(COLLISION_STRING_BLOCK, 0x20);
    e.mem.set_u32(COLLISION_STRING_BLOCK, 5);
    let display = e.mem.alloc(0xb0);
    e.register_double(COLLISION_OPERATOR_NEW, |e, a| {
        collision_ret(e.mem.alloc(a[0]))
    });
    e.register_double(NI_NODE_CONSTRUCTOR, move |_, _| collision_ret(display));
    e.register_double(FIXED_STRING_CONSTRUCTOR, |e, a| {
        e.mem.set_u32(a[0], COLLISION_STRING_HANDLE);
        collision_ret(a[0])
    });
    e.register_double(COLLISION_SET_NAME, |_, _| collision_ret(0));
    e.register_double(NI_AV_OBJECT_UPDATE, |_, _| collision_ret(0));
    e.register_double(NI_AV_OBJECT_UPDATE_PROPERTIES, |_, _| collision_ret(0));
    e.register_double(NI_POINTER_RELEASE, |_, _| collision_ret(0));
    let node = collision_object_with_slots(
        e,
        0xc0,
        &[(0xc, 0x7000_000c), (0xdc, 0x7000_00dc), (0xe4, 0x7000_00e4)],
    );
    e.mem.set_f32(node + 0x98, -4.0);
    let havok = e.mem.alloc(0x40);
    e.mem.set_u32(havok + 0x2c, 0x1_0000 | 0x05);
    let body = collision_object_with_slots(e, 0x20, &[(0xcc, 0x7000_00cc)]);
    e.mem.set_u32(body + 8, havok);
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::m_pkSceneObject, Ptr::new(node));
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
    args![this, true].to_vec()
}

fn prepare_save_binary_writes_the_flags_and_the_world_object_link(e: &mut Engine) -> Vec<u32> {
    collision_engine(e);
    e.register_double(COLLISION_BASE_SAVE_BINARY, |_, _| collision_ret(0));
    e.register_double(0x7000_000c, |_, _| collision_ret(2));
    e.register_double(0x7000_0030, |_, _| collision_ret(0));
    let (stream, _io) = collision_stream_fixture(e);
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(0x4242));
    args![this, stream].to_vec()
}

fn prepare_register_streamables_asks_every_wrapper_then_the_base(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log: Calls = Rc::default();
    record(e, STRIPS_OBJECT_REGISTER_STREAMABLES, 0, &log);
    let first = recording_wrapper(e, &[(0x54, 0x0900_0350)], &log);
    let second = recording_wrapper(e, &[(0x54, 0x0900_0350)], &log);
    let (this, _shape) = list(e, &[first, 0, second]);
    if stage == 0 {
        return args![this, 0x99u32].to_vec();
    }

    e.call(0x00c8_b240, &args![this, 0x99u32]);

    e.mem.set_u32(this + 8, 0);
    args![this, 0x9au32].to_vec()
}

fn prepare_register_streamables_answers_the_base(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _) = list(e, &[]);
    e.mem.set_u32(this + 8, 0);
    e.register_double(STRIPS_OBJECT_REGISTER_STREAMABLES, |_, _| 1u32.into_ret());
    if stage == 0 {
        return args![this, 0x99u32].to_vec();
    }

    e.call(0x00c8_b240, &args![this, 0x99u32]);
    e.register_double(STRIPS_OBJECT_REGISTER_STREAMABLES, |_, _| 0u32.into_ret());
    args![this, 0x99u32].to_vec()
}

fn prepare_get_viewer_strings_appends_the_class_name(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[STRIPS_SHAPE_GET_VIEWER_STRINGS]);
    e.map(SHAPE_RTTI, 4);
    e.mem.set_u32(SHAPE_RTTI, 0x1234);
    let word = scope_word(e);
    e.mem.set_u32(word, 0x33);
    let strings = strings_header(e, 0, 4, 2);
    let this = e.mem.alloc(0x20);
    args![this, strings].to_vec()
}

fn prepare_get_viewer_strings_appends_the_class_string(e: &mut Engine) -> Vec<u32> {
    let (_word, _) = engine_with_allocator(e);
    e.map(0x0126_8000, 0x1000);
    e.set_global(ACTION_RTTI, 0x1234u32);
    let log: Calls = Rc::default();
    record(e, UNARY_GET_VIEWER_STRINGS, 0, &log);
    record(e, COLLISION_NI_GET_VIEWER_STRING, 0x3000, &log);
    record(e, 0x0096_ae90, 0, &log);
    let strings = e.mem.alloc(0x10);
    e.mem.set_u16(strings + 8, 4);
    args![0x5000u32, strings].to_vec()
}

fn prepare_register_streamables_visits_every_part_then_the_base(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    strips_engine(e);
    e.register_double(0x7000_0054, |_, _| strips_ret(0));
    e.register_double(STRIPS_OBJECT_REGISTER_STREAMABLES, |_, _| strips_ret(1));
    let first = strips_object_with_slots(e, 0x20, &[(0x54, 0x7000_0054)]);
    let second = strips_object_with_slots(e, 0x20, &[(0x54, 0x7000_0054)]);
    let havok = strips_havok_with_parts(e, &[(first, 0), (0, 0), (second, 0)]);
    let this = strips_shape(e);
    e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));
    if stage == 0 {
        return args![this, 0x1234u32].to_vec();
    }

    e.call(0x00ca6810, &args![this, 0x1234u32]);
    let _order: Vec<u32> = e.call_log.as_ref().unwrap().iter().map(|c| c.0).collect();

    let _visited: Vec<u32> = strips_calls_to(e, 0x7000_0054)
        .iter()
        .map(|c| c[0])
        .collect();

    let bare = strips_shape(e);
    e.register_double(STRIPS_OBJECT_REGISTER_STREAMABLES, |_, _| strips_ret(0));
    args![bare, 0x1234u32].to_vec()
}

fn prepare_cinfo_initialiser_clears_the_words_and_sets_the_scale_vector(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let block = aligned_block(e, 0x30);
    for offset in [0u32, 4, 8, 0x10, 0x14, 0x18, 0x1c] {
        e.mem.set_u32(block + offset, 0xdead_beef);
    }
    args![block].to_vec()
}

fn prepare_last_index_of_a_byte_walks_down_from_the_end(e: &mut Engine, stage: u32) -> Vec<u32> {
    let data = e.mem.alloc(8);
    for (i, byte) in [5u8, 7, 5, 9].into_iter().enumerate() {
        e.mem.set_u8(data + i as u32, byte);
    }
    let array = e.mem.alloc(0x14);
    e.mem.set_u32(array + 0xc, data);
    e.mem.set_u32(array + 0x10, 4);
    if stage == 0 {
        return args![array, 5u32].to_vec();
    }

    e.call(0x00cb_c8f0, &args![array, 5u32]);
    if stage == 1 {
        return args![array, 9u32].to_vec();
    }

    e.call(0x00cb_c8f0, &args![array, 9u32]);
    if stage == 2 {
        return args![array, 7u32].to_vec();
    }

    e.call(0x00cb_c8f0, &args![array, 7u32]);
    if stage == 3 {
        return args![array, 1u32].to_vec();
    }

    e.call(0x00cb_c8f0, &args![array, 1u32]);
    e.mem.set_u32(array + 0x10, 0);
    args![array, 5u32].to_vec()
}

fn prepare_init_builds_the_havok_shape_in_an_aligned_block(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let raw = e.mem.alloc(0xe0) + 3;
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, move |_, _a| {
        strips_ret(raw)
    });
    e.register_double(MESH_SHAPE_CONSTRUCT, |_, _| strips_ret(0x7777));
    e.register_double(0x7000_008c, |_, _| strips_ret(0));
    e.register_double(STRIPS_HAVOK_RELEASE, |_, _| strips_ret(0));
    let seen = Rc::new(RefCell::new(0));
    let during = seen.clone();
    e.register_double(0x7000_00bc, move |e, _| {
        *during.borrow_mut() = e.mem.u32(word);
        strips_ret(0)
    });
    let this = strips_shape_with_slots(e, &[(0x8c, 0x7000_008c), (0xbc, 0x7000_00bc)]);
    args![this, 0x4242u32].to_vec()
}

fn prepare_pointer_wrapper_holds_a_counted_reference(e: &mut Engine, stage: u32) -> Vec<u32> {
    mesh_engine(e);
    let object = ni_object(e, 1, 0);
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this, 0x99);
    e.mem.set_u32(this + 4, 0x99);
    if stage == 0 {
        return args![this, object].to_vec();
    }

    e.call(0x00cc_baa0, &args![this, object]);

    let empty = e.mem.alloc(0x20);
    e.mem.set_u32(empty + 4, 0x99);
    args![empty, 0u32].to_vec()
}

fn prepare_sub_material_comes_from_the_part_table_or_from_the_shape(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (havok, _) = havok_with_parts(e, &[(0, 4, 0x21), (0, 4, 0x22)]);
    let this = shape(e);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    e.set(this, BhkPackedNiTriStripsShape::eMaterial, 0x1234_5645);
    if stage == 0 {
        return args![this, 0].to_vec();
    }

    e.call(0x00ca5540, &args![this, 0]);
    if stage == 1 {
        return args![this, 0x0100_0abc].to_vec();
    }

    e.call(0x00ca5540, &args![this, 0x0100_0abc]);
    if stage == 2 {
        return args![this, 0x0200_0000].to_vec();
    }

    e.call(0x00ca5540, &args![this, 0x0200_0000]);
    args![this, u32::MAX].to_vec()
}

fn prepare_release_wrappers_drops_references_and_deletes_at_zero(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_word, _) = engine_with_allocator(e);
    let log: Calls = Rc::default();
    record(e, WRAPPER_RELEASE_DELETE, 0, &log);
    let kept = vobject(e, 0x20, &[(4, WRAPPER_RELEASE_DELETE)]);
    let dying = vobject(e, 0x20, &[(4, WRAPPER_RELEASE_DELETE)]);
    e.register_double(LIST_INTERLOCKED_DECREMENT, move |_, a| {
        ret(if a[0] == dying + 4 { 0 } else { 1 })
    });
    let (this, _) = list(e, &[kept, dying, 0]);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c8_b310, &args![this]);

    e.mem.set_u32(this + 8, 0);
    args![this].to_vec()
}

fn prepare_sub_material_var_type_tests_bits_of_the_shape_or_of_a_part(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    strips_engine(e);
    let this = strips_shape(e);
    e.set(this, BhkNiTriStripsShape::eMaterial, 0x6);
    if stage == 0 {
        return args![this, 0xffff_ffffu32, 0x2u32].to_vec();
    }

    args![this, 0xffff_ffffu32, 0x1u32].to_vec()
}

fn prepare_update_without_a_holder_only_clears_the_first_update_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e, [0.0; 3]);
    e.mem.set_u8(s.this + 0x3c, 1);
    e.mem.set_u32(s.this + 8, 0);
    if stage == 0 {
        return args![s.this, 0.5f32].to_vec();
    }

    e.call(0x00cb_ccb0, &args![s.this, 0.5f32]);

    let hk = e.mem.alloc(0x40);
    let world = e.mem.alloc(0x20);
    e.mem.set_u32(hk + 0x18, world);
    e.mem.set_u32(s.this + 8, hk);
    e.mem.set_u8(s.this + 0x3c, 1);
    args![s.this, 0.5f32].to_vec()
}

fn prepare_update_at_rest_scales_the_velocity_and_writes_a_zero_force(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e, [1.0, 2.0, 3.0]);
    e.mem.set_u8(s.this + 0x3c, 1);
    if stage == 0 {
        return args![s.this, 0.5f32].to_vec();
    }

    e.call(0x00cb_ccb0, &args![s.this, 0.5f32]);
    let _ = (-0.25f64).exp() as f32;

    let _ = e.mem.u32(s.this + 8);

    e.mem.set_u32(s.holder + 8, 0);
    args![s.this, 0.5f32].to_vec()
}

fn prepare_update_adds_gravity_and_the_rotated_stick_force_and_activates(
    e: &mut Engine,
) -> Vec<u32> {
    let s = scene(e, [1.0, 2.0, 3.0]);
    e.mem.set_u8(GRAVITY_FLAG, 1);
    let target = e.mem.alloc(0x100);
    for row in 0..3u32 {
        e.mem.set_f32(target + 0x68 + row * 12 + row * 4, 1.0);
    }
    e.mem.set_u32(s.this + 0x10, target);
    e.mem.set_f32(s.this + 0x1c, 2.0);
    args![s.this, 0.5f32].to_vec()
}

fn prepare_update_finds_a_stick_point_and_pushes_neighbours_off_it(e: &mut Engine) -> Vec<u32> {
    let s = scene(e, [5.0, 6.0, 7.0]);

    let other = e.mem.alloc(0x40);
    e.mem.set_u32(other + 0x2c, 1);
    let owner = e.mem.alloc(0x40);
    let owner_table = e.mem.alloc(0x40);
    e.mem.set_u32(owner, owner_table);
    e.mem.set_u32(owner_table + 0x20, 0x0900_0020);
    record(e, 0x0900_0020, 0xb, &s.log);
    let item = e.mem.alloc(0x20);
    e.mem.set_u32(item + 0xc, owner);
    e.mem.set_u32(item + 0x14, s.body);
    e.mem.set_u32(item + 0x18, other);
    let points = e.mem.alloc(0x80);
    e.mem.set_u16(points + 4, 1);
    for (lane, value) in [3.0f32, 0.0, 4.0].into_iter().enumerate() {
        e.mem.set_f32(points + 0x30 + 4 * lane as u32, value);
    }
    for (lane, value) in [1.0f32, 0.0, 0.25].into_iter().enumerate() {
        e.mem.set_f32(points + 0x40 + 4 * lane as u32, value);
    }
    e.mem.set_u32(owner + 0x28, points);
    let bytes = e.mem.alloc(4);
    e.mem.set_u32(owner + 0xc, bytes);
    e.mem.set_u32(owner + 0x10, 1);
    record(e, CONTACT_COUNT, 1, &s.log);
    record(e, CONTACT_GET, item, &s.log);

    let other_holder = holder_with_vector(e, 0x0900_00e4, [0.5, 0.0, 0.0]);
    let neighbour = action_for(e, other_holder);
    let node = e.mem.alloc(8);
    e.mem.set_u32(node, neighbour);
    let target = e.mem.alloc(0x100);
    for row in 0..3u32 {
        e.mem.set_f32(target + 0x68 + row * 12 + row * 4, 1.0);
    }
    e.mem.set_u32(s.this + 0x10, target);
    e.mem.set_f32(s.this + 0x14, 2.0);
    e.mem.set_f32(s.this + 0x18, 3.0);
    e.register_double(CLONE_MAP_GET_AT, move |e, a| {
        e.mem.set_u32(a[2], node);
        ret(1)
    });
    args![s.this, 0.5f32].to_vec()
}

fn prepare_update_takes_the_player_reference_as_target_when_none_is_set(
    e: &mut Engine,
) -> Vec<u32> {
    let s = scene(e, [0.0; 3]);
    let property = e.mem.alloc(4);
    e.mem.set_u32(property, 1);
    record(e, GET_PROPERTY, property, &s.log);
    let reference = e.mem.alloc(0x10);
    let node = e.mem.alloc(0x20);
    e.mem.set_u32(reference + 8, node);
    record(e, STATIC_ACCESSOR, reference, &s.log);
    record(e, MAP_SET_AT, 0, &s.log);
    record(e, EXTENDED_MEMORY_MANAGER_ALLOCATE, 0, &s.log);
    let target = e.mem.alloc(0x100);
    e.mem.set_u32(node + 0x18, target);
    args![s.this, 0.5f32].to_vec()
}

fn prepare_update_keeps_the_property_holder_in_the_aligned_exe_frame(e: &mut Engine) -> Vec<u32> {
    let s = scene(e, [0.0; 3]);
    let property = e.mem.alloc(4);
    record(e, GET_PROPERTY, property, &s.log);

    let _ = e.next_stack_local(0xd0);
    args![s.this, 0.5f32].to_vec()
}

fn prepare_copy_cinfo_asks_the_havok_object_or_sets_the_default_scale(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(STRIPS_SHAPE_COPY_CINFO, |_, _| ret(0));
    e.register_double(HAVOK_COPY_CINFO, |_, _| ret(0));
    e.mem.set_f32(UNIT_SCALE, 1.5);
    let destination = aligned_block(e, 0x40);
    let this = shape(e);
    let havok = e.mem.alloc(0xb0);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    if stage == 0 {
        return args![this, destination].to_vec();
    }

    e.call(0x00ca5360, &args![this, destination]);

    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::NULL);
    e.mem.set_f32(destination + 8, 9.0);
    if stage == 1 {
        return args![this, destination].to_vec();
    }

    e.call(0x00ca5360, &args![this, destination]);

    e.mem.set_f32(destination + 0x1c, 7.0);
    args![0u32, destination].to_vec()
}

fn prepare_copy_cinfo_copies_the_scale_the_vector_and_the_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[STRIPS_SHAPE_COPY_CINFO]);
    let _ = log_slots(e, &[DELETE_SLOT]);
    let shape = e.mem.alloc(0x100);
    e.mem.set_u32(shape + 0xe4, 0x7fa0_0000);
    for lane in 0..4 {
        e.mem.set_u32(shape + 0x80 + 4 * lane, lane + 1);
    }
    let data = ni_object(e, 1, 0);
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 8, shape);
    e.mem.set_u32(this + 0x14, data);
    let old = ni_object(e, 1, DELETE_SLOT);
    let cinfo = e.mem.alloc(0x30);
    e.mem.set_u32(cinfo + 4, old);
    if stage == 0 {
        return args![this, cinfo].to_vec();
    }

    e.call(0x00cc_bce0, &args![this, cinfo]);

    args![this, cinfo].to_vec()
}

fn prepare_can_share_stops_at_the_first_refusal(e: &mut Engine, stage: u32) -> Vec<u32> {
    let log: Calls = Rc::default();
    record(e, SHAPE_CAN_SHARE, 1, &log);
    let yes = recording_wrapper(e, &[(0xd0, 0x0900_0360)], &log);
    let no = vobject(e, 0x20, &[(0xd0, 0x0900_0364)]);
    record(e, 0x0900_0364, 0, &log);
    let (this, _) = list(e, &[yes, no, yes]);
    if stage == 0 {
        return args![this, 0x42u32].to_vec();
    }

    e.call(0x00c8_b440, &args![this, 0x42u32]);

    let (all, _) = list(e, &[yes, yes]);
    if stage == 1 {
        return args![all, 0x42u32].to_vec();
    }

    e.call(0x00c8_b440, &args![all, 0x42u32]);

    record(e, SHAPE_CAN_SHARE, 0, &log);
    args![all, 0x42u32].to_vec()
}

fn prepare_copy_members_scales_the_four_lanes_of_the_cinfo_vector(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(LIST_SHAPE_COPY_MEMBERS, |_, _| ret(0));
    let cinfo = aligned_block(e, 0x30);
    for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
        e.mem.set_f32(cinfo + 0x10 + 4 * lane as u32, value);
    }
    e.register_double(0x7000_00b4, move |_, _| ret(cinfo));
    let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
    let process = e.mem.alloc(0x20);
    e.mem.set_f32(process + 0x10, 0.5);
    args![this, 0x4000u32, process].to_vec()
}

fn prepare_q_sub_material_takes_the_first_child_that_answers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log: Calls = Rc::default();
    let none = vobject(e, 0x20, &[(0xcc, 0x0900_0380)]);
    record(e, 0x0900_0380, 0, &log);
    let source = vobject(e, 0x20, &[(0xe0, 0x0900_0384)]);
    record(e, 0x0900_0384, 7, &log);
    let some = vobject(e, 0x20, &[(0xcc, 0x0900_0388)]);
    record(e, 0x0900_0388, source, &log);
    let (this, _) = list(e, &[none, some, none]);
    e.mem.set_u32(this + 0x10, 0x3f);
    if stage == 0 {
        return args![this, 0x1234u32].to_vec();
    }

    e.call(0x00c8_b540, &args![this, 0x1234u32]);

    let (blank, _) = list(e, &[none]);
    e.mem.set_u32(blank + 0x10, 0x3f);
    if stage == 1 {
        return args![blank, 1u32].to_vec();
    }

    e.call(0x00c8_b540, &args![blank, 1u32]);
    let (empty, _) = list(e, &[]);
    e.mem.set_u32(empty + 0x10, 0x25);
    if stage == 2 {
        return args![empty, 1u32].to_vec();
    }

    e.call(0x00c8_b540, &args![empty, 1u32]);

    record(e, 0x0900_0384, 0x24, &log);
    args![this, 1u32].to_vec()
}

fn prepare_display_geometry_builds_a_shape_for_each_part_from_runs_of_triangles(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_display_doubles(e);
    let allocated = Rc::new(RefCell::new(Vec::new()));
    let sink = allocated.clone();
    e.register_double(ARRAY_ALLOCATE, move |e, a| {
        let block = e.mem.alloc(a[0]);
        sink.borrow_mut().push(block);
        ret(block)
    });
    e.register_double(STRIPS_OPERATOR_DELETE, |_, _| ret(0));
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let (this, node) = display_scene(e);
    let colour = e.mem.alloc(0xc);
    for (index, value) in [0x3f00_0000u32, 0x3f80_0000, 0x4000_0000]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(colour + 4 * index as u32, value);
    }
    args![this, node, colour].to_vec()
}

fn prepare_display_geometry_of_a_shape_without_parts_only_frees_the_empty_array(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    e.register_double(STRIPS_OPERATOR_DELETE, |_, _| ret(0));
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let (havok, _) = havok_with_parts(e, &[]);
    let this = shape(e);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    args![this, 0x1000u32, 0x2000u32].to_vec()
}

fn prepare_display_geometry_starts_a_new_run_when_a_triangle_does_not_continue(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_display_doubles(e);
    e.register_double(ARRAY_ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(STRIPS_OPERATOR_DELETE, |_, _| ret(0));
    e.map(STRING_BLOCK, 0x20);
    e.mem.set_f32(DISPLAY_SCALE, 1.0);

    let (havok, data) = havok_with_parts(e, &[(0, 5, 0)]);
    let triangle_block = e.mem.alloc(8 * 3);
    for (index, (a, b, c)) in [(0u16, 1u16, 2u16), (0, 1, 3), (1, 3, 4)]
        .iter()
        .enumerate()
    {
        let record = triangle_block + 8 * index as u32;
        e.mem.set_u16(record, *a);
        e.mem.set_u16(record + 2, *b);
        e.mem.set_u16(record + 4, *c);
    }
    let vertex_block = e.mem.alloc(12 * 5);
    e.mem.set_u32(data + 8, 3);
    e.mem.set_u32(data + 0x14, triangle_block);
    e.mem.set_u32(data + 0x18, vertex_block);
    let this = shape(e);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    let node = object_with_slots(e, 0x40, &[(0xdc, 0x7000_00dc)]);
    let colour = e.mem.alloc(0xc);
    args![this, node, colour].to_vec()
}

fn prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e: &mut Engine, stage: u32) -> Vec<u32> {
    collision_engine(e);
    let this = collision_object(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00c6c1d0, &args![this]);
    let body = e.mem.alloc(0x20);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));

    let block = e.mem.alloc(0x200);
    e.mem.set_u32(body + 8, block);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00c6c1d0, &args![this]);

    let part = block + 0x10;
    e.mem.set_u8(part + 0x18, 1);
    e.mem.set_i8(part + 0x10, 0x70);
    let owner = part + 0x70;
    let (kind, _expected) = [(4, true), (5, true), (1, false), (6, false)][0];

    e.mem.set_u8(owner + 0xe8, kind);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x00c6c1d0, &args![this]);

    let (kind, _expected) = [(4, true), (5, true), (1, false), (6, false)][1];

    e.mem.set_u8(owner + 0xe8, kind);
    if stage == 3 {
        return args![this].to_vec();
    }

    e.call(0x00c6c1d0, &args![this]);

    let (kind, _expected) = [(4, true), (5, true), (1, false), (6, false)][2];

    e.mem.set_u8(owner + 0xe8, kind);
    if stage == 4 {
        return args![this].to_vec();
    }

    e.call(0x00c6c1d0, &args![this]);

    let (kind, _expected) = [(4, true), (5, true), (1, false), (6, false)][3];

    e.mem.set_u8(owner + 0xe8, kind);
    if stage == 5 {
        return args![this].to_vec();
    }

    e.call(0x00c6c1d0, &args![this]);

    e.mem.set_i8(part + 0x10, -8);
    e.mem.set_u8(part - 8 + 0xe8, 3);
    if stage == 6 {
        return args![this].to_vec();
    }

    e.call(0x00c6c1d0, &args![this]);

    e.mem.set_i8(part + 0x10, 0);
    e.mem.set_u8(part + 0xe8, 5);
    args![this].to_vec()
}

fn prepare_copy_members_scales_the_vector_and_shares_the_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[LIST_SHAPE_COPY_MEMBERS]);
    let cinfo = e.mem.alloc(0x30);
    let lanes = [
        2.0f32.to_bits(),
        0x7fa0_0001,
        3.0f32.to_bits(),
        0.5f32.to_bits(),
    ];
    for (lane, word) in lanes.iter().enumerate() {
        e.mem.set_u32(cinfo + 0x10 + 4 * lane as u32, *word);
    }
    e.register_double(SLOT_A, move |e, a| {
        e.mem.set_u8(a[1], 1);
        Ret {
            eax: cinfo,
            ..Ret::default()
        }
    });
    let data = ni_object(e, 1, 0);
    let this = extended_object_with_slots(e, &[(0xb4, SLOT_A)]);
    e.mem.set_u32(this + 0x14, data);
    let clone = e.mem.alloc(0x20);
    let context = e.mem.alloc(0x20);
    e.mem.set_u32(context + 0x10, 4.0f32.to_bits());
    if stage == 0 {
        return args![this, clone, context].to_vec();
    }

    e.call(0x00cc_bf00, &args![this, clone, context]);

    e.mem.set_u32(context + 0x10, 0x7fa0_0000);
    args![this, clone, context].to_vec()
}

fn prepare_create_cinfo_makes_the_info_once_and_fills_it_from_the_shape(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let raw = e.mem.alloc(0x60) + 5;
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, move |_, _a| ret(raw));
    e.register_double(STRIPS_SHAPE_COPY_CINFO, |_, _| ret(0));
    e.register_double(HAVOK_COPY_CINFO, |_, _| ret(0));
    let this = shape(e);
    let havok = e.mem.alloc(0xb0);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    let created = e.mem.alloc(4);
    e.mem.set_u8(created, 0xee);
    if stage == 0 {
        return args![this, created].to_vec();
    }

    let _ = e.call(0x00ca57a0, &args![this, created]).u32();

    let shift = 0x10 - (raw & 0xf);
    let _ = raw + shift;

    args![this, created].to_vec()
}

fn prepare_create_cinfo_without_a_havok_object_only_builds_the_block(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let raw = e.mem.alloc(0x60);
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, move |_, _| ret(raw));
    e.register_double(STRIPS_SHAPE_COPY_CINFO, |_, _| ret(0));
    let this = shape(e);
    let created = e.mem.alloc(4);
    args![this, created].to_vec()
}

fn prepare_get_viewer_strings_adds_both_names_and_formats_each_child(e: &mut Engine) -> Vec<u32> {
    let (_word, _) = engine_with_allocator(e);
    e.map(0x0126_8000, 0x1000);
    e.set_global(NAME_GLOBAL, 0x9100u32);
    let log: Calls = Rc::default();
    record(e, STRIPS_SHAPE_GET_VIEWER_STRINGS, 0, &log);
    record(e, COLLISION_NI_GET_VIEWER_STRING, 0x3000, &log);
    record(e, STRIPS_NI_GET_VIEWER_STRING_MATERIAL, 0x3001, &log);
    record(e, FORMAT_TEXT, 0, &log);
    e.register_double(COLLISION_STRINGS_SET_AT, |e, a| {
        let text = e.mem.u32(a[2]);
        e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
        let size = e.mem.u16(a[0] + 0xa);
        e.mem.set_u16(a[0] + 0xa, size + 1);
        Ret::default()
    });
    e.map(0x0900_1000, 0x100);
    let (this, _) = list(e, &[0, 0, 0]);
    let strings = e.mem.alloc(0x10);
    e.mem.set_u16(strings + 8, 8);
    args![this, strings].to_vec()
}

fn prepare_reset_sim_marks_collision_objects_and_walks_the_children_last_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    collision_engine(e);
    e.register_double(0x7000_0038, |_, a| collision_ret(a[0]));
    e.register_double(0x7000_000c, |_, a| collision_ret(a[0]));
    let collision = collision_object_with_slots(e, 0x20, &[(0x38, 0x7000_0038)]);

    let first = collision_object_with_slots(e, 0xc0, &[(0xc, 0x7000_000c)]);
    let second = collision_object_with_slots(e, 0xc0, &[(0xc, 0x7000_000c)]);
    let first_collision = collision_object_with_slots(e, 0x20, &[(0x38, 0x7000_0038)]);
    let second_collision = collision_object_with_slots(e, 0x20, &[(0x38, 0x7000_0038)]);
    e.mem.set_u32(first + 0x1c, first_collision);
    e.mem.set_u32(second + 0x1c, second_collision);
    let parent = collision_object_with_slots(e, 0xc0, &[(0xc, 0x7000_000c)]);
    e.mem.set_u32(parent + 0x1c, collision);
    let array = e.mem.alloc(8);
    e.mem.set_u32(array, first);
    e.mem.set_u32(array + 4, second);
    e.mem.set_u32(parent + 0xa0, array);
    e.mem.set_u16(parent + 0xa6, 2);
    if stage == 0 {
        return args![parent, false].to_vec();
    }

    e.call(0x00c6bd00, &args![parent, false]);

    if stage == 1 {
        return args![parent, true].to_vec();
    }

    e.call(0x00c6bd00, &args![parent, true]);

    let _walked: Vec<u32> = collision_calls_to(e, 0x7000_000c)
        .iter()
        .map(|c| c[0])
        .collect();
    args![0u32, true].to_vec()
}

fn prepare_create_cinfo_builds_the_block_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[COPY_CINFO]);
    e.map(CINFO_VECTOR_CONSTANT, 4);
    e.mem.set_u32(CINFO_VECTOR_CONSTANT, 0x3f80_0000);
    let word = scope_word(e);
    e.mem.set_u32(word, 0x33);
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 8, 0x4000);
    let created = e.mem.alloc(4);
    e.mem.set_u8(created, 9);
    if stage == 0 {
        return args![this, created].to_vec();
    }

    let _ = e.call(0x00cc_bfa0, &args![this, created]).u32();

    args![this, created].to_vec()
}

fn prepare_create_cinfo_without_a_havok_shape_is_not_filled(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[COPY_CINFO]);
    e.map(CINFO_VECTOR_CONSTANT, 4);
    let this = e.mem.alloc(0x20);
    let created = e.mem.alloc(4);
    args![this, created].to_vec()
}

fn prepare_save_binary_writes_the_scale_and_the_vector_then_links_the_shape_data(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    e.register_double(STRIPS_SHAPE_SAVE_BINARY, |_, _| ret(0));
    e.register_double(0x7000_00b4, |e, a| {
        e.mem.set_u8(a[1], 1);
        ret(0)
    });
    e.register_double(0x7000_00a4, |_, _| ret(0));
    e.register_double(0x7000_0030, |_, _| ret(0));
    let written = Rc::new(RefCell::new(Vec::new()));
    let sink = written.clone();
    e.register_double(0x7000_000c, move |e, a| {
        sink.borrow_mut()
            .push((a[2], e.mem.u32(a[1]), e.mem.u32(a[3])));
        ret(a[2])
    });
    let stream = object_with_slots(e, 0x260, &[(0x30, 0x7000_0030)]);
    let io = e.mem.alloc(0x20);
    e.mem.set_u32(io + 0xc, 0x7000_000c);
    e.mem.set_u32(io + 4, 10);
    e.mem.set_u32(stream + 0x250, io);
    let (havok, _data) = havok_with_parts(e, &[]);
    e.mem.set_u32(havok + 0xa0, 0x7f80_0001);
    e.mem.set_u32(havok + 0x90, 0x1234);
    let this = shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa4, 0x7000_00a4)]);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    args![this, stream].to_vec()
}

fn prepare_set_target_object_makes_the_list_once_and_adds_the_action(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    liquid_engine(e);
    let log: Calls = Rc::default();
    let head = e.mem.alloc(8);
    record(e, EXTENDED_MEMORY_MANAGER_ALLOCATE, head, &log);
    record(e, MAP_SET_AT, 0, &log);
    let found = Rc::new(std::cell::Cell::new(0u32));
    let lookup = Rc::clone(&found);
    e.register_double(CLONE_MAP_GET_AT, move |e, a| {
        e.mem.set_u32(a[2], lookup.get());
        ret(1)
    });
    let this = e.mem.alloc(0x40);
    let word = e.tls() + SCOPE;
    e.mem.set_u32(word, 0x77);
    e.mem.set_u32(head, 0x1111);
    if stage == 0 {
        return args![this, 0x4444u32].to_vec();
    }

    e.call(0x00cb_cbd0, &args![this, 0x4444u32]);

    let list = e.mem.alloc(8);
    e.mem.set_u32(list + 4, 0x2222);
    found.set(list);
    if stage == 1 {
        return args![this, 0x4444u32].to_vec();
    }

    e.call(0x00cb_cbd0, &args![this, 0x4444u32]);

    let _ = log.borrow().len();
    if stage == 2 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00cb_cbd0, &args![this, 0u32]);

    found.set(0);
    record(e, EXTENDED_MEMORY_MANAGER_ALLOCATE, 0, &log);
    args![this, 0x5555u32].to_vec()
}

fn prepare_save_binary_writes_the_scale_the_vector_and_the_data(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[STRIPS_SHAPE_SAVE_BINARY]);
    let _ = log_slots(e, &[SLOT_B, SLOT_C]);
    e.register_double(SLOT_A, move |e, a| {
        e.mem.set_u8(a[1], 1);
        Ret::default()
    });
    let s = test_stream(e, vec![]);
    let stream_vtable = e.mem.u32(s.stream);
    e.mem.set_u32(stream_vtable + 0x30, SLOT_C);
    let shape = e.mem.alloc(0x100);
    e.mem.set_u32(shape + 0xe4, 0x7fa0_0000);
    for lane in 0..4 {
        e.mem.set_u32(shape + 0x80 + 4 * lane, lane + 1);
    }
    let data = e.mem.alloc(0x10);
    let this = extended_object_with_slots(e, &[(0xb4, SLOT_A), (0xa4, SLOT_B)]);
    e.mem.set_u32(this + 8, shape);
    e.mem.set_u32(this + 0x14, data);
    args![this, s.stream].to_vec()
}

fn prepare_copy_non_null_word_ignores_a_null_word_and_fills_an_empty_head(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, source) = list_fixture(e, 0, 0x77, 0);
    if stage == 0 {
        return args![this, source].to_vec();
    }

    e.call(0x00cb_c7b0, &args![this, source]);

    let (this, source) = list_fixture(e, 0, 0x77, 0x55);
    args![this, source].to_vec()
}

fn prepare_copy_non_null_word_pushes_the_old_head_on_a_new_node(e: &mut Engine) -> Vec<u32> {
    let node = e.mem.alloc(8);
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, move |_, _a| Ret {
        eax: node,
        ..Ret::default()
    });
    let (this, source) = list_fixture(e, 0x11, 0x77, 0x55);
    args![this, source].to_vec()
}

fn prepare_copy_members_replaces_the_shapes_that_cannot_be_shared(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log: Calls = Rc::default();
    record(e, LIST_SHAPE_COPY_MEMBERS, 0, &log);

    let shared = vobject(e, 0x20, &[(0xd0, 0x0900_0310)]);
    record(e, 0x0900_0310, 1, &log);
    let clone_hk = e.mem.alloc(0x10);
    let clone = e.mem.alloc(0x10);
    e.mem.set_u32(clone + 8, clone_hk);
    let second = vobject(e, 0x20, &[(0xd0, 0x0900_0314), (0x48, 0x0900_0318)]);
    record(e, 0x0900_0314, 0, &log);
    record(e, 0x0900_0318, clone, &log);
    let third = vobject(e, 0x20, &[(0xd0, 0x0900_0314), (0x48, 0x0900_031c)]);
    record(e, 0x0900_031c, 0, &log);
    let mut entries = Vec::new();
    for wrapper in [shared, second, third, 0] {
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry + 8, wrapper);
        entries.push(entry);
    }
    entries.push(0);
    let data = e.mem.alloc(0x20);
    for (i, entry) in entries.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *entry);
    }
    let info = e.mem.alloc(0x20);
    e.mem.set_u32(info + 4, data);
    e.mem.set_u32(info + 8, 5);
    let this = vobject(e, 0x14, &[(0xb4, 0x0900_0320)]);
    e.register_double(0x0900_0320, move |_, _| ret(info));
    if stage == 0 {
        return args![this, 0x1000u32, 0x77u32].to_vec();
    }

    e.call(0x00c8_b000, &args![this, 0x1000u32, 0x77u32]);

    e.mem.set_u32(info + 8, 0);
    args![this, 0x1000u32, 0x78u32].to_vec()
}

fn prepare_viewer_strings_list_the_first_five_and_the_last_three_parts(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    e.mem.set_u32(STRIPS_CLASS_RTTI, 0x5151_0001);
    strips_install_string_array_doubles(e);
    e.register_double(STRIPS_SHAPE_GET_VIEWER_STRINGS, |_, _| strips_ret(0));
    e.register_double(COLLISION_NI_GET_VIEWER_STRING, |_, _| strips_ret(0xa000));
    e.register_double(STRIPS_NI_GET_VIEWER_STRING_NUMBER, |_, a| {
        strips_ret(a[0] + a[1])
    });
    e.register_double(STRIPS_NI_GET_VIEWER_STRING_MATERIAL, |_, a| {
        strips_ret(a[0] + a[1] + 0x1000)
    });
    let part_words = Rc::new(RefCell::new(Vec::new()));
    let seen_words = part_words.clone();
    e.register_double(STRIPS_PART_ADD_VIEWER_STRINGS, move |e, a| {
        seen_words.borrow_mut().push(e.mem.u32(a[0]));
        strips_ret(0)
    });
    let parts: Vec<(u32, u32)> = (0..9u16)
        .map(|index| (strips_data(e, index, 0), 0xa0 + u32::from(index)))
        .collect();
    let havok = strips_havok_with_parts(e, &parts);
    let this = strips_shape(e);
    e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));
    let strings = strips_strings_fixture(e, 40);
    args![this, strings].to_vec()
}

fn prepare_viewer_strings_for_a_small_shape_list_every_part(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    strips_install_string_array_doubles(e);
    e.register_double(STRIPS_SHAPE_GET_VIEWER_STRINGS, |_, _| strips_ret(0));
    e.register_double(COLLISION_NI_GET_VIEWER_STRING, |_, _| strips_ret(0xa000));
    e.register_double(STRIPS_NI_GET_VIEWER_STRING_NUMBER, |_, a| {
        strips_ret(a[0] + a[1])
    });
    e.register_double(STRIPS_NI_GET_VIEWER_STRING_MATERIAL, |_, a| {
        strips_ret(a[0] + a[1] + 0x1000)
    });
    let seen = Rc::new(RefCell::new(Vec::new()));
    let words = seen.clone();
    e.register_double(STRIPS_PART_ADD_VIEWER_STRINGS, move |e, a| {
        words.borrow_mut().push(e.mem.u32(a[0]));
        strips_ret(0)
    });
    let data = strips_data(e, 2, 0);
    let havok = strips_havok_with_parts(e, &[(data, 0xb1), (0, 0xb2)]);
    let this = strips_shape(e);
    e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));

    let strings = strips_strings_fixture(e, 2);
    let room = e.mem.alloc(0x100);
    e.mem.set_u32(strings + 4, room);
    args![this, strings].to_vec()
}

fn prepare_destructor_clears_the_shape_entries_and_releases_the_data(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[EXTENDED_SERIALIZABLE_KILL, BASE_DESTRUCT]);
    let _ = log_slots(e, &[DELETE_SLOT]);
    let shape = e.mem.alloc(0x100);
    let entries = e.mem.alloc(0xc0);
    for offset in [0x14, 0x74] {
        e.mem.set_u32(entries + offset, 0x99);
    }
    e.mem.set_u32(shape + 0xb4, entries);
    e.mem.set_u32(shape + 0xb8, 2);
    let data = ni_object(e, 1, DELETE_SLOT);
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 8, shape);
    e.mem.set_u32(this + 0x14, data);
    e.mem.set_u32(COUNT_SHAPE, 5);
    args![this].to_vec()
}

fn prepare_destructor_leaves_the_entries_alone_without_any_and_keeps_a_shared_data(
    e: &mut Engine,
) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[EXTENDED_SERIALIZABLE_KILL, BASE_DESTRUCT]);
    let _ = log_slots(e, &[DELETE_SLOT]);
    let shape = e.mem.alloc(0x100);
    let entries = e.mem.alloc(0xc0);
    e.mem.set_u32(entries + 0x14, 0x99);
    e.mem.set_u32(shape + 0xb4, entries);
    let data = ni_object(e, 2, DELETE_SLOT);
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 8, shape);
    e.mem.set_u32(this + 0x14, data);
    args![this].to_vec()
}

fn prepare_synchronize_rec_updates_marked_nodes_and_their_children(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    collision_engine(e);
    e.register_double(0x7000_0038, |_, a| collision_ret(a[0]));
    e.register_double(0x7000_000c, |_, a| collision_ret(a[0]));
    e.register_double(0x7000_00b8, |_, _| collision_ret(0));
    e.register_double(0x7000_00bc, |_, _| collision_ret(0));
    e.register_double(NI_AV_OBJECT_PREPARE_UPDATE, |_, _| collision_ret(0));
    let slots = [(0xc, 0x7000_000c), (0xb8, 0x7000_00b8), (0xbc, 0x7000_00bc)];
    let collision = collision_object_with_slots(e, 0x20, &[(0x38, 0x7000_0038)]);
    let child = collision_object_with_slots(e, 0xc0, &slots);
    let parent = collision_object_with_slots(e, 0xc0, &slots);
    e.mem.set_u32(parent + 0x1c, collision);
    let array = e.mem.alloc(4);
    e.mem.set_u32(array, child);
    e.mem.set_u32(parent + 0xa0, array);
    e.mem.set_u16(parent + 0xa6, 1);
    if stage == 0 {
        return args![parent, 0u32].to_vec();
    }

    e.call(0x00c6c110, &args![parent, 0u32]);

    let _updated: Vec<u32> = collision_calls_to(e, 0x7000_00b8)
        .iter()
        .map(|c| c[0])
        .collect();

    let _finished: Vec<u32> = collision_calls_to(e, 0x7000_00bc)
        .iter()
        .map(|c| c[0])
        .collect();

    let plain = collision_object_with_slots(e, 0xc0, &slots);
    if stage == 1 {
        return args![plain, 0x100u32].to_vec();
    }

    e.call(0x00c6c110, &args![plain, 0x100u32]);
    if stage == 2 {
        return args![plain, 0x101u32].to_vec();
    }

    e.call(0x00c6c110, &args![plain, 0x101u32]);
    args![0u32, 1u32].to_vec()
}

fn prepare_set_rigid_body_name_assigns_the_node_name_through_the_accessor(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    collision_engine(e);
    e.register_double(0x7000_0038, |_, a| collision_ret(a[0]));
    e.register_double(0x7000_000c, |_, a| collision_ret(a[0]));
    e.register_double(STRING_PTR_ASSIGN, |_, _| collision_ret(0));
    let owner_part = e.mem.alloc(0x100);
    let accessor = e.mem.alloc(0x10);
    e.mem.set_u32(accessor + 8, owner_part);
    e.register_double(STATIC_ACCESSOR, move |_, _| collision_ret(accessor));
    let collision = collision_object_with_slots(e, 0x20, &[(0x38, 0x7000_0038)]);
    e.mem.set_u32(collision + 0x10, 0x4444);
    let child = collision_object_with_slots(e, 0xc0, &[(0xc, 0x7000_000c)]);
    e.mem.set_u32(child + 8, 0x6666);
    e.mem.set_u32(child + 0x1c, collision);
    let node = collision_object_with_slots(e, 0xc0, &[(0xc, 0x7000_000c)]);
    e.mem.set_u32(node + 8, 0x5555);
    let array = e.mem.alloc(4);
    e.mem.set_u32(array, child);
    e.mem.set_u32(node + 0xa0, array);
    e.mem.set_u16(node + 0xa6, 1);
    if stage == 0 {
        return args![node].to_vec();
    }

    e.call(0x00c6c210, &args![node]);

    e.register_double(STATIC_ACCESSOR, |_, _| collision_ret(0));
    if stage == 1 {
        return args![node].to_vec();
    }

    e.call(0x00c6c210, &args![node]);
    args![0u32].to_vec()
}

fn prepare_destruct_takes_the_action_out_of_the_target_list_and_drops_an_emptied_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    liquid_engine(e);
    e.set_global(COUNT_LIQUID_ACTION, 3u32);
    let log: Calls = Rc::default();
    record(e, EXTENDED_SERIALIZABLE_KILL, 0, &log);
    record(e, UNARY_DESTRUCT, 0, &log);
    record(e, MAP_REMOVE_AT, 0, &log);
    record(e, LIST_CLEAR, 0, &log);
    record(e, LIQUID_POOL_FREE, 0, &log);
    let this = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x10, 0x4444);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, this);
    e.register_double(CLONE_MAP_GET_AT, move |e, a| {
        e.mem.set_u32(a[2], list);
        ret(1)
    });
    let word = e.tls() + SCOPE;
    e.mem.set_u32(word, 0x77);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00cb_c920, &args![this]);

    let other = e.mem.alloc(8);
    let list2 = e.mem.alloc(8);
    e.mem.set_u32(list2, this);
    e.mem.set_u32(list2 + 4, other);
    e.mem.set_u32(other, 0x99);
    e.register_double(CLONE_MAP_GET_AT, move |e, a| {
        e.mem.set_u32(a[2], list2);
        ret(1)
    });
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00cb_c920, &args![this]);

    e.mem.set_u32(this + 0x10, 0);
    let _ = log.borrow().len();
    args![this].to_vec()
}

fn prepare_sub_part_save_writes_what_load_reads(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    let s = test_stream(e, vec![]);
    let this = e.mem.alloc(0x20);
    let vertices = e.mem.alloc(0x20);
    let indices = e.mem.alloc(0x10);
    let block = e.mem.alloc(0x20);
    e.mem.write(vertices, &words(&[1, 2, 3, 4, 5, 6]));
    e.mem.write(indices, &[1, 0, 2, 0, 3, 0]);
    e.mem.set_u32(block, 0xa1);
    e.mem.set_u32(block + 4, 0xb2);
    e.mem.set_u32(this, 2);
    e.mem.set_u32(this + 4, vertices);
    e.mem.set_u32(this + 8, 1);
    e.mem.set_u32(this + 0xc, indices);
    e.mem.set_u32(this + 0x10, block);
    args![this, s.stream].to_vec()
}

fn prepare_copy_members_without_a_world_object_only_copies_the_flags(e: &mut Engine) -> Vec<u32> {
    collision_engine(e);
    e.register_double(COLLISION_BASE_COPY_MEMBERS, |_, _| collision_ret(0));
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x61);
    let destination = collision_object(e);
    args![this, destination, 0x1000u32].to_vec()
}

fn prepare_copy_members_uses_the_existing_clone_or_makes_one_variant_0(e: &mut Engine) -> Vec<u32> {
    let found = [true, false][0];

    collision_engine(e);
    e.register_double(COLLISION_BASE_COPY_MEMBERS, |_, _| collision_ret(0));
    e.register_double(EMPTY_LOCK, |_, _| collision_ret(0));
    collision_properties(e);
    e.register_double(DELETE, |_, _| collision_ret(0));
    e.register_double(0x7000_0048, |e, _| collision_ret(e.mem.u32(0x7777_0000)));
    e.map(0x7777_0000, 4);
    let existing = e.mem.alloc(0x20);
    let created = e.mem.alloc(0x20);
    e.mem.set_u32(0x7777_0000, created);
    e.register_double(CLONE_MAP_GET_AT, move |e, a| {
        if found {
            e.mem.set_u32(a[2], existing);
        }
        collision_ret(u32::from(found))
    });
    e.register_double(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.call(COLLISION_INTERLOCKED_INCREMENT, &args![a[1] + 4]);
        collision_ret(a[0])
    });
    let body = collision_object_with_slots(e, 0x20, &[(4, DELETE), (0x48, 0x7000_0048)]);
    e.mem.set_u32(body + 4, 1);
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x55);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
    let destination = collision_object(e);
    let map = 0x5151_0000u32;
    let process = e.mem.alloc(8);
    e.mem.set_u32(process, map);
    args![this, destination, process].to_vec()
}

fn prepare_copy_members_uses_the_existing_clone_or_makes_one_variant_1(e: &mut Engine) -> Vec<u32> {
    let found = [true, false][1];

    collision_engine(e);
    e.register_double(COLLISION_BASE_COPY_MEMBERS, |_, _| collision_ret(0));
    e.register_double(EMPTY_LOCK, |_, _| collision_ret(0));
    collision_properties(e);
    e.register_double(DELETE, |_, _| collision_ret(0));
    e.register_double(0x7000_0048, |e, _| collision_ret(e.mem.u32(0x7777_0000)));
    e.map(0x7777_0000, 4);
    let existing = e.mem.alloc(0x20);
    let created = e.mem.alloc(0x20);
    e.mem.set_u32(0x7777_0000, created);
    e.register_double(CLONE_MAP_GET_AT, move |e, a| {
        if found {
            e.mem.set_u32(a[2], existing);
        }
        collision_ret(u32::from(found))
    });
    e.register_double(NI_POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.call(COLLISION_INTERLOCKED_INCREMENT, &args![a[1] + 4]);
        collision_ret(a[0])
    });
    let body = collision_object_with_slots(e, 0x20, &[(4, DELETE), (0x48, 0x7000_0048)]);
    e.mem.set_u32(body + 4, 1);
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x55);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(body));
    let destination = collision_object(e);
    let map = 0x5151_0000u32;
    let process = e.mem.alloc(8);
    e.mem.set_u32(process, map);
    args![this, destination, process].to_vec()
}

fn prepare_data_load_builds_the_array_and_loads_each_sub_part(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[VECTOR_CONSTRUCTOR_ITERATOR, SUBPART_LOAD]);
    let s = test_stream(e, vec![words(&[2])]);
    let word = scope_word(e);
    e.mem.set_u32(word, 0x33);
    let this = e.mem.alloc(0x10);
    args![this, s.stream].to_vec()
}

fn prepare_data_load_with_no_sub_parts_loads_none(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[VECTOR_CONSTRUCTOR_ITERATOR, SUBPART_LOAD]);
    let s = test_stream(e, vec![words(&[0])]);
    let this = e.mem.alloc(0x10);
    args![this, s.stream].to_vec()
}

fn prepare_data_load_with_a_failed_allocation_keeps_no_array(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    noop(e, &[VECTOR_CONSTRUCTOR_ITERATOR, SUBPART_LOAD]);
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, |_, _| Ret::default());
    let s = test_stream(e, vec![words(&[2])]);
    let this = e.mem.alloc(0x10);
    args![this, s.stream].to_vec()
}

fn prepare_copy_cinfo_fills_both_arrays_from_the_children(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (_, _) = engine_with_allocator(e);
    let log: Calls = Rc::default();
    array_doubles(e, &log);
    record(e, STRIPS_SHAPE_COPY_CINFO, 0, &log);
    let (this, shape) = list(e, &[0x10, 0x20]);
    let children = e.mem.u32(shape + 0x18);
    let _ = e.mem.u32(children);
    let _ = e.mem.u32(children + 0x10);
    e.register_double(SUB_FIRST_KEY, |_, _| ret(100));
    e.register_double(SUB_NEXT_KEY, move |_, a| ret(a[1] + 1));
    e.register_double(SUB_WORD, |_, a| ret(a[1] * 2));
    let info = e.mem.alloc(0x20);
    e.mem.set_u32(info + 0xc, 0x8000_0000);
    e.mem.set_u32(info + 0x18, 0x8000_0000);
    if stage == 0 {
        return args![this, info].to_vec();
    }

    e.call(0x00c8_b8a0, &args![this, info]);

    let _ = e.mem.u32(info + 4);
    let _ = e.mem.u32(info + 0x10);

    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(info + 0xc, 0x4);
    e.mem.set_u32(info + 0x18, 0x4);
    args![this, info].to_vec()
}

fn prepare_set_world_object_moves_the_property_and_the_references(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    collision_engine(e);
    e.register_double(EMPTY_LOCK, |_, _| collision_ret(0));
    collision_properties(e);
    e.register_double(DELETE, |_, _| collision_ret(0));
    let old_havok = e.mem.alloc(0x80);
    let new_havok = e.mem.alloc(0x80);
    let old = collision_object_with_slots(e, 0x20, &[(4, DELETE)]);
    let new = collision_object_with_slots(e, 0x20, &[(4, DELETE)]);
    e.mem.set_u32(old + 4, 1);
    e.mem.set_u32(old + 8, old_havok);
    e.mem.set_u32(new + 8, new_havok);
    let this = collision_object(e);
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(old));
    e.call(
        ADD_PROPERTY,
        &args![old_havok, COLLISION_CLASS_RTTI, this, 0u32],
    );
    if stage == 0 {
        return args![this, old].to_vec();
    }

    e.call(0x00c6b980, &args![this, old]);
    if stage == 1 {
        return args![this, new].to_vec();
    }

    e.call(0x00c6b980, &args![this, new]);
    let _ = collision_calls_to(e, REMOVE_PROPERTY);

    let _locks: Vec<u32> = collision_calls_to(e, EMPTY_LOCK)
        .iter()
        .map(|c| c[0])
        .collect();
    args![this, 0u32].to_vec()
}

fn prepare_create_cinfo_aligns_the_block_fills_it_and_copies_from_the_action(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    liquid_engine(e);
    e.set_global(0x0103_0020, 1.0f32);
    e.set_global(0x0101_e580, 2.0f32);
    e.set_global(0x0101_e6ec, 3.0f32);
    let block = e.mem.alloc(0x40) + 4;
    let log: Calls = Rc::default();
    record(e, EXTENDED_MEMORY_MANAGER_ALLOCATE, block, &log);
    record(e, UNARY_COPY_CINFO, 0, &log);
    let this = e.mem.alloc(0x40);
    e.mem.set_f32(this + 0x14, 10.0);
    e.mem.set_f32(this + 0x18, 11.0);
    e.mem.set_f32(this + 0x1c, 12.0);
    e.mem.set_f32(this + 0x20, 13.0);
    let created = e.mem.alloc(4);
    let word = e.tls() + SCOPE;
    e.mem.set_u32(word, 0x77);
    if stage == 0 {
        return args![this, created].to_vec();
    }

    let _ = e.call(0x00cb_cad0, &args![this, created]).u32();
    let _ = 0x10 - (block & 0xf);

    if stage == 1 {
        return args![this, created].to_vec();
    }

    e.call(0x00cb_cad0, &args![this, created]);

    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 8, 0x5000);
    args![this, created].to_vec()
}

fn prepare_create_cinfo_makes_the_info_once_and_fills_it_from_the_havok_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    strips_engine(e);
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let raw = e.mem.alloc(0x60) + 5;
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, move |_, _a| {
        strips_ret(raw)
    });
    e.register_double(STRIPS_SHAPE_COPY_CINFO, |_, _| strips_ret(0));
    e.register_double(MESH_SHAPE_COPY_SCALE, |_, _| strips_ret(0));
    let this = strips_shape(e);
    let havok = e.mem.alloc(0x20);
    e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));
    let created = e.mem.alloc(4);
    e.mem.set_u8(created, 0xee);
    if stage == 0 {
        return args![this, created].to_vec();
    }

    let _ = e.call(0x00ca6d40, &args![this, created]).u32();

    let shift = 0x10 - (raw & 0xf);
    let _ = raw + shift;

    args![this, created].to_vec()
}

fn prepare_strips_create_cinfo_without_a_havok_object_only_builds_the_block(
    e: &mut Engine,
) -> Vec<u32> {
    strips_engine(e);
    let raw = e.mem.alloc(0x60);
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, move |_, _| {
        strips_ret(raw)
    });
    let this = strips_shape(e);
    let created = e.mem.alloc(4);
    args![this, created].to_vec()
}

fn prepare_create_cinfo_resets_the_scale_when_copying_removed_the_havok_object(
    e: &mut Engine,
) -> Vec<u32> {
    strips_engine(e);
    let raw = e.mem.alloc(0x60);
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, move |_, _| {
        strips_ret(raw)
    });
    e.register_double(STRIPS_SHAPE_COPY_CINFO, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        e.mem.set_f32(a[1] + 0x24, 5.0);
        strips_ret(0)
    });
    let this = strips_shape(e);
    e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(0x4444));
    let created = e.mem.alloc(4);
    args![this, created].to_vec()
}

fn prepare_build_display_geometry_attaches_a_node_for_each_strips_part(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    e.map(STRIPS_STRING_BLOCK, 0x20);
    e.mem.set_u32(STRIPS_STRING_BLOCK, 5);
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);

    let strips_class = e.mem.alloc(8);
    let outer = e.mem.alloc(8);
    e.mem.set_u32(strips_class + 4, NI_TRI_STRIPS_RTTI);
    e.mem.set_u32(outer + 4, strips_class);
    let other_class = e.mem.alloc(8);
    e.register_double(0x7000_0008, move |e, a| {
        strips_ret(if e.mem.u32(a[0] + 0x1c) == 1 {
            outer
        } else {
            other_class
        })
    });
    let strips = strips_object_with_slots(e, 0x40, &[(8, 0x7000_0008)]);
    e.mem.set_u32(strips + 0x1c, 1);
    e.mem.set_u16(strips + 0xc, 5 << 6);
    let plain = strips_object_with_slots(e, 0x40, &[(8, 0x7000_0008)]);
    let havok = strips_havok_with_parts(e, &[(strips, 0), (plain, 0), (0, 0)]);
    e.mem.set_f32(havok + 0x80, -2.0);
    let display = e.mem.alloc(0xd0);
    e.register_double(COLLISION_OPERATOR_NEW, |e, a| strips_ret(e.mem.alloc(a[0])));
    e.register_double(NI_TRI_STRIPS_CONSTRUCT, move |_, _| strips_ret(display));
    e.register_double(COLLISION_FIXED_STRING_CREATE, |_, _| {
        strips_ret(STRIPS_STRING_HANDLE)
    });
    e.register_double(COLLISION_SET_NAME, |_, _| strips_ret(0));
    e.register_double(PREPARE_DEBUG_GEOMETRY, |_, _| strips_ret(0));
    e.register_double(0x7000_00dc, |_, _| strips_ret(0));
    let node = strips_object_with_slots(e, 0x40, &[(0xdc, 0x7000_00dc)]);
    let this = strips_shape(e);
    e.set(this, BhkNiTriStripsShape::phkObject, Ptr::new(havok));
    args![this, node, 0x99u32].to_vec()
}

fn prepare_build_display_geometry_does_nothing_without_parts(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let this = strips_shape(e);
    args![this, 0x1000u32, 0u32].to_vec()
}

fn prepare_resizing_up_copies_the_elements_and_zeroes_the_rest(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_resize_doubles(e);
    let array = ushort_array(e, 2, &[7, 0]);
    let _ = e.mem.u32(array + 4);
    args![array, 5u32].to_vec()
}

fn prepare_resizing_down_zeroes_and_counts_out_the_dropped_elements(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_resize_doubles(e);
    let array = ushort_array(e, 6, &[1, 0, 3, 4]);
    let _ = e.mem.u32(array + 4);
    args![array, 2u32].to_vec()
}

fn prepare_resizing_to_the_capacity_does_nothing(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_resize_doubles(e);
    let array = ushort_array(e, 4, &[1, 2]);
    args![array, 4u32].to_vec()
}

fn prepare_resizing_to_zero_drops_the_data(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_resize_doubles(e);
    let array = ushort_array(e, 4, &[5, 6]);
    let _ = e.mem.u32(array + 4);
    args![array, 0u32].to_vec()
}

fn prepare_viewer_strings_list_the_class_the_count_and_at_most_five_parts(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    e.mem.set_u32(CLASS_RTTI, 0x5151_0001);
    install_string_array_doubles(e);
    e.register_double(STRIPS_SHAPE_GET_VIEWER_STRINGS, |_, _| ret(0));
    e.register_double(COLLISION_NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
    e.register_double(STRIPS_NI_GET_VIEWER_STRING_NUMBER, |_, a| ret(a[0] + a[1]));
    e.register_double(STRIPS_NI_GET_VIEWER_STRING_MATERIAL, |_, a| {
        ret(a[0] + a[1] + 0x1000)
    });
    let part_words = Rc::new(RefCell::new(Vec::new()));
    let seen_words = part_words.clone();
    e.register_double(STRIPS_PART_ADD_VIEWER_STRINGS, move |e, a| {
        seen_words.borrow_mut().push(e.mem.u32(a[0]));
        ret(0)
    });
    let parts: Vec<(u32, u32, u32)> = (0..7).map(|index| (0xa0 + index, 3, index)).collect();
    let (havok, _) = havok_with_parts(e, &parts);
    let this = shape(e);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    let strings = strings_fixture(e, 40);
    args![this, strings].to_vec()
}

fn prepare_viewer_strings_of_a_shape_without_parts_stop_after_the_count(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_string_array_doubles(e);
    e.register_double(STRIPS_SHAPE_GET_VIEWER_STRINGS, |_, _| ret(0));
    e.register_double(COLLISION_NI_GET_VIEWER_STRING, |_, _| ret(0xa000));
    e.register_double(STRIPS_NI_GET_VIEWER_STRING_NUMBER, |_, a| ret(a[0] + a[1]));
    let (havok, _) = havok_with_parts(e, &[]);
    let this = shape(e);
    e.set(this, BhkPackedNiTriStripsShape::phkObject, Ptr::new(havok));
    let strings = strings_fixture(e, 8);
    args![this, strings].to_vec()
}

fn prepare_add_viewer_strings_lists_the_flags_and_the_world_object(e: &mut Engine) -> Vec<u32> {
    collision_engine(e);
    let context = e.tls() + COLLISION_THREAD_CONTEXT;
    e.mem.set_u32(context, 0x31);
    e.mem.set_u32(COLLISION_CLASS_RTTI, 0x5151_0001);
    e.register_double(BASE_ADD_VIEWER_STRINGS, |_, _| collision_ret(0));
    e.register_double(COLLISION_NI_GET_VIEWER_STRING, |_, _| collision_ret(0xa000));
    e.register_double(FORMAT_TEXT, |_, _| collision_ret(0));
    e.register_double(NI_GET_VIEWER_STRING_TEXT, |_, _| collision_ret(0xb000));

    e.register_double(NI_GET_VIEWER_STRING_BOOL, |_, a| collision_ret(a[0]));
    e.register_double(COLLISION_STRINGS_GROW, |_, _| collision_ret(0));
    let stored = Rc::new(RefCell::new(Vec::new()));
    let seen = stored.clone();
    e.register_double(COLLISION_STRINGS_SET_AT, move |e, a| {
        seen.borrow_mut().push(e.mem.u32(a[2]));
        collision_ret(0)
    });
    e.register_double(0x7000_00b4, |_, _| collision_ret(1));
    let scene = e.mem.alloc(0x100);
    e.mem.set_f32(scene + 0x80, -0.5);
    let this = collision_object_with_slots(e, 0x14, &[(0xb4, 0x7000_00b4)]);
    let this = Ptr::<BhkNiCollisionObject>::new(this);
    e.set(this, BhkNiCollisionObject::m_uFlags, 0x45);
    e.set(this, BhkNiCollisionObject::m_pkSceneObject, Ptr::new(scene));
    e.set(this, BhkNiCollisionObject::spWorldObject, Ptr::new(0x6000));
    let strings = e.mem.alloc(0x10);
    e.mem.set_u16(strings + 8, 20);
    args![this, strings].to_vec()
}

fn prepare_sub_part_load_reads_the_arrays_and_the_block(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    let vertices: Vec<u32> = (1..=6).collect();
    let s = test_stream(
        e,
        vec![
            words(&[2]),
            words(&vertices),
            words(&[1]),
            vec![1, 0, 2, 0, 3, 0],
            words(&[0xa1]),
            words(&[0xb2]),
        ],
    );
    let word = scope_word(e);
    e.mem.set_u32(word, 0x33);
    let this = e.mem.alloc(0x20);
    args![this, s.stream].to_vec()
}

fn prepare_link_object_collects_the_havok_shapes_and_wraps_the_mopp_kinds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_word, _) = engine_with_allocator(e);
    e.map(0x0126_8000, 0x1000);
    let log: Calls = Rc::default();
    array_doubles(e, &log);
    record(e, FREE_TARGET, 0, &log);
    record(e, LIST_SHAPE_LINK_OBJECT, 0, &log);
    record(e, FORMAT_TEXT, 0, &log);
    record(e, GET_NUMBER_OF_LINK_IDS, 3, &log);
    let plain_hk = e.mem.alloc(0x10);
    let plain = rtti_object(e, &[0x0126_86a0], plain_hk);
    let moppable_hk = e.mem.alloc(0x10);
    let moppable = rtti_object(e, &[0x0126_82e8], moppable_hk);
    let wrapper_hk = e.mem.alloc(0x10);
    let wrapper = e.mem.alloc(0x10);
    e.mem.set_u32(wrapper + 8, wrapper_hk);
    record(e, COLLISION_OPERATOR_NEW, wrapper, &log);
    record(e, MOPP_CONSTRUCT, wrapper, &log);
    record(e, STATIC_ACCESSOR, 0, &log);
    let ids = Rc::new(std::cell::RefCell::new(vec![moppable, 0, plain]));
    let remaining = Rc::clone(&ids);
    e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| {
        ret(remaining.borrow_mut().remove(0))
    });
    let info = e.mem.alloc(0x20);
    e.mem.set_u32(info + 0xc, 0x8000_0000);
    let this = vobject(e, 0x14, &[(0xb4, 0x0900_0390)]);
    e.register_double(0x0900_0390, move |_, _| ret(info));
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 4, 0x20);
    if stage == 0 {
        return args![this, stream].to_vec();
    }

    e.call(0x00c8_b5e0, &args![this, stream]);
    let _ = e.mem.u32(info + 4);

    let other = rtti_object(e, &[], 0x5555);
    *ids.borrow_mut() = vec![other];
    record(e, GET_NUMBER_OF_LINK_IDS, 1, &log);
    record(e, STATIC_ACCESSOR, 1, &log);
    record(e, COLLISION_OPERATOR_NEW, 0, &log);
    e.mem.set_u32(info + 8, 7);
    args![this, stream].to_vec()
}

fn prepare_link_object_warns_about_old_streams_with_only_convex_lists(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (_, _) = engine_with_allocator(e);
    e.map(0x0126_8000, 0x1000);
    let log: Calls = Rc::default();
    array_doubles(e, &log);
    record(e, FREE_TARGET, 0, &log);
    record(e, LIST_SHAPE_LINK_OBJECT, 0, &log);
    record(e, FORMAT_TEXT, 0, &log);
    record(e, GET_NUMBER_OF_LINK_IDS, 1, &log);
    let convex = rtti_object(e, &[0x0126_8264], 0);
    let convex_hk = e.mem.alloc(0x10);
    e.mem.set_u32(convex_hk + 8, convex);
    let linked = rtti_object(e, &[], convex_hk);
    e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| ret(linked));
    record(e, STATIC_ACCESSOR, 0, &log);
    let info = e.mem.alloc(0x20);
    e.mem.set_u32(info + 0xc, 0x8000_0000);
    let this = vobject(e, 0x14, &[(0xb4, 0x0900_0390)]);
    e.register_double(0x0900_0390, move |_, _| ret(info));
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 4, 0x10);
    if stage == 0 {
        return args![this, stream].to_vec();
    }

    e.call(0x00c8_b5e0, &args![this, stream]);

    let node = e.mem.alloc(8);
    let other = rtti_object(e, &[node], 0);
    let other_hk = e.mem.alloc(0x10);
    e.mem.set_u32(other_hk + 8, other);
    let linked = rtti_object(e, &[], other_hk);
    e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| ret(linked));
    if stage == 1 {
        return args![this, stream].to_vec();
    }

    e.call(0x00c8_b5e0, &args![this, stream]);

    e.mem.set_u32(stream + 4, 0x11);
    let linked = rtti_object(e, &[], convex_hk);
    e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| ret(linked));
    args![this, stream].to_vec()
}

fn prepare_save_binary_of_an_empty_info_writes_two_zero_counts(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    install_entry_array_doubles(e);
    e.register_double(ARRAY_CLEAR, |_, _| strips_ret(0));
    e.register_double(STRIPS_OPERATOR_DELETE, |_, _| strips_ret(0));
    e.register_double(STRIPS_SHAPE_SAVE_BINARY, |_, _| strips_ret(0));
    e.register_double(0x7000_00a4, |_, _| strips_ret(0));
    let cinfo = cinfo_fixture(e);
    e.register_double(0x7000_00b4, move |_, _| strips_ret(cinfo));
    let written = Rc::new(RefCell::new(Vec::new()));
    let log = written.clone();
    e.register_double(0x7000_000c, move |e, a| {
        log.borrow_mut().push(e.mem.u32(a[1]));
        strips_ret(4)
    });
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa4, 0x7000_00a4)]);
    let (stream, _) = stream_fixture(e, 5, 0, 0x7000_000c);
    e.mem.set_u8(stream + 0x1e4, 1);
    args![this, stream].to_vec()
}

fn prepare_save_binary_writes_the_links_then_the_words_and_clears_the_info_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let native = [1u8, 0][0];

    strips_engine(e);
    install_entry_array_doubles(e);
    e.register_double(ARRAY_CLEAR, |_, _| strips_ret(0));
    e.register_double(STRIPS_OPERATOR_DELETE, |_, _| strips_ret(0));
    e.register_double(0x7000_0030, |_, _| strips_ret(0));
    e.register_double(0x7000_00a4, |_, _| strips_ret(0));
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let cinfo = cinfo_fixture(e);
    let data = e.mem.alloc(0x20);
    e.mem.set_u32(cinfo + 0xc, data);
    e.mem.set_u32(cinfo + 0x14, 2);
    for (index, (object, value)) in [(0x1010u32, 0xa1u32), (0x2020, 0xb2)].iter().enumerate() {
        e.mem.set_u32(data + 8 * index as u32, *object);
        e.mem.set_u32(data + 8 * index as u32 + 4, *value);
    }
    e.mem.set_u32(cinfo + 0x20, 0x1122_3344);
    e.mem.set_u32(cinfo + 4, 0x5566_7788);
    e.register_double(0x7000_00b4, move |e, a| {
        e.mem.set_u8(a[1], 1);
        strips_ret(cinfo)
    });

    let seen = Rc::new(RefCell::new((0, 0)));
    let during = seen.clone();
    e.register_double(STRIPS_SHAPE_SAVE_BINARY, move |e, _| {
        *during.borrow_mut() = (e.mem.u32(cinfo + 4), e.mem.u32(cinfo + 0x20));
        strips_ret(0)
    });
    let written = Rc::new(RefCell::new(Vec::new()));
    let log = written.clone();
    e.register_double(0x7000_000c, move |e, a| {
        log.borrow_mut().push(e.mem.u32(a[1]));
        strips_ret(4)
    });
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa4, 0x7000_00a4)]);
    let (stream, _io) = stream_fixture(e, 5, 0, 0x7000_000c);
    e.mem.set_u8(stream + 0x1e4, native);
    args![this, stream].to_vec()
}

fn prepare_save_binary_writes_the_links_then_the_words_and_clears_the_info_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let native = [1u8, 0][1];

    strips_engine(e);
    install_entry_array_doubles(e);
    e.register_double(ARRAY_CLEAR, |_, _| strips_ret(0));
    e.register_double(STRIPS_OPERATOR_DELETE, |_, _| strips_ret(0));
    e.register_double(0x7000_0030, |_, _| strips_ret(0));
    e.register_double(0x7000_00a4, |_, _| strips_ret(0));
    let word = e.tls() + 0x2b4;
    e.mem.set_u32(word, 0x33);
    let cinfo = cinfo_fixture(e);
    let data = e.mem.alloc(0x20);
    e.mem.set_u32(cinfo + 0xc, data);
    e.mem.set_u32(cinfo + 0x14, 2);
    for (index, (object, value)) in [(0x1010u32, 0xa1u32), (0x2020, 0xb2)].iter().enumerate() {
        e.mem.set_u32(data + 8 * index as u32, *object);
        e.mem.set_u32(data + 8 * index as u32 + 4, *value);
    }
    e.mem.set_u32(cinfo + 0x20, 0x1122_3344);
    e.mem.set_u32(cinfo + 4, 0x5566_7788);
    e.register_double(0x7000_00b4, move |e, a| {
        e.mem.set_u8(a[1], 1);
        strips_ret(cinfo)
    });

    let seen = Rc::new(RefCell::new((0, 0)));
    let during = seen.clone();
    e.register_double(STRIPS_SHAPE_SAVE_BINARY, move |e, _| {
        *during.borrow_mut() = (e.mem.u32(cinfo + 4), e.mem.u32(cinfo + 0x20));
        strips_ret(0)
    });
    let written = Rc::new(RefCell::new(Vec::new()));
    let log = written.clone();
    e.register_double(0x7000_000c, move |e, a| {
        log.borrow_mut().push(e.mem.u32(a[1]));
        strips_ret(4)
    });
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4), (0xa4, 0x7000_00a4)]);
    let (stream, _io) = stream_fixture(e, 5, 0, 0x7000_000c);
    e.mem.set_u8(stream + 0x1e4, native);
    args![this, stream].to_vec()
}

fn prepare_init_builds_the_havok_shape_from_the_sub_parts(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    let log = log_slots(e, &[SLOT_A, SLOT_B]);
    init_doubles(e, &log);
    let (cinfo, _data) = init_cinfo(
        e,
        &[
            [3, 0xaaa0, 1, 0xbbb0, 0xccc0],
            [4, 0xaaa1, 2, 0xbbb1, 0xccc1],
        ],
    );
    let this = extended_object_with_slots(e, &[(0x8c, SLOT_A), (0xbc, SLOT_B)]);
    let word = scope_word(e);
    e.mem.set_u32(word, 0x33);
    args![this, cinfo].to_vec()
}

fn prepare_init_without_sub_parts_makes_no_records(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    let log = log_slots(e, &[SLOT_A, SLOT_B]);
    init_doubles(e, &log);
    let (cinfo, _) = init_cinfo(e, &[]);
    let this = extended_object_with_slots(e, &[(0x8c, SLOT_A), (0xbc, SLOT_B)]);
    args![this, cinfo].to_vec()
}

fn prepare_load_binary_of_an_old_stream_with_a_file_name_uses_it(e: &mut Engine) -> Vec<u32> {
    strips_engine(e);
    let _ = install_logging_doubles(e);
    e.register_double(OBJECT_LOAD_BINARY, |_, _| strips_ret(0));
    e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| strips_ret(0));
    let logger = strips_object_with_slots(e, 0x20, &[(0xc, 0x7000_000c)]);
    e.mem.set_u32(LOGGER, logger);
    e.register_double(0x7000_000c, |_, _| strips_ret(0));
    e.map(0x010c_7800, 0x100);
    e.mem.set_cstr(WARNING_FILE, b"File ");
    e.mem
        .set_cstr(WARNING_MIDDLE, b" contains an old bhkpMeshShape! ");
    e.mem.set_cstr(WARNING_END, b" re-export\n");
    let router = e.mem.alloc(0x20);
    let allocator = strips_object_with_slots(e, 0x20, &[]);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(STRIPS_MEMORY_ROUTER, move |_, _| strips_ret(router));

    e.register_double(0x7000_0008, |e, a| {
        e.mem.set_u32(a[1], 0x30);
        strips_ret(0xc0)
    });
    let cinfo = cinfo_fixture(e);
    e.register_double(0x7000_00b4, move |_, _| strips_ret(cinfo));
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
    e.set(this, BhkNiTriStripsShape::eMaterial, 0x77);
    let (stream, _) = stream_fixture(e, 0, 0x7000_0008, 0);
    e.mem.set_u8(stream + 0x1e5, 1);
    e.mem.set_cstr(stream + 8, b"scene");
    e.mem.set_cstr(stream + 0xe0, b"x.nif");
    args![this, stream].to_vec()
}

fn prepare_load_binary_of_a_new_stream_without_entries_reads_only_the_count(
    e: &mut Engine,
) -> Vec<u32> {
    strips_engine(e);
    install_entry_array_doubles(e);
    e.register_double(STRIPS_SHAPE_LOAD_BINARY, |_, _| strips_ret(0));
    e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| strips_ret(0));
    e.register_double(0x7000_0008, |e, a| {
        e.mem.set_u32(a[1], 0);
        strips_ret(4)
    });
    let cinfo = cinfo_fixture(e);
    e.register_double(0x7000_00b4, move |_, _| strips_ret(cinfo));
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
    let (stream, _) = stream_fixture(e, 2, 0x7000_0008, 0);
    e.mem.set_u8(stream + 0x1e5, 1);
    args![this, stream].to_vec()
}

fn prepare_load_binary_of_an_old_stream_warns_and_reads_the_old_mesh_block_variant_0(
    e: &mut Engine,
) -> Vec<u32> {
    let native = [1u8, 0][0];

    strips_engine(e);
    let _ = install_logging_doubles(e);
    e.register_double(OBJECT_LOAD_BINARY, |_, _| strips_ret(0));
    e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| strips_ret(0));

    let logger = strips_object_with_slots(e, 0x20, &[(0xc, 0x7000_000c)]);
    e.mem.set_u32(LOGGER, logger);
    e.register_double(0x7000_000c, |_, _| strips_ret(0));

    e.map(0x010c_7800, 0x100);
    e.mem.set_cstr(WARNING_FILE, b"File ");
    e.mem
        .set_cstr(WARNING_MIDDLE, b" contains an old bhkpMeshShape! ");
    e.mem.set_cstr(WARNING_END, b" re-export\n");
    e.map(WARNING_DEFAULT_NAME & !0xf, 0x20);
    e.mem.set_cstr(WARNING_DEFAULT_NAME, b"Please");

    let allocator = strips_object_with_slots(e, 0x20, &[(0x10, 0x7000_0010)]);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(STRIPS_MEMORY_ROUTER, move |_, _| strips_ret(router));
    e.register_double(0x7000_0010, |_, _| strips_ret(0));

    e.register_double(0x7000_0008, |e, a| {
        e.mem.set_u32(a[1], 0x0500_0000);
        e.mem.set_u32(a[1] + 4, 0x0000_003f);
        for (index, offset) in [0x10u32, 0x14, 0x18, 0x1c].iter().enumerate() {
            e.mem
                .set_u32(a[1] + offset, 0x0100_0000 * (index as u32 + 1));
        }

        e.mem.set_u32(a[1] + 0x24, 0x1000);
        e.mem.set_u32(a[1] + 0x28, 1);
        e.mem.set_u32(a[1] + 0x2c, 2);
        strips_ret(0xc0)
    });
    let cinfo = cinfo_fixture(e);
    e.mem.set_u32(cinfo, 0x99);
    e.register_double(0x7000_00b4, move |_, _| strips_ret(cinfo));
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
    e.set(this, BhkNiTriStripsShape::eMaterial, 0x77);
    let (stream, _io) = stream_fixture(e, 1, 0x7000_0008, 0);
    e.mem.set_u8(stream + 0x1e5, native);
    e.mem.set_cstr(stream + 0xe0, b"meshes\\a.nif");
    args![this, stream].to_vec()
}

fn prepare_load_binary_of_an_old_stream_warns_and_reads_the_old_mesh_block_variant_1(
    e: &mut Engine,
) -> Vec<u32> {
    let native = [1u8, 0][1];

    strips_engine(e);
    let _ = install_logging_doubles(e);
    e.register_double(OBJECT_LOAD_BINARY, |_, _| strips_ret(0));
    e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| strips_ret(0));

    let logger = strips_object_with_slots(e, 0x20, &[(0xc, 0x7000_000c)]);
    e.mem.set_u32(LOGGER, logger);
    e.register_double(0x7000_000c, |_, _| strips_ret(0));

    e.map(0x010c_7800, 0x100);
    e.mem.set_cstr(WARNING_FILE, b"File ");
    e.mem
        .set_cstr(WARNING_MIDDLE, b" contains an old bhkpMeshShape! ");
    e.mem.set_cstr(WARNING_END, b" re-export\n");
    e.map(WARNING_DEFAULT_NAME & !0xf, 0x20);
    e.mem.set_cstr(WARNING_DEFAULT_NAME, b"Please");

    let allocator = strips_object_with_slots(e, 0x20, &[(0x10, 0x7000_0010)]);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(STRIPS_MEMORY_ROUTER, move |_, _| strips_ret(router));
    e.register_double(0x7000_0010, |_, _| strips_ret(0));

    e.register_double(0x7000_0008, |e, a| {
        e.mem.set_u32(a[1], 0x0500_0000);
        e.mem.set_u32(a[1] + 4, 0x0000_003f);
        for (index, offset) in [0x10u32, 0x14, 0x18, 0x1c].iter().enumerate() {
            e.mem
                .set_u32(a[1] + offset, 0x0100_0000 * (index as u32 + 1));
        }

        e.mem.set_u32(a[1] + 0x24, 0x1000);
        e.mem.set_u32(a[1] + 0x28, 1);
        e.mem.set_u32(a[1] + 0x2c, 2);
        strips_ret(0xc0)
    });
    let cinfo = cinfo_fixture(e);
    e.mem.set_u32(cinfo, 0x99);
    e.register_double(0x7000_00b4, move |_, _| strips_ret(cinfo));
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
    e.set(this, BhkNiTriStripsShape::eMaterial, 0x77);
    let (stream, _io) = stream_fixture(e, 1, 0x7000_0008, 0);
    e.mem.set_u8(stream + 0x1e5, native);
    e.mem.set_cstr(stream + 0xe0, b"meshes\\a.nif");
    args![this, stream].to_vec()
}

fn prepare_load_binary_of_a_new_stream_appends_the_entries_variant_0(e: &mut Engine) -> Vec<u32> {
    let (version, read_word, _stored) = [(3u32, 0x31u32, 0x8011u32), (9, 0x31, 0x31)][0];

    strips_engine(e);
    install_entry_array_doubles(e);
    e.register_double(STRIPS_SHAPE_LOAD_BINARY, |_, _| strips_ret(0));
    e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| strips_ret(0));
    e.register_double(OBJECT_LOAD_BINARY, |_, _| strips_ret(0));

    let reads = Rc::new(RefCell::new(0));
    let calls = reads.clone();
    e.register_double(0x7000_0008, move |e, a| {
        let mut calls = calls.borrow_mut();
        *calls += 1;

        e.mem.set_u32(a[1], if *calls == 1 { 2 } else { read_word });
        strips_ret(4)
    });
    let cinfo = cinfo_fixture(e);
    e.mem.set_u32(cinfo + 4, 0x1122_3344);
    e.register_double(0x7000_00b4, move |_, _| strips_ret(cinfo));
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
    let (stream, _io) = stream_fixture(e, version, 0x7000_0008, 0);
    e.mem.set_u8(stream + 0x1e5, 0);
    args![this, stream].to_vec()
}

fn prepare_load_binary_of_a_new_stream_appends_the_entries_variant_1(e: &mut Engine) -> Vec<u32> {
    let (version, read_word, _stored) = [(3u32, 0x31u32, 0x8011u32), (9, 0x31, 0x31)][1];

    strips_engine(e);
    install_entry_array_doubles(e);
    e.register_double(STRIPS_SHAPE_LOAD_BINARY, |_, _| strips_ret(0));
    e.register_double(STREAM_READ_MULTIPLE_LINK_IDS, |_, _| strips_ret(0));
    e.register_double(OBJECT_LOAD_BINARY, |_, _| strips_ret(0));

    let reads = Rc::new(RefCell::new(0));
    let calls = reads.clone();
    e.register_double(0x7000_0008, move |e, a| {
        let mut calls = calls.borrow_mut();
        *calls += 1;

        e.mem.set_u32(a[1], if *calls == 1 { 2 } else { read_word });
        strips_ret(4)
    });
    let cinfo = cinfo_fixture(e);
    e.mem.set_u32(cinfo + 4, 0x1122_3344);
    e.register_double(0x7000_00b4, move |_, _| strips_ret(cinfo));
    let this = strips_shape_with_slots(e, &[(0xb4, 0x7000_00b4)]);
    let (stream, _io) = stream_fixture(e, version, 0x7000_0008, 0);
    e.mem.set_u8(stream + 0x1e5, 0);
    args![this, stream].to_vec()
}

fn prepare_conversion_splits_the_mesh_into_sub_parts(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    let (_seen, _freed) = conversion_doubles(e);
    let vertices: Vec<[u32; 3]> = (0..5u32)
        .map(|k| [3 * k + 1, 3 * k + 2, 3 * k + 3])
        .collect();
    let mut vertices_in = vertices.clone();
    vertices_in[0][0] = 0x7fa0_0000;
    let mesh = build_mesh(
        e,
        &[[0, 1, 2], [3, 4, 4]],
        &vertices_in,
        &[(0xa0, 3, 0xb0), (0xa1, 2, 0xb1)],
    );
    let source = conversion_source(e, mesh);
    let this = extended_object_with_slots(e, &[(0xb0, SLOT_A)]);
    let word = scope_word(e);
    e.mem.set_u32(word, 0x33);
    args![this, source].to_vec()
}

fn prepare_conversion_drops_a_sub_part_without_triangles(e: &mut Engine) -> Vec<u32> {
    mesh_engine(e);
    let (_seen, _) = conversion_doubles(e);
    let mesh = build_mesh(e, &[], &[[1, 2, 3]], &[(0xa0, 3, 0xb0)]);
    let source = conversion_source(e, mesh);
    let this = extended_object_with_slots(e, &[(0xb0, SLOT_A)]);
    args![this, source].to_vec()
}
fn interlocked_doubles(e: &mut Engine) {
    e.register_double(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
    e.register_double(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
}
fn ni_object(e: &mut Engine, ref_count: u32, delete_slot: u32) -> u32 {
    let object = e.mem.alloc(0x40);
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, ref_count);
    e.mem.set_u32(vtable + 4, delete_slot);
    object
}
fn viewer_doubles(e: &mut Engine) {
    e.register_double(COLLISION_NI_GET_VIEWER_STRING, |_, a| Ret {
        eax: 0x7000 + a[0],
        ..Ret::default()
    });
    e.register_double(COLLISION_STRINGS_GROW, |_, _| Ret::default());
    e.register_double(COLLISION_STRINGS_SET_AT, |e, a| {
        let text = e.mem.u32(a[2]);
        e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
        let size = e.mem.u16(a[0] + 0xa);
        e.mem.set_u16(a[0] + 0xa, size + 1);
        Ret::default()
    });
}
fn allocator_doubles(e: &mut Engine) {
    let router = e.mem.alloc(0x20);
    let allocator = e.mem.alloc(0x10);
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.mem.set_u32(allocator, vtable);
    e.mem.set_u32(vtable + 4, 0x0900_0f04);
    e.mem.set_u32(vtable + 8, 0x0900_0f08);
    e.map(ROUTER_CELL, 4);
    e.mem.set_u32(ROUTER_CELL, router);
    e.register_double(STRIPS_MEMORY_ROUTER, |e, _| Ret {
        eax: e.mem.u32(ROUTER_CELL),
        ..Ret::default()
    });
    e.register_double(0x0900_0f04, |e, a| Ret {
        eax: e.mem.alloc(a[1] + 8),
        ..Ret::default()
    });
    e.register_double(0x0900_0f08, |_, _| Ret::default());
    e.register_double(COLLISION_OPERATOR_NEW, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register_double(EXTENDED_MEMORY_MANAGER_ALLOCATE, |e, a| Ret {
        eax: e.mem.alloc(a[1] + 0x20) + 3,
        ..Ret::default()
    });
    e.register_double(CLONE_LOCK, |_, _| Ret::default());
    e.register_double(CLONE_UNLOCK, |_, _| Ret::default());
}
fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
    let strings = e.mem.alloc(0x80);
    e.mem.set_u16(strings + 8, capacity);
    e.mem.set_u16(strings + 0xa, size);
    e.mem.set_u16(strings + 0xe, step);
    strings
}
fn record(e: &mut Engine, addr: u32, eax: u32, log: &Calls) {
    let log = Rc::clone(log);
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        ret(eax)
    });
}
fn vobject(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x400);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, table);
    object
}
fn engine_with_allocator(e: &mut Engine) -> (u32, u32) {
    let block = e.mem.alloc(0x100);
    let heap = e.mem.alloc(0x10);
    let table = e.mem.alloc(0x20);
    e.mem.set_u32(heap, table);
    e.mem.set_u32(table + 4, 0x0900_0004);
    e.mem.set_u32(table + 0x10, FREE_TARGET);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, heap);
    e.register_double(STRIPS_MEMORY_ROUTER, move |_, _| ret(router));
    e.register_double(0x0900_0004, move |_, a| {
        assert_eq!(a[0], heap);
        ret(block)
    });
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, 0x77);
    (word, block)
}

#[test]
fn shape_destroy_mesh_block() {
    Diff::new(entry!(
        0x00ca_73c0,
        shape_resources::destroy_mesh_block(Ptr)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mesh_block_destructor_frees_owned_arrays_last_first(e))
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_get_face_up() {
    Diff::new(
        entry!(0x00c6_b7b0, shape_resources::bhk_ni_collision_object_get_face_up(Ptr, u32) -> bool),
    )
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_face_up_reads_the_float_of_the_node_or_of_the_named_object(e, 0),
        1 => prepare_face_up_reads_the_float_of_the_node_or_of_the_named_object(e, 1),
        2 => prepare_face_up_reads_the_float_of_the_node_or_of_the_named_object(e, 2),
        3 => prepare_face_up_reads_the_float_of_the_node_or_of_the_named_object(e, 3),
        4 => prepare_face_up_reads_the_float_of_the_node_or_of_the_named_object(e, 4),
        5 => prepare_face_up_reads_the_float_of_the_node_or_of_the_named_object(e, 5),
        6 => prepare_the_second_lookup_reads_offset_0x88(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_named_object_scale_positive() {
    Diff::new(entry!(0x00c6_b860, shape_resources::named_object_scale_positive(Ptr, u32) -> bool))
        .goes_by_address(SHAPE_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_second_lookup_reads_offset_0x88(e, 0),
            1 => prepare_the_second_lookup_reads_offset_0x88(e, 2),
            2 => prepare_the_second_lookup_reads_offset_0x88(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_list_shape_save_binary() {
    Diff::new(entry!(
        0x00c8_baa0,
        shape_resources::bhk_list_shape_save_binary(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_binary_moves_the_arrays_out_and_writes_the_shapes(e, 0),
        1 => prepare_save_binary_moves_the_arrays_out_and_writes_the_shapes(e, 1),
        2 => prepare_save_binary_keeps_its_locals_at_the_exe_frame_offsets(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_4d50, 0x00cf_0e90])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_register_streamables() {
    Diff::new(entry!(
        0x00ca_54c0,
        shape_resources::bhk_packed_ni_tri_strips_shape_register_streamables(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr,
        ) -> u8
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_register_streamables_registers_the_shape_data_then_the_base(e, 0),
        1 => prepare_register_streamables_registers_the_shape_data_then_the_base(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_load_binary() {
    Diff::new(entry!(
        0x00c6_c330,
        shape_resources::bhk_ni_collision_object_load_binary(Ptr<BhkNiCollisionObject>, Ptr)
    ))
    .goes_by_address(&[0x00a8_0fd0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_load_binary_reads_the_flags_through_the_stream_function(e))
    .goes_by_address(&[0x00a6_45b0])
    .run()
    .assert_same();
}

#[test]
fn shape_destroy_mesh_info() {
    Diff::new(entry!(0x00ca_5620, shape_resources::destroy_mesh_info(Ptr)))
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_cinfo_destructor_releases_the_pointer_once_and_clears_it(e, 0),
            1 => prepare_cinfo_destructor_releases_the_pointer_once_and_clears_it(e, 1),
            2 => prepare_cinfo_destructor_releases_the_pointer_once_and_clears_it(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_is_equal() {
    Diff::new(entry!(
        0x00ca_54f0,
        shape_resources::bhk_packed_ni_tri_strips_shape_is_equal(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr<BhkPackedNiTriStripsShape>,
        ) -> bool
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_equal_compares_the_shape_data_after_the_base(e, 0),
        1 => prepare_is_equal_compares_the_shape_data_after_the_base(e, 1),
        2 => prepare_is_equal_compares_the_shape_data_after_the_base(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_liquid_action_load_binary() {
    Diff::new(entry!(
        0x00cb_c650,
        shape_resources::bhk_liquid_action_load_binary(Ptr<BhkLiquidAction>, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_and_save_binary_swap_the_cinfo_words_only_for_a_foreign_stream(e, 0),
        1 => prepare_load_and_save_binary_swap_the_cinfo_words_only_for_a_foreign_stream(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_retain_wrappers() {
    Diff::new(entry!(0x00c8_b2b0, shape_resources::retain_wrappers(Ptr)))
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_retain_wrappers_adds_a_reference_to_each_wrapper_last_first(e, 0),
            1 => prepare_retain_wrappers_adds_a_reference_to_each_wrapper_last_first(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_list_shape_build_display_geometry() {
    Diff::new(entry!(
        0x00c8_b4d0,
        shape_resources::bhk_list_shape_build_display_geometry(Ptr, u32, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_build_display_geometry_passes_both_words_to_each_wrapper(e, 0),
        1 => prepare_build_display_geometry_passes_both_words_to_each_wrapper(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_is_equal() {
    Diff::new(entry!(
        0x00ca_6880,
        shape_resources::bhk_ni_tri_strips_shape_is_equal(
            Ptr<BhkNiTriStripsShape>,
            Ptr<BhkNiTriStripsShape>,
        ) -> bool
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_is_equal_compares_the_part_counts_after_the_base(e, 0),
        1 => prepare_is_equal_compares_the_part_counts_after_the_base(e, 1),
        2 => prepare_is_equal_compares_the_part_counts_after_the_base(e, 2),
        3 => prepare_is_equal_compares_the_part_counts_after_the_base(e, 3),
        4 => prepare_is_equal_compares_the_part_counts_after_the_base(e, 4),
        5 => prepare_is_equal_compares_the_part_counts_after_the_base(e, 5),
        6 => prepare_is_equal_compares_the_part_counts_after_the_base(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_set_debug_display() {
    Diff::new(entry!(
        0x00c6_bd60,
        shape_resources::bhk_ni_collision_object_set_debug_display(Ptr<BhkNiCollisionObject>, bool)
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_debug_display_does_nothing_when_the_state_already_matches(e, 0),
        1 => prepare_set_debug_display_does_nothing_when_the_state_already_matches(e, 1),
        2 => prepare_set_debug_display_does_not_show_for_a_layer_17_or_without_a_world_object(e, 0),
        3 => prepare_set_debug_display_does_not_show_for_a_layer_17_or_without_a_world_object(e, 1),
        4 => prepare_set_debug_display_hides_by_detaching_the_named_children(e),
        5 => prepare_set_debug_display_shows_a_scaled_node_with_the_display_geometry_variant_0(e),
        6 => prepare_set_debug_display_shows_a_scaled_node_with_the_display_geometry_variant_1(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_b950])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_save_binary() {
    Diff::new(entry!(
        0x00c6_c380,
        shape_resources::bhk_ni_collision_object_save_binary(Ptr<BhkNiCollisionObject>, Ptr)
    ))
    .goes_by_address(&[0x00a8_1040])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_save_binary_writes_the_flags_and_the_world_object_link(e))
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_list_shape_register_streamables() {
    Diff::new(
        entry!(0x00c8_b240, shape_resources::bhk_list_shape_register_streamables(Ptr, u32) -> u8),
    )
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_register_streamables_asks_every_wrapper_then_the_base(e, 0),
        1 => prepare_register_streamables_asks_every_wrapper_then_the_base(e, 1),
        2 => prepare_register_streamables_answers_the_base(e, 0),
        3 => prepare_register_streamables_answers_the_base(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_liquid_action_save_binary() {
    Diff::new(entry!(
        0x00cb_c6a0,
        shape_resources::bhk_liquid_action_save_binary(Ptr<BhkLiquidAction>, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_and_save_binary_swap_the_cinfo_words_only_for_a_foreign_stream(e, 2),
        1 => prepare_load_and_save_binary_swap_the_cinfo_words_only_for_a_foreign_stream(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_get_viewer_strings() {
    Diff::new(entry!(
        0x00cc_cfd0,
        shape_resources::bhk_extended_mesh_shape_get_viewer_strings(Ptr, u32)
    ))
    .goes_by_address(&[0x00cd_2fd0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_get_viewer_strings_appends_the_class_name(e))
    .goes_by_address(&[0x00a7_d330])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_liquid_action_get_viewer_strings() {
    Diff::new(entry!(
        0x00cb_d650,
        shape_resources::bhk_liquid_action_get_viewer_strings(Ptr<BhkLiquidAction>, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_get_viewer_strings_appends_the_class_string(e))
    .goes_by_address(&[0x00a7_d330, 0x00a7_d5e0])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_register_streamables() {
    Diff::new(entry!(
        0x00ca_6810,
        shape_resources::bhk_ni_tri_strips_shape_register_streamables(
            Ptr<BhkNiTriStripsShape>,
            Ptr,
        ) -> bool
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_register_streamables_visits_every_part_then_the_base(e, 0),
        1 => prepare_register_streamables_visits_every_part_then_the_base(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_initialize_mesh_info() {
    Diff::new(entry!(0x00ca_5580, shape_resources::initialize_mesh_info(Ptr) -> Ptr))
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_cinfo_initialiser_clears_the_words_and_sets_the_scale_vector(e))
        .run()
        .assert_same();
}

#[test]
fn shape_last_byte_index() {
    Diff::new(entry!(0x00cb_c8f0, shape_resources::last_byte_index(Ptr, u32) -> i32))
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_last_index_of_a_byte_walks_down_from_the_end(e, 0),
            1 => prepare_last_index_of_a_byte_walks_down_from_the_end(e, 1),
            2 => prepare_last_index_of_a_byte_walks_down_from_the_end(e, 2),
            3 => prepare_last_index_of_a_byte_walks_down_from_the_end(e, 3),
            4 => prepare_last_index_of_a_byte_walks_down_from_the_end(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_init() {
    Diff::new(entry!(
        0x00ca_6a80,
        shape_resources::bhk_ni_tri_strips_shape_init(Ptr<BhkNiTriStripsShape>, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_init_builds_the_havok_shape_in_an_aligned_block(e))
    .goes_by_address(&[0x00ca_4bc0])
    .run()
    .assert_same();
}

#[test]
fn shape_retain_wrapped_object() {
    Diff::new(entry!(0x00cc_baa0, shape_resources::retain_wrapped_object(Ptr, u32) -> Ptr))
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_pointer_wrapper_holds_a_counted_reference(e, 0),
            1 => prepare_pointer_wrapper_holds_a_counted_reference(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_q_sub_material() {
    Diff::new(entry!(
        0x00ca_5540,
        shape_resources::bhk_packed_ni_tri_strips_shape_q_sub_material(
            Ptr<BhkPackedNiTriStripsShape>,
            u32,
        ) -> u32
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sub_material_comes_from_the_part_table_or_from_the_shape(e, 0),
        1 => prepare_sub_material_comes_from_the_part_table_or_from_the_shape(e, 1),
        2 => prepare_sub_material_comes_from_the_part_table_or_from_the_shape(e, 2),
        3 => prepare_sub_material_comes_from_the_part_table_or_from_the_shape(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_release_wrappers() {
    Diff::new(entry!(0x00c8_b310, shape_resources::release_wrappers(Ptr)))
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_release_wrappers_drops_references_and_deletes_at_zero(e, 0),
            1 => prepare_release_wrappers_drops_references_and_deletes_at_zero(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_get_sub_material_var_type() {
    Diff::new(entry!(
        0x00ca_6920,
        shape_resources::bhk_ni_tri_strips_shape_get_sub_material_var_type(
            Ptr<BhkNiTriStripsShape>,
            u32,
            u32,
        ) -> bool
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sub_material_var_type_tests_bits_of_the_shape_or_of_a_part(e, 0),
        1 => prepare_sub_material_var_type_tests_bits_of_the_shape_or_of_a_part(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_liquid_action_update() {
    Diff::new(entry!(
        0x00cb_ccb0,
        shape_resources::bhk_liquid_action_update(Ptr<BhkLiquidAction>, f32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_without_a_holder_only_clears_the_first_update_flag(e, 0),
        1 => prepare_update_without_a_holder_only_clears_the_first_update_flag(e, 1),
        2 => prepare_update_at_rest_scales_the_velocity_and_writes_a_zero_force(e, 0),
        3 => prepare_update_at_rest_scales_the_velocity_and_writes_a_zero_force(e, 1),
        4 => prepare_update_adds_gravity_and_the_rotated_stick_force_and_activates(e),
        5 => prepare_update_finds_a_stick_point_and_pushes_neighbours_off_it(e),
        6 => prepare_update_takes_the_player_reference_as_target_when_none_is_set(e),
        7 => prepare_update_keeps_the_property_holder_in_the_aligned_exe_frame(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x0043_90c0])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_copy_cinfo() {
    Diff::new(entry!(
        0x00ca_5360,
        shape_resources::bhk_packed_ni_tri_strips_shape_copy_cinfo(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr,
        )
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_cinfo_asks_the_havok_object_or_sets_the_default_scale(e, 0),
        1 => prepare_copy_cinfo_asks_the_havok_object_or_sets_the_default_scale(e, 1),
        2 => prepare_copy_cinfo_asks_the_havok_object_or_sets_the_default_scale(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00ca_3b20])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_copy_cinfo() {
    Diff::new(entry!(
        0x00cc_bce0,
        shape_resources::bhk_extended_mesh_shape_copy_cinfo(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_cinfo_copies_the_scale_the_vector_and_the_data(e, 0),
        1 => prepare_copy_cinfo_copies_the_scale_the_vector_and_the_data(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_list_shape_can_share() {
    Diff::new(entry!(0x00c8_b440, shape_resources::bhk_list_shape_can_share(Ptr, u32) -> u8))
        .goes_by_address(&[0x00c8_4ec0])
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_can_share_stops_at_the_first_refusal(e, 0),
            1 => prepare_can_share_stops_at_the_first_refusal(e, 1),
            2 => prepare_can_share_stops_at_the_first_refusal(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_copy_members() {
    Diff::new(entry!(
        0x00ca_5460,
        shape_resources::bhk_packed_ni_tri_strips_shape_copy_members(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr,
            Ptr,
        )
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_copy_members_scales_the_four_lanes_of_the_cinfo_vector(e))
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_list_shape_q_sub_material() {
    Diff::new(entry!(0x00c8_b540, shape_resources::bhk_list_shape_q_sub_material(Ptr, u32) -> u32))
        .goes_by_address(SHAPE_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_q_sub_material_takes_the_first_child_that_answers(e, 0),
            1 => prepare_q_sub_material_takes_the_first_child_that_answers(e, 1),
            2 => prepare_q_sub_material_takes_the_first_child_that_answers(e, 2),
            3 => prepare_q_sub_material_takes_the_first_child_that_answers(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_build_display_geometry() {
    Diff::new(entry!(
        0x00ca_5da0,
        shape_resources::bhk_packed_ni_tri_strips_shape_build_display_geometry(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr,
            Ptr,
        )
    ))
    .goes_by_address(&[0x00aa_10f0])
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_display_geometry_builds_a_shape_for_each_part_from_runs_of_triangles(e),
        1 => prepare_display_geometry_of_a_shape_without_parts_only_frees_the_empty_array(e),
        2 => prepare_display_geometry_starts_a_new_run_when_a_triangle_does_not_continue(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_b950, 0x00a7_5650])
    .goes_by_address(&[0x00a7_4480, 0x00a7_b690, 0x00a7_b700])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_q_keyframe() {
    Diff::new(entry!(
        0x00c6_c1d0,
        shape_resources::bhk_ni_collision_object_q_keyframe(Ptr<BhkNiCollisionObject>) -> bool
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 0),
        1 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 1),
        2 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 2),
        3 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 3),
        4 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 4),
        5 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 5),
        6 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 6),
        7 => prepare_q_keyframe_follows_the_owner_to_its_motion_kind(e, 7),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_copy_members() {
    Diff::new(entry!(
        0x00cc_bf00,
        shape_resources::bhk_extended_mesh_shape_copy_members(Ptr, u32, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_members_scales_the_vector_and_shares_the_data(e, 0),
        1 => prepare_copy_members_scales_the_vector_and_shares_the_data(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_create_cinfo() {
    Diff::new(entry!(
        0x00ca_57a0,
        shape_resources::bhk_packed_ni_tri_strips_shape_create_cinfo(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr,
        ) -> Ptr
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_cinfo_makes_the_info_once_and_fills_it_from_the_shape(e, 0),
        1 => prepare_create_cinfo_makes_the_info_once_and_fills_it_from_the_shape(e, 1),
        2 => prepare_create_cinfo_without_a_havok_object_only_builds_the_block(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_list_shape_get_viewer_strings() {
    Diff::new(entry!(
        0x00c8_bcd0,
        shape_resources::bhk_list_shape_get_viewer_strings(Ptr, u32)
    ))
    .goes_by_address(&[0x00cd_2fd0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_get_viewer_strings_adds_both_names_and_formats_each_child(e))
    .goes_by_address(&[0x00a7_d330, 0x00a7_d4d0])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_reset_sim() {
    Diff::new(entry!(
        0x00c6_bd00,
        shape_resources::bhk_ni_collision_object_reset_sim(Ptr, u8)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_reset_sim_marks_collision_objects_and_walks_the_children_last_first(e, 0),
        1 => prepare_reset_sim_marks_collision_objects_and_walks_the_children_last_first(e, 1),
        2 => prepare_reset_sim_marks_collision_objects_and_walks_the_children_last_first(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_create_cinfo() {
    Diff::new(
        entry!(0x00cc_bfa0, shape_resources::bhk_extended_mesh_shape_create_cinfo(Ptr, u32) -> u32),
    )
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_cinfo_builds_the_block_once(e, 0),
        1 => prepare_create_cinfo_builds_the_block_once(e, 1),
        2 => prepare_create_cinfo_without_a_havok_shape_is_not_filled(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_save_binary() {
    Diff::new(entry!(
        0x00ca_59d0,
        shape_resources::bhk_packed_ni_tri_strips_shape_save_binary(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr,
        )
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_save_binary_writes_the_scale_and_the_vector_then_links_the_shape_data(e))
    .goes_by_address(&[0x00c8_4d50])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_liquid_action_set_target_object() {
    Diff::new(entry!(
        0x00cb_cbd0,
        shape_resources::bhk_liquid_action_set_target_object(Ptr<BhkLiquidAction>, u32)
    ))
    .goes_by_address(&[0x00b5_7ea0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_target_object_makes_the_list_once_and_adds_the_action(e, 0),
        1 => prepare_set_target_object_makes_the_list_once_and_adds_the_action(e, 1),
        2 => prepare_set_target_object_makes_the_list_once_and_adds_the_action(e, 2),
        3 => prepare_set_target_object_makes_the_list_once_and_adds_the_action(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_save_binary() {
    Diff::new(entry!(
        0x00cc_cf00,
        shape_resources::bhk_extended_mesh_shape_save_binary(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_save_binary_writes_the_scale_the_vector_and_the_data(e))
    .goes_by_address(&[0x00c8_4d50])
    .run()
    .assert_same();
}

#[test]
fn shape_copy_non_null_word() {
    Diff::new(entry!(
        0x00cb_c7b0,
        shape_resources::copy_non_null_word(Ptr, Ptr)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_non_null_word_ignores_a_null_word_and_fills_an_empty_head(e, 0),
        1 => prepare_copy_non_null_word_ignores_a_null_word_and_fills_an_empty_head(e, 1),
        2 => prepare_copy_non_null_word_pushes_the_old_head_on_a_new_node(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_list_shape_copy_members() {
    Diff::new(entry!(
        0x00c8_b000,
        shape_resources::bhk_list_shape_copy_members(Ptr, u32, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_members_replaces_the_shapes_that_cannot_be_shared(e, 0),
        1 => prepare_copy_members_replaces_the_shapes_that_cannot_be_shared(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_get_viewer_strings() {
    Diff::new(entry!(
        0x00ca_6f10,
        shape_resources::bhk_ni_tri_strips_shape_get_viewer_strings(Ptr<BhkNiTriStripsShape>, Ptr)
    ))
    .goes_by_address(&[0x00cd_2fd0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_viewer_strings_list_the_first_five_and_the_last_three_parts(e),
        1 => prepare_viewer_strings_for_a_small_shape_list_every_part(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d4d0, 0x00a7_d510])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_destruct() {
    Diff::new(entry!(
        0x00cc_bc00,
        shape_resources::bhk_extended_mesh_shape_destruct(Ptr)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destructor_clears_the_shape_entries_and_releases_the_data(e),
        1 => prepare_destructor_leaves_the_entries_alone_without_any_and_keeps_a_shared_data(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_synchronize_rec() {
    Diff::new(entry!(
        0x00c6_c110,
        shape_resources::bhk_ni_collision_object_synchronize_rec(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_synchronize_rec_updates_marked_nodes_and_their_children(e, 0),
        1 => prepare_synchronize_rec_updates_marked_nodes_and_their_children(e, 1),
        2 => prepare_synchronize_rec_updates_marked_nodes_and_their_children(e, 2),
        3 => prepare_synchronize_rec_updates_marked_nodes_and_their_children(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_set_rigid_body_name() {
    Diff::new(entry!(
        0x00c6_c210,
        shape_resources::bhk_ni_collision_object_set_rigid_body_name(Ptr)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_rigid_body_name_assigns_the_node_name_through_the_accessor(e, 0),
        1 => prepare_set_rigid_body_name_assigns_the_node_name_through_the_accessor(e, 1),
        2 => prepare_set_rigid_body_name_assigns_the_node_name_through_the_accessor(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_liquid_action_destruct() {
    Diff::new(entry!(
        0x00cb_c920,
        shape_resources::bhk_liquid_action_destruct(Ptr<BhkLiquidAction>)
    ))
    .goes_by_address(&[0x00e9_1fd0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destruct_takes_the_action_out_of_the_target_list_and_drops_an_emptied_entry(
            e, 0,
        ),
        1 => prepare_destruct_takes_the_action_out_of_the_target_list_and_drops_an_emptied_entry(
            e, 1,
        ),
        2 => prepare_destruct_takes_the_action_out_of_the_target_list_and_drops_an_emptied_entry(
            e, 2,
        ),
        _ => unreachable!(),
    })
    .goes_by_address(&[LIST_CLEAR])
    .run()
    .assert_same();
}

#[test]
fn shape_save_mesh_part() {
    Diff::new(entry!(
        0x00cc_c620,
        shape_resources::save_mesh_part(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_sub_part_save_writes_what_load_reads(e))
    .run()
    .assert_same();
}

#[test]
fn shape_copy_collision_members() {
    Diff::new(entry!(
        0x00c6_ba30,
        shape_resources::copy_collision_members(
            Ptr<BhkNiCollisionObject>,
            Ptr<BhkNiCollisionObject>,
            Ptr,
        )
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_members_without_a_world_object_only_copies_the_flags(e),
        1 => prepare_copy_members_uses_the_existing_clone_or_makes_one_variant_0(e),
        2 => prepare_copy_members_uses_the_existing_clone_or_makes_one_variant_1(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_data_load_binary() {
    Diff::new(entry!(
        0x00cc_c7e0,
        shape_resources::bhk_extended_mesh_shape_data_load_binary(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_data_load_builds_the_array_and_loads_each_sub_part(e),
        1 => prepare_data_load_with_no_sub_parts_loads_none(e),
        2 => prepare_data_load_with_a_failed_allocation_keeps_no_array(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_list_shape_copy_cinfo() {
    Diff::new(entry!(
        0x00c8_b8a0,
        shape_resources::bhk_list_shape_copy_cinfo(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_cinfo_fills_both_arrays_from_the_children(e, 0),
        1 => prepare_copy_cinfo_fills_both_arrays_from_the_children(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_set_world_object() {
    Diff::new(entry!(
        0x00c6_b980,
        shape_resources::bhk_ni_collision_object_set_world_object(Ptr<BhkNiCollisionObject>, Ptr)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_world_object_moves_the_property_and_the_references(e, 0),
        1 => prepare_set_world_object_moves_the_property_and_the_references(e, 1),
        2 => prepare_set_world_object_moves_the_property_and_the_references(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_liquid_action_create_cinfo() {
    Diff::new(entry!(
        0x00cb_cad0,
        shape_resources::bhk_liquid_action_create_cinfo(Ptr<BhkLiquidAction>, Ptr) -> u32
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_cinfo_aligns_the_block_fills_it_and_copies_from_the_action(e, 0),
        1 => prepare_create_cinfo_aligns_the_block_fills_it_and_copies_from_the_action(e, 1),
        2 => prepare_create_cinfo_aligns_the_block_fills_it_and_copies_from_the_action(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_create_cinfo() {
    Diff::new(entry!(
        0x00ca_6d40,
        shape_resources::bhk_ni_tri_strips_shape_create_cinfo(Ptr<BhkNiTriStripsShape>, Ptr) -> Ptr
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_create_cinfo_makes_the_info_once_and_fills_it_from_the_havok_object(e, 0),
        1 => prepare_create_cinfo_makes_the_info_once_and_fills_it_from_the_havok_object(e, 1),
        2 => prepare_strips_create_cinfo_without_a_havok_object_only_builds_the_block(e),
        3 => prepare_create_cinfo_resets_the_scale_when_copying_removed_the_havok_object(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_build_display_geometry() {
    Diff::new(entry!(
        0x00ca_6b60,
        shape_resources::bhk_ni_tri_strips_shape_build_display_geometry(
            Ptr<BhkNiTriStripsShape>,
            Ptr,
            u32,
        )
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_build_display_geometry_attaches_a_node_for_each_strips_part(e),
        1 => prepare_build_display_geometry_does_nothing_without_parts(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_11f0])
    .goes_by_address(&[0x00a5_b950])
    .goes_by_address(&[0x00a7_1cc0])
    .run()
    .assert_same();
}

#[test]
fn shape_resize_pointer_array() {
    Diff::new(entry!(
        0x00a5_b790,
        shape_resources::resize_pointer_array(Ptr, u32)
    ))
    .goes_by_address(&[0x00aa_10f0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_resizing_up_copies_the_elements_and_zeroes_the_rest(e),
        1 => prepare_resizing_down_zeroes_and_counts_out_the_dropped_elements(e),
        2 => prepare_resizing_to_the_capacity_does_nothing(e),
        3 => prepare_resizing_to_zero_drops_the_data(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_packed_ni_tri_strips_shape_get_viewer_strings() {
    Diff::new(entry!(
        0x00ca_5b20,
        shape_resources::bhk_packed_ni_tri_strips_shape_get_viewer_strings(
            Ptr<BhkPackedNiTriStripsShape>,
            Ptr,
        )
    ))
    .goes_by_address(&[0x00cd_2fd0])
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_viewer_strings_list_the_class_the_count_and_at_most_five_parts(e),
        1 => prepare_viewer_strings_of_a_shape_without_parts_stop_after_the_count(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a7_d330, 0x00a7_d4d0, 0x00a7_d510])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_collision_object_add_viewer_strings() {
    Diff::new(entry!(
        0x00c6_c430,
        shape_resources::bhk_ni_collision_object_add_viewer_strings(Ptr<BhkNiCollisionObject>, Ptr)
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_add_viewer_strings_lists_the_flags_and_the_world_object(e))
    .goes_by_address(&[0x00a7_d330, 0x00a7_d370, 0x00a7_d5e0, 0x00a8_1160])
    .run()
    .assert_same();
}

#[test]
fn shape_load_mesh_part() {
    Diff::new(entry!(
        0x00cc_c440,
        shape_resources::load_mesh_part(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_sub_part_load_reads_the_arrays_and_the_block(e))
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_list_shape_link_object() {
    Diff::new(entry!(
        0x00c8_b5e0,
        shape_resources::bhk_list_shape_link_object(Ptr, u32)
    ))
    .goes_by_address(SHAPE_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_link_object_collects_the_havok_shapes_and_wraps_the_mopp_kinds(e, 0),
        1 => prepare_link_object_collects_the_havok_shapes_and_wraps_the_mopp_kinds(e, 1),
        2 => prepare_link_object_warns_about_old_streams_with_only_convex_lists(e, 0),
        3 => prepare_link_object_warns_about_old_streams_with_only_convex_lists(e, 1),
        4 => prepare_link_object_warns_about_old_streams_with_only_convex_lists(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a6_3430, 0x00a6_3460])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_save_binary() {
    Diff::new(entry!(
        0x00ca_77f0,
        shape_resources::bhk_ni_tri_strips_shape_save_binary(Ptr<BhkNiTriStripsShape>, Ptr)
    ))
    .goes_by_address(&[0x00aa_10f0])
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_save_binary_of_an_empty_info_writes_two_zero_counts(e),
        1 => prepare_save_binary_writes_the_links_then_the_words_and_clears_the_info_variant_0(e),
        2 => prepare_save_binary_writes_the_links_then_the_words_and_clears_the_info_variant_1(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_4d50])
    .goes_by_address(&[0x00ca_4b20, 0x00ca_47f0])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_extended_mesh_shape_init() {
    Diff::new(entry!(
        0x00cc_c080,
        shape_resources::bhk_extended_mesh_shape_init(Ptr, u32)
    ))
    .goes_by_address(&[0x00d5_54c0])
    .goes_by_address(SHAPE_CALLS)
    .local_at(SLOT_C, 1, MESH_PART_RECORD_SIZE)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_builds_the_havok_shape_from_the_sub_parts(e),
        1 => prepare_init_without_sub_parts_makes_no_records(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d5_69c0])
    .run()
    .assert_same();
}

#[test]
fn shape_bhk_ni_tri_strips_shape_load_binary() {
    Diff::new(entry!(
        0x00ca_7a70,
        shape_resources::bhk_ni_tri_strips_shape_load_binary(Ptr<BhkNiTriStripsShape>, Ptr)
    ))
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_load_binary_of_an_old_stream_with_a_file_name_uses_it(e),
        1 => prepare_load_binary_of_a_new_stream_without_entries_reads_only_the_count(e),
        2 => prepare_load_binary_of_an_old_stream_warns_and_reads_the_old_mesh_block_variant_0(e),
        3 => prepare_load_binary_of_an_old_stream_warns_and_reads_the_old_mesh_block_variant_1(e),
        4 => prepare_load_binary_of_a_new_stream_appends_the_entries_variant_0(e),
        5 => prepare_load_binary_of_a_new_stream_appends_the_entries_variant_1(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00a5_d610])
    .goes_by_address(&[0x00c8_4d00])
    .goes_by_address(&[0x00ca_47f0])
    .goes_by_address(&[0x00a6_4670])
    .run()
    .assert_same();
}

#[test]
fn shape_split_mesh_parts() {
    Diff::new(entry!(
        0x00cc_c980,
        shape_resources::split_mesh_parts(Ptr, u32)
    ))
    .goes_by_address(&[0x00aa_10f0])
    .goes_by_address(SHAPE_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_conversion_splits_the_mesh_into_sub_parts(e),
        1 => prepare_conversion_drops_a_sub_part_without_triangles(e),
        _ => unreachable!(),
    })
    .translation_calls_plainly(&[0x00cc_b9a0])
    .run()
    .assert_same();
}

fn transfer_stream(e: &mut Engine, log: &Calls) -> u32 {
    let io = e.mem.alloc(0x20);
    e.mem.set_u32(io + 8, 0x0900_0008);
    e.mem.set_u32(io + 0xc, 0x0900_000c);
    let reader = Rc::clone(log);
    e.register_double(0x0900_0008, move |e, a| {
        reader.borrow_mut().push((0x0900_0008, a.to_vec()));
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, 0x10 + i as u8);
        }
        ret(a[2])
    });
    let writer = Rc::clone(log);
    e.register_double(0x0900_000c, move |_, a| {
        writer.borrow_mut().push((0x0900_000c, a.to_vec()));
        ret(a[2])
    });
    let stream = e.mem.alloc(0x300);
    e.mem.set_u32(stream + 0x24c, io);
    e.mem.set_u32(stream + 0x250, io);
    e.mem.set_u8(stream + 0x1e4, 1);
    e.mem.set_u8(stream + 0x1e5, 1);
    stream
}
