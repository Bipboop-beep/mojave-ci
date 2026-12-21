use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::world_simulation;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use world_simulation::HkpContinuousSimulation;
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABORT_FLAG: u32 = 0x0126_9200;
const ACTIVATION_CALLEES: [u32; 6] = [
    SET_TIME_INFORMATION,
    WARP_TIME,
    ADD_REFERENCE,
    REMOVE_REFERENCE,
    FIRE_ISLAND_ACTIVATED,
    ISLAND_CHECK_00D07120,
];
const ADD_REFERENCE: u32 = 0x00c9_0510;
const AGENT_APPEND_TRACK: u32 = 0x00cf_f290;
const AGENT_COPY_AND_RELINK_ENTRY: u32 = 0x00cf_eca0;
const AGENT_DEALLOCATE_ENTRY: u32 = 0x00cf_e020;
const ALLOCATE: u32 = 0x0200_0100;
const ALLOCATE_BLOCK: u32 = 0x0300_0100;
const ALLOCATE_FN: u32 = 0x0400_2104;
const ALLOCATOR: u32 = ROUTER_BLOCK + 0x40;
const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
const ARRAY_GROW: u32 = 0x00c9_0940;
const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
const ARRAY_REDUCE: u32 = 0x00c9_09d0;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const ARRAY_RESERVE_EXACT: u32 = 0x00c9_08c0;
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const BACK_STEP_MOTION_STATE: u32 = 0x00cf_1b10;
const BASE_SIMULATION_CALLBACK_FUNCTION: u32 = 0x00cf_9480;
const BASE_SIMULATION_CONSTRUCTOR: u32 = 0x00cf_87c0;
const BROAD_PHASE_LOCK: u32 = 0x00d9_7050;
const BROAD_PHASE_UNLOCK: u32 = 0x00d9_7060;
const CAN_ALLOCATE_FN: u32 = 0x0400_2124;
const COLLIDABLE_OWNER_OFFSET: u32 = 0x10;
const COLLISION_INPUT_STEP_INFO: u32 = 0x50;
const TOI_SOLVER_FIRST_FACTOR: u32 = 0x0101_6248;
const TOI_SOLVER_SECOND_FACTOR: u32 = 0x0104_f498;
const CONSTRAINT_ENTITIES: u32 = 0x0300_0210;
const CONSTRAINT_QUERY_IN_SET: u32 = 0x00cf_a6e0;
const CONSTRAINT_VTABLE: u32 = 0x0300_0200;
const CONTINUOUS_ADD_REFERENCE: u32 = 0x00c9_0510;
const CONTINUOUS_ALLOCATOR_VTABLE: u32 = 0x0400_2000;
const CONTINUOUS_DISPATCHER_ADD_PAIRS: u32 = 0x00cf_7080;
const CONTINUOUS_DISPATCHER_REMOVE_PAIRS: u32 = 0x00cf_70f0;
const CONTINUOUS_ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
const CONTINUOUS_ENTITY_COLLIDABLE: u32 = 0x10;
const CONTINUOUS_ENTITY_MOTION_STATE: u32 = 0xf0;
const CONTINUOUS_ENTITY_MOTION_TYPE: u32 = 0xe8;
const CONTINUOUS_ENTITY_WORLD: u32 = 8;
const CONTINUOUS_FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
const CONTINUOUS_ISLAND_ENTITY_COUNT: u32 = 0x4c;
const CONTINUOUS_MEMORY_ROUTER: u32 = 0x00c8_5750;
const CONTINUOUS_MEM_SET: u32 = 0x00cb_1280;
const CONTINUOUS_REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const CONTINUOUS_WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const CONTINUOUS_WORLD_BROAD_PHASE: u32 = 0x58;
const CONTINUOUS_WORLD_COLLISION_FILTER: u32 = 0x7c;
const CONTINUOUS_WORLD_COLLISION_INPUT: u32 = 0x78;
const CONTINUOUS_WORLD_SIMULATION: u32 = 8;
const DELETE_FN: u32 = 0x0400_2108;
const DIRTY_ISLAND_LESS: u32 = 0x00cb_3f90;
const DISPATCHER_ADD_PAIRS: u32 = 0x00cf_7080;
const DISPATCHER_REMOVE_DUPLICATES: u32 = 0x00cf_7130;
const DISPATCHER_REMOVE_PAIRS: u32 = 0x00cf_70f0;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const ENTITIES: [(u16, u16, u16); 3] = [(0x4185, 0x8209, 2), (0x0020, 0, 0), (0, 3, 1)];
const ENTITIES_CHECK: u32 = 0x00d2_8560;
const ENTITY_ACTIONS: u32 = 0x208;
const ENTITY_ACTIONS_SIZE: u32 = 0x20c;
const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
const ENTITY_BYTE_2A: u32 = 0x2a;
const ENTITY_CENTER_OF_MASS_1: u32 = 0x140;
const ENTITY_DELTA_ANGLE: u32 = 0x180;
const ENTITY_INV_DELTA_TIME: u32 = 0x14c;
const ENTITY_ISLAND: u32 = 0xcc;
const ENTITY_LINEAR_VELOCITY: u32 = 0x1b0;
const ENTITY_MASTERS: u32 = 0xac;
const ENTITY_MASTERS_COUNT: u32 = 0xb0;
const ENTITY_MASTER_CONSTRAINTS: u32 = 0xac;
const ENTITY_MASTER_CONSTRAINT_COUNT: u32 = 0xb0;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_QUALITY_TYPE: u32 = 0x2a;
const ENTITY_SET_CACHED_SHAPE_DATA: u32 = 0x00c9_c040;
const ENTITY_SIMULATION_ISLAND: u32 = 0xcc;
const ENTITY_SLAVE_CONSTRAINTS: u32 = 0xb4;
const ENTITY_SLAVE_CONSTRAINT_COUNT: u32 = 0xb8;
const ENTITY_SOLVER_DATA: u32 = 0xa4;
const ENTITY_SORT_CONSTRAINTS_SLAVES: u32 = 0x00c9_c860;
const ENTITY_STORAGE_INDEX: u32 = 0xa8;
const ENTITY_TAG_BYTE_E9: u32 = 0xe9;
const ENTITY_UID: u32 = 0xd4;
const ENTITY_UNIQUE_ID: u32 = 0xd4;
const ENTITY_WORLD: u32 = 0x08;
const ENTRIES_DETERMINISTIC_UNCHECKED: u32 = 0x00d0_81d0;
const ENTRY_COLLIDABLE_A: u32 = 0x10;
const ENTRY_COLLIDABLE_B: u32 = 0x14;
const ENTRY_CONTACT_MANAGER: u32 = 8;
const ENTRY_QUALITY_INDEX: u32 = 0xc;
const ERROR_OBJECT: u32 = 0x0126_8360;
const EVENT_CONTACT_MANAGER: u32 = 0x14;
const EVENT_ENTITY_A: u32 = 0xc;
const EVENT_ENTITY_B: u32 = 0x10;
const EVENT_FLAGS: u32 = 0x27;
const EVENT_QUALITY_BYTE: u32 = 8;
const EVENT_TIME: u32 = 0;
const FIRE_CONSTRAINT_REMOVED: u32 = 0x00d0_0a00;
const FIRE_INACTIVE_ENTITY_MOVED: u32 = 0x00d0_17b0;
const FIRE_ISLAND_ACTIVATED: u32 = 0x00d0_0fe0;
const FIRE_ISLAND_DEACTIVATED: u32 = 0x00d0_11b0;
const FIRE_ISLAND_POST_COLLIDE_CALLBACK: u32 = 0x00d0_1650;
const FIXED_MOTION_CONSTRUCTOR: u32 = 0x00d1_e160;
const FREE: u32 = 0x0200_0110;
const FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
const FREE_ARRAY: u32 = 0x0300_0120;
const FREE_BLOCK: u32 = 0x0300_0110;
const FREE_FN: u32 = 0x0400_2110;
const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;
const GET_TOI_VIOLATING_VELOCITIES: u32 = 0x00d9_f6f0;
const HK_SOLVE_UPLOAD: u32 = 0x00d8_92d0;
const INSTANCE_DATA: u32 = 0xc;
const INSTANCE_INTERNAL: u32 = 0x30;
const INSTANCE_PRIORITY: u32 = 0x1c;
const INTERNAL_ADD_ACCUMULATORS: u32 = 0x00d8_8670;
const INTERNAL_ADD_JACOBIAN_SCHEMAS: u32 = 0x00d8_8760;
const INTERNAL_ENTITY_A: u32 = 4;
const INTERNAL_ENTITY_B: u32 = 8;
const INTERPOLATE_MOTION_STATE: u32 = 0x00cf_1510;
const INVALIDATE_TIM: u32 = 0x00cc_0ea0;
const ISLAND_ADD_ACTION: u32 = 0x00d0_7470;
const ISLAND_ADD_ENTITY: u32 = 0x00d0_7420;
const ISLAND_ARRAY_38: u32 = 0x38;
const ISLAND_BUILD_UNION_FIND: u32 = 0x00d0_74c0;
const ISLAND_BYTES_USED: u32 = 0x58;
const ISLAND_BYTE_INDEX: u32 = 0x24;
const ISLAND_CHECK_00D07120: u32 = 0x00d0_7120;
const ISLAND_CONSTRAINT_COUNT: u32 = 0x1c;
const ISLAND_CONSTRUCTOR: u32 = 0x00d0_7830;
const ISLAND_DESTRUCTOR: u32 = 0x0300_0300;
const ISLAND_DIRTY_INDEX: u32 = 0x22;
const ISLAND_ENTITIES: u32 = 0x48;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_ENTITY_DATA: u32 = 0x48;
const ISLAND_FLAGS_25: u32 = 0x25;
const ISLAND_FLAGS_26: u32 = 0x26;
const ISLAND_INDEX: u32 = 0x20;
const ISLAND_REGISTER_ACTION: u32 = 0x00d0_7130;
const ISLAND_SECTORS: u32 = 0x5c;
const ISLAND_SECTOR_COUNT: u32 = 0x60;
const ISLAND_TIME: u32 = 0x44;
const ISLAND_TRACK_CAPACITY: u32 = 0x64;
const ISLAND_VTABLE: u32 = 0x0300_0200;
const KEYFRAMED_MOTION_CONSTRUCTOR: u32 = 0x00d1_dfa0;
const KEYFRAMED_MOTION_DESTRUCTOR: u32 = 0x00d1_dff0;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const LINKED_COLLIDABLE_GET_ENTRIES_SORTED: u32 = 0x00d0_8260;
const LINKED_COLLIDABLE_SORT_ENTRIES: u32 = 0x00d0_8210;
const MAP_CLEAR: u32 = 0x00cb_1a60;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
const MAP_FIND_KEY: u32 = 0x00cb_18f0;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_INSERT: u32 = 0x00cb_1870;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const MEM_SET: u32 = 0x00cb_1280;
const MERGE_CALLEES: [u32; 2] = [AGENT_APPEND_TRACK, WORLD_AFTER_MERGE];
const MOTION_COPY_STATE_AND_VELOCITIES: u32 = 0x00c8_6610;
const MOTION_DOUBLES: [u32; 11] = [
    KEYFRAMED_MOTION_DESTRUCTOR,
    MOTION_STATE_ASSIGN,
    MOTION_COPY_STATE_AND_VELOCITIES,
    MOTION_GET_MASS,
    RIGID_BODY_CREATE_DYNAMIC_MOTION,
    FREEZE_MOTION_STATE,
    ENTITY_SET_CACHED_SHAPE_DATA,
    WORLD_SET_MOTION_FLAGS,
    MEM_SET,
    REMOVE_REFERENCE,
    WORLD_GET_CURRENT_TIME,
];
const MOTION_FLOAT_TABLE: u32 = 0x010c_7948;
const MOTION_GET_MASS: u32 = 0x00c8_6430;
const MOTION_STATE_ASSIGN: u32 = 0x00c8_6660;
const MOTION_VTABLE: u32 = 0x0300_0100;
const NEW_ISLAND_BYTES: u32 = 0x70;
const OBJECT_SLOT_10: u32 = 0x0200_0300;
const OBJECT_SLOT_14: u32 = 0x0200_0304;
const OBJECT_SLOT_18: u32 = 0x0200_0308;
const OBJECT_SLOT_1C: u32 = 0x0200_030c;
const OBJECT_SLOT_20: u32 = 0x0200_0310;
const OBJECT_SLOT_2C: u32 = 0x0200_0314;
const OBJECT_SLOT_64: u32 = 0x0200_0318;
const OBJECT_SLOT_6C: u32 = 0x0200_031c;
const OBJECT_VTABLE: u32 = 0x0200_0200;
const ONE_STEP_INTEGRATE: u32 = 0x00d8_8580;
const OUTPUT_CONTACT_POINT: u32 = 0x3010;
const OUTPUT_PROPERTIES: u32 = 0x3050;
const OUTPUT_SEPARATING_VELOCITY: u32 = 0x3034;
const OUTPUT_TOI_TIME: u32 = 0x3030;
const PHANTOM_SET_BOUNDING_VOLUME_DATA: u32 = 0x00d0_7950;
const PROCESS_AGENT: u32 = 0x00cf_edd0;
const PROFILE_SLOT: u32 = 0x0126_835c;
const QUICK_SORT_RECURSIVE: u32 = 0x00dd_7d00;
const REMOVE_DUPLICATES: u32 = 0x00cf_7130;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const RESOURCE_MANAGER_CONSTRUCTOR: u32 = 0x00d9_fb90;
const RIGID_BODY_CREATE_DYNAMIC_MOTION: u32 = 0x00ca_8240;
const RIGID_MOTION_UTIL_STEP: u32 = 0x00d2_8680;
const ROUTER_BLOCK: u32 = 0x0400_1000;
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
const SET_ROTATION: u32 = 0x00cb_2d90;
const SET_TIME_INFORMATION: u32 = 0x00cf_1480;
const SET_TYPE_DOUBLES: [u32; 20] = [
    LINKED_COLLIDABLE_SORT_ENTRIES,
    ENTITY_SORT_CONSTRAINTS_SLAVES,
    ADD_REFERENCE,
    REMOVE_REFERENCE,
    0x00cb_4230,
    WORLD_UPDATE_COLLISION_FILTER_ON_ENTITY,
    0x00cb_5000,
    0x00cb_5dd0,
    0x00cb_4790,
    0x00cb_3ee0,
    0x00cb_4740,
    0x00cb_4640,
    0x00cb_5f50,
    0x00cb_3ca0,
    0x00cb_5570,
    AGENT_APPEND_TRACK,
    FREEZE_MOTION_STATE,
    SIMULATION_COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE,
    FIRE_INACTIVE_ENTITY_MOVED,
    WORLD_RUN_PENDING_OPERATIONS,
];
const SHUTDOWN_SOLVER: u32 = 0x00d8_8300;
const SIMULATION_COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;
const SIM_ENTITIES_MAP: u32 = 0x3c;
const SLOT_40: u32 = 0x0300_0040;
const SLOT_44: u32 = 0x0300_0044;
const SOLVER_INITIALIZE_BUFFER: u32 = 0x00d8_81d0;
const SOLVER_ACCUMULATORS_FIT: u32 = 0x00d8_8310;
const SOLVER_CONSTRAINTS_FIT: u32 = 0x00d8_8470;
const SOLVE_STEP_JACOBIANS: u32 = 0x00d8_aac0;
const SPLIT_FLOW_ALLOCATOR_VTABLE: u32 = 0x0300_0000;
const STACK_BASE: u32 = 0x0500_0000;
const STREAM: u32 = 0x0400_3000;
const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;
const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;
const STREAM_RECORDS: u32 = 0x0400_3100;
const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;
const SUB_SOLVE: u32 = 0x00d8_8340;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TOI_EVENT_SIZE: u32 = 0x70;
const TOI_TIME_NOT_SET: u32 = 0x0104_da48;
const TOI_TIME_SENTINEL: u32 = 0x0104_e138;
const UNION_FIND_CONSTRUCTOR: u32 = 0x00d2_7f70;
const UNION_FIND_FILL_SIZES: u32 = 0x00d2_8120;
const UNION_FIND_PICK_GROUP: u32 = 0x00d2_81b0;
const UNION_FIND_REINDEX: u32 = 0x00d2_82c0;
const VCALL_THIS: u32 = 0x7777_0000;
const WARP_TIME: u32 = 0x00cc_0ed0;
const WORLD_00C90E60: u32 = 0x00c9_0e60;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_AFTER_MERGE: u32 = 0x00c9_10a0;
const WORLD_AFTER_SPLIT: u32 = 0x00c9_1230;
const WORLD_AFTER_SPLIT_MOVE: u32 = 0x00c9_11f0;
const WORLD_BROAD_PHASE: u32 = 0x58;
const WORLD_BROAD_PHASE_DISPATCHER: u32 = 0x64;
const WORLD_BROAD_PHASE_QUERY_SIZE: u32 = 0x338;
const WORLD_BROAD_PHASE_UPDATE_SIZE: u32 = 0x33c;
const WORLD_CHECK_DETERMINISM: u32 = 0x00c9_10b0;
const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
const WORLD_COLLISION_FILTER: u32 = 0x7c;
const WORLD_COLLISION_INPUT: u32 = 0x78;
const WORLD_CONSTRAINT_LISTENERS_SIZE: u32 = 0x144;
const WORLD_CONSTRAINT_UTIL_REMOVE: u32 = 0x00d2_7820;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
const WORLD_DISPATCHER: u32 = 0x64;
const WORLD_ENQUEUE_OPERATION: u32 = 0x00c9_1160;
const WORLD_FIXED_ISLAND: u32 = 0x20;
const WORLD_GET_CURRENT_PSI_TIME: u32 = 0x00c9_1030;
const WORLD_GET_CURRENT_TIME: u32 = 0x00c9_1020;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
const WORLD_INTEGER_2F4: u32 = 0x2f4;
const WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT: u32 = 0x198;
const WORLD_LOCK_COUNT: u32 = 0x94;
const WORLD_LOCK_ISLAND: u32 = 0x00c9_11d0;
const WORLD_MIN_ISLAND_SIZE: u32 = 0xb4;
const WORLD_PENDING_OPERATIONS: u32 = 0x8c;
const WORLD_PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const WORLD_RANK_BYTE_FIRST: u32 = 0x305;
const WORLD_RANK_BYTE_SECOND: u32 = 0x306;
const WORLD_ROTATE_NORMAL: u32 = 0xdc;
const WORLD_RUN_PENDING_BODY_OPERATIONS: u32 = 0x00c9_1140;
const WORLD_RUN_PENDING_OPERATIONS: u32 = 0x00c9_1120;
const WORLD_SET_MOTION_FLAGS: u32 = 0x00c9_0ed0;
const WORLD_SIMULATION: u32 = 0x08;
const WORLD_SIZE_OF_TOI_EVENT_QUEUE: u32 = 0x334;
const WORLD_STEP_TIME: u32 = 0x1d0;
const WORLD_TAG_BYTE_307: u32 = 0x307;
const WORLD_UNLOCK_CALLBACK_A: u32 = 0x00c9_1120;
const WORLD_UNLOCK_ISLAND: u32 = 0x00c9_1210;
const WORLD_UPDATE_COLLISION_FILTER_ON_ENTITY: u32 = 0x00c9_46e0;
const WORLD_VALUE_300: u32 = 0x300;
const WORLD_VIOLATED_CONSTRAINT_ARRAY: u32 = 0x1b8;
const WORLD_WANT_ISLANDS: u32 = 0xc8;
const SIMULATION_CALLS: &[u32] = &[
    0x00a2_9680,
    0x00c7_f700,
    0x00c8_5750,
    0x00c9_08c0,
    0x00c9_0940,
    0x00c9_0e60,
    0x00c9_0ed0,
    0x00c9_1020,
    0x00c9_1030,
    0x00c9_10a0,
    0x00c9_10b0,
    0x00c9_1120,
    0x00c9_1140,
    0x00c9_1160,
    0x00c9_11d0,
    0x00c9_1210,
    0x00c9_46e0,
    0x00c9_c040,
    0x00ca_8240,
    0x00cb_1280,
    0x00cb_1600,
    0x00cb_1a90,
    0x00cb_2d90,
    0x00cb_3ca0,
    0x00cb_3d10,
    0x00cb_3dd0,
    0x00cb_3fd0,
    0x00cb_4230,
    0x00cb_4640,
    0x00cb_4740,
    0x00cb_4790,
    0x00cb_4c60,
    0x00cb_5000,
    0x00cb_5100,
    0x00cb_5310,
    0x00cb_5420,
    0x00cb_5570,
    0x00cb_5dd0,
    0x00cb_5f50,
    0x00cb_6e70,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cc_0ea0,
    0x00cc_0ed0,
    0x00cd_1e20,
    0x00cf_1480,
    0x00cf_87c0,
    0x00cf_edd0,
    0x00d0_0a00,
    0x00d0_0fe0,
    0x00d0_11b0,
    0x00d0_1650,
    0x00d0_17b0,
    0x00d0_7120,
    0x00d0_7470,
    0x00d0_81d0,
    0x00d0_bc20,
    0x00d0_bd30,
    0x00d0_be80,
    0x00d0_bf30,
    0x00d0_c6d0,
    0x00d0_c790,
    0x00d0_cb00,
    0x00d0_cde0,
    0x00d0_ceb0,
    0x00d0_d150,
    0x00d0_d2c0,
    0x00d0_d3f0,
    0x00d0_d8b0,
    0x00d0_e210,
    0x00d0_e4b0,
    0x00d0_f2e0,
    0x00d0_f300,
    0x00d1_05b0,
    0x00d1_0710,
    0x00d1_dff0,
    0x00d1_e160,
    0x00d2_7820,
    0x00d8_8300,
    0x00d8_8310,
    0x00d8_92d0,
    0x00d9_7050,
    0x00d9_7060,
    0x00d9_fb90,
    0x00dd_7d00,
];

type Seen = Rc<RefCell<Vec<(Vec<i32>, u32, u32)>>>;
type ContinuousSeen = Rc<RefCell<Vec<Vec<u32>>>>;
type Accumulator = ([f32; 4], [f32; 4]);
fn read_vec4(e: &Engine, address: u32) -> [f32; 4] {
    [
        e.mem.f32(address),
        e.mem.f32(address + 4),
        e.mem.f32(address + 8),
        e.mem.f32(address + 12),
    ]
}
fn write_vec4(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (i, lane) in value.iter().enumerate() {
        e.mem.set_f32(address + 4 * i as u32, *lane);
    }
}
struct Solve {
    world: u32,
    island: u32,
    a: u32,
    event: u32,
    manager: u32,
    limits: u32,
    solver: u32,
    flags: u32,
    bodies: u32,
}
struct CollisionPair {
    this: u32,
    first: u32,
    second: u32,
    third: u32,
}
struct Scene {
    world: u32,
    island: u32,
}
struct Rig {
    world: u32,
    parents: u32,
    entities: u32,
    union_find: u32,
    flags: u32,
    flag_bytes: u32,
}
fn activation_scene(e: &mut Engine) -> (u32, [u32; 3], [u32; 2]) {
    let w = world(e);
    let (other, target, active) = (island(e, 0, &[]), island(e, 1, &[]), island(e, 0, &[]));
    let first = entity(e, target);
    let second = entity(e, target);
    array(e, target + ISLAND_ENTITIES, &[first, second], 8);
    e.mem.set_u32(target + ISLAND_ENTITY_COUNT, 2);
    let sole = entity(e, active);
    array(e, active + ISLAND_ENTITIES, &[sole], 8);
    e.mem.set_u32(active + ISLAND_ENTITY_COUNT, 1);
    array(e, w + WORLD_INACTIVE_ISLANDS, &[other, target], 4);
    array(e, w + WORLD_ACTIVE_ISLANDS, &[active], 4);
    e.mem.set_u8(w + WORLD_RANK_BYTE_FIRST, 1);
    e.mem.set_u8(w + WORLD_RANK_BYTE_SECOND, 2);
    e.mem.set_u8(w + WORLD_TAG_BYTE_307, 1);
    e.mem.set_u8(first + ENTITY_TAG_BYTE_E9, 3);
    e.mem.set_f32(target + ISLAND_TIME, 1.5);
    e.mem.set_f32(w + WORLD_STEP_TIME, 0.25);
    e.mem.set_u32(w + WORLD_COLLISION_INPUT, 0xc0ffee);
    e.mem.set_u32(target + 0x30, 7);
    e.mem.set_u32(target + 0x34, 7);
    (w, [other, target, active], [first, second])
}

