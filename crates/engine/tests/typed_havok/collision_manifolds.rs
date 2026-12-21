use collision_manifolds::{
    HkpCollisionDispatcher, HkpConvexTransformShape, HkpConvexTranslateShape,
};
use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::collision_manifolds;
use std::{cell::RefCell, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ADD_REFERENCE: u32 = 0x00c9_0510;
const AGENT2_FUNC: u32 = 0x9a0;
const AGENT2_FUNCS_SIZE: u32 = 0x14;
const AGENT2_TYPES: u32 = 0x1a0;
const AGENT3_FUNC: u32 = 0x16b0;
const AGENT3_TYPES_PRED: u32 = 0x12b0;
const AGENTS: u32 = 0x0c;
const AGENTS_INLINE: u32 = 0x18;
const AGENT_FUNCTION: u32 = 0x0900_0040;
const AGENT_TABLE: u32 = 0x0032_0000;
const ALLOCATE_SLOT: u32 = 0x0900_0001;
const ALLOCATOR: u32 = 0x0030_2000;
const ALLOCATOR_VTABLE: u32 = 0x0200_0000;
const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
const ARRAY_REDUCE: u32 = 0x00c9_09d0;
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const CD_MOTION: u32 = 0x08;
const CD_PARENT: u32 = 0x0c;
const CD_SHAPE_KEY: u32 = 0x04;
const CHILD_VTABLE: u32 = 0x0200_0000;
const CI_SQRT: u32 = 0x00ec_6040;
const COLLECTOR_VTABLE: u32 = 0x0200_0200;
const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3f40;
const CONSTRAINT_INSTANCE_SET_PRIORITY: u32 = 0x00cf_3070;
const CONSTRUCTOR_CALLEES: [u32; 3] = [
    CONTACT_CONSTRAINT_DATA_CONSTRUCT,
    CONSTRAINT_INSTANCE_CONSTRUCT,
    CONSTRAINT_INSTANCE_SET_PRIORITY,
];
const CONTACT_CONSTRAINT_DATA_CONSTRUCT: u32 = 0x00d9_2f20;
const CREATE_FUNCTION: u32 = 0x0900_0053;
const DISPATCHER: u32 = 0x0031_0000;
const DISPATCHER_MEMORY_ROUTER: u32 = 0x00c8_5750;
const FAKE_BASE: u32 = 0x7000_0000;
const FAKE_CAST: u32 = 0x7000_0105;
const FAKE_CLEANUP: u32 = 0x7000_0107;
const FAKE_CLOSEST: u32 = 0x7000_0104;
const FAKE_CREATE: u32 = 0x7000_0200;
const FAKE_DELETE: u32 = 0x7000_0008;
const FAKE_DESTRUCTOR: u32 = 0x7000_0100;
const FAKE_FREE: u32 = 0x7000_0010;
const FAKE_PENETRATIONS: u32 = 0x7000_0103;
const FAKE_PROCESS: u32 = 0x7000_0106;
const FAKE_STATIC_CAST: u32 = 0x7000_020c;
const FAKE_STATIC_CLOSEST: u32 = 0x7000_0208;
const FAKE_STATIC_PENETRATIONS: u32 = 0x7000_0204;
const FIVE_DOUBLE: u32 = 0x0102_0998;
const FIVE_THOUSANDTHS_DOUBLE: u32 = 0x0102_3b88;
const FLIPPED_CAST_VTABLE: u32 = 0x010c_e80c;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FREE_BLOCK_HANDLER: u32 = 0x0200_0100;
const FREE_BUFFER_HANDLER: u32 = 0x0200_0104;
const FREE_SLOT: u32 = 0x0900_0002;
const FUNCTIONS: u32 = 0x9a0;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const GET_SHAPE_TYPE_NAME: u32 = 0x00d4_64f0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HAS_ALTERNATE_TYPE: u32 = 0x110;
const KEEP_CONTACT_FLOAT_A: u32 = 0x010c_c78c;
const KEEP_CONTACT_FLOAT_B: u32 = 0x010c_c788;
const LARGE_FLOAT: u32 = 0x0104_da48;
const MANAGER_SLOT_14: u32 = 0x0d00_0300;
const MANAGER_VTABLE: u32 = 0x0d00_0200;
const MAX_FLOAT: u32 = 0x0104_da48;
const MEMSET: u32 = 0x00ec_61c0;
const MINUS_FORTY_TWO_HUNDREDTHS_DOUBLE: u32 = 0x010c_c760;
const MINUS_HALF_DOUBLE: u32 = 0x0101_1598;
const MINUS_HALF_FLOAT: u32 = 0x0102_295c;
const MINUS_HUGE_DOUBLE: u32 = 0x010c_c780;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FIFTH: u32 = 0x010c_c8d8;
const MINUS_ONE_FIFTH_FLOAT: u32 = 0x0104_f52c;
const MINUS_QUARTER_FLOAT: u32 = 0x0104_fd68;
const MINUS_SIX_TENTHS_DOUBLE: u32 = 0x010c_c768;
const MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE: u32 = 0x010c_c770;
const MINUS_THREE_TENTHS_DOUBLE: u32 = 0x010c_c778;
const MINUS_TWO_DOUBLE: u32 = 0x0106_d4c8;
const MINUS_TWO_FIFTHS_FLOAT: u32 = 0x0104_fd30;
const MONITOR_SLOT: u32 = 0x0126_835c;
const MOTION_STATE_COPY: u32 = 0x00d4_31b0;
const NOT_OWNED: u32 = 0x8000_0001;
const NO_BEST_TIME: u32 = 0x0104_da48;
const OBJECT_SLOT: u32 = 0x0900_0054;
const ONE_OVER_128: u32 = 0x010c_c8d0;
const ONE_TWENTY_EIGHT: u32 = 0x0102_e430;
const OPTIMIZE_CAPACITY: u32 = 0x00d9_2740;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const OWNER_SLOT_10: u32 = 0x0d00_0100;
const OWNER_SLOT_14: u32 = 0x0d00_0120;
const OWNER_SLOT_C: u32 = 0x0d00_0110;
const OWNER_VTABLE: u32 = 0x0d00_0000;
const PASS_FUNCTION: u32 = 0x0900_0050;
const PATH_SIGN_MASK: u32 = 0x010c_44d0;
const PREPARE_FUNCTION: u32 = 0x0900_0051;
const PROCESS_FUNCTION: u32 = 0x0900_0052;
const PROFILE_SLOT: u32 = 0x0126_835c;
const QUATERNION_SET_MUL: u32 = 0x00c6_6320;
const REGISTER_AGENT: u32 = 0x00cf_bbe0;
const REGISTER_DEFAULT_AGENT3: u32 = 0x00d9_23b0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const REPORT_ARRAY_HANDLER: u32 = 0x0200_0214;
const REPORT_FACTORY_HANDLER: u32 = 0x0200_0210;
const ROUTER: u32 = 0x0030_1000;
const SECTOR_SIZE: u32 = 0x200;
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
const SIGN_MASK: u32 = 0x010c_4c00;
const SKIP_CREATE: u32 = 0x0126_9200;
const SLOT_AABB: u32 = 0x1c;
const SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
const SLOT_CAST_RAY: u32 = 0x20;
const SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
const SLOT_CENTRE: u32 = 0x44;
const SLOT_COLLISION_SPHERES: u32 = 0x30;
const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
const SLOT_FIRST_VERTEX: u32 = 0x34;
const SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;
const SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
const SPHERE_ALLOCATOR_VTABLE: u32 = 0x0030_3000;
const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
const SPHERE_RADIUS: u32 = 0x10;
const SPHERE_TYPE: u32 = 0x0c;
const STRING_SNPRINTF: u32 = 0x00cb_0f60;
const SWEPT_LERP2: u32 = 0x00cf_1510;
const TABLE_AGENT: u32 = 0x1a0;
const TABLE_PREDICTIVE: u32 = 0x5a0;
const TINY: u32 = 0x0109_cc78;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TRANSFORM: u32 = 0x20;
const TRANSFORM_CHILD_VTABLE: u32 = 0x0200_0000;
const TRANSFORM_FAKE_BASE: u32 = 0x7000_0000;
const TRANSFORM_OUT_SHAPE_KEYS: u32 = 0x20;
const TRANSFORM_OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const TRANSFORM_PROFILE_SLOT: u32 = 0x0126_835c;
const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;
const TRANSFORM_SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
const TRANSFORM_SLOT_CAST_RAY: u32 = 0x20;
const TRANSFORM_SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
const TRANSFORM_SLOT_CENTRE: u32 = 0x44;
const TRANSFORM_SLOT_COLLISION_SPHERES: u32 = 0x30;
const TRANSFORM_SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
const TRANSFORM_SLOT_FIRST_VERTEX: u32 = 0x34;
const TRANSFORM_SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;
const TRANSFORM_SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
const TRANSFORM_SLOT_SUPPORTING_VERTEX: u32 = 0x38;
const TRANSFORM_TLS_GET_VALUE: u32 = 0x00fd_f044;
const TRANSLATE_TLS_GET_VALUE: u32 = 0x00fd_f044;
const TRANSLATION: u32 = 0x20;
const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
const UNSET_DISTANCE: u32 = 0x0104_e148;
const UNSET_PRIORITY: u8 = 100;
const UPDATE_FATHER_OF_MOVED_ATOM: u32 = 0x00d2_75a0;
const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
const COLLISION_CALLS: &[u32] = &[
    0x00c6_6320,
    0x00c7_f700,
    0x00c8_5750,
    0x00c9_0940,
    0x00cb_2240,
    0x00cb_22f0,
    0x00cd_1e20,
    0x00cd_8160,
    0x00cf_3070,
    0x00cf_3f40,
    0x00cf_b080,
    0x00cf_b2a0,
    0x00cf_b510,
    0x00cf_bb40,
    0x00cf_bbe0,
    0x00cf_d7d0,
    0x00cf_d950,
    0x00cf_e020,
    0x00cf_e1d0,
    0x00cf_e820,
    0x00cf_eca0,
    0x00d0_6f80,
    0x00d2_75a0,
    0x00d4_43e0,
    0x00d4_46f0,
    0x00d4_47f0,
    0x00d9_2740,
    0x00ec_6040,
    0x00ec_61c0,
];

type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(addr + 4 * lane as u32, value);
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
}
type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Calls = Rc<RefCell<Vec<Vec<u32>>>>;
type Cast = (Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>);
type ContactPointSeen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
type Seens = Rc<RefCell<Vec<Seen>>>;
type Snapshots = Rc<RefCell<Vec<Snapshot>>>;
struct TransformScene {
    body: u32,
}
#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    address: u32,
    args: Vec<u32>,

    words: Vec<u32>,

    first: Vec<u32>,
    second: Vec<u32>,
    pending: f32,
    vector: Vec<f32>,
}
struct Process {
    dispatcher: u32,
    ctx: u32,
    third: u32,
    bodies: [u32; 2],
    log: CallLog,
}
#[derive(Debug, Clone, PartialEq)]
struct Seen {
    words: Vec<u32>,
    radius: f32,
    key: u32,
    parent: u32,
    motion: u32,
    points: [Vec4; 3],
}
struct World {
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    agent: u32,
}
struct Manager {
    mgr: u32,
    atom: u32,
    body_b: u32,
    owner: u32,
}
fn install_allocator(e: &mut Engine) -> (Calls, Calls) {
    e.put_vtable(
        ALLOCATOR_VTABLE,
        &[0, 0, FREE_BLOCK_HANDLER, 0, FREE_BUFFER_HANDLER],
    );
    let allocator = e.mem.alloc(4);
    e.mem.set_u32(allocator, ALLOCATOR_VTABLE);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.mem.set_u32(router + 0x14, allocator);
    e.register_double(DISPATCHER_MEMORY_ROUTER, move |_, _| ret(router));
    let blocks: Calls = Rc::default();
    let buffers: Calls = Rc::default();
    let log = blocks.clone();
    e.register_double(FREE_BLOCK_HANDLER, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let log = buffers.clone();
    e.register_double(FREE_BUFFER_HANDLER, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    (blocks, buffers)
}

fn ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn agent2_funcs(e: &mut Engine, predictive: bool) -> Ptr {
    let funcs = e.mem.alloc(0x14);
    for (index, value) in [0x11u32, 0x22, 0x33, 0x44].into_iter().enumerate() {
        e.mem.set_u32(funcs + 4 * index as u32, value);
    }
    e.mem.set_u8(funcs + 0x11, predictive as u8);
    Ptr::new(funcs)
}

fn set_flip_constants(e: &mut Engine) {
    e.map(MAX_FLOAT & !0xfff, 0x1000);
    e.mem.set_f32(MAX_FLOAT, f32::from_bits(0x7f7f_ffee));
}

fn record_cast(
    log: &Rc<RefCell<Vec<Cast>>>,
    first: usize,
) -> impl FnMut(&mut Engine, &[u32]) -> Ret + 'static {
    let log = Rc::clone(log);
    move |e, a| {
        let words = |at: u32, count: u32| -> Vec<u32> {
            if at == 0 {
                return vec![];
            }
            (0..count).map(|i| e.mem.u32(at + 4 * i)).collect()
        };
        let copy = words(a[first], 0x1c);
        let one = words(a[first + 1], 9);
        let two = words(a[first + 2], 9);
        log.borrow_mut().push((a.to_vec(), copy, one, two));
        Ret::default()
    }
}

fn contact_new_log() -> EventLog {
    Rc::new(RefCell::new(Vec::new()))
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
}

fn inheritance_array(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    entries: &[(u32, u32)],
    capacity: u32,
) {
    let data = e.mem.alloc(8 * capacity);
    for (index, (primary, alternate)) in entries.iter().enumerate() {
        e.mem.set_u32(data + 8 * index as u32, *primary);
        e.mem.set_u32(data + 8 * index as u32 + 4, *alternate);
    }
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceData, data);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceSize,
        entries.len() as i32,
    );
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        capacity,
    );
}

fn new_log() -> CallLog {
    Rc::new(RefCell::new(Vec::new()))
}

fn monitor_stream(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x100);
    e.mem.set_u32(stream + 4, stream + 0x40);
    e.mem.set_u32(stream + 0xc, stream + 0xf0);
    e.mem.set_u32(MONITOR_SLOT, 5);
    e.register_double(TLS_GET_VALUE, move |_, a| {
        assert_eq!(a[0], 5);
        Ret {
            eax: stream,
            ..Ret::default()
        }
    });
    stream
}

fn priority_world(e: &mut Engine) -> (u32, u32, u32) {
    let world = e.mem.alloc(0x100);
    let tables = e.mem.alloc(0x2100);
    e.mem.set_u32(world + 0x80, tables);
    let body_a = e.mem.alloc(0x80);
    let body_b = e.mem.alloc(0x80);
    e.mem.set_u8(body_a + 0x2a, 0xff);
    e.mem.set_u8(body_b + 0x2a, 3);

    e.mem.set_u8(tables + 0x1bb0 - 7, 2);
    e.mem.set_u16(tables + 0x80 + 0x1c5c, 0x4455);
    (world, body_a, body_b)
}

fn typed_body(e: &mut Engine, kind: u32) -> u32 {
    let shape = e.mem.alloc(0x20);
    e.mem.set_u32(shape + 0xc, kind);
    let body = e.mem.alloc(0x10);
    e.mem.set_u32(body, shape);
    body
}

fn shape_with_inline_child(e: &mut Engine) -> u32 {
    transform_shape(e);
    let block = e.mem.alloc(0x80);
    e.mem.set_u32(block + 0x18, block + 0x60);
    e.mem.set_u32(block + 0x1c, 0x1234);
    e.mem.set_u32(block + 0x60, TRANSFORM_CHILD_VTABLE);
    block
}

fn transform_shape(e: &mut Engine) -> (Ptr<HkpConvexTransformShape>, u32) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
    let slots: Vec<u32> = (0..24).map(|index| transform_fake(4 * index)).collect();
    e.put_vtable(TRANSFORM_CHILD_VTABLE, &slots);
    let child = e.mem.alloc(0x40);
    e.mem.set_u32(child, TRANSFORM_CHILD_VTABLE);
    let this = e.new_object::<HkpConvexTransformShape>();
    e.set(this, HkpConvexTransformShape::m_childShape, child);
    let base = this.addr() + TRANSFORM;
    store_vec(e, base, [0.0, 1.0, 0.0, 0.0]);
    store_vec(e, base + 0x10, [-1.0, 0.0, 0.0, 0.0]);
    store_vec(e, base + 0x20, [0.0, 0.0, 1.0, 0.0]);
    store_vec(e, base + 0x30, [10.0, 20.0, 30.0, 0.0]);
    e.call_log = Some(vec![]);
    (this, child)
}

fn transform_fake(slot: u32) -> u32 {
    TRANSFORM_FAKE_BASE + slot
}

fn make_entry(e: &mut Engine, kind: u8) -> u32 {
    let entry = e.mem.alloc(0x80);
    e.mem.set_u8(entry, kind);
    e.mem.set_u8(entry + 1, 1);
    entry
}

