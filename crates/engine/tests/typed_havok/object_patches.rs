use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::object_patches;
use object_patches::{
    Cloner, Copier, HkArrayBase, HkClassMember, HkDataArrayNative, HkDataObjectNative,
    HkDataWorldNative, HkMapBase,
};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ACCESSOR_AS_POINTER: u32 = 0x00d8_7210;
const ACCESSOR_CLASS_MEMBER: u32 = 0x00d8_7370;
const ACCESSOR_CONSTRUCT: u32 = 0x00d8_7180;
const ACCESSOR_GET_ADDRESS: u32 = 0x00d8_7200;
const ACCESSOR_INIT: u32 = 0x00d8_71a0;
const ACCESSOR_IS_OK: u32 = 0x00d8_71e0;
const ALLOCATE_DOUBLE: u32 = 0x0910_0001;
const ALLOCATE_SLOT: u32 = 0x0900_0001;
const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;
const ALLOCATOR_GROWTH: u32 = 0x0900_0100;
const ALLOCATOR_VTABLE: u32 = 0x0128_0000;
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const ARRAY_SWAP: u32 = 0x00d9_ec10;
const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;
const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;
const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;
const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;
const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;
const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;
const ARRAY_VALUE_GET_TYPE: u32 = 0x00db_ac40;
const ARRAY_VALUE_SET_INT: u32 = 0x00db_ada0;
const ARRAY_VALUE_SET_OBJECT: u32 = 0x00db_ad00;
const ARRAY_VALUE_SET_REAL: u32 = 0x00db_ad20;
const ARRAY_VALUE_SET_STRING: u32 = 0x00db_adc0;
const ARRAY_VALUE_SET_VEC: u32 = 0x00db_ad60;
const BLOCK_FREE: u32 = 0x0900_0008;
const BUFFER_FREE: u32 = 0x0900_0010;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CLASS_ACCESSOR_COPY: u32 = 0x00d8_73d0;
const CLASS_CHAIN_CONTAINS: u32 = 0x00d4_6d80;
const CLASS_COUNT_SLOT: u32 = 0x0900_0a24;
const CLASS_GET_FLAGS: u32 = 0x00d4_7280;
const CLASS_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;
const CLASS_MEMBER_SLOT: u32 = 0x0900_0a28;
const CLASS_NAME_FN: u32 = 0x0900_0300;
const CLASS_NAME_SLOT: u32 = 0x0900_0a08;
const CLASS_VERSION_FN: u32 = 0x0900_0304;
const CREATED_CLASS: u32 = 0x00c1_a550;
const CREATE_CLASS: u32 = 0x0900_0104;
const CRITICAL_SECTION_CONSTRUCT: u32 = 0x00cf_6da0;
const DATA_ARRAY_CONSTRUCT: u32 = 0x00db_ab50;
const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;
const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;
const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;
const DATA_ARRAY_GET_CLASS: u32 = 0x00db_ac20;
const DATA_ARRAY_GET_SIZE: u32 = 0x00db_ac00;
const DATA_ARRAY_GET_TYPE: u32 = 0x00db_ac10;
const DATA_ARRAY_SET_SIZE: u32 = 0x00db_abe0;
const DATA_ARRAY_SWIZZLE_OBJECT_MEMBER: u32 = 0x00db_aea0;
const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;
const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;
const DATA_CLASS_GET_ALL_MEMBER_INFO: u32 = 0x00db_aed0;
const DATA_CLASS_GET_CINFO: u32 = 0x00db_afe0;
const DATA_CLASS_GET_NUM_MEMBERS: u32 = 0x00db_a730;
const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;
const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;
const DATA_CLASS_GET_WORLD: u32 = 0x00db_a6c0;
const DATA_CLASS_IS_NULL: u32 = 0x00db_a670;
const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;
const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;
const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;
const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;
const DATA_OBJECT_HAS_MEMBER: u32 = 0x00db_a910;
const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;
const DATA_OBJECT_MEMBER_VALUE: u32 = 0x00db_a870;
const DATA_OBJECT_MEMBER_VALUE_OV2: u32 = 0x00db_a890;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const DESTINATION_ARRAY_SLOT: u32 = 0x0900_0c14;
const DESTINATION_DEFINE_SLOT: u32 = 0x0900_0c0c;
const DESTINATION_FIND_SLOT: u32 = 0x0900_0c24;
const DESTINATION_GET_OBJECT_SLOT: u32 = 0x0900_0c28;
const DESTINATION_OBJECT_SLOT: u32 = 0x0900_0c10;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const ERROR_OBJECT: u32 = 0x0126_8360;
const ERROR_REPORTER: u32 = 0x0126_8360;
const FIND_CLASS_DOUBLE: u32 = 0x0910_0005;
const FIND_CONTAINER_SLOT: u32 = 0x0900_004a;
const FIND_OBJECT_SLOT: u32 = 0x0900_0043;
const FINISHER_SLOT: u32 = 0x0900_0600;
const FINISH_HOOK: u32 = 0x0900_0102;
const FREE_ARRAY_SLOT: u32 = 0x0900_0003;
const FREE_BLOCK_SLOT: u32 = 0x0900_0002;
const FREE_SIZED_DOUBLE: u32 = 0x0910_0003;
const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
const GET_CLASS: u32 = 0x0900_0100;
const GET_LINKS_SLOT: u32 = 0x0900_0042;
const GET_OBJECT_SLOT: u32 = 0x0900_0040;
const GET_PARENT_SLOT: u32 = 0x0900_0044;
const HW_SETUP_DESTRUCT: u32 = 0x00cb_f490;
const JOB_BYTES: u32 = 0x80;
const JOB_FUNCTION: u32 = 0x0900_0103;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const LIST_CLASSES: u32 = 0x0900_0108;
const LOGGER_GLOBAL: u32 = 0x0126_8360;
const LOGGER_SLOT: u32 = 0x0900_0005;
const MAP_FIND_KEY: u32 = 0x00cb_18f0;
const MEMBER_CALL_00D86BC0: u32 = 0x00d8_6bc0;
const MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;
const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;
const MEMBER_TYPES: [u32; 35] = [
    0, 1, 1, 2, 1, 2, 2, 2, 2, 2, 2, 3, 4, 4, 6, 6, 6, 7, 7, 0, 8, 0, 0x10, 0x10, 0, 9, 0x10, 0x19,
    8, 0xa, 2, 0, 3, 0xa, 0,
];
const MEMBER_TYPE_TABLE: u32 = 0x010d_6b98;
const MEMORY_COPY: u32 = 0x00cb_1260;
const MEM_MOVE: u32 = 0x00d2_cc70;
const MEM_SET: u32 = 0x00cb_1280;
const MONITOR_INDEX: u32 = 1;
const MULTI_MAP_FIRST: u32 = 0x00dc_8e30;
const NONE: u32 = 0xffff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;
const OBJECT_FUNCTION: u32 = 0x0900_0200;
const OBJECT_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00d5_f640;
const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;
const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;
const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;
const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;
const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;
const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;
const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;
const OBJECT_VALUE_SET_INT: u32 = 0x00db_aa30;
const OBJECT_VALUE_SET_OBJECT: u32 = 0x00db_aa50;
const OBJECT_VALUE_SET_REAL: u32 = 0x00db_aab0;
const OBJECT_VALUE_SET_STRING: u32 = 0x00db_ab30;
const OBJECT_VALUE_SET_VEC: u32 = 0x00db_ab10;
const OSTREAM_APPEND_INT: u32 = 0x00cc_0280;
const OSTREAM_APPEND_TEXT: u32 = 0x00cc_01c0;
const OTHER_BUFFER_FREE: u32 = 0x0900_0020;
const OTHER_SLOT_DOUBLE: u32 = 0x0910_0007;
const PACKFILE_DATA_CONSTRUCT: u32 = 0x00e0_5700;
const PACKFILE_DATA_SET_CONTENTS: u32 = 0x00e0_5100;
const POINTER_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const POINTER_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const POINTER_MAP_INSERT: u32 = 0x00cb_1870;
const POINTER_MAP_RESERVE: u32 = 0x00cb_1fe0;
const POP_HOOK: u32 = 0x0900_0101;
const QUEUE_ARRAY_RESERVE: u32 = 0x00c9_08c0;
const QUEUE_BYTES: u32 = 0x1b0;
const REF_VARIANT_GET_CLASS: u32 = 0x00d4_77a0;
const REGISTRY_FIND: u32 = 0x0900_0400;
const REGISTRY_SINGLETON: u32 = 0x0126_8b08;
const REGISTRY_SLOT: u32 = 0x0900_0500;
const REMOVE_LINK_SLOT: u32 = 0x0900_0041;
const REPORT_DOUBLE: u32 = 0x0910_0004;
const RESOLVE_SLOT: u32 = 0x0900_0045;
const RESOURCE_CONSTRUCT: u32 = 0x00e0_4f10;
const RESOURCE_SET_ARGUMENT: u32 = 0x00e0_4ee0;
const RESOURCE_SET_REGISTRY: u32 = 0x00e0_4eb0;
const RINGS_OFFSET: u32 = 0x2c;
const RING_BYTES: u32 = 0x14;
const RING_CONSTRUCT: u32 = 0x00e4_6e80;
const ROUTER_CELL: u32 = 0x0127_0800;
const SCRATCH_CLASS: u32 = 0x00c1_a5a0;
const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
const SEMAPHORE_CONSTRUCT: u32 = 0x00d0_4350;
const SEMAPHORE_DESTRUCT: u32 = 0x00d0_4370;
const SEMAPHORE_RELEASE: u32 = 0x00d0_43c0;
const SHARED_BYTES: u32 = 0x170;
const SLOT_DOUBLE: u32 = 0x0910_0006;
const SOURCE_CONTENTS_SLOT: u32 = 0x0900_0b1c;
const SOURCE_FIND_SLOT: u32 = 0x0900_0b24;
const STREAM_APPEND_STRING_PTR: u32 = 0x00cc_05a0;
const STREAM_WRITE_POINTER: u32 = 0x00cc_0120;
const STRING_DUPLICATE: u32 = 0x00cb_1410;
const STRING_FIND_CHAR: u32 = 0x00cb_1140;
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;
const STRING_MAP_GET_OR_INSERT: u32 = 0x00d8_7600;
const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
const STRING_MAP_REMOVE: u32 = 0x00d8_7820;
const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const STRING_PTR_CONSTRUCT_COPY: u32 = 0x00cb_0b80;
const STRING_PTR_CONSTRUCT_FROM_TEXT: u32 = 0x00cb_0a70;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
const TEMP_FREE_ARRAY_SLOT: u32 = 0x0900_0004;
const THREAD_COUNT_QUERY: u32 = 0x00cb_b960;
const THREAD_INDEX: u32 = 2;
const THREAD_INDEX_SLOT: u32 = 0x0126_87c8;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
const TLS_TABLE: u32 = 0x0127_0000;
const U64_MAP_CLEAR: u32 = 0x00cb_1e00;
const U64_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1e40;
const U64_MAP_FIND_KEY: u32 = 0x00cb_1c60;
const U64_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;
const U64_MAP_INSERT: u32 = 0x00cb_1bc0;
const U64_MAP_RESERVE: u32 = 0x00cb_2030;
const UID_CLASS_NAME: u32 = 0x00db_7cf0;
const UID_VERSION: u32 = 0x00db_7c70;
const UTILITY_ADD_REFERENCE: u32 = 0x00c9_0510;
const UTILITY_CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;
const UTILITY_CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;
const UTILITY_CLASS_GET_MEMBER: u32 = 0x00d4_6f20;
const UTILITY_CLASS_GET_NAME: u32 = 0x00d4_6d40;
const UTILITY_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;
const UTILITY_CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;
const UTILITY_CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;
const UTILITY_CLASS_GET_PARENT: u32 = 0x00d4_6d50;
const UTILITY_CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;
const UTILITY_DATA_CLASS_GET_NAME: u32 = 0x00db_a680;
const UTILITY_DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;
const UTILITY_MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;
const UTILITY_MEMBER_GET_CLASS: u32 = 0x00d8_6920;
const UTILITY_MEMORY_ROUTER: u32 = 0x00c8_5750;
const UTILITY_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const UTILITY_STREAM_CONSTRUCT: u32 = 0x00cb_1600;
const UTILITY_STREAM_DESTRUCT: u32 = 0x00cc_00e0;
const UTILITY_STRING_COMPARE: u32 = 0x00cb_0fa0;
const WORLD_ADD_MEMBER: u32 = 0x00dc_7d20;
const WORLD_CAST_OBJECT: u32 = 0x00dc_7dc0;
const WORLD_CONSTRUCT: u32 = 0x00dc_8030;
const WORLD_COPY_CLASS_FROM_WORLD: u32 = 0x00dc_85a0;
const WORLD_CREATE_CLASS: u32 = 0x00dc_80c0;
const WORLD_DESTRUCT: u32 = 0x00dc_8080;
const WORLD_FIND_ALL_CLASSES: u32 = 0x00dc_7390;
const WORLD_FIND_CLASS: u32 = 0x00dc_7300;
const WORLD_FIND_OBJECTS_BY_BASE_CLASS: u32 = 0x00dc_73c0;
const WORLD_FIND_OBJECTS_BY_EXACT_CLASS: u32 = 0x00dc_73a0;
const WORLD_GET_OBJECT_SLOT: u32 = 0x0900_0700;
const WORLD_REMOVE_CLASS: u32 = 0x00dc_8870;
const WORLD_REMOVE_MEMBER: u32 = 0x00dc_7600;
const WORLD_RENAME_CLASS: u32 = 0x00dc_7320;
const WORLD_RENAME_MEMBER: u32 = 0x00dc_73f0;
const WORLD_SET_CLASS_PARENT: u32 = 0x00dc_7cc0;
const WORLD_SET_CLASS_VERSION: u32 = 0x00dc_72e0;
const WORLD_WRAP_CLASS: u32 = 0x00dc_8270;
const PATCH_CALLS: &[u32] = &[
    PACKFILE_DATA_CONSTRUCT,
    0x00a2_9680,
    0x00c6_cd00,
    0x00c6_cd30,
    0x00c6_cd60,
    0x00c8_5750,
    0x00c9_08c0,
    0x00c9_0940,
    0x00cb_0c00,
    0x00cb_0fa0,
    0x00cb_1140,
    0x00cb_1260,
    0x00cb_1280,
    0x00cb_1410,
    0x00cb_1600,
    0x00cb_1a90,
    0x00cb_1e40,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cc_05a0,
    0x00cf_6da0,
    0x00d0_4350,
    0x00d0_4370,
    0x00d0_43b0,
    0x00d0_43c0,
    0x00d0_4400,
    0x00d0_4420,
    0x00d0_4590,
    0x00d0_4990,
    0x00d0_5190,
    0x00d0_56a0,
    0x00d0_56d0,
    0x00d0_57a0,
    0x00d0_57f0,
    0x00d0_5840,
    0x00d0_5b50,
    0x00d4_6d40,
    0x00d4_6d50,
    0x00d4_6f70,
    0x00d4_6f80,
    0x00d4_70d0,
    0x00d4_7120,
    0x00d4_7280,
    0x00d4_77a0,
    0x00d8_6920,
    0x00d8_6940,
    0x00d8_6960,
    0x00d8_7180,
    0x00d8_71a0,
    0x00d8_71e0,
    0x00d8_7200,
    0x00d8_7210,
    0x00d8_7370,
    0x00d8_73d0,
    0x00d8_7410,
    0x00d8_7440,
    0x00d8_74b0,
    0x00d8_7790,
    0x00d8_77d0,
    0x00db_7c90,
    0x00db_7d00,
    0x00db_7d40,
    0x00db_7d60,
    0x00db_7dd0,
    0x00db_8000,
    0x00db_83c0,
    0x00db_8670,
    0x00db_94b0,
    0x00db_95c0,
    0x00db_a210,
    0x00db_a230,
    0x00db_a340,
    0x00db_a360,
    0x00db_a3d0,
    0x00db_a430,
    0x00db_a4d0,
    0x00db_a650,
    0x00db_a660,
    0x00db_a670,
    0x00db_a680,
    0x00db_a6a0,
    0x00db_a6c0,
    0x00db_a730,
    0x00db_a760,
    0x00db_a7f0,
    0x00db_a850,
    0x00db_a870,
    0x00db_a910,
    0x00db_a980,
    0x00db_a9d0,
    0x00db_ab70,
    0x00db_ab90,
    0x00db_abb0,
    0x00db_abe0,
    0x00db_ac00,
    0x00db_ac10,
    0x00db_ac20,
    0x00db_ac50,
    0x00db_ac70,
    0x00db_ac80,
    0x00db_ac90,
    0x00db_aca0,
    0x00db_acd0,
    0x00db_ad00,
    0x00db_ad20,
    0x00db_ad60,
    0x00db_ada0,
    0x00db_adc0,
    0x00db_aea0,
    0x00db_aed0,
    0x00db_afb0,
    0x00db_afe0,
    0x00db_e710,
    0x00dc_1bf0,
    0x00dc_1d30,
    0x00dc_2d60,
    0x00dc_3600,
    0x00dc_3710,
    0x00dc_3a80,
    0x00dc_3bf0,
    0x00dc_3ce0,
    0x00dc_3d40,
    0x00dc_43a0,
    0x00dc_4f20,
    0x00dc_5440,
    0x00dc_56f0,
    0x00dc_72e0,
    0x00dc_7300,
    0x00dc_7320,
    0x00dc_7390,
    0x00dc_73a0,
    0x00dc_73c0,
    0x00dc_7cc0,
    0x00dc_7dc0,
    0x00dc_8030,
    0x00dc_8080,
    0x00dc_8e30,
    0x00dc_9ec0,
    0x00e0_4eb0,
    0x00e0_4ee0,
    0x00e0_4f10,
    0x00e0_5100,
    0x00e2_e2e0,
    0x00e2_e380,
    0x00e2_eb70,
    0x00e4_6e80,
];

type PairLog = Rc<RefCell<Vec<(u32, u32)>>>;
type Shared<T> = Rc<RefCell<T>>;
type Calls = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;
type MapStore = Rc<RefCell<HashMap<(u32, u64), u64>>>;
type WordStore = Rc<RefCell<HashMap<(u32, u32), u32>>>;
type Table = Rc<RefCell<HashMap<u32, u32>>>;
type Listing = Rc<RefCell<Vec<u32>>>;
type Log = Rc<RefCell<Vec<String>>>;
struct World<'a> {
    e: &'a mut Engine,
    log: Log,
}
struct Scenario {
    worlds: PatchWorlds,
    manager: u32,
    registry: u32,
    out: u32,
}
struct PatchWorlds {
    world: u32,
    classes: Table,
    listing: Listing,
    objects: Listing,
    all: Listing,
}
struct Rig<'a> {
    e: &'a mut Engine,
    calls: Calls,
    maps: MapStore,
}
struct Shapes {
    class: u32,
    object: u32,
}
struct Worlds {
    vtable: u32,
    cloner: u32,
    state: Shared<CloneState>,
}
#[derive(Default)]
struct CloneState {
    made: Vec<u32>,

    defined: Vec<Vec<u8>>,

    contents: u32,
}
struct Conversion {
    finisher: u32,
}
struct Fixture<'a> {
    e: &'a mut Engine,
    model: Shared<Model>,
    natives: Shared<Natives>,
    copier: u32,
    package: u32,
}
#[derive(Default)]
struct Natives {
    classes: HashMap<u32, NativeClass>,
    by_name: HashMap<u32, u32>,
    sizes_in_bytes: HashMap<u32, i32>,
    next: u32,
}
struct NativeClass {
    name: u32,
    parent: u32,
    members: Vec<u32>,
    size: u32,
}
#[derive(Default)]
struct Model {
    classes: Vec<ClassModel>,
    objects: Vec<ObjectModel>,
    arrays: Vec<ArrayModel>,
}
struct ArrayModel {
    kind: u32,
    class: u32,
    elements: Vec<Val>,

    view: Vec<(u32, u32)>,
}
struct ObjectModel {
    class: u32,
    values: Vec<Val>,
}
struct ClassModel {
    name: u32,
    parent: u32,
    version: i32,
    members: Vec<MemberModel>,
}
struct MemberModel {
    name: u32,
    type_word: u32,
    class: u32,
    tuple: u32,
}
#[derive(Clone, Debug, PartialEq)]
enum Val {
    Int(i32),
    Real(f32),
    Text(u32),
    Object(u32),
    Array(u32),

    Vector(u32),
}
fn utility_router_allocator(e: &mut Engine, field: u32) -> u32 {
    let router = e.call(UTILITY_MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router + field)
}
fn ring_of(data: u32, index: u32) -> u32 {
    data.wrapping_add(index.wrapping_mul(RING_BYTES))
        .wrapping_add(RINGS_OFFSET)
}
fn resolver(w: &mut World) -> u32 {
    w.e.register_double(FIND_OBJECT_SLOT, |e, a| {
        if a[1] == 0 {
            return Ret::default();
        }
        e.mem.set_u32(a[2], e.mem.u32(a[1] + 4));
        Ret {
            eax: e.mem.u32(a[1]),
            ..Ret::default()
        }
    });
    object(w.e, &[(0, FIND_OBJECT_SLOT)])
}

fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x80);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    object
}

fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x80);
    for (offset, target) in slots {
        e.mem.set_u32(vtable + offset, *target);
    }
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    object
}

fn install_reporting(e: &mut Engine) -> u32 {
    stub(e, UTILITY_STREAM_CONSTRUCT, 0);
    e.register_double(OSTREAM_APPEND_TEXT, |_, a| answer(a[0]));
    e.register_double(STREAM_WRITE_POINTER, |_, a| answer(a[0]));
    stub(e, UTILITY_STREAM_DESTRUCT, 0);
    let error_object = object_with(e, &[(0xc, REPORT_DOUBLE)]);
    e.mem.set_u32(ERROR_OBJECT, error_object);
    stub(e, REPORT_DOUBLE, 0);
    error_object
}