fn agent_entry(e: &mut Engine, manager: u32, quality: i8, first: u32, second: u32) -> u32 {
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
    e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, quality);
    for (slot, body) in [(ENTRY_COLLIDABLE_A, first), (ENTRY_COLLIDABLE_B, second)] {
        let collidable = body + CONTINUOUS_ENTITY_COLLIDABLE;

        e.mem.set_i8(
            collidable + COLLIDABLE_OWNER_OFFSET,
            -(CONTINUOUS_ENTITY_COLLIDABLE as i8),
        );
        e.mem.set_u32(entry + slot, collidable);
    }
    entry
}

fn array(e: &mut Engine, header: u32, values: &[u32], capacity: u32) {
    let data = e.mem.alloc(capacity * 4);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *v);
    }
    e.mem.set_u32(header, data);
    e.mem.set_u32(header + 4, values.len() as u32);
    e.mem.set_u32(header + 8, capacity);
}

fn array_header(e: &mut Engine, header: u32, capacity: u32) {
    split_flow_array(e, header, &[], capacity);
}

fn body(e: &mut Engine, motion_type: u8, uid: u32, storage_index: u16, island: u32) -> u32 {
    let body = e.mem.alloc(0x220);
    e.mem
        .set_u8(body + CONTINUOUS_ENTITY_MOTION_TYPE, motion_type);
    e.mem.set_u32(body + ENTITY_UID, uid);
    e.mem.set_u16(body + ENTITY_STORAGE_INDEX, storage_index);
    e.mem.set_u32(body + ENTITY_SIMULATION_ISLAND, island);
    body
}

fn bounded_body(e: &mut Engine, low: [u32; 3], high: [u32; 3]) -> u32 {
    let body = e.mem.alloc(0x220);
    for axis in 0..3u32 {
        e.mem.set_u32(body + 0x30 + 4 * axis, low[axis as usize]);
        e.mem.set_u32(body + 0x40 + 4 * axis, high[axis as usize]);
        e.mem.set_u8(body + 0x3c + axis, axis as u8 + 1);
        e.mem.set_u8(body + 0x4c + axis, 1);
    }
    e.mem.set_u8(body + 0x3f, 1);
    body
}

fn broad_phase_world(e: &mut Engine) -> (u32, u32, u32) {
    let world = e.mem.alloc(0x350);
    let broad_phase = object(e, 0x10);
    let dispatcher = e.mem.alloc(0x10);
    e.mem.set_u32(world + WORLD_BROAD_PHASE, broad_phase);
    e.mem.set_u32(world + WORLD_DISPATCHER, dispatcher);
    e.mem.set_u32(world + WORLD_COLLISION_INPUT, 0x4000);
    e.mem.set_u32(world + WORLD_BROAD_PHASE_QUERY_SIZE, 4);
    e.mem.set_u32(world + WORLD_COLLISION_FILTER, 0x6000);
    (world, broad_phase, dispatcher)
}

fn collide_fixture(e: &mut Engine) -> (u32, Ptr<HkpContinuousSimulation>, u32, u32) {
    let world = continuous_world(e);
    let this = simulation(e, world);
    let island = e.mem.alloc(0x80);
    let islands = continuous_word_array(e, &[island], 1);
    for k in 0..3 {
        let word = e.mem.u32(islands + 4 * k);
        e.mem
            .set_u32(world + CONTINUOUS_WORLD_ACTIVE_ISLANDS + 4 * k, word);
    }
    let step_info = e.mem.alloc(0x10);
    for (k, value) in [1.0f32, 3.0, 2.0, 0.5].iter().enumerate() {
        e.mem.set_f32(step_info + 4 * k as u32, *value);
    }
    e.mem.set_f32(world + WORLD_VALUE_300, 2.0);
    e.mem.set_i32(world + WORLD_INTEGER_2F4, 3);
    e.set_global(TOI_TIME_NOT_SET, 123.0f32);
    (world, this, island, step_info)
}

fn continuous_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
    e.map(ROUTER_BLOCK, 0x1000);
    e.map(STREAM, 0x1000);
    e.map(STACK_BASE, 0x4_0000);
    e.mem.set_u32(ROUTER_BLOCK, STACK_BASE);
    e.mem.set_u32(ROUTER_BLOCK + 0x10, ALLOCATOR);
    e.mem.set_u32(ALLOCATOR, CONTINUOUS_ALLOCATOR_VTABLE);
    e.put_vtable(
        CONTINUOUS_ALLOCATOR_VTABLE,
        &[
            0,
            ALLOCATE_FN,
            DELETE_FN,
            0,
            FREE_FN,
            0,
            0,
            0,
            0,
            CAN_ALLOCATE_FN,
        ],
    );
    e.register_double(CONTINUOUS_MEMORY_ROUTER, |_, _| ret(ROUTER_BLOCK));
    e.register_double(ALLOCATE_FN, |e, a| ret(e.mem.alloc(a[1])));
    e.register_double(DELETE_FN, |_, _| Ret::default());
    e.register_double(FREE_FN, |_, _| Ret::default());
    e.register_double(CAN_ALLOCATE_FN, |_, _| ret(1));
    e.mem.set_u32(STREAM + 4, STREAM_RECORDS);
    e.mem.set_u32(STREAM + 0xc, STREAM_RECORDS);
    e.set_global(PROFILE_SLOT, 5u32);
    e.register_double(TLS_GET_VALUE, |_, a| {
        assert_eq!(a, [5]);
        ret(STREAM)
    });
}

fn continuous_word_array(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
    let array = e.mem.alloc(16);
    let data = e.mem.alloc(4 * capacity.max(1));
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *item);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, items.len() as u32);
    e.mem.set_u32(array + 8, capacity);
    array
}

fn continuous_world(e: &mut Engine) -> u32 {
    let world = e.mem.alloc(0x400);
    let input = e.mem.alloc(0x100);
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_COLLISION_INPUT, input);
    let dispatcher = e.mem.alloc(0x2000);
    e.mem
        .set_u32(world + WORLD_COLLISION_DISPATCHER, dispatcher);
    e.mem.set_u32(input, dispatcher);
    world
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
}

fn entity(e: &mut Engine, island: u32) -> u32 {
    let entity = e.mem.alloc(0x120);
    e.mem.set_u32(entity + ENTITY_ISLAND, island);
    e.mem.set_u32(entity + ENTITY_MOTION, MOTION_VTABLE);
    entity
}

fn event_at(e: &Engine, this: Ptr<HkpContinuousSimulation>, index: i32) -> u32 {
    e.get(this, HkpContinuousSimulation::event_data) + index as u32 * TOI_EVENT_SIZE
}

fn events(e: &mut Engine, this: Ptr<HkpContinuousSimulation>, count: i32) -> u32 {
    let data = e.mem.alloc(TOI_EVENT_SIZE * count.max(1) as u32);
    e.set(this, HkpContinuousSimulation::event_data, data);
    e.set(this, HkpContinuousSimulation::event_count, count);
    e.set(
        this,
        HkpContinuousSimulation::event_capacity,
        0x8000_0000 | count as u32,
    );
    data
}

fn fill_island(e: &mut Engine, s: &Scene, count: u32) -> Vec<u32> {
    let island = s.island;
    let entities: Vec<u32> = (0..count).map(|_| split_flow_entity(e, island)).collect();
    split_flow_array(e, island + ISLAND_ENTITIES, &entities, 8);
    e.mem.set_u32(island + ISLAND_ENTITY_COUNT, count);
    split_flow_array(e, island + ISLAND_ARRAY_38, &[], 4);
    e.mem.set_u16(island + ISLAND_INDEX, 0);
    e.mem.set_u32(s.world + WORLD_FIXED_ISLAND, 0x7777);

    e.mem.set_u32(island + ISLAND_TRACK_CAPACITY, 0x8000_0000);
    entities
}

fn grow(e: &mut Engine, array: u32, capacity: u32) -> Ret {
    let size = e.mem.u32(array + 4);
    let fresh = e.mem.alloc(capacity * 4);
    let old = e.mem.bytes(e.mem.u32(array), size * 4);
    e.mem.write(fresh, &old);
    e.mem.set_u32(array, fresh);
    e.mem.set_u32(array + 8, capacity);
    Ret::default()
}

fn grow_double(e: &mut Engine) {
    e.register_double(ARRAY_GROW, |e, a| {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let data = e.mem.alloc(element * (capacity * 2).max(1));
        let old = e.mem.bytes(e.mem.u32(array), element * capacity);
        e.mem.write(data, &old);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, (capacity * 2).max(1));
        Ret::default()
    });
}

fn instance(e: &mut Engine, first: u32, second: u32, priority: u8) -> u32 {
    let instance = e.mem.alloc(0x40);
    let internal = e.mem.alloc(0x40);
    e.mem.set_u32(instance + INSTANCE_INTERNAL, internal);
    e.mem.set_u32(internal, instance);
    e.mem.set_u32(internal + INTERNAL_ENTITY_A, first);
    e.mem.set_u32(internal + INTERNAL_ENTITY_B, second);
    e.mem.set_u8(instance + INSTANCE_PRIORITY, priority);
    instance
}

fn island(e: &mut Engine, index: u16, entities: &[u32]) -> u32 {
    let island = e.mem.alloc(0x80);
    e.mem.set_u32(island, ISLAND_VTABLE);
    e.mem.set_u16(island + ISLAND_INDEX, index);
    e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
    array(e, island + ISLAND_ENTITIES, entities, 8);
    e.mem
        .set_u32(island + ISLAND_ENTITY_COUNT, entities.len() as u32);
    island
}

fn island_split_rig(
    e: &mut Engine,
    count: u32,
    entities: &[(u16, u16, u16)],
    groups: &[u32],
) -> Rig {
    let world = e.mem.alloc(0x400);
    e.mem.set_u8(world + 0x305, 1);
    e.mem.set_u8(world + 0x306, 2);
    e.mem.set_u32(world + 0xb4, 30);
    let parents = e.mem.alloc(0x10);
    e.mem.set_u32(parents + 4, count);
    let entity_data = e.mem.alloc(4 * entities.len().max(1) as u32);
    for (i, &(first, second, masters)) in entities.iter().enumerate() {
        let entity = e.mem.alloc(0x100);
        e.mem.set_u16(entity + 0xea, first);
        e.mem.set_u16(entity + 0xec, second);
        e.mem.set_u16(entity + 0xb0, masters);
        e.mem.set_u32(entity_data + 4 * i as u32, entity);
    }
    let entity_array = e.mem.alloc(0x10);
    e.mem.set_u32(entity_array, entity_data);
    e.mem.set_u32(entity_array + 4, entities.len() as u32);
    let group_data = e.mem.alloc(4 * groups.len().max(1) as u32);
    for (i, &g) in groups.iter().enumerate() {
        e.mem.set_u32(group_data + 4 * i as u32, g);
    }
    let inner = e.mem.alloc(0x10);
    e.mem.set_u32(inner, group_data);
    let union_find = e.mem.alloc(0x10);
    e.mem.set_u32(union_find, inner);
    let flag_bytes = e.mem.alloc(0x20);
    for i in 0..0x20 {
        e.mem.set_u8(flag_bytes + i, 0x77);
    }
    let flags = e.mem.alloc(8);
    e.mem.set_u32(flags, flag_bytes);
    Rig {
        world,
        parents,
        entities: entity_array,
        union_find,
        flags,
        flag_bytes,
    }
}

fn island_state_rig(e: &mut Engine, recorded: &[u32]) -> Log {
    e.map(0x0100_0000, 0x0030_0000);
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let router = e.mem.alloc(0x20);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
    e.register_double(ARRAY_RESERVE_MORE, |e, a| grow(e, a[1], 8));
    e.register_double(ARRAY_RESERVE_EXACT, |e, a| grow(e, a[1], a[2]));
    for &address in recorded {
        let log = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    e.put_vtable(MOTION_VTABLE, &[0; 0x12]);
    e.mem.set_u32(MOTION_VTABLE + 0x40, SLOT_40);
    e.mem.set_u32(MOTION_VTABLE + 0x44, SLOT_44);
    for slot in [SLOT_40, SLOT_44] {
        let log = Rc::clone(&log);
        e.register_double(slot, move |_, a| {
            log.borrow_mut().push((slot, a.to_vec()));
            Ret::default()
        });
    }
    e.put_vtable(ISLAND_VTABLE, &[ISLAND_DESTRUCTOR]);
    let seen = Rc::clone(&log);
    e.register_double(ISLAND_DESTRUCTOR, move |_, a| {
        seen.borrow_mut().push((ISLAND_DESTRUCTOR, a.to_vec()));
        Ret::default()
    });
    log
}

fn island_world(e: &mut Engine) -> (u32, u32) {
    let world = e.mem.alloc(0x350);
    let fixed = e.mem.alloc(0x6c);
    e.mem.set_u32(world + WORLD_FIXED_ISLAND, fixed);
    (world, fixed)
}

fn less_double(e: &mut Engine, log: &Log) {
    let log = Rc::clone(log);
    e.register_double(0x0900_0001, move |e, a| {
        log.borrow_mut().push((0x0900_0001, a.to_vec()));
        e.mem.set_u8(a[0], u8::from(a[1] < a[2]));
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
}

fn log(_e: &mut Engine) {}

fn log_double(e: &mut Engine, log: &Log, address: u32) {
    let log = Rc::clone(log);
    e.register_double(address, move |_, a| {
        log.borrow_mut().push((address, a.to_vec()));
        Ret::default()
    });
}

fn map_doubles(e: &mut Engine) -> Rc<RefCell<Vec<u32>>> {
    let keys: Rc<RefCell<Vec<u32>>> = Rc::default();
    e.register_double(MAP_RESERVE, |e, a| {
        e.mem.set_i32(a[0] + 8, 7);
        Ret::default()
    });
    let inserted = keys.clone();
    e.register_double(MAP_INSERT, move |_, a| {
        inserted.borrow_mut().push(a[2]);
        Ret::default()
    });
    let known = keys.clone();
    e.register_double(MAP_FIND_KEY, move |_, a| {
        ret(if known.borrow().contains(&a[1]) { 0 } else { 8 })
    });
    quiet(e, &[MAP_CLEAR_AND_DEALLOCATE, MAP_DESTRUCTOR]);
    keys
}

fn merge_scene(e: &mut Engine) -> (u32, [u32; 2], [u32; 3], [u32; 2]) {
    let w = world(e);
    let (kept, gone) = (island(e, 0, &[]), island(e, 1, &[]));
    let kept_entities = [entity(e, kept), entity(e, kept)];
    let gone_entity = entity(e, gone);
    array(e, kept + ISLAND_ENTITIES, &kept_entities, 4);
    e.mem.set_u32(kept + ISLAND_ENTITY_COUNT, 2);
    array(e, gone + ISLAND_ENTITIES, &[gone_entity], 4);
    e.mem.set_u32(gone + ISLAND_ENTITY_COUNT, 1);
    let instances = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
    let masters = e.mem.alloc(0x60);
    e.mem.set_u32(masters, instances[0]);
    e.mem.set_u32(masters + 0x30, instances[1]);
    e.mem.set_u32(gone_entity + ENTITY_MASTERS, masters);
    e.mem.set_u16(gone_entity + ENTITY_MASTERS_COUNT, 2);
    let owners = [e.mem.alloc(0x20), e.mem.alloc(0x20), e.mem.alloc(0x20)];
    array(e, kept + ISLAND_ARRAY_38, &[owners[0]], 4);
    array(e, gone + ISLAND_ARRAY_38, &[owners[1], 0, owners[2]], 4);
    array(e, w + WORLD_INACTIVE_ISLANDS, &[kept, gone], 4);
    array(e, w + WORLD_DIRTY_ISLANDS, &[gone], 4);
    e.mem.set_u16(gone + ISLAND_DIRTY_INDEX, 0);
    e.mem.set_u32(kept + ISLAND_CONSTRAINT_COUNT, 5);
    e.mem.set_u32(gone + ISLAND_CONSTRAINT_COUNT, 3);
    e.mem.set_u8(gone + ISLAND_FLAGS_25, 0x0c | 0x10);
    e.mem.set_u8(gone + ISLAND_FLAGS_26, 0x04);
    (
        w,
        [kept, gone],
        [kept_entities[0], kept_entities[1], gone_entity],
        instances,
    )
}

fn motion_entity(e: &mut Engine) -> u32 {
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(entity + ENTITY_MOTION, OBJECT_VTABLE);
    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);
    e.mem.write(entity + 0xe4, &[0x11, 0x22, 0x33, 0x44]);
    entity
}

fn next_aligned_frame(e: &mut Engine, size: u32) -> u32 {
    (e.next_stack_local(size + 0x10) + 0xf) & !0xf
}

fn object(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size);
    e.mem.set_u32(block, OBJECT_VTABLE);
    block
}

fn collision_pair(e: &mut Engine, float: f32, flag: u32) -> CollisionPair {
    e.map(0x0104_d000, 0x2000);
    e.map(0x0126_9000, 0x1000);
    e.mem.set_f32(0x0104_da48, float);
    e.mem.set_f64(0x0104_e138, 0.0);
    e.mem.set_u32(0x0126_9200, flag);
    let this = e.mem.alloc(0x20);
    let first = e.mem.alloc(0x40);
    let second = e.mem.alloc(0x80);
    let third = e.mem.alloc(0x3100);
    let base = e.mem.alloc(0x2000);
    e.mem.set_u32(second, base);
    e.mem.set_u8(first + 0xc, 2);
    e.mem.set_u32(base + 0x80 + 0x1c20 + 0x10, 0xabcd);
    let owner = e.mem.alloc(8);
    e.put_vtable(0x0900_0000, &[0, 0, 0, 0, 0, 0, 0x0900_0118]);
    e.mem.set_u32(owner, 0x0900_0000);
    e.mem.set_u32(first + 8, owner);
    e.mem.set_u32(first + 0x10, 0x11);
    e.mem.set_u32(first + 0x14, 0x22);
    e.register_double(0x0900_0118, |_, _| Ret::default());
    e.register_double(0x00cf_edd0, |_, _| Ret::default());
    e.register_double(0x00d0_d150, |_, _| Ret::default());

    CollisionPair {
        this,
        first,
        second,
        third,
    }
}

fn pair_array(e: &mut Engine, pairs: &[(u32, u32)]) -> u32 {
    let array = e.mem.alloc(16);
    let data = e.mem.alloc(8 * pairs.len().max(1) as u32);
    for (i, (entry, other)) in pairs.iter().enumerate() {
        e.mem.set_u32(data + 8 * i as u32, *entry);
        e.mem.set_u32(data + 8 * i as u32 + 4, *other);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, pairs.len() as u32);
    e.mem.set_u32(array + 8, 0x8000_0000 | pairs.len() as u32);
    array
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}

fn record(e: &mut Engine, log: &Log, address: u32, answer: u32) {
    let log = Rc::clone(log);
    e.register_double(address, move |_, a| {
        log.borrow_mut().push((address, a.to_vec()));
        Ret {
            eax: answer,
            ..Ret::default()
        }
    });
}

fn record_array(e: &mut Engine, instances: &[u32], capacity: u32) -> u32 {
    let array = e.mem.alloc(16);
    let data = e.mem.alloc(12 * capacity.max(1));
    for (i, instance) in instances.iter().enumerate() {
        e.mem.set_u32(data + 12 * i as u32, *instance);
        e.mem.set_u32(data + 12 * i as u32 + 4, 0x100 + i as u32);
        e.mem.set_u32(data + 12 * i as u32 + 8, 0x200 + i as u32);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, instances.len() as u32);
    e.mem.set_u32(array + 8, capacity);
    array
}

fn reindex_double(e: &mut Engine, count: u32, seen: &Seen) {
    let seen = Rc::clone(seen);
    e.register_double(UNION_FIND_REINDEX, move |e, a| {
        let marks = e.mem.u32(a[1]);
        let words = (0..count)
            .map(|i| e.mem.i32(marks + 4 * i))
            .collect::<Vec<_>>();
        seen.borrow_mut().push((words, a[2], a[3]));
        Ret::default()
    });
}

fn reporting_manager(e: &mut Engine, address: u32, seen: ContinuousSeen) -> u32 {
    e.register_double(address, move |_, a| {
        seen.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    virtual_object(e, &[(0x20, address)])
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn rig(e: &mut Engine) -> u32 {
    e.map(0x0100_0000, 0x0030_0000);

    let router = e.mem.alloc(0x20);
    let allocator = e.mem.alloc(0x10);
    let stack = e.mem.alloc(0x1000);
    e.mem.set_u32(router, stack);
    e.mem.set_u32(router + 0x10, allocator);
    e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
    e.put_vtable(ALLOCATOR_VTABLE, &[0, ALLOCATE, 0, 0, FREE]);
    e.register_double(ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register_double(FREE, |_, _| 0u32.into_ret());
    e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let (array, element) = (a[1], a[2]);
        let size = e.mem.u32(array + 4);
        let capacity = ((e.mem.u32(array + 8) & 0x3fff_ffff) * 2).max(4);
        let fresh = e.mem.alloc(capacity * element);
        let old = e.mem.bytes(e.mem.u32(array), size * element);
        e.mem.write(fresh, &old);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
        0u32.into_ret()
    });

    let mut words = vec![0u32; 28];
    words[0x10 / 4] = OBJECT_SLOT_10;
    words[0x14 / 4] = OBJECT_SLOT_14;
    words[0x18 / 4] = OBJECT_SLOT_18;
    words[0x1c / 4] = OBJECT_SLOT_1C;
    words[0x20 / 4] = OBJECT_SLOT_20;
    words[0x2c / 4] = OBJECT_SLOT_2C;
    words[0x64 / 4] = OBJECT_SLOT_64;
    words[0x6c / 4] = OBJECT_SLOT_6C;
    e.put_vtable(OBJECT_VTABLE, &words);
    for slot in [
        OBJECT_SLOT_10,
        OBJECT_SLOT_14,
        OBJECT_SLOT_18,
        OBJECT_SLOT_1C,
        OBJECT_SLOT_20,
        OBJECT_SLOT_2C,
        OBJECT_SLOT_64,
        OBJECT_SLOT_6C,
    ] {
        e.register_double(slot, |_, _| 0u32.into_ret());
    }
    router
}

fn router_with_stack(e: &mut Engine) -> (u32, u32) {
    let router = e.mem.alloc(0x20);
    let stack = e.mem.alloc(0x1000);
    e.mem.set_u32(router, stack);
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    (router, stack)
}

fn scene(
    e: &mut Engine,
    entity_groups: &[u32],
    sizes: &[u32],
    picked: u32,
    nothing_to_split: bool,
) -> Scene {
    e.map(0x0100_0000, 0x0030_0000);
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let router = e.mem.alloc(0x20);
    let stack = e.mem.alloc(0x1000);
    e.mem.set_u32(router, stack);
    for (i, group) in entity_groups.iter().enumerate() {
        e.mem.set_u32(stack + 4 * i as u32, *group);
    }
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(router + 0x10, allocator);
    e.mem.set_u32(allocator, SPLIT_FLOW_ALLOCATOR_VTABLE);
    e.put_vtable(
        SPLIT_FLOW_ALLOCATOR_VTABLE,
        &[0, ALLOCATE_BLOCK, FREE_BLOCK, 0, FREE_ARRAY],
    );
    e.register_double(MEMORY_ROUTER, move |_, _| router.into_ret());
    let new_island = e.mem.alloc(NEW_ISLAND_BYTES);
    e.register_double(ALLOCATE_BLOCK, move |_, a| {
        assert_eq!(a[1], 0x6c);
        new_island.into_ret()
    });
    for address in [FREE_BLOCK, FREE_ARRAY] {
        record(e, &log, address, 0);
    }
    for address in [
        MEM_SET,
        WORLD_AFTER_SPLIT_MOVE,
        WORLD_AFTER_SPLIT,
        AGENT_COPY_AND_RELINK_ENTRY,
        ARRAY_REDUCE,
        UNION_FIND_REINDEX,
    ] {
        record(e, &log, address, 0);
    }
    let seen = Rc::clone(&log);
    e.register_double(UNION_FIND_CONSTRUCTOR, move |e, a| {
        seen.borrow_mut().push((UNION_FIND_CONSTRUCTOR, a.to_vec()));

        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        Ret::default()
    });
    record(e, &log, ISLAND_BUILD_UNION_FIND, nothing_to_split as u32);
    record(e, &log, UNION_FIND_PICK_GROUP, picked);
    let group_sizes = sizes.to_vec();
    let seen = Rc::clone(&log);
    e.register_double(UNION_FIND_FILL_SIZES, move |e, a| {
        seen.borrow_mut().push((UNION_FIND_FILL_SIZES, a.to_vec()));
        let split_flow_array = a[1];
        let data = e.mem.u32(split_flow_array);
        for (i, size) in group_sizes.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *size);
        }
        e.mem
            .set_u32(split_flow_array + 4, group_sizes.len() as u32);
        Ret::default()
    });
    e.register_double(ISLAND_CONSTRUCTOR, |e, a| {
        let island = a[0];
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
        array_header(e, island + ISLAND_ENTITIES, 8);
        a[0].into_ret()
    });
    e.register_double(ARRAY_RESERVE_MORE, |_, _| Ret::default());
    e.register_double(ARRAY_RESERVE_EXACT, |_, _| Ret::default());

    e.register_double(AGENT_DEALLOCATE_ENTRY, |e, a| {
        let used = e.mem.u32(a[0]).wrapping_sub(0x20);
        e.mem.set_u32(a[0], used);
        Ret::default()
    });
    e.put_vtable(CONSTRAINT_VTABLE, &[0, 0, 0, 0, CONSTRAINT_ENTITIES]);
    let world = e.mem.alloc(0x400);
    let island = e.mem.alloc(0x80);
    e.mem.set_u32(island, 0);
    let list = e.mem.alloc(0x10);
    split_flow_array(e, list, &[], 4);

    let _stack_top = stack;
    Scene { world, island }
}

fn set_event(e: &mut Engine, event: u32, time: f32, first: u32, second: u32, manager: u32) {
    e.mem.set_f32(event + EVENT_TIME, time);
    e.mem.set_u32(event + EVENT_ENTITY_A, first);
    e.mem.set_u32(event + EVENT_ENTITY_B, second);
    e.mem.set_u32(event + EVENT_CONTACT_MANAGER, manager);
}

fn set_vtable(e: &mut Engine, object: u32, slots: &[(u32, u32)]) {
    let vtable = e.mem.alloc(0x100);
    for (offset, target) in slots {
        e.mem.set_u32(vtable + offset, *target);
    }
    e.mem.set_u32(object, vtable);
}

fn simulation(e: &mut Engine, world: u32) -> Ptr<HkpContinuousSimulation> {
    let this: Ptr<HkpContinuousSimulation> = e.new_object();
    e.set(this, HkpContinuousSimulation::world, Ptr::new(world));
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_SIMULATION, this.addr());
    this
}