fn base_engine(e: &mut Engine) -> ContactPointSeen {
    e.map(0x0102_e000, 0x1000);
    e.map(0x0109_c000, 0x1000);
    e.map(0x010c_c000, 0x1000);
    e.map(0x0101_1000, 0x1000);
    e.set_global(ONE_TWENTY_EIGHT, 128.0f64);
    e.set_global(ONE_OVER_128, 0.0078125f64);
    e.set_global(MINUS_ONE_FIFTH, -0.2f64);
    e.set_global(TINY, 1e-10f64);
    e.set_global(FLOAT_ZERO, 0.0f32);
    let seen: ContactPointSeen = Rc::new(RefCell::new(Vec::new()));
    e.put_vtable(
        OWNER_VTABLE,
        &[0, 0, 0, OWNER_SLOT_C, OWNER_SLOT_10, OWNER_SLOT_14],
    );
    e.put_vtable(MANAGER_VTABLE, &[0, 0, 0, 0, 0, MANAGER_SLOT_14]);
    for address in [OWNER_SLOT_10, OWNER_SLOT_C, OWNER_SLOT_14, MANAGER_SLOT_14] {
        contact_point_record(e, &seen, address, Ret::default());
    }
    seen
}

fn contact_point_record(e: &mut Engine, seen: &ContactPointSeen, address: u32, answer: Ret) {
    let seen = Rc::clone(seen);
    e.register_double(address, move |_, a| {
        seen.borrow_mut().push((address, a.to_vec()));
        answer
    });
}

fn record(e: &mut Engine, log: &CallLog, address: u32, result: u32) {
    let log = Rc::clone(log);
    e.register_double(address, move |_, a| {
        log.borrow_mut().push((address, a.to_vec()));
        Ret {
            eax: result,
            ..Ret::default()
        }
    });
}

fn node(e: &mut Engine, id: u32, next: u32) -> u32 {
    let node = e.mem.alloc(0x400);
    e.mem.set_u32(node + 4, id);
    e.mem.set_u32(node + 0xc, next);
    e.mem.set_i8(node + 0x10, 0x20);
    node
}

fn agent3_funcs(e: &mut Engine, predictive: bool, ignore_symmetric: bool, reuse: bool) -> Ptr {
    let funcs = e.mem.alloc(0x40);
    e.mem.set_u32(funcs, 0x1111);
    e.mem.set_u8(funcs + 0x30, predictive as u8);
    e.mem.set_u8(funcs + 0x31, ignore_symmetric as u8);
    e.mem.set_u8(funcs + 0x32, reuse as u8);
    Ptr::new(funcs)
}

fn atom_with_points(e: &mut Engine, count: u16) -> u32 {
    let atom = e.mem.alloc(0x200);
    e.mem.set_u16(atom + 4, count);
    e.mem.set_u16(atom + 6, 3);
    e.mem.set_u8(atom + 10, 6);
    for point in 0..3 {
        for lane in 0..8 {
            e.mem
                .set_u32(atom + 0x30 + 0x20 * point + 4 * lane, 0x1000 * point + lane);
        }
        e.mem.set_u32(atom + 0x90 + 6 * point, 0xa0a0_a0a0 + point);
    }
    atom
}

fn make_track(e: &mut Engine, sectors: &[u32], used: u32, capacity_word: u32) -> u32 {
    let track = e.mem.alloc(0x20);
    let data = e.mem.alloc(4 * sectors.len().max(1) as u32);
    for (index, sector) in sectors.iter().enumerate() {
        e.mem.set_u32(data + 4 * index as u32, *sector);
    }
    e.mem.set_u32(track, used);
    e.mem.set_u32(track + 4, data);
    e.mem.set_u32(track + 8, sectors.len() as u32);
    e.mem.set_u32(track + 0xc, capacity_word);
    track
}

fn quality_constants(e: &mut Engine) {
    e.set_global(HALF_DOUBLE, 0.5f64);
    e.set_global(MINUS_TWO_DOUBLE, -2.0f64);
    e.set_global(MINUS_ONE_DOUBLE, -1.0f64);
    e.set_global(MINUS_HALF_DOUBLE, -0.5f64);
    e.set_global(MINUS_THREE_TENTHS_DOUBLE, -0.3f32 as f64);
    e.set_global(FIVE_DOUBLE, 5.0f64);
    e.set_global(FIVE_THOUSANDTHS_DOUBLE, 0.005f32 as f64);
    e.set_global(MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE, -0.3499999940395355f64);
    e.set_global(MINUS_SIX_TENTHS_DOUBLE, -0.5999999940395355f64);
    e.set_global(MINUS_FORTY_TWO_HUNDREDTHS_DOUBLE, -0.41999998867511756f64);
    e.set_global(MINUS_HUGE_DOUBLE, -4.999999990253224e18f64);
    e.set_global(LARGE_FLOAT, f32::from_bits(0x7f7f_ffee));
    e.set_global(KEEP_CONTACT_FLOAT_A, f32::from_bits(0xe02d_78ec));
    e.set_global(KEEP_CONTACT_FLOAT_B, f32::from_bits(0xdf0a_c723));
    e.set_global(MINUS_HALF_FLOAT, -0.5f32);
    e.set_global(MINUS_QUARTER_FLOAT, -0.25f32);
    e.set_global(MINUS_TWO_FIFTHS_FLOAT, f32::from_bits(0xbecc_cccd));
    e.set_global(MINUS_ONE_FIFTH_FLOAT, f32::from_bits(0xbe4c_cccd));
}

fn profile_stream(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x40);
    e.mem.set_u32(stream + 4, stream + 0x20);
    // RDTSC records hold the host clock; compare the full-stream branch instead.
    e.mem.set_u32(stream + 0xc, stream + 0x20);
    e.set_global(PROFILE_SLOT, 3u32);
    e.register_double(TRANSLATE_TLS_GET_VALUE, move |_, _| translate_ret(stream));
    stream
}

fn translate_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn make_slot_object(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + 0x18, OBJECT_SLOT);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, vtable);
    object
}

fn vector_at(e: &mut Engine, v: Vec4) -> u32 {
    let address = e.mem.alloc(0x10);
    store_vec(e, address, v);
    address
}

fn install_router(e: &mut Engine, log: &CallLog) -> u32 {
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
    e.mem.set_u32(vtable + 8, FREE_SLOT);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(DISPATCHER_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.register_double(ALLOCATE_SLOT, |e, a| Ret {
        eax: e.mem.alloc(a[1]),
        ..Ret::default()
    });
    record(e, log, FREE_SLOT, 0);
    allocator
}

fn appender(e: &mut Engine) {
    e.register_double(FAKE_PROCESS, |e, a| {
        let output = a[4];
        let at = e.mem.u32(output);
        store_vec(e, at, [1.0, 2.0, 3.0, 4.0]);
        store_vec(e, at + 0x10, [0.5, 0.0, 0.0, 2.0]);
        e.mem.set_u32(output, at + 0x30);
        e.mem.set_f32(output + 0x3030, 9.0);
        Ret::default()
    });
}

fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
    let log = Rc::clone(log);
    e.register_double(address, move |_, a| {
        let mut entry = vec![address];
        entry.extend_from_slice(a);
        log.borrow_mut().push(entry);
        Ret::default()
    });
}

fn transform_scene(e: &mut Engine) -> TransformScene {
    let child = e.mem.alloc(0x40);
    e.mem.set_u32(child + 0xc, 5);
    let shape = e.mem.alloc(0x80);
    e.mem.set_u32(shape + 0xc, 0xf);
    e.mem.set_u32(shape + 0x14, child);
    store_vec(e, shape + 0x30, [0.0, 1.0, 0.0, 0.0]);
    store_vec(e, shape + 0x40, [-1.0, 0.0, 0.0, 0.0]);
    store_vec(e, shape + 0x50, [0.0, 0.0, 1.0, 0.0]);
    store_vec(e, shape + 0x60, [1.0, 2.0, 3.0, 0.0]);
    let record = e.mem.alloc(0xb0);
    store_vec(e, record, [2.0, 0.0, 0.0, 0.0]);
    store_vec(e, record + 0x10, [0.0, 3.0, 0.0, 0.0]);
    store_vec(e, record + 0x20, [0.0, 0.0, 4.0, 0.0]);
    store_vec(e, record + 0x30, [10.0, 20.0, 30.0, 0.0]);
    store_vec(e, record + 0x40, [7.0, 8.0, 9.0, 0.5]);
    store_vec(e, record + 0x50, [6.0, 5.0, 4.0, 0.25]);
    store_vec(e, record + 0x80, [5.0, 6.0, 7.0, 0.0]);
    store_vec(e, record + 0x90, [0.1, 0.2, 0.3, 0.4]);
    e.mem.set_f32(record + 0xa0, 0.75);
    let body = e.mem.alloc(0x10);
    e.mem.set_u32(body, shape);
    e.mem.set_u32(body + 8, record);
    TransformScene { body }
}

fn write_entry(e: &mut Engine, w: &Process, at: u32, (kind, flag, size): (u8, u8, u8)) {
    e.mem.set_u8(at, kind);
    e.mem.set_u8(at + 1, 1);
    e.mem.set_u8(at + 2, flag);
    e.mem.set_u8(at + 3, size);
    e.mem.set_u32(at + 8, 0x1234);
    e.mem.set_u32(at + 0x10, w.bodies[0]);
    e.mem.set_u32(at + 0x14, w.bodies[1]);
    e.mem.set_f32(at + 0x18, 1.0);
    for (lane, value) in [1.0f32, 2.0, 3.0, 20.0].into_iter().enumerate() {
        e.mem.set_f32(at + 0x20 + 4 * lane as u32, value);
    }
}

fn init_entry(e: &mut Engine, entry: u32, a: u32, b: u32, element: u16, marker: u32) {
    e.mem.set_u8(entry, 2);
    e.mem.set_u8(entry + 1, 1);
    e.mem.set_u16(entry + 4, element);
    e.mem.set_u16(entry + 6, element);
    e.mem.set_u32(entry + 8, marker);
    e.mem.set_u32(entry + 0x10, a);
    e.mem.set_u32(entry + 0x14, b);
    let a_data = e.mem.u32(a + 0x50);
    let b_data = e.mem.u32(b + 0x50);
    e.mem.set_u32(a_data + 8 * u32::from(element), entry);
    e.mem.set_u32(a_data + 8 * u32::from(element) + 4, b);
    e.mem.set_u32(b_data + 8 * u32::from(element), entry);
    e.mem.set_u32(b_data + 8 * u32::from(element) + 4, a);
}