fn answer(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn stub(e: &mut Engine, address: u32, eax: u32) {
    e.register_double(address, move |_, _| answer(eax));
}

fn new_map(e: &mut Engine) -> u32 {
    let map = e.mem.alloc(12);
    e.mem.set_i32(map + 8, -1);
    map
}

fn utility_engine(e: &mut Engine) {
    e.map(0x010d_6000, 0x1000);
    e.map(0x0126_8000, 0x1000);
    e.call_log = Some(Vec::new());
}

fn install_conversion(f: &mut Fixture, finished: u32, count: u32) -> Conversion {
    install_world(f);
    f.e.register_double(PACKFILE_DATA_CONSTRUCT, |_, a| ret(a[0]));
    let pairs: Shared<Vec<(u32, u32)>> = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&pairs);
    f.e.register_double(RESOURCE_CONSTRUCT, move |e, a| {
        seen.borrow_mut()
            .push((e.mem.u32(a[1]), e.mem.u32(a[1] + 4)));
        ret(a[0])
    });
    f.e.register_double(RESOURCE_SET_REGISTRY, |_, _| Ret::default());
    f.e.register_double(RESOURCE_SET_ARGUMENT, |_, _| Ret::default());
    f.e.register_double(POINTER_MAP_GET_WITH_DEFAULT, move |_, _| ret(count));
    let finisher_vtable = f.e.mem.alloc(0x20);
    f.e.mem.set_u32(finisher_vtable + 0x10, FINISHER_SLOT);
    let finisher = f.e.mem.alloc(8);
    f.e.mem.set_u32(finisher, finisher_vtable);
    f.e.register_double(FINISHER_SLOT, move |_, _| ret(finished));

    let messages: Shared<Vec<u32>> = Rc::new(RefCell::new(Vec::new()));
    let appended = Rc::clone(&messages);
    f.e.register_double(UTILITY_STREAM_CONSTRUCT, |_, _| Ret::default());
    f.e.register_double(OSTREAM_APPEND_TEXT, move |_, a| {
        appended.borrow_mut().push(a[1]);
        ret(a[0])
    });
    f.e.register_double(UTILITY_STREAM_DESTRUCT, |_, _| Ret::default());
    let reports: Shared<Vec<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
    let logged = Rc::clone(&reports);
    f.e.register_double(0x0900_0800, move |_, a| {
        logged.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let reporter_vtable = f.e.mem.alloc(0x20);
    f.e.mem.set_u32(reporter_vtable + 0xc, 0x0900_0800);
    let reporter = f.e.mem.alloc(8);
    f.e.mem.set_u32(reporter, reporter_vtable);
    f.e.set_global(ERROR_REPORTER, reporter);
    Conversion { finisher }
}

fn install_world(f: &mut Fixture) -> u32 {
    let vtable = f.e.mem.alloc(0x40);
    f.e.mem.set_u32(vtable + 0x28, WORLD_GET_OBJECT_SLOT);
    let world = f.e.mem.alloc(8);
    f.e.mem.set_u32(world, vtable);
    f.e.register_double(WORLD_GET_OBJECT_SLOT, |e, a| {
        let id = e.mem.u32(a[2]);
        e.mem.set_u32(a[1], id);
        ret(a[1])
    });
    f.e.register_double(DATA_CLASS_GET_WORLD, move |_, _| ret(world));
    world
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn queue_with_one_job(e: &mut Engine) -> (u32, u32) {
    let (queue, data) = new_queue(e);
    semaphore_table(e, queue, 4);
    set_thread_number(e, 0);
    e.mem.set_u32(queue + 0x54, 0);
    e.mem.set_u32(queue + 0x1c, POP_HOOK);
    e.mem.set_u32(queue + 0x20, FINISH_HOOK);
    e.register_double(POP_HOOK, pop_hook_copy);
    e.mem.set_u8(queue + 0x90, 3);
    e.mem.set_u8(queue + 0x91, 0xff);
    fill_ring(e, ring(data, 3), 4, 1, 1);
    let slot = e.mem.u32(ring(data, 3)) + JOB_BYTES;
    e.mem.set_u8(slot + 1, 2);
    e.mem.set_u8(slot + 8, 0x42);
    (queue, data)
}

fn pop_hook_copy(e: &mut Engine, a: &[u32]) -> Ret {
    let bytes = e.mem.bytes(a[2], JOB_BYTES);
    e.mem.write(a[3], &bytes);
    Ret::default()
}

fn set_thread_number(e: &mut Engine, number: u32) {
    e.mem.set_u32(TLS_TABLE + 4 * THREAD_INDEX, number);
}

fn semaphore_table(e: &mut Engine, queue: u32, count: u32) {
    e.mem.set_u32(queue + 0x8c, count);
    for i in 0..count {
        e.mem.set_u32(queue + 0x78 + 4 * i, 0x7000 + i);
    }
}

fn new_queue(e: &mut Engine) -> (u32, u32) {
    let queue = e.mem.alloc(QUEUE_BYTES);
    let data = e.mem.alloc(SHARED_BYTES);
    e.mem.set_u32(queue + 0x18, data);
    (queue, data)
}

fn fill_ring(e: &mut Engine, ring: u32, capacity: u32, head: u32, count: u32) {
    let buffer = e.mem.alloc(capacity * JOB_BYTES);
    e.mem.set_u32(ring, buffer);
    e.mem.set_u32(ring + 4, capacity);
    e.mem.set_u32(ring + 8, head);
    e.mem.set_u32(ring + 0xc, (head + count) % capacity);
    e.mem.set_u32(ring + 0x10, count);
}

fn ring(data: u32, index: u32) -> u32 {
    ring_of(data, index)
}

fn make_job(e: &mut Engine, subtype: u8, job_type: u8, marker: u8) -> u32 {
    let job = e.mem.alloc(JOB_BYTES);
    e.mem.set_u8(job, subtype);
    e.mem.set_u8(job + 1, job_type);
    e.mem.set_u16(job + 4, 0x20);
    e.mem.set_u8(job + 8, marker);
    job
}

fn array_member(f: &mut Fixture, subtype: u8) -> (u32, u32) {
    let member = f.e.mem.alloc(0x18);
    f.e.mem.set_u8(member + 0xc, 0x16);
    f.e.mem.set_u8(member + 0xd, subtype);
    let dest = f.e.mem.alloc(12);
    (member, dest)
}

fn put_array(e: &mut Engine, array: u32, elements: &[&[u32]]) {
    let data = e.mem.alloc(12 * elements.len() as u32 + 4);
    for (i, ints) in elements.iter().enumerate() {
        let block = e.mem.alloc(4 * ints.len() as u32 + 4);
        for (j, value) in ints.iter().enumerate() {
            e.mem.set_u32(block + 4 * j as u32, *value);
        }
        let slot = data + 12 * i as u32;
        e.mem.set_u32(slot, block);
        e.mem.set_u32(slot + 4, ints.len() as u32);
        e.mem.set_u32(slot + 8, ints.len() as u32);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, elements.len() as u32);
    e.mem.set_u32(array + 8, elements.len() as u32);
}

fn install_accessor(e: &mut Engine) {
    e.register_double(ACCESSOR_INIT, |e, a| {
        e.mem.set_u32(a[0], a[2]);
        answer(a[0])
    });
}

fn install_clone(f: &mut Fixture) -> Worlds {
    let state: Shared<CloneState> = Rc::new(RefCell::new(CloneState::default()));
    let model = Rc::clone(&f.model);
    let e = &mut f.e;
    e.map(0x1000, 0x2000);

    let vtable = e.mem.alloc(0x40);
    for (slot, double) in [
        (8, CLASS_NAME_SLOT),
        (0x24, CLASS_COUNT_SLOT),
        (0x28, CLASS_MEMBER_SLOT),
    ] {
        e.mem.set_u32(vtable + slot, double);
    }
    let m = Rc::clone(&model);
    e.register_double(CLASS_NAME_SLOT, move |_, a| {
        ret(m.borrow().classes[a[0] as usize - 1].name)
    });
    let m = Rc::clone(&model);
    e.register_double(CLASS_COUNT_SLOT, move |_, a| {
        ret(m.borrow().classes[a[0] as usize - 1].members.len() as u32)
    });
    let m = Rc::clone(&model);
    e.register_double(CLASS_MEMBER_SLOT, move |e, a| {
        let model = m.borrow();
        let member = &model.classes[a[0] as usize - 1].members[a[1] as usize];
        e.mem.set_u32(a[2], member.name);
        e.mem.set_u32(a[2] + 8, member.type_word);
        e.mem.set_u32(a[2] + 0xc, member.class);
        e.mem.set_u32(a[2] + 0x10, member.tuple);
        Ret::default()
    });

    let source = world_object(e, &[(0x1c, SOURCE_CONTENTS_SLOT), (0x24, SOURCE_FIND_SLOT)]);
    let destination = world_object(
        e,
        &[
            (0xc, DESTINATION_DEFINE_SLOT),
            (0x10, DESTINATION_OBJECT_SLOT),
            (0x14, DESTINATION_ARRAY_SLOT),
            (0x24, DESTINATION_FIND_SLOT),
            (0x28, DESTINATION_GET_OBJECT_SLOT),
        ],
    );
    let s = Rc::clone(&state);
    e.register_double(SOURCE_CONTENTS_SLOT, move |e, a| {
        e.mem.set_u32(a[1], s.borrow().contents);
        ret(a[1])
    });
    for (slot, in_destination) in [(SOURCE_FIND_SLOT, false), (DESTINATION_FIND_SLOT, true)] {
        let (m, s) = (Rc::clone(&model), Rc::clone(&state));
        e.register_double(slot, move |e, a| {
            let made = s.borrow().made.clone();
            ret(find_named(e, &m.borrow(), &made, in_destination, a[1]))
        });
    }
    let (m, s) = (Rc::clone(&model), Rc::clone(&state));
    e.register_double(DESTINATION_DEFINE_SLOT, move |e, a| {
        let token = e.mem.u32(a[1]);
        let (name, parent, members) = {
            let model = m.borrow();
            let class = &model.classes[token as usize - 1];
            let parent = if class.parent == 0 {
                0
            } else {
                let parent_name = model.classes[class.parent as usize - 1].name;
                find_named(e, &model, &s.borrow().made, true, parent_name)
            };
            let members: Vec<MemberModel> = class
                .members
                .iter()
                .map(|member| MemberModel {
                    name: member.name,
                    type_word: member.type_word,
                    class: 0,
                    tuple: member.tuple,
                })
                .collect();
            (class.name, parent, members)
        };
        let id = push_spaced_class(
            &mut m.borrow_mut(),
            ClassModel {
                name,
                parent,
                version: 1,
                members,
            },
        );
        e.mem.set_u32(id, vtable);
        let mut state = s.borrow_mut();
        state.made.push(id);
        state.defined.push(e.mem.cstr(name));
        Ret::default()
    });
    let m = Rc::clone(&model);
    e.register_double(DESTINATION_OBJECT_SLOT, move |e, a| {
        let class = e.mem.u32(a[1]);
        let mut model = m.borrow_mut();
        let count = model.classes[class as usize - 1].members.len();
        model.objects.push(ObjectModel {
            class,
            values: vec![Val::Int(0); count],
        });
        ret(model.objects.len() as u32)
    });
    let m = Rc::clone(&model);
    e.register_double(DESTINATION_ARRAY_SLOT, move |e, a| {
        let (object, name) = (e.mem.u32(a[1]), e.mem.u32(a[2]));
        let kind = e.mem.u32(a[2] + 8) & 0xf;
        let mut model = m.borrow_mut();
        model.arrays.push(ArrayModel {
            kind,
            class: 0,
            elements: Vec::new(),
            view: Vec::new(),
        });
        let array = model.arrays.len() as u32;
        let index = model.member_index(object, name).unwrap();
        model.objects[object as usize - 1].values[index as usize] = Val::Array(array);
        ret(array)
    });
    e.register_double(DESTINATION_GET_OBJECT_SLOT, |e, a| {
        let id = e.mem.u32(a[2]);
        e.mem.set_u32(a[1], id);
        ret(a[1])
    });

    e.register_double(UTILITY_DATA_OBJECT_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
        let id = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], id);
        ret(a[0])
    });
    e.register_double(DATA_ARRAY_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(DATA_CLASS_GET_CINFO, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[1], id);
        ret(a[1])
    });
    let s = Rc::clone(&state);
    e.register_double(DATA_CLASS_GET_WORLD, move |e, a| {
        let id = e.mem.u32(a[0]);
        ret(if s.borrow().made.contains(&id) {
            destination
        } else {
            source
        })
    });
    e.register_double(OBJECT_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());

    let m = Rc::clone(&model);
    e.register_double(DATA_ARRAY_GET_TYPE, move |e, a| {
        let id = e.mem.u32(a[0]);
        ret(m.borrow().arrays[id as usize - 1].kind)
    });
    let m = Rc::clone(&model);
    e.register_double(DATA_ARRAY_GET_CLASS, move |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem
            .set_u32(a[1], m.borrow().arrays[id as usize - 1].class);
        ret(a[1])
    });
    let m = Rc::clone(&model);
    e.register_double(DATA_ARRAY_SET_SIZE, move |e, a| {
        let id = e.mem.u32(a[0]) as usize;
        let mut model = m.borrow_mut();
        let (kind, class) = (model.arrays[id - 1].kind, model.arrays[id - 1].class);
        let wanted = a[1] as usize;
        while model.arrays[id - 1].elements.len() < wanted {
            let value = if kind == 9 {
                let count = model.classes[class as usize - 1].members.len();
                model.objects.push(ObjectModel {
                    class,
                    values: vec![Val::Int(0); count],
                });
                Val::Object(model.objects.len() as u32)
            } else {
                Val::Int(0)
            };
            model.arrays[id - 1].elements.push(value);
        }
        model.arrays[id - 1].elements.truncate(wanted);
        Ret::default()
    });
    let m = Rc::clone(&model);
    e.register_double(DATA_ARRAY_SWIZZLE_OBJECT_MEMBER, move |e, a| {
        let id = e.mem.u32(a[0]) as usize;
        let mut model = m.borrow_mut();
        let view: Vec<(u32, u32)> = model.arrays[id - 1]
            .elements
            .iter()
            .map(|element| match element {
                Val::Object(object) => (*object, model.member_index(*object, a[2]).unwrap()),
                _ => panic!("not an array of structs"),
            })
            .collect();
        model.arrays.push(ArrayModel {
            kind: 0,
            class: 0,
            elements: vec![Val::Int(0); view.len()],
            view,
        });
        e.mem.set_u32(a[1], model.arrays.len() as u32);
        ret(a[1])
    });

    for (get_type, in_array) in [(ARRAY_VALUE_GET_TYPE, true), (OBJECT_VALUE_GET_TYPE, false)] {
        let m = Rc::clone(&model);
        e.register_double(get_type, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            ret(match m.borrow().value(container, index, in_array) {
                Val::Int(_) => 2,
                Val::Real(_) => 3,
                Val::Vector(_) => 4,
                Val::Object(_) => 8,
                Val::Text(_) => 10,
                Val::Array(_) => 0,
            })
        });
    }
    for in_array in [false, true] {
        let (set_int, set_real, set_vec, set_object, set_string) = if in_array {
            (
                ARRAY_VALUE_SET_INT,
                ARRAY_VALUE_SET_REAL,
                ARRAY_VALUE_SET_VEC,
                ARRAY_VALUE_SET_OBJECT,
                ARRAY_VALUE_SET_STRING,
            )
        } else {
            (
                OBJECT_VALUE_SET_INT,
                OBJECT_VALUE_SET_REAL,
                OBJECT_VALUE_SET_VEC,
                OBJECT_VALUE_SET_OBJECT,
                OBJECT_VALUE_SET_STRING,
            )
        };
        let m = Rc::clone(&model);
        e.register_double(set_int, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            m.borrow_mut()
                .set_value(container, index, in_array, Val::Int(a[1] as i32));
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(set_real, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            m.borrow_mut()
                .set_value(container, index, in_array, Val::Real(f32::from_bits(a[1])));
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(set_vec, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            m.borrow_mut()
                .set_value(container, index, in_array, Val::Vector(a[1]));
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(set_object, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            let object = e.mem.u32(a[1]);
            m.borrow_mut()
                .set_value(container, index, in_array, Val::Object(object));
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(set_string, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            m.borrow_mut()
                .set_value(container, index, in_array, Val::Text(a[1]));
            Ret::default()
        });
    }

    let cloner = e.mem.alloc(0x14);
    e.mem.set_u32(cloner, destination);
    e.mem.set_u32(cloner + 4, source);
    let objects: Ptr<HkMapBase> = Ptr::new(cloner + 8);
    e.set(objects, HkMapBase::m_elem, 0);
    e.set(objects, HkMapBase::m_numElems, 0);
    e.set(objects, HkMapBase::m_hashMod, -1);
    let allocator = utility_router_allocator(e, 0x10);
    e.call(0x00dc_3bd0, &args![cloner + 8, allocator, 0u32]);
    Worlds {
        vtable,
        cloner,
        state,
    }
}

fn world_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x40);
    for &(slot, double) in slots {
        e.mem.set_u32(vtable + slot, double);
    }
    let world = e.mem.alloc(8);
    e.mem.set_u32(world, vtable);
    world
}

fn find_named(e: &Engine, model: &Model, made: &[u32], in_destination: bool, name: u32) -> u32 {
    let wanted = e.mem.cstr(name);
    (1..=model.classes.len() as u32)
        .filter(|id| made.contains(id) == in_destination)
        .find(|id| {
            let class = model.classes[*id as usize - 1].name;
            class != 0 && e.mem.cstr(class) == wanted
        })
        .unwrap_or(0)
}

fn push_spaced_class(model: &mut Model, class: ClassModel) -> u32 {
    while model.classes.len() < 0xfff || model.classes.len() % 8 != 7 {
        model.classes.push(ClassModel {
            name: 0,
            parent: 0,
            version: 0,
            members: Vec::new(),
        });
    }
    model.classes.push(class);
    model.classes.len() as u32
}

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .map(|log| {
            log.iter()
                .filter(|(a, _)| *a == address)
                .map(|(_, words)| words.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn install_class_doubles(e: &mut Engine) {
    e.register_double(ACCESSOR_CLASS_MEMBER, |e, a| Ret {
        eax: e.mem.u32(a[0] + 4),
        ..Ret::default()
    });
    e.register_double(UTILITY_MEMBER_GET_CLASS, |e, a| Ret {
        eax: e.mem.u32(a[0] + 4),
        ..Ret::default()
    });
    e.register_double(UTILITY_CLASS_GET_NAME, |e, a| Ret {
        eax: e.mem.u32(a[0]),
        ..Ret::default()
    });
    e.register_double(CLASS_CHAIN_CONTAINS, |e, a| {
        let found = a[2] == a[0] || e.mem.u32(a[2] + 4) == a[0];
        e.mem.set_u8(a[1], u8::from(found));
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    e.register_double(ACCESSOR_AS_POINTER, |e, a| Ret {
        eax: e.mem.u32(a[0]) + 4 * a[1],
        ..Ret::default()
    });
}

fn fixture(e: &mut Engine, flag: u32) -> Fixture<'_> {
    utility_engine(e);
    install_router(e);
    install_arrays(e);
    let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
    install_model(e, &model);
    let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
        next: 0x0a00_0000,
        ..Natives::default()
    }));

    let n = Rc::clone(&natives);
    e.register_double(UTILITY_CLASS_GET_NAME, move |_, a| {
        ret(n.borrow().classes[&a[0]].name)
    });
    let n = Rc::clone(&natives);
    e.register_double(UTILITY_CLASS_GET_PARENT, move |_, a| {
        ret(n.borrow().classes[&a[0]].parent)
    });
    let n = Rc::clone(&natives);
    e.register_double(UTILITY_CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
        ret(n.borrow().classes[&a[0]].members.len() as u32)
    });
    let n = Rc::clone(&natives);
    e.register_double(UTILITY_CLASS_GET_DECLARED_MEMBER, move |_, a| {
        ret(n.borrow().classes[&a[0]].members[a[1] as usize])
    });
    let n = Rc::clone(&natives);
    e.register_double(UTILITY_CLASS_GET_OBJECT_SIZE, move |_, a| {
        ret(n.borrow().classes[&a[0]].size)
    });
    e.register_double(UTILITY_CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
    e.register_double(UTILITY_CLASS_HAS_VTABLE, |e, a| {
        e.mem.set_u8(a[1], 0);
        ret(a[1])
    });
    e.register_double(CLASS_CHAIN_CONTAINS, |e, a| {
        e.mem.set_u8(a[1], 0);
        ret(a[1])
    });
    e.register_double(UTILITY_MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register_double(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
        ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
    });
    let n = Rc::clone(&natives);
    e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
        ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
    });
    e.register_double(UTILITY_MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
    e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

    let n = Rc::clone(&natives);
    e.register_double(REGISTRY_SLOT, move |_, a| {
        ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
    });
    let registry_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
    let registry = e.mem.alloc(8);
    e.mem.set_u32(registry, registry_vtable);

    let references: Shared<HashMap<u32, i32>> = Rc::new(RefCell::new(HashMap::new()));
    let counts = Rc::clone(&references);
    e.register_double(UTILITY_ADD_REFERENCE, move |_, a| {
        *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
        Ret::default()
    });
    let counts = Rc::clone(&references);
    e.register_double(UTILITY_REMOVE_REFERENCE, move |_, a| {
        *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
        Ret::default()
    });

    e.register_double(STRING_DUPLICATE, |e, a| {
        let copy = e.mem.alloc(16);
        let text = e.mem.cstr(a[0]);
        e.mem.set_cstr(copy, &text);
        ret(copy)
    });
    e.register_double(UTILITY_STRING_COMPARE, |e, a| {
        ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    });
    e.register_double(POINTER_MAP_RESERVE, |_, _| Ret::default());
    e.register_double(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
    e.register_double(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
    let package = e.mem.alloc(0x80);
    let copier = e.mem.alloc(0x30);
    e.call(0x00dc_4f20, &args![copier, registry, flag]);
    e.mem.set_u32(copier + 4, package);
    e.call_log = Some(Vec::new());
    Fixture {
        e,
        model,
        natives,
        copier,
        package,
    }
}

fn install_arrays(e: &mut Engine) {
    e.register_double(QUEUE_ARRAY_RESERVE, |e, a| {
        reallocate(e, a[1], a[2], a[3]);
        Ret::default()
    });
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
        reallocate(e, a[1], capacity.max(4), a[2]);
        Ret::default()
    });
    e.register_double(MEM_SET, |e, a| {
        let zeroes = vec![a[1] as u8; a[2] as usize];
        e.mem.write(a[0], &zeroes);
        Ret::default()
    });
}

fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
    let old = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let data = e.mem.alloc(capacity * element_size);
    if old != 0 {
        let bytes = e.mem.bytes(old, size * element_size);
        e.mem.write(data, &bytes);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 8, capacity);
}

fn install_router(e: &mut Engine) -> (u32, u32) {
    let mut objects = [0u32; 2];
    for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
        let vtable = e.mem.alloc(0x20);
        for slot in [4u32, 8, 0xc, 0x10] {
            e.mem.set_u32(vtable + slot, base + slot);
        }
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        objects[n] = object;
        e.register_double(base + 4, |e, a| ret(e.mem.alloc(a[1])));
        e.register_double(base + 8, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
        e.register_double(base + 0xc, |e, a| {
            let size = e.mem.u32(a[1]);
            ret(e.mem.alloc(size))
        });
        e.register_double(base + 0x10, |e, a| {
            e.mem.free(a[1]);
            Ret::default()
        });
    }
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0xc, objects[0]);
    e.mem.set_u32(router + 0x10, objects[1]);
    e.register_double(UTILITY_MEMORY_ROUTER, move |_, _| ret(router));
    (objects[0], objects[1])
}

fn install_model(e: &mut Engine, model: &Shared<Model>) {
    e.register_double(DATA_OBJECT_IS_NULL, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) == 0))
    });
    e.register_double(DATA_OBJECT_GET_HANDLE, |e, a| {
        let implementation = e.mem.u32(a[0]);
        e.mem.set_u32(a[1], implementation);
        e.mem.set_u32(a[1] + 4, 0);
        ret(a[1])
    });
    e.register_double(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    let m = Rc::clone(model);
    e.register_double(DATA_OBJECT_GET_CLASS, move |e, a| {
        let id = e.mem.u32(a[0]);
        let class = m.borrow().objects[id as usize - 1].class;
        e.mem.set_u32(a[1], class);
        ret(a[1])
    });
    for address in [DATA_OBJECT_MEMBER_VALUE, DATA_OBJECT_MEMBER_VALUE_OV2] {
        let m = Rc::clone(model);
        e.register_double(address, move |e, a| {
            let id = e.mem.u32(a[0]);
            let index = m.borrow().member_index(id, a[2]).unwrap();
            e.mem.set_u32(a[1], id);
            e.mem.set_u32(a[1] + 4, index);
            ret(a[1])
        });
    }
    let m = Rc::clone(model);
    e.register_double(DATA_OBJECT_HAS_MEMBER, move |e, a| {
        let id = e.mem.u32(a[0]);
        ret(u32::from(m.borrow().member_index(id, a[1]).is_some()))
    });
    for in_array in [false, true] {
        let (as_int, as_real, as_object, as_string, as_array, as_vec) = if in_array {
            (
                ARRAY_VALUE_AS_INT,
                ARRAY_VALUE_AS_REAL,
                ARRAY_VALUE_AS_OBJECT,
                ARRAY_VALUE_AS_STRING,
                ARRAY_VALUE_AS_ARRAY,
                ARRAY_VALUE_AS_VEC,
            )
        } else {
            (
                OBJECT_VALUE_AS_INT,
                OBJECT_VALUE_AS_REAL,
                OBJECT_VALUE_AS_OBJECT,
                OBJECT_VALUE_AS_STRING,
                OBJECT_VALUE_AS_ARRAY,
                OBJECT_VALUE_AS_VEC,
            )
        };
        let m = Rc::clone(model);
        e.register_double(as_int, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            match m.borrow().value(container, index, in_array) {
                Val::Int(number) => ret(number as u32),
                _ => panic!("not an integer"),
            }
        });
        let m = Rc::clone(model);
        e.register_double(as_real, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            match m.borrow().value(container, index, in_array) {
                Val::Real(real) => Ret {
                    st0: f64::from(real),
                    ..Ret::default()
                },
                _ => panic!("not a real"),
            }
        });
        let m = Rc::clone(model);
        e.register_double(as_string, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            match m.borrow().value(container, index, in_array) {
                Val::Text(text) => ret(text),
                _ => panic!("not a string"),
            }
        });
        let m = Rc::clone(model);
        e.register_double(as_object, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            match m.borrow().value(container, index, in_array) {
                Val::Object(id) => e.mem.set_u32(a[1], id),
                _ => panic!("not an object"),
            }
            ret(a[1])
        });
        let m = Rc::clone(model);
        e.register_double(as_array, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            match m.borrow().value(container, index, in_array) {
                Val::Array(id) => e.mem.set_u32(a[1], id),
                _ => panic!("not an array"),
            }
            ret(a[1])
        });
        let m = Rc::clone(model);
        e.register_double(as_vec, move |e, a| {
            let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
            match m.borrow().value(container, index, in_array) {
                Val::Vector(pointer) => ret(pointer),
                _ => panic!("not a vector"),
            }
        });
    }
    e.register_double(DATA_CLASS_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register_double(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
    let m = Rc::clone(model);
    e.register_double(UTILITY_DATA_CLASS_GET_NAME, move |e, a| {
        let id = e.mem.u32(a[0]);
        ret(m.borrow().classes[id as usize - 1].name)
    });
    e.register_double(DATA_CLASS_IS_NULL, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) == 0))
    });
    let m = Rc::clone(model);
    e.register_double(DATA_CLASS_GET_VERSION, move |e, a| {
        let id = e.mem.u32(a[0]);
        ret(m.borrow().classes[id as usize - 1].version as u32)
    });
    let m = Rc::clone(model);
    e.register_double(DATA_CLASS_GET_PARENT, move |e, a| {
        let id = e.mem.u32(a[0]);
        let parent = m.borrow().classes[id as usize - 1].parent;
        e.mem.set_u32(a[1], parent);
        ret(a[1])
    });
    let m = Rc::clone(model);
    e.register_double(DATA_CLASS_GET_NUM_MEMBERS, move |e, a| {
        let id = e.mem.u32(a[0]);
        ret(m.borrow().classes[id as usize - 1].members.len() as u32)
    });
    let m = Rc::clone(model);
    e.register_double(DATA_CLASS_GET_ALL_MEMBER_INFO, move |e, a| {
        let id = e.mem.u32(a[0]);
        let data = e.mem.u32(a[1]);
        let model = m.borrow();
        for (n, member) in model.classes[id as usize - 1].members.iter().enumerate() {
            let record = data + 0x14 * n as u32;
            e.mem.set_u32(record, member.name);
            e.mem.set_u32(record + 8, member.type_word);
            e.mem.set_u32(record + 0xc, member.class);
            e.mem.set_u32(record + 0x10, member.tuple);
        }
        Ret::default()
    });
    let m = Rc::clone(model);
    e.register_double(DATA_ARRAY_GET_SIZE, move |e, a| {
        let id = e.mem.u32(a[0]);
        ret(m.borrow().arrays[id as usize - 1].elements.len() as u32)
    });
    e.register_double(DATA_ARRAY_DESTRUCT, |_, _| Ret::default());
    for address in [DATA_ARRAY_ELEMENT, DATA_ARRAY_ELEMENT_OV2] {
        e.register_double(address, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], id);
            e.mem.set_u32(a[1] + 4, a[2]);
            ret(a[1])
        });
    }
}