fn solve_fixture(e: &mut Engine, rounds: i32) -> Solve {
    let world = continuous_world(e);
    let _input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    let island = e.mem.alloc(0x80);
    e.mem.set_u32(island + 0x18, world);
    let simulation_object = virtual_object(e, &[(0x48, 0x0600_0148)]);
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_SIMULATION, simulation_object);
    let a = body(e, 1, 1, 0, island);
    let b = body(e, 1, 2, 1, island);
    for body in [a, b] {
        e.mem.set_u32(body + CONTINUOUS_ENTITY_WORLD, world);
        let ms = body + CONTINUOUS_ENTITY_MOTION_STATE;
        write_vec4(e, ms + 0x80, [1.0, 2.0, 3.0, 0.0]);
        write_vec4(e, ms + 0x50, [10.0, 20.0, 30.0, 40.0]);
    }
    let entity_array = continuous_word_array(e, &[a, b], 2);
    e.mem
        .set_u32(island + ISLAND_ENTITY_DATA, e.mem.u32(entity_array));
    e.mem.set_u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT, 2);

    let manager = virtual_object(e, &[(0x14, 0x0600_0214), (0x10, 0x0600_0210)]);
    let contact_manager = virtual_object(e, &[(0x48, 0x0600_0248)]);
    let event = e.mem.alloc(TOI_EVENT_SIZE);
    set_event(e, event, 1.0, a, b, contact_manager);
    let limits = e.mem.alloc(0x20);
    for (k, word) in [1u32, 100, 100, 100, rounds as u32, 1].iter().enumerate() {
        e.mem.set_u32(limits + 4 * k as u32, *word);
    }
    let solver = e.mem.alloc(0x80);
    let accumulators = e.mem.alloc(0x400);
    e.mem.set_u32(solver + 0xc, accumulators);
    let solver_table = e.mem.alloc(0x400);
    e.mem.set_u32(solver + 0x18, solver_table);
    let table = e.mem.alloc(8);
    let flags = e.mem.alloc(4);
    e.mem.set_u32(flags, table);
    let bodies = continuous_word_array(e, &[], 8);

    e.register_double(SET_ROTATION, |e, a| {
        write_vec4(e, a[0], [1.0, 0.0, 0.0, 0.0]);
        write_vec4(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
        write_vec4(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
        Ret::default()
    });
    quiet(
        e,
        &[
            INTERPOLATE_MOTION_STATE,
            BACK_STEP_MOTION_STATE,
            INVALIDATE_TIM,
            HK_SOLVE_UPLOAD,
            INTERNAL_ADD_ACCUMULATORS,
            INTERNAL_ADD_JACOBIAN_SCHEMAS,
            SUB_SOLVE,
            ONE_STEP_INTEGRATE,
            SOLVE_STEP_JACOBIANS,
            GET_COLLISION_ENTRIES_SORTED,
            0x0600_0148,
            0x0600_0248,
            0x0600_0214,
            0x0600_0210,
        ],
    );
    Solve {
        world,
        island,
        a,
        event,
        manager,
        limits,
        solver,
        flags,
        bodies,
    }
}

fn split_flow_array(e: &mut Engine, header: u32, values: &[u32], capacity: u32) {
    let data = e.mem.alloc(capacity * 4 + 4);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *v);
    }
    e.mem.set_u32(header, data);
    e.mem.set_u32(header + 4, values.len() as u32);
    e.mem.set_u32(header + 8, capacity);
}

fn split_flow_entity(e: &mut Engine, island: u32) -> u32 {
    let split_flow_entity = e.mem.alloc(0x120);
    e.mem.set_u32(split_flow_entity + ENTITY_ISLAND, island);
    split_flow_entity
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for &addr in addrs {
        e.register_double(addr, |_, _| 0u32.into_ret());
    }
}

fn toi_simulation(
    e: &mut Engine,
    queued: &[(f32, u32, u32)],
) -> (u32, Ptr<HkpContinuousSimulation>, u32) {
    let world = continuous_world(e);
    let this = simulation(e, world);
    set_vtable(e, this.addr(), &[(0x44, 0x0600_1044), (0x3c, 0x0600_103c)]);
    e.register_double(0x0600_1044, |_, _| Ret::default());
    e.register_double(0x0600_103c, |_, _| Ret::default());
    let manager = virtual_object(
        e,
        &[
            (0x44, 0x0600_0044),
            (0x20, 0x0600_0020),
            (0x48, 0x0600_0048),
        ],
    );
    e.register_double(0x0600_0044, |_, _| Ret::default());
    e.register_double(0x0600_0020, |_, _| Ret::default());
    e.register_double(0x0600_0048, |_, _| Ret::default());
    let data = events(e, this, queued.len() as i32);
    for (i, (time, uid_a, uid_b)) in queued.iter().enumerate() {
        let a = body(e, 1, *uid_a, 0, 0x111);
        let b = body(e, 1, *uid_b, 0, 0x222);
        set_event(e, data + i as u32 * TOI_EVENT_SIZE, *time, a, b, manager);
    }
    (world, this, manager)
}

fn virtual_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (offset, target) in slots {
        e.mem.set_u32(vtable + offset, *target);
    }
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    object
}

fn word_array(e: &mut Engine, header: u32, values: &[u32]) {
    let data = e.mem.alloc(values.len() as u32 * 4 + 4);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(data + i as u32 * 4, *v);
    }
    e.mem.set_u32(header, data);
    e.mem.set_u32(header + 4, values.len() as u32);
    e.mem.set_u32(header + 8, values.len() as u32 | 0x8000_0000);
}

fn words(e: &Engine, header: u32) -> Vec<u32> {
    let data = e.mem.u32(header);
    (0..e.mem.u32(header + 4))
        .map(|i| e.mem.u32(data + 4 * i))
        .collect()
}

fn world(e: &mut Engine) -> u32 {
    e.mem.alloc(0x400)
}

fn prepare_update_entity_bp_exchanges_the_pairs(e: &mut Engine, stage: u32) -> Vec<u32> {
    let router = rig(e);
    stub(
        e,
        &[
            ENTITY_BATCH_RECALC_AABB,
            DISPATCHER_REMOVE_DUPLICATES,
            DISPATCHER_REMOVE_PAIRS,
            DISPATCHER_ADD_PAIRS,
            WORLD_ENQUEUE_OPERATION,
            WORLD_RUN_PENDING_OPERATIONS,
            WORLD_RUN_PENDING_BODY_OPERATIONS,
        ],
    );
    let (world, _broad_phase, _dispatcher) = broad_phase_world(e);
    let entity = e.mem.alloc(0x220);

    e.register_double(ENTITY_BATCH_RECALC_AABB, move |_e, _a| 0u32.into_ret());

    e.register_double(OBJECT_SLOT_2C, move |e, a| {
        let _low: Vec<u32> = (0..3).map(|i| e.mem.u32(a[2] + i * 4)).collect();

        let _high: Vec<u32> = (0..3).map(|i| e.mem.u32(a[2] + 0x10 + i * 4)).collect();

        let (added, removed) = (a[4], a[5]);
        let data = e.mem.u32(added);
        e.mem.set_u32(data, 1);
        e.mem.set_u32(added + 4, 2);
        let data = e.mem.u32(removed);
        e.mem.set_u32(data, 2);
        e.mem.set_u32(removed + 4, 1);
        0u32.into_ret()
    });
    e.mem.set_u32(entity + 0x10, 0x7777);
    for (i, v) in [100u32, 200, 300].iter().enumerate() {
        e.mem.set_u32(entity + 0x30 + i as u32 * 4, *v);
        e.mem.set_u32(entity + 0x40 + i as u32 * 4, *v - 50);
    }

    e.mem.write(entity + 0x3c, &[1, 2, 3, 2]);
    e.mem.write(entity + 0x4c, &[4, 5, 6]);
    let _ = e.mem.u32(router);
    if stage == 0 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_5750, &args![world, entity]);

    e.mem.set_u32(world + WORLD_LOCK_COUNT, 1);
    if stage == 1 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_5750, &args![world, entity]);

    e.mem.set_u32(world + WORLD_LOCK_COUNT, 0);
    e.mem.set_u32(entity + 0x10, 0);
    args![world, entity].to_vec()
}

fn prepare_merge_and_update_keep_their_records_at_the_exe_frame_offsets(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(
        e,
        &[
            WORLD_ENQUEUE_OPERATION,
            ENTITY_BATCH_RECALC_AABB,
            WORLD_RUN_PENDING_OPERATIONS,
            WORLD_RUN_PENDING_BODY_OPERATIONS,
            DISPATCHER_REMOVE_DUPLICATES,
            DISPATCHER_REMOVE_PAIRS,
            DISPATCHER_ADD_PAIRS,
        ],
    );
    let (world, _, _) = broad_phase_world(e);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(world + WORLD_LOCK_COUNT, 1);

    let _ = e.next_stack_local(0x14);
    e.call(0x00cb_5570, &args![world, entity, entity]);

    let _frame = next_aligned_frame(e, 0x70);
    if stage == 0 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_5750, &args![world, entity]);

    e.mem.set_u32(world + WORLD_LOCK_COUNT, 0);
    e.mem.set_u32(entity + 0x10, 0x7777);
    e.mem.set_u32(entity + 0x30, 2);
    e.mem.set_u32(entity + 0x40, 1);
    let _ = next_aligned_frame(e, 0x70);
    args![world, entity].to_vec()
}

fn prepare_marking_an_island_inactive_puts_it_in_the_dirty_list_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = island_state_rig(e, &[]);
    let w = world(e);
    array(e, w + WORLD_DIRTY_ISLANDS, &[0x2222], 4);
    let island = island(e, 0, &[]);
    e.mem.set_u8(island + ISLAND_FLAGS_26, 0xff);
    if stage == 0 {
        return args![w, island].to_vec();
    }

    e.call(0x00cb_5420, &args![w, island]);

    args![w, island].to_vec()
}

fn prepare_bfc0_drops_the_events_of_the_agents_contact_manager(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    events(e, this, 5);
    let (m, x, y) = (0x7001u32, 0x7002u32, 0x7003u32);
    for (i, manager) in [m, x, m, y, m].iter().enumerate() {
        let event = event_at(e, this, i as i32);
        set_event(e, event, i as f32, 0, 0, *manager);
    }
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, m);
    args![this, entry].to_vec()
}

fn prepare_c3e0_cancels_the_events_of_one_body(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let seen = ContinuousSeen::default();
    let a = body(e, 1, 1, 0, 0x111);
    let b = body(e, 1, 2, 0, 0x222);
    let d = body(e, 1, 4, 0, 0x444);
    let f = body(e, 1, 5, 0, 0x555);
    let data = events(e, this, 3);
    let managers: Vec<u32> = (0..3)
        .map(|_| reporting_manager(e, 0x0600_0020, seen.clone()))
        .collect();
    set_event(e, data, 1.0, d, f, managers[0]);
    set_event(e, data + TOI_EVENT_SIZE, 2.0, a, b, managers[1]);
    set_event(e, data + 2 * TOI_EVENT_SIZE, 3.0, f, a, managers[2]);
    args![this, f].to_vec()
}

fn prepare_queue_dirty_island_marks_and_lists_the_island(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = rig(e);
    let world = e.mem.alloc(0x350);
    let island = e.mem.alloc(0x6c);
    e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);

    e.mem.set_u8(island + ISLAND_FLAGS_26, 0x21);
    if stage == 0 {
        return args![world, island].to_vec();
    }

    e.call(0x00cb_5500, &args![world, island]);

    e.mem.set_u8(island + ISLAND_FLAGS_26, 0x28);
    args![world, island].to_vec()
}

fn prepare_island_goes_into_the_dirty_list_once_inside_the_critical_section(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log: Log = Rc::default();
    log_double(e, &log, ENTER_CRITICAL_SECTION);
    log_double(e, &log, LEAVE_CRITICAL_SECTION);
    let allocator = e.mem.alloc(0x10);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    log_double(e, &log, ARRAY_RESERVE_MORE);
    let world = e.mem.alloc(0x100);
    e.mem.set_u32(world + 0xc0, 0x7000);
    let list = e.mem.alloc(16);
    e.mem.set_u32(world + 0x40, list);
    e.mem.set_u32(world + 0x44, 2);
    e.mem.set_u32(world + 0x48, 0x8000_0004);
    let island = e.mem.alloc(0x80);
    e.mem.set_u8(island + 0x26, 0xff);
    e.mem.set_u16(island + 0x22, 0xffff);
    if stage == 0 {
        return args![world, island].to_vec();
    }

    e.call(0x00cb_5480, &args![world, island]);

    let _order: Vec<u32> = log.borrow().iter().map(|(a, _)| *a).collect();

    e.mem.set_u16(island + 0x22, 1);
    args![world, island].to_vec()
}

fn prepare_are_velocities_ok_returns_the_last_element_that_raised_the_limit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    continuous_engine(e);
    let dispatcher = e.mem.alloc(0x2000);
    let context = e.mem.alloc(8);
    e.mem.set_u32(context, dispatcher);
    let constraint = e.mem.alloc(0x40);
    e.mem.set_i8(constraint + INSTANCE_PRIORITY, 3);
    let info = e.mem.alloc(0x10);
    e.mem.set_u32(info, constraint);
    e.mem.set_f32(info + 8, 1.5);
    e.mem.set_f32(dispatcher + (3 << 6) + 0x1c54, 1.0);
    let velocities = e.mem.alloc(0x40);
    for (i, v) in [1.0f32, -3.0, 2.0, 5.0, f32::NAN].iter().enumerate() {
        e.mem.set_f32(velocities + 4 * i as u32, *v);
    }
    if stage == 0 {
        return args![2.0f32, info, velocities, 5i32, context].to_vec();
    }

    let _ = e
        .call(0x00d0_bd30, &args![2.0f32, info, velocities, 5i32, context])
        .i32();
    if stage == 1 {
        return args![0.25f32, info, velocities, 5i32, context].to_vec();
    }

    let _ = e
        .call(
            0x00d0_bd30,
            &args![0.25f32, info, velocities, 5i32, context],
        )
        .i32();
    args![2.0f32, info, velocities, 0i32, context].to_vec()
}

fn prepare_splitting_all_islands_walks_the_active_list_from_the_end(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let s = scene(e, &[], &[], 0, true);
    fill_island(e, &s, 0);
    let world = s.world;
    let (first, second, third) = (e.mem.alloc(0x80), e.mem.alloc(0x80), e.mem.alloc(0x80));
    split_flow_array(e, world + WORLD_ACTIVE_ISLANDS, &[first, second, third], 4);
    for island in [first, second, third] {
        e.mem.set_u16(island + ISLAND_INDEX, 0);
    }

    e.mem.set_u8(third + ISLAND_FLAGS_25, 1);
    e.mem.set_u8(first + ISLAND_FLAGS_25, 2);
    if stage == 0 {
        return args![world].to_vec();
    }

    e.call(0x00cb_6f30, &args![world]);

    e.mem.set_u8(world + WORLD_WANT_ISLANDS, 1);
    args![world].to_vec()
}

fn prepare_the_bp_updates_keep_their_locals_at_the_exe_frame_offsets(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(
        e,
        &[
            ENTITY_BATCH_RECALC_AABB,
            DISPATCHER_ADD_PAIRS,
            DISPATCHER_REMOVE_PAIRS,
            PHANTOM_SET_BOUNDING_VOLUME_DATA,
        ],
    );
    let (world, _, _) = broad_phase_world(e);
    let simulation = object(e, 0x10);
    e.mem.set_u32(world + WORLD_SIMULATION, simulation);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(entity + 0x10, 0x7777);

    let _frame = next_aligned_frame(e, 0x50);
    if stage == 0 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_59f0, &args![world, entity]);

    let phantom = object(e, 0x40);
    let _ = next_aligned_frame(e, 0x40);
    if stage == 1 {
        return args![world, phantom].to_vec();
    }

    e.call(0x00cb_5b10, &args![world, phantom]);

    let _block = e.next_stack_local(0x2c);
    if stage == 2 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_5c10, &args![world, entity]);

    let _ = e.next_stack_local(0x1c);
    args![world, phantom].to_vec()
}

fn prepare_remove_phantom_bp_removes_the_pairs(e: &mut Engine, stage: u32) -> Vec<u32> {
    let router = rig(e);
    stub(e, &[DISPATCHER_REMOVE_PAIRS]);
    let (world, _, _dispatcher) = broad_phase_world(e);
    e.register_double(OBJECT_SLOT_1C, |e, a| {
        let array = a[2];
        let data = e.mem.u32(array);
        e.mem.set_u32(data, 0xfeed);
        e.mem.set_u32(array + 4, 2);
        0u32.into_ret()
    });
    let _ = e.mem.u32(router);
    if stage == 0 {
        return args![world, 0x3000u32].to_vec();
    }

    e.call(0x00cb_5d00, &args![world, 0x3000u32]);

    e.register_double(OBJECT_SLOT_1C, |_, _| 0u32.into_ret());
    args![world, 0x3000u32].to_vec()
}

fn prepare_d105b0_copies_the_block_and_quiets_the_floats(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let source = e.mem.alloc(0x140);
    let dest = e.mem.alloc(0x140);
    for i in 0..0x140 {
        e.mem.set_u8(source + i, (i % 251) as u8 + 1);
    }
    const FLOATS: [u32; 14] = [
        0x0, 0x4, 0x8, 0xc, 0x50, 0x54, 0x58, 0x5c, 0x60, 0x10c, 0x110, 0x11c, 0x120, 0x128,
    ];
    for offset in FLOATS {
        e.mem.set_u32(source + offset, 0x7f80_0001);
    }

    e.mem.set_u32(source + 0x10, 0x7f80_0003);
    args![dest, source].to_vec()
}

fn prepare_be80_moves_records_touching_fixed_or_keyframed_bodies_to_the_front(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let moving = body(e, 1, 1, 0, 0);
    let keyframed = body(e, 4, 2, 0, 0);
    let fixed = body(e, 5, 3, 0, 0);
    let instances = [
        instance(e, moving, moving, 1),
        instance(e, keyframed, moving, 1),
        instance(e, moving, moving, 1),
        instance(e, moving, fixed, 1),
    ];
    let array = record_array(e, &instances, 4);
    let counter = e.mem.alloc(4);
    args![array, counter, 4i32].to_vec()
}

fn prepare_be80_only_scans_the_last_n_records(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let moving = body(e, 1, 1, 0, 0);
    let fixed = body(e, 5, 3, 0, 0);
    let instances = [
        instance(e, fixed, moving, 1),
        instance(e, moving, moving, 1),
        instance(e, moving, fixed, 1),
    ];
    let array = record_array(e, &instances, 3);
    let counter = e.mem.alloc(4);
    e.mem.set_u32(counter, 1);
    args![array, counter, 2i32].to_vec()
}

fn prepare_remove_constraint_takes_a_lock_only_when_none_is_held(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(
        e,
        &[
            WORLD_CONSTRAINT_UTIL_REMOVE,
            FIRE_CONSTRAINT_REMOVED,
            WORLD_RUN_PENDING_OPERATIONS,
            WORLD_RUN_PENDING_BODY_OPERATIONS,
        ],
    );
    let world = e.mem.alloc(0x350);
    e.mem.set_u32(world + WORLD_CONSTRAINT_LISTENERS_SIZE, 1);
    e.mem.set_u32(world + WORLD_PENDING_OPERATIONS, 1);
    let owner = e.mem.alloc(0x40);
    e.mem.set_u8(owner + ISLAND_FLAGS_25, 0xff);
    let constraint = e.mem.alloc(0x20);
    e.mem.set_u32(constraint + 8, owner);
    if stage == 0 {
        return args![world, constraint, 1u32].to_vec();
    }

    e.call(0x00cb_3dd0, &args![world, constraint, 1u32]);

    e.mem.set_u32(world + WORLD_LOCK_COUNT, 3);
    if stage == 1 {
        return args![world, constraint, 0u32].to_vec();
    }

    e.call(0x00cb_3dd0, &args![world, constraint, 0u32]);

    args![world, constraint, 1u32].to_vec()
}

fn prepare_owner_info_is_taken_off_the_owner_and_the_record(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let owner = e.mem.alloc(0x40);
    for (offset, value) in [(0xc, 100u32), (0x10, 200), (0x14, 300)] {
        e.mem.set_u32(owner + offset, value);
    }
    let info = e.mem.alloc(0x20);
    for (offset, value) in [(4, 5u32), (8, 6), (0xc, 7)] {
        e.mem.set_u32(info + offset, value);
    }
    let instance = e.mem.alloc(0x40);
    if stage == 0 {
        return args![owner, instance, info].to_vec();
    }

    e.call(0x00cb_7480, &args![owner, instance, info]);

    let record = e.mem.alloc(0x40);
    e.mem.set_u16(record + 0x14, 50);
    e.mem.set_u16(record + 0x16, 3);
    e.mem.set_u16(record + 0x18, 60);
    e.mem.set_u32(instance + 0x30, record);
    args![owner, instance, info].to_vec()
}