fn world(e: &mut Engine) -> World {
    e.map(ROUTER, 0x20);
    e.mem.set_u32(ROUTER + 0x10, ALLOCATOR);
    e.map(ALLOCATOR, 8);
    e.mem.set_u32(ALLOCATOR, SPHERE_ALLOCATOR_VTABLE);
    e.put_vtable(SPHERE_ALLOCATOR_VTABLE, &[0, 0, FAKE_DELETE, 0, FAKE_FREE]);
    e.register_double(DISPATCHER_MEMORY_ROUTER, |_, _| Ret {
        eax: ROUTER,
        ..Ret::default()
    });
    e.register_double(FAKE_DELETE, |_, _| Ret::default());
    e.register_double(FAKE_FREE, |_, _| Ret::default());
    e.register_double(MOTION_STATE_COPY, |e, a| {
        let bytes = e.mem.bytes(a[1], 0x60);
        e.mem.write(a[0], &bytes);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.register_double(SPHERE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + SPHERE_RADIUS, a[1]);
        e.mem.set_u32(a[0] + SPHERE_TYPE, 1);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    e.map(DISPATCHER, 0x1000);

    e.mem.set_u8(DISPATCHER + TABLE_AGENT + (1 << 5) + 3, 2);
    e.mem
        .set_u8(DISPATCHER + TABLE_PREDICTIVE + (1 << 5) + 3, 2);
    let record = DISPATCHER + FUNCTIONS + 2 * 0x14;
    e.mem.set_u32(record, FAKE_CREATE);
    e.mem.set_u32(record + 4, FAKE_STATIC_PENETRATIONS);
    e.mem.set_u32(record + 8, FAKE_STATIC_CLOSEST);
    e.mem.set_u32(record + 12, FAKE_STATIC_CAST);
    e.put_vtable(
        AGENT_TABLE,
        &[
            FAKE_DESTRUCTOR,
            0,
            0,
            FAKE_PENETRATIONS,
            FAKE_CLOSEST,
            FAKE_CAST,
            FAKE_PROCESS,
            FAKE_CLEANUP,
        ],
    );

    let shape = e.mem.alloc(0x60);
    e.mem.set_u32(shape + 0x10, 2);
    store_vec(e, shape + 0x20, [1.0, 2.0, 3.0, 0.5]);
    store_vec(e, shape + 0x30, [4.0, 5.0, 6.0, 0.75]);
    let motion = e.mem.alloc(0xb0);
    store_vec(e, motion, [0.0, 1.0, 0.0, 0.0]);
    store_vec(e, motion + 0x10, [-1.0, 0.0, 0.0, 0.0]);
    store_vec(e, motion + 0x20, [0.0, 0.0, 1.0, 0.0]);
    store_vec(e, motion + 0x30, [10.0, 20.0, 30.0, 1.0]);
    store_vec(e, motion + 0x40, [11.0, 21.0, 31.0, 1.0]);
    store_vec(e, motion + 0x50, [12.0, 22.0, 32.0, 1.0]);
    let body_a = e.mem.alloc(0x10);
    e.mem.set_u32(body_a, shape);
    e.mem.set_u32(body_a + 8, motion);
    let shape_b = e.mem.alloc(0x20);
    e.mem.set_u32(shape_b + 0xc, 3);
    let body_b = e.mem.alloc(0x10);
    e.mem.set_u32(body_b, shape_b);
    let input = e.mem.alloc(0x20);
    e.mem.set_u32(input, DISPATCHER);
    let output = e.mem.alloc(0x3100);
    let agent_x = e.mem.alloc(8);
    e.mem.set_u32(agent_x, AGENT_TABLE);
    let agent_y = e.mem.alloc(8);
    e.mem.set_u32(agent_y, AGENT_TABLE);
    let agent = e.mem.alloc(0x40);
    e.mem.set_u32(agent, AGENT_TABLE);
    e.mem.set_u32(agent + AGENTS, agent + AGENTS_INLINE);
    e.mem.set_u32(agent + AGENTS + 4, 2);
    e.mem.set_u32(agent + AGENTS + 8, 0x8000_0004);
    e.mem.set_u32(agent + AGENTS_INLINE, 1);
    e.mem.set_u32(agent + AGENTS_INLINE + 4, agent_x);
    e.mem.set_u32(agent + AGENTS_INLINE + 8, 0);
    e.mem.set_u32(agent + AGENTS_INLINE + 12, agent_y);
    World {
        body_a,
        body_b,
        input,
        output,
        agent,
    }
}

fn process_world(e: &mut Engine) -> Process {
    let log = new_log();
    let snapshots: Snapshots = Rc::default();
    e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
    e.mem.set_u32(SKIP_CREATE, 0);
    e.mem.set_u32(UNSET_DISTANCE, 0xff7f_ffee);
    record(e, &log, TRANSFORM_SET_MUL_INVERSE_MUL, 0);
    record(e, &log, SWEPT_LERP2, 0);
    record(e, &log, PASS_FUNCTION, 0);
    record(e, &log, OBJECT_SLOT, 0);
    for address in [PROCESS_FUNCTION, PREPARE_FUNCTION, CREATE_FUNCTION] {
        snapshot(e, &snapshots, address);
    }
    let dispatcher = e.mem.alloc(0x2000);
    for (table, function) in [
        (0x16b0, CREATE_FUNCTION),
        (0x16b8, PASS_FUNCTION),
        (0x16d8, PREPARE_FUNCTION),
        (0x16dc, PROCESS_FUNCTION),
    ] {
        e.mem.set_u32(dispatcher + 0x50 + table, function);
    }
    e.mem.set_u32(dispatcher + 0xa0 + 0x16b0, CREATE_FUNCTION);
    e.mem.set_u32(dispatcher + 0xa0 + 0x16dc, PROCESS_FUNCTION);

    let motions = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
    let (a, b) = (motions[0], motions[1]);
    e.mem.set_f32(a + 0x40, 4.0);
    e.mem.set_f32(a + 0x44, 2.0);
    e.mem.set_f32(a + 0x5c, 2.0);
    e.mem.set_f32(a + 0x9c, 2.0);
    e.mem.set_f32(a + 0xa0, 3.0);
    e.mem.set_f32(b + 0x48, 1.0);
    e.mem.set_f32(b + 0x5c, 4.0);
    e.mem.set_f32(b + 0x9c, 1.0);
    e.mem.set_f32(b + 0xa0, 5.0);
    let shapes = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
    let bodies = [e.mem.alloc(0x60), e.mem.alloc(0x60)];
    for side in 0..2 {
        e.mem.set_u32(bodies[side], shapes[side]);
        e.mem.set_u32(bodies[side] + 4, 0x5b00 + side as u32);
        e.mem.set_u32(bodies[side] + 8, motions[side]);
    }
    let object = e.mem.alloc(0x40);
    let ctx = e.mem.alloc(0x100);
    e.mem.set_u32(ctx, dispatcher);
    e.mem.set_f32(ctx + 8, 1.0);
    e.mem.set_f32(ctx + 0x50, 1.0);
    e.mem.set_f32(ctx + 0x54, 0.5);
    e.mem.set_f32(ctx + 0x58, 0.25);
    e.mem.set_u32(ctx + 0x60, object);
    let third = e.mem.alloc(8);
    e.mem.set_u32(third, 0x7777);
    e.mem.set_u32(third + 4, 0x6666);
    Process {
        dispatcher,
        ctx,
        third,
        bodies,
        log,
    }
}

fn snapshot(e: &mut Engine, log: &Snapshots, address: u32) {
    let log = Rc::clone(log);
    e.register_double(address, move |e, a| {
        let words: Vec<u32> = (0..5).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
        let first = (0..4).map(|i| e.mem.u32(words[0] + 4 * i)).collect();
        let second = (0..4).map(|i| e.mem.u32(words[1] + 4 * i)).collect();
        let vector = (0..4).map(|i| e.mem.f32(a[0] + 0x70 + 4 * i)).collect();
        log.borrow_mut().push(Snapshot {
            address,
            args: a.to_vec(),
            words,
            first,
            second,
            pending: e.mem.f32(a[0] + 0x60),
            vector,
        });
        Ret::default()
    });
}

fn quality_input(e: &mut Engine, continuous: bool) -> Ptr {
    let info = e.mem.alloc(0x30);
    for (offset, value) in [
        (0u32, 10.0f32),
        (4, 0.1),
        (8, 0.5),
        (0xc, 100.0),
        (0x10, 3.0),
        (0x14, 5.0),
        (0x18, 2.0),
        (0x1c, 3.0),
    ] {
        e.mem.set_f32(info + offset, value);
    }
    for (index, priority) in [0x10u16, 0x20, 0x30, 0x40].into_iter().enumerate() {
        e.mem.set_u16(info + 0x20 + 2 * index as u32, priority);
    }
    e.mem.set_u8(info + 0x28, continuous as u8);
    e.mem.set_u8(info + 0x29, 1);
    e.mem.set_u8(info + 0x2a, 1);
    e.mem.set_u8(info + 0x2b, 1);
    Ptr::new(info)
}

fn transform_vector_at(e: &mut Engine, v: Vec4) -> u32 {
    let address = e.mem.alloc(0x10);
    store_vec(e, address, v);
    address
}

fn set_mask(e: &mut Engine, addr: u32) {
    e.map(addr & !0xfff, 0x1000);
    for (lane, bits) in [0x8000_0000u32, 0x8000_0000, 0x8000_0000, 0]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(addr + 4 * lane as u32, bits);
    }
}

fn cast_input(e: &mut Engine) -> u32 {
    let input = e.mem.alloc(0x70);
    for word in 0..0x1c {
        e.mem.set_u32(input + 4 * word, 0x100 + word);
    }
    store_vec(e, input + 0x50, [1.0, 2.0, 3.0, 4.0]);
    e.mem.set_u32(input, DISPATCHER);
    input
}

fn transform_ret(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn dispatcher(e: &mut Engine) -> Ptr<HkpCollisionDispatcher> {
    e.new_object::<HkpCollisionDispatcher>()
}

fn collector(e: &mut Engine, owned_only: bool) -> (u32, Calls, Calls) {
    e.put_vtable(
        COLLECTOR_VTABLE,
        &[0, 0, 0, REPORT_FACTORY_HANDLER, 0, REPORT_ARRAY_HANDLER],
    );
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object, COLLECTOR_VTABLE);
    e.mem.set_u8(object + 0x10, !owned_only as u8);
    let factories: Calls = Rc::default();
    let arrays: Calls = Rc::default();
    let log = factories.clone();
    e.register_double(REPORT_FACTORY_HANDLER, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let log = arrays.clone();
    e.register_double(REPORT_ARRAY_HANDLER, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    (object, factories, arrays)
}

fn install_memset(e: &mut Engine) {
    e.register_double(MEMSET, |e, a| {
        for offset in 0..a[2] {
            e.mem.set_u8(a[0] + offset, a[1] as u8);
        }
        ret(a[0])
    });
}

fn shape(e: &mut Engine) -> (Ptr<HkpConvexTranslateShape>, u32) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
    let slots: Vec<u32> = (0..24).map(|index| fake(4 * index)).collect();
    e.put_vtable(CHILD_VTABLE, &slots);
    let child = e.mem.alloc(0x40);
    e.mem.set_u32(child, CHILD_VTABLE);
    let this = e.new_object::<HkpConvexTranslateShape>();
    e.set(this, HkpConvexTranslateShape::m_childShape, child);
    store_vec(e, this.addr() + TRANSLATION, [1.0, 2.0, 3.0, 0.0]);
    e.call_log = Some(vec![]);
    (this, child)
}

fn fake(slot: u32) -> u32 {
    FAKE_BASE + slot
}

fn load_bits_of(e: &Engine, address: u32) -> [u32; 4] {
    std::array::from_fn(|lane| e.mem.u32(address + 4 * lane as u32))
}

fn make_dispatcher(e: &mut Engine, function: u32) -> u32 {
    let dispatcher = e.mem.alloc(0x1800);
    for table in [0x16b4, 0x16c8, 0x16d4] {
        e.mem.set_u32(dispatcher + 0x50 + table, function);
    }
    dispatcher
}

fn make_collidable(e: &mut Engine, pairs: &[(u32, u32)]) -> u32 {
    let collidable = e.mem.alloc(0x60);
    let data = e.mem.alloc(8 * pairs.len().max(1) as u32);
    for (index, (entry, partner)) in pairs.iter().enumerate() {
        e.mem.set_u32(data + 8 * index as u32, *entry);
        e.mem.set_u32(data + 8 * index as u32 + 4, *partner);
    }
    e.mem.set_u32(collidable + 0x50, data);
    e.mem.set_i32(collidable + 0x54, pairs.len() as i32);
    collidable
}

fn swept_entry(e: &mut Engine, w: &Process, kind: u8, flag: u8, time: f32) -> u32 {
    let entry = make_entry(e, kind);
    e.mem.set_u8(entry + 2, flag);
    e.mem.set_u8(entry + 3, 0x40);
    e.mem.set_u32(entry + 8, 0x1234);
    e.mem.set_u32(entry + 0x10, w.bodies[0]);
    e.mem.set_u32(entry + 0x14, w.bodies[1]);
    e.mem.set_f32(entry + 0x18, time);
    for (lane, value) in [1.0f32, 2.0, 3.0, 20.0].into_iter().enumerate() {
        e.mem.set_f32(entry + 0x20 + 4 * lane as u32, value);
    }
    entry
}

fn check_flipped_cast(seen: &[Cast], plain: (usize, u32), early_out: u32, output: u32) {
    assert_eq!(seen.len(), 2);
    let (words, copy, one, two) = &seen[0];
    assert_eq!(words[plain.0], plain.1);

    assert_eq!(copy[0], DISPATCHER);
    assert_eq!(copy[1], 0x101);
    assert_eq!(copy[0x1b], 0x100 + 0x1b);
    assert_eq!(f32::from_bits(copy[0x14]), -1.0);
    assert_eq!(f32::from_bits(copy[0x15]), -2.0);
    assert_eq!(f32::from_bits(copy[0x16]), -3.0);
    assert_eq!(f32::from_bits(copy[0x17]), 4.0);
    assert_eq!(one[0], FLIPPED_CAST_VTABLE);
    assert_eq!(one[1], 0x7f7f_ffee);
    assert_eq!(
        [
            f32::from_bits(one[4]),
            f32::from_bits(one[5]),
            f32::from_bits(one[6])
        ],
        [1.0, 2.0, 3.0]
    );
    assert_eq!(one[8], output);
    if early_out == 0 {
        assert!(two.is_empty());
        assert_eq!(words[words.len() - 1], 0);
    } else {
        assert_eq!(two[0], FLIPPED_CAST_VTABLE);
        assert_eq!(two[1], 0x7f7f_ffee);
        assert_eq!(f32::from_bits(two[7]), 4.0);
        assert_eq!(two[8], early_out);
    }
}

fn manager(e: &mut Engine, count: u16) -> Manager {
    let mgr = e.mem.alloc(0x100);
    let atom = e.mem.alloc(0x400);
    let (body_a, body_b) = (e.mem.alloc(0x300), e.mem.alloc(0x300));
    let owner = e.mem.alloc(0x40);
    e.mem.set_u32(owner, OWNER_VTABLE);
    e.mem.set_u32(mgr, MANAGER_VTABLE);
    e.mem.set_u32(mgr + 0xc, 0x7001);
    e.mem.set_u32(mgr + 0x58, body_a);
    e.mem.set_u32(mgr + 0x5c, body_b);
    e.mem.set_u32(mgr + 0x3c, atom);
    e.mem.set_u16(atom + 2, 0x200);
    e.mem.set_u16(atom + 4, count);
    e.mem.set_u16(atom + 6, 4);
    e.mem.set_u8(atom + 0xa, 0x10);
    e.mem.set_u16(atom + 0xc, 10);
    let table = e.mem.alloc(8);
    e.mem.write(table, &[0, 1, 2, 0xff, 0xff, 0xff, 0xff, 0xff]);
    e.mem.set_u32(mgr + 0x20, table);
    e.mem.set_u32(mgr + 0x24, 3);
    e.mem.set_u32(mgr + 0x28, 8);
    Manager {
        mgr,
        atom,
        body_b,
        owner,
    }
}

fn transform_profile_stream(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x40);
    e.mem.set_u32(stream + 4, stream + 0x20);
    // RDTSC records hold the host clock; compare the full-stream branch instead.
    e.mem.set_u32(stream + 0xc, stream + 0x20);
    e.set_global(TRANSFORM_PROFILE_SLOT, 3u32);
    e.register_double(TRANSFORM_TLS_GET_VALUE, move |_, _| transform_ret(stream));
    stream
}

fn recorder(
    log: &Seens,
    cd_index: usize,
    stop_at: Option<usize>,
) -> impl FnMut(&mut Engine, &[u32]) -> Ret + 'static {
    let log = Rc::clone(log);
    move |e, a| {
        let cd = a[cd_index];
        let shape = e.mem.u32(cd);
        let motion = e.mem.u32(cd + CD_MOTION);
        log.borrow_mut().push(Seen {
            words: a.to_vec(),
            radius: e.mem.f32(shape + 0x10),
            key: e.mem.u32(cd + CD_SHAPE_KEY),
            parent: e.mem.u32(cd + CD_PARENT),
            motion,
            points: [
                load_vec(e, motion + 0x30),
                load_vec(e, motion + 0x40),
                load_vec(e, motion + 0x50),
            ],
        });
        if let Some(word) = stop_at {
            e.mem.set_u8(a[word] + 4, 1);
        }
        Ret::default()
    }
}

fn dispatcher_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x0200_0000, 0x1000);
}

fn prepare_copy_and_relink_moves_an_entry_into_a_new_slot(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let sector = e.mem.alloc(0x200);
    let other = e.mem.alloc(0x200);
    let a = make_collidable(e, &[(0, 0)]);
    let b = make_collidable(e, &[(0, 0)]);
    init_entry(e, other, a, b, 0, 0xcc);
    let track = make_track(e, &[sector], 0x80, 0x8001);
    args![track, other].to_vec()
}

fn prepare_inline_process_agent_counts_every_entry_it_passes_on(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let w = process_world(e);
    let counter = e.mem.alloc(4);
    let entry = swept_entry(e, &w, 4, 1, 1.0);
    let silent = swept_entry(e, &w, 4, 0, 1.0);
    if stage == 0 {
        return args![entry, w.ctx, counter, w.third].to_vec();
    }

    e.call(0x00cf_e370, &args![entry, w.ctx, counter, w.third]);
    if stage == 1 {
        return args![silent, w.ctx, counter, w.third].to_vec();
    }

    e.call(0x00cf_e370, &args![silent, w.ctx, counter, w.third]);

    let plain = swept_entry(e, &w, 2, 1, 1.0);
    args![plain, w.ctx, counter, w.third].to_vec()
}

fn prepare_centre_is_moved_by_the_translation(e: &mut Engine) -> Vec<u32> {
    let (this, _) = shape(e);
    e.register_double(fake(SLOT_CENTRE), |e, a| {
        store_vec(e, a[1], [0.5, 0.5, 0.5, 0.25]);
        Ret::default()
    });
    let out = e.mem.alloc(0x10);
    args![this, out].to_vec()
}

fn prepare_first_vertex_is_moved_by_the_translation(e: &mut Engine) -> Vec<u32> {
    let (this, _) = shape(e);
    e.register_double(fake(SLOT_FIRST_VERTEX), |e, a| {
        store_vec(e, a[1], [-1.0, -2.0, -3.0, 1.0]);
        Ret::default()
    });
    let out = e.mem.alloc(0x10);
    args![this, out].to_vec()
}

fn prepare_supporting_vertex_is_moved_by_the_translation(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = shape(e);
    e.register_double(fake(SLOT_SUPPORTING_VERTEX), |e, a| {
        store_vec(e, a[2], [10.0, 20.0, 30.0, 0.5]);
        Ret::default()
    });
    let direction = vector_at(e, [1.0, 0.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x10);
    args![this, direction, out].to_vec()
}

fn prepare_flipped_linear_cast_copies_the_input_with_a_negated_path(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = world(e);
    set_flip_constants(e);
    set_mask(e, PATH_SIGN_MASK);
    let input = cast_input(e);
    let (plain, multi) = (w.body_b, w.body_a);
    let seen = Rc::default();
    e.register_double(FAKE_STATIC_CAST, record_cast(&seen, 2));
    if stage == 0 {
        return args![plain, multi, input, w.output, 0u32].to_vec();
    }

    e.call(0x00d4_4e60, &args![plain, multi, input, w.output, 0u32]);
    check_flipped_cast(&seen.borrow(), (1, plain), 0, w.output);
    let seen2 = Rc::default();
    e.register_double(FAKE_STATIC_CAST, record_cast(&seen2, 2));
    args![plain, multi, input, w.output, 0x99u32].to_vec()
}

fn prepare_flipped_process_collision_flips_the_new_points_and_the_toi_state(
    e: &mut Engine,
) -> Vec<u32> {
    let w = world(e);
    set_mask(e, SIGN_MASK);

    let out = w.output;
    e.mem.set_u32(out, out + 0x30);
    e.mem.set_f32(out + 0x3030, 1.0);
    store_vec(e, out + 0x3020, [1.0, 2.0, 3.0, 4.0]);
    e.mem.set_u8(out + 0x3048, 1);
    e.mem.set_u8(out + 0x3049, 2);
    e.mem.set_u8(out + 0x304a, 0x12);
    for (i, half) in [0x1111u16, 0x2222, 0x3333, 0x4444].into_iter().enumerate() {
        e.mem.set_u16(out + 0x3040 + 2 * i as u32, half);
    }
    appender(e);

    let (plain, multi) = (w.body_b, w.body_a);
    args![w.agent, plain, multi, w.input, out].to_vec()
}

fn prepare_flipped_process_collision_exchanges_two_more_halfwords_for_twos(
    e: &mut Engine,
) -> Vec<u32> {
    let w = world(e);
    set_mask(e, SIGN_MASK);
    let out = w.output;
    e.mem.set_u32(out, out + 0x30);
    e.mem.set_f32(out + 0x3030, 1.0);
    e.mem.set_u8(out + 0x3048, 2);
    e.mem.set_u8(out + 0x3049, 2);
    for (i, half) in [0x1111u16, 0x2222, 0x3333, 0x4444].into_iter().enumerate() {
        e.mem.set_u16(out + 0x3040 + 2 * i as u32, half);
    }
    appender(e);
    let (plain, multi) = (w.body_b, w.body_a);
    args![w.agent, plain, multi, w.input, out].to_vec()
}

fn prepare_flipped_process_collision_leaves_the_state_alone_when_the_float_is_unchanged(
    e: &mut Engine,
) -> Vec<u32> {
    let w = world(e);
    set_mask(e, SIGN_MASK);
    let out = w.output;
    e.mem.set_u32(out, out + 0x30);
    e.mem.set_f32(out + 0x3030, 9.0);
    store_vec(e, out + 0x3020, [1.0, 2.0, 3.0, 4.0]);
    appender(e);
    let (plain, multi) = (w.body_b, w.body_a);
    args![w.agent, plain, multi, w.input, out].to_vec()
}

fn prepare_member_flipped_linear_cast_does_the_same_on_the_agent(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    set_flip_constants(e);
    set_mask(e, PATH_SIGN_MASK);
    let input = cast_input(e);
    let (plain, multi) = (w.body_b, w.body_a);
    let seen = Rc::default();
    e.register_double(FAKE_CAST, record_cast(&seen, 3));
    args![w.agent, plain, multi, input, w.output, 0x99u32].to_vec()
}

fn prepare_convert_vertex_ids_moves_every_vertex(e: &mut Engine, stage: u32) -> Vec<u32> {
    let (this, _child) = shape(e);
    e.register_double(fake(SLOT_CONVERT_VERTEX_IDS), |e, a| {
        for index in 0..a[2] {
            store_vec(e, a[3] + 0x10 * index, [index as f32, 0.0, 0.0, 1.0]);
        }
        Ret::default()
    });
    let ids = e.mem.alloc(8);
    let out = e.mem.alloc(0x40);
    if stage == 0 {
        return args![this, ids, 3i32, out].to_vec();
    }

    e.call(0x00dd5f50, &args![this, ids, 3i32, out]);

    args![this, ids, 0i32, out].to_vec()
}

fn prepare_centre_is_placed_in_all_four_lanes(e: &mut Engine) -> Vec<u32> {
    let (this, _) = transform_shape(e);
    e.register_double(transform_fake(TRANSFORM_SLOT_CENTRE), |e, a| {
        store_vec(e, a[1], [1.0, 0.0, 0.0, 0.0]);
        Ret::default()
    });
    let out = e.mem.alloc(0x10);
    args![this, out].to_vec()
}

fn prepare_deallocate_entry_moves_the_last_entry_into_the_gap(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = new_log();
    install_router(e, &log);
    record(e, &log, ARRAY_REDUCE, 0);
    let sector = e.mem.alloc(0x200);

    let a = make_collidable(e, &[(0, 0), (0, 0)]);
    let b = make_collidable(e, &[(0, 0), (0, 0)]);
    init_entry(e, sector, a, b, 0, 0xaa);
    init_entry(e, sector + 0x80, a, b, 1, 0xbb);

    let track = make_track(e, &[sector], 0x100, NOT_OWNED);
    if stage == 0 {
        return args![track, sector].to_vec();
    }

    e.call(0x00cf_e020, &args![track, sector]);

    let _ = e.mem.u32(a + 0x50);
    let _ = e.mem.u32(b + 0x50);

    args![track, sector].to_vec()
}

fn prepare_deallocate_entry_shrinks_an_owned_sector_array(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = new_log();
    let _ = install_router(e, &log);
    record(e, &log, ARRAY_REDUCE, 0);
    let sector = e.mem.alloc(0x200);
    let a = make_collidable(e, &[(0, 0)]);
    let b = make_collidable(e, &[(0, 0)]);
    init_entry(e, sector, a, b, 0, 0xaa);

    let track = make_track(e, &[sector], 0x80, 16);
    args![track, sector].to_vec()
}

fn prepare_cleanup_cleans_each_agent_then_destroys_itself(e: &mut Engine) -> Vec<u32> {
    let w = world(e);

    for fake in [FAKE_CLEANUP, FAKE_DESTRUCTOR] {
        e.register_double(fake, |_, _| Ret::default());
    }
    args![w.agent, 0x1234u32].to_vec()
}

fn prepare_first_vertex_is_placed(e: &mut Engine) -> Vec<u32> {
    let (this, _) = transform_shape(e);
    e.register_double(transform_fake(TRANSFORM_SLOT_FIRST_VERTEX), |e, a| {
        store_vec(e, a[1], [0.0, 1.0, 0.0, 0.0]);
        Ret::default()
    });
    let out = e.mem.alloc(0x10);
    args![this, out].to_vec()
}

fn prepare_maximum_projection_adds_the_translation_along_the_direction(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = shape(e);
    e.register_double(fake(SLOT_MAXIMUM_PROJECTION), |_, _| Ret {
        st0: 2.5,
        ..Ret::default()
    });
    let direction = vector_at(e, [0.0, 1.0, 2.0, 0.0]);
    args![this, direction].to_vec()
}

fn prepare_ids_above_the_threshold_are_decremented(e: &mut Engine, stage: u32) -> Vec<u32> {
    let this = e.mem.alloc(0x10);
    let table = e.mem.alloc(0x10);
    for (index, value) in [0u8, 1, 2, 3, 0xff, 2].into_iter().enumerate() {
        e.mem.set_u8(table + index as u32, value);
    }
    e.mem.set_u32(this, table);
    e.mem.set_u32(this + 4, 6);
    if stage == 0 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00cf_d7d0, &args![this, 1u32]);
    let _got: Vec<u8> = (0..6).map(|index| e.mem.u8(table + index)).collect();
    if stage == 1 {
        return args![this, -1i32].to_vec();
    }

    e.call(0x00cf_d7d0, &args![this, -1i32]);
    let _got: Vec<u8> = (0..6).map(|index| e.mem.u8(table + index)).collect();

    e.mem.set_u32(this + 4, 0);
    args![this, -1i32].to_vec()
}

