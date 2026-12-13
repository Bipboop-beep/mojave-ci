use data_objects::{
    multi_map, tracker, ArrayOfTuplesImplementation, HkDataClassDict, HkDataObjectDict,
    HkDataWorldDict, ObjectTracker,
};

use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::data_objects;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ALLOCATE: u32 = 0x0900_e004;
const ANY_SLOT: u32 = 0x0900_f000;
const ARRAY_GROW: u32 = 0x00c9_0940;
const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const ASSEMBLER_ADD_REFERENCE: u32 = 0x00c9_0510;
const ASSEMBLER_ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const ASSEMBLER_MEMORY_ROUTER: u32 = 0x00c8_5750;
const ASSEMBLER_MEM_COPY: u32 = 0x00cb_1260;
const BAR_SCALE: u32 = 0x0102_fc70;
const BUFFER_FREE: u32 = 0x0900_e010;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CHILDREN: u32 = 0x30;
const CLASS_MEMBER_ACCESSOR_AS_CSTRING: u32 = 0x00d8_7220;
const CLASS_MEMBER_ACCESSOR_CONSTRUCT: u32 = 0x00d8_71a0;
const COLOR_MAP_CLEAR: u32 = 0x00cb_1a90;
const COLOR_MAP_DELETE: u32 = 0x00a2_9680;
const COLOR_MAP_RESERVE: u32 = 0x00cb_1fe0;
const COUNTS: u32 = 0x20;
const CRT_MEMSET: u32 = 0x00ec_61c0;
const DATA_CLASS_CINFO_DESTRUCT: u32 = 0x00db_a490;
const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
const DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO: u32 = 0x00db_af10;
const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
const DATA_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00db_a6f0;
const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;
const DATA_CLASS_IS_NULL: u32 = 0x00db_a670;
const DATA_OBJECT_TYPE_NAME: u32 = 0x011b_7bfc;
const DEFAULT_TOTAL: u32 = 0x0101_3974;
const EASY_ALLOC: u32 = 0x00c8_5690;
const EASY_FREE: u32 = 0x00c8_56c0;
const ELS: u32 = 0x0900_2000;
const ERROR_REPORTER: u32 = 0x0126_8360;
const FACTOR_HALF: u32 = 0x0101_1588;
const FACTOR_PAIR_TWO: u32 = 0x0101_ff98;
const FACTOR_THREE_INNER: u32 = 0x010e_a5c0;
const FACTOR_THREE_OUTER: u32 = 0x0109_9ee0;
const FLOAT_TO_INT: u32 = 0x00cb_fef0;
const FLOOR_TO_INT: u32 = 0x00cb_fe20;
const FREE: u32 = 0x0900_e008;
const FREE_BLOCK: u32 = 0x4500_0101;
const FREE_DATA: u32 = 0x4500_0102;
const FTOL: u32 = 0x00ec_62c0;
const GENERATOR_CTOR: u32 = 0x00e0_65f0;
const GENERATOR_DTOR: u32 = 0x00e0_6650;
const GENERATOR_RESIZE: u32 = 0x00e0_6490;
const GLYPH_TABLE: u32 = 0x011b_dea0;
const HK_CLASS_GET_ATTRIBUTE: u32 = 0x00d4_7260;
const HK_CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
const HK_CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
const HK_CLASS_GET_NAME: u32 = 0x00d4_6d40;
const HK_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
const HK_CLASS_GET_PARENT: u32 = 0x00d4_6d50;
const HK_CLASS_MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
const HK_CLASS_MEMBER_GET_CLASS: u32 = 0x00d8_6920;
const HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
const HK_FLOOR: u32 = 0x00cb_fd80;
const HUNDRED: u32 = 0x0101_7a40;
const LIMIT_FLOOR_DOUBLE: u32 = 0x010e_a718;
const LIMIT_FLOOR_FLOAT: u32 = 0x010e_a710;
const LIMIT_UNSET: u32 = 0x0101_2054;
const MAP_GET: u32 = 0x00cb_1980;
const MAP_INSERT: u32 = 0x00cb_1870;
const MAP_SLOTS: u32 = 16;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const MEM_COPY: u32 = 0x00cb_1260;
const MEM_SET: u32 = 0x00ec_61c0;
const MONITOR_ALLOCATE: u32 = 0x4500_0100;
const MONITOR_ARRAY_RESERVE: u32 = 0x00c9_08c0;
const MONITOR_MEMORY_ROUTER: u32 = 0x00c8_5750;
const MONITOR_MEM_COPY: u32 = 0x00cb_1260;
const MONITOR_MEM_SET: u32 = 0x00cb_1280;
const MULTI_MAP_CONSTRUCT: u32 = 0x00dc_9e70;
const MULTI_MAP_INSERT: u32 = 0x00dc_9ec0;
const NODE_FLAGS: u32 = 0x50;
const NODE_KIND: u32 = 0x54;
const NODE_NAME: u32 = 0x4c;
const NODE_SIZE: u32 = 0x58;
const NOT_OWNED: u32 = 0x8000_0000;
const ONE_DOUBLE: u32 = 0x0101_2070;
const OSTREAM_CONSTRUCT: u32 = 0x00cb_1600;
const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
const OSTREAM_WRITE_INT: u32 = 0x00cc_0280;
const OSTREAM_WRITE_STRING: u32 = 0x00cc_01c0;
const PLANE_FIFTH: u32 = 0x0101_df44;
const PLANE_HALF: u32 = 0x0101_6248;
const PLANE_NEGATIVE_ONE: u32 = 0x0101_2054;
const PLANE_ONE: u32 = 0x0101_2068;
const PLANE_QUARTER: u32 = 0x0101_622c;
const PLANE_THREE: u32 = 0x0101_7718;
const PLANE_THREE_TENTHS: u32 = 0x0101_7870;
const PLANE_TWENTIETH: u32 = 0x0101_81bc;
const PLANE_VALUE_32: u32 = 0x010e_a5d4;
const PLANE_VALUE_34: u32 = 0x010e_a5d0;
const POINTER_MAP_AFTER_CLEAR: u32 = 0x00a2_9680;
const POINTER_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const POINTER_MAP_FIND_KEY: u32 = 0x00cb_18f0;
const POINTER_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const POINTER_MAP_REMOVE: u32 = 0x00cb_19b0;
const POINTER_MAP_RESET: u32 = 0x00cb_1a60;
const PRINTF: u32 = 0x00cc_0410;
const QUARTER: u32 = 0x0102_90b0;
const QUICK_SORT: u32 = 0x00e1_0760;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SCALE_FACTOR: u32 = 0x0106_b9e8;
const SCALE_INFO_FACTOR: u32 = 0x0108_e058;
const SCALE_INFO_FLOOR: u32 = 0x0101_2060;
const SCALE_INFO_NUMERATOR: u32 = 0x010e_a5c8;
const SIZE_MAP_DELETE: u32 = 0x00d8_77d0;
const SIZE_MAP_GET: u32 = 0x00d8_7800;
const SIZE_MAP_INSERT: u32 = 0x00d8_74d0;
const SIZE_MAP_IS_VALID: u32 = 0x00d8_74b0;
const SIZE_MAP_ITERATOR: u32 = 0x00d8_7410;
const SIZE_MAP_NEW: u32 = 0x00d8_7790;
const SIZE_MAP_NEXT: u32 = 0x00d8_7480;
const SIZE_MAP_VALUE: u32 = 0x00d8_7440;
const SLOT_A: u32 = 0x0900_b000;
const SLOT_B: u32 = 0x0900_b004;
const SLOT_C: u32 = 0x0900_b008;
const SLOT_D: u32 = 0x0900_b00c;
const SLOT_E: u32 = 0x0900_b010;
const SMOOTHING: u32 = 0x0103_c7c8;
const SMOOTH_LIMIT: u32 = 0x011b_dd84;
const SNPRINTF: u32 = 0x00cb_0f60;
const SPLIT_LANE_FILL: u32 = 0x0101_1d78;
const SPLIT_THRESHOLD: u32 = 0x0101_ffa0;
const SPLIT_THRESHOLD_NEGATIVE: u32 = 0x0106_b170;
const SRC: u32 = 0x0900_4000;
const START_TIME: u32 = 0x40;
const START_UNSET: u32 = 0x010e_a720;
const STREAM_PUT_CHAR: u32 = 0x00cc_01a0;
const STREAM_PUT_STRING: u32 = 0x00cc_01c0;
const STREAM_WRITE: u32 = 0x00cc_0470;
const STRING_DUP: u32 = 0x00cb_1410;
const STRING_FREE: u32 = 0x00cb_13c0;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
const STRING_MAP_FIND_ITERATOR: u32 = 0x00d8_7580;
const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;
const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
const STR_CASE_CMP: u32 = 0x00cb_0fe0;
const STR_CMP: u32 = 0x00cb_0fa0;
const STR_LEN: u32 = 0x00cb_10d0;
const STUB_A: u32 = 0x0910_0000;
const STUB_B: u32 = 0x0910_1000;
const TEMP_ALLOCATE: u32 = 0x0900_e10c;
const TEMP_BUFFER_FREE: u32 = 0x0900_e110;
const TEXT: u32 = 0xaaaa;
const TEXT_STREAM_DELETE: u32 = 0x00cc_00e0;
const TEXT_STREAM_NEW: u32 = 0x00cc_0630;
const THOUSAND: u32 = 0x0101_7b70;
const THOUSANDTH: u32 = 0x0101_6978;
const TICK_THRESHOLD: u32 = 0x0101_712c;
const TUP: u32 = 0x0900_1000;
const TWO_POW_32: u32 = 0x0109_9378;
const TWO_POW_32_DOUBLE: u32 = 0x0101_a6b8;
const TYPE_FROM_MEMBER_TYPE: u32 = 0x00dc_1c50;
const UID_FROM_CLASS_VERSION_CACHE: u32 = 0x00dc_8d20;
const VALIDATE_JUMP_COMMANDS: u32 = 0x00e0_6480;
const VWS: u32 = 0x0900_3000;
const DICTIONARY_CALLS: &[u32] = &[
    0x00a2_9680,
    0x00c8_5690,
    0x00c8_5750,
    0x00c9_08c0,
    0x00c9_0940,
    0x00cb_1260,
    0x00cb_1280,
    0x00cb_13c0,
    0x00cb_1600,
    0x00cb_1980,
    0x00cb_1a90,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cc_0630,
    0x00cd_1e20,
    0x00d4_6d40,
    0x00d4_6d50,
    0x00d4_6f70,
    0x00d4_6f80,
    0x00d4_7120,
    0x00d4_7260,
    0x00d8_6920,
    0x00d8_6940,
    0x00d8_6960,
    0x00d8_71a0,
    0x00d8_7220,
    0x00d8_7410,
    0x00d8_7440,
    0x00d8_74b0,
    0x00d8_7790,
    0x00d8_77d0,
    0x00db_a490,
    0x00db_a650,
    0x00db_a660,
    0x00db_a670,
    0x00db_a680,
    0x00db_a690,
    0x00db_a6a0,
    0x00db_a6f0,
    0x00db_af10,
    0x00dc_73e0,
    0x00dc_7d20,
    0x00dc_8270,
    0x00dc_85a0,
    0x00dc_88c0,
    0x00dc_8d20,
    0x00dc_8d70,
    0x00dc_8e30,
    0x00dc_8e50,
    0x00dc_8ea0,
    0x00dc_8fc0,
    0x00dc_8fe0,
    0x00dc_9030,
    0x00dc_90a0,
    0x00dc_90f0,
    0x00dc_9180,
    0x00dc_92d0,
    0x00dc_9470,
    0x00dc_9710,
    0x00dc_9c20,
    0x00dc_9e70,
    0x00dc_9ec0,
    0x00dc_9f20,
    0x00dc_a820,
    0x00dc_b4b0,
    0x00dc_b550,
    0x00dc_b990,
    0x00dc_ba40,
    0x00dc_bdd0,
    0x00e0_6490,
    0x00e0_65f0,
    0x00e0_6650,
    0x00e0_66f0,
    0x00e0_6730,
    0x00e0_67b0,
    0x00e0_6800,
    0x00e0_6880,
    0x00e0_6920,
    0x00e0_69a0,
    0x00e0_6af0,
    0x00e0_6c40,
    0x00e0_6cb0,
    0x00e0_7040,
    0x00e0_7070,
    0x00e0_7160,
    0x00e0_7400,
    0x00e0_7510,
    0x00e0_7550,
    0x00e0_7c50,
    0x00e0_7ca0,
    0x00e0_7da0,
    0x00e0_8040,
    0x00e0_8240,
    0x00e0_84f0,
    0x00e0_8a60,
    0x00e0_9540,
    0x00e0_95d0,
    0x00e0_c1c0,
    0x00e0_c210,
    0x00e0_c320,
    0x00e0_c5e0,
    0x00e0_c700,
    0x00e0_c860,
    0x00e0_c8e0,
    0x00e0_cc40,
    0x00e0_cec0,
    0x00e0_d180,
    0x00e0_d2c0,
    0x00e0_d880,
    0x00e0_daf0,
    0x00e0_e0c0,
    0x00e0_e470,
    0x00e0_e630,
    0x00e0_ee00,
    0x00e0_f880,
    0x00e1_0820,
    0x00e1_08b0,
    0x00ec_62c0,
];

struct Scene {
    trees: u32,
    layout: u32,
    analyzer: u32,
}
type StringMaps = Rc<RefCell<HashMap<u32, Vec<(String, u32, u32)>>>>;
type PrintEvent = (u32, usize, Vec<u32>);
type SizeMapEntries = Rc<RefCell<Vec<(Vec<u8>, u32)>>>;
type Event = (u32, Vec<u32>);
fn array_init_empty(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let data = e.mem.u32(node + CHILDREN);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}
fn adding_fixture(e: &mut Engine) -> (u32, u32, u32) {
    basics(e);
    let maps = string_maps(e);
    let (world, tracker) = make_world(e);
    let name = text(e, "c1");
    put_entry(&maps, tracker + 0x4c, "c1", name, name);
    let owner = e.mem.alloc(0x10);
    e.mem.set_u32(owner + 8, tracker);
    e.register_double(SLOT_A, move |_, _| dict_ret(owner));
    e.register_double(SLOT_B, |_, _| dict_ret(0));
    e.register_double(SLOT_D, |_, _| dict_ret(5));
    e.register_double(SLOT_E, |_, _| Ret::default());
    e.mem.set_u32(0x010d_707c + 0x10, SLOT_E);
    let handle = e.mem.alloc(0x10);
    let class = class_with_methods(e, world, &[(name, handle, 1)], 0);
    let vtable = e.mem.u32(class);
    e.mem.set_u32(vtable + 4, SLOT_A);
    e.mem.set_u32(vtable + 0x2c, SLOT_B);
    let this = object_with(e, 0x20, &[(0x14, SLOT_D)]);
    e.mem.set_u32(this + 0x18, class);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    (this, class, name)
}

fn adopt(e: &mut Engine, parent: u32, child: u32) {
    let mut data = e.mem.u32(parent + CHILDREN);
    if data == 0 {
        data = e.mem.alloc(64);
        e.mem.set_u32(parent + CHILDREN, data);
        e.mem.set_u32(parent + CHILDREN + 8, 16 | NOT_OWNED);
    }
    let size = e.mem.u32(parent + CHILDREN + 4);
    e.mem.set_u32(data + 4 * size, child);
    e.mem.set_u32(parent + CHILDREN + 4, size + 1);
    e.mem.set_u32(child + 0x48, parent);
}

fn analyzer(e: &mut Engine, threads: u32) -> u32 {
    let this = e.mem.alloc(0x30);
    let arrays = e.mem.alloc(12 * threads.max(1));
    for thread in 0..threads {
        e.mem.set_u32(arrays + 12 * thread + 8, NOT_OWNED);
    }
    e.mem.set_u32(this, arrays);
    e.mem.set_u32(this + 4, threads);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0xc, buffer);
    this
}

fn assemble_setup(e: &mut Engine) -> (u32, u32, u32) {
    new_engine(e);
    install_float_doubles(e);
    map_split_constants(e);
    install_arrays(e);
    install_generator_doubles(e);
    e.register_double(ASSEMBLER_ADD_REFERENCE, |_, _| Ret::default());
    let (this, generator) = make_assembler(e, 0x100);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + 0x18, 0x00e0_7b90);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 0x70, 5);
    let node = make_leaf(e, 5);
    e.mem.set_u32(node + 0x28, 0x100);
    for lane in 0..3u32 {
        e.mem.set_f32(node + 0x10 + 8 * lane, 10.0);
    }
    (this, generator, node)
}

fn assign_fixture(e: &mut Engine, member_type: u32) -> u32 {
    basics(e);
    let class = class_dict(e, 0, &[(0xa0, 0, member_type)]);
    dict_object(e, class, &[])
}

fn basics(e: &mut Engine) -> (u32, u32, u32) {
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 4, ALLOCATE);
    e.mem.set_u32(vtable + 8, FREE);
    e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
    let allocator = e.mem.alloc(8);
    e.mem.set_u32(allocator, vtable);
    let temp_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(temp_vtable + 0xc, TEMP_ALLOCATE);
    e.mem.set_u32(temp_vtable + 0x10, TEMP_BUFFER_FREE);
    let temp_allocator = e.mem.alloc(8);
    e.mem.set_u32(temp_allocator, temp_vtable);
    let stack = e.mem.alloc(0x2000);
    let block = e.mem.alloc(0x20);
    e.mem.set_u32(block, stack);
    e.mem.set_u32(block + 0xc, temp_allocator);
    e.mem.set_u32(block + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| dict_ret(block));
    e.register_double(ALLOCATE, |e, a| dict_ret(e.mem.alloc(a[1])));
    e.register_double(TEMP_ALLOCATE, |e, a| {
        let wanted = e.mem.u32(a[1]);
        dict_ret(e.mem.alloc(wanted))
    });
    for address in [FREE, BUFFER_FREE, TEMP_BUFFER_FREE] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(ARRAY_GROW, |e, a| {
        let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
        dict_grow(e, a[1], a[2], (capacity * 2).max(4));
        Ret::default()
    });
    e.register_double(ARRAY_RESERVE, |e, a| {
        dict_grow(e, a[1], a[3], a[2]);
        Ret::default()
    });
    e.register_double(MEM_COPY, |e, a| {
        for i in 0..a[2] {
            let byte = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, byte);
        }
        dict_ret(a[0])
    });
    e.register_double(MEM_SET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        dict_ret(a[0])
    });
    e.register_double(STRING_DUP, |e, a| {
        let copy = read_text(e, a[0]);
        dict_ret(text(e, &copy))
    });
    for address in [STRING_FREE, ADD_REFERENCE, REMOVE_REFERENCE] {
        e.register_double(address, |_, _| Ret::default());
    }
    (block, allocator, stack)
}

fn calls_to(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    let log = e.call_log.clone().unwrap();
    log.into_iter()
        .filter(|call| call.0 == address)
        .map(|call| call.1)
        .collect()
}

fn chain_add(e: &mut Engine, multi: u32, key: u32, value: u32) {
    let entries = e.mem.u32(multi);
    let size = e.mem.u32(multi + 4);
    e.mem.set_u32(entries + size * 8, value);
    e.mem.set_i32(entries + size * 8 + 4, -1);
    e.mem.set_u32(multi + 4, size + 1);
    let map = multi + multi_map::MAP;
    let table = e.mem.u32(map);
    match table_find(e, map, key) {
        None => {
            let slot = (0..MAP_SLOTS)
                .find(|slot| e.mem.u32(table + slot * 8) == 0)
                .expect("a free slot");
            e.mem.set_u32(table + slot * 8, key);
            e.mem.set_u32(table + slot * 8 + 4, size);
        }
        Some(slot) => {
            let mut index = e.mem.u32(table + slot * 8 + 4);
            while e.mem.i32(entries + index * 8 + 4) != -1 {
                index = e.mem.i32(entries + index * 8 + 4) as u32;
            }
            e.mem.set_u32(entries + index * 8 + 4, size);
        }
    }
}

fn chunk_inner_node(e: &mut Engine) -> (u32, u32, u32, u32, u32, u32) {
    let node = e.mem.alloc(0x80);
    let vector = e.mem.alloc(0x10);
    e.mem.set_u32(node + 0x60, vector);
    e.mem.set_f32(node + 0x64, 4.0);
    e.mem.set_f32(node + 0x68, 6.0);
    let later = make_big_leaf(e, 0x100_0042);
    let earlier = make_big_leaf(e, 0x100_0043);
    e.mem.set_u32(node + 0x74, later);
    e.mem.set_u32(node + 0x70, earlier);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    e.mem.set_u32(info + 0x24, 1);
    e.mem.set_u32(info + 0x44, 1);
    (node, later, earlier, second, info, 0)
}

fn chunk_points_rig(e: &mut Engine, limit: i32) -> (u32, u32, u32) {
    new_engine(e);
    install_float_doubles(e);
    map_split_constants(e);
    install_arrays(e);
    install_generator_doubles(e);
    let (this, generator) = make_assembler(e, 0x100);
    let table = e.mem.alloc(0x60);
    e.mem.set_u32(this + 0x14, table);
    e.mem.set_i32(table, limit);
    let records = e.mem.alloc(0x40);
    e.mem.set_u32(table + 0x10, records);
    e.mem.set_u32(table + 0x18, 4);
    e.mem.set_f32(this + 0x3c, 2.0);
    (this, generator, table)
}

fn chunk_table(e: &mut Engine, embedder: u32) -> (u32, u32) {
    let this = e.mem.alloc(0x80);
    let table = e.mem.alloc(0x60);
    e.mem.set_u32(this + 0x14, table);
    e.mem.set_u32(table + 0x1c, embedder);
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(table + 4, data);
    e.mem.set_u32(table + 0xc, 8);
    (this, table)
}

fn class_dict(e: &mut Engine, world: u32, members: &[(u32, u32, u32)]) -> u32 {
    let class = e.mem.alloc(0x40);
    e.mem.set_u32(class + 8, 1);
    e.mem.set_u32(class + 0xc, world);

    let data = e.mem.alloc(0x18 + 0x18 * members.len().max(1) as u32) + 0x18;
    for (i, (name, handle, member_type)) in members.iter().enumerate() {
        let record = data + 0x18 * i as u32;
        e.mem.set_u32(record, *name);
        e.mem.set_u32(record + 4, *handle);
        e.mem.set_u32(record + 0x10, *member_type);
    }
    e.mem.set_u32(class + 0x28, data);
    e.mem.set_u32(class + 0x2c, members.len() as u32);
    e.mem.set_u32(class + 0x30, members.len().max(1) as u32);
    class
}

fn class_vtable_for_new_classes(e: &mut Engine) {
    e.mem.set_u32(0x010d_73c8 + 8, 0x00dc_ac10);
    e.mem.set_u32(0x010d_73c8 + 0x10, SLOT_D);
    e.register_double(SLOT_D, |e, a| dict_ret(e.mem.u32(a[0] + 0x18)));
}

fn class_with_methods(e: &mut Engine, world: u32, members: &[(u32, u32, u32)], parent: u32) -> u32 {
    e.register_double(SLOT_C, |e, a| dict_ret(e.mem.u32(a[0] + 0x2c)));
    let class = class_with_slots(e, world, &[(0x18, SLOT_C), (0x24, 0x00dc_ad80)]);
    let donor = class_dict(e, world, members);
    for offset in [0x28u32, 0x2c, 0x30] {
        let word = e.mem.u32(donor + offset);
        e.mem.set_u32(class + offset, word);
    }
    e.mem.set_u32(class + 0x18, parent);
    class
}

fn class_with_slots(e: &mut Engine, world: u32, slots: &[(u32, u32)]) -> u32 {
    let class = class_dict(e, world, &[]);
    let prototype = object_with(e, 8, slots);
    let vtable = e.mem.u32(prototype);
    e.mem.set_u32(class, vtable);
    class
}

fn data_class_doubles(e: &mut Engine, parent: bool) {
    let (src, par, member) = (text(e, "Src"), text(e, "Par"), text(e, "mem"));
    e.register_double(DATA_CLASS_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        dict_ret(a[0])
    });
    e.register_double(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
    e.register_double(DATA_CLASS_CINFO_DESTRUCT, |_, _| Ret::default());
    e.register_double(DATA_CLASS_GET_NAME, move |e, a| {
        dict_ret(if e.mem.u32(a[0]) == 0x77 { par } else { src })
    });
    e.register_double(DATA_CLASS_GET_VERSION, |_, _| dict_ret(3));
    e.register_double(DATA_CLASS_GET_PARENT, move |e, a| {
        e.mem.set_u32(a[1], if parent { 0x77 } else { 0 });
        dict_ret(a[1])
    });
    e.register_double(DATA_CLASS_IS_NULL, |e, a| {
        dict_ret(u32::from(e.mem.u32(a[0]) == 0))
    });
    e.register_double(DATA_CLASS_GET_NUM_DECLARED_MEMBERS, |_, _| dict_ret(1));
    e.register_double(DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO, move |e, a| {
        let data = e.mem.u32(a[1]);
        e.mem.set_u32(data, member);
        e.mem.set_u32(data + 8, 5);
        e.mem.set_u32(data + 0x10, 6);
        Ret::default()
    });
}

fn diagonal_glyph(e: &mut Engine, glyph: u32) {
    let rows = e.mem.alloc(0x20);
    for y in 0..7u32 {
        e.mem
            .set_u32(rows + 0x18 - 4 * y, 0xf000_0000u32 >> (4 * y));
    }
    e.mem.set_u32(GLYPH_TABLE + 4 * glyph, rows);
}