fn install_has_vtable(e: &mut Engine, with_vtable: &'static [u32]) {
    e.register_double(UTILITY_CLASS_HAS_VTABLE, move |e, a| {
        e.mem.set_u8(a[1], u8::from(with_vtable.contains(&a[0])));
        answer(a[1])
    });
}

fn world(e: &mut Engine) -> World<'_> {
    e.map(0x0126_8000, 0x1000);
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&log);
    e.register_double(ALLOCATE_SLOT, move |e, a| {
        seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
        Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        }
    });
    let seen = Rc::clone(&log);
    e.register_double(FREE_BLOCK_SLOT, move |_, a| {
        seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
        Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(FREE_ARRAY_SLOT, move |_, a| {
        seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
        Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(TEMP_FREE_ARRAY_SLOT, move |_, a| {
        seen.borrow_mut().push(format!("temp-free:{:x}", a[2]));
        Ret::default()
    });
    let heap_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
    e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
    e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
    let heap = e.mem.alloc(0x10);
    e.mem.set_u32(heap, heap_vtable);
    let temp_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(temp_vtable + 0x10, TEMP_FREE_ARRAY_SLOT);
    let temp = e.mem.alloc(0x10);
    e.mem.set_u32(temp, temp_vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, heap);
    e.mem.set_u32(router + 0xc, temp);
    e.register_double(UTILITY_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(UTILITY_ADD_REFERENCE, move |_, a| {
        seen.borrow_mut().push(format!("add:{:x}", a[0]));
        Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(UTILITY_REMOVE_REFERENCE, move |_, a| {
        seen.borrow_mut().push(format!("remove:{:x}", a[0]));
        Ret::default()
    });

    let seen = Rc::clone(&log);
    e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
        seen.borrow_mut().push(format!("more:{:x}", a[2]));
        let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
        let size = e.mem.u32(a[1] + 4);
        let block = e.mem.alloc(capacity * a[2]);
        let old = e.mem.u32(a[1]);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * a[2]);
            e.mem.write(block, &bytes);
        }
        e.mem.set_u32(a[1], block);
        e.mem.set_u32(a[1] + 8, capacity);
        Ret::default()
    });

    let seen = Rc::clone(&log);
    e.register_double(STRING_PTR_CONSTRUCT, move |e, a| {
        seen.borrow_mut().push(format!("string-new:{:x}", a[0]));
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(STRING_PTR_ASSIGN, move |e, a| {
        seen.borrow_mut()
            .push(format!("string-assign:{:x}:{:x}", a[0], a[1]));
        e.mem.set_u32(a[0], a[1]);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    let seen = Rc::clone(&log);
    e.register_double(STRING_PTR_DESTRUCT, move |_, a| {
        seen.borrow_mut().push(format!("string-drop:{:x}", a[0]));
        Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(STRING_PTR_CONSTRUCT_FROM_TEXT, move |e, a| {
        seen.borrow_mut()
            .push(format!("string-text:{:x}:{:x}", a[0], a[1]));
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(STRING_PTR_CONSTRUCT_COPY, move |e, a| {
        seen.borrow_mut()
            .push(format!("string-copy:{:x}:{:x}", a[0], a[1]));
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });

    let seen = Rc::clone(&log);
    e.register_double(UTILITY_STREAM_CONSTRUCT, move |_, a| {
        seen.borrow_mut().push("stream".to_string());
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    let seen = Rc::clone(&log);
    e.register_double(OSTREAM_APPEND_TEXT, move |e, a| {
        let text = if a[1] < 0x2000_0000 {
            format!("<{:x}>", a[1])
        } else {
            String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
        };
        seen.borrow_mut().push(format!("text:{text}"));
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    let seen = Rc::clone(&log);
    e.register_double(STREAM_APPEND_STRING_PTR, move |e, a| {
        let text = String::from_utf8_lossy(&e.mem.cstr(e.mem.u32(a[1]))).into_owned();
        seen.borrow_mut().push(format!("name:{text}"));
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    let seen = Rc::clone(&log);
    e.register_double(UTILITY_STREAM_DESTRUCT, move |_, _| {
        seen.borrow_mut().push("stream-end".to_string());
        Ret::default()
    });
    let seen = Rc::clone(&log);
    e.register_double(LOGGER_SLOT, move |_, a| {
        seen.borrow_mut()
            .push(format!("report:{:x}:{:x}:{:x}", a[1], a[2], a[5]));
        Ret::default()
    });
    let logger_vtable = e.mem.alloc(0x20);
    e.mem.set_u32(logger_vtable + 0xc, LOGGER_SLOT);
    let logger = e.mem.alloc(0x10);
    e.mem.set_u32(logger, logger_vtable);
    e.mem.set_u32(LOGGER_GLOBAL, logger);
    World { e, log }
}

fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
    let block = e.mem.alloc(bytes.len() as u32 + 1);
    e.mem.set_cstr(block, bytes);
    block
}

fn install_class_names(e: &mut Engine) {
    e.register_double(UTILITY_CLASS_GET_NAME, |_, a| answer(a[0] + 0x5000));
}

#[allow(clippy::too_many_arguments)]
fn array_native(
    e: &mut Engine,
    world: u32,
    data: u32,
    count: u32,
    stride: u32,
    member_type: u32,
    class: u32,
    tuple_size: u32,
) -> u32 {
    let this = e.mem.alloc(0x2c);
    for (offset, value) in [
        (0xc, world),
        (0x10, data),
        (0x14, count),
        (0x18, stride),
        (0x1c, member_type),
        (0x20, class),
        (0x28, tuple_size),
    ] {
        e.mem.set_u32(this + offset, value);
    }
    this
}

fn note(calls: &Calls, tag: &'static str, a: &[u32]) {
    calls.borrow_mut().push((tag, a.to_vec()));
}

fn class_scenario(rig: &mut Rig, registry_class: u32) -> Scenario {
    let worlds = install_worlds(rig);
    let cache = rig.cache();
    let name = rig.name();
    let class = rig.class_object(name, 2);
    *worlds.listing.borrow_mut() = vec![class];
    worlds.classes.borrow_mut().insert(name, class);
    let member = rig.record(&[name, name, 0, 0]);
    let patch = rig.patch(name, name, 1, 2, &[(1, member)]);
    let manager = rig.manager(cache, &[patch]);
    let uid = rig.uid(cache, name, 1);
    rig.set_map_value(manager + 0x18, uid, 0);
    let calls = Rc::clone(&rig.calls);
    rig.e.register_double(REGISTRY_FIND, move |_, a| {
        note(&calls, "registry_find", a);
        Ret {
            eax: registry_class,
            ..Ret::default()
        }
    });
    let registry = rig.object_with(&[(0x10, REGISTRY_FIND)]);
    rig.e
        .register_double(UTILITY_CLASS_GET_NAME, move |_, _| Ret {
            eax: name,
            ..Ret::default()
        });
    let out = rig.word_array(&[], 4);
    Scenario {
        worlds,
        manager,
        registry,
        out,
    }
}

fn install_worlds(rig: &mut Rig) -> PatchWorlds {
    let classes: Table = Rc::default();
    let scratch: Table = Rc::default();
    let listing: Listing = Rc::default();
    let objects: Listing = Rc::default();
    let all: Listing = Rc::default();
    let world = rig.object_with(&[(0x24, GET_CLASS), (0xc, CREATE_CLASS), (0x20, LIST_CLASSES)]);
    let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&classes));
    rig.e.register_double(GET_CLASS, move |_, a| {
        note(&c, "get_class", &a[1..]);
        Ret {
            eax: t.borrow().get(&a[1]).copied().unwrap_or(0),
            ..Ret::default()
        }
    });
    let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&classes));
    rig.e.register_double(CREATE_CLASS, move |e, a| {
        let (name, version) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        note(
            &c,
            "create_class",
            &[name, version, e.mem.u32(a[1] + 8), e.mem.u32(a[1] + 0x10)],
        );
        t.borrow_mut().insert(name, CREATED_CLASS);
        Ret::default()
    });
    let l = Rc::clone(&listing);
    rig.e.register_double(LIST_CLASSES, move |e, a| {
        fill_words(e, a[1], &l.borrow());
        Ret::default()
    });
    let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&scratch));
    rig.e.register_double(WORLD_FIND_CLASS, move |_, a| {
        note(&c, "find_class", &a[1..]);
        Ret {
            eax: t.borrow().get(&a[1]).copied().unwrap_or(0),
            ..Ret::default()
        }
    });
    let (c, t) = (Rc::clone(&rig.calls), Rc::clone(&scratch));
    rig.e.register_double(WORLD_CREATE_CLASS, move |e, a| {
        let (name, version) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        note(&c, "scratch_create", &[name, version]);
        t.borrow_mut().insert(name, SCRATCH_CLASS);
        Ret {
            eax: SCRATCH_CLASS,
            ..Ret::default()
        }
    });
    for (address, tag, source) in [
        (WORLD_FIND_OBJECTS_BY_BASE_CLASS, "find_base", &objects),
        (WORLD_FIND_OBJECTS_BY_EXACT_CLASS, "find_exact", &objects),
    ] {
        let (c, l) = (Rc::clone(&rig.calls), Rc::clone(source));
        rig.e.register_double(address, move |e, a| {
            note(&c, tag, &[a[1]]);
            fill_words(e, a[2], &l.borrow());
            Ret::default()
        });
    }
    let l = Rc::clone(&all);
    rig.e.register_double(WORLD_FIND_ALL_CLASSES, move |e, a| {
        fill_words(e, a[1], &l.borrow());
        Ret::default()
    });
    for (address, tag) in [
        (DATA_CLASS_CONSTRUCT, "class_construct"),
        (UTILITY_DATA_OBJECT_CONSTRUCT, "object_construct"),
    ] {
        let c = Rc::clone(&rig.calls);
        rig.e.register_double(address, move |e, a| {
            note(&c, tag, a);
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
    }
    rig.e.register_double(DATA_CLASS_IS_NULL, |e, a| Ret {
        eax: u32::from(e.mem.u32(a[0]) == 0),
        ..Ret::default()
    });
    let c = Rc::clone(&rig.calls);
    rig.e.register_double(OBJECT_FUNCTION, move |_, a| {
        note(&c, "object_function", a);
        Ret::default()
    });
    for (address, tag) in [
        (WORLD_RENAME_CLASS, "rename_class"),
        (WORLD_RENAME_MEMBER, "rename_member"),
        (WORLD_ADD_MEMBER, "add_member"),
        (WORLD_REMOVE_MEMBER, "remove_member"),
        (WORLD_SET_CLASS_PARENT, "set_parent"),
        (WORLD_REMOVE_CLASS, "remove_class"),
        (WORLD_SET_CLASS_VERSION, "set_version"),
        (WORLD_CAST_OBJECT, "cast_object"),
        (WORLD_WRAP_CLASS, "wrap_class"),
        (WORLD_COPY_CLASS_FROM_WORLD, "copy_class"),
        (WORLD_CONSTRUCT, "world_construct"),
        (WORLD_DESTRUCT, "world_destruct"),
        (DATA_CLASS_DESTRUCT, "class_destruct"),
        (DATA_OBJECT_DESTRUCT, "object_destruct"),
    ] {
        let c = Rc::clone(&rig.calls);
        rig.e.register_double(address, move |_, a| {
            note(&c, tag, a);
            Ret::default()
        });
    }
    PatchWorlds {
        world,
        classes,
        listing,
        objects,
        all,
    }
}

fn fill_words(e: &mut Engine, array: u32, words: &[u32]) {
    if words.is_empty() {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        return;
    }
    let data = e.mem.alloc(words.len().max(1) as u32 * 4);
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *word);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, words.len() as u32);
    e.mem.set_u32(array + 8, words.len() as u32);
}

fn shapes(f: &mut Fixture, w: &Worlds) -> Shapes {
    let names: Vec<u32> = ["Shape", "Part", "size", "part", "weight"]
        .iter()
        .map(|n| f.text(n))
        .collect();
    let weight = f.member(names[4], 2, 0, 0);
    let part = w.source_class(f, names[1], 0, vec![weight]);
    let members = vec![f.member(names[2], 2, 0, 0), f.member(names[3], 8, part, 0)];
    let class = w.source_class(f, names[0], 0, members);
    let inner = f.object(part, vec![Val::Int(99)]);
    let object = f.object(class, vec![Val::Int(5), Val::Object(inner)]);
    Shapes { class, object }
}

fn queue_engine(e: &mut Engine) {
    e.map(0x0126_8000, 0x1000);
    e.map(TLS_TABLE, 0x1000);
    e.set_global(0x0126_835c, MONITOR_INDEX);
    e.set_global(THREAD_INDEX_SLOT, THREAD_INDEX);

    e.put_vtable(
        ALLOCATOR_VTABLE,
        &[0, 0x0900_0001, 0x0900_0002, 0x0900_0003, 0x0900_0004],
    );
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.mem.set_u32(ROUTER_CELL, router);
    e.register_double(UTILITY_MEMORY_ROUTER, |e, _| {
        e.mem.u32(ROUTER_CELL).into_ret()
    });
    e.register_double(0x0900_0001, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register_double(0x0900_0002, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(0x0900_0003, |e, a| {
        let bytes = e.mem.u32(a[1]);
        e.mem.alloc(bytes).into_ret()
    });
    e.register_double(0x0900_0004, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(TLS_GET_VALUE, |e, a| {
        e.mem.u32(TLS_TABLE + 4 * a[0]).into_ret()
    });
    for address in [
        TLS_SET_VALUE,
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
        DELETE_CRITICAL_SECTION,
        SEMAPHORE_RELEASE,
        SEMAPHORE_ACQUIRE,
        SEMAPHORE_DESTRUCT,
        CRITICAL_SECTION_CONSTRUCT,
        RING_CONSTRUCT,
        HW_SETUP_DESTRUCT,
    ] {
        e.register_double(address, noop);
    }
    e.register_double(SEMAPHORE_CONSTRUCT, |_, a| a[0].into_ret());
    e.register_double(MEMORY_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });

    let stream = e.mem.alloc(0x20);
    let records = e.mem.alloc(0x60);
    e.mem.set_u32(stream + 4, records);
    // RDTSC records hold the host clock; compare the full-stream branch, as agent_world does.
    e.mem.set_u32(stream + 0xc, records);
    e.mem.set_u32(TLS_TABLE + 4 * MONITOR_INDEX, stream);
}

fn noop(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn pointers(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
    let data = e.mem.alloc(4 * capacity.max(1));
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *item);
    }
    let record = e.mem.alloc(0xc);
    e.mem.set_u32(record, data);
    e.mem.set_u32(record + 4, items.len() as u32);
    e.mem.set_u32(record + 8, capacity);
    record
}

fn install_pair_copy(e: &mut Engine) -> PairLog {
    let log: PairLog = Rc::new(RefCell::new(Vec::new()));
    let pairs = Rc::clone(&log);
    e.register_double(CLASS_ACCESSOR_COPY, move |e, a| {
        let pair = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        pairs.borrow_mut().push(pair);
        e.mem.set_u32(a[0], pair.0);
        e.mem.set_u32(a[0] + 4, pair.1);
        answer(a[0])
    });
    log
}

fn child_and_root(f: &mut Fixture) -> (u32, u32, u32, u32) {
    let child_name = f.text("Child");
    let root_name = f.text("Root");
    let v = f.text("v");
    let child_member = f.text("child");
    let data_v = f.member(v, 1, 0, 0);
    let child_class = f.class(child_name, vec![data_v]);
    let data_child = f.member(child_member, 8, child_class, 0);
    let root_class = f.class(root_name, vec![data_child]);
    let child = f.object(child_class, vec![Val::Int(42)]);
    let root = f.object(root_class, vec![Val::Object(child)]);

    let native_v = f.native_member(v, 7, 0, 0, 8, 0, 0, 4);
    let child_hk = f.native_class(child_name, 0, vec![native_v], 0x10);
    let native_child = f.native_member(child_member, 0x14, 0x19, 0, 8, child_hk, 0, 4);
    let root_hk = f.native_class(root_name, 0, vec![native_child], 0x10);
    (root, child, root_hk, child_hk)
}

fn resolving_handle(w: &mut World, own: u32, links: [[u32; 4]; 2]) -> u32 {
    w.e.register_double(GET_OBJECT_SLOT, move |_, _| Ret {
        eax: own,
        ..Ret::default()
    });
    w.e.register_double(REMOVE_LINK_SLOT, {
        let seen = Rc::clone(&w.log);
        move |e, a| {
            let name = String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned();
            seen.borrow_mut().push(format!("unlink:{name}"));
            Ret::default()
        }
    });
    w.e.register_double(GET_LINKS_SLOT, move |e, a| {
        let data = e.mem.alloc(0x20);
        for (i, record) in links.iter().enumerate() {
            for (word, value) in record.iter().enumerate() {
                e.mem
                    .set_u32(data + 0x10 * i as u32 + 4 * word as u32, *value);
            }
        }
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 4, 2);
        e.mem.set_u32(a[1] + 8, 2);
        Ret::default()
    });
    object(
        w.e,
        &[
            (0x18, GET_OBJECT_SLOT),
            (0x28, REMOVE_LINK_SLOT),
            (0x2c, GET_LINKS_SLOT),
        ],
    )
}

fn object_native(e: &mut Engine, object: u32, class: u32, world: u32) -> u32 {
    let this = e.mem.alloc(0x18);
    e.mem.set_u32(this + 0xc, object);
    e.mem.set_u32(this + 0x10, class);
    e.mem.set_u32(this + 0x14, world);
    this
}

fn copy_into(f: &mut Fixture, subtype: u8, elements: Vec<Val>) -> (u32, u32, u32) {
    let (member, dest) = array_member(f, subtype);
    let array = f.array(1, 0, elements);
    let handle = f.handle(array);
    let copier = f.copier;
    let result =
        f.e.call(0x00dc_1d30, &args![copier, dest, member, handle])
            .u32();
    (result, dest, f.e.mem.u32(dest))
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn logged(e: &mut Engine) {
    engine(e);
}

fn install_allocator(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
    e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
    e.mem.set_u32(vtable + 0x10, FREE_SIZED_DOUBLE);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    stub(e, UTILITY_MEMORY_ROUTER, router);
    e.register_double(ALLOCATE_DOUBLE, |e, a| {
        answer(if a[1] == 0xdead { 0 } else { e.mem.alloc(a[1]) })
    });
    stub(e, FREE_SLOT_DOUBLE, 0);
    stub(e, FREE_SIZED_DOUBLE, 0);
    allocator
}

fn find_container_double(e: &mut Engine, a: &[u32]) -> Ret {
    let children = e.mem.u32(a[0] + 0x30);
    Ret {
        eax: next_in(e, children, a[2]),
        ..Ret::default()
    }
}

fn find_resource_double(e: &mut Engine, a: &[u32]) -> Ret {
    let resources = e.mem.u32(a[0] + 0x38);
    Ret {
        eax: next_in(e, resources, a[3]),
        ..Ret::default()
    }
}

fn finish_hook_job(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[3], 1);
    e.mem.set_u8(a[3] + 0x10, 0);
    e.mem.set_u8(a[3] + 0x11, 3);
    e.mem.set_u8(a[3] + 0x18, 7);
    Ret::default()
}

fn reserve_double(e: &mut Engine, a: &[u32]) -> Ret {
    let block = e.mem.alloc(a[2] * 12);
    let (old, size) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
    let bytes = e.mem.bytes(old, size * 12);
    e.mem.write(block, &bytes);
    e.mem.set_u32(a[1], block);
    e.mem.set_u32(a[1] + 8, a[2]);
    Ret::default()
}

fn next_in(e: &Engine, record: u32, previous: u32) -> u32 {
    let list = e.mem.u32(record);
    let count = e.mem.u32(record + 4);
    for i in 0..count {
        let item = e.mem.u32(list + 4 * i);
        if previous == 0 {
            return item;
        }
        if item == previous && i + 1 < count {
            return e.mem.u32(list + 4 * (i + 1));
        }
    }
    0
}

fn prepare_append_ring_appends_and_wraps_the_tail(e: &mut Engine, stage: u32) -> Vec<u32> {
    queue_engine(e);
    let ring = e.mem.alloc(0x14);
    let first = make_job(e, 0, 0, 0x01);
    if stage == 0 {
        return args![ring, first].to_vec();
    }

    e.call(0x00d0_57a0, &args![ring, first]);

    e.mem.set_u32(ring + 0xc, 8);
    e.mem.set_u32(ring + 0x10, 1);
    let second = make_job(e, 0, 0, 0x02);
    args![ring, second].to_vec()
}

fn prepare_prepend_ring_prepends_and_wraps_the_head(e: &mut Engine, stage: u32) -> Vec<u32> {
    queue_engine(e);
    let ring = e.mem.alloc(0x14);
    let first = make_job(e, 0, 0, 0x01);
    if stage == 0 {
        return args![ring, first].to_vec();
    }

    e.call(0x00d0_57f0, &args![ring, first]);

    let second = make_job(e, 0, 0, 0x02);
    args![ring, second].to_vec()
}

fn prepare_a_matrix_copy_moves_64_bytes(e: &mut Engine) -> Vec<u32> {
    utility_engine(e);
    let source = e.mem.alloc(0x40);
    let destination = e.mem.alloc(0x40);
    let pattern: Vec<u8> = (0..0x40).collect();
    e.mem.write(source, &pattern);
    args![destination, source].to_vec()
}

fn prepare_array_native_as_int64_reads_the_wide_element(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let data = e.mem.alloc(16);
    e.mem.set_u64(data + 8, 0x1122_3344_5566_7788);
    let array = array_native(e, 0, data, 2, 8, 9, 0, 0);
    args![array, 1u32].to_vec()
}

fn prepare_patch_chain_head_reads_the_chain_head(e: &mut Engine, stage: u32) -> Vec<u32> {
    let rig = Rig::new(e);
    let multimap = rig.e.mem.alloc(0x1c);
    rig.set_map_value(multimap + 0xc, 0x1_0000_0002, 5);
    if stage == 0 {
        return args![multimap, 0x1_0000_0002u64].to_vec();
    }

    let _ = rig
        .e
        .call(0x00db_a210, &args![multimap, 0x1_0000_0002u64])
        .i32();
    args![multimap, 7u64].to_vec()
}

fn prepare_object_native_as_vec_returns_the_member_address(e: &mut Engine) -> Vec<u32> {
    logged(e);
    install_accessor(e);
    stub(e, ACCESSOR_GET_ADDRESS, 0x7777);
    let this = object_native(e, 0x7000, 0x6000, 0);
    args![this, 0x1234u32, 9u32].to_vec()
}

fn prepare_hk_version_patch_manager_get_uid_asks_the_cache(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let cache = rig.cache();
    let manager = rig.manager(cache, &[]);
    let (a, b) = (rig.name(), rig.name());
    if stage == 0 {
        return args![manager, a, 3u32].to_vec();
    }

    let _ = rig.e.call(0x00db_7dd0, &args![manager, a, 3u32]).u64();
    args![manager, b, 4u32].to_vec()
}

fn prepare_object_native_access_by_name_stores_the_object_and_the_name(e: &mut Engine) -> Vec<u32> {
    logged(e);
    install_accessor(e);
    let this = object_native(e, 0x7000, 0x6000, 0);
    let out = e.mem.alloc(8);
    args![this, out, 0x1234u32].to_vec()
}

fn prepare_object_native_has_member_asks_the_accessor(e: &mut Engine, stage: u32) -> Vec<u32> {
    logged(e);
    install_accessor(e);
    e.register_double(ACCESSOR_IS_OK, |e, a| {
        let name = e.mem.u32(a[0]);
        e.mem.set_u8(a[1], u8::from(name == 5));
        answer(a[1])
    });
    let this = object_native(e, 0x7000, 0x6000, 0);
    if stage == 0 {
        return args![this, 5u32].to_vec();
    }

    e.call(0x00db_bae0, &args![this, 5u32]);
    args![this, 6u32].to_vec()
}

fn prepare_initialize_job_type_fills_a_job_type_entry(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let (queue, _) = new_queue(e);
    args![queue, 2u32, 11u32, 22u32, 33u32, 44u32].to_vec()
}

fn prepare_collectors_walk_the_container_tree(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);

    w.e.register_double(0x0900_0020, find_container_double);
    w.e.register_double(0x0900_0021, find_resource_double);
    let slots = [(0x34, 0x0900_0020), (0x20, 0x0900_0021)];
    let c1 = object(w.e, &slots);
    let c2 = object(w.e, &slots);
    let root = object(w.e, &slots);
    let kids = pointers(w.e, &[c1, c2], 2);
    let none = pointers(w.e, &[], 1);
    w.e.mem.set_u32(root + 0x30, kids);
    w.e.mem.set_u32(c1 + 0x30, none);
    w.e.mem.set_u32(c2 + 0x30, none);
    let resources = pointers(w.e, &[0xe1, 0xe2], 2);
    let r1 = pointers(w.e, &[0xe3], 1);
    let empty = pointers(w.e, &[], 1);
    w.e.mem.set_u32(root + 0x38, resources);
    w.e.mem.set_u32(c1 + 0x38, r1);
    w.e.mem.set_u32(c2 + 0x38, empty);

    let array = pointers(w.e, &[], 8);
    if stage == 0 {
        return args![root, array].to_vec();
    }

    w.e.call(0x00e2_e2e0, &args![root, array]);
    let list = w.e.mem.u32(array);
    let _found: Vec<u32> = (0..w.e.mem.u32(array + 4))
        .map(|i| w.e.mem.u32(list + 4 * i))
        .collect();

    let array = pointers(w.e, &[], 8);
    if stage == 1 {
        return args![root, array].to_vec();
    }

    w.e.call(0x00e2_e380, &args![root, array]);
    let list = w.e.mem.u32(array);
    let _found: Vec<u32> = (0..w.e.mem.u32(array + 4))
        .map(|i| w.e.mem.u32(list + 4 * i))
        .collect();

    let full = pointers(w.e, &[7], 1);
    args![c1, full].to_vec()
}

fn prepare_add_job_queue_locked_puts_the_job_on_the_front_or_back_and_wakes_its_queue(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = new_queue(e);
    semaphore_table(e, queue, 6);
    e.mem.set_u32(queue + 0x30, 2);
    e.mem.set_u16(data + 0x22 + 2 * 5, 1);

    let job = make_job(e, 0, 3, 0xaa);
    if stage == 0 {
        return args![queue, data, job, 1u32].to_vec();
    }

    e.call(0x00d0_4b00, &args![queue, data, job, 1u32]);
    let _ = ring(data, 5);

    let job = make_job(e, 0, 3, 0xbb);
    args![queue, data, job, 0u32].to_vec()
}

fn prepare_clear_and_remove_external_links(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    w.e.register_double(UTILITY_STRING_COMPARE, |e, a| {
        let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
        Ret {
            eax: u32::from(x != y),
            ..Ret::default()
        }
    });
    let this = w.e.mem.alloc(0x40);
    let data = w.e.mem.alloc(0x18);
    let names: Vec<u32> = [&b"one"[..], b"two", b"three"]
        .iter()
        .map(|n| text(w.e, n))
        .collect();
    for (i, name) in names.iter().enumerate() {
        w.e.mem.set_u32(data + 8 * i as u32, *name | 1);
        w.e.mem.set_u32(data + 8 * i as u32 + 4, 0x100 + i as u32);
    }
    w.e.mem.set_u32(this + 0x10, data);
    w.e.mem.set_u32(this + 0x14, 3);

    let one = text(w.e, b"one");
    if stage == 0 {
        return args![this, one].to_vec();
    }

    w.e.call(0x00e2_e430, &args![this, one]);

    w.log.borrow_mut().clear();
    let unknown = text(w.e, b"zzz");
    if stage == 1 {
        return args![this, unknown].to_vec();
    }

    w.e.call(0x00e2_e430, &args![this, unknown]);

    let two = text(w.e, b"two");
    if stage == 2 {
        return args![this, two].to_vec();
    }

    w.e.call(0x00e2_e430, &args![this, two]);

    w.log.borrow_mut().clear();
    args![this].to_vec()
}

fn prepare_find_patch_record_finds_a_record_by_its_first_two_words(e: &mut Engine) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let array = rig.record_array(&[[1, 2, 3, 0], [4, 5, 6, 0]], 4);
    let _ = |rig: &mut Rig, a: u32, b: u32| {
        let key = rig.record(&[a, b, 0, 0]);
        rig.e.call(0x00db_a230, &args![array, key]).bool()
    };

    let empty = rig.record_array(&[], 4);
    let key = rig.record(&[1, 2, 0, 0]);
    args![empty, key].to_vec()
}

fn prepare_uid_from_class_version_get_numbers_the_interned_names(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let cache = rig.cache();
    rig.e.mem.set_u32(cache + 0x18, 1);
    let (a, b) = (rig.name(), rig.name());
    if stage == 0 {
        return args![cache, a, 3u32].to_vec();
    }

    let _ = rig.e.call(0x00db_7d60, &args![cache, a, 3u32]).u64();
    if stage == 1 {
        return args![cache, b, 5u32].to_vec();
    }

    let _ = rig.e.call(0x00db_7d60, &args![cache, b, 5u32]).u64();
    args![cache, a, 9u32].to_vec()
}

fn prepare_array_native_as_real_reads_floats_and_halves(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let data = e.mem.alloc(16);
    e.mem.set_f32(data, 1.5);
    e.mem.set_u32(data + 4, 0x7f80_0001);
    e.mem.set_u16(data + 8, 0x3fc0);
    e.mem.set_u16(data + 10, 0xbf80);
    let float_array = array_native(e, 0, data, 2, 4, 0xb, 0, 0);
    if stage == 0 {
        return args![float_array, 0u32].to_vec();
    }

    e.call(0x00db_bca0, &args![float_array, 0u32]);
    if stage == 1 {
        return args![float_array, 1u32].to_vec();
    }

    let _ = e.call(0x00db_bca0, &args![float_array, 1u32]).f32();

    let half_array = array_native(e, 0, data + 8, 2, 2, 0x20, 0, 0);
    if stage == 2 {
        return args![half_array, 0u32].to_vec();
    }

    e.call(0x00db_bca0, &args![half_array, 0u32]);
    if stage == 3 {
        return args![half_array, 1u32].to_vec();
    }

    e.call(0x00db_bca0, &args![half_array, 1u32]);
    let other = array_native(e, 0, data, 2, 4, 0xc, 0, 0);
    args![other, 0u32].to_vec()
}

fn prepare_the_small_map_inserts_looks_up_clears_and_resizes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    utility_engine(e);
    let (_, blocks) = install_router(e);
    let map = new_map(e);
    if stage == 0 {
        return args![map, blocks, 0x100u32, 1u32, 11u32].to_vec();
    }

    e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 11u32]);

    if stage == 1 {
        return args![map, 0x100u32, 1, 99].to_vec();
    }

    e.call(0x00dc_36b0, &args![map, 0x100u32, 1, 99]);
    if stage == 2 {
        return args![map, 0x100u32, 2, 99].to_vec();
    }

    e.call(0x00dc_36b0, &args![map, 0x100u32, 2, 99]);
    if stage == 3 {
        return args![map, blocks, 0x100u32, 1u32, 12u32].to_vec();
    }

    e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 12u32]);
    if stage == 4 {
        return args![map, 0x100u32, 1, 99].to_vec();
    }

    e.call(0x00dc_36b0, &args![map, 0x100u32, 1, 99]);

    for high in 2..=5u32 {
        e.call(0x00dc_3600, &args![map, blocks, 0x100u32, high, high * 10]);
    }

    for high in 2..=5u32 {
        e.call(0x00dc_36b0, &args![map, 0x100u32, high, 0]);
    }

    let _ = e.mem.u32(map);
    e.call(0x00dc_38f0, &args![map]);
    if stage == 5 {
        return args![map, 0x100u32, 2, 0].to_vec();
    }

    e.call(0x00dc_36b0, &args![map, 0x100u32, 2, 0]);
    for _slot in 0..16 {}
    e.call(0x00dc_3b60, &args![map, blocks]);

    e.mem.set_i32(map + 8, 0);
    args![map, 0x100u32, 1, 77].to_vec()
}

fn prepare_the_small_map_resizes_by_the_requested_count(e: &mut Engine, stage: u32) -> Vec<u32> {
    for (count, _slots) in [(0, 8u32), (4, 8), (5, 16), (8, 16), (9, 32)] {
        utility_engine(e);
        let (_, blocks) = install_router(e);
        let map = new_map(e);
        e.call(0x00dc_3cc0, &args![map, blocks, count]);
    }

    utility_engine(e);
    let (_, blocks) = install_router(e);
    let map = new_map(e);
    if stage == 0 {
        return args![map, blocks, 3i32].to_vec();
    }

    e.call(0x00dc_3bf0, &args![map, blocks, 3i32]);
    if stage == 1 {
        return args![map, blocks, 0x40u32, 1u32, 5u32].to_vec();
    }

    e.call(0x00dc_3600, &args![map, blocks, 0x40u32, 1u32, 5u32]);
    e.mem.set_u32(map + 4, 0x8000_0001);
    let _ = calls(e, ALLOCATOR_BLOCKS + 8).len();
    if stage == 2 {
        return args![map, blocks, 16i32].to_vec();
    }

    e.call(0x00dc_3bf0, &args![map, blocks, 16i32]);

    args![map, 0x40u32, 1u32, 0u32].to_vec()
}

fn prepare_hk_serialize_multi_map_u64_insert_chains_the_entries(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let multimap = rig.multimap();
    let key = 0x7_0000_0001u64;
    let (first, second) = (rig.record(&[7]), rig.record(&[9]));
    if stage == 0 {
        return args![multimap, key, first].to_vec();
    }

    rig.e.call(0x00db_a360, &args![multimap, key, first]);
    args![multimap, key, second].to_vec()
}

fn prepare_recompute_orders_the_patches_after_their_dependencies(e: &mut Engine) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let cache = rig.cache();
    let (a, b) = (rig.name(), rig.name());
    let dependency = rig.record(&[b, 2]);
    let p0 = rig.patch(a, a, 1, 2, &[(6, dependency)]);
    let p1 = rig.patch(b, b, 1, 2, &[]);
    let manager = rig.manager(cache, &[p0, p1]);
    args![manager].to_vec()
}

fn prepare_recompute_reports_invalid_and_repeated_patches(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let cache = rig.cache();
    let bad = rig.patch(0, 0, NONE, NONE, &[]);
    let manager = rig.manager(cache, &[bad]);
    if stage == 0 {
        return args![manager].to_vec();
    }

    e.call(0x00db_8670, &args![manager]);

    let mut rig = Rig::new(e);
    let cache = rig.cache();
    let a = rig.name();
    let first = rig.patch(0, a, NONE, 1, &[]);
    let second = rig.patch(0, a, NONE, 1, &[]);
    let manager = rig.manager(cache, &[first, second]);
    if stage == 1 {
        return args![manager].to_vec();
    }

    e.call(0x00db_8670, &args![manager]);

    let mut rig = Rig::new(e);
    let cache = rig.cache();
    let a = rig.name();
    let first = rig.patch(a, a, 1, 2, &[]);
    let second = rig.patch(a, a, 1, 3, &[]);
    let manager = rig.manager(cache, &[first, second]);
    args![manager].to_vec()
}

fn prepare_recompute_relates_a_creating_patch_to_the_patches_that_retire_its_name(
    e: &mut Engine,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let cache = rig.cache();
    let a = rig.name();

    let retire = rig.patch(a, 0, 1, NONE, &[]);
    let create = rig.patch(0, a, NONE, 2, &[]);
    let manager = rig.manager(cache, &[create, retire]);
    args![manager].to_vec()
}

fn prepare_finish_add_and_get_next_job_adds_the_job_then_finds_one(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    e.mem.set_u16(data + 2 * 7, 3);

    let added = make_job(e, 0, 3, 0x99);
    args![queue, 7u32, 1u32, added, 0u32].to_vec()
}

fn prepare_container_try_to_resolve_links_visits_every_resource(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    w.e.register_double(0x0900_0020, find_container_double);
    w.e.register_double(0x0900_0021, find_resource_double);
    w.e.register_double(RESOLVE_SLOT, {
        let seen = Rc::clone(&w.log);
        move |_, a| {
            seen.borrow_mut().push(format!("resolve:{:x}", a[1]));
            Ret::default()
        }
    });
    let root = object(w.e, &[(0x34, 0x0900_0020), (0x20, 0x0900_0021)]);
    let first = object(w.e, &[(0x34, RESOLVE_SLOT)]);
    let second = object(w.e, &[(0x34, RESOLVE_SLOT)]);
    let none = pointers(w.e, &[], 1);
    let resources = pointers(w.e, &[first, second], 2);
    w.e.mem.set_u32(root + 0x30, none);
    w.e.mem.set_u32(root + 0x38, resources);
    args![root, 0x5555u32].to_vec()
}

fn prepare_process_all_jobs_runs_each_job_by_its_type_table(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let (queue, _data) = queue_with_one_job(e);

    let table = e.mem.alloc(8);
    e.mem.set_u32(table, JOB_FUNCTION);
    e.mem.set_u32(queue + (2 + 0xf) * 0x10, table);
    e.register_double(JOB_FUNCTION, |_, _| Ret {
        eax: 5,
        ..Ret::default()
    });
    args![queue].to_vec()
}

fn prepare_process_all_jobs_returns_what_the_fetch_answers_when_no_job_is_left(
    e: &mut Engine,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    e.mem.set_u32(ring(data, 3) + 0x10, 0);
    args![queue].to_vec()
}

fn prepare_uid_from_class_version_destructor_frees_the_interned_strings(
    e: &mut Engine,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let cache = rig.cache();
    rig.e.mem.set_u32(cache + 0x14, 2);
    rig.install_iteration(&[0x100, 0x200]);
    let _ = rig.e.mem.u32(cache + 0x10);
    args![cache].to_vec()
}

fn prepare_destroy_resource_and_container_remove_one_entry(e: &mut Engine, stage: u32) -> Vec<u32> {
    let w = world(e);
    let this = w.e.mem.alloc(0x40);
    let resources = pointers(w.e, &[0x1000, 0x2000, 0x3000], 4);
    w.e.mem.set_u32(this + 0x10, w.e.mem.u32(resources));
    w.e.mem.set_u32(this + 0x14, 3);
    if stage == 0 {
        return args![this, 0x2000u32].to_vec();
    }

    w.e.call(0x00e2_e670, &args![this, 0x2000u32]);
    let _ = w.e.mem.u32(this + 0x10);

    w.log.borrow_mut().clear();
    if stage == 1 {
        return args![this, 0x9000u32].to_vec();
    }

    w.e.call(0x00e2_e670, &args![this, 0x9000u32]);

    w.log.borrow_mut().clear();
    let containers = pointers(w.e, &[0xa000, 0xb000, 0xc000], 4);
    w.e.mem.set_u32(this + 0x1c, w.e.mem.u32(containers));
    w.e.mem.set_u32(this + 0x20, 3);
    args![this, 0xa000u32].to_vec()
}

fn prepare_finish_job_puts_the_hook_job_back_and_counts_the_finished_one_off(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = new_queue(e);
    semaphore_table(e, queue, 1);
    e.mem.set_u32(queue + 0x20, FINISH_HOOK);
    e.register_double(FINISH_HOOK, finish_hook_job);
    e.mem.set_u16(data + 2 * 4, 5);
    let finished = make_job(e, 0, 4, 0);
    if stage == 0 {
        return args![queue, finished, 0u32].to_vec();
    }

    e.call(0x00d0_4d80, &args![queue, finished, 0u32]);

    if stage == 1 {
        return args![queue, finished, 1u32].to_vec();
    }

    e.call(0x00d0_4d80, &args![queue, finished, 1u32]);

    e.register_double(FINISH_HOOK, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    args![queue, finished, 0u32].to_vec()
}

fn prepare_try_to_resolve_links_stores_targets_and_stops_at_its_own_object(
    e: &mut Engine,
) -> Vec<u32> {
    let mut w = world(e);
    install_class_doubles(w.e);
    let base_class = w.e.mem.alloc(8);
    let derived_class = w.e.mem.alloc(8);
    w.e.mem.set_u32(derived_class + 4, base_class);

    let mut members = Vec::new();
    let mut cells = Vec::new();
    for name in [&b"first"[..], b"second"] {
        let member = w.e.mem.alloc(8);
        let name = text(w.e, name);
        w.e.mem.set_u32(member, name);
        w.e.mem.set_u32(member + 4, base_class);
        let cell = w.e.mem.alloc(8);
        members.push(member);
        cells.push(cell);
    }

    let target = |w: &mut World, object: u32, class: u32| {
        let record = w.e.mem.alloc(8);
        w.e.mem.set_u32(record, object);
        w.e.mem.set_u32(record + 4, class);
        record
    };
    let own = w.e.mem.alloc(8);
    let other = w.e.mem.alloc(8);
    let target_a = target(&mut w, other, derived_class);
    let target_b = target(&mut w, own, base_class);
    let handle = resolving_handle(
        &mut w,
        own,
        [
            [0, target_b, cells[0], members[0]],
            [0, target_a, cells[1], members[1]],
        ],
    );
    let resolver = resolver(&mut w);
    args![handle, resolver].to_vec()
}

fn prepare_try_to_resolve_links_reports_a_class_mismatch_and_goes_on(e: &mut Engine) -> Vec<u32> {
    let mut w = world(e);
    install_class_doubles(w.e);
    let member_class = w.e.mem.alloc(8);
    let other_class = w.e.mem.alloc(8);
    let name_a = text(w.e, b"MemberClass");
    let name_b = text(w.e, b"OtherClass");
    w.e.mem.set_u32(member_class, name_a);
    w.e.mem.set_u32(other_class, name_b);
    let member = w.e.mem.alloc(8);
    let member_name = text(w.e, b"m");
    w.e.mem.set_u32(member, member_name);
    w.e.mem.set_u32(member + 4, member_class);
    let cell = w.e.mem.alloc(8);
    let found = w.e.mem.alloc(8);
    let record = w.e.mem.alloc(8);
    w.e.mem.set_u32(record, found);
    w.e.mem.set_u32(record + 4, other_class);
    let own = w.e.mem.alloc(8);
    let handle = resolving_handle(
        &mut w,
        own,
        [[0, record, cell, member], [0, 0, cell, member]],
    );
    let resolver = resolver(&mut w);
    args![handle, resolver].to_vec()
}

fn prepare_add_job_batch_adds_every_job_between_monitor_records(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = new_queue(e);
    semaphore_table(e, queue, 2);
    e.mem.set_u16(data + 0x22 + 2, 1);
    let jobs = [make_job(e, 0, 1, 0x11), make_job(e, 0, 0, 0x22)];
    let array = e.mem.alloc(8);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, jobs[0]);
    e.mem.set_u32(list + 4, jobs[1]);
    e.mem.set_u32(array, list);
    e.mem.set_u32(array + 4, 2);
    if stage == 0 {
        return args![queue, array, 1u32].to_vec();
    }

    e.call(0x00d0_4bd0, &args![queue, array, 1u32]);

    args![queue, array, 0u32].to_vec()
}

fn prepare_get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(
    e: &mut Engine,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    e.register_double(FINISH_HOOK, |e, a| {
        e.mem.set_u32(a[3], 0);
        e.mem.set_u8(a[3] + 0x11, 3);
        Ret::default()
    });
    e.mem.set_u16(data + 2 * 6, 2);
    let finished = make_job(e, 0, 6, 0);
    let out = e.mem.alloc(JOB_BYTES);
    args![queue, finished, out, 0u32].to_vec()
}

fn prepare_apply_patches_prepares_and_applies_then_releases_the_registry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    rig.install_iteration(&[]);
    for (address, tag) in [
        (UTILITY_ADD_REFERENCE, "add_ref"),
        (UTILITY_REMOVE_REFERENCE, "remove_ref"),
    ] {
        let calls = Rc::clone(&rig.calls);
        rig.e.register_double(address, move |_, a| {
            note(&calls, tag, a);
            Ret::default()
        });
    }
    let cache = rig.cache();
    let manager = rig.manager(cache, &[]);
    let registry = rig.e.mem.alloc(8);
    if stage == 0 {
        return args![manager, worlds.world, registry].to_vec();
    }

    let _got = rig
        .e
        .call(0x00db_a0d0, &args![manager, worlds.world, registry])
        .u32();

    rig.clear_calls();
    let found = rig.e.mem.alloc(8);
    rig.e.register_double(0x0900_0600, move |_, _| Ret {
        eax: found,
        ..Ret::default()
    });
    let global = rig.object_with(&[(0x10, 0x0900_0600)]);
    rig.e.mem.set_u32(0x0126_8b08, global);
    if stage == 1 {
        return args![manager, worlds.world, 0u32].to_vec();
    }

    let _ = rig
        .e
        .call(0x00db_a0d0, &args![manager, worlds.world, 0u32])
        .u32();

    rig.clear_calls();
    let bad = rig.patch(0, 0, NONE, NONE, &[]);
    let broken = rig.manager(cache, &[bad]);
    args![broken, worlds.world, registry].to_vec()
}