fn prepare_transform_calc_size_for_spu_keeps_a_separate_child_apart(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = transform_shape(e);
    e.register_double(transform_fake(TRANSFORM_SLOT_CALC_SIZE_FOR_SPU), |_, _| {
        transform_ret(0x30)
    });
    args![this, 7u32, 0x200u32].to_vec()
}

fn prepare_transform_calc_size_for_spu_adds_an_inline_child(e: &mut Engine) -> Vec<u32> {
    let block = shape_with_inline_child(e);
    e.register_double(transform_fake(TRANSFORM_SLOT_CALC_SIZE_FOR_SPU), |_, _| {
        transform_ret(0x30)
    });
    args![block, 7u32, 0x200u32].to_vec()
}

fn prepare_transform_calc_size_for_spu_rejects_negative_and_oversized_answers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = transform_shape(e);
    e.mem.set_u32(this.addr() + 0x1c, 0x55);
    e.register_double(transform_fake(TRANSFORM_SLOT_CALC_SIZE_FOR_SPU), |_, _| {
        transform_ret(-1i32 as u32)
    });
    if stage == 0 {
        return args![this, 7u32, 0x200u32].to_vec();
    }

    e.call(0x00d5e020, &args![this, 7u32, 0x200u32]);
    e.register_double(transform_fake(TRANSFORM_SLOT_CALC_SIZE_FOR_SPU), |_, _| {
        transform_ret(0x1a1)
    });
    if stage == 1 {
        return args![this, 7u32, 0x200u32].to_vec();
    }

    e.call(0x00d5e020, &args![this, 7u32, 0x200u32]);
    e.register_double(transform_fake(TRANSFORM_SLOT_CALC_SIZE_FOR_SPU), |_, _| {
        transform_ret(0x1a0)
    });
    args![this, 7u32, 0x200u32].to_vec()
}

fn prepare_calc_size_for_spu_keeps_a_separate_child_apart(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = shape(e);
    e.register_double(fake(SLOT_CALC_SIZE_FOR_SPU), |_, _| translate_ret(0x30));
    args![this, 7u32, 0x200u32].to_vec()
}

fn prepare_calc_size_for_spu_adds_an_inline_child(e: &mut Engine) -> Vec<u32> {
    shape(e);
    let block = e.mem.alloc(0x60);
    e.mem.set_u32(block + 0x18, block + 0x30);
    e.mem.set_u32(block + 0x1c, 0x1234);
    e.mem.set_u32(block + 0x30, CHILD_VTABLE);
    e.register_double(fake(SLOT_CALC_SIZE_FOR_SPU), |_, _| translate_ret(0x20));
    args![block, 7u32, 0x200u32].to_vec()
}

fn prepare_calc_size_for_spu_rejects_negative_and_oversized_answers(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = shape(e);
    e.mem.set_u32(this.addr() + 0x1c, 0x55);
    e.register_double(fake(SLOT_CALC_SIZE_FOR_SPU), |_, _| {
        translate_ret(-1i32 as u32)
    });
    if stage == 0 {
        return args![this, 7u32, 0x200u32].to_vec();
    }

    e.call(0x00dd5e10, &args![this, 7u32, 0x200u32]);
    e.register_double(fake(SLOT_CALC_SIZE_FOR_SPU), |_, _| translate_ret(0x1d1));
    if stage == 1 {
        return args![this, 7u32, 0x200u32].to_vec();
    }

    e.call(0x00dd5e10, &args![this, 7u32, 0x200u32]);
    e.register_double(fake(SLOT_CALC_SIZE_FOR_SPU), |_, _| translate_ret(0x1d0));
    args![this, 7u32, 0x200u32].to_vec()
}

fn prepare_find_agent_searches_the_shorter_list(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let a = make_collidable(e, &[(0x1111, 0x9999), (0x2222, 0x8888)]);
    let b = make_collidable(e, &[(0x3333, a)]);
    if stage == 0 {
        return args![a, b].to_vec();
    }

    e.call(0x00cf_dd70, &args![a, b]);
    if stage == 1 {
        return args![b, a].to_vec();
    }

    e.call(0x00cf_dd70, &args![b, a]);

    let d = make_collidable(e, &[(0x5555, 0x1234)]);
    let c = make_collidable(e, &[(0x4444, d)]);
    if stage == 2 {
        return args![c, d].to_vec();
    }

    e.call(0x00cf_dd70, &args![c, d]);
    if stage == 3 {
        return args![d, c].to_vec();
    }

    e.call(0x00cf_dd70, &args![d, c]);
    if stage == 4 {
        return args![c, a].to_vec();
    }

    e.call(0x00cf_dd70, &args![c, a]);
    let empty = make_collidable(e, &[]);
    args![empty, a].to_vec()
}

fn prepare_collision_spheres_are_moved_by_the_translation(e: &mut Engine) -> Vec<u32> {
    let (this, _) = shape(e);
    let source = e.mem.alloc(0x20);
    store_vec(e, source, [1.0, 1.0, 1.0, 0.5]);
    store_vec(e, source + 0x10, [2.0, 2.0, 2.0, 0.75]);
    e.register_double(fake(SLOT_COLLISION_SPHERES), move |_, _| {
        translate_ret(source)
    });
    e.register_double(fake(SLOT_NUM_COLLISION_SPHERES), |_, _| translate_ret(2));
    let out = e.mem.alloc(0x20);
    args![this, out].to_vec()
}

fn prepare_reserving_contact_points_refuses_when_the_atom_would_overflow(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let this = e.mem.alloc(0x80);
    let atom = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x3c, atom);
    e.mem.set_u16(atom + 4, 3);
    e.mem.set_u16(atom + 0xc, 10);
    e.mem.set_u16(this + 0x10, 2);
    if stage == 0 {
        return args![this, 3u32].to_vec();
    }

    e.call(0x00cf_cc70, &args![this, 3u32]);
    if stage == 1 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00cf_cc70, &args![this, 1u32]);

    e.mem.set_u16(atom + 0xc, 0x1000);
    e.mem.set_u16(this + 0x10, 0x01ff);
    args![this, 2u32].to_vec()
}

fn prepare_convert_vertex_ids_places_every_vertex_last_to_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _child) = transform_shape(e);
    e.register_double(transform_fake(TRANSFORM_SLOT_CONVERT_VERTEX_IDS), |e, a| {
        for index in 0..a[2] {
            store_vec(e, a[3] + 0x10 * index, [index as f32, 0.0, 0.0, 7.0]);
        }
        Ret::default()
    });
    let ids = e.mem.alloc(8);
    let out = e.mem.alloc(0x40);
    if stage == 0 {
        return args![this, ids, 2i32, out].to_vec();
    }

    e.call(0x00d5dd40, &args![this, ids, 2i32, out]);

    let block = e.mem.alloc(0x20);
    store_vec(e, block, [1.0, 0.0, 0.0, 3.0]);
    args![this, ids, 0i32, block + 0x10].to_vec()
}

fn prepare_supporting_vertex_is_placed_and_keeps_the_childs_w(e: &mut Engine) -> Vec<u32> {
    let (this, _) = transform_shape(e);
    let seen = Rc::new(RefCell::new(None));
    let record = Rc::clone(&seen);
    e.register_double(
        transform_fake(TRANSFORM_SLOT_SUPPORTING_VERTEX),
        move |e, a| {
            *record.borrow_mut() = Some(load_vec(e, a[1]));
            store_vec(e, a[2], [1.0, 0.0, 0.0, 0.5]);
            Ret::default()
        },
    );
    let direction = transform_vector_at(e, [1.0, 2.0, 3.0, 0.0]);
    let out = e.mem.alloc(0x10);
    args![this, direction, out].to_vec()
}

fn prepare_invalidate_tim_calls_the_agent_function_per_type(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
    let log = new_log();
    record(e, &log, AGENT_FUNCTION, 0);
    let dispatcher = e.mem.alloc(0x1800);
    e.mem.set_u32(dispatcher + 0x50 + 0x16d0, AGENT_FUNCTION);
    let input = e.mem.alloc(8);
    e.mem.set_u32(input, dispatcher);
    let entry = make_entry(e, 2);
    if stage == 0 {
        return args![entry, input].to_vec();
    }

    e.call(0x00cf_dbe0, &args![entry, input]);

    log.borrow_mut().clear();
    e.mem.set_u8(entry, 12);
    e.mem.set_f32(entry + 0x18, 5.0);
    for word in 0..4 {
        e.mem.set_u32(entry + 0x20 + 4 * word, 0x1111);
    }
    if stage == 1 {
        return args![entry, input].to_vec();
    }

    e.call(0x00cf_dbe0, &args![entry, input]);

    for _word in 0..4 {}

    log.borrow_mut().clear();
    e.mem.set_u8(entry, 3);
    if stage == 2 {
        return args![entry, input].to_vec();
    }

    e.call(0x00cf_dbe0, &args![entry, input]);
    e.mem.set_u8(entry, 14);
    e.mem.set_u32(dispatcher + 0x50 + 0x16d0, 0);
    args![entry, input].to_vec()
}

fn prepare_merge_alternate_type_flags(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    inheritance_array(e, this, &[(5, 2)], 4);
    for index in 0..32 {
        e.mem
            .set_u32(this.addr() + HAS_ALTERNATE_TYPE + 4 * index, 1 << index);
    }
    args![this, 2u32, 1u32, 0u32].to_vec()
}

fn prepare_maximum_projection_places_the_scaled_direction(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = transform_shape(e);
    let seen = Rc::new(RefCell::new(None));
    let record = Rc::clone(&seen);
    e.register_double(
        transform_fake(TRANSFORM_SLOT_MAXIMUM_PROJECTION),
        move |e, a| {
            *record.borrow_mut() = Some(load_vec(e, a[1]));
            Ret {
                st0: 2.0,
                ..Ret::default()
            }
        },
    );
    let direction = transform_vector_at(e, [1.0, 2.0, 3.0, 0.0]);
    args![this, direction].to_vec()
}

fn prepare_registration_makes_two_records(e: &mut Engine) -> Vec<u32> {
    let seen = Rc::new(RefCell::new(Vec::<Vec<u32>>::new()));
    let log = Rc::clone(&seen);
    e.register_double(REGISTER_AGENT, move |e, a| {
        let mut words: Vec<u32> = a.to_vec();
        for slot in 0..4 {
            words.push(e.mem.u32(a[1] + 4 * slot));
        }
        words.push(u32::from(e.mem.u8(a[1] + 0x10)));
        words.push(u32::from(e.mem.u8(a[1] + 0x11)));
        log.borrow_mut().push(words);
        Ret::default()
    });
    args![0x1234u32].to_vec()
}

fn prepare_collision_spheres_are_placed_and_keep_their_radius(e: &mut Engine) -> Vec<u32> {
    let (this, _) = transform_shape(e);
    let source = e.mem.alloc(0x20);
    store_vec(e, source, [1.0, 0.0, 0.0, 0.5]);
    store_vec(e, source + 0x10, [0.0, 1.0, 0.0, 0.75]);
    e.register_double(
        transform_fake(TRANSFORM_SLOT_COLLISION_SPHERES),
        move |_, _| transform_ret(source),
    );
    e.register_double(
        transform_fake(TRANSFORM_SLOT_NUM_COLLISION_SPHERES),
        |_, _| transform_ret(2),
    );
    let out = e.mem.alloc(0x20);
    args![this, out].to_vec()
}

fn prepare_linear_cast_uses_the_first_entrys_agent_for_every_sphere(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let seen: Seens = Rc::default();
    e.register_double(FAKE_CAST, recorder(&seen, 1, None));
    args![w.agent, w.body_a, w.body_b, w.input, w.output, 0x55u32].to_vec()
}

fn prepare_get_closest_points_sets_only_the_translation(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let seen: Seens = Rc::default();
    e.register_double(FAKE_CLOSEST, recorder(&seen, 1, None));
    args![w.agent, w.body_a, w.body_b, w.input, w.output].to_vec()
}

fn prepare_process_collision_places_each_sphere_and_calls_its_agent(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let seen: Seens = Rc::default();
    e.register_double(FAKE_PROCESS, recorder(&seen, 1, None));
    args![w.agent, w.body_a, w.body_b, w.input, w.output].to_vec()
}

fn prepare_warp_time_calls_the_agent_function_per_type(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log = new_log();
    record(e, &log, AGENT_FUNCTION, 0);
    let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
    let input = e.mem.alloc(8);
    e.mem.set_u32(input, dispatcher);
    let entry = make_entry(e, 2);
    let (time_a, time_b) = (1.5f32, 2.5f32);
    if stage == 0 {
        return args![entry, time_a, time_b, input].to_vec();
    }

    e.call(0x00cf_dc90, &args![entry, time_a, time_b, input]);

    log.borrow_mut().clear();
    e.mem.set_u8(entry, 3);
    if stage == 1 {
        return args![entry, time_a, time_b, input].to_vec();
    }

    e.call(0x00cf_dc90, &args![entry, time_a, time_b, input]);

    e.mem.set_u8(entry, 14);
    if stage == 2 {
        return args![entry, f32::from_bits(0x7f80_0001), time_b, input].to_vec();
    }

    e.call(
        0x00cf_dc90,
        &args![entry, f32::from_bits(0x7f80_0001), time_b, input],
    );

    e.mem.set_u32(dispatcher + 0x50 + 0x16d4, 0);
    log.borrow_mut().clear();
    e.mem.set_u8(entry, 2);
    args![entry, time_a, time_b, input].to_vec()
}