fn dict_calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .map(|log| {
            log.iter()
                .filter(|(a, _)| *a == addr)
                .map(|(_, words)| words.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn dict_fresh(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.call_log = Some(Vec::new());
}

fn dict_grow(e: &mut Engine, array: u32, element_size: u32, capacity: u32) {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let block = e.mem.alloc(capacity * element_size);
    for i in 0..size * element_size {
        let byte = e.mem.u8(data + i);
        e.mem.set_u8(block + i, byte);
    }
    e.mem.set_u32(array, block);
    e.mem.set_u32(array + 8, capacity);
}

fn dict_object(e: &mut Engine, class: u32, records: &[(u32, u32)]) -> u32 {
    let object = e.mem.alloc(0x1c);
    e.mem.set_u32(object + 8, 1);
    e.mem.set_u32(object + 0xc, class);
    let data = e.mem.alloc(0x10 * records.len().max(1) as u32);
    for (i, (name, value)) in records.iter().enumerate() {
        e.mem.set_u32(data + 0x10 * i as u32, *name);
        e.mem.set_u32(data + 0x10 * i as u32 + 8, *value);
    }
    e.mem.set_u32(object + 0x10, data);
    e.mem.set_u32(object + 0x14, records.len() as u32);
    e.mem.set_u32(object + 0x18, records.len().max(1) as u32);
    object
}

fn dict_ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn dict_stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x80);
    for slot in (0..0x80).step_by(4) {
        e.mem.set_u32(vtable + slot, base + slot);
        e.register_double(base + slot, |_, _| dict_ret(0x99));
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

fn double_words(value: f64) -> [u32; 2] {
    let bits = value.to_bits();
    [bits as u32, (bits >> 32) as u32]
}

fn empty_array(e: &mut Engine) -> u32 {
    let array = e.mem.alloc(0x10);
    array_init_empty(e, array);
    array
}

fn entry_named(entries: &SizeMapEntries, name: &str) -> u32 {
    entries
        .borrow()
        .iter()
        .find(|entry| entry.0 == name.as_bytes())
        .map(|entry| entry.1)
        .unwrap()
}

fn first_value(e: &Engine, object: u32) -> (u32, u32) {
    let data = e.mem.u32(object + 0x10);
    (e.mem.u32(data + 8), e.mem.u32(data + 0xc))
}

fn fresh(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
    e.call_log = Some(Vec::new());
}

fn handle_doubles(e: &mut Engine) {
    e.register_double(UID_FROM_CLASS_VERSION_CACHE, |_, a| dict_ret(a[1]));
}

fn install_arrays(e: &mut Engine) -> (u32, u32) {
    let allocator = make_object(e, 0x10, 0x0900_0010);
    let vtable = e.mem.u32(allocator);
    e.mem.set_u32(vtable + 4, 0x0900_0011);
    e.register_double(0x0900_0010, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(0x0900_0011, |e, a| word(e.mem.alloc(a[1])));
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(ASSEMBLER_MEMORY_ROUTER, move |_, _| word(router));
    e.register_double(ASSEMBLER_ARRAY_RESERVE_MORE, |e, a| {
        let (array, element) = (a[1], a[2]);
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(16 * element);
        for index in 0..size * element / 4 {
            let value = e.mem.u32(old + 4 * index);
            e.mem.set_u32(data + 4 * index, value);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, 16);
        Ret::default()
    });
    e.register_double(ARRAY_INSERT_AT, |e, a| {
        let (array, index, source, count) = (a[0], a[2], a[3], a[4]);
        if e.mem.u32(array) == 0 {
            let data = e.mem.alloc(0x100);
            e.mem.set_u32(array, data);
        }
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        for position in (index..size).rev() {
            let value = e.mem.u32(data + 4 * position);
            e.mem.set_u32(data + 4 * (position + count), value);
        }
        for position in 0..count {
            let value = e.mem.u32(source + 4 * position);
            e.mem.set_u32(data + 4 * (index + position), value);
        }
        e.mem.set_u32(array + 4, size + count);
        Ret::default()
    });
    e.register_double(ASSEMBLER_MEM_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        word(a[0])
    });
    (allocator, router)
}

fn install_color_maps(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u32, u32)>>> {
    let inserted = Rc::new(RefCell::new(Vec::<(u32, u32, u32)>::new()));
    let entries = inserted.clone();
    e.register_double(MAP_GET, move |e, a| {
        match entries
            .borrow()
            .iter()
            .find(|entry| entry.0 == a[0] && entry.1 == a[1])
        {
            Some(entry) => {
                e.mem.set_u32(a[2], entry.2);
                Ret::default()
            }
            None => Ret {
                eax: 1,
                ..Ret::default()
            },
        }
    });
    let entries = inserted.clone();
    e.register_double(MAP_INSERT, move |_, a| {
        entries.borrow_mut().push((a[0], a[2], a[3]));
        Ret::default()
    });
    inserted
}

fn install_entry_walk(e: &mut Engine, entries: &SizeMapEntries) {
    let cleared = entries.clone();
    e.register_double(SIZE_MAP_NEW, move |e, a| {
        cleared.borrow_mut().clear();
        e.mem.set_u32(a[0] + 4, 0);
        Ret::default()
    });
    e.register_double(SIZE_MAP_ITERATOR, |_, _| Ret::default());
    let valid = entries.clone();
    e.register_double(SIZE_MAP_IS_VALID, move |e, a| {
        e.mem
            .set_u8(a[1], u8::from((a[2] as usize) < valid.borrow().len()));
        Ret::default()
    });
    let values = entries.clone();
    e.register_double(SIZE_MAP_VALUE, move |_, a| Ret {
        eax: values.borrow()[a[1] as usize].1,
        ..Ret::default()
    });
    e.register_double(SIZE_MAP_NEXT, |_, a| Ret {
        eax: a[1] + 1,
        ..Ret::default()
    });
    e.register_double(SIZE_MAP_DELETE, |_, _| Ret::default());
    e.register_double(QUICK_SORT, |e, a| {
        let mut sorted: Vec<u32> = (a[1]..=a[2])
            .map(|index| e.mem.u32(a[0] + 4 * index))
            .collect();
        sorted.sort_by(|x, y| e.mem.f32(x + 4).partial_cmp(&e.mem.f32(y + 4)).unwrap());
        for (index, entry) in sorted.into_iter().enumerate() {
            e.mem.set_u32(a[0] + 4 * (a[1] + index as u32), entry);
        }
        Ret::default()
    });
    e.register_double(0x00dd_eff0, |_, _| Ret::default());
}

fn install_float_doubles(e: &mut Engine) {
    e.register_double(
        FLOAT_TO_INT,
        |_, a| word(f32::from_bits(a[0]) as i32 as u32),
    );
    e.register_double(FLOOR_TO_INT, |_, a| {
        word(f32::from_bits(a[0]).floor() as i32 as u32)
    });
    e.register_double(HK_FLOOR, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).floor()),
        ..Ret::default()
    });
}

fn install_generator_doubles(e: &mut Engine) {
    e.register_double(GENERATOR_CTOR, |e, a| {
        let (this, capacity) = (a[0], a[1]);
        let buffer = e.mem.alloc(capacity);
        e.mem.set_u32(this + 8, capacity);
        e.mem.set_u32(this + 0xc, 0);
        e.mem.set_u32(this + 0x10, buffer);
        word(this)
    });
    e.register_double(GENERATOR_DTOR, |_, _| Ret::default());
}

fn install_map(e: &mut Engine, pairs: Vec<(u32, u32)>) {
    e.register_double(MAP_GET, move |e, a| {
        match pairs.iter().find(|pair| pair.0 == a[1]) {
            Some(pair) => {
                e.mem.set_u32(a[2], pair.1);
                Ret::default()
            }
            None => Ret {
                eax: 1,
                ..Ret::default()
            },
        }
    });
}

fn install_router(e: &mut Engine, allocator: u32) {
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(ASSEMBLER_MEMORY_ROUTER, move |_, _| word(router));
}

fn install_size_map(e: &mut Engine) -> SizeMapEntries {
    let entries: SizeMapEntries = Rc::new(RefCell::new(Vec::new()));
    let found = entries.clone();
    e.register_double(SIZE_MAP_GET, move |e, a| {
        let key = e.mem.cstr(a[1]);
        let value = found
            .borrow()
            .iter()
            .find(|entry| entry.0 == key)
            .map_or(a[2], |entry| entry.1);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
    let inserted = entries.clone();
    e.register_double(SIZE_MAP_INSERT, move |e, a| {
        let key = e.mem.cstr(a[1]);
        let mut entries = inserted.borrow_mut();
        entries.push((key, a[2]));
        let count = entries.len() as u32;
        e.mem.set_u32(a[0] + 4, count);
        Ret::default()
    });
    entries
}

fn make_array(e: &mut Engine, capacity: u32, element: u32) -> u32 {
    let array = e.mem.alloc(0x10);
    let data = e.mem.alloc(capacity * element);
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 8, capacity);
    array
}

fn make_assembler(e: &mut Engine, capacity: u32) -> (u32, u32) {
    let this = e.mem.alloc(0x80);
    let generator = make_generator(e, capacity);
    e.mem.set_u32(this + 0x10, generator);
    (this, generator)
}

fn make_big_leaf(e: &mut Engine, distance: u32) -> u32 {
    let node = make_leaf(e, distance);
    e.mem.set_u32(node + 0x2c, 1);
    e.mem.set_u32(node + 0x30, 9);
    node
}

fn make_generator(e: &mut Engine, capacity: u32) -> u32 {
    let generator = e.mem.alloc(0x20);
    let buffer = e.mem.alloc(capacity);
    e.mem.set_u32(generator + 8, capacity);
    e.mem.set_u32(generator + 0x10, buffer);
    generator
}

fn make_leaf(e: &mut Engine, distance: u32) -> u32 {
    let node = e.mem.alloc(0x80);
    let terminals = e.mem.alloc(0x20);
    e.mem.set_u32(terminals, distance);
    e.mem.set_u32(terminals + 0x10, distance + 0x1000);
    e.mem.set_u32(node + 0x60, terminals);
    e.mem.set_u8(node + 4, 1);
    node
}

fn make_object(e: &mut Engine, slot: u32, target: u32) -> u32 {
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + slot, target);
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    object
}

fn make_world(e: &mut Engine) -> (u32, u32) {
    let world = e.mem.alloc(0x0c);
    let tracker = e.mem.alloc(0x88);
    e.mem.set_u32(world + 8, tracker);
    (world, tracker)
}

fn make_world_with_maps(e: &mut Engine) -> (u32, u32) {
    let (world, tracker) = make_world(e);
    multi_map_at(e, tracker + tracker::DERIVED_MAP);
    multi_map_at(e, tracker + tracker::OBJECT_MAP);
    multi_map_at(e, tracker + tracker::ARRAY_MAP);
    (world, tracker)
}

fn map_f32(e: &mut Engine, addr: u32, value: f32) {
    e.map(addr, 4);
    e.mem.set_f32(addr, value);
}

fn map_f64(e: &mut Engine, addr: u32, value: f64) {
    e.map(addr, 8);
    e.mem.set_f64(addr, value);
}

fn map_split_constants(e: &mut Engine) {
    map_f64(e, SPLIT_THRESHOLD, f64::from(0.1f32));
    map_f64(e, SPLIT_THRESHOLD_NEGATIVE, f64::from(-0.1f32));
    map_f32(e, SPLIT_LANE_FILL, 0.0);
    map_f64(e, FACTOR_HALF, 0.5);
    map_f64(e, FACTOR_PAIR_TWO, f64::from_bits(0x3ff6_a09e_6000_0000));
    map_f64(e, FACTOR_THREE_OUTER, f64::from_bits(0x3fd5_5555_6000_0000));
    map_f64(e, FACTOR_THREE_INNER, f64::from_bits(0x3ffb_b67a_e000_0000));
    map_f64(e, SCALE_FACTOR, f64::from(0.9f32));
    map_f64(e, SCALE_INFO_FLOOR, 0.0);
    map_f64(e, SCALE_INFO_NUMERATOR, 255.0);
    map_f64(e, SCALE_INFO_FACTOR, 65536.0);
}

fn map_value(maps: &StringMaps, map: u32, key: &str) -> Option<u32> {
    maps.borrow()
        .get(&map)
        .and_then(|m| m.iter().find(|entry| entry.0 == key).map(|entry| entry.2))
}

fn member_world(e: &mut Engine) -> (u32, u32, u32, u32, u32, u32, u32) {
    let maps = string_maps(e);
    pointer_maps(e);
    let (world, tracker) = make_world_with_maps(e);
    let (a, b) = (text(e, "A"), text(e, "B"));
    put_entry(&maps, tracker + 0x4c, "A", a, a);
    put_entry(&maps, tracker + 0x4c, "B", b, b);
    let class = class_dict(e, world, &[(a, 0, 8), (b, 0, 8)]);
    let cname = text(e, "C");
    put_entry(&maps, tracker, "C", cname, class);
    e.register_double(DATA_CLASS_GET_NAME, move |_, _| dict_ret(cname));
    let object = dict_object(e, class, &[(b, 0), (a, 0)]);
    chain_add(e, tracker + tracker::OBJECT_MAP, class, object);
    let array = e.mem.alloc(0x20);
    let records = e.mem.alloc(0x10);
    let (first, second) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
    e.mem.set_u32(first + 8, 2);
    e.mem.set_u32(second + 8, 2);
    e.mem.set_u32(records, a);
    e.mem.set_u32(records + 4, first);
    e.mem.set_u32(records + 8, b);
    e.mem.set_u32(records + 0xc, second);
    e.mem.set_u32(array + 0xc, records);
    e.mem.set_u32(array + 0x10, 2);
    chain_add(e, tracker + tracker::ARRAY_MAP, class, array);
    let handle = e.mem.alloc(4);
    e.mem.set_u32(handle, class);
    (world, class, object, array, a, b, handle)
}

fn monitor_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.put_vtable(
        0x4400_0000,
        &[0, MONITOR_ALLOCATE, FREE_BLOCK, 0, FREE_DATA],
    );
    let allocator = e.mem.alloc(8);
    e.mem.set_u32(allocator, 0x4400_0000);
    let router = e.mem.alloc(0x24);
    for offset in [0xc, 0x10, 0x14] {
        e.mem.set_u32(router + offset, allocator);
    }
    e.register_double(MONITOR_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.register_double(MONITOR_ALLOCATE, |e, a| Ret {
        eax: e.mem.alloc(a[1]),
        ..Ret::default()
    });
    e.register_double(FREE_BLOCK, |_, _| Ret::default());
    e.register_double(FREE_DATA, |_, _| Ret::default());
    e.register_double(PRINTF, |_, _| Ret::default());
    e.register_double(SNPRINTF, |_, _| Ret::default());
    e.register_double(MONITOR_MEM_SET, |e, a| {
        for at in 0..a[2] {
            e.mem.set_u8(a[0] + at, a[1] as u8);
        }
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(MONITOR_ARRAY_RESERVE, |e, a| {
        monitor_grow(e, a[1], a[2], a[3]);
        Ret::default()
    });
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
        monitor_grow(e, a[1], (capacity * 2).max(4), a[2]);
        Ret::default()
    });
    e.register_double(STR_CMP, |e, a| {
        let (first, second) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        Ret {
            eax: match first.cmp(&second) {
                std::cmp::Ordering::Less => u32::MAX,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            },
            ..Ret::default()
        }
    });
    e.register_double(STR_CASE_CMP, |e, a| {
        let first = e.mem.cstr(a[0]).to_ascii_lowercase();
        let second = e.mem.cstr(a[1]).to_ascii_lowercase();
        Ret {
            eax: match first.cmp(&second) {
                std::cmp::Ordering::Less => u32::MAX,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            },
            ..Ret::default()
        }
    });
    e.register_double(0x00dd_eff0, |_, _| Ret::default());
    e.register_double(STR_LEN, |e, a| Ret {
        eax: e.mem.cstr(a[0]).len() as u32,
        ..Ret::default()
    });
    e.register_double(CRT_MEMSET, |e, a| {
        for at in 0..a[2] {
            e.mem.set_u8(a[0] + at, a[1] as u8);
        }
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        Ret {
            eax: {
                let [lo, mid_low, mid_high, hi, ..] =
                    engine_core::x87::fistp_chop64(value).to_le_bytes();
                u32::from_le_bytes([lo, mid_low, mid_high, hi])
            },
            ..Ret::default()
        }
    });
    e.register_double(EASY_ALLOC, |e, a| Ret {
        eax: e.mem.alloc(a[1].max(8)),
        ..Ret::default()
    });
    for address in [
        EASY_FREE,
        STREAM_WRITE,
        STREAM_PUT_CHAR,
        STREAM_PUT_STRING,
        TEXT_STREAM_NEW,
        TEXT_STREAM_DELETE,
        COLOR_MAP_RESERVE,
        COLOR_MAP_CLEAR,
        COLOR_MAP_DELETE,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.mem.set_f64(HUNDRED, 100.0);
    e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
    e.mem.set_f64(TWO_POW_32_DOUBLE, 4_294_967_296.0);
    e.mem.set_f64(ONE_DOUBLE, 1.0);
    e.mem.set_f32(LIMIT_UNSET, -1.0);
    e.mem.set_f32(TICK_THRESHOLD, 5.0);
    e.mem.set_f64(THOUSANDTH, f64::from(0.001f32));
    e.mem.set_f64(THOUSAND, 1000.0);
    e.mem.set_f64(QUARTER, 0.25);
    e.mem.set_f64(SMOOTHING, f64::from(0.05f32));
    e.mem.set_f64(LIMIT_FLOOR_DOUBLE, 16666.0);
    e.mem.set_f32(LIMIT_FLOOR_FLOAT, 16666.0);
    e.mem.set_f32(START_UNSET, 1.0e30);
    e.mem.set_f32(SMOOTH_LIMIT, 20000.0);
    e.mem.set_f32(DEFAULT_TOTAL, 1000.0);
    e.mem.set_f64(BAR_SCALE, 20.0);
}

fn monitor_grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
    let size = e.mem.u32(array + 4);
    let old = e.mem.u32(array);
    let new = e.mem.alloc(capacity.max(1) * element);
    if old != 0 && size != 0 {
        let bytes = e.mem.bytes(old, size * element);
        e.mem.write(new, &bytes);
    }
    e.mem.set_u32(array, new);
    e.mem.set_u32(array + 8, capacity);
}

fn monitor_text(e: &mut Engine, string: &str) -> u32 {
    let at = e.mem.alloc(string.len() as u32 + 1);
    e.mem.set_cstr(at, string.as_bytes());
    at
}

fn multi_map_at(e: &mut Engine, at: u32) {
    let entries = e.mem.alloc(0x100);
    e.mem.set_u32(at, entries);
    e.mem.set_u32(at + 4, 0);
    e.mem.set_u32(at + 8, 32);
    let table = e.mem.alloc(8 * MAP_SLOTS);
    e.mem.set_u32(at + multi_map::MAP, table);
    e.mem.set_i32(at + multi_map::FREE_HEAD, -1);
}

fn named(e: &mut Engine, name: &str) -> u32 {
    let name = monitor_text(e, name);
    node(e, name, [0.0; 8], [0; 8])
}

fn named_object(e: &mut Engine, size: u32, name: u32, refs: u32) -> u32 {
    e.register_double(SLOT_A, move |_, _| dict_ret(name));
    let object = object_with(e, size, &[(8, SLOT_A)]);
    e.mem.set_u32(object + 8, refs);
    object
}

fn new_engine(e: &mut Engine) {
    e.register_double(GENERATOR_RESIZE, |_, _| Ret::default());
    e.register_double(VALIDATE_JUMP_COMMANDS, |_, _| Ret::default());
}

fn node(e: &mut Engine, name: u32, values: [f32; 8], counts: [u16; 8]) -> u32 {
    let node = e.mem.alloc(NODE_SIZE);
    for (slot, value) in values.into_iter().enumerate() {
        e.mem.set_f32(node + 4 * slot as u32, value);
    }
    for (slot, count) in counts.into_iter().enumerate() {
        e.mem.set_u16(node + COUNTS + 2 * slot as u32, count);
    }
    e.mem.set_u32(node + NODE_NAME, name);
    e.mem.set_u32(node + CHILDREN + 8, NOT_OWNED);
    node
}

fn non_terminal_setup(e: &mut Engine) -> (u32, u32, u32, u32, u32) {
    new_engine(e);
    install_float_doubles(e);
    map_split_constants(e);
    let (this, generator) = make_assembler(e, 0x100);
    e.mem.set_u32(generator + 0xc, 0x40);
    e.mem.set_f32(this + 0x3c, 2.0);
    let node = e.mem.alloc(0x80);
    let vector = e.mem.alloc(0x10);
    e.mem.set_u32(node + 0x60, vector);
    e.mem.set_f32(node + 0x64, 4.0);
    e.mem.set_f32(node + 0x68, 6.0);
    let earlier = e.mem.alloc(0x80);
    let later = e.mem.alloc(0x80);
    e.mem.set_u32(earlier + 0x5c, 0x20);
    e.mem.set_u32(later + 0x5c, 0x30);
    e.mem.set_u32(node + 0x70, earlier);
    e.mem.set_u32(node + 0x74, later);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    e.mem.set_u32(info + 0x24, 1);
    (this, generator, node, second, info)
}

fn object_with(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x80);
    for slot in (0..0x80).step_by(4) {
        e.mem.set_u32(vtable + slot, ANY_SLOT);
    }
    e.register_double(ANY_SLOT, |_, _| Ret::default());
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

fn pointer_maps(e: &mut Engine) {
    e.register_double(POINTER_MAP_GET_WITH_DEFAULT, |e, a| {
        match table_find(e, a[0], a[1]) {
            Some(slot) => dict_ret(e.mem.u32(e.mem.u32(a[0]) + slot * 8 + 4)),
            None => dict_ret(a[2]),
        }
    });
    e.register_double(POINTER_MAP_FIND_KEY, |e, a| {
        dict_ret(table_find(e, a[0], a[1]).unwrap_or(MAP_SLOTS))
    });
    e.register_double(POINTER_MAP_REMOVE, |e, a| {
        let table = e.mem.u32(a[0]);
        e.mem.set_u32(table + a[1] * 8, 0);
        Ret::default()
    });
    for address in [
        POINTER_MAP_RESET,
        POINTER_MAP_CLEAR_AND_DEALLOCATE,
        POINTER_MAP_AFTER_CLEAR,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn put_entry(maps: &StringMaps, map: u32, key: &str, pointer: u32, value: u32) {
    maps.borrow_mut()
        .entry(map)
        .or_default()
        .push((key.to_string(), pointer, value));
}

fn put_words(e: &mut Engine, words: &[u32]) -> (u32, u32) {
    let begin = e.mem.alloc(4 * words.len() as u32 + 4);
    for (index, word) in words.iter().enumerate() {
        e.mem.set_u32(begin + 4 * index as u32, *word);
    }
    (begin, begin + 4 * words.len() as u32)
}

fn read_fixture(e: &mut Engine, member_type: u32, extra: u32) -> u32 {
    basics(e);
    e.register_double(SLOT_A, |_, _| dict_ret(0xc1a5));
    e.register_double(SLOT_E, |_, _| Ret::default());
    e.mem.set_u32(0x010d_707c + 0x10, SLOT_E);
    let world = object_with(e, 0x0c, &[(0x24, SLOT_A)]);
    let handle = e.mem.alloc(0x10);
    let kind = text(e, "K");
    e.mem.set_u32(handle + 8, kind);
    let class = class_dict(e, world, &[(0xa0, handle, member_type)]);
    let record = e.mem.u32(class + 0x28);
    e.mem.set_u32(record + 0x14, extra);
    class
}

fn read_text(e: &Engine, address: u32) -> String {
    let mut out = String::new();
    let mut at = address;
    while e.mem.u8(at) != 0 {
        out.push(char::from(e.mem.u8(at)));
        at += 1;
    }
    out
}

fn record_allocations(e: &mut Engine) -> Rc<RefCell<Vec<(u32, u32)>>> {
    let blocks = Rc::new(RefCell::new(Vec::new()));
    let seen = blocks.clone();
    e.register_double(MONITOR_ALLOCATE, move |e, a| {
        let at = e.mem.alloc(a[1]);
        seen.borrow_mut().push((a[1], at));
        Ret {
            eax: at,
            ..Ret::default()
        }
    });
    blocks
}

fn record_inserts(e: &mut Engine) -> Rc<RefCell<Vec<[u32; 3]>>> {
    let seen: Rc<RefCell<Vec<[u32; 3]>>> = Rc::default();
    let record = Rc::clone(&seen);
    e.register_double(MULTI_MAP_INSERT, move |e, a| {
        record.borrow_mut().push([a[0], a[1], e.mem.u32(a[2])]);
        Ret::default()
    });
    seen
}

fn record_printf(e: &mut Engine) -> Rc<RefCell<Vec<PrintEvent>>> {
    let events = Rc::new(RefCell::new(Vec::new()));
    let seen = events.clone();
    e.register_double(PRINTF, move |e, a| {
        let indented = [
            0x010e_a7d4u32,
            0x010e_a7bc,
            0x010e_a784,
            0x010e_a768,
            0x010e_a7a0,
            0x010e_a754,
            0x010e_a724,
        ];
        if indented.contains(&a[1]) {
            let length = e.mem.cstr(a[2]).len();
            seen.borrow_mut().push((a[1], length, a[3..].to_vec()));
        } else {
            seen.borrow_mut().push((a[1], 0, a[2..].to_vec()));
        }
        Ret::default()
    });
    events
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn router_of(e: &mut Engine) -> u32 {
    e.call(MONITOR_MEMORY_ROUTER, &args![]).u32()
}

fn sampled_tree(e: &mut Engine) -> (u32, u32) {
    let root = named(e, "root");
    let first = named(e, "first");
    let second = named(e, "second");
    e.mem.set_f64(first + START_TIME, 10.0);
    e.mem.set_f32(first, 3.0);
    e.mem.set_f64(second + START_TIME, 20.0);
    e.mem.set_f32(second, 4.0);
    adopt(e, root, first);
    adopt(e, root, second);
    (root, first)
}

fn scale_leaf(e: &mut Engine) -> (u32, u32, u32, u32) {
    new_engine(e);
    install_float_doubles(e);
    map_split_constants(e);
    let this = e.mem.alloc(0x80);
    let node = e.mem.alloc(0x80);
    let parent = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    e.mem.set_f32(this + 0x58, 10.0);
    e.mem.set_f32(this + 0x3c, 2.0);
    for (lane, (extent, high)) in [(4.0f32, 1.0f32), (1.0, 2.0), (0.5, 0.25)]
        .into_iter()
        .enumerate()
    {
        e.mem.set_f32(this + 0x60 + 4 * lane as u32, extent);
        e.mem.set_f32(node + 0x10 + 8 * lane as u32, high);
    }
    e.mem.set_u8(node + 4, 1);
    e.mem.set_i32(info + 8, 10);
    (this, node, parent, info)
}

fn spaces(count: usize) -> Vec<Event> {
    vec![(STREAM_PUT_CHAR, vec![TEXT, 0x20]); count]
}

fn string_maps(e: &mut Engine) -> StringMaps {
    let state: StringMaps = Rc::default();
    let maps = Rc::clone(&state);
    e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
        let key = read_text(e, a[1]);
        let found = maps
            .borrow()
            .get(&a[0])
            .and_then(|m| m.iter().find(|entry| entry.0 == key).map(|entry| entry.2));
        dict_ret(found.unwrap_or(a[2]))
    });
    let maps = Rc::clone(&state);
    e.register_double(STRING_MAP_INSERT, move |e, a| {
        let key = read_text(e, a[1]);
        let mut maps = maps.borrow_mut();
        let entries = maps.entry(a[0]).or_default();
        match entries.iter_mut().find(|entry| entry.0 == key) {
            Some(entry) => {
                entry.1 = a[1];
                entry.2 = a[2];
            }
            None => entries.push((key, a[1], a[2])),
        }
        Ret::default()
    });
    let maps = Rc::clone(&state);
    e.register_double(STRING_MAP_REMOVE, move |e, a| {
        let key = read_text(e, a[1]);
        if let Some(entries) = maps.borrow_mut().get_mut(&a[0]) {
            entries.retain(|entry| entry.0 != key);
        }
        Ret::default()
    });
    let maps = Rc::clone(&state);
    e.register_double(STRING_MAP_FIND_ITERATOR, move |e, a| {
        let key = read_text(e, a[1]);
        let maps = maps.borrow();
        let entries = maps.get(&a[0]);
        let position = entries.and_then(|m| m.iter().position(|entry| entry.0 == key));
        dict_ret(position.unwrap_or(entries.map_or(0, Vec::len)) as u32)
    });
    e.register_double(STRING_MAP_GET_ITERATOR, |_, _| dict_ret(0));
    let maps = Rc::clone(&state);
    e.register_double(STRING_MAP_IS_VALID, move |e, a| {
        let length = maps.borrow().get(&a[0]).map_or(0, Vec::len);
        e.mem.set_u8(a[1], u8::from((a[2] as usize) < length));
        Ret::default()
    });
    let maps = Rc::clone(&state);
    e.register_double(STRING_MAP_GET_VALUE, move |_, a| {
        dict_ret(maps.borrow()[&a[0]][a[1] as usize].2)
    });
    e.register_double(STRING_MAP_GET_NEXT, |_, a| dict_ret(a[1] + 1));
    for address in [STRING_MAP_CONSTRUCT, STRING_MAP_DESTRUCT] {
        e.register_double(address, |_, _| Ret::default());
    }
    state
}

fn struct_array(e: &mut Engine, tracker: u32) -> u32 {
    let owner = e.mem.alloc(0x10);
    e.mem.set_u32(owner + 8, tracker);
    e.register_double(SLOT_A, move |_, _| dict_ret(owner));
    let class = object_with(e, 0x40, &[(4, SLOT_A)]);
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x18, class);
    e.mem.set_u32(this + 0x14, 0x8000_0000);
    this
}