fn prepare_c6d0_moves_the_records_whose_bodies_are_both_at_state_0x10(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let bodies: Vec<u32> = (0..4).map(|i| body(e, 1, i + 1, i as u16, 0)).collect();
    let table = e.mem.alloc(8);
    for (i, state) in [0x10u8, 0x10, 0x10, 0].iter().enumerate() {
        e.mem.set_u8(table + i as u32, *state);
    }
    let flags = e.mem.alloc(4);
    e.mem.set_u32(flags, table);
    let instances = [
        instance(e, bodies[0], bodies[3], 1),
        instance(e, bodies[0], bodies[1], 1),
        instance(e, bodies[1], bodies[2], 1),
    ];
    let array = record_array(e, &instances, 3);
    let counter = e.mem.alloc(4);
    args![array, counter, flags].to_vec()
}

fn prepare_remove_island_slot_fills_the_hole_with_the_last_island(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    let world = e.mem.alloc(0x350);
    let islands: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x6c)).collect();
    for (i, island) in islands.iter().enumerate() {
        e.mem.set_u16(island + ISLAND_INDEX, i as u16);
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
    }

    let list = e.mem.alloc(12);
    word_array(e, list, &islands);
    e.mem
        .set_u32(world + WORLD_INACTIVE_ISLANDS, e.mem.u32(list));
    e.mem.set_u32(world + WORLD_INACTIVE_ISLANDS + 4, 3);
    if stage == 0 {
        return args![world, islands[0]].to_vec();
    }

    e.call(0x00cb_4000, &args![world, islands[0]]);

    let list = e.mem.alloc(12);
    word_array(e, list, &islands[..2]);
    e.mem.set_u32(world + WORLD_ACTIVE_ISLANDS, e.mem.u32(list));
    e.mem.set_u32(world + WORLD_ACTIVE_ISLANDS + 4, 2);
    e.mem.set_u8(islands[1] + ISLAND_FLAGS_26, 1);
    e.mem.set_u16(islands[1] + ISLAND_INDEX, 1);
    args![world, islands[1]].to_vec()
}

fn prepare_remove_entity_constraints_removes_masters_then_slaves_last_first(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &[ADD_REFERENCE, 0x00cb_3dd0]);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(entity + ENTITY_WORLD, 0x9000);
    let masters = e.mem.alloc(0x60);
    e.mem.set_u32(masters, 0xa0);
    e.mem.set_u32(masters + 0x30, 0xa1);
    e.mem.set_u32(entity + 0xac, masters);
    e.mem.set_u16(entity + 0xb0, 2);
    let slaves = e.mem.alloc(8);
    e.mem.set_u32(slaves, 0xb0);
    e.mem.set_u32(slaves + 4, 0xb1);
    e.mem.set_u32(entity + 0xb4, slaves);
    e.mem.set_u32(entity + 0xb8, 2);
    let out = e.mem.alloc(12);
    e.mem.set_u32(out + 8, 0x8000_0000);
    args![entity, out].to_vec()
}

fn prepare_bf30_resets_the_accumulators_from_the_bodies_velocities(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let accumulators = e.mem.alloc(0x400);
    let table = e.mem.alloc(0x400);
    let context = e.mem.alloc(0x40);
    e.mem.set_u32(context + 0xc, accumulators);
    e.mem.set_u32(context + 0x18, table);
    let solver_data = 0x80u32;
    let accumulator = accumulators + solver_data;
    let body = body(e, 1, 1, 0, 0);
    e.mem.set_u32(body + ENTITY_SOLVER_DATA, solver_data);
    e.mem.write(body + ENTITY_LINEAR_VELOCITY, &[7; 16]);
    let source = table + ((solver_data >> 7) << 5) + 0x10;
    e.mem.write(source, &[9; 16]);
    e.mem.write(accumulator + 0x50, &[5; 16]);
    let entities = continuous_word_array(e, &[body], 1);
    let during = Rc::new(RefCell::new(None));
    let during_in = during.clone();
    e.register_double(SET_ROTATED_DIR, move |e, a| {
        *during_in.borrow_mut() = Some((a.to_vec(), e.mem.bytes(a[1], 16)));
        Ret::default()
    });
    args![context, entities].to_vec()
}

fn prepare_add_phantom_bp_stores_the_bounding_volume(e: &mut Engine) -> Vec<u32> {
    let router = rig(e);
    stub(e, &[PHANTOM_SET_BOUNDING_VOLUME_DATA, DISPATCHER_ADD_PAIRS]);
    let (world, _, _dispatcher) = broad_phase_world(e);
    let phantom = object(e, 0x40);
    e.register_double(OBJECT_SLOT_10, |e, a| {
        let array = a[3];
        let data = e.mem.u32(array);
        e.mem.set_u32(data, 0xbeef);
        e.mem.set_u32(array + 4, 1);
        0u32.into_ret()
    });
    let _ = e.mem.u32(router);
    args![world, phantom].to_vec()
}

fn prepare_c030_gathers_boxes_and_handles_for_the_broad_phase_and_removes_duplicates(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let broad_phase = virtual_object(e, &[(0x2c, 0x0600_002c)]);
    e.mem.set_u32(broad_phase + 0x10, 1);
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_BROAD_PHASE, broad_phase);
    let first = bounded_body(e, [10, 20, 30], [50, 60, 70]);

    let second = bounded_body(e, [100, 20, 30], [5, 60, 70]);
    let entities = continuous_word_array(e, &[first, second], 2);
    let added = continuous_word_array(e, &[], 4);
    let removed = continuous_word_array(e, &[], 4);
    quiet(
        e,
        &[BROAD_PHASE_LOCK, BROAD_PHASE_UNLOCK, REMOVE_DUPLICATES],
    );
    e.register_double(CONTINUOUS_ENTITY_BATCH_RECALC_AABB, |e, a| {
        let body = e.mem.u32(a[1]);
        for (axis, (low, high)) in [(11u32, 9u32), (22, 9), (33, 9)].iter().enumerate() {
            e.mem.set_u32(body + 0x30 + 4 * axis as u32, *low);
            e.mem.set_u32(body + 0x40 + 4 * axis as u32, *high);
        }
        Ret::default()
    });
    let captured = Rc::new(RefCell::new((vec![], vec![])));
    let captured_in = captured.clone();
    e.register_double(0x0600_002c, move |e, a| {
        *captured_in.borrow_mut() = (e.mem.bytes(a[1], 8), e.mem.bytes(a[2], 64));

        e.mem.set_u32(a[4] + 4, 1);
        Ret::default()
    });
    let list = e.mem.u32(entities);
    log(e);
    args![list, 2i32, world, added, removed].to_vec()
}

fn prepare_c030_does_nothing_for_no_bodies(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    log(e);
    args![0u32, 0i32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_take_fixed_island_actions_takes_over_the_actions_of_the_fixed_island(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &[ADD_REFERENCE, ISLAND_REGISTER_ACTION]);
    let (world, fixed) = island_world(e);
    e.mem.set_u16(fixed + ISLAND_DIRTY_INDEX, 0xffff);
    let entity = e.mem.alloc(0x220);
    let mine = e.mem.alloc(0x20);
    e.mem.set_u32(mine + 0xc, fixed);
    let other = e.mem.alloc(0x20);
    e.mem.set_u32(other + 0xc, 0x1234);
    let data = e.mem.alloc(8);
    e.mem.set_u32(data, other);
    e.mem.set_u32(data + 4, mine);
    e.mem.set_u32(entity + ENTITY_ACTIONS, data);
    e.mem.set_u16(entity + ENTITY_ACTIONS_SIZE, 2);
    let out = e.mem.alloc(12);
    e.mem.set_u32(out + 8, 0x8000_0000);
    if stage == 0 {
        return args![world, entity, out].to_vec();
    }

    e.call(0x00cb_4790, &args![world, entity, out]);

    e.mem.set_u16(entity + ENTITY_ACTIONS_SIZE, 0);
    args![world, entity, out].to_vec()
}

fn prepare_remove_entity_bp_resets_collision_information_and_removes_pairs(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let router = rig(e);
    stub(e, &[DISPATCHER_REMOVE_PAIRS]);
    let (world, _, _dispatcher) = broad_phase_world(e);
    let simulation = object(e, 0x10);
    e.mem.set_u32(world + WORLD_SIMULATION, simulation);
    e.register_double(OBJECT_SLOT_1C, |e, a| {
        let array = a[2];
        let data = e.mem.u32(array);
        e.mem.set_u32(data, 0xfeed);
        e.mem.set_u32(array + 4, 1);
        0u32.into_ret()
    });
    let entity = e.mem.alloc(0x220);

    e.register_double(OBJECT_SLOT_20, move |_e, _a| 0u32.into_ret());
    e.mem.set_u32(entity + 0x10, 0x7777);
    let _ = e.mem.u32(router);
    if stage == 0 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_5c10, &args![world, entity]);

    e.mem.set_u32(entity + 0x10, 0);
    args![world, entity].to_vec()
}

fn prepare_cde0_backsteps_the_bodies_and_freezes_them_at_the_time(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let island = e.mem.alloc(0x80);
    let world = e.mem.alloc(0x20);
    e.mem.set_u32(island + 0x18, world);
    let first = body(e, 1, 1, 0, island);
    let second = body(e, 1, 2, 1, island);
    let bodies = continuous_word_array(e, &[first, second], 2);
    e.mem
        .set_u32(island + ISLAND_ENTITY_DATA, e.mem.u32(bodies));
    e.mem.set_u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT, 2);
    let table = e.mem.alloc(4);
    e.mem.write(table, &[0, 0x10]);
    let flags = e.mem.alloc(4);
    e.mem.set_u32(flags, table);
    let added = continuous_word_array(e, &[], 4);
    for (i, body) in [first, second].iter().enumerate() {
        let ms = body + CONTINUOUS_ENTITY_MOTION_STATE;
        write_vec4(e, ms + 0x50, [i as f32 + 1.0; 4]);
        write_vec4(e, ms + 0x70, [i as f32 + 5.0; 4]);
    }
    e.register_double(WORLD_GET_CURRENT_PSI_TIME, |_, _a| Ret {
        st0: 3.0,
        ..Ret::default()
    });
    quiet(e, &[BACK_STEP_MOTION_STATE]);
    log(e);
    args![1.0f32, island, flags, added].to_vec()
}

fn prepare_find_small_sparse_island_picks_a_marked_small_island(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    let world = e.mem.alloc(0x350);
    e.mem.set_u32(world + WORLD_MIN_ISLAND_SIZE, 10);
    e.mem.set_u8(world + WORLD_WANT_ISLANDS, 1);
    let islands: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x6c)).collect();

    e.mem.set_u32(islands[0] + ISLAND_ENTITY_COUNT, 2);
    e.mem.set_u32(islands[0] + ISLAND_CONSTRAINT_COUNT, 3);
    e.mem.set_u8(islands[0] + ISLAND_FLAGS_26, 4);
    e.mem.set_u32(islands[1] + ISLAND_ENTITY_COUNT, 20);
    e.mem.set_u8(islands[1] + ISLAND_FLAGS_26, 4);
    e.mem.set_u8(islands[2] + ISLAND_FLAGS_26, 4);
    let array = e.mem.alloc(12);
    word_array(e, array, &islands);
    if stage == 0 {
        return args![world, array, 4i32, islands[2]].to_vec();
    }

    let _found = e
        .call(0x00cb_3d10, &args![world, array, 4i32, islands[2]])
        .u32();

    e.mem.set_u8(islands[0] + ISLAND_FLAGS_26, 0);
    if stage == 1 {
        return args![world, array, 4i32, islands[2]].to_vec();
    }

    let _ = e
        .call(0x00cb_3d10, &args![world, array, 4i32, islands[2]])
        .u32();

    e.mem.set_u8(islands[0] + ISLAND_FLAGS_26, 4);
    if stage == 2 {
        return args![world, array, 10i32, 0u32].to_vec();
    }

    e.call(0x00cb_3d10, &args![world, array, 10i32, 0u32]);
    e.mem.set_u8(world + WORLD_WANT_ISLANDS, 0);
    args![world, array, 4i32, 0u32].to_vec()
}

fn prepare_add_entity_bp_adds_the_new_pairs(e: &mut Engine, stage: u32) -> Vec<u32> {
    let router = rig(e);
    stub(e, &[ENTITY_BATCH_RECALC_AABB, DISPATCHER_ADD_PAIRS]);
    let (world, _, _dispatcher) = broad_phase_world(e);
    let entity = e.mem.alloc(0x220);
    e.register_double(OBJECT_SLOT_14, move |e, a| {
        let array = a[3];
        let data = e.mem.u32(array);
        e.mem.set_u32(data, 0xdead);
        e.mem.set_u32(array + 4, 1);
        0u32.into_ret()
    });
    e.mem.set_u32(entity + 0x10, 0x7777);
    e.mem.write(entity + 0x30, &[9u8; 32]);
    let _ = e.mem.u32(router);
    if stage == 0 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_59f0, &args![world, entity]);

    e.register_double(OBJECT_SLOT_14, |_, _| 0u32.into_ret());
    if stage == 1 {
        return args![world, entity].to_vec();
    }

    e.call(0x00cb_59f0, &args![world, entity]);

    e.mem.set_u32(entity + 0x10, 0);
    args![world, entity].to_vec()
}

fn prepare_c290_cancels_the_events_of_the_listed_bodies(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let _ = map_doubles(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let seen = ContinuousSeen::default();
    let a = body(e, 1, 1, 0, 0x111);
    let b = body(e, 1, 2, 0, 0x222);
    let c = body(e, 5, 3, 0, 0x333);
    let d = body(e, 1, 4, 0, 0x444);
    let f = body(e, 1, 5, 0, 0x555);
    let data = events(e, this, 3);
    let managers: Vec<u32> = (0..3)
        .map(|_| reporting_manager(e, 0x0600_0020, seen.clone()))
        .collect();

    set_event(e, data, 1.0, c, a, managers[0]);
    set_event(e, data + TOI_EVENT_SIZE, 2.0, d, f, managers[1]);
    set_event(e, data + 2 * TOI_EVENT_SIZE, 3.0, f, b, managers[2]);
    let entities = continuous_word_array(e, &[a, b], 2);
    let list = e.mem.u32(entities);
    log(e);

    let _ = e.next_stack_local(0x1c);
    args![this, list, 2i32].to_vec()
}

fn prepare_c290_does_nothing_without_events(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    log(e);
    args![this, 0x1000u32, 3i32].to_vec()
}

fn prepare_quick_sort_orders_the_given_range_only(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log: Log = Rc::default();
    less_double(e, &log);
    let values = [9u32, 3, 7, 3, 1, 8, 2, 5, 4, 6, 0];
    let array = e.mem.alloc(4 * values.len() as u32);
    for (i, &v) in values.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, v);
    }
    if stage == 0 {
        return args![array, 1i32, 9i32, 0x0900_0001u32].to_vec();
    }

    e.call(0x00dd_7d00, &args![array, 1i32, 9i32, 0x0900_0001u32]);
    let _got: Vec<u32> = (0..values.len() as u32)
        .map(|i| e.mem.u32(array + 4 * i))
        .collect();
    let mut expected = values.to_vec();
    expected[1..=9].sort_unstable();

    let _slots: Vec<u32> = log.borrow().iter().map(|(_, a)| a[0]).collect();
    if stage == 1 {
        return args![array, 4i32, 4i32, 0x0900_0001u32].to_vec();
    }

    e.call(0x00dd_7d00, &args![array, 4i32, 4i32, 0x0900_0001u32]);
    args![array, 1i32, 9i32, 0x0900_0001u32].to_vec()
}

fn prepare_prepare_collision_pair_sets_up_the_pair_and_runs_the_helper(e: &mut Engine) -> Vec<u32> {
    let p = collision_pair(e, 1.5, 0);
    let (this, first, second, third) = (p.this, p.first, p.second, p.third);
    args![this, first, second, third].to_vec()
}

fn prepare_prepare_collision_pair_skips_the_helper_when_the_float_equals_the_double(
    e: &mut Engine,
) -> Vec<u32> {
    let p = collision_pair(e, 0.0, 0);
    let (this, first, second, third) = (p.this, p.first, p.second, p.third);
    args![this, first, second, third].to_vec()
}

fn prepare_prepare_collision_pair_asks_the_owner_when_the_list_word_moved(
    e: &mut Engine,
) -> Vec<u32> {
    let p = collision_pair(e, 0.0, 0);
    let (this, first, second, third) = (p.this, p.first, p.second, p.third);

    e.register_double(0x00cf_edd0, move |e, _| {
        e.mem.set_u32(third, 0x5555);
        Ret::default()
    });
    args![this, first, second, third].to_vec()
}

fn prepare_prepare_collision_pair_stops_after_the_first_helper_when_the_flag_word_is_one(
    e: &mut Engine,
) -> Vec<u32> {
    let p = collision_pair(e, 1.5, 1);
    let (this, first, second, third) = (p.this, p.first, p.second, p.third);
    e.register_double(0x00cf_edd0, move |e, _| {
        e.mem.set_u32(third, 0x5555);
        Ret::default()
    });
    args![this, first, second, third].to_vec()
}

fn prepare_the_second_overload_gives_new_islands_the_state_of_the_original(
    e: &mut Engine,
) -> Vec<u32> {
    let s = scene(e, &[0, 0, 0], &[3, 0], 0, false);
    fill_island(e, &s, 3);
    let (island, world) = (s.island, s.world);

    e.mem.set_u8(island + ISLAND_FLAGS_26, 0b01);
    e.mem.set_u8(island + ISLAND_BYTE_INDEX, 20);
    split_flow_array(e, world + WORLD_ACTIVE_ISLANDS, &[island, 0x4242], 4);
    split_flow_array(e, world + WORLD_DIRTY_ISLANDS, &[], 4);

    e.mem.set_u8(island + ISLAND_FLAGS_25, 0x03);
    args![world, island].to_vec()
}

fn prepare_d2c0_collects_the_agent_entries_that_have_to_be_processed(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let entity = body(e, 1, 1, 0, 0);
    let table = e.mem.alloc(8);
    let flags = e.mem.alloc(4);
    e.mem.set_u32(flags, table);

    let setups = [(1u8, 1u8, 0u8), (3, 5, 0), (3, 1, 0), (2, 1, 8), (2, 1, 1)];
    let pairs = e.mem.alloc(8 * 5);
    let mut entries = vec![];
    let mut others = vec![];
    for (i, (quality, motion_type, state)) in setups.iter().enumerate() {
        let other = body(e, *motion_type, 10 + i as u32, i as u16, 0);
        e.mem.set_u8(table + i as u32, *state);
        let collidable = other + CONTINUOUS_ENTITY_COLLIDABLE;
        e.mem.set_i8(
            collidable + COLLIDABLE_OWNER_OFFSET,
            -(CONTINUOUS_ENTITY_COLLIDABLE as i8),
        );
        let entry = e.mem.alloc(0x20);
        e.mem.set_u8(entry + ENTRY_QUALITY_INDEX, *quality);
        e.mem.set_u32(pairs + 8 * i as u32, entry);
        e.mem.set_u32(pairs + 8 * i as u32 + 4, collidable);
        entries.push(entry);
        others.push(other);
    }
    e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
        e.mem.set_u32(a[1], pairs);
        e.mem.set_u32(a[1] + 4, 5);
        e.mem.set_u32(a[1] + 8, 8);
        Ret::default()
    });
    quiet(e, &[INTERPOLATE_MOTION_STATE]);
    e.register_double(ARRAY_GROW, |e, a| {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let data = e.mem.alloc(element * capacity * 2);
        let old = e.mem.bytes(e.mem.u32(array), element * capacity);
        e.mem.write(data, &old);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity * 2);
        Ret::default()
    });

    let output = continuous_word_array(e, &[], 2);
    log(e);

    let _ = e.next_stack_local(0x1c);
    args![entity, 2i32, 1.5f32, flags, output].to_vec()
}

fn prepare_move_fixed_actions_moves_actions_that_involve_only_fixed_entities(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &[ADD_REFERENCE, ISLAND_REGISTER_ACTION]);
    let world = e.mem.alloc(0x350);
    let island = e.mem.alloc(0x6c);
    e.mem.set_u16(island + ISLAND_DIRTY_INDEX, 0xffff);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(entity + ENTITY_ISLAND, island);
    let fixed = e.mem.alloc(0x220);
    e.mem.set_u8(fixed + ENTITY_MOTION_TYPE, 5);
    let stranger = e.mem.alloc(0x220);
    e.mem.set_u8(stranger + ENTITY_MOTION_TYPE, 1);

    let actions = e.mem.alloc(8);
    let action_a = object(e, 0x20);
    let action_b = e.mem.alloc(0x20);
    e.mem.set_u32(action_b, OBJECT_VTABLE);
    e.mem.set_u32(actions, action_a);
    e.mem.set_u32(actions + 4, action_b);
    e.mem.set_u32(entity + ENTITY_ACTIONS, actions);
    e.mem.set_u16(entity + ENTITY_ACTIONS_SIZE, 2);
    e.register_double(OBJECT_SLOT_10, move |e, a| {
        let (list, this) = (a[1], a[0]);
        let data = e.mem.u32(list);
        let members: Vec<u32> = if this == action_a {
            vec![fixed, entity]
        } else {
            vec![stranger]
        };
        for (i, m) in members.iter().enumerate() {
            e.mem.set_u32(data + i as u32 * 4, *m);
        }
        e.mem.set_u32(list + 4, members.len() as u32);
        0u32.into_ret()
    });
    let out = e.mem.alloc(12);
    e.mem.set_u32(out + 8, 0x8000_0000);

    let _ = e.next_stack_local(0x60);
    args![world, entity, out].to_vec()
}

fn prepare_add_constraint_info_folds_the_counts(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = rig(e);
    let owner = e.mem.alloc(0x20);
    let internal = e.mem.alloc(0x20);
    let constraint = e.mem.alloc(0x40);
    let info = e.mem.alloc(0x10);
    for (i, v) in [5u32, 7, 9, 11].iter().enumerate() {
        e.mem.set_u32(info + i as u32 * 4, *v);
    }
    e.mem.set_u32(owner + 8, 3);
    e.mem.set_u32(owner + 0xc, 100);
    e.mem.set_u32(owner + 0x10, 200);
    e.mem.set_u32(owner + 0x14, 300);
    e.mem.set_u16(internal + 0x14, 20);
    e.mem.set_u16(internal + 0x16, 0xfffe);
    e.mem.set_u16(internal + 0x18, 40);
    if stage == 0 {
        return args![owner, constraint, info].to_vec();
    }

    e.call(0x00cb_74d0, &args![owner, constraint, info]);

    e.mem.set_u32(constraint + 0x30, internal);
    if stage == 1 {
        return args![owner, constraint, info].to_vec();
    }

    e.call(0x00cb_74d0, &args![owner, constraint, info]);

    e.mem.set_u32(owner + 8, 99);
    args![owner, constraint, info].to_vec()
}

fn prepare_add_actions_to_entitys_island_merges_other_islands(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &[ISLAND_ADD_ACTION, REMOVE_REFERENCE, 0x00cb_5570]);
    let (world, fixed) = island_world(e);
    let island = e.mem.alloc(0x6c);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(entity + ENTITY_ISLAND, island);
    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);
    let other = e.mem.alloc(0x220);
    e.mem.set_u32(other + ENTITY_WORLD, world);
    e.mem.set_u32(other + ENTITY_ISLAND, 0x5555);
    e.mem.set_u8(other + ENTITY_MOTION_TYPE, 1);
    let action = object(e, 0x20);
    e.register_double(OBJECT_SLOT_10, move |e, a| {
        let data = e.mem.u32(a[1]);
        e.mem.set_u32(data, entity);
        e.mem.set_u32(data + 4, other);
        e.mem.set_u32(a[1] + 4, 2);
        0u32.into_ret()
    });
    let actions = e.mem.alloc(12);
    word_array(e, actions, &[action]);

    let _ = e.next_stack_local(0x5c);
    if stage == 0 {
        return args![world, entity, actions].to_vec();
    }

    e.call(0x00cb_5f50, &args![world, entity, actions]);

    e.mem.set_u32(entity + ENTITY_ISLAND, fixed);
    args![world, entity, actions].to_vec()
}