fn prepare_warp_time_of_types_four_and_twelve_keeps_a_matching_time(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
    let log = new_log();
    record(e, &log, AGENT_FUNCTION, 0);
    let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
    let input = e.mem.alloc(8);
    e.mem.set_u32(input, dispatcher);
    let entry = make_entry(e, 4);
    e.mem.set_f32(entry + 0x18, 1.5);
    if stage == 0 {
        return args![entry, 1.5f32, 9.0f32, input].to_vec();
    }

    e.call(0x00cf_dc90, &args![entry, 1.5f32, 9.0f32, input]);

    e.mem.set_u8(entry, 12);
    if stage == 1 {
        return args![entry, 4.0f32, 9.0f32, input].to_vec();
    }

    e.call(0x00cf_dc90, &args![entry, 4.0f32, 9.0f32, input]);

    e.mem.set_f32(entry + 0x18, f32::NAN);
    args![entry, f32::NAN, 7.0f32, input].to_vec()
}

fn prepare_aabb_is_moved_by_the_rotated_translation(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = shape(e);
    e.register_double(fake(SLOT_AABB), |e, a| {
        store_vec(e, a[3], [-1.0, -1.0, -1.0, 0.0]);
        store_vec(e, a[3] + 0x10, [1.0, 1.0, 1.0, 0.0]);
        Ret::default()
    });

    let transform = e.mem.alloc(0x40);
    store_vec(e, transform, [0.0, 1.0, 0.0, 0.0]);
    store_vec(e, transform + 0x10, [-1.0, 0.0, 0.0, 0.0]);
    store_vec(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
    let out = e.mem.alloc(0x20);
    args![this, transform, 0.25f32, out].to_vec()
}

fn prepare_get_penetrations_stops_when_the_collector_says_so(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let w = world(e);
    let collector = e.mem.alloc(8);
    let seen: Seens = Rc::default();
    e.register_double(FAKE_PENETRATIONS, recorder(&seen, 1, None));
    if stage == 0 {
        return args![w.agent, w.body_a, w.body_b, w.input, collector].to_vec();
    }

    e.call(
        0x00d4_4900,
        &args![w.agent, w.body_a, w.body_b, w.input, collector],
    );

    let stopped: Seens = Rc::default();
    e.register_double(FAKE_PENETRATIONS, recorder(&stopped, 1, Some(4)));
    args![w.agent, w.body_a, w.body_b, w.input, collector].to_vec()
}

fn prepare_static_closest_points_goes_through_the_dispatcher_table(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let seen: Seens = Rc::default();
    e.register_double(FAKE_STATIC_CLOSEST, recorder(&seen, 0, None));
    args![w.body_a, w.body_b, w.input, w.output].to_vec()
}

fn prepare_static_linear_cast_passes_the_early_out_word(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let seen: Seens = Rc::default();
    e.register_double(FAKE_STATIC_CAST, recorder(&seen, 0, None));
    args![w.body_a, w.body_b, w.input, w.output, 0x66u32].to_vec()
}

fn prepare_cast_ray_moves_the_ray_and_tracks_the_shape_key_depth(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = shape(e);
    let _ = profile_stream(e);
    let seen = Rc::new(RefCell::new(None));
    let record = Rc::clone(&seen);
    e.register_double(fake(SLOT_CAST_RAY), move |e, a| {
        let depth = e.mem.u32(a[3] + OUT_SHAPE_KEY_INDEX);
        *record.borrow_mut() = Some((load_vec(e, a[2]), load_vec(e, a[2] + 0x10), depth));
        e.mem.set_u8(a[1], 1);
        Ret::default()
    });
    let input = e.mem.alloc(0x30);
    store_vec(e, input, [5.0, 5.0, 5.0, 0.0]);
    store_vec(e, input + 0x10, [1.0, 2.0, 3.0, 1.0]);
    store_vec(e, input + 0x20, [9.0, 9.0, 9.0, 9.0]);
    let output = e.mem.alloc(0x50);
    e.mem.set_u32(output + OUT_SHAPE_KEY_INDEX, 2);
    e.mem.set_u32(output + OUT_SHAPE_KEYS + 8, 0xffff_ffff);
    let result = e.mem.alloc(8);
    if stage == 0 {
        return args![this, result, input, output].to_vec();
    }

    let _ = e
        .call(0x00dd60e0, &args![this, result, input, output])
        .u32();

    let (_from, _to, _depth) = seen.borrow().unwrap();

    e.mem.set_u32(output + OUT_SHAPE_KEYS + 8, 0xffff_ffff);
    e.register_double(fake(SLOT_CAST_RAY), |e, a| {
        e.mem.set_u8(a[1], 0);
        Ret::default()
    });
    args![this, result, input, output].to_vec()
}

fn prepare_free_debug_tables(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let (_blocks, _) = install_allocator(e);
    let this = dispatcher(e);
    let tables: Vec<u32> = (0..4).map(|_| e.mem.alloc(0xc00)).collect();
    e.set(this, HkpCollisionDispatcher::m_debugAgent2Table, tables[0]);
    e.set(
        this,
        HkpCollisionDispatcher::m_debugAgent2TablePred,
        tables[1],
    );
    e.set(this, HkpCollisionDispatcher::m_debugAgent3Table, tables[2]);
    e.set(
        this,
        HkpCollisionDispatcher::m_debugAgent3TablePred,
        tables[3],
    );
    args![this].to_vec()
}

fn prepare_free_debug_tables_does_nothing_without_tables(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let (_blocks, _) = install_allocator(e);
    let this = dispatcher(e);
    args![this].to_vec()
}

fn prepare_static_get_penetrations_stops_when_the_collector_says_so(e: &mut Engine) -> Vec<u32> {
    let w = world(e);
    let collector = e.mem.alloc(8);
    let seen: Seens = Rc::default();
    e.register_double(FAKE_STATIC_PENETRATIONS, recorder(&seen, 0, Some(3)));
    args![w.body_a, w.body_b, w.input, collector].to_vec()
}

fn prepare_append_track_moves_entries_until_the_target_is_full(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = new_log();
    install_router(e, &log);
    record(e, &log, ARRAY_INSERT_AT, 0);
    let target_sector = e.mem.alloc(0x200);
    let source_sector = e.mem.alloc(0x200);
    let a = make_collidable(e, &[(0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]);
    let b = make_collidable(e, &[(0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]);
    init_entry(e, target_sector, a, b, 0, 1);
    init_entry(e, target_sector + 0x80, a, b, 1, 2);
    init_entry(e, source_sector, a, b, 2, 3);
    init_entry(e, source_sector + 0x80, a, b, 3, 4);
    init_entry(e, source_sector + 0x100, a, b, 4, 5);
    let target = make_track(e, &[target_sector], 0x100, NOT_OWNED);
    let source = make_track(e, &[source_sector], 0x180, NOT_OWNED);
    args![target, source].to_vec()
}

fn prepare_append_track_of_an_empty_source_changes_nothing(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = new_log();
    install_router(e, &log);
    record(e, &log, ARRAY_INSERT_AT, 0);
    let sector = e.mem.alloc(0x200);
    let target = make_track(e, &[sector], 0x100, NOT_OWNED);
    let source = make_track(e, &[], SECTOR_SIZE, NOT_OWNED);
    args![target, source].to_vec()
}

fn prepare_allocate_entry_uses_room_in_the_last_sector(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let sector = e.mem.alloc(0x200);
    let track = make_track(e, &[sector], 0x100, 0x8001);
    args![track].to_vec()
}

fn prepare_allocate_entry_adds_a_sector_when_the_last_is_full(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = new_log();
    install_router(e, &log);
    let reserve_log = Rc::clone(&log);
    e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
        reserve_log
            .borrow_mut()
            .push((ARRAY_RESERVE_MORE, a.to_vec()));

        let room = e.mem.alloc(16);
        let old = e.mem.u32(a[1]);
        e.mem.set_u32(room, e.mem.u32(old));
        e.mem.set_u32(a[1], room);
        e.mem.set_u32(a[1] + 8, 4);
        Ret::default()
    });
    let sector = e.mem.alloc(0x200);

    let track = make_track(e, &[sector], 0x200, 1);
    if stage == 0 {
        return args![track].to_vec();
    }

    let _ = e.call(0x00cf_e820, &args![track]).u32();

    let _ = e.mem.u32(track + 4);

    e.mem.set_u32(track, 0x200);
    args![track].to_vec()
}

fn prepare_transform_cast_ray_with_collector_builds_a_child_body(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = transform_shape(e);
    let _ = transform_profile_stream(e);
    let motion = e.mem.alloc(0x40);
    let cd_body = e.mem.alloc(0x10);
    e.mem.set_u32(cd_body + 8, motion);
    e.register_double(TRANSFORM_SET_MUL, |_, _| Ret::default());
    let seen = Rc::new(RefCell::new(None));
    let record = Rc::clone(&seen);
    e.register_double(
        transform_fake(TRANSFORM_SLOT_CAST_RAY_WITH_COLLECTOR),
        move |e, a| {
            let body: [u32; 4] = std::array::from_fn(|word| e.mem.u32(a[2] + 4 * word as u32));
            *record.borrow_mut() = Some((load_vec(e, a[1]), load_vec(e, a[1] + 0x10), body, a[3]));
            Ret::default()
        },
    );
    let input = e.mem.alloc(0x30);
    store_vec(e, input, [10.0, 20.0, 31.0, 0.0]);
    store_vec(e, input + 0x10, [11.0, 20.0, 30.0, 0.0]);
    let collector = e.mem.alloc(0x10);
    args![this, input, cd_body, collector].to_vec()
}

fn prepare_calc_content_statistics_reports_the_array_and_factories(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    e.register_double(GET_ALLOCATED_SIZE, |_, _| ret(0x77));
    let this = dispatcher(e);
    inheritance_array(e, this, &[(1, 2), (3, 4)], 4);
    e.mem.set_u32(this.addr() + 0xc + 8, 0x5000);
    let (object, _factories, _arrays) = collector(e, true);
    args![this, object, 0u32].to_vec()
}

fn prepare_calc_content_statistics_skips_a_borrowed_array(e: &mut Engine, stage: u32) -> Vec<u32> {
    dispatcher_engine(e);
    e.register_double(GET_ALLOCATED_SIZE, |_, _| ret(0x77));
    let this = dispatcher(e);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        0x8000_0000,
    );
    let (object, _factories, _arrays) = collector(e, true);
    if stage == 0 {
        return args![this, object, 0u32].to_vec();
    }

    e.call(0x00cfbed0, &args![this, object, 0u32]);

    let (object, _, _arrays) = collector(e, false);
    args![this, object, 0u32].to_vec()
}

fn prepare_register_agent2_types(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    e.set(this, HkpCollisionDispatcher::m_numAgent2Types, 2);
    let funcs = agent2_funcs(e, true);
    args![this, funcs, 6i32, 7i32].to_vec()
}

fn prepare_cast_ray_with_collector_builds_a_child_body(e: &mut Engine) -> Vec<u32> {
    let (this, _child) = shape(e);
    let motion = e.mem.alloc(0x40);
    let cd_body = e.mem.alloc(0x10);
    e.mem.set_u32(cd_body + 8, motion);
    let transforms = Rc::new(RefCell::new(Vec::new()));
    let record = Rc::clone(&transforms);
    e.register_double(TRANSFORM_SET_MUL, move |e, a| {
        record
            .borrow_mut()
            .push((a[1], load_vec(e, a[2]), load_vec(e, a[2] + 0x30)));
        Ret::default()
    });
    let seen = Rc::new(RefCell::new(None));
    let body = Rc::clone(&seen);
    e.register_double(fake(SLOT_CAST_RAY_WITH_COLLECTOR), move |e, a| {
        *body.borrow_mut() = Some((
            load_vec(e, a[1]),
            load_vec(e, a[1] + 0x10),
            load_bits_of(e, a[2]),
            a[3],
        ));
        Ret::default()
    });
    let input = e.mem.alloc(0x30);
    store_vec(e, input, [5.0, 5.0, 5.0, 0.0]);
    store_vec(e, input + 0x10, [1.0, 2.0, 3.0, 1.0]);
    let collector = e.mem.alloc(0x10);
    args![this, input, cd_body, collector].to_vec()
}

fn prepare_cast_ray_takes_the_ray_in_and_rotates_the_normal_out(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let (this, _) = transform_shape(e);
    let _ = transform_profile_stream(e);
    let seen = Rc::new(RefCell::new(None));
    let record = Rc::clone(&seen);
    e.register_double(transform_fake(TRANSFORM_SLOT_CAST_RAY), move |e, a| {
        let depth = e.mem.u32(a[3] + TRANSFORM_OUT_SHAPE_KEY_INDEX);
        *record.borrow_mut() = Some((load_vec(e, a[2]), load_vec(e, a[2] + 0x10), depth));
        store_vec(e, a[3], [1.0, 0.0, 0.0, 0.0]);
        e.mem.set_u8(a[1], 1);
        Ret::default()
    });
    let rotations = Rc::new(RefCell::new(Vec::new()));
    let rotated = Rc::clone(&rotations);
    e.register_double(SET_ROTATED_DIR, move |e, a| {
        rotated.borrow_mut().push((a[0], a[1], load_vec(e, a[2])));
        store_vec(e, a[0], [0.0, 1.0, 0.0, 0.0]);
        Ret::default()
    });
    let input = e.mem.alloc(0x30);
    store_vec(e, input, [10.0, 20.0, 31.0, 0.0]);
    store_vec(e, input + 0x10, [11.0, 20.0, 30.0, 0.0]);
    let output = e.mem.alloc(0x50);
    e.mem.set_u32(output + TRANSFORM_OUT_SHAPE_KEY_INDEX, 1);
    e.mem
        .set_u32(output + TRANSFORM_OUT_SHAPE_KEYS + 4, 0xffff_ffff);
    let result = e.mem.alloc(8);
    if stage == 0 {
        return args![this, result, input, output].to_vec();
    }

    let _ = e
        .call(0x00d5d940, &args![this, result, input, output])
        .u32();

    let (_from, _to, _depth) = seen.borrow().unwrap();

    let _rotations = rotations.borrow();

    e.register_double(transform_fake(TRANSFORM_SLOT_CAST_RAY), |e, a| {
        e.mem.set_u8(a[1], 0);
        Ret::default()
    });
    args![this, result, input, output].to_vec()
}

fn prepare_destructor_releases_factories_and_the_array(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let (_, _buffers) = install_allocator(e);
    e.register_double(REMOVE_REFERENCE, |_, _| Ret::default());
    let this = dispatcher(e);
    e.mem.set_u32(this.addr() + 0xc, 0x5000);
    e.mem.set_u32(this.addr() + 0xc + 4 * 9, 0x6000);
    inheritance_array(e, this, &[(1, 2)], 4);
    let _ = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
    args![this].to_vec()
}

fn prepare_destructor_does_not_free_a_borrowed_array(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let (_blocks, _buffers) = install_allocator(e);
    let this = dispatcher(e);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        0x8000_0004,
    );
    args![this].to_vec()
}

fn prepare_get_agent_type_looks_up_the_shape_pair_and_the_swap_flag(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let dispatcher = e.mem.alloc(0x2000);
    let input = e.mem.alloc(0x20);
    e.mem.set_u32(input, dispatcher);
    let (a, b) = (typed_body(e, 3), typed_body(e, 5));
    let out = e.mem.alloc(8);

    e.mem.set_u8(dispatcher + 0xeb0 + 0x65, 7);
    e.mem.set_u8(dispatcher + 0xeb0 + 0xa3, 9);
    if stage == 0 {
        return args![a, b, input, out, out + 4].to_vec();
    }

    e.call(0x00cf_df60, &args![a, b, input, out, out + 4]);

    e.mem.set_u32(dispatcher + 7 * 0x50 + 0x16f0, 2);
    if stage == 1 {
        return args![a, b, input, out, out + 4].to_vec();
    }

    e.call(0x00cf_df60, &args![a, b, input, out, out + 4]);

    e.mem.set_u32(input + 0x14, 1);
    e.mem.set_u8(dispatcher + 0x12b0 + 0x65, 4);
    e.mem.set_u8(dispatcher + 0x12b0 + 0xa3, 6);
    if stage == 2 {
        return args![a, b, input, out, out + 4].to_vec();
    }

    e.call(0x00cf_df60, &args![a, b, input, out, out + 4]);

    e.mem.set_u32(dispatcher + 4 * 0x50 + 0x16f0, 2);
    args![a, b, input, out, out + 4].to_vec()
}

fn prepare_get_agent_type_of_agent_one_asks_a_per_type_byte(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let dispatcher = e.mem.alloc(0x2000);
    let input = e.mem.alloc(0x20);
    e.mem.set_u32(input, dispatcher);
    let (a, b) = (typed_body(e, 3), typed_body(e, 5));
    let out = e.mem.alloc(8);
    e.mem.set_u8(dispatcher + 0xeb0 + 0x65, 1);
    e.mem.set_u8(dispatcher + 0xeb0 + 0xa3, 9);

    e.mem.set_u8(dispatcher + 0x205, 2);
    if stage == 0 {
        return args![a, b, input, out, out + 4].to_vec();
    }

    e.call(0x00cf_df60, &args![a, b, input, out, out + 4]);

    e.mem.set_u8(dispatcher + 0x7e * 0x14, 1);
    args![a, b, input, out, out + 4].to_vec()
}