fn struct_fixture(e: &mut Engine) -> (u32, u32, [u32; 2], [u32; 2]) {
    basics(e);
    let maps = string_maps(e);
    let (world, tracker) = make_world(e);
    let (a, b) = (text(e, "a"), text(e, "b"));
    put_entry(&maps, tracker + 0x4c, "a", a, a);
    put_entry(&maps, tracker + 0x4c, "b", b, b);
    let class = class_dict(e, world, &[]);
    let this = e.mem.alloc(0x20);
    e.mem.set_u32(this + 0x18, class);
    let (first, second) = (
        dict_stub_object(e, STUB_A, 0x20),
        dict_stub_object(e, STUB_B, 0x20),
    );
    let records = e.mem.alloc(0x10);
    for (i, (name, array)) in [(a, first), (b, second)].into_iter().enumerate() {
        e.mem.set_u32(records + 8 * i as u32, name);
        e.mem.set_u32(records + 8 * i as u32 + 4, array);
    }
    e.mem.set_u32(this + 0xc, records);
    e.mem.set_u32(this + 0x10, 2);
    e.mem.set_u32(this + 0x14, 2);
    let view = e.mem.alloc(0x14);
    e.mem.set_u32(view + 0xc, this);
    e.mem.set_u32(view + 0x10, 7);
    (this, view, [first, second], [a, b])
}

fn stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
    let object = e.mem.alloc(size);
    let vtable = stub_vtable(e, base);
    e.mem.set_u32(object, vtable);
    object
}

fn stub_vtable(e: &mut Engine, base: u32) -> u32 {
    let vtable = e.mem.alloc(0x80);
    for slot in (0..0x80).step_by(4) {
        e.mem.set_u32(vtable + slot, base + slot);
        e.register_double(base + slot, |_, _| Ret::default());
    }
    vtable
}

fn sub_node_setup(e: &mut Engine) -> (u32, u32) {
    new_engine(e);
    install_float_doubles(e);
    map_split_constants(e);
    let (this, generator) = make_assembler(e, 0x100);
    e.mem.set_i32(this + 0x18, 5);
    e.mem.set_i32(this + 0x24, 100);
    e.mem.set_i32(this + 0x70, 7);
    e.mem.set_f32(this + 0x3c, 2.0);
    (this, generator)
}

fn summary_config(e: &mut Engine, first: u32, width: u32, indent: u32, value_indent: u32) -> u32 {
    let config = e.mem.alloc(0x30);
    e.mem.set_u32(config, first);
    e.mem.set_u32(config + 4, width);
    e.mem.set_u32(config + 8, indent);
    e.mem.set_u32(config + 0xc, value_indent);
    config
}

fn table_find(e: &Engine, map: u32, key: u32) -> Option<u32> {
    let table = e.mem.u32(map);
    if key == 0 {
        return None;
    }
    (0..MAP_SLOTS).find(|slot| e.mem.u32(table + slot * 8) == key)
}

fn tag(e: &mut Engine, tag: u8, name: &str) -> u32 {
    let at = e.mem.alloc(name.len() as u32 + 3);
    e.mem.set_u8(at, tag);
    e.mem.set_u8(at + 1, b' ');
    e.mem.set_cstr(at + 2, name.as_bytes());
    at
}

fn term_cut_setup(e: &mut Engine) -> (u32, u32, u32) {
    let this = e.mem.alloc(0x80);
    let node = e.mem.alloc(0x80);
    let info = e.mem.alloc(0x80);
    e.mem.set_f32(this + 0x3c, 2.0);
    e.mem.set_f32(this + 0x58, 1.0);
    for (lane, (extent, width)) in [(3.0f32, 0.5f32), (1.0, 5.0), (20.0, 0.5)]
        .into_iter()
        .enumerate()
    {
        let lane = lane as u32;
        e.mem.set_f32(this + 0x60 + 4 * lane, extent);
        e.mem.set_f32(node + 0x10 + 8 * lane, width);
        e.mem
            .set_i32(info + 0xc + 8 * lane, 100 * (lane as i32 + 1));
        e.mem
            .set_i32(info + 0x10 + 8 * lane, 100 * (lane as i32 + 1) + 50);
    }
    e.mem.set_u32(info + 0x24, 4);
    (this, node, info)
}

fn text(e: &mut Engine, text: &str) -> u32 {
    let block = e.mem.alloc(text.len() as u32 + 1);
    for (i, byte) in text.bytes().enumerate() {
        e.mem.set_u8(block + i as u32, byte);
    }
    block
}

fn texture_scene(e: &mut Engine) -> Scene {
    let tree = named(e, "tree");
    let frame = named(e, "frame");
    adopt(e, tree, frame);
    let timer = named(e, "slice");
    e.mem.set_f32(timer, 50.0);
    adopt(e, frame, timer);
    let trees = e.mem.alloc(12);
    let data = e.mem.alloc(4);
    e.mem.set_u32(data, tree);
    e.mem.set_u32(trees, data);
    e.mem.set_u32(trees + 4, 1);
    let records = e.mem.alloc(0x24);
    let arrays = e.mem.alloc(12);
    e.mem.set_u32(arrays, records);
    e.mem.set_u32(arrays + 4, 1);
    let analyzer = e.mem.alloc(4);
    e.mem.set_u32(analyzer, arrays);
    let layout = e.mem.alloc(0x30);
    e.mem.set_u32(layout + 4, 1);
    e.mem.set_u32(layout + 8, 4);
    e.mem.set_u32(layout + 0xc, 2);
    e.mem.set_u32(layout + 0x10, 2);
    e.mem.set_u32(layout + 0x14, 40);
    e.mem.set_f32(layout + 0x18, 100.0);
    let names = e.mem.alloc(0x14);
    let pairs = e.mem.alloc(8);
    let listed = monitor_text(e, "slice");
    e.mem.set_u32(pairs, listed);
    e.mem.set_u32(pairs + 4, 0xff11_2233);
    e.mem.set_u32(names + 8, pairs);
    e.mem.set_u32(names + 0xc, 1);
    e.mem.set_u32(layout + 0x24, names);
    install_color_maps(e);
    Scene {
        trees,
        layout,
        analyzer,
    }
}

fn timeline(e: &mut Engine, starts: &[f64], duration: f32) -> (u32, Vec<u32>) {
    let root = named(e, "timeline");
    let children = starts
        .iter()
        .map(|start| {
            let child = named(e, "slice");
            e.mem.set_f64(child + START_TIME, *start);
            e.mem.set_f32(child, duration);
            adopt(e, root, child);
            child
        })
        .collect();
    (root, children)
}

fn timer_command(e: &mut Engine, indexes: (u32, u32), mode: u32, rates: (f32, f32)) -> u32 {
    let command = e.mem.alloc(0x18);
    e.mem.set_u32(command + 4, indexes.0);
    e.mem.set_u32(command + 8, indexes.1);
    e.mem.set_u32(command + 0xc, mode);
    e.mem.set_f32(command + 0x10, rates.0);
    e.mem.set_f32(command + 0x14, rates.1);
    command
}

fn tracked_class(e: &mut Engine, tracker: u32, maps: &StringMaps, label: &str, parent: u32) -> u32 {
    e.register_double(SLOT_A, |e, a| dict_ret(e.mem.u32(a[0] + 0x30)));
    e.register_double(SLOT_D, |e, a| dict_ret(e.mem.u32(a[0] + 0x18)));
    e.register_double(SLOT_B, |_, _| Ret::default());
    let class = object_with(e, 0x40, &[(0, SLOT_B), (8, SLOT_A), (0x10, SLOT_D)]);
    let name = text(e, label);
    e.mem.set_u32(class + 8, 2);
    e.mem.set_u32(class + 0x18, parent);
    e.mem.set_u32(class + 0x30, name);
    put_entry(maps, tracker, label, name, class);
    class
}

fn two_level_classes(e: &mut Engine) -> (u32, u32, u32, u32, Vec<u32>) {
    let maps = string_maps(e);
    let (world, tracker) = make_world(e);
    let names: Vec<u32> = ["p1", "p2", "c1"]
        .iter()
        .map(|name| {
            let pointer = text(e, name);
            put_entry(&maps, tracker + 0x4c, name, pointer, pointer);
            pointer
        })
        .collect();
    let handle = e.mem.alloc(0x10);
    let parent = class_with_methods(e, world, &[(names[0], handle, 1), (names[1], handle, 2)], 0);
    let child = class_with_methods(e, world, &[(names[2], handle, 3)], parent);
    (world, tracker, parent, child, names)
}

fn view_world(e: &mut Engine) -> (u32, u32, u32) {
    let tuples = stub_object(e, TUP, 0x28);
    let elements = stub_object(e, ELS, 0x20);
    let vtable = stub_vtable(e, VWS);
    e.mem.set_u32(tuples + 0xc, vtable);
    e.mem.set_u32(tuples + 0x18, tuples);
    e.mem.set_u32(tuples + 0x20, elements);
    e.mem.set_u32(tuples + 0x24, 3);
    e.mem.set_i32(tuples + 0x1c, 10);
    (tuples + 0xc, tuples, elements)
}

fn word(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn world_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> (u32, u32) {
    let (_, tracker) = make_world(e);
    let world = object_with(e, 0x0c, slots);
    e.mem.set_u32(world + 8, tracker);
    (world, tracker)
}

fn wrap_doubles(e: &mut Engine) -> (u32, Vec<u32>, u32, StringMaps) {
    basics(e);
    let maps = string_maps(e);
    handle_doubles(e);
    class_vtable_for_new_classes(e);
    record_inserts(e);
    let (world, _) = make_world_with_maps(e);
    let hk_class = e.mem.alloc(0x10);
    let mut members = Vec::new();
    for (i, flags) in [0x400u16, 0, 0, 0, 0].into_iter().enumerate() {
        let member = e.mem.alloc(0x20);
        let name = text(e, &format!("m{i}"));
        e.mem.set_u32(member, name);
        e.mem.set_u8(member + 0xc, 2 + i as u8);
        e.mem.set_u8(member + 0xd, 20 + i as u8);
        e.mem.set_u16(member + 0x10, flags);
        members.push(member);
    }
    let member_classes = [0, 0, 0xc2, 0xc3, 0xc4];
    let classes: Vec<(u32, u32)> = members.iter().copied().zip(member_classes).collect();
    e.register_double(HK_CLASS_MEMBER_GET_CLASS, move |_, a| {
        dict_ret(classes.iter().find(|m| m.0 == a[0]).map_or(0, |m| m.1))
    });
    let list = members.clone();
    e.register_double(HK_CLASS_GET_DECLARED_MEMBER, move |_, a| {
        dict_ret(list[a[1] as usize])
    });
    let list = members.clone();
    e.register_double(HK_CLASS_MEMBER_GET_CSTYLE_ARRAY_SIZE, move |_, a| {
        dict_ret(100 + list.iter().position(|m| *m == a[0]).unwrap() as u32)
    });
    e.register_double(TYPE_FROM_MEMBER_TYPE, |_, a| dict_ret(a[0] * 0x100 + a[1]));
    let member_two = members[2];
    e.register_double(HK_CLASS_MEMBER_GET_ATTRIBUTE, move |_, a| {
        dict_ret(if a[0] == member_two { 0xa2 } else { 0 })
    });
    e.register_double(HK_CLASS_GET_ATTRIBUTE, |_, a| {
        dict_ret(if a[0] == 0xc3 { 0xa3 } else { 0 })
    });
    e.register_double(CLASS_MEMBER_ACCESSOR_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    let holders: Vec<(u32, u32)> = [(0xa2, "Attr2"), (0xa3, "Attr3")]
        .into_iter()
        .map(|(attribute, name)| {
            let holder = e.mem.alloc(4);
            let pointer = text(e, name);
            e.mem.set_u32(holder, pointer);
            (attribute, holder)
        })
        .collect();
    e.register_double(CLASS_MEMBER_ACCESSOR_AS_CSTRING, move |e, a| {
        let attribute = e.mem.u32(a[0]);
        dict_ret(holders.iter().find(|h| h.0 == attribute).unwrap().1)
    });
    let class_names: Vec<(u32, u32)> = [(hk_class, "Wrapped"), (0xc4, "Plain4")]
        .into_iter()
        .map(|(class, name)| (class, text(e, name)))
        .collect();
    e.register_double(HK_CLASS_GET_NAME, move |_, a| {
        dict_ret(class_names.iter().find(|c| c.0 == a[0]).map_or(0, |c| c.1))
    });
    e.register_double(HK_CLASS_GET_DESCRIBED_VERSION, |_, _| dict_ret(6));
    e.register_double(HK_CLASS_GET_PARENT, |_, _| dict_ret(0));
    e.register_double(HK_CLASS_GET_NUM_DECLARED_MEMBERS, |_, _| dict_ret(5));
    e.mem.set_u32(DATA_OBJECT_TYPE_NAME, 0x7e57);
    (hk_class, members, world, maps)
}

fn prepare_pushing_a_byte_resizes_when_the_buffer_is_full(e: &mut Engine, stage: u32) -> Vec<u32> {
    new_engine(e);
    let generator = make_generator(e, 4);
    if stage == 0 {
        return args![generator, 0xabu8].to_vec();
    }

    e.call(0x00e0_6780, &args![generator, 0xabu8]);

    let tight = make_generator(e, 1);
    args![tight, 0xcdu8].to_vec()
}

fn prepare_pad_appends_cd_bytes_only_for_a_positive_count(e: &mut Engine, stage: u32) -> Vec<u32> {
    new_engine(e);
    let generator = make_generator(e, 0x10);
    if stage == 0 {
        return args![generator, 3i32].to_vec();
    }

    e.call(0x00e0_6a60, &args![generator, 3i32]);
    if stage == 1 {
        return args![generator, 0i32].to_vec();
    }

    e.call(0x00e0_6a60, &args![generator, 0i32]);
    args![generator, -4i32].to_vec()
}

fn prepare_commands_write_the_value_bytes_then_the_command(e: &mut Engine, stage: u32) -> Vec<u32> {
    new_engine(e);
    let generator = make_generator(e, 0x40);
    if stage == 0 {
        return args![generator, 0x11u8, 0x22u8].to_vec();
    }

    e.call(0x00e0_67b0, &args![generator, 0x11u8, 0x22u8]);
    if stage == 1 {
        return args![generator, 0x33u8, 0x12345i32].to_vec();
    }

    e.call(0x00e0_6800, &args![generator, 0x33u8, 0x12345i32]);
    if stage == 2 {
        return args![generator, 0x44u8, 0x123456i32].to_vec();
    }

    e.call(0x00e0_6880, &args![generator, 0x44u8, 0x123456i32]);
    if stage == 3 {
        return args![generator, -2i32].to_vec();
    }

    e.call(0x00e0_6920, &args![generator, -2i32]);
    args![generator, 0x55u8, 0x1122_3344u32].to_vec()
}

fn prepare_rescale_writes_the_four_bytes_in_reverse(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    let (this, _generator) = make_assembler(e, 0x40);
    let info = e.mem.alloc(0x20);
    for (offset, value) in [(4, 0xa4u8), (8, 0xa8), (0xc, 0xac), (0x10, 0xb0)] {
        e.mem.set_u8(info + offset, value);
    }
    args![this, info].to_vec()
}

fn prepare_draw_number_draws_four_digits_seven_pixels_apart(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);

    for digit in 0..8u32 {
        let rows = e.mem.alloc(0x20);
        e.mem.set_u32(rows + 0x18, 0xf000_0000u32 >> (4 * digit));
        e.mem.set_u32(GLYPH_TABLE + 4 * digit, rows);
    }
    let image = e.mem.alloc(32 * 7 * 4);
    args![image, 1234i32, 32u32].to_vec()
}

fn prepare_assign_ov3_stores_a_copy_of_the_text(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    let object = assign_fixture(e, 10);
    let raw = text(e, "hello");
    if stage == 0 {
        return args![object, 0xa0u32, raw].to_vec();
    }

    e.call(0x00dc_9880, &args![object, 0xa0u32, raw]);
    let _ = first_value(&e, object).0;

    let other = assign_fixture(e, 10);
    args![other, 0xa0u32, 0u32].to_vec()
}

fn prepare_the_data_offset_command_writes_two_values_and_returns_five(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    let (this, _generator) = make_assembler(e, 0x40);
    args![this, 0x0102i32, 0x0304i32].to_vec()
}

fn prepare_the_running_node_search_starts_at_the_candidate_and_goes_down(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let fallback = named(e, "fallback");
    let running = named(e, "running");
    e.mem.set_f64(running + START_TIME, 1.0);
    e.mem.set_f32(running, 10.0);
    adopt(e, fallback, running);
    let start = named(e, "start");
    e.mem.set_f64(start + START_TIME, 2.0);
    e.mem.set_f32(start, 4.0);
    if stage == 0 {
        return args![fallback, start, 5.0, 0u32].to_vec();
    }

    e.call(0x00e0_cc40, &args![fallback, start, 5.0, 0u32]);
    if stage == 1 {
        return args![fallback, start, 7.0, 0u32].to_vec();
    }

    e.call(0x00e0_cc40, &args![fallback, start, 7.0, 0u32]);
    if stage == 2 {
        return args![fallback, 0, 5.0, 0u32].to_vec();
    }

    e.call(0x00e0_cc40, &args![fallback, 0, 5.0, 0u32]);
    args![fallback, 0, 20.0, 0u32].to_vec()
}

fn prepare_the_scaler_multiplies_one_value_of_every_node_and_clears_its_count(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let root = named(e, "root");
    let child = named(e, "child");
    adopt(e, root, child);
    let grandchild = named(e, "grandchild");
    adopt(e, child, grandchild);
    for (at, value) in [(root, 2.0f32), (child, 3.0), (grandchild, 4.0)] {
        e.mem.set_f32(at + 8, value);
        e.mem.set_f32(at + 12, value);
        e.mem.set_u16(at + COUNTS + 4, 9);
        e.mem.set_u16(at + COUNTS + 6, 9);
    }
    args![root, 2u32, 0.5f32].to_vec()
}

fn prepare_view_has_member_compares_the_interned_name_with_the_records(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    let (this, _, _, names) = struct_fixture(e);
    let interned = names[1];
    e.register_double(SLOT_A, move |e, a| {
        e.mem.set_u32(a[1], interned);
        dict_ret(a[1])
    });
    let view = object_with(e, 0x14, &[(0x60, SLOT_A)]);
    e.mem.set_u32(view + 0xc, this);
    let raw = text(e, "b");
    if stage == 0 {
        return args![view, raw].to_vec();
    }

    e.call(0x00dc_b120, &args![view, raw]);

    e.register_double(SLOT_A, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        dict_ret(a[1])
    });
    args![view, raw].to_vec()
}

fn prepare_the_glyph_drawer_sets_the_pixels_whose_row_word_has_a_top_nibble(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    diagonal_glyph(e, 3);
    let image = e.mem.alloc(8 * 4 * 8);
    args![3u32, 8u32, image].to_vec()
}

fn prepare_assign_ov6_stores_a_copy_of_the_floats(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let (_, _allocator, _) = basics(e);
    let class = class_dict(e, 0, &[(0xa0, 0, 6)]);
    let object = dict_object(e, class, &[]);
    let source = e.mem.alloc(0x10);
    for i in 0..3 {
        e.mem.set_u32(source + 4 * i, 0x100 + i);
    }
    args![object, 0xa0u32, source, 3i32].to_vec()
}

fn prepare_assign_ov7_stores_by_the_type_of_the_member(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][0];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 0 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][1];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 1 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][2];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 2 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][3];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 3 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][4];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 4 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][5];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 5 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][6];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 6 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][7];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 7 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _stored = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][8];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    if stage == 8 {
        return args![object, 0xa0u32, value].to_vec();
    }

    e.call(0x00dc_99c0, &args![object, 0xa0u32, value]);
    let _ = first_value(&e, object);
    if member_type == 3 {
    } else {
    }

    let (member_type, _expected) = [
        (1u32, (0x1234_5678u32, 0x9abc_def0u32)),
        (2, (0x1234_5678, 0x9abc_def0)),
        (3, (0.0f32.to_bits(), 0)),
        (8, (0, 0)),
    ][9];

    let object = assign_fixture(e, member_type);
    let value = if member_type == 3 {
        5u64
    } else {
        0x9abc_def0_1234_5678
    };
    args![object, 0xa0u32, value].to_vec()
}

fn prepare_the_node_info_copies_the_source_and_derives_the_rest(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    install_float_doubles(e);
    let this = e.mem.alloc(0x60);
    let source = e.mem.alloc(0x60);
    let node = e.mem.alloc(0x80);
    let origin = e.mem.alloc(0x10);
    for word in 0..0x12u32 {
        e.mem.set_u32(source + 4 * word, 0x1000 + word);
    }
    e.mem.set_u32(source, 4);
    e.mem.set_u32(node + 0x24, 2);
    e.mem.set_u32(node + 0x28, 5);
    for lane in 0..3u32 {
        e.mem.set_f32(node + 0x10 + 8 * lane, 100.0);
    }
    e.mem.set_f32(origin + 0xc, 1.0);
    args![this, source, node, origin].to_vec()
}

fn prepare_super_class_checks_the_names_up_the_chain_of_the_other_class(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    let (world, tracker) = make_world(e);
    let base_name = text(e, "Base");
    put_entry(&maps, tracker + 0x4c, "Base", base_name, base_name);
    let class = class_dict(e, world, &[]);
    let handle = e.mem.alloc(0x10);
    e.mem.set_u32(handle + 8, base_name);
    e.mem.set_u32(class + 0x10, handle);
    let base = tracked_class(e, tracker, &maps, "Base", 0);
    let derived = tracked_class(e, tracker, &maps, "Derived", base);
    let unrelated = tracked_class(e, tracker, &maps, "Other", 0);
    let out = e.mem.alloc(4);
    let (other, _expected) = [(derived, 1), (base, 1), (unrelated, 0), (0, 0)][0];

    e.mem.set_u8(out, 0xee);
    if stage == 0 {
        return args![class, out, other].to_vec();
    }

    e.call(0x00dc_ac80, &args![class, out, other]);

    let (other, _expected) = [(derived, 1), (base, 1), (unrelated, 0), (0, 0)][1];

    e.mem.set_u8(out, 0xee);
    if stage == 1 {
        return args![class, out, other].to_vec();
    }

    e.call(0x00dc_ac80, &args![class, out, other]);

    let (other, _expected) = [(derived, 1), (base, 1), (unrelated, 0), (0, 0)][2];

    e.mem.set_u8(out, 0xee);
    if stage == 2 {
        return args![class, out, other].to_vec();
    }

    e.call(0x00dc_ac80, &args![class, out, other]);

    let (other, _expected) = [(derived, 1), (base, 1), (unrelated, 0), (0, 0)][3];

    e.mem.set_u8(out, 0xee);
    args![class, out, other].to_vec()
}

fn prepare_mesh_answers_its_result_pointer(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let class = e.mem.alloc(0x40);
    let out = e.mem.alloc(4);
    args![class, out, 0u32].to_vec()
}

fn prepare_struct_array_find_or_add_finds_an_existing_record(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let (this, _, _, _) = struct_fixture(e);
    let raw = text(e, "b");
    args![this, raw].to_vec()
}