fn prepare_c9c0_runs_the_narrow_phase_on_each_entry_and_reports_contacts(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    continuous_engine(e);
    e.set_global(TOI_TIME_NOT_SET, 123.0f32);
    let dispatcher = e.mem.alloc(0x2000);
    let input = e.mem.alloc(0x100);
    e.mem.set_u32(input, dispatcher);

    e.mem.set_u32(dispatcher + 0x1c30 + 0x80, 0xaaaa);
    e.mem.set_u32(dispatcher + 0x1c30 - 0x40, 0xbbbb);
    let seen = Rc::new(RefCell::new(vec![]));
    let contact_seen = seen.clone();
    e.register_double(0x0600_0018, move |_, a| {
        contact_seen.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let manager_a = virtual_object(e, &[(0x18, 0x0600_0018)]);
    let manager_b = virtual_object(e, &[(0x18, 0x0600_0018)]);
    let entry_a = e.mem.alloc(0x20);
    let entry_b = e.mem.alloc(0x20);
    for (entry, manager, quality) in [(entry_a, manager_a, 2i8), (entry_b, manager_b, -1)] {
        e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
        e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, quality);
        e.mem.set_u32(entry + ENTRY_COLLIDABLE_A, entry + 0x100);
        e.mem.set_u32(entry + ENTRY_COLLIDABLE_B, entry + 0x200);
    }
    let processed = Rc::new(RefCell::new(vec![]));
    let processed_in = processed.clone();
    e.register_double(PROCESS_AGENT, move |e, a| {
        let output = a[2];
        processed_in.borrow_mut().push((
            a.to_vec(),
            e.mem.u32(a[1] + 0x60),
            e.mem.u32(a[1] + 0x14),
            e.mem.u32(output + 4),
            e.mem.u32(output + OUTPUT_TOI_TIME),
            e.mem.u32(output),
            output,
        ));

        if e.mem.i8(a[0] + ENTRY_QUALITY_INDEX) == -1 {
            e.mem.set_u32(output, output + 0x20);
        }
        Ret::default()
    });
    let entries = continuous_word_array(e, &[entry_a, entry_b], 2);
    let list = e.mem.u32(entries);
    if stage == 0 {
        return args![VCALL_THIS, list, 2i32, input, 0x9999u32, 0u32].to_vec();
    }

    e.call(
        0x00d0_c9c0,
        &args![VCALL_THIS, list, 2i32, input, 0x9999u32, 0u32],
    );
    let processed = processed.borrow().clone();

    let (_first_args, _quality_info, _creation, _owner, _time, _pointer, _output) =
        processed[0].clone();

    let (_, _quality_info, _creation, _, _, _, _) = processed[1].clone();

    args![VCALL_THIS, list, 1i32, input, 0x9999u32, 1u32].to_vec()
}

fn prepare_d020_builds_the_simulation_for_the_world(e: &mut Engine, stage: u32) -> Vec<u32> {
    continuous_engine(e);
    let world = e.mem.alloc(0x400);
    e.mem.set_u32(world + WORLD_SIZE_OF_TOI_EVENT_QUEUE, 64);
    let this: Ptr<HkpContinuousSimulation> = e.new_object();

    e.set(this, HkpContinuousSimulation::event_count, 9);
    e.set(this, HkpContinuousSimulation::processed_toi_count, 9);
    e.mem.set_u32(this.addr() + SIM_ENTITIES_MAP + 8, 5);
    quiet(
        e,
        &[BASE_SIMULATION_CONSTRUCTOR, MAP_RESERVE, ARRAY_RESERVE],
    );
    e.register_double(RESOURCE_MANAGER_CONSTRUCTOR, |_, a| ret(a[0]));
    log(e);
    if stage == 0 {
        return args![this, world].to_vec();
    }

    let _ = e.call(0x00d0_d020, &args![this, world]).u32();

    let _ = e.get(this, HkpContinuousSimulation::toi_resource_manager);

    e.mem.set_u32(world + WORLD_SIZE_OF_TOI_EVENT_QUEUE, 0);
    log(e);
    args![this, world].to_vec()
}

fn prepare_marking_numbers_the_marked_groups_and_reindexes(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (_router, _stack) = router_with_stack(e);
    let seen: Seen = Rc::default();
    reindex_double(e, 3, &seen);
    let island_split_rig = island_split_rig(e, 3, &ENTITIES, &[2, 0, 1]);
    args![
        island_split_rig.entities,
        island_split_rig.union_find,
        island_split_rig.world,
        island_split_rig.parents,
        island_split_rig.flags
    ]
    .to_vec()
}

fn prepare_marking_with_nothing_marked_gives_up_without_reindexing(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (_router, _stack) = router_with_stack(e);
    let seen: Seen = Rc::default();
    reindex_double(e, 2, &seen);
    let island_split_rig = island_split_rig(e, 2, &[], &[]);
    e.mem.set_u8(island_split_rig.flag_bytes, 9);
    args![
        island_split_rig.entities,
        island_split_rig.union_find,
        island_split_rig.world,
        island_split_rig.parents,
        island_split_rig.flags
    ]
    .to_vec()
}

fn prepare_add_entity_si_picks_the_island(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &[ISLAND_ADD_ENTITY, 0x00cb_3d10]);
    let (world, _fixed) = island_world(e);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u8(entity + ENTITY_UNIQUE_ID, 0x42);

    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 5);
    if stage == 0 {
        return args![world, entity, 0u32].to_vec();
    }

    e.call(0x00cb_4640, &args![world, entity, 0u32]);

    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);
    let first = e.mem.alloc(0x6c);
    let active = e.mem.alloc(12);
    word_array(e, active, &[first]);
    e.mem
        .set_u32(world + WORLD_ACTIVE_ISLANDS, e.mem.u32(active));
    e.mem.set_u32(world + WORLD_ACTIVE_ISLANDS + 4, 1);
    if stage == 1 {
        return args![world, entity, 1u32].to_vec();
    }

    e.call(0x00cb_4640, &args![world, entity, 1u32]);

    e.mem.set_u8(world + WORLD_WANT_ISLANDS, 1);
    let small = e.mem.alloc(0x6c);
    e.register_double(0x00cb_3d10, move |_, _| small.into_ret());
    args![world, entity, 1u32].to_vec()
}

fn prepare_add_entity_si_builds_a_new_island(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &[ISLAND_ADD_ENTITY]);
    let (world, _) = island_world(e);
    e.mem.set_u8(world + WORLD_WANT_ISLANDS, 1);
    let built = e.mem.alloc(0x6c);
    e.register_double(ISLAND_CONSTRUCTOR, move |_, _| built.into_ret());
    e.register_double(0x00cb_3d10, |_, _| 0u32.into_ret());
    let entity = e.mem.alloc(0x220);
    e.mem.set_u8(entity + ENTITY_UNIQUE_ID, 0x21);
    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);

    let active = e.mem.alloc(12);
    word_array(e, active, &[0x1111, 0x2222]);
    e.mem
        .set_u32(world + WORLD_ACTIVE_ISLANDS, e.mem.u32(active));
    e.mem.set_u32(world + WORLD_ACTIVE_ISLANDS + 4, 2);
    e.mem.set_u32(world + WORLD_ACTIVE_ISLANDS + 8, 2);
    e.mem.set_u8(built + ISLAND_FLAGS_26, 0xff);
    if stage == 0 {
        return args![world, entity, 1u32].to_vec();
    }

    e.call(0x00cb_4640, &args![world, entity, 1u32]);

    e.mem.set_u8(built + ISLAND_FLAGS_26, 0xff);
    args![world, entity, 0u32].to_vec()
}

fn prepare_d8b0_runs_the_narrow_phase_on_every_entry_of_the_island(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    e.set_global(TOI_TIME_NOT_SET, 123.0f32);
    e.set_global(TOI_TIME_SENTINEL, 123.0f64);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let data = events(e, this, 0);
    e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0004);
    let _ = data;
    let dispatcher = e.mem.alloc(0x2000);
    let input = e.mem.alloc(0x100);
    e.mem.set_u32(input, dispatcher);
    e.mem.set_u32(dispatcher + 0x1c20 + 0x10 + 0x40, 0xcafe);
    let island = e.mem.alloc(0x80);
    let sector = e.mem.alloc(0x200);
    let sectors = e.mem.alloc(4);
    e.mem.set_u32(sectors, sector);
    e.mem.set_u32(island + ISLAND_SECTORS, sectors);
    e.mem.set_u32(island + ISLAND_SECTOR_COUNT, 1);
    e.mem.set_u32(island + ISLAND_BYTES_USED, 0x60);
    let seen = Rc::new(RefCell::new(vec![]));
    let seen_in = seen.clone();
    e.register_double(0x0600_0018, move |_, a| {
        seen_in.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let manager = virtual_object(e, &[(0x18, 0x0600_0018)]);
    let body_a = body(e, 1, 1, 0, 0);
    let body_b = body(e, 1, 2, 0, 0);
    let mut entries = vec![];
    for i in 0..2u32 {
        let entry = sector + 0x30 * i;
        e.mem.set_u8(entry + 3, 0x30);
        e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
        e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, 1);
        let collidable_a = body_a + CONTINUOUS_ENTITY_COLLIDABLE;
        let collidable_b = body_b + CONTINUOUS_ENTITY_COLLIDABLE;
        e.mem.set_i8(
            collidable_a + COLLIDABLE_OWNER_OFFSET,
            -(CONTINUOUS_ENTITY_COLLIDABLE as i8),
        );
        e.mem.set_i8(
            collidable_b + COLLIDABLE_OWNER_OFFSET,
            -(CONTINUOUS_ENTITY_COLLIDABLE as i8),
        );
        e.mem.set_u32(entry + ENTRY_COLLIDABLE_A, collidable_a);
        e.mem.set_u32(entry + ENTRY_COLLIDABLE_B, collidable_b);
        entries.push(entry);
    }
    let processed = Rc::new(RefCell::new(vec![]));
    let processed_in = processed.clone();
    let first_entry = entries[0];
    e.register_double(PROCESS_AGENT, move |e, a| {
        let output = a[2];
        processed_in.borrow_mut().push((
            a[0],
            e.mem.u32(a[1] + 0x60),
            e.mem.u32(a[1] + 0x14),
            e.mem.u32(output + 4),
        ));
        if a[0] == first_entry {
            e.mem.set_f32(output + OUTPUT_TOI_TIME, 0.5);
        } else {
            e.mem.set_u32(output, output + 0x40);
        }
        Ret::default()
    });
    args![this, island, input].to_vec()
}

fn prepare_d8b0_stops_at_the_abort_flag(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    e.set_global(TOI_TIME_NOT_SET, 123.0f32);
    e.set_global(ABORT_FLAG, 1u32);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let dispatcher = e.mem.alloc(0x2000);
    let input = e.mem.alloc(0x100);
    e.mem.set_u32(input, dispatcher);
    let island = e.mem.alloc(0x80);
    let sector = e.mem.alloc(0x200);
    let sectors = e.mem.alloc(4);
    e.mem.set_u32(sectors, sector);
    e.mem.set_u32(island + ISLAND_SECTORS, sectors);
    e.mem.set_u32(island + ISLAND_SECTOR_COUNT, 1);
    e.mem.set_u32(island + ISLAND_BYTES_USED, 0x60);
    e.mem.set_u8(sector + 3, 0x30);
    e.mem.set_u8(sector + 0x30 + 3, 0x30);
    let count = Rc::new(Cell::new(0));
    let count_in = count.clone();
    e.register_double(PROCESS_AGENT, move |_, _| {
        count_in.set(count_in.get() + 1);
        Ret::default()
    });
    args![this, island, input].to_vec()
}

fn prepare_c790_rebuilds_the_translation_and_copies_the_velocities_back(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let accumulators = e.mem.alloc(0x400);
    let table = e.mem.alloc(0x400);
    let context = e.mem.alloc(0x40);
    e.mem.set_u32(context + 0xc, accumulators);
    e.mem.set_u32(context + 0x18, table);
    let rotated = Rc::new(RefCell::new(vec![]));
    let rotated_in = rotated.clone();
    e.register_double(SET_ROTATION, move |e, a| {
        rotated_in.borrow_mut().push(a.to_vec());

        write_vec4(e, a[0], [1.0, 0.0, 0.0, 0.0]);
        write_vec4(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
        write_vec4(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
        Ret::default()
    });
    let island = e.mem.alloc(0x80);
    let first = body(e, 1, 1, 0, island);
    let second = body(e, 1, 2, 1, island);
    let third = body(e, 1, 3, 2, island);
    let bodies = continuous_word_array(e, &[first, second, third], 3);
    e.mem
        .set_u32(island + ISLAND_ENTITY_DATA, e.mem.u32(bodies));
    e.mem.set_u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT, 3);
    let states = e.mem.alloc(8);
    e.mem.write(states, &[1, 8, 0]);
    let flags = e.mem.alloc(4);
    e.mem.set_u32(flags, states);

    let motion_state = first + CONTINUOUS_ENTITY_MOTION_STATE;
    write_vec4(e, motion_state + 0x80, [1.0, 2.0, 3.0, 0.0]);
    write_vec4(e, motion_state + 0x50, [10.0, 20.0, 30.0, 40.0]);

    e.mem.set_u32(second + ENTITY_SOLVER_DATA, 0x80);
    let accumulator = accumulators + 0x80;
    write_vec4(e, accumulator + 0x10, [1.5, 2.5, 3.5, 4.5]);
    write_vec4(e, accumulator + 0x20, [1.0, 1.0, 1.0, 0.0]);
    write_vec4(e, table + 0x20 + 0x10, [1.0, 2.0, 3.0, 0.0]);
    write_vec4(e, accumulator + 0x60, [4.0, 5.0, 6.0, 0.0]);
    write_vec4(e, accumulator + 0x70, [7.0, 8.0, 9.0, 10.0]);
    args![island, flags, context].to_vec()
}

fn prepare_ceb0_checks_the_critical_constraints_once_more(e: &mut Engine, stage: u32) -> Vec<u32> {
    continuous_engine(e);
    let dispatcher = e.mem.alloc(0x2000);
    e.mem.set_f32(dispatcher + (5 << 6) + 0x1c54, 1.0);
    let conversion = e.mem.alloc(4);
    e.mem.set_u32(conversion, dispatcher);
    let scale_block = e.mem.alloc(0x10);
    e.mem.set_f32(scale_block + 8, 1.0);
    let context = e.mem.alloc(0x40);
    e.mem.set_u32(context, scale_block);
    e.mem.set_u32(context + 4, 0x77);
    e.mem.set_u32(context + 0xc, 0x88);
    let a = body(e, 1, 1, 0, 0);
    let b = body(e, 1, 2, 1, 0);
    let violating = instance(e, a, b, 5);
    let other = instance(e, a, b, 2);

    let block = e.mem.alloc(0x80);
    e.mem.set_u16(block + 6, 2);
    e.mem.set_u8(block + 0xa, 3);
    let kind = Rc::new(Cell::new(0xbu32));
    let kind_in = kind.clone();
    e.register_double(0x0600_0020, move |_, _| ret(kind_in.get()));
    let data = virtual_object(e, &[(0x20, 0x0600_0020)]);
    e.mem.set_u32(data + 0x28, block);
    e.mem.set_u32(violating + INSTANCE_DATA, data);
    let velocity_calls = Rc::new(Cell::new(0));
    let velocity_calls_in = velocity_calls.clone();
    let violated = Rc::new(Cell::new(true));
    let violated_in = violated.clone();
    e.register_double(GET_TOI_VIOLATING_VELOCITIES, move |e, a| {
        velocity_calls_in.set(velocity_calls_in.get() + 1);

        e.mem.set_f32(a[4], 0.5);
        e.mem
            .set_f32(a[4] + 4, if violated_in.get() { 5.0 } else { 0.5 });
        ret(2)
    });
    let records = record_array(e, &[other, violating, violating], 3);
    for i in 0..3 {
        e.mem.set_f32(e.mem.u32(records) + 12 * i + 8, 1.0);
    }
    let result = e.mem.alloc(4);
    let out = record_array(e, &[], 4);
    if stage == 0 {
        return args![result, context, records, conversion, 0u32].to_vec();
    }

    let _ = e
        .call(
            0x00d0_ceb0,
            &args![result, context, records, conversion, 0u32],
        )
        .u32();

    velocity_calls.set(0);
    if stage == 1 {
        return args![result, context, records, conversion, out].to_vec();
    }

    e.call(
        0x00d0_ceb0,
        &args![result, context, records, conversion, out],
    );

    let _element = e.mem.u32(out);

    kind.set(7);
    e.mem.set_u32(out + 4, 0);
    if stage == 2 {
        return args![result, context, records, conversion, out].to_vec();
    }

    e.call(
        0x00d0_ceb0,
        &args![result, context, records, conversion, out],
    );
    let _ = e.mem.u32(out);

    violated.set(false);
    e.mem.set_u32(out + 4, 0);
    args![result, context, records, conversion, out].to_vec()
}

fn prepare_deactivating_needs_the_entities_check_to_pass(e: &mut Engine, stage: u32) -> Vec<u32> {
    let log = island_state_rig(
        e,
        &[FIRE_ISLAND_DEACTIVATED, FREEZE_MOTION_STATE, ENTITIES_CHECK],
    );
    let w = world(e);
    let (resting, other) = (island(e, 1, &[]), island(e, 0, &[]));
    let (first, second) = (entity(e, resting), entity(e, resting));
    array(e, resting + ISLAND_ENTITIES, &[first, second], 4);
    e.mem.set_u32(resting + ISLAND_ENTITY_COUNT, 2);
    e.mem.set_u8(resting + ISLAND_FLAGS_26, 0b1011);
    array(e, w + WORLD_ACTIVE_ISLANDS, &[other, resting], 4);
    array(e, w + WORLD_INACTIVE_ISLANDS, &[0x1111], 4);
    e.mem.set_f32(w + WORLD_STEP_TIME, 2.5);

    e.register_double(ENTITIES_CHECK, |_, _| 0u32.into_ret());
    if stage == 0 {
        return args![w, resting].to_vec();
    }

    e.call(0x00cb_5310, &args![w, resting]);

    let seen = Rc::clone(&log);
    e.register_double(ENTITIES_CHECK, move |_, a| {
        seen.borrow_mut().push((ENTITIES_CHECK, a.to_vec()));
        1u32.into_ret()
    });
    e.mem.set_u8(resting + ISLAND_FLAGS_26, 0b1011);
    args![w, resting].to_vec()
}

fn prepare_fed0_puts_the_bodies_back_at_the_step_and_collides_them_again(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _) = toi_simulation(e, &[]);
    let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    e.set(this, HkpContinuousSimulation::float_14, 1.0);
    e.set(this, HkpContinuousSimulation::float_18, 3.0);
    set_vtable(e, this.addr(), &[(0x20, 0x0600_1020)]);

    for k in 0..4 {
        e.mem
            .set_f32(input + COLLISION_INPUT_STEP_INFO + 4 * k, 9.0 + k as f32);
    }
    let moving = body(e, 1, 1, 0, 0);
    let fixed = body(e, 5, 2, 1, 0);
    let entities = continuous_word_array(e, &[moving, fixed], 2);
    let list = e.mem.u32(entities);
    let _ = |e: &Engine, at: u32| -> Vec<f32> { (0..4).map(|k| e.mem.f32(at + 4 * k)).collect() };
    let during = Rc::new(RefCell::new(vec![]));
    {
        let during = during.clone();
        e.register_double(0x0600_1020, move |e, a| {
            during.borrow_mut().push((
                a.to_vec(),
                (0..4)
                    .map(|k| e.mem.f32(input + COLLISION_INPUT_STEP_INFO + 4 * k))
                    .collect::<Vec<f32>>(),
            ));
            Ret::default()
        });
    }
    let utility = Rc::new(RefCell::new(vec![]));
    {
        let utility = utility.clone();
        e.register_double(RIGID_MOTION_UTIL_STEP, move |e, a| {
            utility.borrow_mut().push((
                a.to_vec(),
                (0..4)
                    .map(|k| e.mem.f32(a[0] + 4 * k))
                    .collect::<Vec<f32>>(),
            ));
            Ret::default()
        });
    }
    quiet(
        e,
        &[BACK_STEP_MOTION_STATE, CONTINUOUS_ENTITY_BATCH_RECALC_AABB],
    );
    log(e);
    args![this, list, 2i32, world, 1u32].to_vec()
}

fn prepare_fed0_runs_the_narrow_phase_through_the_base_simulation_for_mode_4(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _) = toi_simulation(e, &[]);
    let _ = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    set_vtable(e, this.addr(), &[(0x20, 0x0600_1020)]);
    e.register_double(0x0600_1020, |_, _| Ret::default());
    quiet(e, &[BASE_SIMULATION_CALLBACK_FUNCTION]);
    let list = e.mem.alloc(8);
    log(e);
    args![this, list, 2i32, world, 4u32].to_vec()
}

fn prepare_fed0_runs_the_broad_phase_for_mode_2(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _) = toi_simulation(e, &[]);
    set_vtable(e, this.addr(), &[(0x20, 0x0600_1020)]);
    e.register_double(0x0600_1020, |_, _| Ret::default());
    let broad_phase = virtual_object(e, &[(0x2c, 0x0600_002c)]);
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_BROAD_PHASE, broad_phase);
    e.register_double(0x0600_002c, |_, _| Ret::default());
    let first = bounded_body(e, [10, 20, 30], [50, 60, 70]);
    let entities = continuous_word_array(e, &[first], 1);
    let list = e.mem.u32(entities);
    log(e);
    args![this, list, 1i32, world, 2u32].to_vec()
}

fn prepare_e210_handles_a_time_of_impact_that_needs_no_solve(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let _ = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    let queued_seen = ContinuousSeen::default();
    let data = events(e, this, 2);
    let queued_manager = reporting_manager(e, 0x0600_0120, queued_seen.clone());

    let frozen = body(e, 1, 1, 0, 0x111);
    let other = body(e, 1, 2, 0, 0x222);
    let third = body(e, 1, 3, 0, 0x333);
    e.mem.set_u8(frozen + ENTITY_QUALITY_TYPE, 3);
    set_event(e, data, 1.0, frozen, third, queued_manager);
    set_event(e, data + TOI_EVENT_SIZE, 2.0, other, third, queued_manager);
    let event_seen = ContinuousSeen::default();
    let manager = virtual_object(e, &[(0x20, 0x0600_0020), (0x48, 0x0600_0048)]);
    e.register_double(0x0600_0048, |_, _| Ret::default());
    e.register_double(0x0600_0020, {
        let seen = event_seen.clone();
        move |_, a| {
            seen.borrow_mut().push(a.to_vec());
            Ret::default()
        }
    });
    set_vtable(e, this.addr(), &[(0x3c, 0x0600_003c)]);
    let narrow = Rc::new(RefCell::new(vec![]));
    let narrow_in = narrow.clone();
    e.register_double(0x0600_003c, move |e, a| {
        narrow_in.borrow_mut().push((a.to_vec(), e.mem.u32(a[1])));
        Ret::default()
    });
    quiet(e, &[CONTINUOUS_FREEZE_MOTION_STATE, INVALIDATE_TIM]);
    let event = e.mem.alloc(TOI_EVENT_SIZE);
    set_event(e, event, 0.5, frozen, other, manager);
    e.mem.set_f32(event + EVENT_TIME, 0.5);
    log(e);
    args![this, world, event, 0u32, 1.5f32].to_vec()
}