fn prepare_removing_a_contact_point_moves_the_later_ones_down(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let atom = atom_with_points(e, 3);
    if stage == 0 {
        return args![atom, 0u32].to_vec();
    }

    e.call(0x00cf_d950, &args![atom, 0u32]);

    for _lane in 0..8 {}

    let atom = atom_with_points(e, 3);
    if stage == 1 {
        return args![atom, 1u32].to_vec();
    }

    e.call(0x00cf_d950, &args![atom, 1u32]);

    let atom = atom_with_points(e, 3);
    args![atom, 2u32].to_vec()
}

fn prepare_the_contact_manager_constructor_sets_its_fields(e: &mut Engine) -> Vec<u32> {
    let log = contact_new_log();
    for address in CONSTRUCTOR_CALLEES {
        log_calls(e, address, &log);
    }
    let (world, body_a, body_b) = priority_world(e);
    let this = e.mem.alloc(0x100);
    for offset in [0x10, 0x12, 0x18, 0x48] {
        e.mem.set_u16(this + offset, 0xffff);
    }
    e.mem.set_u32(this + 8, 0xffff_ffff);
    args![this, world, body_a, body_b].to_vec()
}

fn prepare_update_shape_collection_filter_calls_the_dispatcher_function(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = new_log();
    record(e, &log, AGENT_FUNCTION, 0);
    let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
    let input = e.mem.alloc(8);
    e.mem.set_u32(input, dispatcher);
    let entry = make_entry(e, 4);
    e.mem.set_u32(entry + 8, 0x77);
    e.mem.set_u32(entry + 0x10, 0x1000);
    e.mem.set_u32(entry + 0x14, 0x2000);
    if stage == 0 {
        return args![entry, input, 0x99u32].to_vec();
    }

    e.call(0x00cf_eba0, &args![entry, input, 0x99u32]);

    log.borrow_mut().clear();
    e.mem.set_u8(entry, 6);
    if stage == 1 {
        return args![entry, input, 0x99u32].to_vec();
    }

    e.call(0x00cf_eba0, &args![entry, input, 0x99u32]);

    e.mem.set_u8(entry, 5);
    log.borrow_mut().clear();
    args![entry, input, 0x99u32].to_vec()
}

fn prepare_update_shape_collection_filter_resolves_transform_shapes_first(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let log = new_log();
    record(e, &log, AGENT_FUNCTION, 0);
    record(e, &log, QUATERNION_SET_MUL, 0);
    let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
    let input = e.mem.alloc(8);
    e.mem.set_u32(input, dispatcher);
    let scene = transform_scene(e);
    let plain_shape = e.mem.alloc(0x40);
    e.mem.set_u32(plain_shape + 0xc, 5);
    let plain = e.mem.alloc(0x10);
    e.mem.set_u32(plain, plain_shape);
    let entry = make_entry(e, 12);
    e.mem.set_u32(entry + 0x10, scene.body);
    e.mem.set_u32(entry + 0x14, plain);
    args![entry, input, 0x99u32].to_vec()
}

fn prepare_the_resolved_bodies_sit_in_the_aligned_exe_frame(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = new_log();
    record(e, &log, AGENT_FUNCTION, 0);
    record(e, &log, QUATERNION_SET_MUL, 0);
    let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
    let input = e.mem.alloc(8);
    e.mem.set_u32(input, dispatcher);
    let scene = transform_scene(e);
    let plain_shape = e.mem.alloc(0x40);
    e.mem.set_u32(plain_shape + 0xc, 5);
    let plain = e.mem.alloc(0x10);
    e.mem.set_u32(plain, plain_shape);
    let entry = make_entry(e, 12);
    e.mem.set_u32(entry + 0x10, scene.body);
    e.mem.set_u32(entry + 0x14, plain);
    let _ = e.next_stack_local(0x630);
    args![entry, input, 0x99u32].to_vec()
}

fn prepare_register_agent2_and_agent3_types(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    e.set(this, HkpCollisionDispatcher::m_numAgent2Types, 3);
    let funcs = agent2_funcs(e, true);
    args![this, funcs, 4i32, 5i32].to_vec()
}

fn prepare_register_agent2_and_agent3_types_not_predictive(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    let funcs = agent2_funcs(e, false);
    args![this, funcs, 4i32, 5i32].to_vec()
}

fn prepare_destroy_agent_unlinks_the_entry_from_both_collidables(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = new_log();
    let _ = install_router(e, &log);
    record(e, &log, ARRAY_REDUCE, 0);
    record(e, &log, AGENT_FUNCTION, 0);
    let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
    let sector = e.mem.alloc(0x200);
    let a = make_collidable(e, &[(0, 0), (0, 0)]);
    let b = make_collidable(e, &[(0, 0), (0, 0)]);
    e.mem.set_u32(a + 0x58, 16);
    init_entry(e, sector, a, b, 0, 0xaa);
    init_entry(e, sector + 0x80, a, b, 1, 0xbb);
    let track = make_track(e, &[sector], 0x100, NOT_OWNED);
    args![track, sector, dispatcher, 0x55u32].to_vec()
}

fn prepare_destroy_agent_of_an_unknown_type_only_unlinks(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = new_log();
    install_router(e, &log);
    record(e, &log, AGENT_FUNCTION, 0);
    let dispatcher = make_dispatcher(e, AGENT_FUNCTION);
    let sector = e.mem.alloc(0x200);
    let a = make_collidable(e, &[(0, 0)]);
    let b = make_collidable(e, &[(0, 0)]);
    init_entry(e, sector, a, b, 0, 0xaa);
    e.mem.set_u8(sector, 7);
    let track = make_track(e, &[sector], 0x80, NOT_OWNED);
    args![track, sector, dispatcher, 0u32].to_vec()
}

fn prepare_process_track_processes_every_entry_of_every_sector(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let w = process_world(e);
    let _ = monitor_stream(e);
    let (first, last) = (e.mem.alloc(0x200), e.mem.alloc(0x200));

    write_entry(e, &w, first, (4, 1, 0x80));
    write_entry(e, &w, first + 0x80, (4, 0, 0x80));
    write_entry(e, &w, first + 0x100, (4, 1, 0x80));
    write_entry(e, &w, first + 0x180, (3, 1, 0x80));
    write_entry(e, &w, last, (2, 1, 0x40));
    write_entry(e, &w, last + 0x40, (6, 0, 0x40));
    let asked = make_slot_object(e);
    e.mem.set_u32(last + 0x40 + 0x20, asked);

    write_entry(e, &w, last + 0x80, (2, 1, 0x40));
    let track = make_track(e, &[first, last], 0x80, NOT_OWNED);
    args![0x6666u32, track, w.ctx].to_vec()
}

fn prepare_process_track_asks_the_entry_object_when_the_agent_added_sweep_records(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let w = process_world(e);
    monitor_stream(e);

    e.register_double(PROCESS_FUNCTION, |e, a| {
        let end = e.mem.u32(a[4]);
        e.mem.set_u32(a[4], end + 0x30);
        Ret::default()
    });
    let sector = e.mem.alloc(0x200);
    write_entry(e, &w, sector, (2, 1, 0x40));
    write_entry(e, &w, sector + 0x40, (2, 1, 0x40));
    let asked = make_slot_object(e);
    e.mem.set_u32(sector + 8, asked);
    e.mem.set_u32(sector + 0x40 + 8, asked);
    let track = make_track(e, &[sector], 0x80, NOT_OWNED);
    args![0x6666u32, track, w.ctx].to_vec()
}

fn prepare_process_track_starts_each_entry_with_no_best_time(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let w = process_world(e);
    monitor_stream(e);
    e.mem.set_u32(NO_BEST_TIME, 0x7f7f_ffee);
    let seen: Rc<RefCell<Vec<[u32; 4]>>> = Rc::default();
    let sink = Rc::clone(&seen);
    e.register_double(PROCESS_FUNCTION, move |e, a| {
        let third = a[4];
        sink.borrow_mut().push([
            e.mem.u32(third + 0x3030),
            e.mem.u32(third + 0x3050),
            e.mem.u32(third + 0x3054),
            e.mem.u32(third + 0x3080),
        ]);

        e.mem.set_f32(third + 0x3030, 0.25);
        e.mem.set_u32(third + 0x3050, 0x1111);
        e.mem.set_u32(third + 0x3054, 0x2222);
        e.mem.set_u32(third + 0x3080, 0x3333);
        Ret::default()
    });
    let sector = e.mem.alloc(0x200);
    write_entry(e, &w, sector, (2, 1, 0x40));
    write_entry(e, &w, sector + 0x40, (2, 1, 0x40));
    let track = make_track(e, &[sector], 0x80, NOT_OWNED);

    e.with_stack(0x3860, |e, frame| {
        for offset in (0..0x3860).step_by(4) {
            e.mem.set_u32(frame.addr() + offset, 0xdddd_dddd);
        }
    });
    args![0x6666u32, track, w.ctx].to_vec()
}

fn prepare_process_track_stops_at_once_when_the_skip_global_is_one(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let w = process_world(e);
    let _ = monitor_stream(e);
    e.mem.set_u32(SKIP_CREATE, 1);
    let sector = e.mem.alloc(0x200);
    write_entry(e, &w, sector, (4, 1, 0x40));
    write_entry(e, &w, sector + 0x40, (4, 1, 0x40));
    let track = make_track(e, &[sector], 0x80, NOT_OWNED);
    args![0x6666u32, track, w.ctx].to_vec()
}

fn prepare_register_collision_agent_fills_the_pair(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    let table = e.mem.alloc(1024);
    args![this, table, 7u32, 3i32, 4i32, 3u32, 4u32, 0u32, 0i32].to_vec()
}

fn prepare_register_collision_agent_wildcard_covers_every_type(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    let table = e.mem.alloc(1024);
    args![
        this,
        table,
        9u32,
        -1i32,
        2i32,
        0xffff_ffffu32,
        2u32,
        0u32,
        0i32
    ]
    .to_vec()
}

fn prepare_register_collision_agent_follows_shape_inheritance(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    inheritance_array(e, this, &[(9, 3), (12, 4)], 4);
    let table = e.mem.alloc(1024);
    args![this, table, 5u32, 3i32, 4i32, 3u32, 4u32, 0u32, 0i32].to_vec()
}

fn prepare_register_collision_agent_writes_the_debug_entry(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    e.set(this, HkpCollisionDispatcher::m_checkEnabled, true);
    let table = e.mem.alloc(1024);
    let debug = e.mem.alloc(0xc00);
    let entry = debug + 3 * (3 * 32 + 4);
    e.mem.set_u8(entry + 2, UNSET_PRIORITY);
    args![this, table, 5u32, 3i32, 4i32, 6u32, 7u32, debug, 0i32].to_vec()
}

fn prepare_register_collision_agent_warns_when_overriding_a_specialised_agent(
    e: &mut Engine,
) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    e.set(this, HkpCollisionDispatcher::m_checkEnabled, true);
    e.register_double(GET_SHAPE_TYPE_NAME, |_, a| {
        ret(0x0100_1000u32.wrapping_add(a[0]))
    });
    e.register_double(STRING_SNPRINTF, |_, _| Ret::default());
    let table = e.mem.alloc(1024);
    let debug = e.mem.alloc(0xc00);
    let entry = debug + 3 * (3 * 32 + 2);
    e.mem.set_u8(entry, 8);
    e.mem.set_u8(entry + 1, 9);
    e.mem.set_u8(entry + 2, 0);
    args![
        this,
        table,
        5u32,
        3i32,
        -1i32,
        3u32,
        0xffff_ffffu32,
        debug,
        0i32
    ]
    .to_vec()
}

fn prepare_register_alternate_shape_type_appends_and_grows(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    install_allocator(e);
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let data = e.mem.alloc(64);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 8, 8);
        Ret::default()
    });
    let this = dispatcher(e);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        0x8000_0000,
    );
    for index in 0..32 {
        e.mem
            .set_u32(this.addr() + HAS_ALTERNATE_TYPE + 4 * index, 1 << index);
    }
    args![this, 5u32, 2u32].to_vec()
}

fn prepare_register_alternate_shape_type_removes_duplicates(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    install_allocator(e);
    e.register_double(ARRAY_RESERVE_MORE, |_, _| Ret::default());
    let this = dispatcher(e);
    inheritance_array(e, this, &[(1, 2), (5, 2), (1, 2), (7, 8)], 8);
    args![this, 1u32, 2u32].to_vec()
}

fn prepare_constructor_initialises_the_dispatcher(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    e.register_double(REGISTER_DEFAULT_AGENT3, |_, _| Ret::default());
    e.register_double(ADD_REFERENCE, |_, _| Ret::default());
    let this = dispatcher(e);
    e.mem
        .set_u8(this.addr() + AGENT2_FUNC + 0x10 + AGENT2_FUNCS_SIZE, 7);
    e.mem.set_u8(this.addr() + AGENT3_FUNC + 0x32, 7);
    args![this, 0x1234u32, 0x5000u32].to_vec()
}

fn prepare_constructor_without_a_factory_takes_no_references(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    e.register_double(REGISTER_DEFAULT_AGENT3, |_, _| Ret::default());
    e.register_double(ADD_REFERENCE, |_, _| Ret::default());
    let this = dispatcher(e);
    args![this, 0u32, 0u32].to_vec()
}

fn prepare_init_tables_resets_the_agent_tables(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    e.register_double(REGISTER_DEFAULT_AGENT3, |_, _| Ret::default());
    let this = dispatcher(e);
    let tables: Vec<u32> = (0..4).map(|_| e.mem.alloc(0xc00)).collect();
    e.set(this, HkpCollisionDispatcher::m_debugAgent2Table, tables[0]);
    e.set(
        this,
        HkpCollisionDispatcher::m_debugAgent2TablePred,
        tables[1],
    );
    e.set(this, HkpCollisionDispatcher::m_debugAgent3Table, tables[2]);
    e.set(
        this,
        HkpCollisionDispatcher::m_debugAgent3TablePred,
        tables[3],
    );
    e.mem.set_u8(this.addr() + AGENT2_TYPES + 5, 9);
    e.mem.set_u8(this.addr() + AGENT3_TYPES_PRED + 1023, 9);
    e.set(
        this,
        HkpCollisionDispatcher::m_collisionAgentRegistered,
        true,
    );
    args![this].to_vec()
}

fn prepare_init_tables_without_debug_tables(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    e.register_double(REGISTER_DEFAULT_AGENT3, |_, _| Ret::default());
    let this = dispatcher(e);
    args![this].to_vec()
}

fn prepare_register_agent3_with_symmetric_copy(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    e.set(this, HkpCollisionDispatcher::m_numAgent3Types, 1);
    let funcs = agent3_funcs(e, true, false, false);
    args![this, funcs, 2i32, 3i32].to_vec()
}

fn prepare_register_agent3_same_types_is_not_mirrored(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    e.set(this, HkpCollisionDispatcher::m_numAgent3Types, 1);
    let funcs = agent3_funcs(e, false, false, false);
    args![this, funcs, 4i32, 4i32].to_vec()
}

fn prepare_register_agent3_reusing_the_previous_entry(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    let this = dispatcher(e);
    e.set(this, HkpCollisionDispatcher::m_numAgent3Types, 5);
    let funcs = agent3_funcs(e, false, true, true);
    args![this, funcs, 2i32, 3i32].to_vec()
}