fn prepare_struct_array_find_or_add_adds_a_missing_record(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    let (this, _, _name) = adding_fixture(e);
    let raw = text(e, "c1");
    if stage == 0 {
        return args![this, raw].to_vec();
    }

    e.call(0x00dc_b5d0, &args![this, raw]);

    args![this, raw].to_vec()
}

fn prepare_track_class_enters_a_new_class_and_its_derived_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    let _ = record_inserts(e);
    let (_, tracker) = make_world(e);
    let parent = tracked_class(e, tracker, &maps, "P", 0);
    let class = tracked_class(e, tracker, &maps, "C", parent);

    maps.borrow_mut()
        .get_mut(&tracker)
        .unwrap()
        .retain(|entry| entry.0 != "C");
    if stage == 0 {
        return args![tracker, class].to_vec();
    }

    e.call(0x00dc_a820, &args![tracker, class]);

    args![tracker, class].to_vec()
}

fn prepare_track_class_of_a_root_class_only_enters_the_name(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    let _ = record_inserts(e);
    let (_, tracker) = make_world(e);
    let class = tracked_class(e, tracker, &maps, "R", 0);
    maps.borrow_mut().get_mut(&tracker).unwrap().clear();
    args![tracker, class].to_vec()
}

fn prepare_struct_array_add_member_adds_the_record_of_the_class_member_and_sizes_it(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    let (this, _class, _name) = adding_fixture(e);
    let raw = text(e, "c1");
    args![this, raw].to_vec()
}

fn prepare_tracker_constructor_makes_its_maps_and_clears_the_contents(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let tracker = e.mem.alloc(0x88);
    e.mem.set_u32(tracker + 0x2c, 0xdead);
    e.register_double(STRING_MAP_CONSTRUCT, |_, _| Ret::default());
    e.register_double(MULTI_MAP_CONSTRUCT, |_, _| Ret::default());
    args![tracker].to_vec()
}

fn prepare_new_array_sizes_the_array_and_stores_it_under_the_member_index(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let array_vtable = 0x010d_707c;
    e.mem.set_u32(array_vtable + 0x10, SLOT_A);
    e.register_double(SLOT_A, |_, _| Ret::default());
    e.register_double(SLOT_B, |_, _| Ret::default());
    let implementation = object_with(e, 0x40, &[(0x54, SLOT_B)]);
    let handle = e.mem.alloc(4);
    e.mem.set_u32(handle, implementation);
    let (world, _) = make_world(e);
    let description = e.mem.alloc(0x14);
    e.mem.set_u32(description, 5);
    e.mem.set_u32(description + 8, 0x21);
    e.mem.set_u32(description + 0x10, 7);
    args![world, handle, description].to_vec()
}

fn prepare_new_array_with_the_tuple_flag_gives_a_zero_size(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    e.mem.set_u32(0x010d_707c + 0x10, SLOT_A);
    e.register_double(SLOT_A, |_, _| Ret::default());
    e.register_double(SLOT_B, |_, _| Ret::default());
    let implementation = object_with(e, 0x40, &[(0x54, SLOT_B)]);
    let handle = e.mem.alloc(4);
    e.mem.set_u32(handle, implementation);
    let (world, _) = make_world(e);
    let description = e.mem.alloc(0x14);
    e.mem.set_u32(description + 8, 0x11);
    e.mem.set_u32(description + 0x10, 3);
    args![world, handle, description].to_vec()
}

fn prepare_jump_records_are_copied_with_the_offset_added(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    install_arrays(e);
    let destination = make_array(e, 4, 8);
    let source = make_array(e, 4, 8);
    let data = e.mem.u32(source);
    for (index, value) in [0x10u32, 0x77, 0x20, 0x88].into_iter().enumerate() {
        e.mem.set_u32(data + 4 * index as u32, value);
    }
    e.mem.set_u32(source + 4, 2);
    args![destination, source, 3i32].to_vec()
}

fn prepare_the_significant_bits_come_from_the_widest_extent(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    new_engine(e);
    let this = e.mem.alloc(0x40);
    for (offset, value) in [(0x10, 1), (0x18, 2), (0x20, 100)] {
        e.mem.set_i32(this + offset, value);
    }
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00e0_9540, &args![this]);

    e.mem.set_i32(this + 0x20, 16);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00e0_9540, &args![this]);

    e.mem.set_i32(this + 0x20, 0x100_0000);
    args![this].to_vec()
}

fn prepare_the_longest_name_indent_looks_at_every_open_node(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let root = named(e, "abcd");
    let child = named(e, "efghijklmn");
    let grandchild = named(e, "x");
    adopt(e, root, child);
    adopt(e, child, grandchild);
    if stage == 0 {
        return args![root, 0u32, 3u32, 0u32].to_vec();
    }

    e.call(0x00e0_c860, &args![root, 0u32, 3u32, 0u32]);
    if stage == 1 {
        return args![root, 0u32, 3u32, 1u32].to_vec();
    }

    e.call(0x00e0_c860, &args![root, 0u32, 3u32, 1u32]);
    e.mem.set_u32(root + NODE_FLAGS, 1);
    if stage == 2 {
        return args![root, 0u32, 3u32, 1u32].to_vec();
    }

    e.call(0x00e0_c860, &args![root, 0u32, 3u32, 1u32]);
    e.mem.set_u32(child + NODE_FLAGS, 1);
    args![root, 0u32, 3u32, 1u32].to_vec()
}

fn prepare_the_tga_gets_the_header_the_pixels_and_the_image_is_freed(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let scene = texture_scene(e);
    let writes = Rc::new(RefCell::new(Vec::new()));
    let seen = writes.clone();
    e.register_double(STREAM_WRITE, move |e, a| {
        seen.borrow_mut()
            .push((a[1], a[2], e.mem.bytes(a[1], 0x12)));
        Ret::default()
    });
    let stream = e.mem.alloc(8);
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x10);
    args![scene.trees, scene.layout, scene.analyzer, stream, 0u32].to_vec()
}

fn prepare_update_offset_and_spread_copies_the_widths_and_spreads(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    new_engine(e);
    let this = e.mem.alloc(0x60);
    let other = e.mem.alloc(0x60);
    e.mem.set_u32(other + 0x24, 3);
    e.mem.set_u32(other + 0x28, 10);
    e.mem.set_u32(other + 0x2c, 2);
    e.mem.set_u32(other + 0x30, 5);
    e.mem.set_u32(other + 0x34, 9);
    e.mem.set_u32(other + 0x38, 20);
    if stage == 0 {
        return args![this, other].to_vec();
    }

    e.call(0x00e0_66f0, &args![this, other]);

    e.mem.set_u32(other + 0x2c, 0);
    e.mem.set_u32(this + 0x40, 0x77);
    args![this, other].to_vec()
}

fn prepare_extents_are_snapped_down_and_up_to_the_shift(e: &mut Engine, stage: u32) -> Vec<u32> {
    new_engine(e);
    let info = e.mem.alloc(0x60);
    e.mem.set_u32(info + 0x24, 3);
    let extents = [
        (0xc, 13i32),
        (0x10, 13),
        (0x14, -5),
        (0x18, 16),
        (0x1c, 7),
        (0x20, 0),
    ];
    for (offset, value) in extents {
        e.mem.set_i32(info + offset, value);
    }
    if stage == 0 {
        return args![info].to_vec();
    }

    e.call(0x00e0_6730, &args![info]);
    let _snapped: Vec<i32> = [0x48, 0x4c, 0x50, 0x54, 0x58, 0x5c]
        .iter()
        .map(|offset| e.mem.i32(info + offset))
        .collect();

    e.mem.set_u32(info + 0x24, 35);
    e.mem.set_i32(info + 0x48, 0);
    args![info].to_vec()
}

fn prepare_the_indenter_starts_as_an_empty_string_with_room_for_64_characters(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let this = e.mem.alloc(12);
    for offset in [0, 4, 8] {
        e.mem.set_u32(this + offset, 0xdead_beef);
    }
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x14);
    args![this].to_vec()
}

fn prepare_multi_map_remove_key_puts_the_whole_chain_on_the_free_list(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    pointer_maps(e);
    let multi = e.mem.alloc(0x1c);
    multi_map_at(e, multi);
    chain_add(e, multi, 0x11, 0xa1);
    chain_add(e, multi, 0x11, 0xa2);
    e.mem.set_u32(multi + multi_map::FREE_HEAD, 9);
    args![multi, 0x11u32].to_vec()
}

fn prepare_multi_map_remove_key_of_an_empty_chain_changes_no_entries(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    pointer_maps(e);
    let multi = e.mem.alloc(0x1c);
    multi_map_at(e, multi);
    let table = e.mem.u32(multi + multi_map::MAP);
    e.mem.set_u32(table, 0x11);
    e.mem.set_u32(table + 4, 0xffff_ffff);
    args![multi, 0x11u32].to_vec()
}

fn prepare_add_class_member_adds_a_missing_member_with_a_class_handle(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    handle_doubles(e);
    let (world, tracker) = make_world(e);
    let name = text(e, "m");
    put_entry(&maps, tracker + 0x4c, "m", name, name);
    e.register_double(SLOT_C, |_, _| dict_ret(0xffff_ffff));
    let class = class_with_slots(e, world, &[(0x20, SLOT_C)]);
    let handle = e.mem.alloc(4);
    e.mem.set_u32(handle, class);
    let kind = text(e, "K");
    args![world, handle, name, 7u32, kind, 0x55u32].to_vec()
}

fn prepare_add_class_member_first_removes_an_existing_member(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    handle_doubles(e);
    let (world, tracker) = make_world(e);
    let name = text(e, "m");
    put_entry(&maps, tracker + 0x4c, "m", name, name);
    e.register_double(SLOT_C, |_, _| dict_ret(0));
    let class = class_with_slots(e, world, &[(0x20, SLOT_C)]);
    let members = e.mem.alloc(0x18 + 0x18) + 0x18;
    e.mem.set_u32(members, name);
    e.mem.set_u32(class + 0x28, members);
    e.mem.set_u32(class + 0x2c, 1);
    e.mem.set_u32(class + 0x30, 1);
    let handle = e.mem.alloc(4);
    e.mem.set_u32(handle, class);
    let kind = text(e, "K");
    args![world, handle, name, 9u32, kind, 0u32].to_vec()
}

fn prepare_member_index_counts_the_ancestors_members_first(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let (_, _, _, child, _) = two_level_classes(e);
    let (name, _expected) = [("c1", 2), ("p2", 1), ("p1", 0), ("zz", -1)][0];

    let raw = text(e, name);
    if stage == 0 {
        return args![child, raw].to_vec();
    }

    e.call(0x00dc_ada0, &args![child, raw]);

    let (name, _expected) = [("c1", 2), ("p2", 1), ("p1", 0), ("zz", -1)][1];

    let raw = text(e, name);
    if stage == 1 {
        return args![child, raw].to_vec();
    }

    e.call(0x00dc_ada0, &args![child, raw]);

    let (name, _expected) = [("c1", 2), ("p2", 1), ("p1", 0), ("zz", -1)][2];

    let raw = text(e, name);
    if stage == 2 {
        return args![child, raw].to_vec();
    }

    e.call(0x00dc_ada0, &args![child, raw]);

    let (name, _expected) = [("c1", 2), ("p2", 1), ("p1", 0), ("zz", -1)][3];

    let raw = text(e, name);
    if stage == 3 {
        return args![child, raw].to_vec();
    }

    e.call(0x00dc_ada0, &args![child, raw]);
    args![child, 0u32].to_vec()
}

fn prepare_declared_member_info_describes_the_member_and_its_class(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    let (world, tracker) = make_world(e);
    let kind = text(e, "K");
    put_entry(&maps, tracker, "K", kind, 0xc1);
    let handle = e.mem.alloc(0x10);
    e.mem.set_u32(handle + 8, kind);
    let class = class_dict(e, world, &[(0xa0, 0, 1), (0xb0, handle, 6)]);
    let record = e.mem.u32(class + 0x28) + 0x18;
    e.mem.set_u32(record + 0x14, 0x77);
    let out = e.mem.alloc(0x14);
    args![class, 1i32, out].to_vec()
}

fn prepare_struct_array_remove_member_drops_the_record_and_its_array(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    e.register_double(SLOT_B, |_, _| Ret::default());
    let arrays: Vec<u32> = (0..3)
        .map(|_| {
            let array = object_with(e, 0x20, &[(0, SLOT_B)]);
            e.mem.set_u32(array + 8, 1);
            array
        })
        .collect();
    let this = e.mem.alloc(0x20);
    let records = e.mem.alloc(0x18);
    for (i, array) in arrays.iter().enumerate() {
        e.mem.set_u32(records + 8 * i as u32, 0xa0 + i as u32);
        e.mem.set_u32(records + 8 * i as u32 + 4, *array);
    }
    e.mem.set_u32(this + 0xc, records);
    e.mem.set_u32(this + 0x10, 3);
    if stage == 0 {
        return args![this, 0xa1u32].to_vec();
    }

    e.call(0x00dc_8ea0, &args![this, 0xa1u32]);

    if stage == 1 {
        return args![this, 0xffu32].to_vec();
    }

    e.call(0x00dc_8ea0, &args![this, 0xffu32]);

    e.mem.set_u32(this + 0x10, 0);
    args![this, 0xa0u32].to_vec()
}

fn prepare_adding_trees_sums_the_values_and_makes_missing_children(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let dest = named(e, "d");
    let existing = node(
        e,
        0,
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
        [1, 2, 3, 4, 5, 6, 7, 8],
    );
    let name = monitor_text(e, "A");
    e.mem.set_u32(existing + NODE_NAME, name);
    adopt(e, dest, existing);
    let source = named(e, "s");
    let same = node(e, 0, [10.0; 8], [10; 8]);
    let name = monitor_text(e, "A");
    e.mem.set_u32(same + NODE_NAME, name);
    let extra = node(e, 0, [5.0; 8], [2; 8]);
    let name = monitor_text(e, "B");
    e.mem.set_u32(extra + NODE_NAME, name);
    e.mem.set_u32(extra + NODE_KIND, 7);
    let deeper = node(e, 0, [0.5; 8], [1; 8]);
    let name = monitor_text(e, "C");
    e.mem.set_u32(deeper + NODE_NAME, name);
    adopt(e, source, same);
    adopt(e, source, extra);
    adopt(e, extra, deeper);
    args![dest, source].to_vec()
}

fn prepare_the_scale_info_is_the_node_origin_and_the_scale_of_the_widest_extent(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    new_engine(e);
    map_split_constants(e);
    let this = e.mem.alloc(0x10);
    let node = e.mem.alloc(0x40);
    let out = e.mem.alloc(0x10);
    let extents = [
        (0xc, 1.0f32),
        (0x10, 5.0),
        (0x14, 2.0),
        (0x18, 4.0),
        (0x1c, 3.0),
        (0x20, 3.5),
    ];
    for (offset, value) in extents {
        e.mem.set_f32(node + offset, value);
    }
    if stage == 0 {
        return args![this, node, out].to_vec();
    }

    e.call(0x00e0_7b90, &args![this, node, out]);

    for offset in [0x10, 0x18, 0x20] {
        e.mem.set_f32(node + offset, -1.0);
    }
    args![this, node, out].to_vec()
}

fn prepare_the_running_child_is_found_by_bisection_and_then_a_scan(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let (root, children) = timeline(e, &[0.0, 10.0, 20.0, 30.0, 40.0, 50.0], 9.0);
    if stage == 0 {
        return args![root, 25.0, 0u32].to_vec();
    }

    e.call(0x00e1_0820, &args![root, 25.0, 0u32]);
    if stage == 1 {
        return args![root, 0.0, 0u32].to_vec();
    }

    e.call(0x00e1_0820, &args![root, 0.0, 0u32]);
    if stage == 2 {
        return args![root, 54.0, 0u32].to_vec();
    }

    e.call(0x00e1_0820, &args![root, 54.0, 0u32]);
    if stage == 3 {
        return args![root, 29.5, 0u32].to_vec();
    }

    e.call(0x00e1_0820, &args![root, 29.5, 0u32]);
    if stage == 4 {
        return args![root, 100.0, 0u32].to_vec();
    }

    e.call(0x00e1_0820, &args![root, 100.0, 0u32]);

    let (small, _kids) = timeline(e, &[5.0, 15.0], 4.0);
    if stage == 5 {
        return args![small, 16.0f64, 0u32].to_vec();
    }

    e.call(0x00e1_0820, &args![small, 16.0f64, 0u32]);

    let empty = named(e, "e");
    if stage == 6 {
        return args![empty, 1.0f64, 0u32].to_vec();
    }

    e.call(0x00e1_0820, &args![empty, 1.0f64, 0u32]);

    for child in &children {
        e.mem.set_u32(child + NODE_KIND, 2);
    }
    args![root, 25.0, 0u32].to_vec()
}

fn prepare_tracked_struct_arrays_include_the_derived_classes_on_request(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    pointer_maps(e);
    let (_, tracker) = make_world_with_maps(e);
    let (array_map, derived_map) = (tracker + tracker::ARRAY_MAP, tracker + tracker::DERIVED_MAP);
    chain_add(e, array_map, 0xc1, 0x51);
    chain_add(e, array_map, 0xc1, 0x52);
    chain_add(e, derived_map, 0xc1, 0xc2);
    chain_add(e, array_map, 0xc2, 0x53);
    let out = empty_array(e);
    if stage == 0 {
        return args![tracker, 0xc1u32, 1u32, out].to_vec();
    }

    e.call(0x00dc_9180, &args![tracker, 0xc1u32, 1u32, out]);

    let out = empty_array(e);
    args![tracker, 0xc1u32, 0u32, out].to_vec()
}