fn prepare_world_destructor_deletes_the_cached_classes_and_clears_the_registries(
    e: &mut Engine,
) -> Vec<u32> {
    logged(e);
    stub(e, STRING_MAP_GET_ITERATOR, 1);
    e.register_double(STRING_MAP_IS_VALID, |e, a| {
        e.mem.set_u8(a[1], u8::from(a[2] <= 2));
        Ret::default()
    });
    let class = object_with(e, &[(0, SLOT_DOUBLE)]);
    stub(e, SLOT_DOUBLE, 0);
    e.register_double(STRING_MAP_GET_VALUE, move |_, a| {
        answer(if a[1] == 1 { class } else { 0 })
    });
    e.register_double(STRING_MAP_GET_NEXT, |_, a| answer(a[1] + 1));
    stub(e, STRING_MAP_DESTRUCT, 0);
    stub(e, UTILITY_REMOVE_REFERENCE, 0);
    let this = e.mem.alloc(0x28);
    e.mem.set_u32(this + 8, 0x1111);
    e.mem.set_u32(this + 0xc, 0x2222);
    args![this].to_vec()
}

fn prepare_insert_patch_record_inserts_a_record_in_order(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let array = rig.record_array(&[], 2);
    let key = [5u32, 3, 9, 4][0];

    let item = rig.record(&[key * 10, 0, key, 0]);
    if stage == 0 {
        return args![array, item].to_vec();
    }

    rig.e.call(0x00db_a4d0, &args![array, item]);

    let key = [5u32, 3, 9, 4][1];

    let item = rig.record(&[key * 10, 0, key, 0]);
    if stage == 1 {
        return args![array, item].to_vec();
    }

    rig.e.call(0x00db_a4d0, &args![array, item]);

    let key = [5u32, 3, 9, 4][2];

    let item = rig.record(&[key * 10, 0, key, 0]);
    if stage == 2 {
        return args![array, item].to_vec();
    }

    rig.e.call(0x00db_a4d0, &args![array, item]);

    let key = [5u32, 3, 9, 4][3];

    let item = rig.record(&[key * 10, 0, key, 0]);
    args![array, item].to_vec()
}

fn prepare_handle_constructors_and_destructor(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let this = w.e.mem.alloc(0x40);

    w.e.call(0x00e2_e9e0, &args![this]);

    w.log.borrow_mut().clear();
    let other = w.e.mem.alloc(0x40);
    w.e.call(0x00e2_ea20, &args![other, 0xabcdu32]);

    w.log.borrow_mut().clear();
    let data = w.e.mem.alloc(0x10);
    w.e.mem.set_u32(this + 8, 0x6000);
    w.e.mem.set_u32(this + 0x10, data);
    w.e.mem.set_u32(this + 0x14, 2);
    w.e.mem.set_u32(this + 0x18, 2);
    args![this].to_vec()
}