fn prepare_d150_queues_an_event_built_from_the_output_and_the_entry(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let data = e.mem.alloc(TOI_EVENT_SIZE * 2);
    e.set(this, HkpContinuousSimulation::event_data, data);
    e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0002);
    let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);
    e.mem.set_u8(dispatcher + 0x1c34 + (2 << 6), 0x5a);
    let output = e.mem.alloc(0x3100);
    e.mem.set_f32(output + OUTPUT_TOI_TIME, 0.25);
    e.mem.set_f32(output + OUTPUT_SEPARATING_VELOCITY, -1.5);
    for i in 0..32 {
        e.mem.set_u8(output + OUTPUT_CONTACT_POINT + i, i as u8 + 1);
    }
    for k in 0..12 {
        e.mem
            .set_u32(output + OUTPUT_PROPERTIES + 4 * k, 0x1000 + k);
    }
    let body_a = body(e, 1, 1, 0, 0);
    let body_b = body(e, 1, 2, 0, 0);

    let collidable_a = body_a + CONTINUOUS_ENTITY_COLLIDABLE;
    let collidable_b = body_b + CONTINUOUS_ENTITY_COLLIDABLE;
    e.mem.set_i8(
        collidable_a + COLLIDABLE_OWNER_OFFSET,
        -(CONTINUOUS_ENTITY_COLLIDABLE as i8),
    );
    e.mem.set_i8(
        collidable_b + COLLIDABLE_OWNER_OFFSET,
        -(CONTINUOUS_ENTITY_COLLIDABLE as i8),
    );
    let manager = e.mem.alloc(0x80);
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + ENTRY_CONTACT_MANAGER, manager);
    e.mem.set_i8(entry + ENTRY_QUALITY_INDEX, 2);
    e.mem.set_u32(entry + ENTRY_COLLIDABLE_A, collidable_a);
    e.mem.set_u32(entry + ENTRY_COLLIDABLE_B, collidable_b);

    e.mem.set_f32(data + 0x18, 7.0);
    if stage == 0 {
        return args![this, output, entry].to_vec();
    }

    e.call(0x00d0_d150, &args![this, output, entry]);

    for _k in 0..12 {}

    e.mem.set_u32(output + OUTPUT_TOI_TIME, 0x7f80_0001);
    args![this, output, entry].to_vec()
}

fn prepare_d150_reports_an_error_when_the_queue_is_full(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    events(e, this, 2);
    let error = virtual_object(e, &[(0xc, 0x0600_000c)]);
    e.set_global(ERROR_OBJECT, error);
    quiet(
        e,
        &[
            STREAM_CONSTRUCTOR,
            STREAM_WRITE_TEXT,
            STREAM_DESTRUCTOR,
            0x0600_000c,
        ],
    );
    log(e);

    let block = e.next_stack_local(0x230);
    let _ = (block + 0xf) & !0xf;
    args![this, 0x1000u32, 0x2000u32].to_vec()
}

fn prepare_cleaning_up_sorts_squeezes_and_activates_or_deactivates(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = island_state_rig(
        e,
        &[
            WORLD_CHECK_DETERMINISM,
            FIRE_ISLAND_DEACTIVATED,
            ENTITIES_CHECK,
            SET_TIME_INFORMATION,
            WARP_TIME,
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            FIRE_ISLAND_ACTIVATED,
        ],
    );

    e.register_double(DIRTY_ISLAND_LESS, |e, a| {
        e.mem.set_u8(a[0], (a[1] < a[2]) as u8);
        a[0].into_ret()
    });
    let w = world(e);
    let to_deactivate = island(e, 0, &[]);
    let to_activate = island(e, 0, &[]);
    let probe = entity(e, 0x77);
    array(e, to_activate + ISLAND_ENTITIES, &[probe], 4);
    array(e, w + WORLD_DIRTY_ISLANDS, &[to_activate, to_deactivate], 4);

    e.mem.set_u8(to_deactivate + ISLAND_FLAGS_26, 0b0001);
    e.mem.set_u8(to_activate + ISLAND_FLAGS_26, 0b0100);
    array(e, w + WORLD_ACTIVE_ISLANDS, &[to_deactivate], 4);
    array(e, w + WORLD_INACTIVE_ISLANDS, &[to_activate], 4);
    e.mem.set_u16(to_activate + ISLAND_INDEX, 0);

    e.mem.set_u8(to_deactivate + ISLAND_FLAGS_25, 0x10);
    array(e, to_deactivate + ISLAND_ARRAY_38, &[0, 0xa1, 0, 0xb2], 4);
    e.register_double(ENTITIES_CHECK, |_, _| 0u32.into_ret());
    if stage == 0 {
        return args![w].to_vec();
    }

    e.call(0x00cb_55d0, &args![w]);

    args![w].to_vec()
}

fn prepare_cleaning_up_merges_an_island_with_equal_state_bits_set(e: &mut Engine) -> Vec<u32> {
    let _ = island_state_rig(
        e,
        &[
            WORLD_CHECK_DETERMINISM,
            AGENT_APPEND_TRACK,
            WORLD_AFTER_MERGE,
        ],
    );
    let w = world(e);
    let (small, mine) = (island(e, 0, &[]), island(e, 1, &[]));
    let (small_entity, my_entity) = (entity(e, small), entity(e, mine));
    array(e, small + ISLAND_ENTITIES, &[small_entity], 4);
    array(e, mine + ISLAND_ENTITIES, &[my_entity], 4);
    e.mem.set_u32(mine + ISLAND_ENTITY_COUNT, 1);
    array(e, w + WORLD_ACTIVE_ISLANDS, &[small, mine], 4);
    array(e, w + WORLD_DIRTY_ISLANDS, &[mine], 4);
    e.mem.set_u32(w + WORLD_MIN_ISLAND_SIZE, 10);
    e.mem.set_u8(w + WORLD_WANT_ISLANDS, 1);
    e.mem.set_u8(small + ISLAND_FLAGS_26, 0b0101);

    e.mem.set_u8(mine + ISLAND_FLAGS_26, 0b0001_0101);
    args![w].to_vec()
}

fn prepare_splitting_merges_light_groups_without_ranking(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (_router, _stack) = router_with_stack(e);
    let seen: Seen = Rc::default();
    reindex_double(e, 3, &seen);
    let island_split_rig = island_split_rig(e, 3, &ENTITIES, &[0, 1, 2]);
    args![
        island_split_rig.world,
        island_split_rig.union_find,
        island_split_rig.entities,
        island_split_rig.parents,
        island_split_rig.flags
    ]
    .to_vec()
}

fn prepare_splitting_with_ranks_leaves_unmarked_elements_apart(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (_router, _stack) = router_with_stack(e);
    let seen: Seen = Rc::default();
    reindex_double(e, 3, &seen);
    let island_split_rig = island_split_rig(e, 3, &ENTITIES, &[0, 1, 2]);
    e.mem.set_u8(island_split_rig.world + 0xd5, 1);
    args![
        island_split_rig.world,
        island_split_rig.union_find,
        island_split_rig.entities,
        island_split_rig.parents,
        island_split_rig.flags
    ]
    .to_vec()
}

fn prepare_splitting_stops_merging_when_the_total_reaches_the_limit(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (_router, _stack) = router_with_stack(e);
    let seen: Seen = Rc::default();
    reindex_double(e, 3, &seen);
    let island_split_rig = island_split_rig(e, 3, &ENTITIES, &[0, 1, 2]);

    e.mem.set_u32(island_split_rig.world + 0xb4, 11);
    args![
        island_split_rig.world,
        island_split_rig.union_find,
        island_split_rig.entities,
        island_split_rig.parents,
        island_split_rig.flags
    ]
    .to_vec()
}

fn prepare_cb00_flags_the_bodies_of_violated_constraints_and_restores_the_accumulators(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let accumulators = e.mem.alloc(0x400);
    let dispatcher = e.mem.alloc(0x2000);
    e.mem.set_f32(dispatcher + (3 << 6) + 0x1c54, 1.0);
    let conversion = e.mem.alloc(4);
    e.mem.set_u32(conversion, dispatcher);
    let scale_block = e.mem.alloc(0x10);
    e.mem.set_f32(scale_block + 8, 1.0);
    let context = e.mem.alloc(0x40);
    e.mem.set_u32(context, scale_block);
    e.mem.set_u32(context + 4, 0x77);
    e.mem.set_u32(context + 0xc, accumulators);
    let bodies: Vec<u32> = (0..4).map(|i| body(e, 1, i + 1, i as u16, 0)).collect();
    let (x, y, z, w) = (bodies[0], bodies[1], bodies[2], bodies[3]);

    e.mem.set_u32(x + ENTITY_SOLVER_DATA, 0x80);
    write_vec4(e, x + ENTITY_CENTER_OF_MASS_1, [2.0, 4.0, 6.0, 0.0]);
    e.mem.set_f32(x + ENTITY_INV_DELTA_TIME, 0.5);
    write_vec4(e, x + ENTITY_DELTA_ANGLE, [1.0, 1.0, 1.0, 0.0]);
    let accumulator = accumulators + 0x80;
    write_vec4(e, accumulator + 0x10, [9.0; 4]);
    write_vec4(e, accumulator + 0x20, [8.0; 4]);
    let table = e.mem.alloc(8);
    e.mem.write(table, &[0x10, 0, 4, 0]);
    let flags = e.mem.alloc(4);
    e.mem.set_u32(flags, table);
    let instances = [
        instance(e, x, y, 3),
        instance(e, x, y, 0),
        instance(e, z, x, 3),
        instance(e, x, y, 3),
        instance(e, x, w, 3),
    ];
    let records = record_array(e, &instances, 5);
    for i in 0..5 {
        e.mem.set_f32(e.mem.u32(records) + 12 * i + 8, 1.0);
    }
    let entities = continuous_word_array(e, &[x], 1);
    let out = continuous_word_array(e, &[], 1);
    let counter = e.mem.alloc(4);
    let during: Rc<RefCell<Vec<Accumulator>>> = Rc::default();
    let during_in = during.clone();
    e.register_double(GET_TOI_VIOLATING_VELOCITIES, move |e, a| {
        during_in.borrow_mut().push((
            read_vec4(e, accumulator + 0x10),
            read_vec4(e, accumulator + 0x20),
        ));

        if a[1] == 0x100 {
            e.mem.set_f32(a[4], 0.5);
            e.mem.set_f32(a[4] + 4, 5.0);
            ret(2)
        } else {
            e.mem.set_f32(a[4], 0.1);
            ret(1)
        }
    });

    e.register_double(ARRAY_GROW, |e, a| {
        let (array, element) = (a[1], a[2]);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        let data = e.mem.alloc(element * capacity * 2);
        let old = e.mem.bytes(e.mem.u32(array), element * capacity);
        e.mem.write(data, &old);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity * 2);
        Ret::default()
    });
    args![context, conversion, records, counter, 1i32, flags, entities, out].to_vec()
}

fn prepare_e9c0_handles_the_events_in_time_order_and_stops_when_none_is_due(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _) = toi_simulation(e, &[(2.0, 1, 1), (0.5, 5, 9), (0.5, 5, 7)]);
    e.set(this, HkpContinuousSimulation::float_18, 2.0);
    e.set(this, HkpContinuousSimulation::float_1c, 0.75);
    e.mem.set_f32(world + WORLD_ROTATE_NORMAL, 0.25);
    let _ = e.get(this, HkpContinuousSimulation::event_data);

    let shown = Rc::new(RefCell::new(vec![]));
    let drop_next = Rc::new(Cell::new(true));
    {
        let (shown, drop_next) = (shown.clone(), drop_next.clone());
        e.register_double(0x0600_0044, move |e, a| {
            let uid_b = e.mem.u32(e.mem.u32(a[1] + EVENT_ENTITY_B) + ENTITY_UID);
            shown.borrow_mut().push((uid_b, a[2]));
            if drop_next.replace(false) {
                let flags = e.mem.u8(a[1] + EVENT_FLAGS);
                e.mem.set_u8(a[1] + EVENT_FLAGS, flags | 8);
            }
            Ret::default()
        });
    }
    let handled = Rc::new(RefCell::new(vec![]));
    {
        let handled = handled.clone();
        e.register_double(0x0600_1044, move |e, a| {
            let uid_b = e.mem.u32(e.mem.u32(a[2] + EVENT_ENTITY_B) + ENTITY_UID);
            handled
                .borrow_mut()
                .push((a.to_vec(), e.mem.f32(a[2] + EVENT_TIME), uid_b));
            Ret::default()
        });
    }
    args![this, 1.0f32].to_vec()
}

fn prepare_e9c0_returns_3_when_the_abort_flag_is_set(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let (_world, this, _) = toi_simulation(e, &[(0.5, 5, 9)]);
    e.set_global(ABORT_FLAG, 1u32);
    args![this, 1.0f32].to_vec()
}

fn prepare_e9c0_hands_an_event_with_a_quality_byte_to_handle_simple_toi(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let (_, this, _manager) = toi_simulation(e, &[(0.5, 5, 9)]);
    let data = e.get(this, HkpContinuousSimulation::event_data);
    e.mem.set_u8(data + EVENT_QUALITY_BYTE, 1);
    let asked = Rc::new(RefCell::new(vec![]));
    let asked_in = asked.clone();
    e.register_double(0x0600_0048, move |_, a| {
        asked_in.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    log(e);
    args![this, 1.0f32].to_vec()
}

fn prepare_ef40_collides_every_island_and_reports_the_post_collide_callbacks(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _island, step_info) = collide_fixture(e);
    e.mem
        .set_u32(world + WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT, 1);
    e.register_double(FIRE_ISLAND_POST_COLLIDE_CALLBACK, |_, _| Ret::default());

    e.set(this, HkpContinuousSimulation::word_28, 1);
    let seen = ContinuousSeen::default();
    let data = events(e, this, 2);
    let manager = reporting_manager(e, 0x0600_0020, seen.clone());
    let a = body(e, 1, 1, 0, 0x111);
    let b = body(e, 1, 2, 0, 0x222);
    set_event(e, data, 1.0, a, b, manager);
    set_event(e, data + TOI_EVENT_SIZE, 2.0, b, a, manager);
    log(e);
    args![this, step_info].to_vec()
}

fn prepare_ef40_stops_at_the_abort_flag(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _, step_info) = collide_fixture(e);
    e.set_global(ABORT_FLAG, 1u32);
    e.mem
        .set_u32(world + WORLD_ISLAND_POST_COLLIDE_LISTENER_COUNT, 1);
    log(e);
    args![this, step_info].to_vec()
}

fn prepare_d3f0_updates_the_agents_for_the_pairs_the_broad_phase_found(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let broad_phase = virtual_object(e, &[(0x2c, 0x0600_002c)]);
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_BROAD_PHASE, broad_phase);
    let pair_dispatcher = e.mem.alloc(0x40);
    e.mem
        .set_u32(world + WORLD_BROAD_PHASE_DISPATCHER, pair_dispatcher);
    e.mem.set_u32(world + WORLD_BROAD_PHASE_UPDATE_SIZE, 8);
    let filter = e.mem.alloc(0x40);
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_COLLISION_FILTER, filter);
    let island = 0x7777u32;
    let first = bounded_body(e, [10, 20, 30], [50, 60, 70]);
    e.mem.set_u32(first + ENTITY_SIMULATION_ISLAND, island);
    let entities = continuous_word_array(e, &[first], 1);
    let list = e.mem.u32(entities);
    quiet(
        e,
        &[
            BROAD_PHASE_LOCK,
            BROAD_PHASE_UNLOCK,
            REMOVE_DUPLICATES,
            WORLD_LOCK_ISLAND,
            WORLD_UNLOCK_ISLAND,
            CONTINUOUS_DISPATCHER_REMOVE_PAIRS,
            CONTINUOUS_DISPATCHER_ADD_PAIRS,
        ],
    );
    e.mem.set_u32(broad_phase + 0x10, 1);
    let found = Rc::new(RefCell::new((0u32, 0u32)));
    let found_in = found.clone();
    e.register_double(0x0600_002c, move |e, a| {
        let (added, removed) = (a[4], a[5]);
        for (array, pairs) in [(added, 1u32), (removed, 2)] {
            for k in 0..pairs {
                let at = e.mem.u32(array) + 8 * k;
                e.mem.set_u32(at, 0x100 * (k + 1));
                e.mem.set_u32(at + 4, 0x200 * (k + 1));
            }
            e.mem.set_u32(array + 4, pairs);
        }
        *found_in.borrow_mut() = (e.mem.u32(added), e.mem.u32(removed));
        Ret::default()
    });
    let accept = Rc::new(Cell::new(1u32));
    let accept_in = accept.clone();
    e.register_double(0x0400_2124, move |_, _a| ret(accept_in.get()));
    let export = e.mem.alloc(4);
    e.mem.set_u8(export, 2);
    log(e);

    let _ = e.next_stack_local(0x48);
    if stage == 0 {
        return args![list, 1i32, world, export].to_vec();
    }

    e.call(0x00d0_d3f0, &args![list, 1i32, world, export]);

    let (_added_data, _removed_data) = *found.borrow();

    accept.set(0);
    e.mem.set_u32(world + CONTINUOUS_WORLD_COLLISION_FILTER, 0);
    log(e);
    if stage == 1 {
        return args![list, 1i32, world, 0u32].to_vec();
    }

    e.call(0x00d0_d3f0, &args![list, 1i32, world, 0u32]);

    log(e);
    args![list, 0i32, world, 0u32].to_vec()
}

fn prepare_db40_processes_now_or_leaves_the_body_to_the_psi_pass(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    e.set_global(TOI_TIME_NOT_SET, 123.0f32);
    e.set_global(TOI_TIME_SENTINEL, 123.0f64);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let data = e.mem.alloc(TOI_EVENT_SIZE * 4);
    e.set(this, HkpContinuousSimulation::event_data, data);
    e.set(this, HkpContinuousSimulation::event_capacity, 0x8000_0004);
    let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);

    e.mem.set_u32(dispatcher + 0x1c30, 0x11);
    let island = e.mem.alloc(0x80);
    e.mem.set_u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT, 2);
    let other_island = e.mem.alloc(0x80);
    let x = body(e, 1, 5, 0, island);
    let y = body(e, 1, 6, 1, island);
    let z = body(e, 1, 7, 2, other_island);
    let manager = virtual_object(e, &[(0x18, 0x0600_0018)]);
    let entry_a = agent_entry(e, manager, 0, x, y);
    let entry_b = agent_entry(e, manager, 1, y, z);
    let x_pairs = pair_array(e, &[(entry_a, y + CONTINUOUS_ENTITY_COLLIDABLE)]);
    let y_pairs = pair_array(
        e,
        &[
            (entry_a, x + CONTINUOUS_ENTITY_COLLIDABLE),
            (entry_b, z + CONTINUOUS_ENTITY_COLLIDABLE),
        ],
    );
    e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
        let source = if a[0] == x + CONTINUOUS_ENTITY_COLLIDABLE {
            x_pairs
        } else {
            y_pairs
        };
        for k in 0..3 {
            let word = e.mem.u32(source + 4 * k);
            e.mem.set_u32(a[1] + 4 * k, word);
        }
        Ret::default()
    });
    quiet(
        e,
        &[CONTINUOUS_MEM_SET, CONTINUOUS_ADD_REFERENCE, 0x0600_0018],
    );
    e.register_double(MAP_GET_WITH_DEFAULT, |_, _| ret(0));
    quiet(e, &[MAP_INSERT]);
    let processed = Rc::new(RefCell::new(vec![]));
    let processed_in = processed.clone();
    e.register_double(PROCESS_AGENT, move |e, a| {
        processed_in.borrow_mut().push(a.to_vec());

        e.mem.set_f32(a[2] + OUTPUT_TOI_TIME, 0.5);
        Ret::default()
    });
    let entities = continuous_word_array(e, &[x, y], 2);
    let list = e.mem.u32(entities);
    let map = e.mem.alloc(12);
    log(e);
    args![this, list, 2i32, input, map].to_vec()
}

fn prepare_db40_keeps_a_body_the_map_already_knows_out_of_the_map(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    let island = e.mem.alloc(0x80);
    e.mem.set_u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT, 1);
    let x = body(e, 1, 5, 0, island);
    let z = body(e, 1, 7, 2, 0);
    let manager = e.mem.alloc(0x40);

    let entry = agent_entry(e, manager, 0, x, z);
    let pairs = pair_array(e, &[(entry, z + CONTINUOUS_ENTITY_COLLIDABLE)]);
    e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
        for k in 0..3 {
            let word = e.mem.u32(pairs + 4 * k);
            e.mem.set_u32(a[1] + 4 * k, word);
        }
        Ret::default()
    });
    quiet(
        e,
        &[CONTINUOUS_MEM_SET, CONTINUOUS_ADD_REFERENCE, MAP_INSERT],
    );
    e.register_double(MAP_GET_WITH_DEFAULT, |_, _| ret(0x1234));
    let entities = continuous_word_array(e, &[x], 1);
    let list = e.mem.u32(entities);
    let map = e.mem.alloc(12);
    log(e);
    args![this, list, 1i32, input, map].to_vec()
}

fn prepare_e4b0_wakes_the_bodies_and_collects_the_constraints_to_check(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let world = continuous_world(e);
    let input = e.mem.alloc(0x100);

    for (k, value) in [0.0f32, 2.0, 3.0, 4.0].iter().enumerate() {
        e.mem.set_f32(input + 0x50 + 4 * k as u32, *value);
    }
    let simulation_object = virtual_object(e, &[(0x48, 0x0600_0048)]);
    e.mem
        .set_u32(world + CONTINUOUS_WORLD_SIMULATION, simulation_object);
    let island = 0x4242u32;
    let make = |e: &mut Engine, motion: u8, uid: u32, index: u16| {
        let b = body(e, motion, uid, index, island);
        e.mem.set_u32(b + CONTINUOUS_ENTITY_WORLD, world);
        b
    };
    let main = make(e, 1, 1, 0);
    let p = make(e, 1, 2, 1);
    let q = make(e, 5, 3, 2);
    let r = make(e, 1, 4, 3);
    let t = make(e, 1, 5, 4);
    let u = make(e, 1, 6, 5);
    let table = e.mem.alloc(8);
    e.mem.write(table, &[0, 0, 0, 0x10, 1, 0]);
    let flags = e.mem.alloc(4);
    e.mem.set_u32(flags, table);

    let masters = e.mem.alloc(0x60);
    let master_instances = [instance(e, main, p, 3), instance(e, main, p, 0)];
    for (k, inst) in master_instances.iter().enumerate() {
        let block = masters + 0x30 * k as u32;
        e.mem.set_u32(block, *inst);
        e.mem.set_u32(block + INTERNAL_ENTITY_A, main);
        e.mem.set_u32(block + INTERNAL_ENTITY_B, p);
    }
    e.mem.set_u32(main + ENTITY_MASTER_CONSTRAINTS, masters);
    e.mem.set_u16(main + ENTITY_MASTER_CONSTRAINT_COUNT, 2);

    let slave_instances = [
        instance(e, q, main, 3),
        instance(e, main, r, 3),
        instance(e, t, main, 3),
        instance(e, main, u, 3),
    ];
    let slaves = continuous_word_array(e, &slave_instances, 4);
    e.mem
        .set_u32(main + ENTITY_SLAVE_CONSTRAINTS, e.mem.u32(slaves));
    e.mem.set_i32(main + ENTITY_SLAVE_CONSTRAINT_COUNT, 4);

    let manager = e.mem.alloc(0x40);
    let entry = agent_entry(e, manager, 3, main, q);
    let pairs = pair_array(e, &[(entry, q + CONTINUOUS_ENTITY_COLLIDABLE)]);
    e.register_double(GET_COLLISION_ENTRIES_SORTED, move |e, a| {
        for k in 0..3 {
            let word = e.mem.u32(pairs + 4 * k);
            e.mem.set_u32(a[1] + 4 * k, word);
        }
        Ret::default()
    });
    let narrow = Rc::new(RefCell::new(vec![]));
    let narrow_in = narrow.clone();
    e.register_double(0x0600_0048, move |e, a| {
        narrow_in
            .borrow_mut()
            .push((a.to_vec(), e.mem.u32(a[1]), e.mem.bytes(input + 0x50, 16)));
        Ret::default()
    });
    quiet(e, &[INTERPOLATE_MOTION_STATE, QUICK_SORT_RECURSIVE]);
    let entities = continuous_word_array(e, &[main], 1);
    let new_entities = continuous_word_array(e, &[], 8);
    let constraints = continuous_word_array(e, &[], 8);
    log(e);

    let block = e.next_stack_local(0x60);
    let _ = (block + 0xf) & !0xf;
    args![
        input,
        1i32,
        1.5f32,
        entities,
        flags,
        new_entities,
        constraints
    ]
    .to_vec()
}