fn prepare_clear_array_releases_the_first_value_of_tuple_and_array_types(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    e.register_double(SLOT_B, |_, _| Ret::default());
    let object = object_with(e, 0x20, &[(0, SLOT_B)]);
    e.mem.set_u32(object + 8, 1);
    let values = e.mem.alloc(0x10);
    e.mem.set_u32(values, object);
    if stage == 0 {
        return args![0x10u32, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![0x10u32, values, 2i32]);
    if stage == 1 {
        return args![0x21u32, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![0x21u32, values, 2i32]);

    e.mem.set_u32(values, 0);
    args![0x20u32, values, 2i32].to_vec()
}

fn prepare_clear_array_frees_vector_values_with_their_size(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    let (_, _allocator, _) = basics(e);
    let (array_type, _size) = [(4u32, 16u32), (6, 48), (7, 64)][0];

    let values = e.mem.alloc(0x10);
    e.mem.set_u32(values, 0xaaa0 + array_type);
    if stage == 0 {
        return args![array_type, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![array_type, values, 2i32]);

    let _freed = dict_calls(&e, FREE);

    let (array_type, _size) = [(4u32, 16u32), (6, 48), (7, 64)][1];

    let values = e.mem.alloc(0x10);
    e.mem.set_u32(values, 0xaaa0 + array_type);
    if stage == 1 {
        return args![array_type, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![array_type, values, 2i32]);

    let _ = dict_calls(&e, FREE);

    let (array_type, _size) = [(4u32, 16u32), (6, 48), (7, 64)][2];

    let values = e.mem.alloc(0x10);
    e.mem.set_u32(values, 0xaaa0 + array_type);
    args![array_type, values, 2i32].to_vec()
}

fn prepare_clear_array_releases_objects_and_frees_strings(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object + 8, 3);
    let values = e.mem.alloc(0x10);
    e.mem.set_u32(values, object);
    let array_type = [8u32, 9][0];

    e.mem.set_u32(values, object);
    if stage == 0 {
        return args![array_type, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![array_type, values, 2i32]);

    let array_type = [8u32, 9][1];

    e.mem.set_u32(values, object);
    if stage == 1 {
        return args![array_type, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![array_type, values, 2i32]);

    e.mem.set_u32(values, 0x5a5a);
    e.mem.set_u32(values + 8, 0);
    if stage == 2 {
        return args![10u32, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![10u32, values, 2i32]);

    e.mem.set_u32(values, 0x6b6b);
    let array_type = [5u32, 1, 0, 11][0];
    if stage == 3 {
        return args![array_type, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![array_type, values, 2i32]);

    let array_type = [5u32, 1, 0, 11][1];
    if stage == 4 {
        return args![array_type, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![array_type, values, 2i32]);

    let array_type = [5u32, 1, 0, 11][2];
    if stage == 5 {
        return args![array_type, values, 2i32].to_vec();
    }

    e.call(0x00dc_88c0, &args![array_type, values, 2i32]);

    let array_type = [5u32, 1, 0, 11][3];
    args![array_type, values, 2i32].to_vec()
}

fn prepare_class_destructor_body_frees_the_arrays_and_releases_parent_and_name(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    let (_, _allocator, _) = basics(e);
    e.register_double(SLOT_B, |_, _| Ret::default());
    let parent = object_with(e, 0x40, &[(0, SLOT_B)]);
    e.mem.set_u32(parent + 8, 2);
    let class = class_dict(e, 0, &[(0xa0, 0x1001, 1)]);
    e.mem.set_u32(class + 0x10, 0x1000);
    e.mem.set_u32(class + 0x18, parent);
    let other = e.mem.alloc(0x18 + 0x18);
    e.mem.set_u32(other + 4 + 0x18, 0x1003);
    e.mem.set_u32(class + 0x34, other + 0x18);
    e.mem.set_u32(class + 0x38, 1);
    e.mem.set_u32(class + 0x3c, 1);
    let words = e.mem.alloc(8);
    e.mem.set_u32(class + 0x1c, words);
    e.mem.set_u32(class + 0x20, 0);
    e.mem.set_u32(class + 0x24, 2);
    let (_members, _member_capacity) = (e.mem.u32(class + 0x28), e.mem.u32(class + 0x30));
    args![class].to_vec()
}

fn prepare_new_object_makes_an_object_of_the_class_and_tracks_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let (world, _tracker) = make_world(e);
    let seen: Rc<RefCell<Vec<[u32; 3]>>> = Rc::default();
    let record = Rc::clone(&seen);
    e.register_double(MULTI_MAP_INSERT, move |e, a| {
        record.borrow_mut().push([a[0], a[1], e.mem.u32(a[2])]);
        Ret::default()
    });

    e.register_double(SLOT_C, |_, _| dict_ret(0x9999));
    e.mem.set_u32(0x010d_6ee4 + 8, SLOT_C);
    let class = e.mem.alloc(0x40);
    e.mem.set_u32(class + 8, 1);
    let handle = e.mem.alloc(4);
    e.mem.set_u32(handle, class);
    if stage == 0 {
        return args![world, handle].to_vec();
    }

    let _ = e.call(0x00dc_7c40, &args![world, handle]).u32();

    args![world, handle].to_vec()
}

fn prepare_struct_array_destructor_body_unregisters_and_frees(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let (_, _allocator, _) = basics(e);
    pointer_maps(e);
    let (world, tracker) = make_world_with_maps(e);
    let array_map = tracker + tracker::ARRAY_MAP;
    e.register_double(SLOT_A, move |_, _| dict_ret(world));
    e.register_double(SLOT_C, |_, _| dict_ret(0xabcd));
    e.register_double(SLOT_B, |_, _| Ret::default());
    let class = object_with(e, 0x40, &[(4, SLOT_A)]);
    e.mem.set_u32(class + 8, 2);
    e.mem.set_u32(0x010d_73fc + 0x18, SLOT_C);
    let this = e.mem.alloc(0x20);
    let first = object_with(e, 0x20, &[(0, SLOT_B)]);
    e.mem.set_u32(first + 8, 1);
    let records = e.mem.alloc(0x10);
    e.mem.set_u32(records, 0xa0);
    e.mem.set_u32(records + 4, first);
    e.mem.set_u32(this + 0xc, records);
    e.mem.set_u32(this + 0x10, 1);
    e.mem.set_u32(this + 0x14, 1);
    e.mem.set_u32(this + 0x18, class);
    chain_add(e, array_map, 0xabcd, 0x7777);
    chain_add(e, array_map, 0xabcd, this);
    args![this].to_vec()
}

fn prepare_set_timers_adds_the_elapsed_ticks_to_the_chosen_values(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let node = node(e, 0, [10.0; 8], [0; 8]);
    let command = e.mem.alloc(0x18);
    let (begin, end) = (e.mem.alloc(12), e.mem.alloc(12));
    e.mem.set_u32(command + 4, 1);
    e.mem.set_u32(command + 8, 6);
    e.mem.set_u32(command + 0xc, 0);
    e.mem.set_f32(command + 0x10, 0.5);
    e.mem.set_f32(command + 0x14, 2.0);
    e.mem.set_u32(begin + 4, 100);
    e.mem.set_u32(end + 4, 140);
    e.mem.set_u32(begin + 8, 7);
    e.mem.set_u32(end + 8, 10);
    if stage == 0 {
        return args![node, command, begin, end].to_vec();
    }

    e.call(0x00e0_c5e0, &args![node, command, begin, end]);

    e.mem.set_u32(command + 0xc, 1);
    e.mem.set_u32(begin + 8, 0x8000_0000);
    e.mem.set_u32(end + 8, 0x8000_0001);
    if stage == 1 {
        return args![node, command, begin, end].to_vec();
    }

    e.call(0x00e0_c5e0, &args![node, command, begin, end]);

    e.mem.set_u32(command + 0xc, 5);
    args![node, command, begin, end].to_vec()
}

fn prepare_set_timers_ignores_indexes_above_seven(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let node = node(e, 0, [1.0; 8], [0; 8]);
    let command = e.mem.alloc(0x18);
    let (begin, end) = (e.mem.alloc(12), e.mem.alloc(12));
    e.mem.set_u32(command + 4, 8);
    e.mem.set_u32(command + 8, 0xffff_ffff);
    e.mem.set_u32(command + 0xc, 9);
    e.mem.set_u32(end + 4, 5);
    args![node, command, begin, end].to_vec()
}

fn prepare_intern_class_name_handle_makes_one_record_per_name(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    let (_, _allocator, _) = basics(e);
    let _ = string_maps(e);
    handle_doubles(e);
    let (_, tracker) = make_world(e);
    let name = text(e, "K");
    let out = e.mem.alloc(4);
    if stage == 0 {
        return args![tracker, out, name].to_vec();
    }

    e.call(0x00dc_8d70, &args![tracker, out, name]);
    let _ = e.mem.u32(out);

    let again = e.mem.alloc(4);
    args![tracker, again, name].to_vec()
}

fn prepare_intern_class_name_handle_of_no_name_is_the_default_handle(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    string_maps(e);
    let (_, tracker) = make_world(e);
    let out = e.mem.alloc(4);
    e.mem.set_u32(out, 0x4444);
    args![tracker, out, 0u32].to_vec()
}

fn prepare_class_clear_releases_the_handles_and_the_pointer_blocks(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let (_, _allocator, _) = basics(e);
    let class = class_dict(e, 0, &[(0xa0, 0x1001, 1), (0xb0, 0x1002, 1)]);
    e.mem.set_u32(class + 0x10, 0x1000);
    let block = e.mem.alloc(0x10);
    let elements = e.mem.alloc(0x10);
    e.mem.set_u32(block + 4, elements);
    e.mem.set_u32(block + 8, 2);
    e.mem.set_u32(block + 0xc, 2);
    let pointers = e.mem.alloc(8);
    e.mem.set_u32(pointers, block);
    e.mem.set_u32(class + 0x1c, pointers);
    e.mem.set_u32(class + 0x20, 1);
    e.mem.set_u32(class + 0x24, 1);
    args![class].to_vec()
}

fn prepare_a_term_cut_widens_the_extents_by_the_scaled_width(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    install_float_doubles(e);
    let (this, node, info) = term_cut_setup(e);
    args![this, node, info].to_vec()
}

fn prepare_struct_array_constructor_adds_a_record_for_each_class_member(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    let _ = record_inserts(e);
    let (world, tracker) = make_world_with_maps(e);
    let kind = text(e, "K");
    put_entry(&maps, tracker, "K", kind, 0xc1);
    let handle = e.mem.alloc(0x10);
    e.mem.set_u32(handle + 8, kind);
    e.register_double(SLOT_A, move |_, _| dict_ret(world));
    e.register_double(SLOT_E, |_, _| dict_ret(0xabcd));
    let class = class_with_methods(e, world, &[(0xa0, handle, 1), (0xb0, handle, 10)], 0);
    let vtable = e.mem.u32(class);
    e.mem.set_u32(vtable + 4, SLOT_A);
    e.mem.set_u32(class + 8, 1);
    e.mem.set_u32(0x010d_73fc + 0x18, SLOT_E);
    let this = e.mem.alloc(0x20);
    args![this, class].to_vec()
}

fn prepare_struct_array_add_member_makes_the_members_array(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    let (_, tracker) = make_world(e);
    let this = struct_array(e, tracker);
    let (name, kind) = (0xa0u32, text(e, "K"));
    put_entry(&maps, tracker, "K", kind, 0xc1);
    let handle = e.mem.alloc(0x10);
    e.mem.set_u32(handle + 8, kind);
    let description = e.mem.alloc(0x18);
    e.mem.set_u32(description, name);
    e.mem.set_u32(description + 4, handle);
    e.mem.set_u32(description + 0x10, 1);
    if stage == 0 {
        return args![this, description].to_vec();
    }

    e.call(0x00dc_9c20, &args![this, description]);

    let records = e.mem.u32(this + 0xc);

    let _ = e.mem.u32(records + 4);

    args![this, description].to_vec()
}

fn prepare_struct_array_add_member_without_a_type_adds_nothing(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let this = e.mem.alloc(0x20);
    let description = e.mem.alloc(0x18);
    args![this, description].to_vec()
}

fn prepare_tuples_set_array_copies_ints_and_reals_through_the_view(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    fresh(e);
    let (_view, tuples, _) = view_world(e);
    let source = stub_object(e, SRC, 0x20);
    e.register_double(SRC + 4, |_, _| ret(1));
    e.register_double(SRC + 0x40, |_, _| ret(0x33));
    if stage == 0 {
        return args![tuples, 3i32, source].to_vec();
    }

    e.call(0x00dc_8a80, &args![tuples, 3i32, source]);

    e.register_double(SRC + 4, |_, _| ret(3));
    e.register_double(SRC + 0x30, |_, _| Ret {
        st0: 1.5,
        ..Ret::default()
    });
    if stage == 1 {
        return args![tuples, 0i32, source].to_vec();
    }

    e.call(0x00dc_8a80, &args![tuples, 0i32, source]);

    e.register_double(SRC + 4, |_, _| ret(11));
    args![tuples, 0i32, source].to_vec()
}

fn prepare_member_info_counts_the_ancestors_members_first(e: &mut Engine, stage: u32) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let (_, _, _parent, child, names) = two_level_classes(e);
    let out = e.mem.alloc(0x14);
    let (index, _name, _member_type) = [(0, names[0], 1), (1, names[1], 2), (2, names[2], 3)][0];
    if stage == 0 {
        return args![child, index, out].to_vec();
    }

    e.call(0x00dc_ae30, &args![child, index, out]);

    let (index, _name, _member_type) = [(0, names[0], 1), (1, names[1], 2), (2, names[2], 3)][1];
    if stage == 1 {
        return args![child, index, out].to_vec();
    }

    e.call(0x00dc_ae30, &args![child, index, out]);

    let (index, _name, _member_type) = [(0, names[0], 1), (1, names[1], 2), (2, names[2], 3)][2];
    if stage == 2 {
        return args![child, index, out].to_vec();
    }

    e.call(0x00dc_ae30, &args![child, index, out]);

    let untouched = e.mem.alloc(0x14);
    args![child, -1i32, untouched].to_vec()
}

fn prepare_a_cut_writes_the_flagged_lanes(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    let (this, _generator) = make_assembler(e, 0x40);
    let node = e.mem.alloc(0x80);
    let info = e.mem.alloc(0x80);
    e.mem.set_u8(node + 0x3b, 1);
    e.mem.set_u8(node + 0x3c, 2);
    e.mem.set_u32(info + 0x24, 2);
    e.mem.set_i32(info + 0x28, 10);
    e.mem.set_i32(info + 0x10, 50);
    e.mem.set_i32(info + 0xc, 26);
    e.mem.set_i32(info + 0x18, 0x12_3456);
    e.mem.set_i32(info + 0x14, 0x01_0203);
    args![this, node, info].to_vec()
}

fn prepare_merging_children_creates_the_missing_ones_and_blends_one_value(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let dest = named(e, "dst");
    let existing = named(e, "A");
    e.mem.set_f32(existing + 24, 1.0);
    adopt(e, dest, existing);
    let source = named(e, "src");
    let (first, second, nested) = (named(e, "A"), named(e, "B"), named(e, "G"));
    for (node, value, count) in [(first, 10.0f32, 3u16), (second, 20.0, 4), (nested, 4.0, 1)] {
        e.mem.set_f32(node + 8, value);
        e.mem.set_u16(node + COUNTS + 4, count);
    }
    e.mem.set_u32(second + NODE_KIND, 5);
    adopt(e, source, first);
    adopt(e, source, second);
    adopt(e, first, nested);
    if stage == 0 {
        return args![dest, source, 9i32, 2u32, 0.25f32].to_vec();
    }

    e.call(0x00e0_d180, &args![dest, source, 9i32, 2u32, 0.25f32]);

    let _ = child_at(&e, dest, 1);

    let _ = child_at(&e, existing, 0);

    let nothing = named(e, "n");
    args![dest, nothing, 1i32, 0u32, 0.5f32].to_vec()
}

fn prepare_requantising_copies_the_words_when_there_is_no_room(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    let first = e.mem.alloc(0x40);
    let second = e.mem.alloc(0x40);
    let out = e.mem.alloc(0x20);
    e.mem.set_u8(out, 7);
    e.mem.set_i32(first + 0x24, 3);
    for (offset, value) in [(0x28, 11), (0x2c, 12), (0x30, 13)] {
        e.mem.set_i32(first + offset, value);
    }
    e.mem.set_i32(second + 8, 100);
    args![first, second, out].to_vec()
}

fn prepare_a_recorded_frame_is_copied_into_the_buffer_and_the_thread_array(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    e.register_double(MONITOR_MEM_COPY, |_, _| Ret::default());
    let this = e.mem.alloc(0x20);
    let threads = e.mem.alloc(24);
    e.mem.set_u32(threads + 8, NOT_OWNED);
    e.mem.set_u32(threads + 12 + 8, NOT_OWNED);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(this, threads);
    e.mem.set_u32(this + 0xc, buffer);
    e.mem.set_u32(this + 0x10, 8);
    e.mem.set_u32(this + 0x14, 0x30 | NOT_OWNED);
    let frame = e.mem.alloc(0x24);
    for word in 0..9 {
        e.mem.set_u32(frame + 4 * word, 0x500 + word);
    }
    e.mem.set_u32(frame + 0x18, 1);
    let out = e.mem.alloc(4);
    e.mem.set_u8(out, 0xaa);
    let source = e.mem.alloc(0x20);
    if stage == 0 {
        return args![this, out, source, source + 0x10, frame].to_vec();
    }

    e.call(0x00e0_ce00, &args![this, out, source, source + 0x10, frame]);

    let record = e.mem.u32(threads + 12);
    let _words: Vec<u32> = (0..9).map(|i| e.mem.u32(record + 4 * i)).collect();

    e.mem.set_u8(out, 0xaa);
    args![this, out, source, source + 0x20, frame].to_vec()
}

fn prepare_append_thread_frame_answers_its_result_pointer(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    e.register_double(MONITOR_MEM_COPY, |_, _| Ret::default());
    let this = e.mem.alloc(0x20);
    let threads = e.mem.alloc(24);
    e.mem.set_u32(threads + 8, NOT_OWNED);
    e.mem.set_u32(threads + 12 + 8, NOT_OWNED);
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(this, threads);
    e.mem.set_u32(this + 0xc, buffer);
    e.mem.set_u32(this + 0x10, 8);
    e.mem.set_u32(this + 0x14, 0x30 | NOT_OWNED);
    let frame = e.mem.alloc(0x24);
    e.mem.set_u32(frame + 0x18, 1);
    let out = e.mem.alloc(4);
    let source = e.mem.alloc(0x20);
    args![this, out, source, source + 0x10, frame].to_vec()
}

fn prepare_remove_class_member_removes_from_objects_arrays_and_the_class(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let (world, _class, _object, _array, _, _b, handle) = member_world(e);
    let raw_a = text(e, "A");
    args![world, handle, raw_a].to_vec()
}

fn prepare_object_remove_member_moves_the_last_record_into_the_gap(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let class = class_dict(e, 0, &[(0xa0, 0, 8), (0xb0, 0, 8), (0xc0, 0, 8)]);
    let object = dict_object(e, class, &[(0xa0, 0), (0xb0, 0), (0xc0, 0)]);
    if stage == 0 {
        return args![object, 0xa0u32].to_vec();
    }

    e.call(0x00dc_90f0, &args![object, 0xa0u32]);
    if stage == 1 {
        return args![object, 0xb0u32].to_vec();
    }

    e.call(0x00dc_90f0, &args![object, 0xb0u32]);
    args![object, 0xffu32].to_vec()
}

fn prepare_object_remove_member_of_the_last_record_moves_nothing(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let class = class_dict(e, 0, &[(0xa0, 0, 8), (0xb0, 0, 8)]);
    let object = dict_object(e, class, &[(0xa0, 0), (0xb0, 0)]);
    args![object, 0xb0u32].to_vec()
}

fn prepare_terminals_with_both_words_set_get_their_own_command(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    let (this, _generator) = make_assembler(e, 0x40);
    let node = e.mem.alloc(0x80);
    let terminals = e.mem.alloc(0x20);
    e.mem.set_u32(terminals, 5);
    e.mem.set_u32(node + 0x60, terminals);
    e.mem.set_u32(node + 0x2c, 2);
    e.mem.set_u32(node + 0x30, 3);
    e.mem.set_u32(node + 0x34, 4);
    let second = e.mem.alloc(0x60);
    e.mem.set_u32(second + 0x44, 1);
    let third = e.mem.alloc(0x60);
    args![this, node, second, third].to_vec()
}

fn prepare_write_access_answers_no_info_for_an_unknown_member(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let class = class_dict(e, 0, &[(0xa0, 0, 1)]);
    let object = dict_object(e, class, &[]);
    let out = e.mem.alloc(8);
    args![object, out, 0xffu32, 1u32].to_vec()
}

fn prepare_write_access_clears_an_existing_value_and_appends_a_missing_record(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let class = class_dict(e, 0, &[(0xa0, 0, 8), (0xb0, 0, 8)]);
    let held = e.mem.alloc(0x20);
    e.mem.set_u32(held + 8, 5);
    let object = dict_object(e, class, &[(0xa0, held)]);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![object, out, 0xa0u32, 8u32].to_vec();
    }

    e.call(0x00dc_9710, &args![object, out, 0xa0u32, 8u32]);

    args![object, out, 0xb0u32, 8u32].to_vec()
}

fn prepare_the_sampled_node_is_the_array_word_for_the_sample(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let (root, _first) = sampled_tree(e);
    let roots = e.mem.alloc(8);
    let table = e.mem.alloc(8);
    e.mem.set_u32(roots, table);
    e.mem.set_u32(table + 4, root);
    let selector = e.mem.alloc(0x10);

    e.mem.set_u32(selector + 4, 0);
    e.mem.set_u32(selector + 8, 5);
    if stage == 0 {
        return args![selector, 1u32, 2, roots, 5u32, 20.0f32, 2.0f32].to_vec();
    }

    e.call(
        0x00e0_da00,
        &args![selector, 1u32, 2, roots, 5u32, 20.0f32, 2.0f32],
    );
    if stage == 1 {
        return args![selector, 1u32, 0, roots, 5u32, 20.0f32, 2.0f32].to_vec();
    }

    e.call(
        0x00e0_da00,
        &args![selector, 1u32, 0, roots, 5u32, 20.0f32, 2.0f32],
    );
    if stage == 2 {
        return args![selector, 1u32, 4, roots, 5u32, 20.0f32, 2.0f32].to_vec();
    }

    e.call(
        0x00e0_da00,
        &args![selector, 1u32, 4, roots, 5u32, 20.0f32, 2.0f32],
    );
    if stage == 3 {
        return args![selector, 1u32, 5, roots, 5u32, 20.0f32, 2.0f32].to_vec();
    }

    e.call(
        0x00e0_da00,
        &args![selector, 1u32, 5, roots, 5u32, 20.0f32, 2.0f32],
    );

    let empty = named(e, "empty");
    e.mem.set_u32(table, empty);
    args![selector, 0u32, 2u32, roots, 5u32, 20.0f32, 2.0f32].to_vec()
}

fn prepare_assign_ov8_copies_an_object_value_and_takes_a_reference(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let source_class = read_fixture(e, 8, 0);
    let value = e.mem.alloc(0x20);
    e.mem.set_u32(value + 8, 1);
    let source_object = dict_object(e, source_class, &[(0xa0, value)]);
    let target_class = class_dict(e, 0, &[(0xb0, 0, 8)]);
    let target = dict_object(e, target_class, &[]);
    let source = e.mem.alloc(8);
    e.mem.set_u32(source, source_object);
    e.mem.set_u32(source + 4, 0xa0);
    args![target, 0xb0u32, source].to_vec()
}

fn prepare_assign_ov8_copies_both_words_of_a_plain_value(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let source_class = read_fixture(e, 3, 0);
    let source_object = dict_object(e, source_class, &[(0xa0, 0x3f80_0000)]);
    let source_data = e.mem.u32(source_object + 0x10);
    e.mem.set_u32(source_data + 0xc, 0x1234);
    let target_class = class_dict(e, 0, &[(0xb0, 0, 3)]);
    let target = dict_object(e, target_class, &[]);
    let source = e.mem.alloc(8);
    e.mem.set_u32(source, source_object);
    e.mem.set_u32(source + 4, 0xa0);
    args![target, 0xb0u32, source].to_vec()
}

fn prepare_the_tga_dump_builds_the_trees_writes_the_image_and_destroys_the_trees(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let _ = record_allocations(e);
    let images = Rc::new(RefCell::new(Vec::new()));
    let seen = images.clone();
    e.register_double(EASY_ALLOC, move |e, a| {
        let image = e.mem.alloc(a[1].max(8));
        seen.borrow_mut().push(image);
        Ret {
            eax: image,
            ..Ret::default()
        }
    });
    let this = analyzer(e, 1);
    let layout = e.mem.alloc(0x30);
    e.mem.set_u32(layout + 0x14, 16);
    let stream = e.mem.alloc(8);
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x10);
    args![this, layout, stream].to_vec()
}

fn prepare_write_statistics_prints_the_version_and_destroys_one_tree_per_thread(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let _ = record_allocations(e);
    let this = analyzer(e, 2);
    let name = monitor_text(e, "Main");
    e.mem.set_u32(this + 0x18, 1);
    e.mem.set_u32(this + 0x20, name);
    let stream = e.mem.alloc(8);
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x10);
    args![this, stream, 0u32].to_vec()
}

fn prepare_frame_sampling_pads_with_zeros_and_then_looks_up_the_running_nodes(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let (root, _first) = sampled_tree(e);
    let array = e.mem.alloc(12);
    e.mem.set_u32(array + 8, NOT_OWNED);
    args![5u32, root, array, 2.0f32, 4.0f32, 0u32].to_vec()
}

fn prepare_frame_sampling_with_a_small_count_stops_early(e: &mut Engine, stage: u32) -> Vec<u32> {
    monitor_engine(e);
    let (root, _) = sampled_tree(e);
    let array = e.mem.alloc(12);
    e.mem.set_u32(array + 8, NOT_OWNED);
    if stage == 0 {
        return args![2u32, root, array, 2.0f32, 4.0f32, 0u32].to_vec();
    }

    e.call(0x00e0_cec0, &args![2u32, root, array, 2.0f32, 4.0f32, 0u32]);

    let other = e.mem.alloc(12);
    e.mem.set_u32(other + 8, NOT_OWNED);
    args![0u32, root, other, 2.0f32, 4.0f32, 0u32].to_vec()
}

fn prepare_class_remove_member_releases_the_handle_and_closes_the_gap(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let parent = class_dict(e, 0, &[(0xb0, 0, 1)]);
    let class = class_dict(
        e,
        0,
        &[(0xa0, 0x1001, 1), (0xb0, 0x1002, 1), (0xc0, 0x1003, 1)],
    );
    e.mem.set_u32(class + 0x18, parent);
    if stage == 0 {
        return args![class, 0xb0u32].to_vec();
    }

    e.call(0x00dc_9470, &args![class, 0xb0u32]);

    let _ = e.mem.u32(class + 0x28);

    args![class, 0xa0u32].to_vec()
}

fn prepare_a_non_terminal_command_writes_the_split_and_records_the_end(e: &mut Engine) -> Vec<u32> {
    let (this, _generator, node, second, info) = non_terminal_setup(e);
    let rescale = e.mem.alloc(0x20);
    args![this, node, second, info, rescale].to_vec()
}

fn prepare_a_non_terminal_command_adds_the_property_change_and_the_rescale(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _generator, node, second, info) = non_terminal_setup(e);
    let rescale = e.mem.alloc(0x20);
    e.mem.set_u8(rescale, 1);
    for (offset, value) in [(4, 0xa4u8), (8, 0xa8), (0xc, 0xac), (0x10, 0xb0)] {
        e.mem.set_u8(rescale + offset, value);
    }
    e.mem.set_u32(info + 0x34, 0x1234);
    args![this, node, second, info, rescale].to_vec()
}

fn prepare_the_tree_of_all_the_frames_of_a_thread_has_one_child_per_frame_record(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let this = analyzer(e, 2);
    let arrays = e.mem.u32(this);

    let records = e.mem.alloc(0x24 * 2);
    let (first, second) = (monitor_text(e, "frame 0"), monitor_text(e, "frame 1"));
    e.mem.set_u32(records, first);
    e.mem.set_u32(records + 0x24, second);
    e.mem.set_u32(arrays + 12, records);
    e.mem.set_u32(arrays + 12 + 4, 2);
    if stage == 0 {
        return args![this, 1u32, 0u32].to_vec();
    }

    let root = e.call(0x00e0_ee00, &args![this, 1u32, 0u32]).u32();

    for (index, _heading) in [first, second].into_iter().enumerate() {
        let _ = child_at(&e, root, index as u32);
    }
    args![this, 0u32, 0u32].to_vec()
}

fn prepare_the_size_per_name_entry_sums_a_name_and_lists_its_children_and_parent(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let entries = install_size_map(e);
    let up = named(e, "up");
    let root = named(e, "root");
    let kid = named(e, "kid");
    for (node, value, count) in [(up, 3.0f32, 3u16), (root, 1.0, 1), (kid, 2.0, 2)] {
        e.mem.set_f32(node, value);
        e.mem.set_u16(node + COUNTS, count);
    }
    adopt(e, up, root);
    adopt(e, root, kid);
    let map = e.mem.alloc(16);
    if stage == 0 {
        return args![root, map].to_vec();
    }

    e.call(0x00e0_f880, &args![root, map]);

    let root_entry = entry_named(&entries, "root");

    let _ = e.mem.u32(root_entry + 0x64);

    let _ = e.mem.u32(root_entry + 0x58);

    let _ = entry_named(&entries, "kid");

    args![root, map].to_vec()
}

fn prepare_terminal_ids_of_a_leaf_are_recorded_with_the_chunk(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    install_arrays(e);
    let (this, _table) = chunk_table(e, 1);
    let node = make_leaf(e, 0x55);
    e.mem.set_i32(node + 0x40, -1);
    e.mem.set_u8(node + 0x38, 1);
    args![this, node, 3u32, 7u32].to_vec()
}

fn prepare_terminal_ids_of_an_inner_node_thread_the_counter_through_its_children(
    e: &mut Engine,
) -> Vec<u32> {
    new_engine(e);
    install_arrays(e);
    let (this, _table) = chunk_table(e, 1);
    let node = e.mem.alloc(0x80);
    e.mem.set_i32(node + 0x40, -1);
    let later = make_leaf(e, 0x11);
    let earlier = make_leaf(e, 0x22);
    e.mem.set_i32(later + 0x40, -1);
    e.mem.set_i32(earlier + 0x40, -1);
    e.mem.set_u32(node + 0x74, later);
    e.mem.set_u32(node + 0x70, earlier);
    args![this, node, 3u32, 7u32].to_vec()
}

fn prepare_terminal_ids_of_a_chunk_node_use_its_own_chunk_and_return_the_input(
    e: &mut Engine,
) -> Vec<u32> {
    new_engine(e);
    install_arrays(e);
    let (this, _table) = chunk_table(e, 0);
    let node = make_leaf(e, 0x55);
    e.mem.set_i32(node + 0x40, 2);
    args![this, node, 3u32, 7u32].to_vec()
}

fn prepare_the_heading_lists_the_thread_and_spu_columns_and_the_averages(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let root = named(e, "abc");
    let config = summary_config(e, 0, 4, 2, 0);
    let stream = e.mem.alloc(8);
    args![root, 2i32, 1i32, stream, config].to_vec()
}

fn prepare_the_heading_uses_tabs_when_asked_and_has_no_columns_for_one_thread(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let root = named(e, "abc");
    let config = summary_config(e, 0, 4, 2, 0);
    e.mem.set_u8(config + 0x1a, 1);
    let stream = e.mem.alloc(8);
    if stage == 0 {
        return args![root, 1i32, 2i32, stream, config].to_vec();
    }

    e.call(0x00e0_d640, &args![root, 1i32, 2i32, stream, config]);
    let tab = (STREAM_PUT_CHAR, vec![TEXT, 9]);
    let _expected: Vec<Event> = vec![
        (PRINTF, vec![TEXT, 0x010e_a704]),
        tab.clone(),
        (PRINTF, vec![TEXT, 0x010e_a6f8, 0]),
        tab.clone(),
        (PRINTF, vec![TEXT, 0x010e_a6f0, 0]),
        tab.clone(),
        (PRINTF, vec![TEXT, 0x010e_a6f0, 1]),
        tab,
        (PRINTF, vec![TEXT, 0x010e_a6d8]),
        (STREAM_PUT_STRING, vec![stream, 0]),
        (PRINTF, vec![stream, 0x0109_5188]),
    ];

    args![root, 1i32, 0i32, stream, config].to_vec()
}

fn prepare_multi_map_remove_by_index_moves_the_successor_into_the_entry(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    pointer_maps(e);
    let multi = e.mem.alloc(0x1c);
    multi_map_at(e, multi);
    for value in [0xa1, 0xa2, 0xa3] {
        chain_add(e, multi, 0x11, value);
    }
    args![multi, 0x11u32, 0i32].to_vec()
}

fn prepare_multi_map_remove_by_index_of_the_last_entry_frees_the_head_when_far_away(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    pointer_maps(e);
    let multi = e.mem.alloc(0x1c);
    multi_map_at(e, multi);
    for value in [0xa1, 0xa2, 0xa3] {
        chain_add(e, multi, 0x11, value);
    }
    args![multi, 0x11u32, 2i32].to_vec()
}

fn prepare_multi_map_remove_by_index_of_head_or_second_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    pointer_maps(e);
    let multi = e.mem.alloc(0x1c);
    multi_map_at(e, multi);
    chain_add(e, multi, 0x11, 0xa1);
    if stage == 0 {
        return args![multi, 0x11u32, 0i32].to_vec();
    }

    e.call(0x00dc_b4b0, &args![multi, 0x11u32, 0i32]);

    let other = e.mem.alloc(0x1c);
    multi_map_at(e, other);
    chain_add(e, other, 0x22, 0xb1);
    chain_add(e, other, 0x22, 0xb2);
    args![other, 0x22u32, 1i32].to_vec()
}

fn prepare_the_stream_walker_turns_keys_into_strings_and_skips_each_commands_words(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let timer = monitor_text(e, "Tphysics");
    let end = monitor_text(e, "E");
    let value = monitor_text(e, "Mvalue");
    let nested = monitor_text(e, "Lsplit");
    let skip = monitor_text(e, "N");
    let split = monitor_text(e, "Ssplit name");
    install_map(
        e,
        vec![
            (0x101, timer),
            (0x102, end),
            (0x103, value),
            (0x104, nested),
            (0x105, skip),
            (0x106, split),
        ],
    );
    let stream = e.mem.alloc(0x80);
    let words = [
        0x101u32, 11, 12, 0x102, 21, 22, 0x103, 31, 0x104, 41, 42, 0x106, 0x105, 7,
    ];
    for (i, word) in words.into_iter().enumerate() {
        e.mem.set_u32(stream + 4 * i as u32, word);
    }
    args![stream, stream + 4 * 14, 0x77u32, 0u32].to_vec()
}

fn prepare_the_stream_walker_stops_at_an_unknown_key_or_tag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let other = monitor_text(e, "Zero");
    let timer = monitor_text(e, "T");
    install_map(e, vec![(0x101, timer), (0x102, other)]);
    let stream = e.mem.alloc(0x40);
    let words = [0x101u32, 1, 2, 0x103, 5, 6, 0x101, 3, 4];
    for (i, word) in words.into_iter().enumerate() {
        e.mem.set_u32(stream + 4 * i as u32, word);
    }
    if stage == 0 {
        return args![stream, stream + 36, 0x77u32, 0u32].to_vec();
    }

    e.call(0x00e0_c350, &args![stream, stream + 36, 0x77u32, 0u32]);

    e.mem.set_u32(stream + 12, 0x102);
    args![stream + 12, stream + 36, 0x77u32, 0u32].to_vec()
}