fn prepare_create_container_returns_an_existing_one_or_makes_a_new_one(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = world(e);
    w.e.register_double(FIND_CONTAINER_SLOT, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0x30) * u32::from(a[1] == 0x77),
        ..Ret::default()
    });
    let this = object(w.e, &[(0x34, FIND_CONTAINER_SLOT)]);
    w.e.mem.set_u32(this + 0x30, 0x4321);
    if stage == 0 {
        return args![this, 0x77u32].to_vec();
    }

    e.call(0x00e2_efe0, &args![this, 0x77u32]);
    args![this, 0x88u32].to_vec()
}

fn prepare_the_data_type_comes_from_the_member_type_and_subtype(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    utility_engine(e);
    for (n, value) in MEMBER_TYPES.iter().enumerate() {
        e.set_global(MEMBER_TYPE_TABLE + 4 * n as u32, *value);
    }

    let members: Shared<Vec<u8>> = Rc::new(RefCell::new(Vec::new()));
    let types = Rc::clone(&members);
    e.register_double(UTILITY_CLASS_GET_NUM_MEMBERS, move |_, _| {
        ret(types.borrow().len() as u32)
    });
    let records = Rc::clone(&members);
    e.register_double(UTILITY_CLASS_GET_MEMBER, move |e, a| {
        let record = e.mem.alloc(0x18);
        e.mem.set_u8(record + 0xc, records.borrow()[a[1] as usize]);
        ret(record)
    });
    if stage == 0 {
        return args![1, 0, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![1, 0, 0x5000u32, 0]);
    if stage == 1 {
        return args![0xb, 0, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0xb, 0, 0x5000u32, 0]);
    if stage == 2 {
        return args![0x18, 0xb, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x18, 0xb, 0x5000u32, 0]);
    if stage == 3 {
        return args![0x1f, 0xb, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x1f, 0xb, 0x5000u32, 0]);
    if stage == 4 {
        return args![1, 0, 0x5000u32, 1].to_vec();
    }

    e.call(0x00dc_1c50, &args![1, 0, 0x5000u32, 1]);
    if stage == 5 {
        return args![0x16, 7, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 7, 0x5000u32, 0]);
    if stage == 6 {
        return args![0x16, 4, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 4, 0x5000u32, 0]);
    if stage == 7 {
        return args![0x16, 0x22, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 0x22, 0x5000u32, 0]);
    if stage == 8 {
        return args![0x16, 0, 0x5000u32, 5].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 0, 0x5000u32, 5]);

    *members.borrow_mut() = vec![7, 8];
    if stage == 9 {
        return args![0x16, 0x19, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 0x19, 0x5000u32, 0]);
    *members.borrow_mut() = vec![];
    if stage == 10 {
        return args![0x16, 0x19, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 0x19, 0x5000u32, 0]);
    let kind = [0x16u8, 0x1a, 0x1b][0];

    *members.borrow_mut() = vec![7, kind];
    if stage == 11 {
        return args![0x16, 0x19, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 0x19, 0x5000u32, 0]);

    let kind = [0x16u8, 0x1a, 0x1b][1];

    *members.borrow_mut() = vec![7, kind];
    if stage == 12 {
        return args![0x16, 0x19, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 0x19, 0x5000u32, 0]);

    let kind = [0x16u8, 0x1a, 0x1b][2];

    *members.borrow_mut() = vec![7, kind];
    if stage == 13 {
        return args![0x16, 0x19, 0x5000u32, 0].to_vec();
    }

    e.call(0x00dc_1c50, &args![0x16, 0x19, 0x5000u32, 0]);

    *members.borrow_mut() = vec![0x1c, 0x19];
    args![0x16, 0x19, 0x5000u32, 0].to_vec()
}

fn prepare_container_constructors_and_destructor(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let this = w.e.mem.alloc(0x40);
    w.e.call(0x00e2_eb70, &args![this, 0x4242u32]);

    w.log.borrow_mut().clear();
    let other = w.e.mem.alloc(0x40);
    let child_a = w.e.mem.alloc(0x20);
    let child_b = w.e.mem.alloc(0x20);
    let children = pointers(w.e, &[child_a, child_b], 2);
    w.e.mem.set_u32(other + 0x1c, w.e.mem.u32(children));
    w.e.mem.set_u32(other + 0x20, 2);
    w.e.call(0x00e2_ebc0, &args![other, 0x9999u32]);

    w.e.mem.set_u32(child_a + 0xc, 0);
    w.e.call(0x00e2_ebc0, &args![other, 0u32]);

    w.log.borrow_mut().clear();
    let resources = pointers(w.e, &[0x5000, 0], 2);
    w.e.mem.set_u32(this + 0x10, w.e.mem.u32(resources));
    w.e.mem.set_u32(this + 0x14, 2);
    w.e.mem.set_u32(this + 0x18, 2);
    let kids = pointers(w.e, &[0x6000], 1);
    w.e.mem.set_u32(this + 0x1c, w.e.mem.u32(kids));
    w.e.mem.set_u32(this + 0x20, 1);
    w.e.mem.set_u32(this + 0x24, 1);
    args![this].to_vec()
}

fn prepare_world_constructor_takes_both_registries_from_the_singleton(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    logged(e);
    stub(e, STRING_MAP_CONSTRUCT, 0);
    stub(e, UTILITY_ADD_REFERENCE, 0);
    stub(e, UTILITY_REMOVE_REFERENCE, 0);
    let singleton = object_with(e, &[(0x10, SLOT_DOUBLE), (0x14, OTHER_SLOT_DOUBLE)]);
    e.mem.set_u32(REGISTRY_SINGLETON, singleton);
    stub(e, SLOT_DOUBLE, 0xaaa0);
    stub(e, OTHER_SLOT_DOUBLE, 0xbbb0);
    let this = e.mem.alloc(0x28);
    e.mem.set_u32(this + 8, 0x1111);
    e.mem.set_u32(this + 0xc, 0x2222);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00db_b360, &args![this]);

    stub(e, SLOT_DOUBLE, 0);
    stub(e, OTHER_SLOT_DOUBLE, 0);
    args![this].to_vec()
}

fn prepare_impl_create_wraps_a_known_pair(e: &mut Engine) -> Vec<u32> {
    logged(e);
    install_allocator(e);
    install_reporting(e);
    install_class_names(e);
    let _ = install_pair_copy(e);
    let world = object_with(e, &[(0x24, FIND_CLASS_DOUBLE)]);
    let found = e.mem.alloc(0x20);
    e.mem.set_u32(found + 0xc, 0x6000);
    stub(e, FIND_CLASS_DOUBLE, found);
    let pair = e.mem.alloc(8);
    e.mem.set_u32(pair, 0x7000);
    e.mem.set_u32(pair + 4, 0x5000);
    args![world, pair].to_vec()
}

fn prepare_impl_create_without_a_class_does_not_look_one_up(e: &mut Engine) -> Vec<u32> {
    logged(e);
    install_allocator(e);
    install_reporting(e);
    let _ = install_pair_copy(e);
    let world = object_with(e, &[(0x24, FIND_CLASS_DOUBLE)]);
    stub(e, FIND_CLASS_DOUBLE, 0);
    let pair = e.mem.alloc(8);
    e.mem.set_u32(pair, 0x7000);
    args![world, pair].to_vec()
}

fn prepare_impl_create_reports_and_clears_an_unregistered_class(e: &mut Engine) -> Vec<u32> {
    logged(e);
    install_allocator(e);
    install_reporting(e);
    install_class_names(e);
    let _ = install_pair_copy(e);
    let world = object_with(e, &[(0x24, FIND_CLASS_DOUBLE)]);
    stub(e, FIND_CLASS_DOUBLE, 0);
    let pair = e.mem.alloc(8);
    e.mem.set_u32(pair, 0x7000);
    e.mem.set_u32(pair + 4, 0x5000);
    args![world, pair].to_vec()
}

fn prepare_the_large_map_resizes_by_the_requested_count(e: &mut Engine) -> Vec<u32> {
    for (count, _slots) in [(0, 8u32), (5, 16), (9, 32)] {
        utility_engine(e);
        let (_, blocks) = install_router(e);
        let map = new_map(e);
        e.call(0x00dc_3bd0, &args![map, blocks, count]);
    }

    utility_engine(e);
    let (_, blocks) = install_router(e);
    let map = new_map(e);
    e.call(0x00dc_3740, &args![map, blocks, 0x40u32, 1u32, 7u32, 8u32]);
    let _ = e.mem.u32(map);
    args![map, blocks, 3i32].to_vec()
}

fn prepare_the_destructor_body_frees_the_rings_semaphores_rules_and_section(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    queue_engine(e);
    e.register_double(THREAD_COUNT_QUERY, |e, a| {
        e.mem.set_u32(a[0], 1);
        Ret::default()
    });
    let queue = e.mem.alloc(QUEUE_BYTES);
    let setup = e.mem.alloc(0x20);
    e.mem.set_u32(setup + 0x14, EMPTY_CAPACITY);
    e.mem.set_u32(setup + 0x18, 1);
    if stage == 0 {
        return args![queue, setup].to_vec();
    }

    e.call(0x00d0_5490, &args![queue, setup]);
    let data = e.mem.u32(queue + 0x18);
    let _buffers: Vec<u32> = (0..16).map(|i| e.mem.u32(ring(data, i))).collect();
    let _ = e.mem.u32(queue + 0x78);

    args![queue].to_vec()
}

fn prepare_an_object_has_every_member_copied_into_a_destination_object(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let w = install_clone(&mut f);
    let shape = shapes(&mut f, &w);

    let source_handle = f.handle(shape.object);
    if stage == 0 {
        return args![
            w.cloner,
            f.model.borrow().classes[shape.class as usize - 1].name
        ]
        .to_vec();
    }

    let class =
        f.e.call(
            0x00dc_5440,
            &args![
                w.cloner,
                f.model.borrow().classes[shape.class as usize - 1].name
            ],
        )
        .u32();
    let destination = f.object(class, vec![Val::Int(0), Val::Int(0)]);
    let destination_handle = f.handle(destination);
    args![w.cloner, destination_handle, source_handle].to_vec()
}

fn prepare_wake_job_queue_wakes_the_queue_with_jobs_and_a_waiting_thread(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = new_queue(e);
    semaphore_table(e, queue, 3);
    e.mem.set_u32(queue + 0x4c, 0);
    e.mem.set_u32(queue + 0x50, 2);
    e.mem.set_u32(queue + 0x34, 3);

    e.mem.set_u32(ring(data, 1) + 0x10, 2);
    e.mem.set_u16(data + 0x22 + 2, 1);
    if stage == 0 {
        return args![queue, data].to_vec();
    }

    e.call(0x00d0_48e0, &args![queue, data]);

    e.mem.set_u16(data + 0x22 + 4, 1);
    if stage == 1 {
        return args![queue, data].to_vec();
    }

    e.call(0x00d0_48e0, &args![queue, data]);

    e.mem.set_u32(ring(data, 1) + 0x10, 0);
    e.mem.set_u16(data + 0x22 + 4, 1);
    if stage == 2 {
        return args![queue, data].to_vec();
    }

    e.call(0x00d0_48e0, &args![queue, data]);

    e.mem.set_u32(ring(data, 2) + 0x10, 1);
    args![queue, data].to_vec()
}

fn prepare_collecting_a_class_reaches_what_it_depends_on(e: &mut Engine, stage: u32) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    let cache = rig.cache();
    let (a, b) = (rig.name(), rig.name());
    let dependency = rig.record(&[b, 2]);
    let pa = rig.patch(0, a, NONE, 1, &[(6, dependency)]);
    let pb = rig.patch(0, b, NONE, 2, &[]);
    let manager = rig.manager(cache, &[pa, pb]);
    let (ua, ub) = (rig.uid(cache, a, 1), rig.uid(cache, b, 2));
    let new_classes = rig.record(&[0, 0, 3]);
    rig.set_map_value(new_classes, ua, 0);
    rig.set_map_value(new_classes, ub, 1);
    let states = rig.record(&[0, 0, 3]);
    let collected = rig.record_array(&[], 4);
    if stage == 0 {
        return args![
            collected,
            a,
            1u32,
            worlds.world,
            manager,
            new_classes,
            states
        ]
        .to_vec();
    }

    rig.e.call(
        0x00db_94b0,
        &args![
            collected,
            a,
            1u32,
            worlds.world,
            manager,
            new_classes,
            states
        ],
    );
    let data = rig.e.mem.u32(collected);
    let _record = |i: u32| -> Vec<u32> {
        (0..3)
            .map(|j| rig.e.mem.u32(data + 16 * i + 4 * j))
            .collect()
    };

    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    let cache = rig.cache();
    let a = rig.name();
    let known = rig.class_object(a, 1);
    worlds.classes.borrow_mut().insert(a, known);
    let pa = rig.patch(0, a, NONE, 1, &[]);
    let pb = rig.patch(0, a, NONE, 2, &[]);
    let manager = rig.manager(cache, &[pa, pb]);
    let ua = rig.uid(cache, a, 1);
    rig.set_map_value(manager + 0x18, ua, 1);
    let new_classes = rig.record(&[0, 0, 3]);
    rig.set_map_value(new_classes, ua, 0);
    let states = rig.record(&[0, 0, 3]);
    let collected = rig.record_array(&[], 4);
    if stage == 1 {
        return args![
            collected,
            a,
            1u32,
            worlds.world,
            manager,
            new_classes,
            states
        ]
        .to_vec();
    }

    rig.e.call(
        0x00db_94b0,
        &args![
            collected,
            a,
            1u32,
            worlds.world,
            manager,
            new_classes,
            states
        ],
    );
    let _ = rig.e.mem.u32(collected);

    rig.set_map_value(states, ua, 2);
    if stage == 2 {
        return args![
            collected,
            a,
            1u32,
            worlds.world,
            manager,
            new_classes,
            states
        ]
        .to_vec();
    }

    rig.e.call(
        0x00db_94b0,
        &args![
            collected,
            a,
            1u32,
            worlds.world,
            manager,
            new_classes,
            states
        ],
    );

    rig.set_map_value(states, ua, 0);
    args![
        collected,
        a,
        1u32,
        worlds.world,
        manager,
        new_classes,
        states
    ]
    .to_vec()
}

fn prepare_the_attribute_names_the_class_a_data_object_stands_for(e: &mut Engine) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let (_, child, _, child_hk) = child_and_root(&mut f);
    let other_name = f.text("Other");
    let other_hk = f.native_class(other_name, 0, vec![], 4);
    let member = f.native_member(other_name, 0x14, 0x19, 0, 0, other_hk, 0, 4);
    let handle = f.handle(child);
    let copier = f.copier;

    let child_name = f.natives.borrow().classes[&child_hk].name;
    let name_slot = f.e.mem.alloc(8);
    f.e.mem.set_u32(name_slot, child_name);
    let attribute = f.e.mem.alloc(8);
    f.e.mem.set_u32(attribute, name_slot);
    f.e.register_double(UTILITY_MEMBER_GET_ATTRIBUTE, move |_, _| ret(attribute));
    args![copier, member, handle].to_vec()
}

fn prepare_world_find_all_classes_appends_the_unflagged_classes(e: &mut Engine) -> Vec<u32> {
    logged(e);
    let _ = install_allocator(e);
    install_class_names(e);
    let registry = object_with(e, &[(0x14, SLOT_DOUBLE)]);

    e.register_double(SLOT_DOUBLE, |e, a| {
        let data = e.mem.alloc(16);
        for (i, class) in [0x1000u32, 0x1001, 0x1002].into_iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, class);
        }
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 4, 3);
        e.mem.set_u32(a[1] + 8, 4);
        Ret::default()
    });

    e.register_double(CLASS_GET_FLAGS, |e, a| {
        let flags = e.mem.alloc(4);
        e.mem.set_u8(flags, u8::from(a[0] == 0x1001));
        answer(flags)
    });
    let world = object_with(e, &[(0x24, FIND_CLASS_DOUBLE)]);
    e.register_double(FIND_CLASS_DOUBLE, |_, a| answer(a[1] + 0x100));
    e.mem.set_u32(world + 8, registry);

    let out = e.mem.alloc(12);
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let data = e.mem.alloc(32);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 8, 8);
        Ret::default()
    });
    args![world, out].to_vec()
}

fn prepare_world_find_all_classes_without_a_registry_does_nothing(e: &mut Engine) -> Vec<u32> {
    logged(e);
    let world = e.mem.alloc(0x28);
    let out = e.mem.alloc(12);
    args![world, out].to_vec()
}

fn prepare_world_set_contents_finds_the_class_of_a_virtual_object_or_by_name(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    logged(e);
    install_reporting(e);
    install_class_names(e);
    install_has_vtable(e, &[0x2000]);
    let instance_registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
    let class_registry = object_with(e, &[(0x10, OTHER_SLOT_DOUBLE)]);
    e.register_double(SLOT_DOUBLE, |_, a| {
        answer(if a[1] == 0x7001 { 0 } else { 0x3000 })
    });
    e.register_double(OTHER_SLOT_DOUBLE, |_, a| answer(a[1] + 1));
    let this = e.mem.alloc(0x28);
    e.mem.set_u32(this + 8, class_registry);
    e.mem.set_u32(this + 0xc, instance_registry);
    if stage == 0 {
        return args![this, 0x7000u32, 0x2000u32].to_vec();
    }

    e.call(0x00db_b730, &args![this, 0x7000u32, 0x2000u32]);

    args![this, 0x7002u32, 0x1000u32].to_vec()
}

fn prepare_world_set_contents_reports_an_unregistered_object(e: &mut Engine) -> Vec<u32> {
    logged(e);
    install_reporting(e);
    install_class_names(e);
    install_has_vtable(e, &[0x2000]);
    let instance_registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
    let class_registry = object_with(e, &[(0x10, OTHER_SLOT_DOUBLE)]);
    stub(e, SLOT_DOUBLE, 0);
    stub(e, OTHER_SLOT_DOUBLE, 0);
    let this = e.mem.alloc(0x28);
    e.mem.set_u32(this + 8, class_registry);
    e.mem.set_u32(this + 0xc, instance_registry);
    args![this, 0x7000u32, 0x2000u32].to_vec()
}

fn prepare_the_sort_step_places_each_node_after_what_it_leads_to(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let multimap = rig.multimap();
    rig.link(multimap, 0, 1);
    rig.link(multimap, 1, 2);
    let state = rig.word_array(&[NONE, NONE, NONE], 3);
    let stack = rig.word_array(&[], 4);
    let carried = rig.record(&[0, 0, 0]);
    if stage == 0 {
        return args![0u32, state, multimap, 0u32, stack, carried].to_vec();
    }

    let _ = rig
        .e
        .call(
            0x00db_83c0,
            &args![0u32, state, multimap, 0u32, stack, carried],
        )
        .i32();

    args![1u32, state, multimap, 7u32, stack, carried].to_vec()
}

fn prepare_member_records_get_the_destination_classes_the_source_members_have(
    e: &mut Engine,
) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let w = install_clone(&mut f);
    let names: Vec<u32> = ["Src", "Dst", "A", "B", "p", "q", "r"]
        .iter()
        .map(|n| f.text(n))
        .collect();
    let class_a = w.source_class(&mut f, names[2], 0, vec![]);
    let class_b = w.source_class(&mut f, names[3], 0, vec![]);
    let source_members = vec![
        f.member(names[4], 2, 0, 0),
        f.member(names[5], 8, class_a, 0),
        f.member(names[6], 8, class_b, 0),
    ];
    let source = w.source_class(&mut f, names[0], 0, source_members);

    let preset = w.destination_class(&mut f, names[3], vec![]);
    let destination_members = vec![
        f.member(names[4], 2, 0, 0),
        f.member(names[5], 8, 0, 0),
        f.member(names[6], 8, preset, 0),
    ];
    let destination = w.destination_class(&mut f, names[1], destination_members);
    let (source_handle, destination_handle) = (f.handle(source), f.handle(destination));
    let out = f.e.mem.alloc(12);
    f.e.mem.set_u32(out + 8, NOT_OWNED);
    args![w.cloner, out, destination_handle, source_handle].to_vec()
}

fn prepare_parent_to_moves_a_container_between_parents(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    w.e.register_double(GET_PARENT_SLOT, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0xc),
        ..Ret::default()
    });
    let slots = [(0x24, GET_PARENT_SLOT)];
    let me = object(w.e, &slots);
    let old_parent = object(w.e, &slots);
    let new_parent = object(w.e, &slots);
    let old_children = pointers(w.e, &[0x7000, me, 0x8000], 4);
    w.e.mem
        .set_u32(old_parent + 0x1c, w.e.mem.u32(old_children));
    w.e.mem.set_u32(old_parent + 0x20, 3);
    w.e.mem.set_u32(me + 0xc, old_parent);
    args![me, new_parent].to_vec()
}

fn prepare_parent_to_refuses_a_circular_dependency(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    w.e.register_double(GET_PARENT_SLOT, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0xc),
        ..Ret::default()
    });
    let slots = [(0x24, GET_PARENT_SLOT)];
    let me = object(w.e, &slots);
    let child = object(w.e, &slots);

    w.e.mem.set_u32(child + 0xc, me);
    let me_name = text(w.e, b"me");
    let child_name = text(w.e, b"child");
    w.e.mem.set_u32(me + 8, me_name);
    w.e.mem.set_u32(child + 8, child_name);
    args![me, child].to_vec()
}

fn prepare_the_constructor_builds_the_rings_hooks_and_queues(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    e.register_double(THREAD_COUNT_QUERY, |e, a| {
        e.mem.set_u32(a[0], 2);
        Ret::default()
    });
    let queue = e.mem.alloc(QUEUE_BYTES);
    let setup = e.mem.alloc(0x20);
    e.mem.set_u32(setup, 1);
    e.mem.set_u32(setup + 8, 2);
    e.mem.set_u32(setup + 0x18, 2);

    e.mem.set_u32(setup + 0x14, EMPTY_CAPACITY);
    args![queue, setup].to_vec()
}

fn prepare_external_links_split_the_path_at_dots(e: &mut Engine) -> Vec<u32> {
    let w = world(e);

    let outer = w.e.mem.alloc(0x10);
    let inner_class = w.e.mem.alloc(0x10);
    let inner_member = w.e.mem.alloc(0x20);
    w.e.mem.set_u8(inner_member + 0xc, 0x19);
    w.e.mem.set_u16(inner_member + 0x12, 0x10);
    w.e.mem.set_u32(inner_member + 4, inner_class);
    let value_member = w.e.mem.alloc(0x20);
    w.e.mem.set_u8(value_member + 0xc, 1);
    w.e.mem.set_u16(value_member + 0x12, 4);
    let plain_member = w.e.mem.alloc(0x20);
    w.e.mem.set_u8(plain_member + 0xc, 1);
    w.e.register_double(REF_VARIANT_GET_CLASS, move |_, _| Ret {
        eax: outer,
        ..Ret::default()
    });
    w.e.register_double(CLASS_MEMBER_BY_NAME, move |e, a| {
        let name = String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned();
        let eax = match (a[0] == outer, a[0] == inner_class, name.as_str()) {
            (true, _, "inner") => inner_member,
            (true, _, "plain") => plain_member,
            (_, true, "value") => value_member,
            _ => 0,
        };
        Ret {
            eax,
            ..Ret::default()
        }
    });
    w.e.register_double(UTILITY_MEMBER_GET_CLASS, |e, a| Ret {
        eax: e.mem.u32(a[0] + 4),
        ..Ret::default()
    });

    w.e.register_double(ACCESSOR_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    w.e.register_double(STRING_FIND_CHAR, |e, a| {
        let bytes = e.mem.cstr(a[0]);
        let found = bytes.iter().position(|b| u32::from(*b) == a[1]);
        Ret {
            eax: found.map_or(0, |i| a[0] + i as u32),
            ..Ret::default()
        }
    });
    w.e.register_double(MEMORY_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });

    let this = w.e.mem.alloc(0x40);
    w.e.mem.set_u32(this + 8, 0x4000);
    let data = w.e.mem.alloc(0x18);
    let paths = [&b"inner.value"[..], b"plain", b"missing.x"];
    let targets = [&b"t0"[..], b"t1", b"t2"];
    for i in 0..3 {
        let path = text(w.e, paths[i]);
        let target = text(w.e, targets[i]);
        w.e.mem.set_u32(data + 8 * i as u32, path | 1);
        w.e.mem.set_u32(data + 8 * i as u32 + 4, target | 1);
    }
    w.e.mem.set_u32(this + 0x10, data);
    w.e.mem.set_u32(this + 0x14, 3);
    let out = pointers(w.e, &[], 4);
    let out_data = w.e.mem.alloc(0x40);
    w.e.mem.set_u32(out, out_data);
    w.e.mem.set_u32(out + 4, 9);
    args![this, out].to_vec()
}