fn prepare_activating_moves_the_island_tags_the_entities_and_fronts_a_larger_island(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = island_state_rig(e, &ACTIVATION_CALLEES);
    let (w, [_other, target, _active], [_first, _second]) = activation_scene(e);
    args![w, target, 0u32].to_vec()
}

fn prepare_activating_stops_when_the_first_entity_left_the_island(e: &mut Engine) -> Vec<u32> {
    let _ = island_state_rig(e, &ACTIVATION_CALLEES);
    let (w, [_, target, _active], [first, _]) = activation_scene(e);
    e.mem.set_u32(first + ENTITY_ISLAND, 0x1234);
    args![w, target, 1u32].to_vec()
}

fn prepare_activating_with_the_flag_merges_with_a_small_sparse_island(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = island_state_rig(
        e,
        &[
            SET_TIME_INFORMATION,
            WARP_TIME,
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            FIRE_ISLAND_ACTIVATED,
            AGENT_APPEND_TRACK,
            WORLD_AFTER_MERGE,
        ],
    );
    let (w, [_, target, active], _) = activation_scene(e);

    e.mem.set_u32(w + WORLD_MIN_ISLAND_SIZE, 10);
    e.mem.set_u8(w + WORLD_WANT_ISLANDS, 1);
    e.mem.set_u8(active + ISLAND_FLAGS_26, 5);
    e.mem.set_u8(active + ISLAND_FLAGS_25, 0);
    if stage == 0 {
        return args![w, target, 0x100u32].to_vec();
    }

    e.call(0x00cb_5100, &args![w, target, 0x100u32]);

    let (w, [_, target, active], _) = activation_scene(e);
    e.mem.set_u32(w + WORLD_MIN_ISLAND_SIZE, 10);
    e.mem.set_u8(w + WORLD_WANT_ISLANDS, 1);
    e.mem.set_u8(active + ISLAND_FLAGS_26, 5);
    args![w, target, 1u32].to_vec()
}

fn prepare_de70_processes_the_entries_the_toi_pass_left_to_the_psi_pass(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    grow_double(e);
    e.set_global(TOI_TIME_NOT_SET, 123.0f32);
    let world = continuous_world(e);
    let this = simulation(e, world);
    let input = e.mem.u32(world + CONTINUOUS_WORLD_COLLISION_INPUT);
    let dispatcher = e.mem.u32(world + WORLD_COLLISION_DISPATCHER);

    e.mem.set_u32(dispatcher + 0x1c70, 0x22);
    e.mem.set_u8(dispatcher + 0x1c74, 1);
    let island_1 = 0x1111u32;
    let island_z = 0x9999u32;
    let first = body(e, 1, 1, 0, island_1);
    let second = body(e, 5, 2, 1, 0x2222);
    let z = body(e, 1, 3, 2, island_z);
    e.mem.set_f32(first + ENTITY_INV_DELTA_TIME, 1.0);
    let manager = virtual_object(e, &[(0x18, 0x0600_0018)]);
    let entry_1 = agent_entry(e, manager, 0, first, z);
    let entry_2 = agent_entry(e, manager, 1, second, z);
    let entry_3 = agent_entry(e, manager, 1, first, z);
    let first_entries = pair_array(e, &[(entry_1, 0), (entry_3, 0)]);
    let second_entries = pair_array(e, &[(entry_1, 0), (entry_2, 0)]);
    e.register_double(ENTRIES_DETERMINISTIC_UNCHECKED, move |_, a| {
        ret(if a[0] == first + CONTINUOUS_ENTITY_COLLIDABLE {
            first_entries
        } else {
            second_entries
        })
    });

    let map = e.mem.alloc(12);
    let slots = e.mem.alloc(8 * 4);
    for k in 0..4 {
        e.mem.set_u32(slots + 8 * k, 0xffff_ffff);
    }
    e.mem.set_u32(slots + 8, 1);
    e.mem.set_u32(slots + 12, first);
    e.mem.set_u32(slots + 24, 2);
    e.mem.set_u32(slots + 28, second);
    e.mem.set_u32(map, slots);
    e.mem.set_i32(map + 8, 3);
    let visited = Rc::new(RefCell::new(vec![]));
    let visited_in = visited.clone();
    e.register_double(MAP_INSERT, move |_, a| {
        visited_in.borrow_mut().push(a[2]);
        Ret::default()
    });
    let visited_in = visited.clone();
    e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
        ret(u32::from(visited_in.borrow().contains(&a[1])))
    });
    quiet(
        e,
        &[
            MAP_RESERVE,
            MAP_CLEAR,
            MAP_CLEAR_AND_DEALLOCATE,
            MAP_DESTRUCTOR,
            CONTINUOUS_REMOVE_REFERENCE,
            WORLD_UNLOCK_CALLBACK_A,
            0x0600_0018,
        ],
    );
    e.mem.set_u32(world + WORLD_PENDING_OPERATIONS_COUNT, 1);
    let processed = Rc::new(RefCell::new(vec![]));
    let processed_in = processed.clone();
    e.register_double(PROCESS_AGENT, move |e, a| {
        processed_in.borrow_mut().push((a[0], e.mem.u32(a[2] + 4)));

        if a[0] == entry_2 {
            e.mem.set_u32(a[2], a[2] + 0x40);
        }
        Ret::default()
    });
    log(e);
    args![this, input, map].to_vec()
}

fn prepare_replace_motion_object_to_fixed_freezes_the_state_and_keeps_the_old_motion(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &MOTION_DOUBLES);
    e.register_double(FIXED_MOTION_CONSTRUCTOR, |_, a| a[0].into_ret());
    e.register_double(WORLD_GET_CURRENT_TIME, |_, _| Ret {
        st0: 2.5,
        ..Ret::default()
    });
    let entity = motion_entity(e);
    e.mem.set_u8(entity + ENTITY_BYTE_2A, 0xfe);
    e.mem.set_u8(entity + ENTITY_MOTION + 9, 0x77);
    e.mem.set_f32(entity + ENTITY_MOTION + 0x6c, 4.0);
    e.mem.set_f32(entity + ENTITY_MOTION + 0x5c, 10.0);
    e.mem.set_u32(entity + 0xa4, 9);
    let world = e.mem.alloc(0x350);
    e.mem.set_u8(world + 0x305, 1);
    e.mem.set_u8(world + 0x306, 2);
    e.mem.set_u8(world + 0x307, 3);

    let _ = next_aligned_frame(e, 0x170);
    if stage == 0 {
        return args![entity, 5u32, 0u32, 1u32, world].to_vec();
    }

    e.call(0x00cb_4230, &args![entity, 5u32, 0u32, 1u32, world]);

    let _ = e.mem.u32(entity + ENTITY_MOTION + 0x118);

    if stage == 1 {
        return args![entity, 5u32, 0u32, 0u32, 0u32].to_vec();
    }

    e.call(0x00cb_4230, &args![entity, 5u32, 0u32, 0u32, 0u32]);
    let _ = (1.0f64 / 4.0 + 10.0) as f32;

    e.mem.set_f32(entity + ENTITY_MOTION + 0x6c, 0.0);
    args![entity, 5u32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_replace_motion_object_to_keyframed_hands_on_the_saved_motion(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &MOTION_DOUBLES);
    e.register_double(KEYFRAMED_MOTION_CONSTRUCTOR, |_, a| a[0].into_ret());
    let entity = motion_entity(e);
    e.mem.set_u32(entity + 0x1f8, 0xabcd);
    e.mem.set_u16(entity + 0x1fc, 0x1234);
    args![entity, 4u32, 0u32, 0u32, 0u32].to_vec()
}

fn prepare_replace_motion_object_to_dynamic_restores_or_rebuilds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &MOTION_DOUBLES);
    e.register_double(RIGID_BODY_CREATE_DYNAMIC_MOTION, |_, _| 0u32.into_ret());
    e.register_double(MOTION_GET_MASS, |_, _| Ret {
        st0: 3.0,
        ..Ret::default()
    });

    let entity = motion_entity(e);
    e.mem.set_u32(MOTION_FLOAT_TABLE + 4, 1.5f32.to_bits());
    e.mem.set_u32(MOTION_FLOAT_TABLE + 8, 2.5f32.to_bits());

    let saved = e.mem.alloc(0x120);
    e.mem.set_u32(saved, OBJECT_VTABLE);
    e.mem.set_u8(saved + 8, 2);
    e.mem.set_u8(saved + 9, 0x55);
    e.mem.set_u16(saved + 0xa, 0x99);
    e.mem.set_u8(entity + ENTITY_MOTION + 0x11c, 7);
    e.mem.set_u32(entity + 0x1f8, saved);
    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 4);
    if stage == 0 {
        return args![entity, 2u32, 1u32, 0u32, 0u32].to_vec();
    }

    e.call(0x00cb_4230, &args![entity, 2u32, 1u32, 0u32, 0u32]);

    e.mem.set_u8(entity + ENTITY_MOTION + 0xbc, 2);
    e.mem.set_u8(entity + ENTITY_MOTION + 0xbd, 1);
    e.mem.set_f32(entity + ENTITY_MOTION + 0xb4, 0.25);
    e.mem.set_f32(entity + ENTITY_MOTION + 0xb8, 0.5);
    if stage == 1 {
        return args![entity, 3u32, 1u32, 1u32, 0u32].to_vec();
    }

    e.call(0x00cb_4230, &args![entity, 3u32, 1u32, 1u32, 0u32]);

    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 3);
    if stage == 2 {
        return args![entity, 3u32, 1u32, 1u32, 0u32].to_vec();
    }

    e.call(0x00cb_4230, &args![entity, 3u32, 1u32, 1u32, 0u32]);
    args![entity, 1u32, 1u32, 1u32, 0u32].to_vec()
}

fn prepare_set_rigid_body_motion_type_without_leaving_fixedness(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &SET_TYPE_DOUBLES);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);
    if stage == 0 {
        return args![entity, 1u32, 0u32, 7u32].to_vec();
    }

    e.call(0x00cb_6f70, &args![entity, 1u32, 0u32, 7u32]);

    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 4);
    if stage == 1 {
        return args![entity, 1u32, 0u32, 7u32].to_vec();
    }

    e.call(0x00cb_6f70, &args![entity, 1u32, 0u32, 7u32]);

    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);
    if stage == 2 {
        return args![entity, 2u32, 0u32, 7u32].to_vec();
    }

    e.call(0x00cb_6f70, &args![entity, 2u32, 0u32, 7u32]);

    let world = e.mem.alloc(0x350);
    e.mem.set_u32(entity + ENTITY_WORLD, world);
    if stage == 3 {
        return args![entity, 3u32, 0u32, 7u32].to_vec();
    }

    e.call(0x00cb_6f70, &args![entity, 3u32, 0u32, 7u32]);

    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 5);
    e.mem.set_u32(entity + ENTITY_WORLD, 0);
    args![entity, 4u32, 0u32, 7u32].to_vec()
}

fn prepare_set_rigid_body_motion_type_to_fixed_runs_the_whole_sequence(e: &mut Engine) -> Vec<u32> {
    let router = rig(e);
    stub(e, &SET_TYPE_DOUBLES);
    stub(e, &[WORLD_RUN_PENDING_BODY_OPERATIONS]);
    let simulation = object(e, 0x10);
    let world = e.mem.alloc(0x350);
    e.mem.set_u32(world + WORLD_SIMULATION, simulation);
    e.mem.set_u32(world + WORLD_STEP_TIME, 0.75f32.to_bits());
    e.mem.set_u32(world + WORLD_PENDING_OPERATIONS, 1);
    let island = e.mem.alloc(0x6c);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(entity + ENTITY_WORLD, world);
    e.mem.set_u32(entity + ENTITY_ISLAND, island);
    e.mem.set_u32(island + ISLAND_ENTITY_COUNT, 3);
    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 1);

    e.register_double(0x00cb_5000, |e, a| {
        let array = a[1];
        let data = e.mem.u32(array);
        e.mem.set_u32(data, 0xc1);
        e.mem.set_u32(data + 4, 0xc2);
        e.mem.set_u32(array + 4, 2);
        0u32.into_ret()
    });
    let _ = e.mem.u32(router);
    args![entity, 5u32, 1u32, 9u32].to_vec()
}

fn prepare_set_rigid_body_motion_type_from_fixed_merges_with_the_partners(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = rig(e);
    stub(e, &SET_TYPE_DOUBLES);
    let world = e.mem.alloc(0x350);
    let island = e.mem.alloc(0x6c);
    let entity = e.mem.alloc(0x220);
    e.mem.set_u32(entity + ENTITY_WORLD, world);
    e.mem.set_u32(entity + ENTITY_ISLAND, island);
    e.mem.set_u8(entity + ENTITY_MOTION_TYPE, 5);
    e.mem.set_u32(entity + 0x1f8, 0x1234);
    let partner = e.mem.alloc(0x220);
    e.mem.set_u32(partner + ENTITY_ISLAND, 0x7777);
    e.mem.set_u8(partner + ENTITY_MOTION_TYPE, 1);
    e.mem.set_i8(partner + 0x20, -0x10);
    e.register_double(0x00cb_4230, move |e, a| {
        e.mem.set_u8(a[0] + ENTITY_MOTION_TYPE, a[1] as u8);
        0u32.into_ret()
    });
    e.register_double(LINKED_COLLIDABLE_GET_ENTRIES_SORTED, move |e, a| {
        let array = a[1];
        let data = e.mem.alloc(8);
        e.mem.set_u32(data + 4, partner + 0x10);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 1);
        0u32.into_ret()
    });
    args![entity, 1u32, 0u32, 7u32].to_vec()
}

fn prepare_d100a0_does_nothing_more_when_the_manager_answers_1(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _) = toi_simulation(e, &[]);
    let asked = Rc::new(RefCell::new(vec![]));
    let asked_in = asked.clone();
    e.register_double(0x0600_030c, move |e, a| {
        asked_in.borrow_mut().push((
            a.to_vec(),
            (0..8)
                .map(|k| e.mem.u32(a[3] + 4 * k))
                .collect::<Vec<u32>>(),
        ));
        ret(1)
    });
    let manager = virtual_object(e, &[(0xc, 0x0600_030c)]);
    e.set(
        this,
        HkpContinuousSimulation::toi_resource_manager,
        Ptr::new(manager),
    );
    let event = e.mem.alloc(TOI_EVENT_SIZE);
    log(e);
    args![this, world, event, 2.0f32, 0.5f32].to_vec()
}