fn prepare_the_stream_walker_byte_swaps_what_it_walks_when_asked_to(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let timer = monitor_text(e, "Tt");
    let value = monitor_text(e, "Mv");
    let nested = monitor_text(e, "Ln");
    install_map(
        e,
        vec![
            (0x0a00_0000, timer),
            (0x0b00_0000, value),
            (0x0c00_0000, nested),
        ],
    );
    let stream = e.mem.alloc(0x80);
    let words = [
        0x0500_0000u32,
        0x0a00_0000,
        0x1122_3344,
        0x0102_0304,
        0x0b00_0000,
        0x0000_803f,
        0x0c00_0000,
        0x5566_7788,
        0x090a_0b0c,
        0x0b00_0000,
    ];
    for (i, word) in words.into_iter().enumerate() {
        e.mem.set_u32(stream + 4 * i as u32, word);
    }
    args![stream, stream + 4 * 10, 0x77u32, 1u32].to_vec()
}

fn prepare_read_access_of_an_unknown_member_is_empty(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let class = read_fixture(e, 8, 0);
    let object = dict_object(e, class, &[]);
    let out = e.mem.alloc(8);
    e.mem.set_u32(out, 0x1111);
    args![object, out, 0xffu32, 0u32].to_vec()
}

fn prepare_read_access_finds_the_last_record_of_the_name(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let class = read_fixture(e, 8, 0);
    let object = dict_object(e, class, &[(0xa0, 1), (0xb0, 2), (0xa0, 3)]);
    let out = e.mem.alloc(8);
    args![object, out, 0xa0u32, 0u32].to_vec()
}

fn prepare_read_access_makes_a_missing_object_member_null(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let class = read_fixture(e, 8, 0);
    let object = dict_object(e, class, &[]);
    let data = e.mem.u32(object + 0x10);
    e.mem.set_u32(data + 8, 0xdddd);
    let out = e.mem.alloc(8);
    args![object, out, 0xa0u32, 0u32].to_vec()
}

fn prepare_read_access_zeroes_a_missing_plain_member(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let class = read_fixture(e, 3, 0);
    let object = dict_object(e, class, &[]);
    let data = e.mem.u32(object + 0x10);
    e.mem.set_u32(data + 8, 0xdddd);
    e.mem.set_u32(data + 0xc, 0xdddd);
    let out = e.mem.alloc(8);
    args![object, out, 0xa0u32, 0u32].to_vec()
}

fn prepare_read_access_makes_an_array_for_an_array_member(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let class = read_fixture(e, 0x11, 0);
    let object = dict_object(e, class, &[]);
    let out = e.mem.alloc(8);
    args![object, out, 0xa0u32, 0u32].to_vec()
}

fn prepare_read_access_sizes_the_array_of_a_tuple_member_to_the_extra_word(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    let class = read_fixture(e, 0x21, 6);
    let object = dict_object(e, class, &[]);
    let out = e.mem.alloc(8);
    args![object, out, 0xa0u32, 0u32].to_vec()
}

fn prepare_write_rec_prints_one_line_per_node_with_its_values(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let root = named(e, "root");
    let child = node(
        e,
        0,
        [3.0, 0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [4, 0, 2, 0, 0, 0, 0, 0],
    );
    let name = monitor_text(e, "child");
    e.mem.set_u32(child + NODE_NAME, name);
    adopt(e, root, child);
    args![0x55u32, root, 0u32, 1.0f32].to_vec()
}

fn prepare_write_rec_indents_by_depth_and_shows_the_scaled_count(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let node = node(e, 0, [0.0; 8], [3, 0, 0, 0, 0, 0, 0, 0]);
    let name = monitor_text(e, "n");
    e.mem.set_u32(node + NODE_NAME, name);
    if stage == 0 {
        return args![0x55u32, node, 3u32, 0.5f32].to_vec();
    }

    e.call(0x00e0_c8e0, &args![0x55u32, node, 3u32, 0.5f32]);
    let _ = calls_to(&e, SNPRINTF);
    let _ = double_words(1.5);

    let _ = calls_to(&e, PRINTF);

    let _ = double_words(0.0);

    let empty = e.mem.alloc(NODE_SIZE);
    e.mem.set_u32(empty + NODE_NAME, name);
    args![0x55u32, empty, 1u32, 1.0f32].to_vec()
}

fn prepare_tracked_objects_include_the_elements_of_the_arrays_of_the_class(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    pointer_maps(e);
    let (_, tracker) = make_world_with_maps(e);
    let name = text(e, "Foo");
    put_entry(&maps, tracker, "Foo", name, 0xc1);
    chain_add(e, tracker + tracker::OBJECT_MAP, 0xc1, 0x11);
    e.register_double(SLOT_A, |_, _| dict_ret(2));
    e.register_double(SLOT_B, |_, a| dict_ret(0xe0 + a[1]));
    let array = object_with(e, 0x20, &[(0x14, SLOT_A), (0x50, SLOT_B)]);
    chain_add(e, tracker + tracker::ARRAY_MAP, 0xc1, array);
    let out = empty_array(e);
    if stage == 0 {
        return args![tracker, name, 0u32, 1u32, out].to_vec();
    }

    e.call(0x00dc_92d0, &args![tracker, name, 0u32, 1u32, out]);

    let out = empty_array(e);
    if stage == 1 {
        return args![tracker, name, 0u32, 0u32, out].to_vec();
    }

    e.call(0x00dc_92d0, &args![tracker, name, 0u32, 0u32, out]);

    let other = text(e, "Nope");
    let out = empty_array(e);
    if stage == 2 {
        return args![tracker, other, 1u32, 1u32, out].to_vec();
    }

    e.call(0x00dc_92d0, &args![tracker, other, 1u32, 1u32, out]);
    args![tracker, 0u32, 1u32, 1u32, out].to_vec()
}

fn prepare_new_class_makes_tracks_and_fills_the_class(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    handle_doubles(e);
    class_vtable_for_new_classes(e);
    let _ = record_inserts(e);
    let (world, tracker) = make_world_with_maps(e);
    let parent = e.mem.alloc(0x40);
    e.mem.set_u32(parent + 8, 1);
    let parent_name = text(e, "Par");
    put_entry(&maps, tracker, "Par", parent_name, parent);
    let (class_name, member_name, kind) = (text(e, "Cls"), text(e, "m1"), text(e, "K"));
    let members = e.mem.alloc(0x10);
    e.mem.set_u32(members, member_name);
    e.mem.set_u32(members + 4, 3);
    e.mem.set_u32(members + 8, 9);
    e.mem.set_u32(members + 0xc, kind);
    let description = e.mem.alloc(0x14);
    e.mem.set_u32(description, class_name);
    e.mem.set_u32(description + 4, 4);
    e.mem.set_u32(description + 8, parent_name);
    e.mem.set_u32(description + 0xc, members);
    e.mem.set_u32(description + 0x10, 1);
    args![world, description].to_vec()
}

fn prepare_new_class_without_parent_or_members_only_tracks(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let _ = string_maps(e);
    handle_doubles(e);
    class_vtable_for_new_classes(e);
    let _ = record_inserts(e);
    let (world, _tracker) = make_world(e);
    let class_name = text(e, "Solo");
    let description = e.mem.alloc(0x14);
    e.mem.set_u32(description, class_name);
    args![world, description].to_vec()
}

fn prepare_rename_class_member_renames_in_objects_arrays_and_the_class(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let (world, _class, _object, _array, _a, _b, handle) = member_world(e);
    let (raw_a, raw_z) = (text(e, "A"), text(e, "Z"));
    args![world, handle, raw_a, raw_z].to_vec()
}

fn prepare_rename_class_member_without_a_match_writes_before_the_member_list(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let (world, class, _, _, _, _, handle) = member_world(e);
    let _ = e.mem.u32(class + 0x28);
    let (raw_missing, raw_z) = (text(e, "Missing"), text(e, "Z"));
    args![world, handle, raw_missing, raw_z].to_vec()
}

fn prepare_untrack_class_untracks_the_derived_classes_and_forgets_the_names(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    let (_router, _, _stack) = basics(e);
    let maps = string_maps(e);
    pointer_maps(e);
    let (_, tracker) = make_world_with_maps(e);
    let derived_map = tracker + tracker::DERIVED_MAP;
    let base = tracked_class(e, tracker, &maps, "P", 0);
    let middle = tracked_class(e, tracker, &maps, "C", base);
    let leaf = tracked_class(e, tracker, &maps, "D", middle);
    chain_add(e, derived_map, base, middle);
    chain_add(e, derived_map, middle, leaf);
    put_entry(&maps, tracker + 0x5c, "C", 0, 0xc0c0);
    put_entry(&maps, tracker + 0x5c, "D", 0, 0xd0d0);
    args![tracker, middle].to_vec()
}

fn prepare_untrack_class_destroys_the_objects_of_the_class(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let (_router, _, _stack) = basics(e);
    let maps = string_maps(e);
    pointer_maps(e);
    e.register_double(OSTREAM_CONSTRUCT, |_, _| Ret::default());
    e.register_double(OSTREAM_WRITE_STRING, |_, a| dict_ret(a[0]));
    e.register_double(OSTREAM_WRITE_INT, |_, a| dict_ret(a[0]));
    e.register_double(OSTREAM_DESTRUCT, |_, _| Ret::default());
    e.register_double(SLOT_C, |_, _| Ret::default());
    let (_, tracker) = make_world_with_maps(e);
    let class = tracked_class(e, tracker, &maps, "C", 0);
    e.register_double(SLOT_E, move |_, _| dict_ret(class));
    let reporter = object_with(e, 0x10, &[(0xc, SLOT_C)]);
    e.mem.set_u32(ERROR_REPORTER, reporter);
    let object = object_with(e, 0x1c, &[(8, SLOT_E)]);
    e.mem.set_u32(object + 8, 2);
    e.mem.set_u16(object + 6, 1);
    e.mem.set_u32(tracker + 0x2c, object);
    chain_add(e, tracker + tracker::OBJECT_MAP, class, object);
    args![tracker, class].to_vec()
}

fn prepare_cut_positions_leave_a_written_node_alone(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    install_float_doubles(e);
    let this = e.mem.alloc(0x80);
    let node = e.mem.alloc(0x80);
    let parent = e.mem.alloc(0x80);
    let info = e.mem.alloc(0x80);
    e.mem.set_u8(node + 0x38, 1);
    e.mem.set_u32(info + 0x48, 0x77);
    args![this, node, parent, info].to_vec()
}

fn prepare_cut_positions_of_a_leaf_snap_the_extents_and_widen_the_term_cut(
    e: &mut Engine,
) -> Vec<u32> {
    new_engine(e);
    install_float_doubles(e);
    let (this, node, info) = term_cut_setup(e);
    let parent = e.mem.alloc(0x80);
    e.mem.set_u8(node + 4, 1);
    args![this, node, parent, info].to_vec()
}

fn prepare_cut_positions_of_an_inner_node_merge_the_cuts_of_its_child(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    install_float_doubles(e);
    map_split_constants(e);
    let this = e.mem.alloc(0x80);
    let node = e.mem.alloc(0x80);
    let child = e.mem.alloc(0x80);
    let parent = e.mem.alloc(0x80);
    let info = e.mem.alloc(0x80);
    let vector = e.mem.alloc(0x10);
    e.mem.set_f32(this + 0x3c, 2.0);
    e.mem.set_u32(node + 0x60, vector);
    e.mem.set_u32(node + 0x74, child);
    e.mem.set_u8(child + 4, 1);
    e.mem.set_u8(child + 0x3b, 1);
    e.mem.set_u8(child + 0x3c, 2);
    e.mem.set_u32(info + 0x24, 4);
    for lane in 0..3u32 {
        e.mem.set_i32(info + 0x10 + 8 * lane, 10);
    }
    args![this, node, parent, info].to_vec()
}

fn prepare_a_leaf_scale_marks_the_lanes_and_returns_at_least_the_shift(e: &mut Engine) -> Vec<u32> {
    let (this, node, parent, info) = scale_leaf(e);
    args![this, node, parent, info].to_vec()
}

fn prepare_a_leaf_scale_follows_the_bits_of_the_best_extent(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, node, parent, info) = scale_leaf(e);
    e.mem.set_i32(info + 8, 2);
    if stage == 0 {
        return args![this, node, parent, info].to_vec();
    }

    let _ = e.call(0x00e0_7160, &args![this, node, parent, info]).i32();

    e.mem.set_u8(node + 0x39, 1);
    e.mem.set_u8(node + 0x3b, 0);
    args![this, node, parent, info].to_vec()
}

fn prepare_a_leaf_in_a_chunk_pushes_the_word_at_0x10_of_its_terminals(e: &mut Engine) -> Vec<u32> {
    let (this, _generator, _) = chunk_points_rig(e, 1000);
    let node = make_leaf(e, 5);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    let list = make_array(e, 4, 4);
    args![this, node, second, info, 0i32, list].to_vec()
}

fn prepare_an_inner_node_in_a_chunk_assembles_its_children_in_order(e: &mut Engine) -> Vec<u32> {
    let (this, _generator, _) = chunk_points_rig(e, 1000);
    let (node, _, _, second, info, _) = chunk_inner_node(e);
    let later = make_leaf(e, 5);
    let earlier = make_leaf(e, 6);
    e.mem.set_u32(node + 0x74, later);
    e.mem.set_u32(node + 0x70, earlier);
    let list = make_array(e, 4, 4);
    args![this, node, second, info, 0i32, list].to_vec()
}

fn prepare_a_chunk_node_is_assembled_into_a_generator_of_its_own(e: &mut Engine) -> Vec<u32> {
    let (this, _generator, table) = chunk_points_rig(e, 1000);
    let records = e.mem.u32(table + 0x10);
    e.mem.set_u32(records + 12, 0x40);
    let node = make_leaf(e, 5);
    e.mem.set_i32(node + 0x40, 1);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    let list = make_array(e, 4, 4);
    args![this, node, second, info, 0i32, list].to_vec()
}

fn prepare_the_constructor_lays_out_thirteen_normalized_planes(e: &mut Engine) -> Vec<u32> {
    new_engine(e);
    let constants = [
        (PLANE_FIFTH, 0.2f32),
        (PLANE_HALF, 0.5),
        (PLANE_TWENTIETH, 0.05),
        (SPLIT_LANE_FILL, 0.0),
        (PLANE_ONE, 1.0),
        (PLANE_NEGATIVE_ONE, -1.0),
        (PLANE_QUARTER, 0.25),
        (PLANE_THREE_TENTHS, 0.3),
        (PLANE_VALUE_32, 0.32),
        (PLANE_VALUE_34, 0.34),
        (PLANE_THREE, 3.0),
    ];
    for (address, value) in constants {
        map_f32(e, address, value);
    }
    let allocator = make_object(e, 0xc, 0x0900_0040);
    install_router(e, allocator);
    e.register_double(0x0900_0040, |e, a| {
        e.mem.set_u32(a[1], 0x1a0);
        word(e.mem.alloc(0x1a0))
    });
    let this = e.mem.alloc(0x80);
    let settings = e.mem.alloc(0x30);
    args![this, settings, 0x1234u32, 0x55u32].to_vec()
}

fn prepare_a_summary_line_has_the_name_the_values_and_the_thread_average(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let name = monitor_text(e, "n");
    let node = node(
        e,
        name,
        [1.5, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [3, 4, 0, 0, 0, 0, 0, 0],
    );
    let config = summary_config(e, 4, 8, 2, 3);
    let stream = e.mem.alloc(8);
    args![stream, node, 1i32, 2i32, 0i32, config].to_vec()
}

fn prepare_a_summary_line_with_spus_adds_their_average_too(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let name = monitor_text(e, "n");
    let node = node(e, name, [1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0], [1; 8]);
    let config = summary_config(e, 0, 1, 0, 0);
    e.mem.set_u8(config + 0x1a, 1);
    let stream = e.mem.alloc(8);
    args![stream, node, 1i32, 1i32, 3i32, config].to_vec()
}

fn prepare_marks_choose_the_characters_and_closed_nodes_are_not_entered(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    monitor_engine(e);
    let name = monitor_text(e, "n");
    let parent = node(e, name, [1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [3; 8]);
    let kid_name = monitor_text(e, "kid");
    let child = node(e, kid_name, [0.0; 8], [0; 8]);
    adopt(e, parent, child);
    let config = summary_config(e, 4, 8, 2, 3);
    e.mem.set_u8(config + 0x10, 1);
    e.mem.set_u32(config + 0x14, parent);
    e.mem.set_u8(config + 0x18, b'*');
    e.mem.set_u8(config + 0x19, b'+');
    let stream = e.mem.alloc(8);
    let value = double_words(1.5);
    let mut line: Vec<Event> = vec![(STREAM_PUT_CHAR, vec![TEXT, 0x2a])];
    line.extend(spaces(2));
    line.push((STREAM_PUT_CHAR, vec![TEXT, 0x2a]));
    line.push((PRINTF, vec![TEXT, 0x010e_a6cc, name, 3]));
    line.extend(spaces(7));
    line.push((PRINTF, vec![TEXT, 0x010e_a6c0, value[0], value[1], 3]));
    line.push((STREAM_PUT_STRING, vec![stream, 0]));
    line.push((STREAM_PUT_CHAR, vec![stream, 0xa]));

    if stage == 0 {
        return args![stream, parent, 2i32, 1i32, 0i32, config].to_vec();
    }

    e.call(
        0x00e0_d2c0,
        &args![stream, parent, 2i32, 1i32, 0i32, config],
    );

    e.mem.set_u32(parent + NODE_FLAGS, 1);
    args![stream, parent, 2i32, 1i32, 0i32, config].to_vec()
}

fn prepare_depth_zero_prints_only_the_children(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let name = monitor_text(e, "root");
    let root = node(e, name, [0.0; 8], [0; 8]);
    let kid_name = monitor_text(e, "kid");
    let child = node(e, kid_name, [0.0; 8], [0; 8]);
    adopt(e, root, child);
    let config = summary_config(e, 0, 8, 2, 3);
    let stream = e.mem.alloc(8);
    args![stream, root, 0i32, 1i32, 0i32, config].to_vec()
}

fn prepare_a_strip_gets_the_colour_of_the_node_sampled_at_each_column(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let _ = install_color_maps(e);

    let (frame_node, first_timer) = sampled_tree(e);
    let tree = named(e, "tree");
    adopt(e, tree, frame_node);
    let names = e.mem.alloc(0x14);
    let pairs = e.mem.alloc(8);
    let _ = e.mem.u32(first_timer + NODE_NAME);
    let listed = monitor_text(e, "FIRST");

    e.mem.set_u32(pairs, listed | 1);
    e.mem.set_u32(pairs + 4, 0xff11_2233);
    e.mem.set_u32(names + 8, pairs);
    e.mem.set_u32(names + 0xc, 1);
    let selector = e.mem.alloc(0x10);
    let out = e.mem.alloc(40);
    let colors = e.mem.alloc(12);
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x10);
    args![
        selector,
        0u32,
        tree + CHILDREN,
        out,
        2i32,
        names,
        5u32,
        5i32,
        20.0f32,
        2.0f32,
        colors
    ]
    .to_vec()
}

fn prepare_a_strip_of_a_frame_without_timers_is_left_alone(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    install_color_maps(e);
    let frame_node = named(e, "frame");
    let tree = named(e, "tree");
    adopt(e, tree, frame_node);
    let names = e.mem.alloc(0x14);
    let selector = e.mem.alloc(0x10);
    let out = e.mem.alloc(40);
    e.mem.set_u32(out, 0x1234);
    let colors = e.mem.alloc(12);
    args![
        selector,
        0u32,
        tree + CHILDREN,
        out,
        2i32,
        names,
        5u32,
        5i32,
        20.0f32,
        2.0f32,
        colors
    ]
    .to_vec()
}

fn prepare_a_written_node_costs_three_bytes_without_assembling(e: &mut Engine) -> Vec<u32> {
    let (this, _generator) = sub_node_setup(e);
    let node = make_leaf(e, 5);
    e.mem.set_u8(node + 0x38, 1);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    args![this, node, second, info].to_vec()
}

fn prepare_a_leaf_above_the_level_limit_is_assembled_when_allowed(e: &mut Engine) -> Vec<u32> {
    let (this, _generator) = sub_node_setup(e);
    let node = make_leaf(e, 5);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    e.mem.set_i32(info, 10);
    args![this, node, second, info].to_vec()
}

fn prepare_a_big_leaf_below_the_level_limit_is_refused(e: &mut Engine) -> Vec<u32> {
    let (this, _generator) = sub_node_setup(e);
    let node = make_leaf(e, 5);
    e.mem.set_i32(node + 8, 0x20);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    e.mem.set_i32(info, 3);
    e.mem.set_u8(info + 4, 1);
    args![this, node, second, info].to_vec()
}

fn prepare_a_node_on_a_chunk_level_is_assembled_from_a_fresh_copy(e: &mut Engine) -> Vec<u32> {
    let (this, _generator) = sub_node_setup(e);
    e.mem.set_i32(this + 0x18, 10);
    let node = make_leaf(e, 5);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    args![this, node, second, info].to_vec()
}

fn prepare_an_inner_node_assembles_both_children_and_then_its_own_split(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _generator) = sub_node_setup(e);
    let node = e.mem.alloc(0x80);
    let vector = e.mem.alloc(0x10);
    e.mem.set_u32(node + 0x60, vector);
    e.mem.set_f32(node + 0x64, 4.0);
    e.mem.set_f32(node + 0x68, 6.0);
    let later = make_leaf(e, 5);
    let earlier = make_leaf(e, 5);
    e.mem.set_u32(node + 0x74, later);
    e.mem.set_u32(node + 0x70, earlier);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    e.mem.set_u8(info + 4, 1);
    e.mem.set_u32(info + 0x24, 1);
    args![this, node, second, info].to_vec()
}

fn prepare_an_inner_node_without_an_earlier_child_fails(e: &mut Engine) -> Vec<u32> {
    let (this, _generator) = sub_node_setup(e);
    let node = e.mem.alloc(0x80);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    e.mem.set_u8(info + 4, 1);
    args![this, node, second, info].to_vec()
}

fn prepare_tracker_teardown_reports_objects_still_referenced_from_outside(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    let (_router, _, _stack) = basics(e);
    let maps = string_maps(e);
    pointer_maps(e);
    let (_, tracker) = make_world_with_maps(e);
    let class_name = text(e, "C");
    let class = named_object(e, 0x40, class_name, 2);
    put_entry(&maps, tracker, "C", class_name, class);
    e.register_double(SLOT_B, move |_, _| dict_ret(class));
    let object = object_with(e, 0x1c, &[(8, SLOT_B)]);
    e.mem.set_u32(object + 8, 2);
    e.mem.set_u16(object + 6, 1);
    chain_add(e, tracker + tracker::OBJECT_MAP, class, object);
    e.register_double(SLOT_C, |_, _| Ret::default());
    let reporter = object_with(e, 0x10, &[(0xc, SLOT_C)]);
    e.mem.set_u32(ERROR_REPORTER, reporter);
    e.register_double(OSTREAM_CONSTRUCT, |_, _| Ret::default());
    e.register_double(OSTREAM_WRITE_STRING, |_, a| dict_ret(a[0]));
    e.register_double(OSTREAM_WRITE_INT, |_, a| dict_ret(a[0]));
    e.register_double(OSTREAM_DESTRUCT, |_, _| Ret::default());
    args![tracker].to_vec()
}

fn prepare_tracker_teardown_releases_handles_and_frees_the_interned_names(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    let maps = string_maps(e);
    pointer_maps(e);
    let (_, tracker) = make_world_with_maps(e);
    put_entry(&maps, tracker + tracker::CLASS_HANDLES, "H", 0, 0x4a4a);
    put_entry(
        &maps,
        tracker + tracker::INTERNED_NAMES,
        "N",
        0x5b5b,
        0x5b5b,
    );
    args![tracker].to_vec()
}

fn prepare_the_by_type_summary_prints_the_big_entries_and_frees_every_entry(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let entries = install_size_map(e);
    install_entry_walk(e, &entries);
    let _ = record_printf(e);
    let root = named(e, "a");
    let (big, small) = (named(e, "b"), named(e, "c"));
    e.mem.set_f32(root + 4, 100.0);
    e.mem.set_f32(big + 4, 40.0);
    e.mem.set_f32(small + 4, 2.0);
    adopt(e, root, big);
    adopt(e, root, small);
    let stream = e.mem.alloc(8);
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x14);
    args![stream, root, 0.5f32].to_vec()
}

fn prepare_assemble_scales_the_tree_and_assembles_it_into_the_generator(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _generator, node) = assemble_setup(e);
    args![this, node, 0x77u32, 100i32].to_vec()
}

fn prepare_assemble_without_a_tree_only_asks_for_the_scale_info(e: &mut Engine) -> Vec<u32> {
    let (this, _generator, _) = assemble_setup(e);

    let vtable = e.mem.u32(this);
    e.mem.set_u32(vtable + 0x18, 0x0900_0018);
    e.register_double(0x0900_0018, |_, _| Ret::default());
    e.mem.set_u32(this + 0x28, 9);
    args![this, 0u32, 0x77u32, 100i32].to_vec()
}