fn prepare_a_resource_names_the_objects_and_sets_the_package_contents(e: &mut Engine) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let (root, _, _root_hk, _child_hk) = child_and_root(&mut f);
    install_world(&mut f);
    f.e.register_double(PACKFILE_DATA_CONSTRUCT, |_, a| ret(a[0]));
    f.e.register_double(PACKFILE_DATA_SET_CONTENTS, |_, _| Ret::default());
    f.e.register_double(POINTER_MAP_INSERT, |_, _| Ret::default());
    let registry = f.e.mem.u32(f.copier);
    let handle = f.handle(root);
    args![handle, registry].to_vec()
}

fn prepare_a_resource_is_not_made_of_a_null_object_or_a_failed_copy(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut f = fixture(e, 0);
    install_world(&mut f);
    f.e.register_double(PACKFILE_DATA_CONSTRUCT, |_, a| ret(a[0]));
    f.e.register_double(PACKFILE_DATA_SET_CONTENTS, |_, _| Ret::default());
    f.e.register_double(POINTER_MAP_INSERT, |_, _| Ret::default());
    let registry = f.e.mem.u32(f.copier);
    let null = f.handle(0);
    if stage == 0 {
        return args![null, registry].to_vec();
    }

    f.e.call(0x00dc_3300, &args![null, registry]);

    let name = f.text("Bad");
    let member_name = f.text("odd");
    let data_member = f.member(member_name, 7, 0, 0);
    let class = f.class(name, vec![data_member]);
    let object = f.object(class, vec![Val::Int(1)]);
    let native_member = f.native_member(member_name, 0x15, 0, 0, 0, 0, 0, 4);
    f.native_class(name, 0, vec![native_member], 8);
    let handle = f.handle(object);
    args![handle, registry].to_vec()
}

fn prepare_prepare_patches_with_nothing_to_do_leaves_the_output_empty(e: &mut Engine) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    rig.install_iteration(&[]);
    let cache = rig.cache();
    let manager = rig.manager(cache, &[]);
    let registry = rig.e.mem.alloc(8);
    let out = rig.word_array(&[], 4);
    args![manager, worlds.world, registry, out].to_vec()
}

fn prepare_prepare_patches_wraps_a_class_of_the_right_version_and_copies_new_classes(
    e: &mut Engine,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let registry_class = rig.e.mem.alloc(8);
    let scenario = class_scenario(&mut rig, registry_class);
    let other = rig.name();
    let other_class = rig.class_object(other, 1);
    *scenario.worlds.all.borrow_mut() = vec![other_class];
    rig.install_iteration(&[other_class]);
    let calls = Rc::clone(&rig.calls);
    rig.e
        .register_double(UTILITY_CLASS_GET_DESCRIBED_VERSION, move |_, a| {
            note(&calls, "described", a);
            Ret {
                eax: 2,
                ..Ret::default()
            }
        });
    args![
        scenario.manager,
        scenario.worlds.world,
        scenario.registry,
        scenario.out
    ]
    .to_vec()
}

fn prepare_prepare_patches_reports_a_class_of_the_wrong_version(e: &mut Engine) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let registry_class = rig.e.mem.alloc(8);
    let scenario = class_scenario(&mut rig, registry_class);
    rig.install_iteration(&[]);
    let mut asked = 0;
    rig.e
        .register_double(UTILITY_CLASS_GET_DESCRIBED_VERSION, move |_, _| {
            asked += 1;
            Ret {
                eax: 4 + asked,
                ..Ret::default()
            }
        });
    for (address, tag) in [
        (UTILITY_STREAM_CONSTRUCT, "stream_construct"),
        (UTILITY_STREAM_DESTRUCT, "stream_destruct"),
    ] {
        let calls = Rc::clone(&rig.calls);
        rig.e.register_double(address, move |_, a| {
            note(&calls, tag, a);
            Ret::default()
        });
    }
    for (address, tag) in [
        (OSTREAM_APPEND_TEXT, "append_text"),
        (OSTREAM_APPEND_INT, "append_int"),
    ] {
        let calls = Rc::clone(&rig.calls);
        rig.e.register_double(address, move |_, a| {
            note(&calls, tag, a);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }
    let handler = rig.object_with(&[(0xc, 0x0900_0500)]);
    rig.e.mem.set_u32(0x0126_8360, handler);
    let calls = Rc::clone(&rig.calls);
    rig.e.register_double(0x0900_0500, move |_, a| {
        note(&calls, "report", a);
        Ret::default()
    });
    args![
        scenario.manager,
        scenario.worlds.world,
        scenario.registry,
        scenario.out
    ]
    .to_vec()
}

fn prepare_prepare_patches_stops_on_a_class_the_registry_lacks_and_on_bad_patches(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let scenario = class_scenario(&mut rig, 0);
    rig.install_iteration(&[]);
    if stage == 0 {
        return args![
            scenario.manager,
            scenario.worlds.world,
            scenario.registry,
            scenario.out
        ]
        .to_vec();
    }

    let _got = rig
        .e
        .call(
            0x00db_95c0,
            &args![
                scenario.manager,
                scenario.worlds.world,
                scenario.registry,
                scenario.out
            ],
        )
        .u32();

    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    let cache = rig.cache();
    let bad = rig.patch(0, 0, NONE, NONE, &[]);
    let manager = rig.manager(cache, &[bad]);
    let out = rig.word_array(&[], 4);
    if stage == 1 {
        return args![manager, worlds.world, 0u32, out].to_vec();
    }

    let _ = rig
        .e
        .call(0x00db_95c0, &args![manager, worlds.world, 0u32, out])
        .u32();

    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    let cache = rig.cache();
    let a = rig.name();
    let first = rig.patch(0, a, NONE, 1, &[]);
    let second = rig.patch(0, a, NONE, 1, &[]);
    let manager = rig.manager(cache, &[first, second]);
    let out = rig.word_array(&[], 4);
    args![manager, worlds.world, 0u32, out].to_vec()
}

fn prepare_prepare_patches_undoes_the_patches_it_collected_on_the_scratch_world(
    e: &mut Engine,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    rig.install_iteration(&[]);
    let cache = rig.cache();
    let name = rig.name();
    let class = rig.class_object(name, 1);
    *worlds.listing.borrow_mut() = vec![class];
    let member = rig.record(&[name, name, 7, 8]);
    let patch = rig.patch(0, name, NONE, 1, &[(2, member)]);
    let manager = rig.manager(cache, &[patch]);
    let registry_class = rig.e.mem.alloc(8);
    let calls = Rc::clone(&rig.calls);
    rig.e.register_double(REGISTRY_FIND, move |_, a| {
        note(&calls, "registry_find", a);
        Ret {
            eax: registry_class,
            ..Ret::default()
        }
    });
    let registry = rig.object_with(&[(0x10, REGISTRY_FIND)]);
    rig.e
        .register_double(UTILITY_CLASS_GET_DESCRIBED_VERSION, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
    rig.e
        .register_double(UTILITY_CLASS_GET_NAME, move |_, _| Ret {
            eax: name,
            ..Ret::default()
        });
    let out = rig.word_array(&[], 4);
    args![manager, worlds.world, registry, out].to_vec()
}

fn prepare_hw_setup_assignment_copies_the_words_and_the_array_of_arrays(
    e: &mut Engine,
) -> Vec<u32> {
    queue_engine(e);
    e.register_double(QUEUE_ARRAY_RESERVE, reserve_double);
    let source = e.mem.alloc(0x20);
    let target = e.mem.alloc(0x20);
    e.mem.set_u32(source, 7);
    e.mem.set_u8(source + 4, 1);
    e.mem.set_u32(source + 8, 9);
    put_array(e, source + 0xc, &[&[1, 2, 3], &[4, 5], &[]]);

    put_array(e, target + 0xc, &[&[10, 11, 12, 13], &[20]]);
    let roomy = e.mem.u32(target + 0xc);
    let _ = e.mem.u32(roomy);
    args![target, source].to_vec()
}

fn prepare_hw_setup_assignment_empties_the_extra_elements(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    e.register_double(QUEUE_ARRAY_RESERVE, reserve_double);
    let source = e.mem.alloc(0x20);
    let target = e.mem.alloc(0x20);
    put_array(e, source + 0xc, &[&[5, 6]]);
    put_array(e, target + 0xc, &[&[1], &[2, 3], &[4]]);
    let data = e.mem.u32(target + 0xc);
    let _ = e.mem.u32(data + 12);
    args![target, source].to_vec()
}

fn prepare_apply_patches_finally_creates_a_class_and_applies_its_entries(
    e: &mut Engine,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    let (n, parent, x, y) = (rig.name(), rig.name(), rig.name(), rig.name());
    worlds.classes.borrow_mut().insert(parent, 0x2222);
    let add = rig.record(&[x, y, 3, 4]);
    let rename = rig.record(&[x, y]);
    let set_parent = rig.record(&[x, parent]);
    let patch = rig.patch(
        0,
        n,
        NONE,
        3,
        &[(1, add), (3, rename), (7, set_parent), (6, add)],
    );
    let patches = rig.word_array(&[patch], 1);
    args![worlds.world, patches].to_vec()
}

fn prepare_apply_patches_finally_runs_the_entries_on_an_existing_class(e: &mut Engine) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    let (old, new, member, target) = (rig.name(), rig.name(), rig.name(), rig.name());
    worlds.classes.borrow_mut().insert(old, 0x1111);
    worlds.classes.borrow_mut().insert(target, 0x3333);
    *worlds.objects.borrow_mut() = vec![0x71, 0x72];
    let remove = rig.record(&[member]);
    let run = rig.record(&[0, OBJECT_FUNCTION]);
    let cast = rig.record(&[target]);
    let patch = rig.patch(old, new, 1, 2, &[(2, remove), (4, run), (5, cast)]);
    let patches = rig.word_array(&[patch], 1);
    args![worlds.world, patches].to_vec()
}

fn prepare_apply_patches_finally_stops_on_an_existing_class_and_removes_classes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut rig = Rig::new(e);
    let worlds = install_worlds(&mut rig);
    let (n, old) = (rig.name(), rig.name());
    worlds.classes.borrow_mut().insert(n, 0x1111);
    let created = rig.patch(0, n, NONE, 1, &[]);
    let patches = rig.word_array(&[created], 1);
    if stage == 0 {
        return args![worlds.world, patches].to_vec();
    }

    let _ = rig.e.call(0x00db_8000, &args![worlds.world, patches]).u32();

    rig.clear_calls();
    worlds.classes.borrow_mut().insert(old, 0x2222);
    let removed = rig.patch(old, 0, 1, NONE, &[]);
    let patches = rig.word_array(&[removed], 1);
    args![worlds.world, patches].to_vec()
}

fn prepare_a_missing_class_is_defined_parent_first_with_the_classes_its_members_use(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let w = install_clone(&mut f);
    let names: Vec<u32> = ["Base", "Derived", "Other", "x", "y", "o"]
        .iter()
        .map(|n| f.text(n))
        .collect();
    let other = w.source_class(&mut f, names[2], 0, vec![]);
    let base_member = f.member(names[3], 2, 0, 0);
    let base = w.source_class(&mut f, names[0], 0, vec![base_member]);
    let derived_members = vec![f.member(names[4], 2, 0, 0), f.member(names[5], 8, other, 0)];
    let derived = w.source_class(&mut f, names[1], base, derived_members);
    if stage == 0 {
        return args![w.cloner, names[1]].to_vec();
    }

    let _ = f.e.call(0x00dc_5440, &args![w.cloner, names[1]]).u32();

    let model = f.model.borrow();

    let _ = derived;
    drop(model);
    if stage == 1 {
        return args![w.cloner, names[1]].to_vec();
    }

    let _ = f.e.call(0x00dc_5440, &args![w.cloner, names[1]]).u32();

    let _ = w.destination_class(&mut f, names[2], vec![]);
    let _ = calls(f.e, SOURCE_FIND_SLOT).len();
    args![w.cloner, names[2]].to_vec()
}

fn prepare_find_job_internal_takes_a_job_from_the_threads_ring(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    let out = e.mem.alloc(JOB_BYTES);
    args![queue, 0xffff_ffffu32, data, 0u32, out].to_vec()
}

fn prepare_find_job_internal_puts_a_refused_job_back_and_wakes_the_fed_queue(
    e: &mut Engine,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    e.register_double(POP_HOOK, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.mem.set_u16(data + 0x22 + 2, 1);
    let out = e.mem.alloc(JOB_BYTES);
    args![queue, 1u32, data, 0u32, out].to_vec()
}

fn prepare_find_job_internal_answers_1_without_waiting_when_told_not_to(
    e: &mut Engine,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    e.mem.set_u32(ring(data, 3) + 0x10, 0);

    e.mem.set_u32(queue + 0x4c, 0);
    e.mem.set_u32(queue + 0x50, 3);
    e.mem.set_u32(ring(data, 1) + 0x10, 2);
    let out = e.mem.alloc(JOB_BYTES);
    args![queue, 0xffff_ffffu32, data, 1u32, out].to_vec()
}

fn prepare_find_job_internal_waits_when_jobs_are_expected_and_answers_minus_one(
    e: &mut Engine,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    e.mem.set_u32(ring(data, 3) + 0x10, 0);
    e.mem.set_u32(queue + 0x4c, 0);
    e.mem.set_u32(queue + 0x50, 3);
    e.mem.set_u32(ring(data, 1) + 0x10, 2);

    set_thread_number(e, 1);
    e.mem.set_u8(queue + 0xea + 1, 2);
    e.mem.set_u8(queue + 0x90 + 18 * 2, 0xff);
    let out = e.mem.alloc(JOB_BYTES);
    args![queue, 0xffff_ffffu32, data, 0u32, out].to_vec()
}

fn prepare_find_job_internal_answers_2_and_wakes_all_when_the_main_thread_finds_nothing(
    e: &mut Engine,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, data) = queue_with_one_job(e);
    e.mem.set_u32(ring(data, 3) + 0x10, 0);

    let out = e.mem.alloc(JOB_BYTES);
    e.mem.set_u16(data + 0x22, 1);
    args![queue, 0xffff_ffffu32, data, 0u32, out].to_vec()
}

fn prepare_an_empty_array_and_unknown_subtypes_are_dealt_with_before_any_allocation(
    e: &mut Engine,
) -> Vec<u32> {
    let mut f = fixture(e, 0);

    let (_result, _dest, _) = copy_into(&mut f, 7, vec![]);

    let member = f.e.mem.alloc(0x18);
    f.e.mem.set_u8(member + 0xc, 0x1a);
    let dest = f.e.mem.alloc(12);
    f.e.mem.set_u32(dest + 8, 0x1234);
    let array = f.array(1, 0, vec![]);
    let handle = f.handle(array);
    let copier = f.copier;
    args![copier, dest, member, handle].to_vec()
}

fn prepare_object_arrays_are_copied_as_pointers_and_struct_arrays_in_place(
    e: &mut Engine,
) -> Vec<u32> {
    let mut f = fixture(e, 1);
    let (_root, child, _, _child_hk) = child_and_root(&mut f);

    let (_result, _, data) = copy_into(&mut f, 0x14, vec![Val::Object(child), Val::Object(0)]);

    let _ = f.e.mem.u32(data);

    let (_result, _, _data) = copy_into(&mut f, 0x1c, vec![Val::Object(child)]);

    let mut f = fixture(e, 0);
    let (_, child, _, _child_hk) = {
        let world = child_and_root(&mut f);
        (world.0, world.1, world.2, world.3)
    };
    let second = f.object(1, vec![Val::Int(43)]);
    let (member, dest) = array_member(&mut f, 0x19);
    let array = f.array(9, 1, vec![Val::Object(child), Val::Object(second)]);
    let handle = f.handle(array);
    let copier = f.copier;
    args![copier, dest, member, handle].to_vec()
}

fn prepare_converting_an_object_builds_a_resource_and_sets_the_headers_of_counted_objects(
    e: &mut Engine,
) -> Vec<u32> {
    let mut f = fixture(e, 1);
    let (root, _, _root_hk, _child_hk) = child_and_root(&mut f);
    let conversion = install_conversion(&mut f, 1, 3);
    let handle = f.handle(root);
    let (copier, finisher) = (f.copier, conversion.finisher);
    let _ = f.package;
    args![copier, handle, finisher].to_vec()
}

fn prepare_a_native_object_with_a_vtable_that_cannot_be_finished_is_reported(
    e: &mut Engine,
) -> Vec<u32> {
    let mut f = fixture(e, 1);
    let (root, _, _, _child_hk) = child_and_root(&mut f);
    f.e.register_double(UTILITY_CLASS_HAS_VTABLE, |e, a| {
        e.mem.set_u8(a[1], 1);
        ret(a[1])
    });
    let conversion = install_conversion(&mut f, 0, 0);
    let handle = f.handle(root);
    let (copier, finisher) = (f.copier, conversion.finisher);
    args![copier, handle, finisher].to_vec()
}

fn prepare_converting_gives_up_when_the_object_cannot_be_copied(e: &mut Engine) -> Vec<u32> {
    let mut f = fixture(e, 1);
    let name = f.text("Loop");
    let next = f.text("next");
    let data_next = f.member(next, 8, 0, 0);
    let class = f.class(name, vec![data_next]);
    let object = f.object(class, vec![Val::Object(1)]);
    let native_next = f.native_member(next, 0x14, 0x19, 0, 0, 0, 0, 4);
    let hk = f.native_class(name, 0, vec![native_next], 8);
    f.e.mem.set_u32(native_next + 4, hk);
    let conversion = install_conversion(&mut f, 1, 0);
    let handle = f.handle(object);
    let (copier, finisher) = (f.copier, conversion.finisher);
    args![copier, handle, finisher].to_vec()
}

fn prepare_arrays_of_objects_are_copied_as_new_objects_of_the_destination(
    e: &mut Engine,
) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let w = install_clone(&mut f);
    let (name, member) = (f.text("Leaf"), f.text("v"));
    let data_v = f.member(member, 2, 0, 0);
    let leaf = w.source_class(&mut f, name, 0, vec![data_v]);
    let one = f.object(leaf, vec![Val::Int(11)]);
    let two = f.object(leaf, vec![Val::Int(22)]);
    let source = f.array(
        8,
        0,
        vec![Val::Object(one), Val::Object(0), Val::Object(two)],
    );
    let destination = f.array(8, 0, vec![]);
    let (d, s) = (f.handle(destination), f.handle(source));
    args![w.cloner, d, s, 3i32].to_vec()
}

fn prepare_arrays_of_structs_are_copied_member_by_member_through_swizzled_arrays(
    e: &mut Engine,
) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let w = install_clone(&mut f);
    let names: Vec<u32> = ["n", "t", "a", "skipped"]
        .iter()
        .map(|n| f.text(n))
        .collect();
    let members = vec![
        f.member(names[0], 2, 0, 0),
        f.member(names[1], 0x22, 0, 2),
        f.member(names[2], 0x12, 0, 0),
        f.member(names[3], 0, 0, 0),
    ];
    let class_name = f.text("Item");
    let class = f.class(class_name, members);
    let ints = |values: &[i32]| -> Vec<Val> { values.iter().map(|v| Val::Int(*v)).collect() };
    let make = |f: &mut Fixture, n: i32, tuple: [i32; 2], list: &[i32]| -> u32 {
        let tuple = f.array(2, 0, ints(&tuple));
        let list = f.array(2, 0, ints(list));
        f.object(
            class,
            vec![
                Val::Int(n),
                Val::Array(tuple),
                Val::Array(list),
                Val::Int(9),
            ],
        )
    };
    let s0 = make(&mut f, 1, [10, 11], &[100]);
    let s1 = make(&mut f, 2, [20, 21], &[200, 201]);

    let d0 = make(&mut f, 0, [0, 0], &[0]);
    let d1 = make(&mut f, 0, [0, 0], &[0, 0]);
    let source = f.array(9, class, vec![Val::Object(s0), Val::Object(s1)]);
    let destination = f.array(9, class, vec![Val::Object(d0), Val::Object(d1)]);
    let (d, s) = (f.handle(destination), f.handle(source));
    args![w.cloner, d, s, 2i32].to_vec()
}

fn prepare_update_job_query_rules_without_groups_uses_one_queue_per_thread_set(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    queue_engine(e);
    let (queue, _data) = new_queue(e);
    e.mem.set_u32(queue + 0x24, 2);
    e.mem.set_u32(queue + 0x60, 3);
    if stage == 0 {
        return args![queue].to_vec();
    }

    e.call(0x00d0_4590, &args![queue]);
    let _ = |e: &Engine, offset: u32| e.mem.u32(queue + offset);

    let _table: Vec<u8> = (0..3).map(|i| e.mem.u8(queue + 0xea + i)).collect();

    let _list: Vec<u8> = (0..6).map(|i| e.mem.u8(queue + 180 + i)).collect();

    args![queue].to_vec()
}

fn prepare_update_job_query_rules_with_groups_and_a_rule(e: &mut Engine) -> Vec<u32> {
    queue_engine(e);
    let (queue, _) = new_queue(e);
    let _ = |e: &Engine, offset: u32| e.mem.u32(queue + offset);
    e.mem.set_u32(queue + 0x24, 1);
    e.mem.set_u8(queue + 0x5c, 1);
    e.mem.set_u32(queue + 0x58, 1);
    e.mem.set_u32(queue + 0x60, 3);
    e.mem.set_u32(queue + 0x68, 2);

    let groups = e.mem.alloc(24);
    let members = [e.mem.alloc(8), e.mem.alloc(4)];
    for (value, address) in [(0u32, members[0]), (1, members[0] + 4), (2, members[1])] {
        e.mem.set_u32(address, value);
    }
    e.mem.set_u32(groups, members[0]);
    e.mem.set_u32(groups + 4, 2);
    e.mem.set_u32(groups + 12, members[1]);
    e.mem.set_u32(groups + 16, 1);
    e.mem.set_u32(queue + 0x64, groups);

    let rules = e.mem.alloc(12);
    e.mem.set_u32(rules, 0x11);
    e.mem.set_u8(rules + 4, 0x22);
    e.mem.set_u32(rules + 8, 1);
    e.mem.set_u32(queue + 0x1a0, rules);
    e.mem.set_u32(queue + 0x1a4, 1);
    args![queue].to_vec()
}

fn prepare_native_members_are_filled_by_their_type(e: &mut Engine) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let names: Vec<u32> = [
        "flag", "count", "ratio", "items", "name", "absent", "three", "kind",
    ]
    .iter()
    .map(|n| f.text(n))
    .collect();
    let title = f.text("Title");
    let class_name = f.text("N");

    let data_members = [
        (0usize, 1u32),
        (1, 7),
        (2, 3),
        (3, 0x11),
        (4, 10),
        (6, 0x11),
        (7, 1),
    ];
    let members: Vec<MemberModel> = data_members
        .iter()
        .map(|&(n, kind)| f.member(names[n], kind, 0, 0))
        .collect();
    let class = f.class(class_name, members);
    let items = f.array(1, 0, vec![Val::Int(10), Val::Int(20), Val::Int(30)]);
    let three = f.array(1, 0, vec![Val::Int(1), Val::Int(2), Val::Int(3)]);
    let object = f.object(
        class,
        vec![
            Val::Int(1),
            Val::Int(5),
            Val::Real(2.5),
            Val::Array(items),
            Val::Text(title),
            Val::Array(three),
            Val::Int(9),
        ],
    );

    let natives = [
        f.native_member(names[0], 1, 0, 0, 0x00, 0, 0, 1),
        f.native_member(names[1], 7, 0, 0, 0x04, 0, 0, 4),
        f.native_member(names[2], 0xb, 0, 0, 0x08, 0, 0, 4),
        f.native_member(names[3], 0x16, 7, 0, 0x10, 0, 0, 12),
        f.native_member(names[4], 0x14, 2, 0, 0x1c, 0, 0, 4),
        f.native_member(names[5], 0x16, 7, 0, 0x28, 0, 0, 12),
        f.native_member(names[6], 7, 0, 3, 0x38, 0, 0, 12),
        f.native_member(names[7], 0x18, 7, 0, 0x44, 0, 0x77, 4),
    ];
    f.native_class(class_name, 0, natives.to_vec(), 0x50);
    let target = f.e.mem.alloc(0x60);
    let handle = f.handle(object);
    let copier = f.copier;
    args![copier, target, handle].to_vec()
}