fn prepare_d100a0_sets_up_the_solver_and_runs_the_localized_solve(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let (world, this, _) = toi_simulation(e, &[]);
    e.set_global(TOI_SOLVER_FIRST_FACTOR, 3.0f32);
    e.set_global(TOI_SOLVER_SECOND_FACTOR, 4.0f32);

    e.mem.set_u32(world + 0x1e0 + 0x64, 0xaabb_ccdd);
    e.mem.write(world + 0x1e0 + 0x10, &[0x11; 16]);
    e.mem.write(world + 0x1e0 + 0x20, &[0x22; 16]);
    e.mem
        .set_u32(world + WORLD_VIOLATED_CONSTRAINT_ARRAY, 0x5555);
    let island = e.mem.alloc(0x80);
    e.mem.set_u32(island + CONTINUOUS_ISLAND_ENTITY_COUNT, 1);
    let a = body(e, 1, 1, 0, island);
    let b = body(e, 5, 2, 1, island);
    e.mem.set_u32(a + CONTINUOUS_ENTITY_WORLD, world);
    let event_manager = virtual_object(e, &[(0x20, 0x0600_0020), (0x48, 0x0600_0348)]);
    let event = e.mem.alloc(TOI_EVENT_SIZE);
    set_event(e, event, 1.0, a, b, event_manager);

    let limits_seen = Rc::new(RefCell::new(vec![]));
    {
        let limits_seen = limits_seen.clone();
        e.register_double(0x0600_030c, move |e, args| {
            limits_seen.borrow_mut().push(
                (0..8)
                    .map(|k| e.mem.u32(args[3] + 4 * k))
                    .collect::<Vec<u32>>(),
            );
            ret(0)
        });
    }

    let manager = virtual_object(e, &[(0xc, 0x0600_030c), (0x18, 0x0600_0318)]);
    e.set(
        this,
        HkpContinuousSimulation::toi_resource_manager,
        Ptr::new(manager),
    );
    quiet(
        e,
        &[
            0x0600_0318,
            0x0600_0348,
            CONTINUOUS_MEM_SET,
            SHUTDOWN_SOLVER,
            INTERPOLATE_MOTION_STATE,
        ],
    );
    e.register_double(SET_ROTATION, |e, a| {
        write_vec4(e, a[0], [1.0, 0.0, 0.0, 0.0]);
        write_vec4(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
        write_vec4(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
        Ret::default()
    });
    e.register_double(WORLD_GET_CURRENT_PSI_TIME, |_, _a| Ret {
        st0: 4.0,
        ..Ret::default()
    });
    let block_seen = Rc::new(RefCell::new(vec![]));
    {
        let block_seen = block_seen.clone();
        e.register_double(WORLD_00C90E60, move |e, args| {
            let block = args[0];
            block_seen.borrow_mut().push((
                args.to_vec(),
                e.mem.f32(block + 0x10c),
                e.mem.f32(block + 0x110),
                (e.mem.u32(block + 0x114), e.mem.u32(block + 0x118)),
                e.mem.f32(block + 0x120),
                e.mem.u32(block + 0x64),
                (e.mem.bytes(block + 0x10, 16), e.mem.bytes(block + 0x20, 16)),
            ));
            Ret::default()
        });
    }
    let query_seen = Rc::new(RefCell::new(vec![]));
    {
        let query_seen = query_seen.clone();
        e.register_double(CONSTRAINT_QUERY_IN_SET, move |e, args| {
            query_seen
                .borrow_mut()
                .push((args.to_vec(), e.mem.f32(args[2])));
            Ret::default()
        });
    }
    let setup_seen = Rc::new(RefCell::new(vec![]));
    {
        let setup_seen = setup_seen.clone();
        e.register_double(SOLVER_INITIALIZE_BUFFER, move |e, args| {
            setup_seen.borrow_mut().push((
                args.to_vec(),
                (0..4)
                    .map(|k| e.mem.f32(args[0] + 4 * k))
                    .collect::<Vec<f32>>(),
            ));
            Ret::default()
        });
    }
    let notified = Rc::new(RefCell::new(vec![]));
    {
        let notified = notified.clone();
        e.register_double(0x0600_0020, move |_, args| {
            notified.borrow_mut().push(args.to_vec());
            Ret::default()
        });
    }
    log(e);
    args![this, world, event, 2.0f32, 0.5f32].to_vec()
}

fn prepare_merging_moves_the_entities_words_and_constraints_into_the_bigger_island(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = island_state_rig(e, &MERGE_CALLEES);
    let (w, [kept, gone], [_, _, _moved], _instances) = merge_scene(e);
    let _ = words(e, gone + ISLAND_ARRAY_38);
    args![w, gone, kept].to_vec()
}

fn prepare_merging_equal_islands_keeps_the_one_with_the_lower_index(e: &mut Engine) -> Vec<u32> {
    let _ = island_state_rig(e, &MERGE_CALLEES);
    let (w, [kept, gone], _, _) = merge_scene(e);

    e.mem.set_u32(kept + ISLAND_ENTITY_COUNT, 1);
    args![w, gone, kept].to_vec()
}

fn prepare_merging_activates_the_inactive_island_first_when_the_other_is_active(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = island_state_rig(
        e,
        &[
            AGENT_APPEND_TRACK,
            WORLD_AFTER_MERGE,
            SET_TIME_INFORMATION,
            WARP_TIME,
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            FIRE_ISLAND_ACTIVATED,
        ],
    );
    let (w, [kept, gone], [first, ..], _) = merge_scene(e);

    e.mem.set_u8(gone + ISLAND_FLAGS_26, 1);
    array(e, w + WORLD_ACTIVE_ISLANDS, &[gone], 4);
    array(e, w + WORLD_INACTIVE_ISLANDS, &[kept], 4);
    e.mem.set_u16(gone + ISLAND_INDEX, 0);
    e.mem.set_u16(kept + ISLAND_INDEX, 0);
    e.mem.set_u32(first + ENTITY_ISLAND, 0x1234);
    args![w, kept, gone].to_vec()
}

fn prepare_f300_only_updates_the_motion_states_when_the_manager_has_nothing_to_solve(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let s = solve_fixture(e, 1);
    let asked = Rc::new(RefCell::new(vec![]));
    let asked_in = asked.clone();
    e.register_double(0x0600_0248, move |_, a| {
        asked_in.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    log(e);
    args![s.limits, s.solver, s.event, s.manager, s.world, s.bodies, s.flags, 2.5f32].to_vec()
}

fn prepare_f300_solves_with_the_bodies_the_manager_gave(e: &mut Engine) -> Vec<u32> {
    continuous_engine(e);
    let s = solve_fixture(e, 1);

    let (a, _island) = (s.a, s.island);
    e.register_double(0x0600_0248, move |e, args| {
        let data = e.mem.u32(args[3]);
        e.mem.set_u32(data, a);
        e.mem.set_u32(args[3] + 4, 1);
        Ret::default()
    });

    for address in [SOLVER_ACCUMULATORS_FIT, SOLVER_CONSTRAINTS_FIT] {
        e.register_double(address, |e, args| {
            e.mem.set_u8(args[0], 1);
            ret(args[0])
        });
    }

    e.register_double(ARRAY_INSERT_AT, |e, args| {
        let (array, at, source, count) = (args[0], args[2], args[3], args[4]);
        let data = e.mem.u32(array);
        for k in 0..count {
            let word = e.mem.u32(source + 4 * k);
            e.mem.set_u32(data + 4 * (at + k), word);
        }
        e.mem.set_u32(array + 4, at + count);
        Ret::default()
    });
    log(e);
    args![s.limits, s.solver, s.event, s.manager, s.world, s.bodies, s.flags, 2.5f32].to_vec()
}

fn prepare_f300_freezes_the_whole_island_when_the_solver_refuses_and_the_manager_says_2(
    e: &mut Engine,
) -> Vec<u32> {
    continuous_engine(e);
    let s = solve_fixture(e, 1);
    let a = s.a;
    e.register_double(0x0600_0248, move |e, args| {
        let data = e.mem.u32(args[3]);
        e.mem.set_u32(data, a);
        e.mem.set_u32(args[3] + 4, 1);
        Ret::default()
    });

    e.register_double(SOLVER_ACCUMULATORS_FIT, |e, args| {
        e.mem.set_u8(args[0], 0);
        ret(args[0])
    });
    e.register_double(0x0600_0214, |_, _| ret(2));
    e.register_double(WORLD_GET_CURRENT_PSI_TIME, |_, _| Ret {
        st0: 3.0,
        ..Ret::default()
    });
    log(e);
    args![s.limits, s.solver, s.event, s.manager, s.world, s.bodies, s.flags, 2.5f32].to_vec()
}

#[test]
fn simulation_update_entity_bp() {
    Diff::new(entry!(
        0x00cb_5750,
        world_simulation::update_entity_bp(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00cf_7080, 0x00cf_70f0])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .goes_by_address(&[0x00d1_a330])
    .goes_by_address(&[0x00cf_7130])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_entity_bp_exchanges_the_pairs(e, 0),
        1 => prepare_update_entity_bp_exchanges_the_pairs(e, 1),
        2 => prepare_update_entity_bp_exchanges_the_pairs(e, 2),
        3 => prepare_merge_and_update_keep_their_records_at_the_exe_frame_offsets(e, 0),
        4 => prepare_merge_and_update_keep_their_records_at_the_exe_frame_offsets(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_mark_island_inactive() {
    Diff::new(entry!(
        0x00cb_5420,
        world_simulation::mark_island_inactive(Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_marking_an_island_inactive_puts_it_in_the_dirty_list_once(e, 0),
        1 => prepare_marking_an_island_inactive_puts_it_in_the_dirty_list_once(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_remove_collision_information_for_agent() {
    Diff::new(entry!(
        0x00d0_bfc0,
        world_simulation::remove_collision_information_for_agent(Ptr<HkpContinuousSimulation>, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_bfc0_drops_the_events_of_the_agents_contact_manager(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_cancel_entity_events() {
    Diff::new(entry!(
        0x00d0_c3e0,
        world_simulation::cancel_entity_events(Ptr<HkpContinuousSimulation>, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_c3e0_cancels_the_events_of_one_body(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_queue_dirty_island() {
    Diff::new(entry!(
        0x00cb_5500,
        world_simulation::queue_dirty_island(Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_queue_dirty_island_marks_and_lists_the_island(e, 0),
        1 => prepare_queue_dirty_island_marks_and_lists_the_island(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_append_dirty_island_once() {
    Diff::new(entry!(
        0x00cb_5480,
        world_simulation::append_dirty_island_once(Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_island_goes_into_the_dirty_list_once_inside_the_critical_section(e, 0),
        1 => prepare_island_goes_into_the_dirty_list_once_inside_the_critical_section(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_are_velocities_ok() {
    Diff::new(entry!(0x00d0_bd30, world_simulation::hk_ls_are_velocities_ok(f32, u32, u32, i32, u32) -> i32))
       .goes_by_address(SIMULATION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_are_velocities_ok_returns_the_last_element_that_raised_the_limit(e, 0),
1=>prepare_are_velocities_ok_returns_the_last_element_that_raised_the_limit(e, 1),
2=>prepare_are_velocities_ok_returns_the_last_element_that_raised_the_limit(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn simulation_split_simulation_islands() {
    Diff::new(entry!(
        0x00cb_6f30,
        world_simulation::split_simulation_islands(Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .goes_by_address(&[0x00cb_6060])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_splitting_all_islands_walks_the_active_list_from_the_end(e, 0),
        1 => prepare_splitting_all_islands_walks_the_active_list_from_the_end(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_remove_phantom_bp() {
    Diff::new(entry!(
        0x00cb_5d00,
        world_simulation::remove_phantom_bp(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00cf_70f0])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_bp_updates_keep_their_locals_at_the_exe_frame_offsets(e, 3),
        1 => prepare_remove_phantom_bp_removes_the_pairs(e, 0),
        2 => prepare_remove_phantom_bp_removes_the_pairs(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_copy_collision_block() {
    Diff::new(entry!(
        0x00d1_05b0,
        world_simulation::copy_collision_block(u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_d105b0_copies_the_block_and_quiets_the_floats(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_partition_fixed_records() {
    Diff::new(entry!(
        0x00d0_be80,
        world_simulation::partition_fixed_records(u32, u32, i32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_be80_moves_records_touching_fixed_or_keyframed_bodies_to_the_front(e),
        1 => prepare_be80_only_scans_the_last_n_records(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_remove_constraint_immediately() {
    Diff::new(entry!(
        0x00cb_3dd0,
        world_simulation::remove_constraint_immediately(Ptr, Ptr, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_constraint_takes_a_lock_only_when_none_is_held(e, 0),
        1 => prepare_remove_constraint_takes_a_lock_only_when_none_is_held(e, 1),
        2 => prepare_remove_constraint_takes_a_lock_only_when_none_is_held(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_detach_owner_info() {
    Diff::new(entry!(
        0x00cb_7480,
        world_simulation::detach_owner_info(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_owner_info_is_taken_off_the_owner_and_the_record(e, 0),
        1 => prepare_owner_info_is_taken_off_the_owner_and_the_record(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_partition_inactive_records() {
    Diff::new(entry!(
        0x00d0_c6d0,
        world_simulation::partition_inactive_records(u32, u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_c6d0_moves_the_records_whose_bodies_are_both_at_state_0x10(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_remove_island_slot() {
    Diff::new(entry!(
        0x00cb_4000,
        world_simulation::remove_island_slot(Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_remove_island_slot_fills_the_hole_with_the_last_island(e, 0),
        1 => prepare_remove_island_slot_fills_the_hole_with_the_last_island(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_remove_entity_constraints() {
    Diff::new(entry!(
        0x00cb_5000,
        world_simulation::remove_entity_constraints(Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_remove_entity_constraints_removes_masters_then_slaves_last_first(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_toi_reset_velocity_accumulators_for_entities() {
    Diff::new(entry!(
        0x00d0_bf30,
        world_simulation::hk_ls_toi_reset_velocity_accumulators_for_entities(u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_bf30_resets_the_accumulators_from_the_bodies_velocities(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_add_phantom_bp() {
    Diff::new(entry!(
        0x00cb_5b10,
        world_simulation::add_phantom_bp(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00cf_7080])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_bp_updates_keep_their_locals_at_the_exe_frame_offsets(e, 1),
        1 => prepare_add_phantom_bp_stores_the_bounding_volume(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d0_7950])
    .run()
    .assert_same();
}

#[test]
fn simulation_collide_entities_broad_phase_continuous_find_pairs() {
    Diff::new(entry!(
        0x00d0_c030,
        world_simulation::collide_entities_broad_phase_continuous_find_pairs(
            u32, i32, u32, u32, u32
        )
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[0x00d1_a330])
    .goes_by_address(&[0x00cf_7130])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_c030_gathers_boxes_and_handles_for_the_broad_phase_and_removes_duplicates(e),
        1 => prepare_c030_does_nothing_for_no_bodies(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_take_fixed_island_actions() {
    Diff::new(entry!(
        0x00cb_4790,
        world_simulation::take_fixed_island_actions(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[0x00d0_7130])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_take_fixed_island_actions_takes_over_the_actions_of_the_fixed_island(e, 0),
        1 => prepare_take_fixed_island_actions_takes_over_the_actions_of_the_fixed_island(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_remove_entity_bp() {
    Diff::new(entry!(
        0x00cb_5c10,
        world_simulation::remove_entity_bp(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00cf_70f0])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_bp_updates_keep_their_locals_at_the_exe_frame_offsets(e, 2),
        1 => prepare_remove_entity_bp_resets_collision_information_and_removes_pairs(e, 0),
        2 => prepare_remove_entity_bp_resets_collision_information_and_removes_pairs(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_backstep_and_freeze_entire_island() {
    Diff::new(entry!(
        0x00d0_cde0,
        world_simulation::hk_ls_backstep_and_freeze_entire_island(f32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00cf_1b10])
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_cde0_backsteps_the_bodies_and_freezes_them_at_the_time(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_find_small_sparse_active_island() {
    Diff::new(entry!(0x00cb_3d10, world_simulation::find_small_sparse_active_island(Ptr, Ptr, i32, Ptr) -> Ptr))
       .goes_by_address(SIMULATION_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_find_small_sparse_island_picks_a_marked_small_island(e, 0),
1=>prepare_find_small_sparse_island_picks_a_marked_small_island(e, 1),
2=>prepare_find_small_sparse_island_picks_a_marked_small_island(e, 2),
3=>prepare_find_small_sparse_island_picks_a_marked_small_island(e, 3),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn simulation_add_entity_bp() {
    Diff::new(entry!(
        0x00cb_59f0,
        world_simulation::add_entity_bp(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00cf_7080])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .goes_by_address(&[0x00d1_a330])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_bp_updates_keep_their_locals_at_the_exe_frame_offsets(e, 0),
        1 => prepare_add_entity_bp_adds_the_new_pairs(e, 0),
        2 => prepare_add_entity_bp_adds_the_new_pairs(e, 1),
        3 => prepare_add_entity_bp_adds_the_new_pairs(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_cancel_body_events() {
    Diff::new(entry!(
        0x00d0_c290,
        world_simulation::cancel_body_events(Ptr<HkpContinuousSimulation>, u32, i32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_c290_cancels_the_events_of_the_listed_bodies(e),
        1 => prepare_c290_does_nothing_without_events(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cb_1fe0, 0x00cb_1870, 0x00cb_18f0])
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_algorithm_quick_sort_recursive_hkp_simulation_island() {
    Diff::new(entry!(
        0x00dd_7d00,
        world_simulation::hk_algorithm_quick_sort_recursive_hkp_simulation_island(
            u32, i32, i32, u32
        )
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_quick_sort_orders_the_given_range_only(e, 0),
        1 => prepare_quick_sort_orders_the_given_range_only(e, 1),
        2 => prepare_quick_sort_orders_the_given_range_only(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_prepare_collision_pair() {
    Diff::new(entry!(
        0x00d0_daa0,
        world_simulation::prepare_collision_pair(Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_prepare_collision_pair_sets_up_the_pair_and_runs_the_helper(e),
        1 => prepare_prepare_collision_pair_skips_the_helper_when_the_float_equals_the_double(e),
        2 => prepare_prepare_collision_pair_asks_the_owner_when_the_list_word_moved(e),
        3 => {
            prepare_prepare_collision_pair_stops_after_the_first_helper_when_the_flag_word_is_one(e)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_split_island_groups() {
    Diff::new(entry!(
        0x00cb_6e70,
        world_simulation::split_island_groups(Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .goes_by_address(&[0x00cb_6060])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_second_overload_gives_new_islands_the_state_of_the_original(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_collect_agent_entries_to_process() {
    Diff::new(entry!(
        0x00d0_d2c0,
        world_simulation::hk_ls_collect_agent_entries_to_process(u32, i32, f32, u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d0_8260, 0x00cf_1510])
    .setup(|e, _| prepare_d2c0_collects_the_agent_entries_that_have_to_be_processed(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_move_fixed_actions() {
    Diff::new(entry!(
        0x00cb_5dd0,
        world_simulation::move_fixed_actions(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d0_7130])
    .setup(|e, _| prepare_move_fixed_actions_moves_actions_that_involve_only_fixed_entities(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_hkp_constraint_owner_add_constraint_info() {
    Diff::new(entry!(
        0x00cb_74d0,
        world_simulation::hkp_constraint_owner_add_constraint_info(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_constraint_info_folds_the_counts(e, 0),
        1 => prepare_add_constraint_info_folds_the_counts(e, 1),
        2 => prepare_add_constraint_info_folds_the_counts(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_add_actions_to_entitys_island() {
    Diff::new(entry!(
        0x00cb_5f50,
        world_simulation::add_actions_to_entitys_island(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_actions_to_entitys_island_merges_other_islands(e, 0),
        1 => prepare_add_actions_to_entitys_island_merges_other_islands(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_process_agent_nn_entries() {
    Diff::new(entry!(
        0x00d0_c9c0,
        world_simulation::process_agent_nn_entries(u32, u32, i32, u32, u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_c9c0_runs_the_narrow_phase_on_each_entry_and_reports_contacts(e, 0),
        1 => prepare_c9c0_runs_the_narrow_phase_on_each_entry_and_reports_contacts(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_new() {
    Diff::new(entry!(
        0x00d0_d020,
        world_simulation::new(Ptr<HkpContinuousSimulation>, u32) -> Ptr<HkpContinuousSimulation>
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_d020_builds_the_simulation_for_the_world(e, 0),
        1 => prepare_d020_builds_the_simulation_for_the_world(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cb_1fe0])
    .run()
    .assert_same();
}

#[test]
fn simulation_number_marked_groups() {
    Diff::new(entry!(
        0x00cb_4890,
        world_simulation::number_marked_groups(u32, u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00d2_82c0])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_marking_numbers_the_marked_groups_and_reindexes(e),
        1 => prepare_marking_with_nothing_marked_gives_up_without_reindexing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_add_entity_si() {
    Diff::new(entry!(
        0x00cb_4640,
        world_simulation::add_entity_si(Ptr, Ptr, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .goes_by_address(&[0x00d0_7420, 0x00d0_7830])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_entity_si_picks_the_island(e, 0),
        1 => prepare_add_entity_si_picks_the_island(e, 1),
        2 => prepare_add_entity_si_picks_the_island(e, 2),
        3 => prepare_add_entity_si_builds_a_new_island(e, 0),
        4 => prepare_add_entity_si_builds_a_new_island(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_collide_island_narrow_phase_continuous() {
    Diff::new(entry!(
        0x00d0_d8b0,
        world_simulation::collide_island_narrow_phase_continuous(
            Ptr<HkpContinuousSimulation>,
            u32,
            u32,
        )
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_d8b0_runs_the_narrow_phase_on_every_entry_of_the_island(e),
        1 => prepare_d8b0_stops_at_the_abort_flag(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_restore_transform_on_bodies_with_updated_transform() {
    Diff::new(entry!(
        0x00d0_c790,
        world_simulation::hk_ls_restore_transform_on_bodies_with_updated_transform(u32, u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_c790_rebuilds_the_translation_and_copies_the_velocities_back(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_toi_check_final_validity_of_critical_constraints() {
    Diff::new(entry!(0x00d0_ceb0, world_simulation::hk_ls_toi_check_final_validity_of_critical_constraints(u32, u32, u32, u32, u32) -> u32))
       .goes_by_address(SIMULATION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .goes_by_address(&[0x00d9_f6f0])
.setup(|e,c:&Case|match c.word(0){0=>prepare_ceb0_checks_the_critical_constraints_once_more(e, 0),
1=>prepare_ceb0_checks_the_critical_constraints_once_more(e, 1),
2=>prepare_ceb0_checks_the_critical_constraints_once_more(e, 2),
3=>prepare_ceb0_checks_the_critical_constraints_once_more(e, 3),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn simulation_internal_deactivate_island() {
    Diff::new(entry!(
        0x00cb_5310,
        world_simulation::internal_deactivate_island(Ptr, Ptr)
    ))
    .goes_by_address(&[0x00cf_1d50])
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_deactivating_needs_the_entities_check_to_pass(e, 0),
        1 => prepare_deactivating_needs_the_entities_check_to_pass(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d2_8560])
    .run()
    .assert_same();
}

#[test]
fn simulation_reintegrate_and_recollide_entities() {
    Diff::new(entry!(
        0x00d0_fed0,
        world_simulation::reintegrate_and_recollide_entities(
            Ptr<HkpContinuousSimulation>,
            u32,
            i32,
            u32,
            u32,
        )
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .goes_by_address(&[0x00d1_a330, 0x00cf_1b10])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fed0_puts_the_bodies_back_at_the_step_and_collides_them_again(e),
        1 => prepare_fed0_runs_the_narrow_phase_through_the_base_simulation_for_mode_4(e),
        2 => prepare_fed0_runs_the_broad_phase_for_mode_2(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d2_8680])
    .run()
    .assert_same();
}

#[test]
fn simulation_handle_simple_toi() {
    Diff::new(entry!(
        0x00d0_e210,
        world_simulation::handle_simple_toi(Ptr<HkpContinuousSimulation>, u32, u32, u32, f32)
    ))
    .goes_by_address(&[0x00cf_1d50])
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_e210_handles_a_time_of_impact_that_needs_no_solve(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_add_toi_event() {
    Diff::new(entry!(
        0x00d0_d150,
        world_simulation::add_toi_event(Ptr<HkpContinuousSimulation>, u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_d150_queues_an_event_built_from_the_output_and_the_entry(e, 0),
        1 => prepare_d150_queues_an_event_built_from_the_output_and_the_entry(e, 1),
        2 => prepare_d150_reports_an_error_when_the_queue_is_full(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_cleanup_dirty_islands() {
    Diff::new(entry!(
        0x00cb_55d0,
        world_simulation::cleanup_dirty_islands(Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cleaning_up_sorts_squeezes_and_activates_or_deactivates(e, 0),
        1 => prepare_cleaning_up_sorts_squeezes_and_activates_or_deactivates(e, 1),
        2 => prepare_cleaning_up_merges_an_island_with_equal_state_bits_set(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_merge_light_groups() {
    Diff::new(entry!(
        0x00cb_49e0,
        world_simulation::merge_light_groups(u32, u32, u32, u32, u32)
    ))
    .goes_by_address(&[0x00d2_82c0])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_splitting_merges_light_groups_without_ranking(e),
        1 => prepare_splitting_with_ranks_leaves_unmarked_elements_apart(e),
        2 => prepare_splitting_stops_merging_when_the_total_reaches_the_limit(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_toi_check_validity_of_constraints() {
    Diff::new(entry!(
        0x00d0_cb00,
        world_simulation::hk_ls_toi_check_validity_of_constraints(
            u32, u32, u32, u32, i32, u32, u32, u32
        )
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d9_f6f0])
    .setup(|e, _| {
        prepare_cb00_flags_the_bodies_of_violated_constraints_and_restores_the_accumulators(e)
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_handle_all_tois_till() {
    Diff::new(entry!(
        0x00d0_e9c0,
        world_simulation::handle_all_tois_till(Ptr<HkpContinuousSimulation>, f32) -> u32
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_e9c0_handles_the_events_in_time_order_and_stops_when_none_is_due(e),
        1 => prepare_e9c0_returns_3_when_the_abort_flag_is_set(e),
        2 => prepare_e9c0_hands_an_event_with_a_quality_byte_to_handle_simple_toi(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_collide_internal() {
    Diff::new(entry!(
        0x00d0_ef40,
        world_simulation::collide_internal(Ptr<HkpContinuousSimulation>, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_ef40_collides_every_island_and_reports_the_post_collide_callbacks(e),
        1 => prepare_ef40_stops_at_the_abort_flag(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_collide_entities_broad_phase_continuous() {
    Diff::new(entry!(
        0x00d0_d3f0,
        world_simulation::collide_entities_broad_phase_continuous(u32, i32, u32, u32)
    ))
    .goes_by_address(&[0x00cf_7080, 0x00cf_70f0])
    .goes_by_address(SIMULATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .goes_by_address(&[0x00cf_7130])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_d3f0_updates_the_agents_for_the_pairs_the_broad_phase_found(e, 0),
        1 => prepare_d3f0_updates_the_agents_for_the_pairs_the_broad_phase_found(e, 1),
        2 => prepare_d3f0_updates_the_agents_for_the_pairs_the_broad_phase_found(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_collide_entities_of_one_island_narrow_phase_continuous_toi_only() {
    Diff::new(entry!(
        0x00d0_db40,
        world_simulation::collide_entities_of_one_island_narrow_phase_continuous_toi_only(
            Ptr<HkpContinuousSimulation>,
            u32,
            i32,
            u32,
            u32,
        )
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[0x00d0_8260])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_db40_processes_now_or_leaves_the_body_to_the_psi_pass(e),
        1 => prepare_db40_keeps_a_body_the_map_already_knows_out_of_the_map(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cb_1930, 0x00cb_1870])
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_toi_activate_entities_and_check_constraints() {
    Diff::new(entry!(
        0x00d0_e4b0,
        world_simulation::hk_ls_toi_activate_entities_and_check_constraints(
            u32, i32, f32, u32, u32, u32, u32
        )
    ))
    .goes_by_address(&[0x00cf_1510])
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_e4b0_wakes_the_bodies_and_collects_the_constraints_to_check(e))
    .run()
    .assert_same();
}

#[test]
fn simulation_internal_activate_island() {
    Diff::new(entry!(
        0x00cb_5100,
        world_simulation::internal_activate_island(Ptr, Ptr, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_activating_moves_the_island_tags_the_entities_and_fronts_a_larger_island(e),
        1 => prepare_activating_stops_when_the_first_entity_left_the_island(e),
        2 => prepare_activating_with_the_flag_merges_with_a_small_sparse_island(e, 0),
        3 => prepare_activating_with_the_flag_merges_with_a_small_sparse_island(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn simulation_collide_entities_needing_psi_collision_detection_narrow_phase_toi_only() {
    Diff::new(entry!(0x00d0_de70, world_simulation::collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(Ptr<HkpContinuousSimulation>, u32, u32)))
       .goes_by_address(SIMULATION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_de70_processes_the_entries_the_toi_pass_left_to_the_psi_pass(e))
       .goes_by_address(&[0x00cb_1fe0, 0x00cb_1930, 0x00cb_1870, 0x00cb_1a60])
       .run().assert_same();
}

#[test]
fn simulation_replace_motion_object() {
    Diff::new(entry!(
        0x00cb_4230,
        world_simulation::replace_motion_object(Ptr, u32, u32, u32, Ptr)
    ))
    .goes_by_address(&[0x00c8_6610, 0x00c8_6660, 0x00cf_1d50])
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .goes_by_address(&[0x00d1_dfa0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_replace_motion_object_to_fixed_freezes_the_state_and_keeps_the_old_motion(e, 0)
        }
        1 => {
            prepare_replace_motion_object_to_fixed_freezes_the_state_and_keeps_the_old_motion(e, 1)
        }
        2 => {
            prepare_replace_motion_object_to_fixed_freezes_the_state_and_keeps_the_old_motion(e, 2)
        }
        3 => prepare_replace_motion_object_to_keyframed_hands_on_the_saved_motion(e),
        4 => prepare_replace_motion_object_to_dynamic_restores_or_rebuilds(e, 0),
        5 => prepare_replace_motion_object_to_dynamic_restores_or_rebuilds(e, 1),
        6 => prepare_replace_motion_object_to_dynamic_restores_or_rebuilds(e, 2),
        7 => prepare_replace_motion_object_to_dynamic_restores_or_rebuilds(e, 3),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c8_6430])
    .run()
    .assert_same();
}

#[test]
fn simulation_set_rigid_body_motion_type() {
    Diff::new(entry!(
        0x00cb_6f70,
        world_simulation::set_rigid_body_motion_type(Ptr, u32, u32, u32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .goes_by_address(&[0x00c9_c860, 0x00cf_1d50])
    .goes_by_address(&[0x00d0_8210, 0x00d0_8260])
    .goes_by_address(&[0x00cf_9c60])
    .goes_by_address(&[0x00cb_3ee0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_rigid_body_motion_type_without_leaving_fixedness(e, 0),
        1 => prepare_set_rigid_body_motion_type_without_leaving_fixedness(e, 1),
        2 => prepare_set_rigid_body_motion_type_without_leaving_fixedness(e, 2),
        3 => prepare_set_rigid_body_motion_type_without_leaving_fixedness(e, 3),
        4 => prepare_set_rigid_body_motion_type_without_leaving_fixedness(e, 4),
        5 => prepare_set_rigid_body_motion_type_to_fixed_runs_the_whole_sequence(e),
        6 => prepare_set_rigid_body_motion_type_from_fixed_merges_with_the_partners(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cf_f290])
    .run()
    .assert_same();
}

#[test]
fn simulation_simulate_toi() {
    Diff::new(entry!(
        0x00d1_00a0,
        world_simulation::simulate_toi(Ptr<HkpContinuousSimulation>, u32, u32, f32, f32)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[0x00cf_a6e0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_d100a0_does_nothing_more_when_the_manager_answers_1(e),
        1 => prepare_d100a0_sets_up_the_solver_and_runs_the_localized_solve(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00d8_81d0])
    .run()
    .assert_same();
}

#[test]
fn simulation_internal_merge_two_islands() {
    Diff::new(entry!(
        0x00cb_4c60,
        world_simulation::internal_merge_two_islands(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(SIMULATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .goes_by_address(&[0x00d0_7180])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_merging_moves_the_entities_words_and_constraints_into_the_bigger_island(e),
        1 => prepare_merging_equal_islands_keeps_the_one_with_the_lower_index(e),
        2 => prepare_merging_activates_the_inactive_island_first_when_the_other_is_active(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00cf_f290])
    .run()
    .assert_same();
}

#[test]
fn simulation_hk_ls_localized_solve_toi() {
    Diff::new(entry!(0x00d0_f300, world_simulation::hk_ls_localized_solve_toi(u32, u32, u32, u32, u32, u32, u32, f32) -> u32))
       .goes_by_address(&[0x00d8_8340, 0x00cf_1510, 0x00cf_1b10])
       .goes_by_address(SIMULATION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .goes_by_address(&[0x00d8_8670, 0x00d8_8470, 0x00d8_8760, 0x00d8_8580])
            .setup(|e,c:&Case|match c.word(0){0=>prepare_f300_only_updates_the_motion_states_when_the_manager_has_nothing_to_solve(e),
1=>prepare_f300_solves_with_the_bodies_the_manager_gave(e),
2=>prepare_f300_freezes_the_whole_island_when_the_solver_refuses_and_the_manager_says_2(e),
_=>unreachable!(),
})
       .run().assert_same();
}