fn prepare_assemble_with_chunks_stores_the_generator_in_the_chunk_record(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _generator, node) = assemble_setup(e);
    let table = e.mem.alloc(0x60);
    e.mem.set_u32(this + 0x14, table);
    let records = e.mem.alloc(0x40);
    e.mem.set_u32(table + 0x10, records);
    e.mem.set_u32(table + 0x18, 4);
    args![this, node, 0x77u32, 100i32].to_vec()
}

fn prepare_the_raw_dump_prints_every_command_with_its_indent(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let _ = record_printf(e);
    let tags = (
        tag(e, b'T', "ta"),
        tag(e, b'L', "lo"),
        tag(e, b'M', "mv"),
        tag(e, b'N', ""),
    );
    let moves = (tag(e, b'm', "mm"), tag(e, b'm', "mn"));
    let (split, plain, back, close) = (
        tag(e, b'S', "sx"),
        tag(e, b'S', "sp"),
        tag(e, b'l', "le"),
        tag(e, b'E', "ee"),
    );
    let words = [
        tags.0,
        1,
        2,
        tags.1,
        3,
        4,
        split,
        tags.2,
        1.5f32.to_bits(),
        tags.3,
        moves.0,
        0xa000,
        0x8000_0010,
        moves.1,
        0xb000,
        0x20,
        plain,
        5,
        6,
        back,
        9,
        10,
        close,
        11,
        12,
    ];
    let (begin, end) = put_words(e, &words);
    let buffer = begin;
    let this = analyzer(e, 1);
    let records = e.mem.alloc(0x24);
    let heading = monitor_text(e, "Thread 3");
    e.mem.set_u32(records, heading);
    e.mem.set_u32(records + 0xc, 77);
    e.mem.set_u32(records + 0x18, 3);
    e.mem.set_u32(records + 0x1c, 0);
    e.mem.set_u32(records + 0x20, end - begin);
    let arrays = e.mem.u32(this);
    e.mem.set_u32(arrays, records);
    e.mem.set_u32(arrays + 4, 1);
    e.mem.set_u32(this + 0xc, buffer);
    e.mem.set_u32(this + 0x18, 4);
    e.mem.set_u32(this + 0x1c, 2);
    let stream = e.mem.alloc(8);
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x14);
    args![this, stream].to_vec()
}

fn prepare_the_raw_dump_ends_at_an_unknown_tag_and_still_frees_its_indent(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let _ = record_printf(e);
    let (open, unknown) = (tag(e, b'T', "a"), tag(e, b'Z', ""));
    let (begin, end) = put_words(e, &[open, 1, 2, unknown, open, 3, 4]);
    let this = analyzer(e, 1);
    let records = e.mem.alloc(0x24 * 2);
    let heading = monitor_text(e, "h");
    for record in [records, records + 0x24] {
        e.mem.set_u32(record, heading);
        e.mem.set_u32(record + 0x20, end - begin);
    }
    let arrays = e.mem.u32(this);
    e.mem.set_u32(arrays, records);
    e.mem.set_u32(arrays + 4, 2);
    e.mem.set_u32(this + 0xc, begin);
    let stream = e.mem.alloc(8);
    args![this, stream].to_vec()
}

fn prepare_wrap_class_adds_every_declared_member_with_its_handle(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    let (hk_class, _members, world, _maps) = wrap_doubles(e);
    let _ = e.mem.u32(world + 8);
    args![world, hk_class].to_vec()
}

fn prepare_wrap_class_wraps_a_missing_parent_and_reuses_a_known_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    dict_fresh(e);
    let (hk_class, _, world, maps) = wrap_doubles(e);
    let tracker = e.mem.u32(world + 8);
    let parent_class = e.mem.alloc(0x10);
    e.register_double(HK_CLASS_GET_PARENT, move |_, a| {
        dict_ret(if a[0] == hk_class { parent_class } else { 0 })
    });
    let names = Rc::new(RefCell::new(HashMap::new()));
    e.register_double(HK_CLASS_GET_NAME, move |e, a| {
        let mut names = names.borrow_mut();
        let pointer = *names.entry(a[0]).or_insert_with(|| {
            let label = if a[0] == parent_class {
                "Base"
            } else {
                "Wrapped"
            };
            text(e, label)
        });
        dict_ret(pointer)
    });
    e.register_double(HK_CLASS_GET_NUM_DECLARED_MEMBERS, |_, _| dict_ret(0));
    if stage == 0 {
        return args![world, hk_class].to_vec();
    }

    let _ = e.call(0x00dc_8270, &args![world, hk_class]).u32();
    let _ = map_value(&maps, tracker, "Base").expect("the parent was wrapped");

    args![world, hk_class].to_vec()
}

fn prepare_a_timer_begin_and_end_add_the_elapsed_ticks_to_a_child_of_the_root(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let (open, close) = (tag(e, b'T', "Physics"), tag(e, b'E', "Physics"));
    let command = timer_command(e, (0, 1), 2, (1.0, 1.0));
    let (begin, end) = put_words(e, &[open, 1000, 2000, close, 1500, 2600]);
    let heading = monitor_text(e, "Frame 0");
    args![begin, end, command, heading, 0u32].to_vec()
}

fn prepare_copy_class_from_world_answers_a_class_the_world_has(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    e.register_double(SLOT_A, |_, _| dict_ret(0xe1));
    let (world, _) = world_with_slots(e, &[(0x24, SLOT_A)]);
    let source = object_with(e, 8, &[]);
    let name = text(e, "Src");
    args![world, name, source].to_vec()
}

fn prepare_copy_class_from_world_stops_when_the_world_has_the_parent_named_class(
    e: &mut Engine,
) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    data_class_doubles(e, true);
    let mut asked = 0;
    e.register_double(SLOT_A, move |_, _| {
        asked += 1;
        dict_ret(if asked == 1 { 0 } else { 0xf00d })
    });
    e.register_double(SLOT_B, |_, _| dict_ret(0xbad));
    e.register_double(SLOT_C, |_, _| dict_ret(0x5eed));
    let (world, _) = world_with_slots(e, &[(0x24, SLOT_A), (0xc, SLOT_B)]);
    let source = object_with(e, 8, &[(0x24, SLOT_C)]);
    let name = text(e, "Src");
    args![world, name, source].to_vec()
}

fn prepare_copy_class_from_world_makes_the_class_and_adds_its_members(e: &mut Engine) -> Vec<u32> {
    dict_fresh(e);
    basics(e);
    string_maps(e);
    handle_doubles(e);
    data_class_doubles(e, false);
    let new_class = class_with_slots(e, 0, &[(0x20, SLOT_D)]);
    e.register_double(SLOT_D, |_, _| dict_ret(0xffff_ffff));
    let seen: Rc<RefCell<Vec<[u32; 3]>>> = Rc::default();
    let record = Rc::clone(&seen);
    e.register_double(SLOT_B, move |e, a| {
        let description = a[1];
        record.borrow_mut().push([
            e.mem.u32(description),
            e.mem.u32(description + 4),
            e.mem.u32(description + 8),
        ]);
        dict_ret(new_class)
    });
    e.register_double(SLOT_A, |_, _| dict_ret(0));
    e.register_double(SLOT_C, |_, _| dict_ret(0x5eed));
    let (world, _) = world_with_slots(e, &[(0x24, SLOT_A), (0xc, SLOT_B)]);
    let source = object_with(e, 8, &[(0x24, SLOT_C)]);
    let name = text(e, "Src");
    args![world, name, source].to_vec()
}

fn prepare_a_leaf_chunk_point_pushes_its_first_terminal(e: &mut Engine) -> Vec<u32> {
    let (this, _generator, _) = chunk_points_rig(e, 1000);
    let node = make_leaf(e, 0x42);
    let second = e.mem.alloc(0x60);
    let info = e.mem.alloc(0x60);
    let out = make_array(e, 4, 4);
    args![this, node, second, info, out].to_vec()
}

fn prepare_a_leaf_chunk_point_adds_the_embedded_size_of_its_terminal(e: &mut Engine) -> Vec<u32> {
    use std::cell::Cell;
    use std::rc::Rc;
    let (this, _generator, table) = chunk_points_rig(e, 1000);
    let embedder = make_object(e, 4, 0x0900_0030);
    e.mem.set_u32(table + 0x1c, embedder);
    let seen = Rc::new(Cell::new(0));
    let seen_in_double = Rc::clone(&seen);
    e.register_double(0x0900_0030, move |e, a| {
        seen_in_double.set(e.mem.u32(a[1]));
        word(3)
    });
    let node = make_leaf(e, 0x42);
    let second = e.mem.alloc(0x60);
    e.mem.set_u32(second + 0x34, 0x99);
    let info = e.mem.alloc(0x60);
    let out = make_array(e, 4, 4);
    args![this, node, second, info, out].to_vec()
}

fn prepare_an_inner_chunk_point_merges_the_lists_of_its_children(e: &mut Engine) -> Vec<u32> {
    let (this, _generator, _table) = chunk_points_rig(e, 1000);
    let (node, _later, _earlier, second, info, _) = chunk_inner_node(e);
    let out = make_array(e, 4, 4);
    args![this, node, second, info, out].to_vec()
}

fn prepare_an_inner_chunk_point_turns_children_into_jumps_until_it_fits(
    e: &mut Engine,
) -> Vec<u32> {
    let (this, _generator, _table) = chunk_points_rig(e, 15);
    let (node, _later, _earlier, second, info, _) = chunk_inner_node(e);
    let out = make_array(e, 4, 4);
    e.mem.set_u32(out + 4, 3);
    args![this, node, second, info, out].to_vec()
}

fn prepare_the_texture_has_the_strip_the_red_tick_and_the_green_frame_ticks(
    e: &mut Engine,
) -> Vec<u32> {
    monitor_engine(e);
    let scene = texture_scene(e);
    let (image_out, height_out, limit_out) = (e.mem.alloc(4), e.mem.alloc(4), e.mem.alloc(4));
    let router = router_of(e);
    let _ = e.mem.u32(router + 0x10);
    args![
        scene.trees,
        scene.layout,
        scene.analyzer,
        image_out,
        height_out,
        limit_out
    ]
    .to_vec()
}

fn prepare_the_texture_of_no_threads_is_not_made(e: &mut Engine) -> Vec<u32> {
    monitor_engine(e);
    let trees = e.mem.alloc(12);
    let (image_out, height_out) = (e.mem.alloc(4), e.mem.alloc(4));
    e.mem.set_u32(image_out, 0x77);
    args![trees, 0u32, 0u32, image_out, height_out, 0u32].to_vec()
}