fn prepare_filling_stops_at_a_type_it_cannot_copy_and_follows_parent_classes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let mut f = fixture(e, 0);
    let count = f.text("count");
    let odd = f.text("odd");
    let parent_name = f.text("Base");
    let child_name = f.text("Derived");
    let data_members = vec![f.member(count, 7, 0, 0), f.member(odd, 7, 0, 0)];
    let class = f.class(child_name, data_members);
    let object = f.object(class, vec![Val::Int(5), Val::Int(6)]);

    let base_member = f.native_member(count, 7, 0, 0, 0x04, 0, 0, 4);
    let base = f.native_class(parent_name, 0, vec![base_member], 8);
    let odd_member = f.native_member(odd, 0x15, 0, 0, 0x08, 0, 0, 4);
    f.native_class(child_name, base, vec![odd_member], 0x10);
    let target = f.e.mem.alloc(0x20);
    let handle = f.handle(object);
    let copier = f.copier;
    if stage == 0 {
        return args![copier, target, handle].to_vec();
    }

    let _ = f.e.call(0x00dc_2d60, &args![copier, target, handle]).u32();

    let mut f = fixture(e, 0);
    let count = f.text("count");
    let parent_name = f.text("Base");
    let child_name = f.text("Derived");
    let data_members = vec![f.member(count, 7, 0, 0)];
    let class = f.class(child_name, data_members);
    let object = f.object(class, vec![Val::Int(5)]);
    let base_member = f.native_member(count, 7, 0, 0, 0x04, 0, 0, 4);
    let base = f.native_class(parent_name, 0, vec![base_member], 8);
    f.native_class(child_name, base, vec![], 0x10);
    let target = f.e.mem.alloc(0x20);
    let handle = f.handle(object);
    let copier = f.copier;
    if stage == 1 {
        return args![copier, target, handle].to_vec();
    }

    f.e.call(0x00dc_2d60, &args![copier, target, handle]);

    let unknown = f.text("Unknown");
    let class = f.class(unknown, vec![]);
    let object = f.object(class, vec![]);
    let handle = f.handle(object);
    args![copier, target, handle].to_vec()
}
impl Model {
    fn member_index(&self, object: u32, name: u32) -> Option<u32> {
        let class = self.objects[object as usize - 1].class;
        let members = &self.classes[class as usize - 1].members;
        members
            .iter()
            .position(|m| m.name == name)
            .map(|n| n as u32)
    }

    fn value(&self, container: u32, index: u32, in_array: bool) -> Val {
        if in_array {
            let array = &self.arrays[container as usize - 1];
            if let Some(&(object, member)) = array.view.get(index as usize) {
                return self.objects[object as usize - 1].values[member as usize].clone();
            }
            array.elements[index as usize].clone()
        } else {
            self.objects[container as usize - 1].values[index as usize].clone()
        }
    }

    fn set_value(&mut self, container: u32, index: u32, in_array: bool, value: Val) {
        if in_array {
            let array = &mut self.arrays[container as usize - 1];
            if let Some(&(object, member)) = array.view.get(index as usize) {
                self.objects[object as usize - 1].values[member as usize] = value;
            } else {
                array.elements[index as usize] = value;
            }
        } else {
            self.objects[container as usize - 1].values[index as usize] = value;
        }
    }
}
impl Worlds {
    fn source_class(
        &self,
        f: &mut Fixture,
        name: u32,
        parent: u32,
        members: Vec<MemberModel>,
    ) -> u32 {
        let id = push_spaced_class(
            &mut f.model.borrow_mut(),
            ClassModel {
                name,
                parent,
                version: 1,
                members,
            },
        );
        f.e.mem.set_u32(id, self.vtable);
        id
    }

    fn destination_class(&self, f: &mut Fixture, name: u32, members: Vec<MemberModel>) -> u32 {
        let id = self.source_class(f, name, 0, members);
        self.state.borrow_mut().made.push(id);
        id
    }
}
impl<'a> Fixture<'a> {
    fn text(&mut self, text: &str) -> u32 {
        let block = self.e.mem.alloc(text.len() as u32 + 1);
        self.e.mem.set_cstr(block, text.as_bytes());
        block
    }

    fn handle(&mut self, id: u32) -> u32 {
        let block = self.e.mem.alloc(8);
        self.e.mem.set_u32(block, id);
        block
    }

    fn member(&mut self, name: u32, type_word: u32, class: u32, tuple: u32) -> MemberModel {
        MemberModel {
            name,
            type_word,
            class,
            tuple,
        }
    }

    fn class(&mut self, name: u32, members: Vec<MemberModel>) -> u32 {
        let mut model = self.model.borrow_mut();
        model.classes.push(ClassModel {
            name,
            parent: 0,
            version: 1,
            members,
        });
        model.classes.len() as u32
    }

    fn object(&mut self, class: u32, values: Vec<Val>) -> u32 {
        let mut model = self.model.borrow_mut();
        model.objects.push(ObjectModel { class, values });
        model.objects.len() as u32
    }

    fn array(&mut self, kind: u32, class: u32, elements: Vec<Val>) -> u32 {
        let mut model = self.model.borrow_mut();
        model.arrays.push(ArrayModel {
            kind,
            class,
            elements,
            view: Vec::new(),
        });
        model.arrays.len() as u32
    }

    #[allow(clippy::too_many_arguments)]
    fn native_member(
        &mut self,
        name: u32,
        kind: u8,
        subtype: u8,
        array_size: i16,
        offset: u16,
        class: u32,
        member_enum: u32,
        size_in_bytes: i32,
    ) -> u32 {
        let member = self.e.mem.alloc(0x18);
        self.e.mem.set_u32(member, name);
        self.e.mem.set_u32(member + 4, class);
        self.e.mem.set_u32(member + 8, member_enum);
        self.e.mem.set_u8(member + 0xc, kind);
        self.e.mem.set_u8(member + 0xd, subtype);
        self.e.mem.set_i16(member + 0xe, array_size);
        self.e.mem.set_u16(member + 0x12, offset);
        self.natives
            .borrow_mut()
            .sizes_in_bytes
            .insert(member, size_in_bytes);
        member
    }