fn prepare_properties_copy_the_ids_of_both_lists_in_their_order(e: &mut Engine) -> Vec<u32> {
    let seen = base_engine(e);
    let m = manager(e, 1);
    e.mem.set_u8(m.atom + 8, 2);
    e.mem.set_u8(m.atom + 9, 1);

    let end = node(e, 6, 0);
    e.mem.set_u32(m.mgr + 0x58, end + 0x20);
    let first = node(e, 5, end);
    let second = node(e, 7, 0);
    e.mem.set_f32(end + 0x20 + 0x90, 4.0);
    e.mem.set_f32(m.body_b + 0x90, 1.0);
    e.mem.set_f32(end + 0x20 + 0x94, 0.25);
    e.mem.set_f32(m.body_b + 0x94, 1.0);
    contact_point_record(e, &seen, UFLOAT8_ASSIGN, Ret::default());
    e.register_double(CI_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    let properties = e.mem.alloc(0x40);
    args![m.mgr, first, second, 10000u32, properties].to_vec()
}

fn prepare_properties_swap_the_lists_for_the_second_body_and_honour_the_limit(
    e: &mut Engine,
) -> Vec<u32> {
    let seen = base_engine(e);
    let m = manager(e, 1);
    e.mem.set_u8(m.atom + 8, 2);
    e.mem.set_u8(m.atom + 9, 2);
    contact_point_record(e, &seen, UFLOAT8_ASSIGN, Ret::default());
    e.register_double(CI_SQRT, |_, _| Ret::default());

    let end = node(e, 6, 0);
    let first = node(e, 5, end);
    let second_end = node(e, 8, 0);
    let second = node(e, 0xffff_ffff, second_end);
    let properties = e.mem.alloc(0x40);
    args![m.mgr, first, second, 3u32, properties].to_vec()
}

fn prepare_properties_without_atom_bytes_copy_nothing(e: &mut Engine) -> Vec<u32> {
    let seen = base_engine(e);
    let m = manager(e, 1);
    contact_point_record(e, &seen, UFLOAT8_ASSIGN, Ret::default());
    e.register_double(CI_SQRT, |_, _| Ret::default());
    let end = node(e, 6, 0);
    let first = node(e, 5, end);
    let properties = e.mem.alloc(0x40);
    args![m.mgr, first, first, 10000u32, properties].to_vec()
}

fn prepare_the_properties_root_is_stored_in_the_ecx_slot_of_the_exe_frame(
    e: &mut Engine,
) -> Vec<u32> {
    let seen = base_engine(e);
    let m = manager(e, 1);
    let end = node(e, 6, 0);
    e.mem.set_u32(m.mgr + 0x58, end + 0x20);
    let first = node(e, 5, end);
    contact_point_record(e, &seen, UFLOAT8_ASSIGN, Ret::default());
    e.register_double(CI_SQRT, |_, _| Ret::default());
    let properties = e.mem.alloc(0x40);
    let _ = e.next_stack_local(0x14);
    args![m.mgr, first, first, 10000u32, properties].to_vec()
}

fn prepare_create_agent_links_a_new_entry_into_both_collidables(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let w = process_world(e);
    let log = Rc::clone(&w.log);
    install_router(e, &log);

    let reserve_log = Rc::clone(&log);
    e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
        reserve_log
            .borrow_mut()
            .push((ARRAY_RESERVE_MORE, a.to_vec()));
        let room = e.mem.alloc(32);
        let old = e.mem.u32(a[1]);
        e.mem.set_u32(room, e.mem.u32(old));
        e.mem.set_u32(room + 4, e.mem.u32(old + 4));
        e.mem.set_u32(a[1], room);
        e.mem.set_u32(a[1] + 8, 4);
        Ret::default()
    });
    let make_list = |e: &mut Engine, signed: u8, capacity: u32| {
        let collidable = e.mem.alloc(0x60);
        let data = e.mem.alloc(32);
        e.mem.set_u32(data, 0xaaaa);
        e.mem.set_u32(collidable + 0x50, data);
        e.mem.set_u32(collidable + 0x54, 1);
        e.mem.set_u32(collidable + 0x58, capacity);
        e.mem.set_u8(collidable + 0x1a, signed);
        collidable
    };

    let a = make_list(e, 2, 4);
    let b = make_list(e, 3, 1);

    e.mem.set_u8(w.dispatcher + 0x1bb0 + 23, 5);
    let sector = e.mem.alloc(0x200);
    let track = make_track(e, &[sector], 0x100, NOT_OWNED);
    args![
        track,
        a,
        w.bodies[0],
        b,
        w.bodies[1],
        0x10u32,
        2u32,
        w.ctx,
        0x4242u32
    ]
    .to_vec()
}

fn prepare_create_agent_prepares_a_swept_entry_when_the_agent_has_a_prepare_function(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let w = process_world(e);
    let make_list = |e: &mut Engine| {
        let collidable = e.mem.alloc(0x60);
        let data = e.mem.alloc(32);
        e.mem.set_u32(collidable + 0x50, data);
        e.mem.set_u32(collidable + 0x58, 4);
        collidable
    };
    let (a, b) = (make_list(e), make_list(e));
    install_router(e, &w.log);
    let sector = e.mem.alloc(0x200);
    let track = make_track(e, &[sector], 0, NOT_OWNED);
    args![
        track,
        a,
        w.bodies[0],
        b,
        w.bodies[1],
        0x21u32,
        1u32,
        w.ctx,
        7u32
    ]
    .to_vec()
}

fn prepare_process_transformed_shapes_composes_one_level(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let log = new_log();
    record(e, &log, QUATERNION_SET_MUL, 0);
    let scene = transform_scene(e);
    let bodies = e.mem.alloc(0x40);
    let transforms = e.mem.alloc(0x2c0);
    let changed = e.mem.alloc(8);
    args![scene.body, bodies, transforms, 4u32, changed].to_vec()
}

fn prepare_process_transformed_shapes_returns_a_plain_body_untouched(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let child = e.mem.alloc(0x40);
    e.mem.set_u32(child + 0xc, 5);
    let body = e.mem.alloc(0x10);
    e.mem.set_u32(body, child);
    let changed = e.mem.alloc(8);
    args![body, 0u32, 0u32, 4u32, changed].to_vec()
}

fn prepare_freeing_a_point_updates_the_counters_and_tells_the_constraint_when_the_atom_moved(
    e: &mut Engine,
) -> Vec<u32> {
    let seen = base_engine(e);
    let m = manager(e, 3);

    let block = e.mem.alloc(0x40);
    let constraint = e.mem.alloc(0x40);
    e.mem.set_u32(constraint + 0x30, block);
    e.mem.set_u32(m.mgr + 0x38, constraint);
    for (offset, value) in [(0x14u32, 100u16), (0x16, 100), (0x18, 100)] {
        e.mem.set_u16(block + offset, value);
    }
    for offset in [0xcu32, 0x10, 0x14] {
        e.mem.set_u32(m.owner + offset, 1000);
    }
    let moved = e.mem.alloc(0x400);
    e.mem.set_u16(moved + 2, 0x222);
    let flag_seen = Rc::clone(&seen);
    e.register_double(OPTIMIZE_CAPACITY, move |e, a| {
        flag_seen.borrow_mut().push((OPTIMIZE_CAPACITY, a.to_vec()));
        e.mem.set_u8(a[2], 1);
        moved.into_ret()
    });
    contact_point_record(e, &seen, UPDATE_FATHER_OF_MOVED_ATOM, Ret::default());
    args![m.mgr + 0x14, m.owner, 1u32].to_vec()
}

fn prepare_freeing_a_point_keeps_the_moved_flag_in_its_id_argument_slot(
    e: &mut Engine,
) -> Vec<u32> {
    let seen = base_engine(e);
    let m = manager(e, 3);
    let constraint = e.mem.alloc(0x40);
    e.mem.set_u32(m.mgr + 0x38, constraint);
    let flag_seen = Rc::clone(&seen);
    e.register_double(OPTIMIZE_CAPACITY, move |_, a| {
        flag_seen.borrow_mut().push((OPTIMIZE_CAPACITY, a.to_vec()));
        a[0].into_ret()
    });
    let _ = e.next_stack_local(0x34);
    args![m.mgr + 0x14, m.owner, 1u32].to_vec()
}

fn prepare_quality_info_with_continuous_detection(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    quality_constants(e);
    install_memset(e);
    let this = dispatcher(e);
    let info = quality_input(e, true);
    args![this, info].to_vec()
}

fn prepare_quality_info_at_rounding_boundaries(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    quality_constants(e);
    install_memset(e);
    let this = dispatcher(e);
    let info = quality_input(e, true);
    for (offset, value) in [
        (0, 9.81),
        (8, 0.123_456_7),
        (0xc, 91.234_56),
        (0x10, 0.123_456_7),
        (0x14, 16_777_218.0),
        (0x18, 0.765_432_1),
        (0x1c, 0.345_678_9),
    ] {
        e.mem.set_f32(info.addr() + offset, value);
    }
    args![this, info].to_vec()
}

fn prepare_quality_info_without_continuous_detection(e: &mut Engine) -> Vec<u32> {
    dispatcher_engine(e);
    quality_constants(e);
    install_memset(e);
    let this = dispatcher(e);
    let info = quality_input(e, false);
    e.mem.set_u8(info.addr() + 0x29, 0);
    e.mem.set_u8(info.addr() + 0x2a, 0);
    args![this, info].to_vec()
}