#[test]
fn dictionary_append_byte() {
    Diff::new(entry!(0x00e0_6780, data_objects::append_byte(Ptr, u8)))
        .goes_by_address(DICTIONARY_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_pushing_a_byte_resizes_when_the_buffer_is_full(e, 0),
            1 => prepare_pushing_a_byte_resizes_when_the_buffer_is_full(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn dictionary_hkp_mopp_code_generator_pad() {
    Diff::new(entry!(
        0x00e0_6a60,
        data_objects::hkp_mopp_code_generator_pad(Ptr, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_pad_appends_cd_bytes_only_for_a_positive_count(e, 0),
        1 => prepare_pad_appends_cd_bytes_only_for_a_positive_count(e, 1),
        2 => prepare_pad_appends_cd_bytes_only_for_a_positive_count(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_code_generator_add_command8() {
    Diff::new(entry!(
        0x00e0_67b0,
        data_objects::hkp_mopp_code_generator_add_command8(Ptr, u8, u8)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_commands_write_the_value_bytes_then_the_command(e, 0))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_code_generator_add_command16() {
    Diff::new(entry!(
        0x00e0_6800,
        data_objects::hkp_mopp_code_generator_add_command16(Ptr, u8, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_commands_write_the_value_bytes_then_the_command(e, 1))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_add_rescale() {
    Diff::new(entry!(
        0x00e0_6cb0,
        data_objects::hkp_mopp_default_assembler_add_rescale(Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_rescale_writes_the_four_bytes_in_reverse(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_code_generator_add_param24() {
    Diff::new(entry!(
        0x00e0_6920,
        data_objects::hkp_mopp_code_generator_add_param24(Ptr, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_commands_write_the_value_bytes_then_the_command(e, 3))
    .run()
    .assert_same();
}

#[test]
fn dictionary_draw_number() {
    Diff::new(entry!(
        0x00e0_c210,
        data_objects::draw_number(u32, i32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_c1c0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_draw_number_draws_four_digits_seven_pixels_apart(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_code_generator_add_command24() {
    Diff::new(entry!(
        0x00e0_6880,
        data_objects::hkp_mopp_code_generator_add_command24(Ptr, u8, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_commands_write_the_value_bytes_then_the_command(e, 2))
    .run()
    .assert_same();
}

#[test]
fn dictionary_emit_command() {
    Diff::new(entry!(
        0x00e0_69a0,
        data_objects::emit_command(Ptr, u8, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_commands_write_the_value_bytes_then_the_command(e, 4))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_object_dict_assign_ov3() {
    Diff::new(entry!(
        0x00dc_9880,
        data_objects::hk_data_object_dict_assign_ov3(Ptr<HkDataObjectDict>, u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_88c0, 0x00dc_9710])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_assign_ov3_stores_a_copy_of_the_text(e, 0),
        1 => prepare_assign_ov3_stores_a_copy_of_the_text(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_add_data_offset() {
    Diff::new(entry!(0x00e0_6c40, data_objects::hkp_mopp_default_assembler_add_data_offset(Ptr, i32, i32) -> u32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_6800])

       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_the_data_offset_command_writes_two_values_and_returns_five(e))
       .run().assert_same();
}

#[test]
fn dictionary_find_running_node() {
    Diff::new(entry!(0x00e0_cc40, data_objects::find_running_node(u32, u32, f64, u32) -> u32))
        .goes_by_address(DICTIONARY_CALLS)
        .translation_calls_plainly(&[0x00e1_0820])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_running_node_search_starts_at_the_candidate_and_goes_down(e, 0),
            1 => prepare_the_running_node_search_starts_at_the_candidate_and_goes_down(e, 1),
            2 => prepare_the_running_node_search_starts_at_the_candidate_and_goes_down(e, 2),
            3 => prepare_the_running_node_search_starts_at_the_candidate_and_goes_down(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn dictionary_scale_node_value() {
    Diff::new(entry!(
        0x00e0_c700,
        data_objects::scale_node_value(Ptr, u32, f32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_scaler_multiplies_one_value_of_every_node_and_clears_its_count(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_struct_array_object_has_member() {
    Diff::new(entry!(0x00dc_b120, data_objects::struct_array_object_has_member(u32, u32) -> bool))
        .goes_by_address(DICTIONARY_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_view_has_member_compares_the_interned_name_with_the_records(e, 0),
            1 => prepare_view_has_member_compares_the_interned_name_with_the_records(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn dictionary_draw_glyph() {
    Diff::new(entry!(0x00e0_c1c0, data_objects::draw_glyph(u32, u32, u32)))
        .goes_by_address(DICTIONARY_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_glyph_drawer_sets_the_pixels_whose_row_word_has_a_top_nibble(e))
        .run()
        .assert_same();
}

#[test]
fn dictionary_hk_data_object_dict_assign_ov6() {
    Diff::new(entry!(
        0x00dc_9950,
        data_objects::hk_data_object_dict_assign_ov6(Ptr<HkDataObjectDict>, u32, u32, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_88c0, 0x00dc_9710])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_assign_ov6_stores_a_copy_of_the_floats(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_object_dict_assign_ov7() {
    Diff::new(entry!(
        0x00dc_99c0,
        data_objects::hk_data_object_dict_assign_ov7(Ptr<HkDataObjectDict>, u32, u64)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_88c0, 0x00dc_9710])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 0),
        1 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 1),
        2 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 2),
        3 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 3),
        4 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 4),
        5 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 5),
        6 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 6),
        7 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 7),
        8 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 8),
        9 => prepare_assign_ov7_stores_by_the_type_of_the_member(e, 9),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_assembler_node_info_construct() {
    Diff::new(entry!(0x00e0_95d0, data_objects::hkp_mopp_assembler_node_info_construct(Ptr, Ptr, Ptr, Ptr) -> Ptr))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_66f0, 0x00e0_94a0, 0x00e0_9540])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_the_node_info_copies_the_source_and_derives_the_rest(e))
       .run().assert_same();
}

#[test]
fn dictionary_hk_data_class_dict_is_super_class() {
    Diff::new(entry!(
        0x00dc_ac80,
        data_objects::hk_data_class_dict_is_super_class(Ptr<HkDataClassDict>, u32, u32) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_super_class_checks_the_names_up_the_chain_of_the_other_class(e, 0),
        1 => prepare_super_class_checks_the_names_up_the_chain_of_the_other_class(e, 1),
        2 => prepare_super_class_checks_the_names_up_the_chain_of_the_other_class(e, 2),
        3 => prepare_super_class_checks_the_names_up_the_chain_of_the_other_class(e, 3),
        4 => prepare_mesh_answers_its_result_pointer(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_struct_array_implementation_find_or_add() {
    Diff::new(
        entry!(0x00dc_b5d0, data_objects::struct_array_implementation_find_or_add(u32, u32) -> i32),
    )
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_7de0, 0x00dc_9c20, 0x00dc_b550])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_struct_array_find_or_add_finds_an_existing_record(e),
        1 => prepare_struct_array_find_or_add_adds_a_missing_record(e, 0),
        2 => prepare_struct_array_find_or_add_adds_a_missing_record(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_object_tracker_track_class() {
    Diff::new(entry!(
        0x00dc_a820,
        data_objects::object_tracker_track_class(u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_track_class_enters_a_new_class_and_its_derived_entry(e, 0),
        1 => prepare_track_class_enters_a_new_class_and_its_derived_entry(e, 1),
        2 => prepare_track_class_of_a_root_class_only_enters_the_name(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_struct_array_implementation_add_member() {
    Diff::new(
        entry!(0x00dc_b550, data_objects::struct_array_implementation_add_member(u32, u32) -> i32),
    )
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_7de0, 0x00dc_9c20])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_struct_array_add_member_adds_the_record_of_the_class_member_and_sizes_it(e)
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_initialize_reference_tracker() {
    Diff::new(entry!(
        0x00dc_7fd0,
        data_objects::initialize_reference_tracker(Ptr<ObjectTracker>) -> Ptr<ObjectTracker>
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_tracker_constructor_makes_its_maps_and_clears_the_contents(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_new_array() {
    Diff::new(entry!(
        0x00dc_8210,
        data_objects::hk_data_world_dict_new_array(Ptr<HkDataWorldDict>, u32, u32) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_7de0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_new_array_sizes_the_array_and_stores_it_under_the_member_index(e),
        1 => prepare_new_array_with_the_tuple_flag_gives_a_zero_size(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_copy_jump_command_info() {
    Diff::new(entry!(
        0x00e0_8320,
        data_objects::copy_jump_command_info(Ptr, Ptr, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_jump_records_are_copied_with_the_offset_added(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_assembler_node_info_calc_max_extents_significant_bits() {
    Diff::new(entry!(
        0x00e0_9540,
        data_objects::hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_significant_bits_come_from_the_widest_extent(e, 0),
        1 => prepare_the_significant_bits_come_from_the_widest_extent(e, 1),
        2 => prepare_the_significant_bits_come_from_the_widest_extent(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_find_max_timer_name_indent() {
    Diff::new(entry!(0x00e0_c860, data_objects::hk_monitor_stream_analyzer_find_max_timer_name_indent(Ptr, u32, u32, u8) -> i32))
       .goes_by_address(DICTIONARY_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_longest_name_indent_looks_at_every_open_node(e, 0),
1=>prepare_the_longest_name_indent_looks_at_every_open_node(e, 1),
2=>prepare_the_longest_name_indent_looks_at_every_open_node(e, 2),
3=>prepare_the_longest_name_indent_looks_at_every_open_node(e, 3),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_write_statistics_details_to_tga() {
    Diff::new(entry!(
        0x00e0_e470,
        data_objects::hk_monitor_stream_analyzer_write_statistics_details_to_tga(
            Ptr, u32, Ptr, u32, u32
        )
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[
        0x00e0_c150,
        0x00e0_c1c0,
        0x00e0_c210,
        0x00e0_cc40,
        0x00e0_cec0,
        0x00e0_daf0,
        0x00e0_dd30,
        0x00e0_e0c0,
        0x00e1_0820,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_tga_gets_the_header_the_pixels_and_the_image_is_freed(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_assembler_node_info_update_offset_and_spread() {
    Diff::new(entry!(
        0x00e0_66f0,
        data_objects::hkp_mopp_assembler_node_info_update_offset_and_spread(Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_offset_and_spread_copies_the_widths_and_spreads(e, 0),
        1 => prepare_update_offset_and_spread_copies_the_widths_and_spreads(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_snap_extents() {
    Diff::new(entry!(0x00e0_6730, data_objects::snap_extents(Ptr)))
        .goes_by_address(DICTIONARY_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_extents_are_snapped_down_and_up_to_the_shift(e, 0),
            1 => prepare_extents_are_snapped_down_and_up_to_the_shift(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn dictionary_indenter_indenter() {
    Diff::new(entry!(0x00e1_08b0, data_objects::indenter_indenter(Ptr) -> Ptr))
        .goes_by_address(DICTIONARY_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_indenter_starts_as_an_empty_string_with_room_for_64_characters(e))
        .run()
        .assert_same();
}

#[test]
fn dictionary_hk_serialize_multi_map_remove_key() {
    Diff::new(entry!(
        0x00dc_9030,
        data_objects::hk_serialize_multi_map_remove_key(u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_multi_map_remove_key_puts_the_whole_chain_on_the_free_list(e),
        1 => prepare_multi_map_remove_key_of_an_empty_chain_changes_no_entries(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_add_class_member() {
    Diff::new(entry!(
        0x00dc_7d20,
        data_objects::hk_data_world_dict_add_class_member(
            Ptr<HkDataWorldDict>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_8d70, 0x00dc_9470])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_class_member_adds_a_missing_member_with_a_class_handle(e),
        1 => prepare_add_class_member_first_removes_an_existing_member(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_class_dict_get_member_index_by_name() {
    Diff::new(entry!(
        0x00dc_ada0,
        data_objects::hk_data_class_dict_get_member_index_by_name(Ptr<HkDataClassDict>, u32) -> i32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_member_index_counts_the_ancestors_members_first(e, 0),
        1 => prepare_member_index_counts_the_ancestors_members_first(e, 1),
        2 => prepare_member_index_counts_the_ancestors_members_first(e, 2),
        3 => prepare_member_index_counts_the_ancestors_members_first(e, 3),
        4 => prepare_member_index_counts_the_ancestors_members_first(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_class_dict_get_declared_member_info() {
    Diff::new(entry!(
        0x00dc_ac20,
        data_objects::hk_data_class_dict_get_declared_member_info(Ptr<HkDataClassDict>, i32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_declared_member_info_describes_the_member_and_its_class(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_struct_array_implementation_remove_member() {
    Diff::new(entry!(
        0x00dc_8ea0,
        data_objects::struct_array_implementation_remove_member(u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_struct_array_remove_member_drops_the_record_and_its_array(e, 0),
        1 => prepare_struct_array_remove_member_drops_the_record_and_its_array(e, 1),
        2 => prepare_struct_array_remove_member_drops_the_record_and_its_array(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_add_tree_values() {
    Diff::new(entry!(0x00e0_d880, data_objects::add_tree_values(u32, u32)))
        .goes_by_address(DICTIONARY_CALLS)
        .translation_calls_plainly(&[0x00e0_cb80, 0x00e0_d000])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_adding_trees_sums_the_values_and_makes_missing_children(e))
        .run()
        .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_get_scale_info() {
    Diff::new(entry!(
        0x00e0_7b90,
        data_objects::hkp_mopp_default_assembler_get_scale_info(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_scale_info_is_the_node_origin_and_the_scale_of_the_widest_extent(e, 0),
        1 => prepare_the_scale_info_is_the_node_origin_and_the_scale_of_the_widest_extent(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_find_running_child() {
    Diff::new(entry!(0x00e1_0820, data_objects::find_running_child(u32, f64, u32) -> u32))
        .goes_by_address(DICTIONARY_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 0),
            1 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 1),
            2 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 2),
            3 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 3),
            4 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 4),
            5 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 5),
            6 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 6),
            7 => prepare_the_running_child_is_found_by_bisection_and_then_a_scan(e, 7),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn dictionary_object_tracker_get_tracked_struct_arrays() {
    Diff::new(entry!(
        0x00dc_9180,
        data_objects::object_tracker_get_tracked_struct_arrays(u32, u32, u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tracked_struct_arrays_include_the_derived_classes_on_request(e, 0),
        1 => prepare_tracked_struct_arrays_include_the_derived_classes_on_request(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_union_clear_array() {
    Diff::new(entry!(
        0x00dc_88c0,
        data_objects::union_clear_array(u32, u32, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clear_array_releases_the_first_value_of_tuple_and_array_types(e, 0),
        1 => prepare_clear_array_releases_the_first_value_of_tuple_and_array_types(e, 1),
        2 => prepare_clear_array_releases_the_first_value_of_tuple_and_array_types(e, 2),
        3 => prepare_clear_array_frees_vector_values_with_their_size(e, 0),
        4 => prepare_clear_array_frees_vector_values_with_their_size(e, 1),
        5 => prepare_clear_array_frees_vector_values_with_their_size(e, 2),
        6 => prepare_clear_array_releases_objects_and_frees_strings(e, 0),
        7 => prepare_clear_array_releases_objects_and_frees_strings(e, 1),
        8 => prepare_clear_array_releases_objects_and_frees_strings(e, 2),
        9 => prepare_clear_array_releases_objects_and_frees_strings(e, 3),
        10 => prepare_clear_array_releases_objects_and_frees_strings(e, 4),
        11 => prepare_clear_array_releases_objects_and_frees_strings(e, 5),
        12 => prepare_clear_array_releases_objects_and_frees_strings(e, 6),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_destroy_class_storage() {
    Diff::new(entry!(
        0x00dc_bfc0,
        data_objects::destroy_class_storage(u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_b990])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_class_destructor_body_frees_the_arrays_and_releases_parent_and_name(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_new_object() {
    Diff::new(entry!(
        0x00dc_7c40,
        data_objects::hk_data_world_dict_new_object(Ptr<HkDataWorldDict>, u32) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_new_object_makes_an_object_of_the_class_and_tracks_it(e, 0),
        1 => prepare_new_object_makes_an_object_of_the_class_and_tracks_it(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_destroy_struct_array() {
    Diff::new(entry!(0x00dc_b890, data_objects::destroy_struct_array(u32)))
        .goes_by_address(DICTIONARY_CALLS)
        .translation_calls_plainly(&[0x00dc_b4b0])
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_struct_array_destructor_body_unregisters_and_frees(e))
        .run()
        .assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_node_set_timers() {
    Diff::new(entry!(
        0x00e0_c5e0,
        data_objects::hk_monitor_stream_analyzer_node_set_timers(Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_timers_adds_the_elapsed_ticks_to_the_chosen_values(e, 0),
        1 => prepare_set_timers_adds_the_elapsed_ticks_to_the_chosen_values(e, 1),
        2 => prepare_set_timers_adds_the_elapsed_ticks_to_the_chosen_values(e, 2),
        3 => prepare_set_timers_ignores_indexes_above_seven(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_object_tracker_intern_class_name_handle() {
    Diff::new(entry!(0x00dc_8d70, data_objects::object_tracker_intern_class_name_handle(u32, u32, u32) -> u32))
       .goes_by_address(DICTIONARY_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_intern_class_name_handle_makes_one_record_per_name(e, 0),
1=>prepare_intern_class_name_handle_makes_one_record_per_name(e, 1),
2=>prepare_intern_class_name_handle_of_no_name_is_the_default_handle(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_release_class_handles() {
    Diff::new(entry!(
        0x00dc_b990,
        data_objects::release_class_handles(u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_class_clear_releases_the_handles_and_the_pointer_blocks(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_calc_term_cut() {
    Diff::new(entry!(
        0x00e0_7400,
        data_objects::hkp_mopp_default_assembler_calc_term_cut(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_a_term_cut_widens_the_extents_by_the_scaled_width(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_struct_array_implementation_construct() {
    Diff::new(
        entry!(0x00dc_aeb0, data_objects::struct_array_implementation_construct(u32, u32) -> u32),
    )
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_7de0, 0x00dc_9c20])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_struct_array_constructor_adds_a_record_for_each_class_member(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_struct_array_implementation_add_member_impl() {
    Diff::new(entry!(0x00dc_9c20, data_objects::struct_array_implementation_add_member_impl(u32, u32) -> i32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00dc_7de0])

       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_struct_array_add_member_makes_the_members_array(e, 0),
1=>prepare_struct_array_add_member_makes_the_members_array(e, 1),
2=>prepare_struct_array_add_member_without_a_type_adds_nothing(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_array_of_tuples_implementation_set_array() {
    Diff::new(entry!(
        0x00dc_8a80,
        data_objects::array_of_tuples_implementation_set_array(
            Ptr<ArrayOfTuplesImplementation>,
            i32,
            u32,
        )
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tuples_set_array_copies_ints_and_reals_through_the_view(e, 0),
        1 => prepare_tuples_set_array_copies_ints_and_reals_through_the_view(e, 1),
        2 => prepare_tuples_set_array_copies_ints_and_reals_through_the_view(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_class_dict_get_member_info() {
    Diff::new(entry!(
        0x00dc_ae30,
        data_objects::hk_data_class_dict_get_member_info(Ptr<HkDataClassDict>, i32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_member_info_counts_the_ancestors_members_first(e, 0),
        1 => prepare_member_info_counts_the_ancestors_members_first(e, 1),
        2 => prepare_member_info_counts_the_ancestors_members_first(e, 2),
        3 => prepare_member_info_counts_the_ancestors_members_first(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_add_cut() {
    Diff::new(entry!(
        0x00e0_7550,
        data_objects::hkp_mopp_default_assembler_add_cut(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_6920])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_a_cut_writes_the_flagged_lanes(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_merge_child_values() {
    Diff::new(entry!(
        0x00e0_d180,
        data_objects::merge_child_values(u32, u32, i32, u32, f32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_c690, 0x00e0_d000])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_merging_children_creates_the_missing_ones_and_blends_one_value(e, 0),
        1 => prepare_merging_children_creates_the_missing_ones_and_blends_one_value(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_requantize_words() {
    Diff::new(entry!(
        0x00e0_7070,
        data_objects::requantize_words(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_requantising_copies_the_words_when_there_is_no_room(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_append_thread_frame() {
    Diff::new(
        entry!(0x00e0_ce00, data_objects::append_thread_frame(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
    )
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_recorded_frame_is_copied_into_the_buffer_and_the_thread_array(e, 0),
        1 => prepare_a_recorded_frame_is_copied_into_the_buffer_and_the_thread_array(e, 1),
        2 => prepare_append_thread_frame_answers_its_result_pointer(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_remove_class_member() {
    Diff::new(entry!(
        0x00dc_7600,
        data_objects::hk_data_world_dict_remove_class_member(Ptr<HkDataWorldDict>, u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[
        0x00dc_88c0,
        0x00dc_8ea0,
        0x00dc_90f0,
        0x00dc_9180,
        0x00dc_92d0,
        0x00dc_9470,
    ])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_remove_class_member_removes_from_objects_arrays_and_the_class(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_object_dict_remove_member() {
    Diff::new(entry!(
        0x00dc_90f0,
        data_objects::hk_data_object_dict_remove_member(Ptr<HkDataObjectDict>, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_88c0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_object_remove_member_moves_the_last_record_into_the_gap(e, 0),
        1 => prepare_object_remove_member_moves_the_last_record_into_the_gap(e, 1),
        2 => prepare_object_remove_member_moves_the_last_record_into_the_gap(e, 2),
        3 => prepare_object_remove_member_of_the_last_record_moves_nothing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_add_terminals() {
    Diff::new(entry!(0x00e0_6e00, data_objects::hkp_mopp_default_assembler_add_terminals(Ptr, Ptr, Ptr, Ptr) -> i32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_67b0, 0x00e0_6800, 0x00e0_6880, 0x00e0_69a0, 0x00e0_6bc0])

       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_terminals_with_both_words_set_get_their_own_command(e))
       .run().assert_same();
}

#[test]
fn dictionary_hk_data_object_dict_write_access() {
    Diff::new(entry!(
        0x00dc_9710,
        data_objects::hk_data_object_dict_write_access(Ptr<HkDataObjectDict>, u32, u32, u32) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_88c0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_write_access_answers_no_info_for_an_unknown_member(e),
        1 => prepare_write_access_clears_an_existing_value_and_appends_a_missing_record(e, 0),
        2 => prepare_write_access_clears_an_existing_value_and_appends_a_missing_record(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_get_node_sampled_at_tick() {
    Diff::new(entry!(0x00e0_da00, data_objects::get_node_sampled_at_tick(u32, u32, u32, Ptr, u32, f32, f32) -> u32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_cc40, 0x00e0_cec0, 0x00e1_0820])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_sampled_node_is_the_array_word_for_the_sample(e, 0),
1=>prepare_the_sampled_node_is_the_array_word_for_the_sample(e, 1),
2=>prepare_the_sampled_node_is_the_array_word_for_the_sample(e, 2),
3=>prepare_the_sampled_node_is_the_array_word_for_the_sample(e, 3),
4=>prepare_the_sampled_node_is_the_array_word_for_the_sample(e, 4),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_hk_data_object_dict_assign_ov8() {
    Diff::new(entry!(
        0x00dc_bd40,
        data_objects::hk_data_object_dict_assign_ov8(Ptr<HkDataObjectDict>, u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_7de0, 0x00dc_88c0, 0x00dc_9710, 0x00dc_ba40])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_assign_ov8_copies_an_object_value_and_takes_a_reference(e),
        1 => prepare_assign_ov8_copies_both_words_of_a_plain_value(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_write_tga() {
    Diff::new(entry!(0x00e0_f5e0, data_objects::write_tga(Ptr, u32, u32)))
        .goes_by_address(DICTIONARY_CALLS)
        .translation_calls_plainly(&[
            0x00e0_c150,
            0x00e0_c1c0,
            0x00e0_c210,
            0x00e0_c5e0,
            0x00e0_cc40,
            0x00e0_cec0,
            0x00e0_d000,
            0x00e0_d0a0,
            0x00e0_d100,
            0x00e0_daf0,
            0x00e0_dd30,
            0x00e0_e0c0,
            0x00e0_e470,
            0x00e0_e630,
            0x00e0_ee00,
            0x00e1_0820,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| {
            prepare_the_tga_dump_builds_the_trees_writes_the_image_and_destroys_the_trees(e)
        })
        .run()
        .assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_write_statistics() {
    Diff::new(entry!(
        0x00e1_0630,
        data_objects::hk_monitor_stream_analyzer_write_statistics(Ptr, u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[
        0x00e0_c5e0,
        0x00e0_d000,
        0x00e0_d0a0,
        0x00e0_d100,
        0x00e0_e630,
        0x00e0_ee00,
        0x00e0_fec0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_write_statistics_prints_the_version_and_destroys_one_tree_per_thread(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_output_stats_for_frame() {
    Diff::new(entry!(
        0x00e0_cec0,
        data_objects::output_stats_for_frame(u32, u32, u32, f32, f32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_cc40, 0x00e1_0820])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_frame_sampling_pads_with_zeros_and_then_looks_up_the_running_nodes(e),
        1 => prepare_frame_sampling_with_a_small_count_stops_early(e, 0),
        2 => prepare_frame_sampling_with_a_small_count_stops_early(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_class_dict_remove_member() {
    Diff::new(entry!(
        0x00dc_9470,
        data_objects::hk_data_class_dict_remove_member(Ptr<HkDataClassDict>, u32) -> bool
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_class_remove_member_releases_the_handle_and_closes_the_gap(e, 0),
        1 => prepare_class_remove_member_releases_the_handle_and_closes_the_gap(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_assemble_non_terminal_command() {
    Diff::new(entry!(0x00e0_7ca0, data_objects::hkp_mopp_default_assembler_assemble_non_terminal_command(Ptr, Ptr, Ptr, Ptr, Ptr) -> i32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_6920, 0x00e0_6b20, 0x00e0_6cb0, 0x00e0_6d70, 0x00e0_6db0, 0x00e0_6f20, 0x00e0_7550, 0x00e0_7680, 0x00e0_7880])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_non_terminal_command_writes_the_split_and_records_the_end(e),
1=>prepare_a_non_terminal_command_adds_the_property_change_and_the_rescale(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames() {
    Diff::new(entry!(0x00e0_ee00, data_objects::hk_monitor_stream_analyzer_make_statistics_tree_for_multiple_frames(Ptr, u32, u32) -> u32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_c5e0, 0x00e0_d000, 0x00e0_d100, 0x00e0_e630])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_tree_of_all_the_frames_of_a_thread_has_one_child_per_frame_record(e, 0),
1=>prepare_the_tree_of_all_the_frames_of_a_thread_has_one_child_per_frame_record(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_hk_build_size_per_name() {
    Diff::new(entry!(
        0x00e0_f880,
        data_objects::hk_build_size_per_name(Ptr, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_d000])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_size_per_name_entry_sums_a_name_and_lists_its_children_and_parent(e, 0),
        1 => prepare_the_size_per_name_entry_sums_a_name_and_lists_its_children_and_parent(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_calc_terminal_ids_for_chunks() {
    Diff::new(entry!(0x00e0_8240, data_objects::hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(Ptr, Ptr, u32, u32) -> u32))
       .goes_by_address(DICTIONARY_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_terminal_ids_of_a_leaf_are_recorded_with_the_chunk(e),
1=>prepare_terminal_ids_of_an_inner_node_thread_the_counter_through_its_children(e),
2=>prepare_terminal_ids_of_a_chunk_node_use_its_own_chunk_and_return_the_input(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_show_combined_thread_summary_for_single_frame() {
    Diff::new(entry!(
        0x00e0_d640,
        data_objects::hk_monitor_stream_analyzer_show_combined_thread_summary_for_single_frame(
            u32, i32, i32, u32, u32
        )
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_c860, 0x00e0_d2c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_heading_lists_the_thread_and_spu_columns_and_the_averages(e),
        1 => prepare_the_heading_uses_tabs_when_asked_and_has_no_columns_for_one_thread(e, 0),
        2 => prepare_the_heading_uses_tabs_when_asked_and_has_no_columns_for_one_thread(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_serialize_multi_map_remove_by_index() {
    Diff::new(entry!(0x00dc_b4b0, data_objects::hk_serialize_multi_map_remove_by_index(u32, u32, i32) -> i32))
       .goes_by_address(DICTIONARY_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_multi_map_remove_by_index_moves_the_successor_into_the_entry(e),
1=>prepare_multi_map_remove_by_index_of_the_last_entry_frees_the_head_when_far_away(e),
2=>prepare_multi_map_remove_by_index_of_head_or_second_entry(e, 0),
3=>prepare_multi_map_remove_by_index_of_head_or_second_entry(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_resolve_stream_strings() {
    Diff::new(entry!(
        0x00e0_c350,
        data_objects::resolve_stream_strings(u32, u32, u32, u8)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_stream_walker_turns_keys_into_strings_and_skips_each_commands_words(e),
        1 => prepare_the_stream_walker_stops_at_an_unknown_key_or_tag(e, 0),
        2 => prepare_the_stream_walker_stops_at_an_unknown_key_or_tag(e, 1),
        3 => prepare_the_stream_walker_byte_swaps_what_it_walks_when_asked_to(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_object_dict_read_access() {
    Diff::new(entry!(
        0x00dc_ba40,
        data_objects::hk_data_object_dict_read_access(Ptr<HkDataObjectDict>, u32, u32, u32) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_7de0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_read_access_of_an_unknown_member_is_empty(e),
        1 => prepare_read_access_finds_the_last_record_of_the_name(e),
        2 => prepare_read_access_makes_a_missing_object_member_null(e),
        3 => prepare_read_access_zeroes_a_missing_plain_member(e),
        4 => prepare_read_access_makes_an_array_for_an_array_member(e),
        5 => prepare_read_access_sizes_the_array_of_a_tuple_member_to_the_extra_word(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_write_rec() {
    Diff::new(entry!(
        0x00e0_c8e0,
        data_objects::hk_write_rec(u32, Ptr, u32, f32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_write_rec_prints_one_line_per_node_with_its_values(e),
        1 => prepare_write_rec_indents_by_depth_and_shows_the_scaled_count(e, 0),
        2 => prepare_write_rec_indents_by_depth_and_shows_the_scaled_count(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_object_tracker_find_tracked_objects_by_base() {
    Diff::new(entry!(
        0x00dc_92d0,
        data_objects::object_tracker_find_tracked_objects_by_base(u32, u32, u32, u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tracked_objects_include_the_elements_of_the_arrays_of_the_class(e, 0),
        1 => prepare_tracked_objects_include_the_elements_of_the_arrays_of_the_class(e, 1),
        2 => prepare_tracked_objects_include_the_elements_of_the_arrays_of_the_class(e, 2),
        3 => prepare_tracked_objects_include_the_elements_of_the_arrays_of_the_class(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_new_class() {
    Diff::new(entry!(
        0x00dc_80c0,
        data_objects::hk_data_world_dict_new_class(Ptr<HkDataWorldDict>, u32) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_8d70, 0x00dc_a820, 0x00dc_abb0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_new_class_makes_tracks_and_fills_the_class(e),
        1 => prepare_new_class_without_parent_or_members_only_tracks(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_rename_class_member() {
    Diff::new(entry!(
        0x00dc_73f0,
        data_objects::hk_data_world_dict_rename_class_member(Ptr<HkDataWorldDict>, u32, u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_9180, 0x00dc_92d0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_rename_class_member_renames_in_objects_arrays_and_the_class(e),
        1 => prepare_rename_class_member_without_a_match_writes_before_the_member_list(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_object_tracker_untrack_class() {
    Diff::new(entry!(
        0x00dc_bdd0,
        data_objects::object_tracker_untrack_class(u32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_9030, 0x00dc_a890, 0x00dc_b990])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_untrack_class_untracks_the_derived_classes_and_forgets_the_names(e),
        1 => prepare_untrack_class_destroys_the_objects_of_the_class(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_pre_calc_cut_positions() {
    Diff::new(entry!(
        0x00e0_7da0,
        data_objects::hkp_mopp_default_assembler_pre_calc_cut_positions(Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[
        0x00e0_66f0,
        0x00e0_6730,
        0x00e0_6f20,
        0x00e0_7070,
        0x00e0_7400,
        0x00e0_7880,
        0x00e0_94a0,
        0x00e0_9540,
        0x00e0_95d0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cut_positions_leave_a_written_node_alone(e),
        1 => prepare_cut_positions_of_a_leaf_snap_the_extents_and_widen_the_term_cut(e),
        2 => prepare_cut_positions_of_an_inner_node_merge_the_cuts_of_its_child(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_pre_calc_scale() {
    Diff::new(entry!(0x00e0_7160, data_objects::hkp_mopp_default_assembler_pre_calc_scale(Ptr, Ptr, Ptr, Ptr) -> i32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_66f0, 0x00e0_7070, 0x00e0_94a0, 0x00e0_9540, 0x00e0_95d0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_leaf_scale_marks_the_lanes_and_returns_at_least_the_shift(e),
1=>prepare_a_leaf_scale_follows_the_bits_of_the_best_extent(e, 0),
2=>prepare_a_leaf_scale_follows_the_bits_of_the_best_extent(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_assemble_sub_node_into_chunks() {
    Diff::new(entry!(
        0x00e0_8a60,
        data_objects::hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
            Ptr, Ptr, Ptr, Ptr, i32, Ptr
        )
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[
        0x00e0_66f0,
        0x00e0_6800,
        0x00e0_6920,
        0x00e0_6b20,
        0x00e0_6c40,
        0x00e0_6cb0,
        0x00e0_6d70,
        0x00e0_6db0,
        0x00e0_6f20,
        0x00e0_7550,
        0x00e0_7680,
        0x00e0_7880,
        0x00e0_7ca0,
        0x00e0_8380,
        0x00e0_8470,
        0x00e0_94a0,
        0x00e0_9540,
        0x00e0_95d0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_leaf_in_a_chunk_pushes_the_word_at_0x10_of_its_terminals(e),
        1 => prepare_an_inner_node_in_a_chunk_assembles_its_children_in_order(e),
        2 => prepare_a_chunk_node_is_assembled_into_a_generator_of_its_own(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_initialize_plane_set() {
    Diff::new(entry!(0x00e0_90c0, data_objects::initialize_plane_set(Ptr, Ptr, u32, u32) -> Ptr))
        .goes_by_address(DICTIONARY_CALLS)
        .translation_calls_plainly(&[0x00e0_7d60])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_constructor_lays_out_thirteen_normalized_planes(e))
        .run()
        .assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_show_combined_thread_summary_rec() {
    Diff::new(entry!(
        0x00e0_d2c0,
        data_objects::hk_monitor_stream_analyzer_show_combined_thread_summary_rec(
            u32, u32, i32, i32, i32, u32
        )
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_summary_line_has_the_name_the_values_and_the_thread_average(e),
        1 => prepare_a_summary_line_with_spus_adds_their_average_too(e),
        2 => prepare_marks_choose_the_characters_and_closed_nodes_are_not_entered(e, 0),
        3 => prepare_marks_choose_the_characters_and_closed_nodes_are_not_entered(e, 1),
        4 => prepare_depth_zero_prints_only_the_children(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_draw_statistics() {
    Diff::new(entry!(
        0x00e0_daf0,
        data_objects::draw_statistics(u32, u32, u32, u32, i32, u32, u32, i32, f32, f32, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_cc40, 0x00e0_cec0, 0x00e1_0820])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_strip_gets_the_colour_of_the_node_sampled_at_each_column(e),
        1 => prepare_a_strip_of_a_frame_without_timers_is_left_alone(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_assemblesub_node() {
    Diff::new(entry!(0x00e0_8040, data_objects::hkp_mopp_default_assembler_assemblesub_node(Ptr, Ptr, Ptr, Ptr) -> i32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_66f0, 0x00e0_6920, 0x00e0_6aa0, 0x00e0_6b20, 0x00e0_6cb0, 0x00e0_6d70, 0x00e0_6db0, 0x00e0_6f20, 0x00e0_7550, 0x00e0_7680, 0x00e0_7880, 0x00e0_7ca0, 0x00e0_94a0, 0x00e0_9540, 0x00e0_95d0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_written_node_costs_three_bytes_without_assembling(e),
1=>prepare_a_leaf_above_the_level_limit_is_assembled_when_allowed(e),
2=>prepare_a_big_leaf_below_the_level_limit_is_refused(e),
3=>prepare_a_node_on_a_chunk_level_is_assembled_from_a_fresh_copy(e),
4=>prepare_an_inner_node_assembles_both_children_and_then_its_own_split(e),
5=>prepare_an_inner_node_without_an_earlier_child_fails(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_release_reference_tracker() {
    Diff::new(entry!(
        0x00dc_7750,
        data_objects::release_reference_tracker(Ptr<ObjectTracker>)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_9030])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_tracker_teardown_reports_objects_still_referenced_from_outside(e),
        1 => prepare_tracker_teardown_releases_handles_and_frees_the_interned_names(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_print_statistics_by_type() {
    Diff::new(entry!(
        0x00e0_fc50,
        data_objects::print_statistics_by_type(u32, Ptr, f32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e0_bfe0, 0x00e0_d000, 0x00e0_f880, 0x00e1_0930])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_by_type_summary_prints_the_big_entries_and_frees_every_entry(e))
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_assemble() {
    Diff::new(entry!(
        0x00e0_8cc0,
        data_objects::hkp_mopp_default_assembler_assemble(Ptr, Ptr, u32, i32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[
        0x00e0_66f0,
        0x00e0_6730,
        0x00e0_6800,
        0x00e0_6920,
        0x00e0_6aa0,
        0x00e0_6b20,
        0x00e0_6c40,
        0x00e0_6cb0,
        0x00e0_6d70,
        0x00e0_6db0,
        0x00e0_6f20,
        0x00e0_7070,
        0x00e0_7160,
        0x00e0_7400,
        0x00e0_7550,
        0x00e0_7680,
        0x00e0_7880,
        0x00e0_7ca0,
        0x00e0_7da0,
        0x00e0_8040,
        0x00e0_8240,
        0x00e0_8380,
        0x00e0_8470,
        0x00e0_84f0,
        0x00e0_8a60,
        0x00e0_94a0,
        0x00e0_9540,
        0x00e0_95d0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_assemble_scales_the_tree_and_assembles_it_into_the_generator(e),
        1 => prepare_assemble_without_a_tree_only_asks_for_the_scale_info(e),
        2 => prepare_assemble_with_chunks_stores_the_generator_in_the_chunk_record(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_write_raw_statistics() {
    Diff::new(entry!(
        0x00e0_eef0,
        data_objects::hk_monitor_stream_analyzer_write_raw_statistics(Ptr, u32)
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00e1_08b0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_raw_dump_prints_every_command_with_its_indent(e),
        1 => prepare_the_raw_dump_ends_at_an_unknown_tag_and_still_frees_its_indent(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_wrap_class() {
    Diff::new(entry!(
        0x00dc_8270,
        data_objects::hk_data_world_dict_wrap_class(Ptr<HkDataWorldDict>, u32) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_8d70, 0x00dc_a820, 0x00dc_abb0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_wrap_class_adds_every_declared_member_with_its_handle(e),
        1 => prepare_wrap_class_wraps_a_missing_parent_and_reuses_a_known_one(e, 0),
        2 => prepare_wrap_class_wraps_a_missing_parent_and_reuses_a_known_one(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_make_statistics_tree_for_single_frame() {
    Diff::new(entry!(0x00e0_e630, data_objects::hk_monitor_stream_analyzer_make_statistics_tree_for_single_frame(u32, u32, u32, u32, u32) -> u32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_c5e0, 0x00e0_d000, 0x00e0_d100])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_a_timer_begin_and_end_add_the_elapsed_ticks_to_a_child_of_the_root(e))
       .run().assert_same();
}

#[test]
fn dictionary_hk_data_world_dict_copy_class_from_world() {
    Diff::new(entry!(
        0x00dc_85a0,
        data_objects::hk_data_world_dict_copy_class_from_world(
            Ptr<HkDataWorldDict>,
            u32,
            u32,
        ) -> u32
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[0x00dc_7d20, 0x00dc_8d70, 0x00dc_9470])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_copy_class_from_world_answers_a_class_the_world_has(e),
        1 => prepare_copy_class_from_world_stops_when_the_world_has_the_parent_named_class(e),
        2 => prepare_copy_class_from_world_makes_the_class_and_adds_its_members(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn dictionary_hkp_mopp_default_assembler_calc_chunk_points() {
    Diff::new(entry!(0x00e0_84f0, data_objects::hkp_mopp_default_assembler_calc_chunk_points(Ptr, Ptr, Ptr, Ptr, Ptr) -> i32))
       .goes_by_address(DICTIONARY_CALLS)
       .translation_calls_plainly(&[0x00e0_66f0, 0x00e0_6920, 0x00e0_6b20, 0x00e0_6cb0, 0x00e0_6d70, 0x00e0_6db0, 0x00e0_6f20, 0x00e0_7550, 0x00e0_7680, 0x00e0_7880, 0x00e0_7ca0, 0x00e0_94a0, 0x00e0_9540, 0x00e0_95d0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_leaf_chunk_point_pushes_its_first_terminal(e),
1=>prepare_a_leaf_chunk_point_adds_the_embedded_size_of_its_terminal(e),
2=>prepare_an_inner_chunk_point_merges_the_lists_of_its_children(e),
3=>prepare_an_inner_chunk_point_turns_children_into_jumps_until_it_fits(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn dictionary_hk_monitor_stream_analyzer_write_statistics_details_to_texture() {
    Diff::new(entry!(
        0x00e0_e0c0,
        data_objects::hk_monitor_stream_analyzer_write_statistics_details_to_texture(
            Ptr, u32, Ptr, u32, u32, u32
        )
    ))
    .goes_by_address(DICTIONARY_CALLS)
    .translation_calls_plainly(&[
        0x00e0_c1c0,
        0x00e0_c210,
        0x00e0_cc40,
        0x00e0_cec0,
        0x00e0_daf0,
        0x00e0_dd30,
        0x00e1_0820,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_texture_has_the_strip_the_red_tick_and_the_green_frame_ticks(e),
        1 => prepare_the_texture_of_no_threads_is_not_made(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