    fn native_class(&mut self, name: u32, parent: u32, members: Vec<u32>, size: u32) -> u32 {
        let mut natives = self.natives.borrow_mut();
        natives.next += 0x100;
        let class = natives.next;
        natives.classes.insert(
            class,
            NativeClass {
                name,
                parent,
                members,
                size,
            },
        );
        natives.by_name.insert(name, class);
        class
    }
}
impl<'a> Rig<'a> {
    fn new(e: &'a mut Engine) -> Rig<'a> {
        e.map(0x0100_0000, 0x0030_0000);
        let calls: Calls = Rc::default();
        let maps: MapStore = Rc::default();
        let words: WordStore = Rc::default();
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, BLOCK_FREE);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let other_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(other_vtable + 0x10, OTHER_BUFFER_FREE);
        let other = e.mem.alloc(0x10);
        e.mem.set_u32(other, other_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, other);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(UTILITY_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for (addr, tag) in [
            (BLOCK_FREE, "block_free"),
            (BUFFER_FREE, "free"),
            (OTHER_BUFFER_FREE, "other_free"),
        ] {
            let c = Rc::clone(&calls);
            e.register_double(addr, move |_, a| {
                note(&c, tag, &a[1..]);
                Ret::default()
            });
        }
        let c = Rc::clone(&calls);
        e.register_double(QUEUE_ARRAY_RESERVE, move |e, a| {
            note(&c, "reserve", &a[1..]);
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let c = Rc::clone(&calls);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            note(&c, "reserve_more", &a[1..]);
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
            grow(e, a[1], capacity, a[2]);
            Ret::default()
        });
        e.register_double(MEM_MOVE, |e, a| {
            if a[2] != 0 {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
            }
            Ret::default()
        });
        e.register_double(ARRAY_SWAP, |e, a| {
            for word in 0..3 {
                let mine = e.mem.u32(a[0] + word * 4);
                let theirs = e.mem.u32(a[1] + word * 4);
                e.mem.set_u32(a[0] + word * 4, theirs);
                e.mem.set_u32(a[1] + word * 4, mine);
            }
            Ret::default()
        });
        let m = Rc::clone(&maps);
        e.register_double(U64_MAP_GET_WITH_DEFAULT, move |_, a| {
            let found = m.borrow().get(&(a[0], key64(&a[1..]))).copied();
            Ret {
                eax: found.map_or(a[3], |v| v as u32),
                ..Ret::default()
            }
        });
        let m = Rc::clone(&maps);
        e.register_double(U64_MAP_FIND_KEY, move |e, a| {
            let present = m.borrow().contains_key(&(a[0], key64(&a[1..])));
            let mask = e.mem.i32(a[0] + 8);
            Ret {
                eax: if present { 0 } else { (mask + 1) as u32 },
                ..Ret::default()
            }
        });
        let m = Rc::clone(&maps);
        e.register_double(U64_MAP_INSERT, move |_, a| {
            let value = u64::from(a[4]) | (u64::from(a[5]) << 32);
            m.borrow_mut().insert((a[0], key64(&a[2..])), value);
            Ret::default()
        });
        let m = Rc::clone(&maps);
        let c = Rc::clone(&calls);
        e.register_double(U64_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
            note(&c, "map_release", &a[..1]);
            m.borrow_mut().retain(|k, _| k.0 != a[0]);
            Ret::default()
        });
        let m = Rc::clone(&maps);
        let c = Rc::clone(&calls);
        e.register_double(U64_MAP_CLEAR, move |_, a| {
            note(&c, "map_clear", &a[..1]);
            m.borrow_mut().retain(|k, _| k.0 != a[0]);
            Ret::default()
        });
        e.register_double(U64_MAP_RESERVE, |e, a| {
            e.mem.set_u32(a[0] + 8, 3);
            Ret::default()
        });
        e.register_double(POINTER_MAP_RESERVE, |e, a| {
            let table = e.mem.alloc(4 * 8);
            for slot in 0..4 {
                e.mem.set_u32(table + slot * 8, NONE);
            }
            e.mem.set_u32(a[0], table);
            e.mem.set_u32(a[0] + 8, 3);
            Ret::default()
        });
        let m = Rc::clone(&maps);
        e.register_double(POINTER_MAP_GET_WITH_DEFAULT, move |_, a| {
            let found = m.borrow().get(&(a[0], u64::from(a[1]))).copied();
            Ret {
                eax: found.map_or(a[2], |v| v as u32),
                ..Ret::default()
            }
        });
        let m = Rc::clone(&maps);
        e.register_double(MAP_FIND_KEY, move |e, a| {
            let present = m.borrow().contains_key(&(a[0], u64::from(a[1])));
            let mask = e.mem.i32(a[0] + 8);
            Ret {
                eax: if present { 0 } else { (mask + 1) as u32 },
                ..Ret::default()
            }
        });
        let m = Rc::clone(&maps);
        e.register_double(POINTER_MAP_INSERT, move |e, a| {
            m.borrow_mut()
                .insert((a[0], u64::from(a[2])), u64::from(a[3]));
            let table = e.mem.u32(a[0]);
            if table != 0 {
                for slot in 0..4 {
                    let key = e.mem.u32(table + slot * 8);
                    if key == NONE || key == a[2] {
                        e.mem.set_u32(table + slot * 8, a[2]);
                        e.mem.set_u32(table + slot * 8 + 4, a[3]);
                        break;
                    }
                }
            }
            Ret::default()
        });
        let m = Rc::clone(&maps);
        let c = Rc::clone(&calls);
        e.register_double(POINTER_MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
            note(&c, "ptr_map_release", &a[..1]);
            m.borrow_mut().retain(|k, _| k.0 != a[0]);
            Ret::default()
        });
        e.register_double(STRING_MAP_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(&maps);
        e.register_double(MULTI_MAP_FIRST, move |_, a| {
            let found = m.borrow().get(&(a[0] + 0xc, u64::from(a[1]))).copied();
            Ret {
                eax: found.map_or(NONE, |v| v as u32),
                ..Ret::default()
            }
        });
        for (addr, tag) in [
            (STRING_MAP_CONSTRUCT, "string_map_construct"),
            (STRING_MAP_DESTRUCT, "string_map_destruct"),
        ] {
            let c = Rc::clone(&calls);
            e.register_double(addr, move |_, a| {
                note(&c, tag, &a[..1]);
                Ret::default()
            });
        }
        let w = Rc::clone(&words);
        let c = Rc::clone(&calls);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
            note(&c, "string_get", a);
            let found = w.borrow().get(&(a[0], a[1])).copied();
            Ret {
                eax: found.unwrap_or(a[2]),
                ..Ret::default()
            }
        });
        let w = Rc::clone(&words);
        let c = Rc::clone(&calls);
        e.register_double(STRING_MAP_INSERT, move |_, a| {
            note(&c, "string_insert", a);
            w.borrow_mut().insert((a[0], a[1]), a[2]);
            Ret::default()
        });
        let w = Rc::clone(&words);
        e.register_double(STRING_MAP_REMOVE, move |_, a| {
            w.borrow_mut().remove(&(a[0], a[1]));
            Ret::default()
        });
        let w = Rc::clone(&words);
        e.register_double(STRING_MAP_GET_OR_INSERT, move |_, a| {
            let value = *w.borrow_mut().entry((a[0], a[1])).or_insert(a[2]);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        let c = Rc::clone(&calls);
        e.register_double(STRING_DUPLICATE, move |_, a| {
            note(&c, "string_dup", a);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(UTILITY_STRING_COMPARE, |_, a| Ret {
            eax: u32::from(a[0] != a[1]),
            ..Ret::default()
        });
        e.register_double(UID_CLASS_NAME, |e, a| {
            let data = e.mem.u32(a[0] + 0x10);
            Ret {
                eax: e.mem.u32(data + a[1] * 4),
                ..Ret::default()
            }
        });
        e.register_double(UID_VERSION, |_, a| Ret {
            eax: a[2],
            ..Ret::default()
        });
        e.register_double(CLASS_NAME_FN, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        e.register_double(CLASS_VERSION_FN, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        Rig { e, calls, maps }
    }

    fn clear_calls(&self) {
        self.calls.borrow_mut().clear();
    }

    fn name(&mut self) -> u32 {
        self.e.mem.alloc(8)
    }

    fn word_array(&mut self, words: &[u32], capacity: u32) -> u32 {
        let array = self.e.mem.alloc(0xc);
        let data = self.e.mem.alloc(capacity.max(1) * 4);
        for (i, word) in words.iter().enumerate() {
            self.e.mem.set_u32(data + 4 * i as u32, *word);
        }
        self.e.mem.set_u32(array, data);
        self.e.mem.set_u32(array + 4, words.len() as u32);
        self.e.mem.set_u32(array + 8, capacity);
        array
    }

    fn cache(&mut self) -> u32 {
        let cache = self.e.mem.alloc(0x2c);
        let data = self.e.mem.alloc(16 * 4);
        self.e.mem.set_u32(cache + 0x10, data);
        self.e.mem.set_u32(cache + 0x18, 16);
        cache
    }

    fn manager(&mut self, cache: u32, patches: &[u32]) -> u32 {
        let manager = self.e.mem.alloc(0x30);
        let array = self.word_array(patches, 8);
        for word in 0..3 {
            let value = self.e.mem.u32(array + word * 4);
            self.e.mem.set_u32(manager + 0xc + word * 4, value);
        }
        self.e.mem.set_u32(manager + 8, cache);
        self.e.mem.set_u32(manager + 0x20, 3);
        manager
    }

    fn patch(
        &mut self,
        old_name: u32,
        new_name: u32,
        old_version: u32,
        new_version: u32,
        entries: &[(u32, u32)],
    ) -> u32 {
        let patch = self.e.mem.alloc(0x18);
        let data = self.e.mem.alloc(8 * entries.len().max(1) as u32);
        for (i, (tag, record)) in entries.iter().enumerate() {
            self.e.mem.set_u32(data + 8 * i as u32, *tag);
            self.e.mem.set_u32(data + 8 * i as u32 + 4, *record);
        }
        for (i, word) in [old_name, new_name, old_version, new_version]
            .iter()
            .enumerate()
        {
            self.e.mem.set_u32(patch + 4 * i as u32, *word);
        }
        self.e.mem.set_u32(patch + 0x10, data);
        self.e.mem.set_u32(patch + 0x14, entries.len() as u32);
        patch
    }

    fn record(&mut self, words: &[u32]) -> u32 {
        let record = self.e.mem.alloc(4 * words.len() as u32);
        for (i, word) in words.iter().enumerate() {
            self.e.mem.set_u32(record + 4 * i as u32, *word);
        }
        record
    }

    fn uid(&mut self, cache: u32, name: u32, version: u32) -> u64 {
        self.e.call(0x00db_7d60, &args![cache, name, version]).u64()
    }

    fn set_map_value(&self, map: u32, key: u64, value: u64) {
        self.maps.borrow_mut().insert((map, key), value);
    }

    fn class_object(&mut self, name: u32, version: u32) -> u32 {
        let class = self.object_with(&[(8, CLASS_NAME_FN), (0xc, CLASS_VERSION_FN)]);
        self.e.mem.set_u32(class + 4, name);
        self.e.mem.set_u32(class + 8, version);
        class
    }

    fn multimap(&mut self) -> u32 {
        let multimap = self.e.mem.alloc(0x1c);
        let data = self.e.mem.alloc(16 * 8);
        self.e.mem.set_u32(multimap, data);
        self.e.mem.set_u32(multimap + 8, 16);
        self.e.mem.set_u32(multimap + 0x14, 3);
        self.e.mem.set_u32(multimap + 0x18, NONE);
        multimap
    }

    fn link(&mut self, multimap: u32, key: u32, value: u32) {
        let slot = self.record(&[value]);
        self.e.call(0x00dc_9ec0, &args![multimap, key, slot]);
    }
}

#[test]
fn patch_append_ring() {
    Diff::new(entry!(0x00d0_57a0, object_patches::append_ring(Ptr, Ptr)))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_append_ring_appends_and_wraps_the_tail(e, 0),
            1 => prepare_append_ring_appends_and_wraps_the_tail(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn patch_prepend_ring() {
    Diff::new(entry!(0x00d0_57f0, object_patches::prepend_ring(Ptr, Ptr)))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_prepend_ring_prepends_and_wraps_the_head(e, 0),
            1 => prepare_prepend_ring_prepends_and_wraps_the_head(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn patch_copy_matrix() {
    Diff::new(entry!(0x00dc_3710, object_patches::copy_matrix(Ptr, Ptr)))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_a_matrix_copy_moves_64_bytes(e))
        .run()
        .assert_same();
}

#[test]
fn patch_hk_data_array_native_as_int64() {
    Diff::new(entry!(
        0x00db_bd70,
        object_patches::hk_data_array_native_as_int64(Ptr<HkDataArrayNative>, u32) -> u64
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_array_native_as_int64_reads_the_wide_element(e))
    .run()
    .assert_same();
}

#[test]
fn patch_patch_chain_head() {
    Diff::new(entry!(0x00db_a210, object_patches::patch_chain_head(Ptr, u64) -> i32))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_patch_chain_head_reads_the_chain_head(e, 0),
            1 => prepare_patch_chain_head_reads_the_chain_head(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00cb_1cb0])
        .run()
        .assert_same();
}

#[test]
fn patch_hk_data_object_native_as_vec() {
    Diff::new(entry!(
        0x00db_bb60,
        object_patches::hk_data_object_native_as_vec(Ptr<HkDataObjectNative>, u32, u32) -> u32
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_object_native_as_vec_returns_the_member_address(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_version_patch_manager_get_uid() {
    Diff::new(
        entry!(0x00db_7dd0, object_patches::hk_version_patch_manager_get_uid(Ptr, u32, u32) -> u64),
    )
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hk_version_patch_manager_get_uid_asks_the_cache(e, 0),
        1 => prepare_hk_version_patch_manager_get_uid_asks_the_cache(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_data_object_native_access_by_name() {
    Diff::new(entry!(
        0x00db_bab0,
        object_patches::hk_data_object_native_access_by_name(
            Ptr<HkDataObjectNative>,
            Ptr,
            u32,
        ) -> Ptr
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_object_native_access_by_name_stores_the_object_and_the_name(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_data_object_native_has_member() {
    Diff::new(entry!(
        0x00db_bae0,
        object_patches::hk_data_object_native_has_member(Ptr<HkDataObjectNative>, u32) -> bool
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_object_native_has_member_asks_the_accessor(e, 0),
        1 => prepare_object_native_has_member_asks_the_accessor(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_initialize_job_type() {
    Diff::new(entry!(
        0x00d0_44c0,
        object_patches::initialize_job_type(Ptr, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_initialize_job_type_fills_a_job_type_entry(e))
    .run()
    .assert_same();
}

#[test]
fn patch_collect_containers() {
    Diff::new(entry!(
        0x00e2_e380,
        object_patches::collect_containers(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collectors_walk_the_container_tree(e, 1),
        1 => prepare_collectors_walk_the_container_tree(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_job_queue_add_job_queue_locked() {
    Diff::new(entry!(
        0x00d0_4b00,
        object_patches::hk_job_queue_add_job_queue_locked(Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(&[0x00d0_4890])
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_add_job_queue_locked_puts_the_job_on_the_front_or_back_and_wakes_its_queue(e, 0)
        }
        1 => {
            prepare_add_job_queue_locked_puts_the_job_on_the_front_or_back_and_wakes_its_queue(e, 1)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_memory_resource_handle_clear_external_links() {
    Diff::new(entry!(
        0x00e2_e3f0,
        object_patches::hk_memory_resource_handle_clear_external_links(Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_clear_and_remove_external_links(e, 3))
    .run()
    .assert_same();
}

#[test]
fn patch_find_patch_record() {
    Diff::new(entry!(0x00db_a230, object_patches::find_patch_record(Ptr, Ptr) -> bool))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_find_patch_record_finds_a_record_by_its_first_two_words(e))
        .run()
        .assert_same();
}

#[test]
fn patch_hk_version_patch_manager_uid_from_class_version_get() {
    Diff::new(entry!(0x00db_7d60, object_patches::hk_version_patch_manager_uid_from_class_version_get(Ptr, u32, u32) -> u64))
       .goes_by_address(PATCH_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_uid_from_class_version_get_numbers_the_interned_names(e, 0),
1=>prepare_uid_from_class_version_get_numbers_the_interned_names(e, 1),
2=>prepare_uid_from_class_version_get_numbers_the_interned_names(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn patch_hk_data_array_native_as_real() {
    Diff::new(entry!(
        0x00db_bca0,
        object_patches::hk_data_array_native_as_real(Ptr<HkDataArrayNative>, u32) -> f32
    ))
    .goes_by_address(PATCH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_array_native_as_real_reads_floats_and_halves(e, 0),
        1 => prepare_array_native_as_real_reads_floats_and_halves(e, 1),
        2 => prepare_array_native_as_real_reads_floats_and_halves(e, 2),
        3 => prepare_array_native_as_real_reads_floats_and_halves(e, 3),
        4 => prepare_array_native_as_real_reads_floats_and_halves(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_collect_resources() {
    Diff::new(entry!(
        0x00e2_e2e0,
        object_patches::collect_resources(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_collectors_walk_the_container_tree(e, 0))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_map_base_get_with_default() {
    Diff::new(entry!(
        0x00dc_36b0,
        object_patches::hk_map_base_get_with_default(Ptr<HkMapBase>, u32, u32, u32) -> u32
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_small_map_inserts_looks_up_clears_and_resizes(e, 1),
        1 => prepare_the_small_map_inserts_looks_up_clears_and_resizes(e, 2),
        2 => prepare_the_small_map_inserts_looks_up_clears_and_resizes(e, 4),
        3 => prepare_the_small_map_inserts_looks_up_clears_and_resizes(e, 5),
        4 => prepare_the_small_map_inserts_looks_up_clears_and_resizes(e, 6),
        5 => prepare_the_small_map_resizes_by_the_requested_count(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_serialize_multi_map_u64_insert() {
    Diff::new(entry!(
        0x00db_a360,
        object_patches::hk_serialize_multi_map_u64_insert(Ptr, u64, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hk_serialize_multi_map_u64_insert_chains_the_entries(e, 0),
        1 => prepare_hk_serialize_multi_map_u64_insert_chains_the_entries(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cb_1cb0, 0x00cb_1bc0])
    .run()
    .assert_same();
}

#[test]
fn patch_hk_version_patch_manager_recompute_patch_dependencies() {
    Diff::new(entry!(0x00db_8670, object_patches::hk_version_patch_manager_recompute_patch_dependencies(Ptr) -> u32))
       .goes_by_address(&[0x00cb_1c60, 0x00cb_1e00, 0x00d9_ec10, 0x00d8_74d0])
       .goes_by_address(PATCH_CALLS)
       .goes_by_address(&[0x00db_7de0, 0x00db_7e70])

       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_recompute_orders_the_patches_after_their_dependencies(e),
1=>prepare_recompute_reports_invalid_and_repeated_patches(e, 0),
2=>prepare_recompute_reports_invalid_and_repeated_patches(e, 1),
3=>prepare_recompute_reports_invalid_and_repeated_patches(e, 2),
4=>prepare_recompute_relates_a_creating_patch_to_the_patches_that_retire_its_name(e),
_=>unreachable!(),
})
       .goes_by_address(&[0x00cb_1bc0, 0x00cb_1cb0])
       .run().assert_same();
}

#[test]
fn patch_hk_job_queue_finish_add_and_get_next_job() {
    Diff::new(entry!(0x00d0_5020, object_patches::hk_job_queue_finish_add_and_get_next_job(Ptr, u32, u32, Ptr, u32) -> u32))
       .goes_by_address(PATCH_CALLS)
       .translation_calls_plainly(&[0x00d0_44f0])

       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_finish_add_and_get_next_job_adds_the_job_then_finds_one(e))
       .run().assert_same();
}

#[test]
fn patch_hk_resource_container_try_to_resolve_links() {
    Diff::new(entry!(
        0x00e2_e960,
        object_patches::hk_resource_container_try_to_resolve_links(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_container_try_to_resolve_links_visits_every_resource(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_job_queue_process_all_jobs() {
    Diff::new(entry!(0x00d0_51b0, object_patches::hk_job_queue_process_all_jobs(Ptr) -> u32))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_process_all_jobs_runs_each_job_by_its_type_table(e),
            1 => prepare_process_all_jobs_returns_what_the_fetch_answers_when_no_job_is_left(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn patch_hk_version_patch_manager_uid_from_class_version_destructor() {
    Diff::new(entry!(
        0x00db_7f50,
        object_patches::hk_version_patch_manager_uid_from_class_version_destructor(Ptr)
    ))
    .goes_by_address(&[0x00c8_56c0, 0x00d8_7480])
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_uid_from_class_version_destructor_frees_the_interned_strings(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_memory_resource_container_destroy_resource() {
    Diff::new(entry!(
        0x00e2_e670,
        object_patches::hk_memory_resource_container_destroy_resource(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destroy_resource_and_container_remove_one_entry(e, 0),
        1 => prepare_destroy_resource_and_container_remove_one_entry(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_job_queue_finish_job() {
    Diff::new(entry!(
        0x00d0_4d80,
        object_patches::hk_job_queue_finish_job(Ptr, Ptr, u32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_finish_job_puts_the_hook_job_back_and_counts_the_finished_one_off(e, 0),
        1 => prepare_finish_job_puts_the_hook_job_back_and_counts_the_finished_one_off(e, 1),
        2 => prepare_finish_job_puts_the_hook_job_back_and_counts_the_finished_one_off(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_resource_handle_try_to_resolve_links() {
    Diff::new(entry!(
        0x00e2_e4c0,
        object_patches::hk_resource_handle_try_to_resolve_links(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_try_to_resolve_links_stores_targets_and_stops_at_its_own_object(e),
        1 => prepare_try_to_resolve_links_reports_a_class_mismatch_and_goes_on(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_job_queue_add_job_batch() {
    Diff::new(entry!(
        0x00d0_4bd0,
        object_patches::hk_job_queue_add_job_batch(Ptr, Ptr, u32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_job_batch_adds_every_job_between_monitor_records(e, 0),
        1 => prepare_add_job_batch_adds_every_job_between_monitor_records(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_get_next_job() {
    Diff::new(entry!(0x00d0_4e80, object_patches::get_next_job(Ptr, u32, Ptr, u32) -> u32))
        .goes_by_address(PATCH_CALLS)
        .translation_calls_plainly(&[0x00d0_44f0])
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e))
        .run()
        .assert_same();
}

#[test]
fn patch_hk_version_patch_manager_apply_patches() {
    Diff::new(entry!(0x00db_a0d0, object_patches::hk_version_patch_manager_apply_patches(Ptr, Ptr, Ptr) -> u32))
       .goes_by_address(PATCH_CALLS)
       .goes_by_address(&[0x00db_7de0, 0x00db_7e70])

       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_apply_patches_prepares_and_applies_then_releases_the_registry(e, 0),
1=>prepare_apply_patches_prepares_and_applies_then_releases_the_registry(e, 1),
2=>prepare_apply_patches_prepares_and_applies_then_releases_the_registry(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn patch_hk_data_world_native_destructor() {
    Diff::new(entry!(
        0x00db_b3f0,
        object_patches::hk_data_world_native_destructor(Ptr<HkDataWorldNative>)
    ))
    .goes_by_address(&[0x00d8_7480])
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_world_destructor_deletes_the_cached_classes_and_clears_the_registries(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_memory_resource_container_destroy_container() {
    Diff::new(entry!(
        0x00e2_e710,
        object_patches::hk_memory_resource_container_destroy_container(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_destroy_resource_and_container_remove_one_entry(e, 2))
    .run()
    .assert_same();
}

#[test]
fn patch_insert_patch_record() {
    Diff::new(entry!(
        0x00db_a4d0,
        object_patches::insert_patch_record(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_insert_patch_record_inserts_a_record_in_order(e, 0),
        1 => prepare_insert_patch_record_inserts_a_record_in_order(e, 1),
        2 => prepare_insert_patch_record_inserts_a_record_in_order(e, 2),
        3 => prepare_insert_patch_record_inserts_a_record_in_order(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_memory_resource_handle_destructor() {
    Diff::new(entry!(
        0x00e2_ea40,
        object_patches::hk_memory_resource_handle_destructor(Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_handle_constructors_and_destructor(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_memory_resource_container_create_container() {
    Diff::new(entry!(0x00e2_efe0, object_patches::hk_memory_resource_container_create_container(Ptr, u32) -> u32))
       .goes_by_address(PATCH_CALLS)


       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_create_container_returns_an_existing_one_or_makes_a_new_one(e, 0),
1=>prepare_create_container_returns_an_existing_one_or_makes_a_new_one(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn patch_hk_data_object_util_get_type_from_member_type() {
    Diff::new(entry!(0x00dc_1c50, object_patches::hk_data_object_util_get_type_from_member_type(u32, u32, Ptr, u32) -> u32))
       .goes_by_address(PATCH_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 0),
1=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 1),
2=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 2),
3=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 3),
4=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 4),
5=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 5),
6=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 6),
7=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 7),
8=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 8),
9=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 9),
10=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 10),
11=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 11),
12=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 12),
13=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 13),
14=>prepare_the_data_type_comes_from_the_member_type_and_subtype(e, 14),
_=>unreachable!(),
})
       .goes_by_address(&[0x00d4_6f00, 0x00d4_6f20])
       .run().assert_same();
}

#[test]
fn patch_hk_memory_resource_handle_remove_external_link() {
    Diff::new(entry!(
        0x00e2_e430,
        object_patches::hk_memory_resource_handle_remove_external_link(Ptr, u32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clear_and_remove_external_links(e, 0),
        1 => prepare_clear_and_remove_external_links(e, 1),
        2 => prepare_clear_and_remove_external_links(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_insert_small_map() {
    Diff::new(entry!(
        0x00dc_3600,
        object_patches::insert_small_map(Ptr<HkMapBase>, Ptr, u32, u32, u32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_small_map_inserts_looks_up_clears_and_resizes(e, 0),
        1 => prepare_the_small_map_inserts_looks_up_clears_and_resizes(e, 3),
        2 => prepare_the_small_map_resizes_by_the_requested_count(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_memory_resource_container_destructor() {
    Diff::new(entry!(
        0x00e2_ec00,
        object_patches::hk_memory_resource_container_destructor(Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_container_constructors_and_destructor(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_data_world_native_constructor() {
    Diff::new(entry!(
        0x00db_b360,
        object_patches::hk_data_world_native_constructor(
            Ptr<HkDataWorldNative>,
        ) -> Ptr<HkDataWorldNative>
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_constructor_takes_both_registries_from_the_singleton(e, 0),
        1 => prepare_world_constructor_takes_both_registries_from_the_singleton(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_native_data_object_impl_create() {
    Diff::new(entry!(
        0x00db_b260,
        object_patches::hk_native_data_object_impl_create(Ptr<HkDataWorldNative>, u32) -> u32
    ))
    .goes_by_address(&[0x00cc_0120])
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_impl_create_wraps_a_known_pair(e),
        1 => prepare_impl_create_without_a_class_does_not_look_one_up(e),
        2 => prepare_impl_create_reports_and_clears_an_unregistered_class(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_resize_small_map() {
    Diff::new(entry!(
        0x00dc_3bf0,
        object_patches::resize_small_map(Ptr<HkMapBase>, Ptr, i32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_small_map_resizes_by_the_requested_count(e, 0),
        1 => prepare_the_small_map_resizes_by_the_requested_count(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_resize_large_map() {
    Diff::new(entry!(
        0x00dc_39b0,
        object_patches::resize_large_map(Ptr<HkMapBase>, Ptr, i32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_large_map_resizes_by_the_requested_count(e))
    .run()
    .assert_same();
}

#[test]
fn patch_destroy_job_storage() {
    Diff::new(entry!(
        0x00d0_55c0,
        object_patches::destroy_job_storage(Ptr)
    ))
    .goes_by_address(&[0x00cb_f490])
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_destructor_body_frees_the_rings_semaphores_rules_and_section(e, 1))
    .run()
    .assert_same();
}

#[test]
fn patch_cloner_copy_object_members() {
    Diff::new(entry!(
        0x00dc_58a0,
        object_patches::cloner_copy_object_members(Ptr<Cloner>, Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_an_object_has_every_member_copied_into_a_destination_object(e, 1))
    .run()
    .assert_same();
}

#[test]
fn patch_wake_job_queue() {
    Diff::new(entry!(
        0x00d0_48e0,
        object_patches::wake_job_queue(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_wake_job_queue_wakes_the_queue_with_jobs_and_a_waiting_thread(e, 0),
        1 => prepare_wake_job_queue_wakes_the_queue_with_jobs_and_a_waiting_thread(e, 1),
        2 => prepare_wake_job_queue_wakes_the_queue_with_jobs_and_a_waiting_thread(e, 2),
        3 => prepare_wake_job_queue_wakes_the_queue_with_jobs_and_a_waiting_thread(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_collect_referenced_classes() {
    Diff::new(entry!(
        0x00db_94b0,
        object_patches::collect_referenced_classes(Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collecting_a_class_reaches_what_it_depends_on(e, 0),
        1 => prepare_collecting_a_class_reaches_what_it_depends_on(e, 1),
        2 => prepare_collecting_a_class_reaches_what_it_depends_on(e, 2),
        3 => prepare_collecting_a_class_reaches_what_it_depends_on(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cb_1cb0])
    .run()
    .assert_same();
}

#[test]
fn patch_copier_get_member_class_and_check() {
    Diff::new(entry!(
        0x00dc_3a80,
        object_patches::copier_get_member_class_and_check(
            Ptr<Copier>,
            Ptr<HkClassMember>,
            Ptr,
        ) -> u32
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_attribute_names_the_class_a_data_object_stands_for(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_data_world_native_find_all_classes() {
    Diff::new(entry!(
        0x00db_b840,
        object_patches::hk_data_world_native_find_all_classes(Ptr<HkDataWorldNative>, u32)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_find_all_classes_appends_the_unflagged_classes(e),
        1 => prepare_world_find_all_classes_without_a_registry_does_nothing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_data_world_native_set_contents() {
    Diff::new(entry!(
        0x00db_b730,
        object_patches::hk_data_world_native_set_contents(Ptr<HkDataWorldNative>, u32, u32)
    ))
    .goes_by_address(&[0x00cc_0120])
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_set_contents_finds_the_class_of_a_virtual_object_or_by_name(e, 0),
        1 => prepare_world_set_contents_finds_the_class_of_a_virtual_object_or_by_name(e, 1),
        2 => prepare_world_set_contents_reports_an_unregistered_object(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d4_70f0])
    .run()
    .assert_same();
}

#[test]
fn patch_sort_patch_nodes() {
    Diff::new(
        entry!(0x00db_83c0, object_patches::sort_patch_nodes(i32, Ptr, Ptr, i32, Ptr, Ptr) -> i32),
    )
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_sort_step_places_each_node_after_what_it_leads_to(e, 0),
        1 => prepare_the_sort_step_places_each_node_after_what_it_leads_to(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_cloner_get_class_member_infos() {
    Diff::new(entry!(
        0x00dc_56f0,
        object_patches::cloner_get_class_member_infos(Ptr<Cloner>, Ptr<HkArrayBase>, Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_member_records_get_the_destination_classes_the_source_members_have(e))
    .run()
    .assert_same();
}

#[test]
fn patch_hk_memory_resource_container_parent_to() {
    Diff::new(entry!(0x00e2_e790, object_patches::hk_memory_resource_container_parent_to(Ptr, Ptr) -> u32))
       .goes_by_address(PATCH_CALLS)


       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_parent_to_moves_a_container_between_parents(e),
1=>prepare_parent_to_refuses_a_circular_dependency(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn patch_hk_job_queue_hk_job_queue() {
    Diff::new(entry!(0x00d0_5490, object_patches::hk_job_queue_hk_job_queue(Ptr, Ptr) -> Ptr))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_destructor_body_frees_the_rings_semaphores_rules_and_section(e, 0),
            1 => prepare_the_constructor_builds_the_rings_hooks_and_queues(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn patch_hk_memory_resource_handle_get_external_links() {
    Diff::new(entry!(
        0x00e2_e0b0,
        object_patches::hk_memory_resource_handle_get_external_links(Ptr, Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_external_links_split_the_path_at_dots(e))
    .goes_by_address(&[0x00d4_6fe0])
    .run()
    .assert_same();
}

#[test]
fn patch_hk_data_object_util_to_resource_with_registry() {
    Diff::new(entry!(0x00dc_3300, object_patches::hk_data_object_util_to_resource_with_registry(Ptr, Ptr) -> u32))
       .goes_by_address(PATCH_CALLS)

       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_resource_names_the_objects_and_sets_the_package_contents(e),
1=>prepare_a_resource_is_not_made_of_a_null_object_or_a_failed_copy(e, 0),
2=>prepare_a_resource_is_not_made_of_a_null_object_or_a_failed_copy(e, 1),
_=>unreachable!(),
})
       .goes_by_address(&[0x00cb_1870])
       .run().assert_same();
}

#[test]
fn patch_hk_version_patch_manager_prepare_patches() {
    Diff::new(entry!(0x00db_95c0, object_patches::hk_version_patch_manager_prepare_patches(Ptr, Ptr, Ptr, Ptr) -> u32))
       .goes_by_address(PATCH_CALLS)

       .inputs(&[Input::Of(&[0,1,2,3,4,5,6])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_prepare_patches_with_nothing_to_do_leaves_the_output_empty(e),
1=>prepare_prepare_patches_wraps_a_class_of_the_right_version_and_copies_new_classes(e),
2=>prepare_prepare_patches_reports_a_class_of_the_wrong_version(e),
3=>prepare_prepare_patches_stops_on_a_class_the_registry_lacks_and_on_bad_patches(e, 0),
4=>prepare_prepare_patches_stops_on_a_class_the_registry_lacks_and_on_bad_patches(e, 1),
5=>prepare_prepare_patches_stops_on_a_class_the_registry_lacks_and_on_bad_patches(e, 2),
6=>prepare_prepare_patches_undoes_the_patches_it_collected_on_the_scratch_world(e),
_=>unreachable!(),
})
       .goes_by_address(&[0x00dc_7d20, 0x00dc_80c0, 0x00dc_8270, 0x00dc_85a0, 0x00cb_1c60, 0x00cc_0280, 0x00dc_8870, 0x00d8_74d0, 0x00d8_7480])
       .goes_by_address(&[0x00cb_1bc0])
       .run().assert_same();
}

#[test]
fn patch_hk_job_queue_hw_setup_operator_() {
    Diff::new(
        entry!(0x00d0_5b50, object_patches::hk_job_queue_hw_setup_operator_(Ptr, Ptr) -> Ptr),
    )
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hw_setup_assignment_copies_the_words_and_the_array_of_arrays(e),
        1 => prepare_hw_setup_assignment_empties_the_extra_elements(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_apply_patches_finally() {
    Diff::new(entry!(0x00db_8000, object_patches::apply_patches_finally(Ptr, Ptr) -> u32))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_apply_patches_finally_creates_a_class_and_applies_its_entries(e),
            1 => prepare_apply_patches_finally_runs_the_entries_on_an_existing_class(e),
            2 => prepare_apply_patches_finally_stops_on_an_existing_class_and_removes_classes(e, 0),
            3 => prepare_apply_patches_finally_stops_on_an_existing_class_and_removes_classes(e, 1),
            _ => unreachable!(),
        })
        .goes_by_address(&[0x00dc_73f0, 0x00dc_7600, 0x00dc_7d20, 0x00dc_8870])
        .run()
        .assert_same();
}

#[test]
fn patch_cloner_find_dest_class() {
    Diff::new(entry!(
        0x00dc_5440,
        object_patches::cloner_find_dest_class(Ptr<Cloner>, u32) -> u32
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_an_object_has_every_member_copied_into_a_destination_object(e, 0),
        1 => prepare_a_missing_class_is_defined_parent_first_with_the_classes_its_members_use(e, 0),
        2 => prepare_a_missing_class_is_defined_parent_first_with_the_classes_its_members_use(e, 1),
        3 => prepare_a_missing_class_is_defined_parent_first_with_the_classes_its_members_use(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_job_queue_find_job_internal() {
    Diff::new(entry!(0x00d0_5840, object_patches::hk_job_queue_find_job_internal(Ptr, i32, Ptr, u32, Ptr) -> u32))
       .goes_by_address(PATCH_CALLS)

       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_find_job_internal_takes_a_job_from_the_threads_ring(e),
1=>prepare_find_job_internal_puts_a_refused_job_back_and_wakes_the_fed_queue(e),
2=>prepare_find_job_internal_answers_1_without_waiting_when_told_not_to(e),
3=>prepare_find_job_internal_waits_when_jobs_are_expected_and_answers_minus_one(e),
4=>prepare_find_job_internal_answers_2_and_wakes_all_when_the_main_thread_finds_nothing(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn patch_copier_copy_into_native_array() {
    Diff::new(entry!(
        0x00dc_1d30,
        object_patches::copier_copy_into_native_array(
            Ptr<Copier>,
            Ptr<HkArrayBase>,
            Ptr<HkClassMember>,
            Ptr,
        ) -> u32
    ))
    .goes_by_address(PATCH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_an_empty_array_and_unknown_subtypes_are_dealt_with_before_any_allocation(e),
        1 => prepare_object_arrays_are_copied_as_pointers_and_struct_arrays_in_place(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_copier_to_object() {
    Diff::new(entry!(
        0x00dc_4710,
        object_patches::copier_to_object(Ptr<Copier>, Ptr, Ptr) -> u32
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_converting_an_object_builds_a_resource_and_sets_the_headers_of_counted_objects(
                e,
            )
        }
        1 => prepare_a_native_object_with_a_vtable_that_cannot_be_finished_is_reported(e),
        2 => prepare_converting_gives_up_when_the_object_cannot_be_copied(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d4_70f0])
    .goes_by_address(&[0x00cb_1930])
    .run()
    .assert_same();
}

#[test]
fn patch_cloner_copy_array() {
    Diff::new(entry!(
        0x00dc_3d40,
        object_patches::cloner_copy_array(Ptr<Cloner>, Ptr, Ptr, i32)
    ))
    .goes_by_address(PATCH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_arrays_of_objects_are_copied_as_new_objects_of_the_destination(e),
        1 => prepare_arrays_of_structs_are_copied_member_by_member_through_swizzled_arrays(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_hk_job_queue_update_job_query_rules() {
    Diff::new(entry!(
        0x00d0_4590,
        object_patches::hk_job_queue_update_job_query_rules(Ptr)
    ))
    .goes_by_address(PATCH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_job_query_rules_without_groups_uses_one_queue_per_thread_set(e, 0),
        1 => prepare_update_job_query_rules_without_groups_uses_one_queue_per_thread_set(e, 1),
        2 => prepare_update_job_query_rules_with_groups_and_a_rule(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn patch_copier_fill_native_members() {
    Diff::new(entry!(
        0x00dc_2d60,
        object_patches::copier_fill_native_members(Ptr<Copier>, u32, Ptr) -> u32
    ))
    .goes_by_address(PATCH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_native_members_are_filled_by_their_type(e),
        1 => prepare_filling_stops_at_a_type_it_cannot_copy_and_follows_parent_classes(e, 0),
        2 => prepare_filling_stops_at_a_type_it_cannot_copy_and_follows_parent_classes(e, 1),
        3 => prepare_filling_stops_at_a_type_it_cannot_copy_and_follows_parent_classes(e, 2),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d8_6980])
    .run()
    .assert_same();
}

impl Rig<'_> {
    fn record_array(&mut self, records: &[[u32; 4]], capacity: u32) -> u32 {
        let array = self.e.mem.alloc(0xc);
        let data = self.e.mem.alloc(capacity.max(1) * 16);
        for (i, record) in records.iter().enumerate() {
            for (j, word) in record.iter().enumerate() {
                self.e
                    .mem
                    .set_u32(data + 16 * i as u32 + 4 * j as u32, *word);
            }
        }
        self.e.mem.set_u32(array, data);
        self.e.mem.set_u32(array + 4, records.len() as u32);
        self.e.mem.set_u32(array + 8, capacity);
        array
    }

    fn object_with(&mut self, slots: &[(u32, u32)]) -> u32 {
        let vtable = self.e.mem.alloc(0x40);
        for (slot, function) in slots {
            self.e.mem.set_u32(vtable + slot, *function);
        }
        let object = self.e.mem.alloc(0x10);
        self.e.mem.set_u32(object, vtable);
        object
    }

    fn install_iteration(&mut self, values: &[u32]) {
        let count = values.len() as u32;
        self.e.register_double(STRING_MAP_GET_ITERATOR, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        self.e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            e.mem.set_u8(a[1], u8::from(a[2] <= count));
            Ret::default()
        });
        let values = values.to_vec();
        self.e
            .register_double(STRING_MAP_GET_VALUE, move |_, a| Ret {
                eax: values[a[1] as usize - 1],
                ..Ret::default()
            });
        self.e.register_double(STRING_MAP_GET_NEXT, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        let calls = Rc::clone(&self.calls);
        self.e.register_double(EASY_FREE, move |_, a| {
            note(&calls, "easy_free", a);
            Ret::default()
        });
    }
}
fn grow(e: &mut Engine, array: u32, capacity: u32, entry: u32) {
    let size = e.mem.u32(array + 4);
    let old = e.mem.u32(array);
    let block = e.mem.alloc(capacity * entry);
    if size > 0 {
        let bytes = e.mem.bytes(old, size * entry);
        e.mem.write(block, &bytes);
    }
    e.mem.set_u32(array, block);
    e.mem.set_u32(array + 8, capacity);
}
fn key64(a: &[u32]) -> u64 {
    u64::from(a[0]) | (u64::from(a[1]) << 32)
}

const EASY_FREE: u32 = 0x00c8_56c0;
const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;
const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;
const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;
const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;

#[test]
fn patch_last_index_stops_at_rename_or_terminal_version() {
    Diff::new(entry!(0x00db_7de0,object_patches::last_patch_index(Ptr,u64,u32)->i32))
        .goes_by_address(PATCH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mut rig = Rig::new(e);
            let cache = rig.cache();
            let (a, b, z) = (rig.name(), rig.name(), rig.name());
            let first = rig.patch(a, a, 1, 2, &[]);
            let rename = rig.patch(a, b, 2, 3, &[]);
            let last = rig.patch(b, b, 3, NONE, &[]);
            let manager = rig.manager(cache, &[first, rename, last]);
            let start = rig.uid(cache, a, 1);
            let middle = rig.uid(cache, a, 2);
            let end = rig.uid(cache, b, 3);
            let missing = rig.uid(cache, z, 1);
            rig.set_map_value(manager + 0x18, start, 0);
            rig.set_map_value(manager + 0x18, middle, 1);
            rig.set_map_value(manager + 0x18, end, 2);
            let uid = match c.word(0) {
                0 => start,
                1 => end,
                _ => missing,
            };
            args![manager, uid, c.word(1)].to_vec()
        })
        .goes_by_address(&[0x00cb_1cb0])
        .run()
        .assert_same();
}

#[test]
fn patch_reachability_checks_branches_cycles_and_visited_nodes() {
    Diff::new(entry!(0x00db_7e70,object_patches::patch_reachable(u32,u32,Ptr,Ptr)->u32))
        .goes_by_address(PATCH_CALLS)
        .goes_by_address(&[0x00db_7e70])
        .inputs(&[Input::Of(&[3, 4, 9]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let mut rig = Rig::new(e);
            let map = rig.multimap();
            rig.link(map, 1, 2);
            rig.link(map, 2, 3);
            rig.link(map, 1, 4);
            rig.link(map, 2, 1);
            let seen = rig.record(&[0, 0, 3]);
            if c.word(1) != 0 {
                rig.set_map_value(seen, 1, 0);
            }
            args![c.word(0), 1u32, map, seen].to_vec()
        })
        .goes_by_address(&[0x00cb_18f0, 0x00cb_1870])
        .run()
        .assert_same();
}