#[test]
fn collision_hk_agent_nn_machine_copy_and_relink_agent_entry() {
    Diff::new(entry!(0x00cf_eca0, collision_manifolds::hk_agent_nn_machine_copy_and_relink_agent_entry(Ptr, Ptr) -> Ptr))
       .goes_by_address(COLLISION_CALLS)

       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_copy_and_relink_moves_an_entry_into_a_new_slot(e))
       .run().assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_inline_process_agent() {
    Diff::new(entry!(
        0x00cf_e370,
        collision_manifolds::hk_agent_nn_machine_inline_process_agent(Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_inline_process_agent_counts_every_entry_it_passes_on(e, 0),
        1 => prepare_inline_process_agent_counts_every_entry_it_passes_on(e, 1),
        2 => prepare_inline_process_agent_counts_every_entry_it_passes_on(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_get_centre_impl() {
    Diff::new(entry!(
        0x00dd_5fa0,
        collision_manifolds::hkp_convex_translate_shape_get_centre_impl(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_centre_is_moved_by_the_translation(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_get_first_vertex() {
    Diff::new(entry!(
        0x00dd_5fd0,
        collision_manifolds::hkp_convex_translate_shape_get_first_vertex(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_first_vertex_is_moved_by_the_translation(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_get_supporting_vertex_impl() {
    Diff::new(entry!(
        0x00dd_5f10,
        collision_manifolds::hkp_convex_translate_shape_get_supporting_vertex_impl(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_supporting_vertex_is_moved_by_the_translation(e))
    .run()
    .assert_same();
}

#[test]
fn collision_linear_cast_flipped() {
    Diff::new(entry!(
        0x00d4_4e60,
        collision_manifolds::linear_cast_flipped(u32, u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_flipped_linear_cast_copies_the_input_with_a_negated_path(e, 0),
        1 => prepare_flipped_linear_cast_copies_the_input_with_a_negated_path(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_symmetric_agent_linear_cast_multi_sphere_process_collision() {
    Diff::new(entry!(
        0x00d4_4fd0,
        collision_manifolds::hkp_symmetric_agent_linear_cast_multi_sphere_process_collision(
            Ptr, u32, u32, u32, u32
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_flipped_process_collision_flips_the_new_points_and_the_toi_state(e),
        1 => prepare_flipped_process_collision_exchanges_two_more_halfwords_for_twos(e),
        2 => {
            prepare_flipped_process_collision_leaves_the_state_alone_when_the_float_is_unchanged(e)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_symmetric_agent_multi_sphere_linear_cast() {
    Diff::new(entry!(
        0x00d4_5160,
        collision_manifolds::hkp_symmetric_agent_multi_sphere_linear_cast(
            Ptr, u32, u32, u32, u32, u32
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_member_flipped_linear_cast_does_the_same_on_the_agent(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_convert_vertex_ids_to_vertices_impl() {
    Diff::new(entry!(
        0x00dd_5f50,
        collision_manifolds::hkp_convex_translate_shape_convert_vertex_ids_to_vertices_impl(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
            i32,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_convert_vertex_ids_moves_every_vertex(e, 0),
        1 => prepare_convert_vertex_ids_moves_every_vertex(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_get_centre_impl() {
    Diff::new(entry!(
        0x00d5_de40,
        collision_manifolds::hkp_convex_transform_shape_get_centre_impl(
            Ptr<HkpConvexTransformShape>,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_centre_is_placed_in_all_four_lanes(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_internal_deallocate_entry() {
    Diff::new(entry!(
        0x00cf_e020,
        collision_manifolds::hk_agent_nn_machine_internal_deallocate_entry(Ptr, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_deallocate_entry_moves_the_last_entry_into_the_gap(e, 0),
        1 => prepare_deallocate_entry_moves_the_last_entry_into_the_gap(e, 1),
        2 => prepare_deallocate_entry_shrinks_an_owned_sector_array(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c9_09d0])
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_multi_sphere_agent_cleanup() {
    Diff::new(entry!(
        0x00d4_43a0,
        collision_manifolds::hkp_multi_sphere_agent_cleanup(Ptr, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_cleanup_cleans_each_agent_then_destroys_itself(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_get_first_vertex() {
    Diff::new(entry!(
        0x00d5_dea0,
        collision_manifolds::hkp_convex_transform_shape_get_first_vertex(
            Ptr<HkpConvexTransformShape>,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_first_vertex_is_placed(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_get_maximum_projection() {
    Diff::new(entry!(
        0x00dd_5eb0,
        collision_manifolds::hkp_convex_translate_shape_get_maximum_projection(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
        ) -> f32
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_maximum_projection_adds_the_translation_along_the_direction(e))
    .run()
    .assert_same();
}

#[test]
fn collision_rebase_contact_ids() {
    Diff::new(entry!(
        0x00cf_d7d0,
        collision_manifolds::rebase_contact_ids(Ptr, i32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_ids_above_the_threshold_are_decremented(e, 0),
        1 => prepare_ids_above_the_threshold_are_decremented(e, 1),
        2 => prepare_ids_above_the_threshold_are_decremented(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_calc_size_for_spu() {
    Diff::new(entry!(
        0x00d5_e020,
        collision_manifolds::hkp_convex_transform_shape_calc_size_for_spu(
            Ptr<HkpConvexTransformShape>,
            u32,
            i32,
        ) -> i32
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_transform_calc_size_for_spu_keeps_a_separate_child_apart(e),
        1 => prepare_transform_calc_size_for_spu_adds_an_inline_child(e),
        2 => prepare_transform_calc_size_for_spu_rejects_negative_and_oversized_answers(e, 0),
        3 => prepare_transform_calc_size_for_spu_rejects_negative_and_oversized_answers(e, 1),
        4 => prepare_transform_calc_size_for_spu_rejects_negative_and_oversized_answers(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_calc_size_for_spu() {
    Diff::new(entry!(
        0x00dd_5e10,
        collision_manifolds::hkp_convex_translate_shape_calc_size_for_spu(
            Ptr<HkpConvexTranslateShape>,
            u32,
            i32,
        ) -> i32
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_calc_size_for_spu_keeps_a_separate_child_apart(e),
        1 => prepare_calc_size_for_spu_adds_an_inline_child(e),
        2 => prepare_calc_size_for_spu_rejects_negative_and_oversized_answers(e, 0),
        3 => prepare_calc_size_for_spu_rejects_negative_and_oversized_answers(e, 1),
        4 => prepare_calc_size_for_spu_rejects_negative_and_oversized_answers(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_find_agent() {
    Diff::new(
        entry!(0x00cf_dd70, collision_manifolds::hk_agent_nn_machine_find_agent(Ptr, Ptr) -> Ptr),
    )
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_find_agent_searches_the_shorter_list(e, 0),
        1 => prepare_find_agent_searches_the_shorter_list(e, 1),
        2 => prepare_find_agent_searches_the_shorter_list(e, 2),
        3 => prepare_find_agent_searches_the_shorter_list(e, 3),
        4 => prepare_find_agent_searches_the_shorter_list(e, 4),
        5 => prepare_find_agent_searches_the_shorter_list(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_get_collision_spheres_impl() {
    Diff::new(entry!(
        0x00dd_6000,
        collision_manifolds::hkp_convex_translate_shape_get_collision_spheres_impl(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
        ) -> Ptr
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_collision_spheres_are_moved_by_the_translation(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_simple_constraint_contact_mgr_reserve_contact_points_impl() {
    Diff::new(entry!(0x00cf_cc70, collision_manifolds::hkp_simple_constraint_contact_mgr_reserve_contact_points_impl(Ptr, u32) -> u32))
       .goes_by_address(COLLISION_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_reserving_contact_points_refuses_when_the_atom_would_overflow(e, 0),
1=>prepare_reserving_contact_points_refuses_when_the_atom_would_overflow(e, 1),
2=>prepare_reserving_contact_points_refuses_when_the_atom_would_overflow(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_convert_vertex_ids_to_vertices_impl() {
    Diff::new(entry!(
        0x00d5_dd40,
        collision_manifolds::hkp_convex_transform_shape_convert_vertex_ids_to_vertices_impl(
            Ptr<HkpConvexTransformShape>,
            Ptr,
            i32,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_convert_vertex_ids_places_every_vertex_last_to_first(e, 0),
        1 => prepare_convert_vertex_ids_places_every_vertex_last_to_first(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_get_supporting_vertex_impl() {
    Diff::new(entry!(
        0x00d5_dc70,
        collision_manifolds::hkp_convex_transform_shape_get_supporting_vertex_impl(
            Ptr<HkpConvexTransformShape>,
            Ptr,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_supporting_vertex_is_placed_and_keeps_the_childs_w(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_invalidate_tim_in_agent() {
    Diff::new(entry!(
        0x00cf_dbe0,
        collision_manifolds::hk_agent_nn_machine_invalidate_tim_in_agent(Ptr, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_invalidate_tim_calls_the_agent_function_per_type(e, 0),
        1 => prepare_invalidate_tim_calls_the_agent_function_per_type(e, 1),
        2 => prepare_invalidate_tim_calls_the_agent_function_per_type(e, 2),
        3 => prepare_invalidate_tim_calls_the_agent_function_per_type(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_merge_alternate_types() {
    Diff::new(entry!(
        0x00cf_b510,
        collision_manifolds::merge_alternate_types(Ptr<HkpCollisionDispatcher>, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_merge_alternate_type_flags(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_get_maximum_projection() {
    Diff::new(entry!(
        0x00d5_d840,
        collision_manifolds::hkp_convex_transform_shape_get_maximum_projection(
            Ptr<HkpConvexTransformShape>,
            Ptr,
        ) -> f32
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_maximum_projection_places_the_scaled_direction(e))
    .run()
    .assert_same();
}

#[test]
fn collision_register_sphere_agents() {
    Diff::new(entry!(
        0x00d4_4d50,
        collision_manifolds::register_sphere_agents(u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_registration_makes_two_records(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_get_collision_spheres_impl() {
    Diff::new(entry!(
        0x00d5_df10,
        collision_manifolds::hkp_convex_transform_shape_get_collision_spheres_impl(
            Ptr<HkpConvexTransformShape>,
            Ptr,
        ) -> Ptr
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_collision_spheres_are_placed_and_keep_their_radius(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_multi_sphere_agent_linear_cast() {
    Diff::new(entry!(
        0x00d4_46f0,
        collision_manifolds::hkp_multi_sphere_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_31b0])
    .setup(|e, _| prepare_linear_cast_uses_the_first_entrys_agent_for_every_sphere(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_multi_sphere_agent_get_closest_points() {
    Diff::new(entry!(
        0x00d4_44f0,
        collision_manifolds::hkp_multi_sphere_agent_get_closest_points(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_31b0])
    .setup(|e, _| prepare_get_closest_points_sets_only_the_translation(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_multi_sphere_agent_process_collision() {
    Diff::new(entry!(
        0x00d4_43e0,
        collision_manifolds::hkp_multi_sphere_agent_process_collision(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_31b0])
    .setup(|e, _| prepare_process_collision_places_each_sphere_and_calls_its_agent(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_warp_time_in_agent() {
    Diff::new(entry!(
        0x00cf_dc90,
        collision_manifolds::hk_agent_nn_machine_warp_time_in_agent(Ptr, f32, f32, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_warp_time_calls_the_agent_function_per_type(e, 0),
        1 => prepare_warp_time_calls_the_agent_function_per_type(e, 1),
        2 => prepare_warp_time_calls_the_agent_function_per_type(e, 2),
        3 => prepare_warp_time_calls_the_agent_function_per_type(e, 3),
        4 => prepare_warp_time_of_types_four_and_twelve_keeps_a_matching_time(e, 0),
        5 => prepare_warp_time_of_types_four_and_twelve_keeps_a_matching_time(e, 1),
        6 => prepare_warp_time_of_types_four_and_twelve_keeps_a_matching_time(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_get_aabb_impl() {
    Diff::new(entry!(
        0x00dd_6060,
        collision_manifolds::hkp_convex_translate_shape_get_aabb_impl(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
            f32,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_aabb_is_moved_by_the_rotated_translation(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_multi_sphere_agent_get_penetrations() {
    Diff::new(entry!(
        0x00d4_4900,
        collision_manifolds::hkp_multi_sphere_agent_get_penetrations(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_31b0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_penetrations_stops_when_the_collector_says_so(e, 0),
        1 => prepare_get_penetrations_stops_when_the_collector_says_so(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_sphere_closest_points() {
    Diff::new(entry!(
        0x00d4_45e0,
        collision_manifolds::sphere_closest_points(u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_31b0])
    .setup(|e, _| prepare_static_closest_points_goes_through_the_dispatcher_table(e))
    .run()
    .assert_same();
}

#[test]
fn collision_sphere_linear_cast() {
    Diff::new(entry!(
        0x00d4_47f0,
        collision_manifolds::sphere_linear_cast(u32, u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_31b0])
    .setup(|e, _| prepare_static_linear_cast_passes_the_early_out_word(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_cast_ray_impl() {
    Diff::new(entry!(
        0x00dd_60e0,
        collision_manifolds::hkp_convex_translate_shape_cast_ray_impl(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
            Ptr,
            Ptr,
        ) -> Ptr
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cast_ray_moves_the_ray_and_tracks_the_shape_key_depth(e, 0),
        1 => prepare_cast_ray_moves_the_ray_and_tracks_the_shape_key_depth(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_free_debug_tables() {
    Diff::new(entry!(
        0x00cf_bb40,
        collision_manifolds::free_debug_tables(Ptr<HkpCollisionDispatcher>)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_free_debug_tables(e),
        1 => prepare_free_debug_tables_does_nothing_without_tables(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_sphere_penetrations() {
    Diff::new(entry!(
        0x00d4_49f0,
        collision_manifolds::sphere_penetrations(u32, u32, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_31b0])
    .setup(|e, _| prepare_static_get_penetrations_stops_when_the_collector_says_so(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_append_track() {
    Diff::new(entry!(
        0x00cf_f290,
        collision_manifolds::hk_agent_nn_machine_append_track(Ptr, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_append_track_moves_entries_until_the_target_is_full(e),
        1 => prepare_append_track_of_an_empty_source_changes_nothing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_allocate_entry() {
    Diff::new(
        entry!(0x00cf_e820, collision_manifolds::hk_agent_nn_machine_allocate_entry(Ptr) -> Ptr),
    )
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_allocate_entry_uses_room_in_the_last_sector(e),
        1 => prepare_allocate_entry_adds_a_sector_when_the_last_is_full(e, 0),
        2 => prepare_allocate_entry_adds_a_sector_when_the_last_is_full(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_cast_ray_with_collector_impl() {
    Diff::new(entry!(
        0x00d5_dae0,
        collision_manifolds::hkp_convex_transform_shape_cast_ray_with_collector_impl(
            Ptr<HkpConvexTransformShape>,
            Ptr,
            Ptr,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_transform_cast_ray_with_collector_builds_a_child_body(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_collision_dispatcher_calc_content_statistics() {
    Diff::new(entry!(
        0x00cf_bed0,
        collision_manifolds::hkp_collision_dispatcher_calc_content_statistics(
            Ptr<HkpCollisionDispatcher>,
            u32,
            u32,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_calc_content_statistics_reports_the_array_and_factories(e),
        1 => prepare_calc_content_statistics_skips_a_borrowed_array(e, 0),
        2 => prepare_calc_content_statistics_skips_a_borrowed_array(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_register_agent_pair() {
    Diff::new(entry!(
        0x00cf_bcc0,
        collision_manifolds::register_agent_pair(Ptr<HkpCollisionDispatcher>, Ptr, i32, i32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_register_agent2_types(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_translate_shape_cast_ray_with_collector_impl() {
    Diff::new(entry!(
        0x00dd_61b0,
        collision_manifolds::hkp_convex_translate_shape_cast_ray_with_collector_impl(
            Ptr<HkpConvexTranslateShape>,
            Ptr,
            Ptr,
            Ptr,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_cast_ray_with_collector_builds_a_child_body(e))
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_convex_transform_shape_cast_ray_impl() {
    Diff::new(entry!(
        0x00d5_d940,
        collision_manifolds::hkp_convex_transform_shape_cast_ray_impl(
            Ptr<HkpConvexTransformShape>,
            Ptr,
            Ptr,
            Ptr,
        ) -> Ptr
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cast_ray_takes_the_ray_in_and_rotates_the_normal_out(e, 0),
        1 => prepare_cast_ray_takes_the_ray_in_and_rotates_the_normal_out(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_destroy_dispatcher() {
    Diff::new(entry!(
        0x00cf_c140,
        collision_manifolds::destroy_dispatcher(Ptr<HkpCollisionDispatcher>)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destructor_releases_factories_and_the_array(e),
        1 => prepare_destructor_does_not_free_a_borrowed_array(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_get_agent_type() {
    Diff::new(entry!(
        0x00cf_df60,
        collision_manifolds::hk_agent_nn_machine_get_agent_type(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_agent_type_looks_up_the_shape_pair_and_the_swap_flag(e, 0),
        1 => prepare_get_agent_type_looks_up_the_shape_pair_and_the_swap_flag(e, 1),
        2 => prepare_get_agent_type_looks_up_the_shape_pair_and_the_swap_flag(e, 2),
        3 => prepare_get_agent_type_looks_up_the_shape_pair_and_the_swap_flag(e, 3),
        4 => prepare_get_agent_type_of_agent_one_asks_a_per_type_byte(e, 0),
        5 => prepare_get_agent_type_of_agent_one_asks_a_per_type_byte(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_simple_contact_constraint_atom_util_remove_at_and_copy() {
    Diff::new(entry!(
        0x00cf_d950,
        collision_manifolds::hkp_simple_contact_constraint_atom_util_remove_at_and_copy(Ptr, i32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_removing_a_contact_point_moves_the_later_ones_down(e, 0),
        1 => prepare_removing_a_contact_point_moves_the_later_ones_down(e, 1),
        2 => prepare_removing_a_contact_point_moves_the_later_ones_down(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_construct_contact_manager() {
    Diff::new(entry!(0x00cf_d670, collision_manifolds::construct_contact_manager(Ptr, u32, u32, u32) -> Ptr))
       .goes_by_address(COLLISION_CALLS)


       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .goes_by_address(&[0x00d9_2f20])
       .setup(|e,_| prepare_the_contact_manager_constructor_sets_its_fields(e))
       .run().assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_update_shape_collection_filter() {
    Diff::new(entry!(
        0x00cf_eba0,
        collision_manifolds::hk_agent_nn_machine_update_shape_collection_filter(Ptr, Ptr, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_update_shape_collection_filter_calls_the_dispatcher_function(e, 0),
        1 => prepare_update_shape_collection_filter_calls_the_dispatcher_function(e, 1),
        2 => prepare_update_shape_collection_filter_calls_the_dispatcher_function(e, 2),
        3 => prepare_update_shape_collection_filter_resolves_transform_shapes_first(e),
        4 => prepare_the_resolved_bodies_sit_in_the_aligned_exe_frame(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_register_collision_agents() {
    Diff::new(entry!(
        0x00cf_bbe0,
        collision_manifolds::register_collision_agents(Ptr<HkpCollisionDispatcher>, Ptr, i32, i32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_register_agent2_and_agent3_types(e),
        1 => prepare_register_agent2_and_agent3_types_not_predictive(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_destroy_agent() {
    Diff::new(entry!(
        0x00cf_ea30,
        collision_manifolds::hk_agent_nn_machine_destroy_agent(Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_destroy_agent_unlinks_the_entry_from_both_collidables(e),
        1 => prepare_destroy_agent_of_an_unknown_type_only_unlinks(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00c9_09d0])
    .run()
    .assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_process_track() {
    Diff::new(entry!(
        0x00cf_f3c0,
        collision_manifolds::hk_agent_nn_machine_process_track(u32, Ptr, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_process_track_processes_every_entry_of_every_sector(e),
        1 => prepare_process_track_asks_the_entry_object_when_the_agent_added_sweep_records(e),
        2 => prepare_process_track_starts_each_entry_with_no_best_time(e),
        3 => prepare_process_track_stops_at_once_when_the_skip_global_is_one(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_collision_dispatcher_internal_register_collision_agent() {
    Diff::new(entry!(
        0x00cf_b2a0,
        collision_manifolds::hkp_collision_dispatcher_internal_register_collision_agent(
            Ptr<HkpCollisionDispatcher>,
            u32,
            u32,
            i32,
            i32,
            u32,
            u32,
            u32,
            i32,
        )
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .goes_by_address(&[0x00d4_64f0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_register_collision_agent_fills_the_pair(e),
        1 => prepare_register_collision_agent_wildcard_covers_every_type(e),
        2 => prepare_register_collision_agent_follows_shape_inheritance(e),
        3 => prepare_register_collision_agent_writes_the_debug_entry(e),
        4 => prepare_register_collision_agent_warns_when_overriding_a_specialised_agent(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_register_alternate_shape() {
    Diff::new(entry!(
        0x00cf_bf60,
        collision_manifolds::register_alternate_shape(Ptr<HkpCollisionDispatcher>, u32, u32)
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_register_alternate_shape_type_appends_and_grows(e),
        1 => prepare_register_alternate_shape_type_removes_duplicates(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_construct_dispatcher() {
    Diff::new(entry!(
        0x00cf_c030,
        collision_manifolds::construct_dispatcher(
            Ptr<HkpCollisionDispatcher>,
            u32,
            u32,
        ) -> Ptr<HkpCollisionDispatcher>
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_constructor_initialises_the_dispatcher(e),
        1 => prepare_constructor_without_a_factory_takes_no_references(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_reset_dispatch_tables() {
    Diff::new(entry!(
        0x00cf_b080,
        collision_manifolds::reset_dispatch_tables(Ptr<HkpCollisionDispatcher>)
    ))
    .goes_by_address(&[0x00d9_23b0])
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_init_tables_resets_the_agent_tables(e),
        1 => prepare_init_tables_without_debug_tables(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_register_symmetric_agent() {
    Diff::new(entry!(
        0x00cf_bd60,
        collision_manifolds::register_symmetric_agent(
            Ptr<HkpCollisionDispatcher>,
            Ptr,
            i32,
            i32,
        ) -> u32
    ))
    .goes_by_address(COLLISION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_register_agent3_with_symmetric_copy(e),
        1 => prepare_register_agent3_same_types_is_not_mirrored(e),
        2 => prepare_register_agent3_reusing_the_previous_entry(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_hkp_simple_constraint_contact_mgr_set_contact_point_properties() {
    Diff::new(entry!(0x00cf_d800, collision_manifolds::hkp_simple_constraint_contact_mgr_set_contact_point_properties(Ptr, u32, u32, i32, Ptr) -> u32))
       .goes_by_address(COLLISION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_properties_copy_the_ids_of_both_lists_in_their_order(e),
1=>prepare_properties_swap_the_lists_for_the_second_body_and_honour_the_limit(e),
2=>prepare_properties_without_atom_bytes_copy_nothing(e),
3=>prepare_the_properties_root_is_stored_in_the_ecx_slot_of_the_exe_frame(e),
_=>unreachable!(),
})
       .goes_by_address(&[0x00ca_9360])
       .run().assert_same();
}

#[test]
fn collision_hk_agent_nn_machine_create_agent() {
    Diff::new(entry!(0x00cf_e8a0, collision_manifolds::hk_agent_nn_machine_create_agent(Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32, Ptr, u32) -> Ptr))
       .goes_by_address(COLLISION_CALLS)
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_create_agent_links_a_new_entry_into_both_collidables(e),
1=>prepare_create_agent_prepares_a_swept_entry_when_the_agent_has_a_prepare_function(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn collision_hk_agent_machine_process_transformed_shapes() {
    Diff::new(entry!(0x00cf_e1d0, collision_manifolds::hk_agent_machine_process_transformed_shapes(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr))
       .goes_by_address(COLLISION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_process_transformed_shapes_composes_one_level(e),
1=>prepare_process_transformed_shapes_returns_a_plain_body_untouched(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn collision_hkp_simple_contact_constraint_data_free_contact_point() {
    Diff::new(entry!(0x00cf_d200, collision_manifolds::hkp_simple_contact_constraint_data_free_contact_point(Ptr, Ptr, u16) -> i32))
       .goes_by_address(COLLISION_CALLS)

       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_freeing_a_point_updates_the_counters_and_tells_the_constraint_when_the_atom_moved(e),
1=>prepare_freeing_a_point_keeps_the_moved_flag_in_its_id_argument_slot(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn collision_initialize_quality_info() {
    Diff::new(entry!(
        0x00cf_b570,
        collision_manifolds::initialize_quality_info(Ptr<HkpCollisionDispatcher>, Ptr)
    ))
    .goes_by_address(COLLISION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_quality_info_with_continuous_detection(e),
        1 => prepare_quality_info_at_rounding_boundaries(e),
        2 => prepare_quality_info_without_continuous_detection(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn collision_quality_fall_rounds_at_each_x87_multiply() {
    use engine_core::x87::{control_word, set_control_word};

    for native in [false, true] {
        let mut e = Engine::new_untyped_for_test();
        dispatcher_engine(&mut e);
        quality_constants(&mut e);
        install_memset(&mut e);
        let this = dispatcher(&mut e);
        let info = quality_input(&mut e, true);
        e.mem.set_f32(info.addr(), 9.81);
        e.mem.set_f32(info.addr() + 8, 0.123_456_7);
        let saved = control_word();
        let results = [0x007f, 0x027f].map(|word| {
            set_control_word(word);
            if native {
                collision_manifolds::initialize_quality_info(&mut e, this, info);
            } else {
                e.call(0x00cf_b570, &args![this, info]);
            }
            e.mem.u32(this.addr() + 0x1c60 + 8)
        });
        set_control_word(saved);
        assert_eq!(results, [0xbd99_1bb1, 0xbd99_1bb0], "native={native}");
    }
}

#[test]
fn collision_translate_projection_obeys_x87_rounding_direction() {
    use engine_core::x87::{control_word, set_control_word};

    for native in [false, true] {
        let mut e = Engine::new_untyped_for_test();
        let (this, _) = shape(&mut e);
        e.register_double(fake(SLOT_MAXIMUM_PROJECTION), |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        store_vec(
            &mut e,
            this.addr() + TRANSLATION,
            [f32::from_bits(0x3380_0000), 0.0, 0.0, 0.0],
        );
        let direction = Ptr::new(vector_at(&mut e, [1.0, 0.0, 0.0, 0.0]));
        let saved = control_word();
        let results = [0x007f, 0x087f].map(|word| {
            set_control_word(word);
            if native {
                collision_manifolds::hkp_convex_translate_shape_get_maximum_projection(
                    &mut e, this, direction,
                )
            } else {
                e.call(0x00dd_5eb0, &args![this, direction]).f32()
            }
            .to_bits()
        });
        set_control_word(saved);
        assert_eq!(results, [0x3f80_0000, 0x3f80_0001], "native={native}");
    }
}
