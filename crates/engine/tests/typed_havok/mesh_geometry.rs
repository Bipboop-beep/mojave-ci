use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};

use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::mesh_geometry::{self, HkpExtendedMeshShape};

use std::{cell::RefCell, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const AABB_ONES: u32 = 0x010e_c7f0;
const ABSTRACT_RESET_SLOT: u32 = 0x0900_00a0;
const ABS_MASK: u32 = 0x0101_7d10;
const ABS_MASK_UTILITY: u32 = 0x0101_7d10;
const ALLOCATOR: u32 = 0x0900_0000;
const ANSWER_DOUBLE: u32 = 0x0900_0530;
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const BOX_DOUBLE: u32 = 0x0900_0520;
const BOX_FACTOR: u32 = 0x010d_1020;
const BOX_LONGEST_AXIS: u32 = 0x00de_9590;
const BUILD_CONFIG_CONSTRUCTOR: u32 = 0x00d7_4d40;
const BUILD_INDICES_FLOAT: u32 = 0x0106_ea1c;
const CALC_AABB: u32 = 0x00cb_eb70;
const CALC_AABB_OF_POINTERS: u32 = 0x00cb_ebf0;
const CENTRE: u32 = 0x10;
const CHANGE_BASIS: u32 = 0x00cd_5880;
const CHECK_POINT_INSIDE_TRIANGLE: u32 = 0x00de_a6b0;
const CHILD_DOUBLE: u32 = 0x0900_0400;
const CONTAINER: u32 = 0x0930_0000;
const CONTAINER_GET_NUM_CHILD_SHAPES: u32 = 0x00d1_f1e0;
const CONVEX_HULL_BUILD_INDICES: u32 = 0x00d7_6990;
const CONVEX_HULL_CONSTRUCTOR: u32 = 0x00d7_6ca0;
const CONVEX_HULL_DESTRUCTOR: u32 = 0x00d7_6940;
const CONVEX_HULL_FETCH_PLANES: u32 = 0x00d7_6250;
const CONVEX_HULL_GENERATE_GEOMETRY: u32 = 0x00d7_6410;
const CONVEX_TRANSFORM: u32 = 0x00d5_d7a0;
const CONVEX_TRANSFORM_BASE: u32 = 0x00c9_e340;
const CONVEX_VERTICES_FROM_PLANES: u32 = 0x00dd_6270;
const COPY_TRANSFORM: u32 = 0x00cb_21e0;
const CRT_COSINE: u32 = 0x00ec_9f70;
const CRT_FTOL: u32 = 0x00ec_62c0;
const CRT_SINE: u32 = 0x00ec_a0a0;
const CRT_SQRT: u32 = 0x00ec_6040;
const CUBE_CORNERS: [InertiaVec4; 8] = [
    [0.0, 0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, 0.0],
    [1.0, 1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [1.0, 0.0, 1.0, 0.0],
    [1.0, 1.0, 1.0, 0.0],
    [0.0, 1.0, 1.0, 0.0],
];
const CUBE_FACES: [[u32; 3]; 12] = [
    [0, 2, 1],
    [0, 3, 2],
    [4, 5, 6],
    [4, 6, 7],
    [0, 1, 5],
    [0, 5, 4],
    [3, 6, 2],
    [3, 7, 6],
    [0, 4, 7],
    [0, 7, 3],
    [1, 2, 6],
    [1, 6, 5],
];
const CYLINDER_RADIUS: u32 = 0x00d5_71a0;
const CYLINDER_UP: u32 = 0x0126_8390;
const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
const EASY_ALLOC: u32 = 0x00c8_5690;
const EASY_FREE: u32 = 0x00c8_56c0;
const EIGHT: u32 = 0x0102_40b0;
const EMPTY_BOX_FILL: u32 = 0x0104_da48;
const EXTENDED_ABS_MASK: u32 = 0x0101_7d10;
const EXTENDED_SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
const EXTENDED_SIGN_MASK: u32 = 0x010c_44d0;
const FIRST_STEP: u32 = 0x0101_7d00;
const FIVE_AS_DOUBLE: u32 = 0x0102_0998;
const FIVE_D: u32 = 0x0102_0998;
const FLAT_LIMIT: u32 = 0x0107_18c0;
const FOUR_D: u32 = 0x0101_db80;
const FOUR_PI_D: u32 = 0x010c_bf50;
const FREE_DOUBLE: u32 = 0x0900_0510;
const GEOMETRY_ARRAY_RESERVE: u32 = 0x00c9_08c0;
const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;
const GEOMETRY_SIGN_MASK: u32 = 0x010c_44d0;
const GET_DETERMINANT: u32 = 0x00cd_51c0;
const GET_ORIGINAL_VERTICES: u32 = 0x00d5_9200;
const GRADIENT_EPSILON: u32 = 0x0101_41cc;
const GROWTH_AS_DOUBLE: u32 = 0x0102_90f0;
const HALF_AS_DOUBLE: u32 = 0x0101_1588;
const HALF_D: u32 = 0x0101_1588;
const HALF_F32: u32 = 0x0101_6248;
const HALF_FACTORS: u32 = 0x010c_71d0;
const HALF_FLOAT: u32 = 0x0101_6248;
const HK_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const HK_MAP_FIND_KEY: u32 = 0x00cb_18f0;
const HK_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const HK_MAP_INSERT: u32 = 0x00cb_1870;
const HK_MAP_NO_EFFECT: u32 = 0x00a2_9680;
const HK_MAP_REMOVE: u32 = 0x00cb_1fb0;
const HK_MAP_RESERVE: u32 = 0x00cb_1fe0;
const HULL_BEST_PLANE: u32 = 0x00d7_6d90;
const HULL_BUILD_MASS: u32 = 0x00d7_62f0;
const HULL_CENTRE: u32 = 0x00d7_5600;
const HULL_EXPAND: u32 = 0x00d7_7be0;
const HULL_POINT_QUERY: u32 = 0x00d7_6100;
const HULL_ROWS: u32 = 0x00d7_5560;
const HULL_SURFACE_AREA: u32 = 0x00d7_5390;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const IDENTITY_ROWS: [InertiaVec4; 3] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];
const INERTIA: u32 = 0x20;
const INERTIA_HULL_BUILD: u32 = 0x00d7_7200;
const INERTIA_HULL_DIMENSIONS: u32 = 0x00d7_4e10;
const INERTIA_HULL_VOLUME: u32 = 0x00d7_52e0;
const INERTIA_THIRD: u32 = 0x0109_9ee0;
const INITIAL_HALF_EXTENTS: u32 = 0x0104_e148;
const INITIAL_SCALING: u32 = 0x0101_2068;
const IS_DEGENERATE: u32 = 0x00ce_b8d0;
const IS_NORMALIZED_3: u32 = 0x00c7_f520;
const JACOBI_THRESHOLD: u32 = 0x010c_b428;
const JITTER_SCALE: u32 = 0x0101_3ea4;
const LANE_MASK: u32 = 0x010c_4c10;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const LARGE_FLOAT: u32 = 0x0104_da48;
const LINE_SHAPE_VTABLE: u32 = 0x010e_ad94;
const MARGIN_SEED: u32 = 0x011b_153c;
const MASS: u32 = 4;
const MATH_ACOS: u32 = 0x00c7_4a70;
const MATRIX_ADD: u32 = 0x00cd_5140;
const MATRIX_SET_INVERSE: u32 = 0x00de_8c50;
const MATRIX_SET_PRODUCT: u32 = 0x00de_8da0;
const MATRIX_SCALE: u32 = 0x00cd_4c70;
const MATRIX_SUB: u32 = 0x00cd_5180;
const MEMORY_ROUTER_GETTER_UTILITY: u32 = 0x00c8_5750;
const MINIMUM_CROSS_LENGTH: u32 = 0x0103_2980;
const MINIMUM_SIDE: u32 = 0x010c_bf48;
const MINIMUM_VOLUME_D: u32 = 0x010c_bf48;
const MINUS_ONE_AS_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_F32: u32 = 0x0101_2054;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MINUS_THREE_EIGHTHS_D: u32 = 0x010c_bf60;
const NEARLY_ONE_D: u32 = 0x010c_bf70;
const NEXT_DOUBLE: u32 = 0x0900_0410;
const NINE_AS_DOUBLE: u32 = 0x0102_e438;
const NINE_D: u32 = 0x0102_e438;
const NODE: u32 = 0x0910_0000;
const NODE_AT: u32 = 0x00d9_a4c0;
const NODE_MANAGER_DESTRUCTOR: u32 = 0x00d9_c010;
const OFF_DIAGONAL_LIMIT: u32 = 0x0109_59f4;
const ONES: u32 = 0x010e_c7f0;
const ONE_AS_DOUBLE: u32 = 0x0101_2070;
const ONE_D: u32 = 0x0101_2070;
const ONE_FLOAT_UTILITY: u32 = 0x0101_2068;
const PI_D: u32 = 0x0101_ff40;
const POINT_TO_LINE_DISTANCE: u32 = 0x00de_94b0;
const PROJECTION_DIVISORS: [(u32, u32); 9] = [
    (0x10, 0x0103_4208),
    (0x18, 0x0103_5710),
    (0x24, 0x0102_fc70),
    (0x14, 0x010a_57b8),
    (0x20, 0x010a_57b0),
    (0x30, 0x0107_4f30),
    (0x1c, 0x0103_56d8),
    (0x28, 0x0101_2638),
    (0x2c, 0x010c_bf58),
];
const QUARTER_D: u32 = 0x0102_90b0;
const QUATERNION_GET_ANGLE: u32 = 0x00c7_4c20;
const QUATERNION_SET_AXIS_ANGLE: u32 = 0x00cb_2450;
const QUERY_AABB: u32 = 0x00d1_d570;
const QUERY_NEAREST: u32 = 0x00d1_dbb0;
const QUERY_TREE_COLLISION: u32 = 0x00d1_d5a0;
const QUERY_TREE_COLLISION_POINTERS: u32 = 0x00d1_d890;
const REFERENCED_OBJECT_ADD: u32 = 0x00c9_0510;
const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
const RETRY_PARAMETER: u32 = 0x0101_3ea4;
const ROTATION_BASIS: u32 = 0x00d5_ac50;
const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;
const SEGMENT_DISTANCE: u32 = 0x00de_a450;
const SET_INERTIA: u32 = 0x00ca_8920;
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
const SHAPE: u32 = 0x0920_0000;
const SHAPES_SUBPART_COPY: u32 = 0x00d4_ad60;
const SHAPE_COLLECTION_CONSTRUCT: u32 = 0x00d2_1410;
const SIGN_MASK: u32 = 0x010c_44d0;
const SIZED_ALLOC_DOUBLE: u32 = 0x0900_0500;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
const SPHERE_EPSILON: u32 = 0x0107_18c0;
const SPHERE_MOMENT_FACTOR: u32 = 0x0102_90c0;
const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
const SPLIT_TOLERANCE: u32 = 0x0107_18c0;
const SQUARE: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];
const SQUARE_TO_DIRECTION: u32 = 0x00de_9650;
const START_MAXIMUM: u32 = 0x010d_1010;
const START_MINIMUM: u32 = 0x010d_1014;
const STOP_STEP: u32 = 0x010d_1018;
const STRING_BUFFER_APPEND: u32 = 0x00cc_01c0;
const STRING_BUFFER_APPEND_FLOAT: u32 = 0x00cc_0320;
const STRING_BUFFER_APPEND_INT: u32 = 0x00cc_0280;
const TENTH_D: u32 = 0x0101_ffa0;
const THIRD_F32: u32 = 0x0106_c2e0;
const THIRD_FLOAT: u32 = 0x0106_c2e0;
const THREE_AS_DOUBLE: u32 = 0x0102_1928;
const THREE_D: u32 = 0x0102_1928;
const THREE_EIGHTHS_D: u32 = 0x010c_bf68;
const THREE_F32: u32 = 0x0101_7718;
const THREE_FLOAT: u32 = 0x0101_7718;
const TINY_AREA: u32 = 0x010c_bf78;
const TOLERANCE: u32 = 0x0101_7d00;
const TRANSFORM_SET_MUL: u32 = 0x00cb_2240;
const TREE_BUILD: u32 = 0x00d9_d650;
const TREE_CLEAR: u32 = 0x00d9_be30;
const TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
const TREE_INSERT: u32 = 0x00d9_d110;
const TRIANGLES_INTERSECT: u32 = 0x00de_ab10;
const TRIANGLES_SUBPART_COPY: u32 = 0x00d4_abf0;
const TRIANGLE_RADIUS: u32 = 0x011b_153c;
const TRIANGLE_THICKNESS: u32 = 0x00c9_8210;
const TRIANGLE_VERTEX_0: u32 = 0x08;
const TWELVE_AS_DOUBLE: u32 = 0x0103_5710;
const TWELVE_D: u32 = 0x0103_5710;
const TWO_D: u32 = 0x0101_1590;
const VOLUME: u32 = 0;
const ZERO_F32: u32 = 0x0101_1d78;
const MESH_CALLS: &[u32] = &[
    0x00a2_9680,
    0x00c6_cd00,
    0x00c7_4a70,
    0x00c7_4c20,
    0x00c7_f640,
    0x00c7_f700,
    0x00c8_5690,
    0x00c8_5750,
    0x00c9_08c0,
    0x00c9_0940,
    0x00c9_e340,
    0x00ca_8920,
    0x00cb_1600,
    0x00cb_1a90,
    0x00cb_1fb0,
    0x00cb_21e0,
    0x00cb_2240,
    0x00cb_2450,
    0x00cb_2d90,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cc_e530,
    0x00cd_8160,
    0x00ce_baf0,
    0x00ce_bbb0,
    0x00ce_be80,
    0x00ce_bf30,
    0x00ce_c000,
    0x00ce_c3d0,
    0x00ce_c6b0,
    0x00ce_c7f0,
    0x00ce_d090,
    0x00ce_d390,
    0x00ce_d6b0,
    0x00ce_dec0,
    0x00ce_e290,
    0x00ce_eca0,
    0x00ce_f6d0,
    0x00ce_ff00,
    0x00d1_d570,
    0x00d2_1410,
    0x00d5_5520,
    0x00d5_5680,
    0x00d5_58b0,
    0x00d5_5950,
    0x00d5_5ce0,
    0x00d5_6160,
    0x00d5_62f0,
    0x00d5_6880,
    0x00d5_71a0,
    0x00d5_a6e0,
    0x00d5_ac50,
    0x00d5_ad60,
    0x00d5_ae60,
    0x00d5_b2a0,
    0x00d5_b440,
    0x00d5_b640,
    0x00d5_b990,
    0x00d5_bb10,
    0x00d5_bb80,
    0x00d5_bce0,
    0x00d5_beb0,
    0x00d5_c060,
    0x00d5_c1a0,
    0x00d5_c6d0,
    0x00d7_4d40,
    0x00d7_4e10,
    0x00d7_6100,
    0x00d7_62f0,
    0x00d7_6940,
    0x00d7_6ca0,
    0x00d9_a4c0,
    0x00d9_be30,
    0x00d9_c010,
    0x00e1_14c0,
    0x00e1_1510,
    0x00e1_1520,
    0x00e1_18e0,
    0x00e1_4d10,
    0x00e1_7f40,
    0x00e1_8b70,
    0x00e1_8ed0,
    0x00e1_bd30,
    0x00e2_2c80,
    0x00e2_3af0,
    0x00e2_4760,
    0x00e2_6010,
    0x00e2_7df0,
    0x00e2_7ea0,
    0x00ec_6040,
    0x00ec_62c0,
];

type HeapLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
type MapStore = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
type CallLog = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Frees = Rc<RefCell<Vec<(u32, u32)>>>;
type InertiaVec4 = [f32; 4];
type ExtendedVec4 = [f32; 4];
type GeometryVec4 = [f32; 4];
fn extended_store_vec(e: &mut Engine, address: u32, vector: ExtendedVec4) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(address + 4 * lane as u32, value);
    }
}
fn store_vec4(e: &mut Engine, at: u32, v: GeometryVec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, lane.to_bits());
    }
}
fn load_vec4(e: &Engine, at: u32) -> GeometryVec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: GeometryVec4, b: GeometryVec4) -> GeometryVec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn inertia_store_vec(e: &mut Engine, addr: u32, v: InertiaVec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(addr + 4 * lane as u32, value);
    }
}
fn inertia_load_vec(e: &Engine, addr: u32) -> InertiaVec4 {
    std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
}
fn inertia_copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn geometry_sum3(v: GeometryVec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn mark_edge(e: &mut Engine, triangle: u32, edge: u32) {
    let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
    let to = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
    let (owner, owner_edge) = edge_mark_owner(e, triangle, edge, from, to);
    set_edge_mark(e, owner, owner_edge);
}
fn build_local_triangulator(e: &mut Engine, t: u32) {
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u16(t + 0xe, 1);
    e.mem.set_u32(t + 0x18, 0x8000_0000);
    e.mem.set_u32(t + 0x30, 0x8000_0000);
    e.mem.set_u32(t + 0x258, 0x8000_0000);
    e.mem.set_u32(t + 0x40, t + 0x4c);
    e.mem.set_u32(t, 0x010e_b0e0);
    e.mem.set_u32(t + 8, 0x010e_b088);
    for word in [
        0x10u32, 0x14, 0x1c, 0x20, 0x28, 0x2c, 0x34, 0x38, 0x44, 0x24c, 0x250, 0x254,
    ] {
        e.mem.set_u32(t + word, 0);
    }
    e.mem.set_u32(t + 0x48, 0x8000_0040);
}
fn near_record(
    e: &Engine,
    at: u32,
    (volume, mass): (f64, f64),
    centre: [f64; 3],
    diagonal: [f64; 3],
) {
    near(e.mem.f32(at + VOLUME), volume);
    near(e.mem.f32(at + MASS), mass);
    let found = inertia_load_vec(e, at + CENTRE);
    for lane in 0..3 {
        near(found[lane], centre[lane]);
    }
    let rows = rows_at(e, at + INERTIA);
    for axis in 0..3 {
        near(rows[axis][axis], diagonal[axis]);
    }
}

fn near(actual: f32, expected: f64) {
    let allowed = 1e-4 * expected.abs().max(1.0);
    assert!(
        (f64::from(actual) - expected).abs() <= allowed,
        "{actual} against {expected}"
    );
}

fn rows_at(e: &Engine, at: u32) -> [InertiaVec4; 3] {
    [0, 1, 2].map(|row| inertia_load_vec(e, at + 0x10 * row))
}

fn container_shape(e: &mut Engine, log: &Log, children: Vec<u32>) -> u32 {
    let container = logging_object(e, log, CONTAINER);
    let keys = children.len() as u32;
    e.register_double(CONTAINER + 8, move |_, _| Ret {
        eax: if keys == 0 { u32::MAX } else { 0 },
        ..Ret::default()
    });
    e.register_double(CONTAINER + 0xc, move |_, a| Ret {
        eax: if a[1] + 1 < keys { a[1] + 1 } else { u32::MAX },
        ..Ret::default()
    });
    let sink = Rc::clone(log);
    e.register_double(CONTAINER + 0x14, move |_, a| {
        sink.borrow_mut().push((CONTAINER + 0x14, a.to_vec()));
        Ret {
            eax: children[a[1] as usize],
            ..Ret::default()
        }
    });
    let shape = logging_object(e, log, SHAPE);
    e.mem.set_u32(shape + 0xc, 7);
    let sink = Rc::clone(log);
    e.register_double(SHAPE + 0x10, move |_, a| {
        sink.borrow_mut().push((SHAPE + 0x10, a.to_vec()));
        Ret {
            eax: container,
            ..Ret::default()
        }
    });
    shape
}

fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (lane, word) in value.iter().enumerate() {
        e.mem.set_f32(address + 4 * lane as u32, *word);
    }
}

fn geometry_rows_at(e: &mut Engine, rows: &[GeometryVec4]) -> u32 {
    let at = e.mem.alloc(0x10 * rows.len() as u32 + 0x10);
    for (i, row) in rows.iter().enumerate() {
        store_vec4(e, at + 0x10 * i as u32, *row);
    }
    at
}

fn router(e: &mut Engine, log: &CallLog) -> u32 {
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0xc, SIZED_ALLOC_DOUBLE);
    e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER_GETTER_UTILITY, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    let sink = Rc::clone(log);
    e.register_double(SIZED_ALLOC_DOUBLE, move |e, a| {
        let wanted = e.mem.u32(a[1]);
        sink.borrow_mut().push((SIZED_ALLOC_DOUBLE, vec![wanted]));
        e.mem.set_u32(a[1], wanted + 4);
        Ret {
            eax: e.mem.alloc(wanted + 4),
            ..Ret::default()
        }
    });
    record(e, log, FREE_DOUBLE, 0);
    allocator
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

fn assert_close(actual: f32, expected: f32, tolerance: f32) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} is not within {tolerance} of {expected}"
    );
}

fn install_tree_query(e: &mut Engine) -> Rc<std::cell::Cell<u32>> {
    let candidate = Rc::new(std::cell::Cell::new(0u32));
    let found = Rc::clone(&candidate);
    e.register_double(TREE_CLEAR, |_, _| Ret::default());
    e.register_double(TREE_BUILD, |_, _| Ret::default());
    e.register_double(QUERY_AABB, move |e, a| {
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, found.get());
        e.mem.set_u32(a[2] + 4, data);
        e.mem.set_u32(a[2] + 8, 1);
        e.mem.set_u32(a[2] + 0xc, 0x8000_0004);
        Ret::default()
    });
    candidate
}

fn transform_doubles(e: &mut Engine) {
    fn apply(e: &mut Engine, out: u32, rows: u32, point: u32, translate: bool) {
        let p = load_vec4(e, point);
        let mut result = [0.0f32; 4];
        for (k, slot) in result.iter_mut().take(3).enumerate() {
            let row = load_vec4(e, rows + 0x10 * k as u32);
            *slot = row[0] * p[0] + row[1] * p[1] + row[2] * p[2];
            if translate {
                *slot += e.mem.f32(rows + 0x30 + 4 * k as u32);
            }
        }
        store_vec4(e, out, result);
    }
    e.register_double(0x00cd_4f10, |_, _| Ret::default());
    e.register_double(SET_ROTATED_DIR, |e, a| {
        apply(e, a[0], a[1], a[2], false);
        Ret::default()
    });
    e.register_double(EXTENDED_SET_TRANSFORMED_POS, |e, a| {
        apply(e, a[0], a[1], a[2], true);
        Ret::default()
    });
    e.register_double(COPY_TRANSFORM, |e, a| {
        for k in 0..4 {
            let v = load_vec4(e, a[1] + 0x10 * k);
            store_vec4(e, a[0] + 0x10 * k, v);
        }
        Ret::default()
    });
}

fn transform_at(e: &mut Engine, translation: InertiaVec4) -> u32 {
    put_vecs(
        e,
        &[
            IDENTITY_ROWS[0],
            IDENTITY_ROWS[1],
            IDENTITY_ROWS[2],
            translation,
        ],
    )
}

fn put_vecs(e: &mut Engine, vectors: &[InertiaVec4]) -> u32 {
    let at = e.mem.alloc(0x10 * vectors.len() as u32);
    for (index, v) in vectors.iter().enumerate() {
        inertia_store_vec(e, at + 0x10 * index as u32, *v);
    }
    at
}

fn vertices(e: &mut Engine) -> u32 {
    let vertices = e.mem.alloc(0x60);
    for i in 0..8u32 {
        for lane in 0..3 {
            e.mem
                .set_f32(vertices + 12 * i + 4 * lane, (i + 10 * lane) as f32);
        }
    }
    vertices
}

fn extended_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.mem.set_u32(TRIANGLE_RADIUS, 0x3d4c_cccd);
    e.mem.set_u32(DEGENERACY_TOLERANCE, 0x33d6_bf95);
    for (lane, word) in [!0u32, !0, !0, 0].into_iter().enumerate() {
        e.mem.set_u32(LANE_MASK + 4 * lane as u32, word);
    }
}

fn install_hk_map(e: &mut Engine) -> MapStore {
    let store: MapStore = Rc::new(RefCell::new(std::collections::HashMap::new()));
    let entries = Rc::clone(&store);
    e.register_double(HK_MAP_INSERT, move |e, a| {
        let (map, key, value) = (a[0], a[2], a[3]);
        if entries.borrow_mut().insert((map, key), value).is_none() {
            let count = e.mem.u32(map + 4);
            e.mem.set_u32(map + 4, count + 1);
            if e.mem.u32(map + 8) == 0xffff_ffff {
                let data = e.mem.alloc(8 * 32);
                for slot in 0..32 {
                    e.mem.set_u32(data + 8 * slot, 0xffff_ffff);
                }
                e.mem.set_u32(map, data);
                e.mem.set_u32(map + 8, 31);
            }
            let (data, mask) = (e.mem.u32(map), e.mem.u32(map + 8));
            let mut slot = key & mask;
            while e.mem.u32(data + 8 * slot) != 0xffff_ffff {
                slot = (slot + 1) & mask;
            }
            e.mem.set_u32(data + 8 * slot, key);
            e.mem.set_u32(data + 8 * slot + 4, value);
        } else if let Some(slot) = map_slot_of(e, map, key) {
            e.mem.set_u32(slot + 4, value);
        }
        Ret::default()
    });
    let entries = Rc::clone(&store);
    e.register_double(HK_MAP_GET_WITH_DEFAULT, move |_, a| Ret {
        eax: entries.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
        ..Ret::default()
    });
    let entries = Rc::clone(&store);
    e.register_double(HK_MAP_REMOVE, move |e, a| {
        let found = entries.borrow_mut().remove(&(a[0], a[1])).is_some();
        if found {
            let count = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 4, count - 1);
            if let Some(slot) = map_slot_of(e, a[0], a[1]) {
                e.mem.set_u32(slot, 0xffff_ffff);
            }
        }
        Ret {
            eax: u32::from(!found),
            ..Ret::default()
        }
    });
    let entries = Rc::clone(&store);
    e.register_double(HK_MAP_CLEAR_AND_DEALLOCATE, move |e, a| {
        entries.borrow_mut().retain(|(map, _), _| *map != a[0]);
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0xffff_ffff);
        Ret::default()
    });
    e.register_double(HK_MAP_FIND_KEY, move |e, a| {
        let mask = e.mem.u32(a[0] + 8);
        let slot = map_slot_of(e, a[0], a[1]);
        Ret {
            eax: slot.map_or(mask.wrapping_add(1), |slot| (slot - e.mem.u32(a[0])) / 8),
            ..Ret::default()
        }
    });
    e.register_double(HK_MAP_RESERVE, |_, _| Ret::default());
    e.register_double(HK_MAP_NO_EFFECT, |_, _| Ret::default());
    store
}

fn map_slot_of(e: &Engine, map: u32, key: u32) -> Option<u32> {
    let (data, mask) = (e.mem.u32(map), e.mem.u32(map + 8));
    if mask == 0xffff_ffff {
        return None;
    }
    (0..=mask)
        .map(|slot| data + 8 * slot)
        .find(|slot| e.mem.u32(*slot) == key)
}

fn put_rows(e: &mut Engine, rows: [InertiaVec4; 3]) -> u32 {
    put_vecs(e, &rows)
}

fn new_log() -> CallLog {
    Rc::new(RefCell::new(Vec::new()))
}

fn triangle_list(e: &Engine, mesh: u32) -> Vec<u32> {
    let mut list = Vec::new();
    let mut triangle = e.mem.u32(mesh + 0x2c);
    while triangle != 0 {
        list.push(triangle);
        triangle = e.mem.u32(triangle);
    }
    list
}

fn install_welding_tree(e: &mut Engine) {
    let inserted: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
    e.register_double(TREE_CONSTRUCTOR, |_, _| Ret::default());
    e.register_double(TREE_CLEAR, |_, _| Ret::default());
    e.register_double(NODE_MANAGER_DESTRUCTOR, |_, _| Ret::default());
    e.register_double(EXTENDED_SET_TRANSFORMED_POS, |e, a| {
        for word in 0..4 {
            let value = e.mem.u32(a[2] + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, value);
        }
        Ret::default()
    });
    let list = Rc::clone(&inserted);
    e.register_double(TREE_INSERT, move |_, a| {
        list.borrow_mut().push(a[2]);
        Ret::default()
    });
    let list = Rc::clone(&inserted);
    e.register_double(QUERY_AABB, move |e, a| {
        let collector = a[2];
        let point = vec_at(e, collector + 0x10);
        let limit = e.mem.f32(collector + 0x20);
        for vertex in list.borrow().iter() {
            let at = vec_at(e, vertex + 0x10);
            let squared: f32 = (0..3).map(|lane| (at[lane] - point[lane]).powi(2)).sum();
            if squared <= limit {
                e.mem.set_u32(collector + 0x24, *vertex);
                break;
            }
        }
        Ret::default()
    });
}

fn vec_at(e: &Engine, address: u32) -> [f32; 4] {
    std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
}

fn install_ftol(e: &mut Engine) {
    e.register_double(CRT_FTOL, |_, a| Ret {
        eax: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)) as i32 as u32,
        ..Ret::default()
    });
}

fn single_triangle_mesh(e: &mut Engine, positions: [[f32; 4]; 3]) -> (u32, u32) {
    let (mesh, _, triangles) = pooled_mesh(e, &positions, &[[0, 1, 2]]);
    (mesh, triangles[0])
}

fn pooled_mesh(
    e: &mut Engine,
    positions: &[[f32; 4]],
    corners: &[[usize; 3]],
) -> (u32, Vec<u32>, Vec<u32>) {
    let mesh = new_mesh(e);
    let source = e.mem.alloc(0x50);
    let vertices: Vec<u32> = positions
        .iter()
        .map(|position| {
            let vertex = e.call(0x00e2_4140, &args![mesh + 0x08, source]).u32();
            put_vec(e, vertex + 0x10, *position);
            vertex
        })
        .collect();
    let triangles: Vec<u32> = corners
        .iter()
        .map(|corner| {
            let triangle = e.call(0x00e2_41a0, &args![mesh + 0x20, source]).u32();
            for (slot, index) in corner.iter().enumerate() {
                e.mem
                    .set_u32(triangle + 8 + 4 * slot as u32, vertices[*index]);
            }
            triangle
        })
        .collect();
    (mesh, vertices, triangles)
}

fn new_mesh(e: &mut Engine) -> u32 {
    e.mem.alloc(0x260)
}

fn octahedron(e: &mut Engine) -> (u32, Vec<u32>) {
    let (mesh, _, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, -1.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0, 1.0],
            [0.0, -1.0, 0.0, 1.0],
        ],
        &[
            [0, 2, 3],
            [0, 3, 4],
            [0, 4, 5],
            [0, 5, 2],
            [1, 3, 2],
            [1, 4, 3],
            [1, 5, 4],
            [1, 2, 5],
        ],
    );
    link_triangles(e, &triangles);
    (mesh, triangles)
}

fn link_triangles(e: &mut Engine, triangles: &[u32]) {
    let corner = |e: &Engine, triangle: u32, edge: u32| e.mem.u32(triangle + 8 + 4 * edge);
    for &first in triangles {
        for edge in 0..3u32 {
            let (from, to) = (
                corner(e, first, edge),
                corner(e, first, (9 >> (2 * edge)) & 3),
            );
            for &second in triangles {
                for other in 0..3u32 {
                    if corner(e, second, other) == to
                        && corner(e, second, (9 >> (2 * other)) & 3) == from
                    {
                        e.mem.set_u32(first + 0x14 + 4 * edge, second + other);
                    }
                }
            }
        }
    }
}

fn reserve_double(e: &mut Engine, log: &CallLog) {
    let log = Rc::clone(log);
    e.register_double(GEOMETRY_ARRAY_RESERVE, move |e, a| {
        log.borrow_mut().push((GEOMETRY_ARRAY_RESERVE, a.to_vec()));
        let (array, capacity, element) = (a[1], a[2], a[3]);
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let block = e.mem.alloc(capacity * element);
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(block + byte, value);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
        Ret::default()
    });
}

fn memory_system(e: &mut Engine) -> (u32, Frees) {
    let frees: Frees = Rc::default();
    e.put_vtable(0x4400_7000, &[0, 0, 0, 0x4400_7001, 0x4400_7002]);
    e.register_double(0x4400_7001, |e, a| {
        let size = e.mem.u32(a[1]);
        Ret {
            eax: e.mem.alloc(size),
            ..Ret::default()
        }
    });
    let sink = Rc::clone(&frees);
    e.register_double(0x4400_7002, move |_, a| {
        sink.borrow_mut().push((a[1], a[2]));
        Ret::default()
    });
    e.register_double(EASY_ALLOC, |e, a| Ret {
        eax: e.mem.alloc(a[1]),
        ..Ret::default()
    });
    let sink = Rc::clone(&frees);
    e.register_double(EASY_FREE, move |_, a| {
        sink.borrow_mut().push((a[1], 0));
        Ret::default()
    });
    let allocator = e.mem.alloc(8);
    e.mem.set_u32(allocator, 0x4400_7000);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    let arena = e.mem.alloc(0x4000);
    e.mem.set_u32(router, arena);
    e.register_double(MEMORY_ROUTER_GETTER_UTILITY, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.register_double(GEOMETRY_ARRAY_RESERVE, |e, a| {
        let (array, capacity, element) = (a[1], a[2], a[3]);
        grow_array(e, array, capacity, element);
        Ret::default()
    });
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let array = a[1];
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) * 2;
        grow_array(e, array, capacity.max(4), a[2]);
        Ret::default()
    });
    (router, frees)
}

fn grow_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
    let data = e.mem.alloc(capacity * element);
    let old = e.mem.u32(array);
    for i in 0..e.mem.u32(array + 4) * element {
        let byte = e.mem.u8(old + i);
        e.mem.set_u8(data + i, byte);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 8, capacity);
}

fn corners_of(e: &Engine, triangle: u32) -> Vec<u32> {
    (0..3)
        .map(|slot| e.mem.u32(triangle + 8 + 4 * slot))
        .collect()
}

fn box_engine(e: &mut Engine) {
    extended_engine(e);
    e.mem.set_f32(EMPTY_BOX_FILL, 1.0e30);
    for lane in 0..4 {
        e.mem.set_u32(EXTENDED_SIGN_MASK + 4 * lane, 0x8000_0000);
        e.mem.set_f32(HALF_FACTORS + 4 * lane, 0.5);
        e.mem.set_u32(EXTENDED_ABS_MASK + 4 * lane, 0x7fff_ffff);
    }
    e.mem.set_f32(TOLERANCE, 0.001);
    extended_store_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
    e.mem.set_f32(INITIAL_SCALING, 1.0);
    e.mem.set_f32(INITIAL_HALF_EXTENTS, 0.25);
}

fn vector(e: &mut Engine, lanes: GeometryVec4) -> u32 {
    let at = e.mem.alloc(16);
    store_vec4(e, at, lanes);
    at
}

fn put_index(e: &mut Engine, address: u32, width: u32, value: u32) {
    match width {
        1 => e.mem.set_u8(address, value as u8),
        2 => e.mem.set_u16(address, value as u16),
        _ => e.mem.set_u32(address, value),
    }
}

fn heap(e: &mut Engine, log: &Log) -> (u32, u32) {
    let stack = e.mem.alloc(0x1000);
    let allocator = logging_object(e, log, ALLOCATOR);
    e.register_double(ALLOCATOR + 0xc, |e, a| {
        let size = e.mem.u32(a[1]);
        Ret {
            eax: e.mem.alloc(size),
            ..Ret::default()
        }
    });
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router, stack);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER_GETTER_UTILITY, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    for (address, grow) in [(GEOMETRY_ARRAY_RESERVE, false), (ARRAY_RESERVE_MORE, true)] {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push((address, a.to_vec()));
            let array = a[1];
            let (data, size) = (e.mem.u32(array), e.mem.u32(array + 4));
            let (capacity, element) = if grow {
                ((e.mem.u32(array + 8) & 0x3fff_ffff).max(1) * 2, a[2])
            } else {
                (a[2], a[3])
            };
            let moved = if size > 0 {
                e.mem.bytes(data, size * element)
            } else {
                Vec::new()
            };
            let buffer = e.mem.alloc(capacity * element);
            e.mem.write(buffer, &moved);
            e.mem.set_u32(array, buffer);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }
    (router, stack)
}

fn new_triangulator(e: &mut Engine) -> u32 {
    let triangulator = e.mem.alloc(0x700);
    build_local_triangulator(e, triangulator);
    e.mem.set_u32(0x010e_b088 + 0xc, ABSTRACT_RESET_SLOT);
    e.register_double(ABSTRACT_RESET_SLOT, |e, a| {
        e.call(0x00e2_4a80, &args![a[0]]);
        Ret::default()
    });
    e.call(0x00e2_75d0, &args![triangulator, 1u32]);
    triangulator
}

fn assert_eigenvectors(axes: &[GeometryVec4; 3], a: &[GeometryVec4; 3]) {
    for (i, v) in axes.iter().enumerate() {
        assert_close(geometry_sum3(mul4(*v, *v)), 1.0, 1e-4);
        for w in &axes[i + 1..] {
            assert_close(geometry_sum3(mul4(*v, *w)), 0.0, 1e-4);
        }
        let image = [0, 1, 2].map(|k| geometry_sum3(mul4(a[k], *v)));
        let value = image[0] * v[0] + image[1] * v[1] + image[2] * v[2];
        for (got, lane) in image.iter().zip(v) {
            assert_close(*got, value * lane, 1e-3);
        }
    }
}

fn triangle_subpart(e: &mut Engine, subpart: u32, vertices: u32, indices: (u32, u32, u8, u8)) {
    let (base, stride, index_type, mask) = indices;
    e.mem.set_u32(subpart + 0x18, vertices);
    e.mem.set_u32(subpart + 0x1c, 12);
    e.mem.set_u32(subpart + 0x40, base);
    e.mem.set_u32(subpart + 0x44, stride);
    e.mem.set_u8(subpart + 0x48, index_type);
    e.mem.set_u8(subpart + 0x49, mask);
}

fn new_geometry(e: &mut Engine, positions: [[f32; 4]; 3]) -> u32 {
    let geometry = e.mem.alloc(0x18);
    let vertices = e.mem.alloc(0x30);
    let records = e.mem.alloc(0x10);
    for (slot, position) in positions.into_iter().enumerate() {
        put_vec(e, vertices + 0x10 * slot as u32, position);
        e.mem.set_u32(records + 4 * slot as u32, slot as u32);
    }
    e.mem.set_u32(geometry, vertices);
    e.mem.set_u32(geometry + 4, 3);
    e.mem.set_u32(geometry + 8, 3);
    e.mem.set_u32(geometry + 0xc, records);
    e.mem.set_u32(geometry + 0x10, 1);
    e.mem.set_u32(geometry + 0x14, 1);
    geometry
}

fn tetrahedron_without_base(e: &mut Engine) -> (u32, Vec<u32>, Vec<u32>) {
    let (mesh, vertices, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [10.0, 0.0, 0.0, 1.0],
            [0.0, 10.0, 0.0, 1.0],
            [0.0, 0.0, 10.0, 1.0],
        ],
        &[[0, 3, 1], [1, 3, 2], [2, 3, 0]],
    );
    link_triangles(e, &triangles);
    (mesh, vertices, triangles)
}

fn move_double(e: &mut Engine, log: &CallLog) {
    let log = Rc::clone(log);
    e.register_double(EXTENDED_SET_TRANSFORMED_POS, move |e, a| {
        let (out, transform, vector) = (a[0], a[1], a[2]);
        let mut words = vec![transform];
        words.extend((0..4).map(|lane| e.mem.u32(vector + 4 * lane)));
        log.borrow_mut().push((EXTENDED_SET_TRANSFORMED_POS, words));
        for lane in 0..4 {
            let moved = e.mem.f32(vector + 4 * lane) + e.mem.f32(transform + 0x30 + 4 * lane);
            e.mem.set_f32(out + 4 * lane, moved);
        }
        Ret::default()
    });
}

fn install_heap(e: &mut Engine) -> HeapLog {
    let log: HeapLog = Rc::new(RefCell::new(Vec::new()));
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 4, 0x0900_0004);
    e.mem.set_u32(vtable + 8, 0x0900_0008);
    e.mem.set_u32(vtable + 0x0c, 0x0900_000c);
    e.mem.set_u32(vtable + 0x10, 0x0900_0010);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER_GETTER_UTILITY, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    let allocations = Rc::clone(&log);
    e.register_double(0x0900_0004, move |e, a| {
        allocations.borrow_mut().push((4, a[1], 0));
        Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        }
    });
    let frees = Rc::clone(&log);
    e.register_double(0x0900_0008, move |e, a| {
        frees.borrow_mut().push((8, a[1], a[2]));
        e.mem.free(a[1]);
        Ret::default()
    });
    let array_allocations = Rc::clone(&log);
    e.register_double(0x0900_000c, move |e, a| {
        let bytes = e.mem.u32(a[1]);
        array_allocations.borrow_mut().push((0x0c, bytes, 0));
        Ret {
            eax: e.mem.alloc(bytes),
            ..Ret::default()
        }
    });
    let storage_frees = Rc::clone(&log);
    e.register_double(0x0900_0010, move |e, a| {
        storage_frees.borrow_mut().push((0x10, a[1], a[2]));
        e.mem.free(a[1]);
        Ret::default()
    });
    e.register_double(GEOMETRY_ARRAY_RESERVE, array_reserve_double);
    e.register_double(ARRAY_RESERVE_MORE, array_grow_double);
    log
}

fn array_grow_double(e: &mut Engine, a: &[u32]) -> Ret {
    let (array, element) = (a[1], a[2]);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    let wanted = if capacity < 2 { 4 } else { capacity * 2 };
    array_reserve_double(e, &[a[0], array, wanted, element])
}

fn array_reserve_double(e: &mut Engine, a: &[u32]) -> Ret {
    let (array, wanted, element) = (a[1], a[2], a[3]);
    let size = e.mem.u32(array + 4);
    let old = e.mem.u32(array);
    let capacity = e.mem.u32(array + 8);
    let storage = e.mem.alloc(wanted * element);
    for byte in 0..size * element {
        let value = e.mem.u8(old + byte);
        e.mem.set_u8(storage + byte, value);
    }
    if (capacity as i32) >= 0 {
        e.mem.free(old);
    }
    e.mem.set_u32(array, storage);
    e.mem.set_u32(array + 8, wanted);
    Ret::default()
}

fn assert_links_symmetric(e: &Engine, triangles: &[u32]) {
    for &triangle in triangles {
        for edge in 0..3u32 {
            let link = e.mem.u32(triangle + 0x14 + 4 * edge);
            if link & !3 != 0 {
                assert_eq!(
                    e.mem.u32((link & !3) + 0x14 + 4 * (link & 3)),
                    triangle + edge,
                    "link {edge} of {triangle:#x}"
                );
            }
        }
    }
}

fn element_list(e: &mut Engine, translations: &[InertiaVec4]) -> u32 {
    let data = e.mem.alloc(0x90 * translations.len() as u32);
    for (index, translation) in translations.iter().enumerate() {
        let element = data + 0x90 * index as u32;
        e.mem.set_f32(element + VOLUME, 1.0);
        e.mem.set_f32(element + MASS, 1.0);
        for (row, vector) in IDENTITY_ROWS.into_iter().enumerate() {
            inertia_store_vec(
                e,
                element + INERTIA + 0x10 * row as u32,
                tensor([0.4; 3], [0.0; 3])[row],
            );
            inertia_store_vec(e, element + 0x50 + 0x10 * row as u32, vector);
        }
        inertia_store_vec(e, element + 0x80, *translation);
    }
    let list = e.mem.alloc(0x10);
    e.mem.set_u32(list, data);
    e.mem.set_u32(list + 4, translations.len() as u32);
    list
}

fn tensor(diagonal: [f32; 3], pairs: [f32; 3]) -> [InertiaVec4; 3] {
    let [xx, yy, zz] = diagonal;
    let [xy, yz, zx] = pairs;
    [[xx, xy, zx, 0.0], [xy, yy, yz, 0.0], [zx, yz, zz, 0.0]]
}

fn assert_quarter_turn_about_y(log: &Log) {
    assert_eq!(logged_calls(log, MATH_ACOS), [[0.0f32.to_bits()]]);
    let quaternions = logged_calls(log, QUATERNION_SET_AXIS_ANGLE);
    assert_eq!(quaternions.len(), 1);
    assert_eq!(quaternions[0][2], std::f32::consts::FRAC_PI_2.to_bits());
    let axis: Vec<f32> = quaternions[0][3..6]
        .iter()
        .map(|bits| f32::from_bits(*bits))
        .collect();
    near(axis[0], 0.0);
    near(axis[1], 1.0);
    near(axis[2], 0.0);
    assert_eq!(logged_calls(log, ROTATION_FROM_QUATERNION).len(), 1);
}

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(logged, _)| *logged == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn install_hull_functions(
    e: &mut Engine,
    dimensions: u32,
) -> Rc<RefCell<Vec<(u32, u32, u8, u8, [f32; 4])>>> {
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable, 0x0900_0020);
    e.register_double(0x0900_0020, |_, _| Ret::default());
    e.register_double(0x00d7_4d40, |_, _| Ret::default());
    e.register_double(0x00d7_6ca0, move |e, a| {
        e.mem.set_u32(a[0], vtable);
        Ret {
            eax: a[0],
            ..Ret::default()
        }
    });
    let builds: Rc<RefCell<Vec<(u32, u32, u8, u8, [f32; 4])>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&builds);
    e.register_double(0x00d7_71c0, move |e, a| {
        log.borrow_mut().push((
            a[1],
            a[2],
            e.mem.u8(a[3] + 9),
            e.mem.u8(a[3] + 0xa),
            vec_at(e, a[1]),
        ));
        Ret::default()
    });
    e.register_double(0x00d7_4e10, move |_, _| Ret {
        eax: dimensions,
        ..Ret::default()
    });
    builds
}

fn put_record(
    e: &mut Engine,
    volume: f32,
    mass: f32,
    centre: InertiaVec4,
    rows: [InertiaVec4; 3],
) -> u32 {
    let at = e.mem.alloc(0x50);
    e.mem.set_f32(at + VOLUME, volume);
    e.mem.set_f32(at + MASS, mass);
    inertia_store_vec(e, at + CENTRE, centre);
    for (index, row) in rows.into_iter().enumerate() {
        inertia_store_vec(e, at + INERTIA + 0x10 * index as u32, row);
    }
    at
}

fn transform_double(e: &mut Engine, log: &Log) {
    let sink = Rc::clone(log);
    e.register_double(TRANSFORM_SET_MUL, move |e, a| {
        sink.borrow_mut().push((TRANSFORM_SET_MUL, a.to_vec()));
        for row in 0..4 {
            inertia_copy_vec(e, a[1] + 0x10 * row, a[0] + 0x10 * row);
        }
        let (base, local) = (
            inertia_load_vec(e, a[0] + 0x30),
            inertia_load_vec(e, a[2] + 0x30),
        );
        inertia_store_vec(
            e,
            a[0] + 0x30,
            std::array::from_fn(|lane| base[lane] + local[lane]),
        );
        Ret::default()
    });
}

fn box_double(e: &mut Engine, log: &CallLog) {
    let log = Rc::clone(log);
    e.register_double(BOX_DOUBLE, move |e, a| {
        log.borrow_mut().push((BOX_DOUBLE, a.to_vec()));
        let vtable = e.mem.u32(a[0]);
        for lane in 0..4 {
            let low = e.mem.u32(a[0] + 0x10 + 4 * lane);
            e.mem.set_u32(a[3] + 4 * lane, low);
            let high = e.mem.u32(vtable + 0x20 + 4 * lane);
            e.mem.set_u32(a[3] + 0x10 + 4 * lane, high);
        }
        Ret::default()
    });
}

fn mesh(e: &mut Engine, corners: &[InertiaVec4], faces: &[[u32; 3]]) -> u32 {
    let vertices = put_vecs(e, corners);
    let triangles = e.mem.alloc(0x10 * faces.len().max(1) as u32);
    for (index, face) in faces.iter().enumerate() {
        for (corner, vertex) in face.iter().enumerate() {
            e.mem
                .set_u32(triangles + 0x10 * index as u32 + 4 * corner as u32, *vertex);
        }
    }
    let mesh = e.mem.alloc(0x20);
    e.mem.set_u32(mesh, vertices);
    e.mem.set_u32(mesh + 4, corners.len() as u32);
    e.mem.set_u32(mesh + 0xc, triangles);
    e.mem.set_u32(mesh + 0x10, faces.len() as u32);
    mesh
}

fn put(e: &mut Engine, address: u32, words: &[u32]) {
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(address + 4 * i as u32, *word);
    }
}

fn install_reporter(e: &mut Engine, answer: u32) -> Rc<RefCell<Vec<Vec<u32>>>> {
    let reports: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0xc, 0x0900_0030);
    let reporter = e.mem.alloc(0x10);
    e.mem.set_u32(reporter, vtable);
    e.mem.set_u32(0x0126_8360, reporter);
    let log = Rc::clone(&reports);
    e.register_double(0x0900_0030, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret {
            eax: answer,
            ..Ret::default()
        }
    });
    e.register_double(0x00cb_1600, |_, _| Ret::default());
    e.register_double(0x00cc_01c0, |_, _| Ret::default());
    e.register_double(0x00cc_00e0, |_, _| Ret::default());
    reports
}

fn install_projection(e: &mut Engine) {
    e.register_double(CRT_SINE, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
        ..Ret::default()
    });
    e.register_double(CRT_COSINE, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
        ..Ret::default()
    });
    e.register_double(MATRIX_SET_INVERSE, |e, a| {
        put_vec(e, a[0], [1000.0, 0.0, 0.0, 0.0]);
        put_vec(e, a[0] + 0x10, [0.0, 1000.0, 0.0, 0.0]);
        put_vec(e, a[0] + 0x20, [0.0, 0.0, 0.0, 0.0]);
        put_vec(e, a[0] + 0x30, [5000.0, 5000.0, 0.0, 1.0]);
        Ret::default()
    });
    e.register_double(0x00cd_9d10, |_, _| Ret::default());
    e.register_double(0x00cb_2d90, |_, _| Ret::default());
    e.register_double(0x00de_90f0, |e, a| {
        for row in 0..4u32 {
            let mut lanes = [0.0; 4];
            lanes[row as usize] = 1.0;
            put_vec(e, a[0] + 0x10 * row, lanes);
        }
        Ret::default()
    });
    e.register_double(MATRIX_SET_PRODUCT, |e, a| {
        put_vec(e, a[0], [1000.0, 0.0, 0.0, 0.0]);
        put_vec(e, a[0] + 0x10, [0.0, 1000.0, 0.0, 0.0]);
        put_vec(e, a[0] + 0x20, [0.0, 0.0, 0.0, 0.0]);
        put_vec(e, a[0] + 0x30, [5000.0, 5000.0, 0.0, 1.0]);
        Ret::default()
    });
    install_ftol(e);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0101_2068, 1.0);
    e.mem.set_f32(LARGEST_FLOAT, 1.0e30);
    e.mem.set_f32(SMALLEST_FLOAT, -1.0e30);
    e.mem.set_f64(MINIMUM_SIDE, 1.192_092_9e-5);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0102_9790, 32767.0);
    for (row, base) in [0x0126_a3e0u32, 0x0126_a3f0, 0x0126_a400, 0x0126_a410]
        .into_iter()
        .enumerate()
    {
        let mut lanes = [0.0; 4];
        lanes[row] = 1.0;
        put_vec(e, base, lanes);
    }
    e.mem.set_u32(0x010e_b088 + 0xc, ABSTRACT_RESET_SLOT);
    e.register_double(ABSTRACT_RESET_SLOT, |e, a| {
        e.call(0x00e2_4a80, &args![a[0]]);
        Ret::default()
    });
}

fn add_triangle(e: &mut Engine, mesh: u32, a: u32, b: u32, c: u32) -> u32 {
    let triangle = e.mem.alloc(0x50);
    e.mem.set_u32(triangle + 8, a);
    e.mem.set_u32(triangle + 0xc, b);
    e.mem.set_u32(triangle + 0x10, c);
    link_front_for_test(e, mesh + 0x20, triangle);
    triangle
}

fn link_front_for_test(e: &mut Engine, pool: u32, element: u32) {
    let head = e.mem.u32(pool + 0x0c);
    e.mem.set_u32(element, head);
    if head != 0 {
        e.mem.set_u32(head + 4, element);
    }
    let count = e.mem.u32(pool + 0x10);
    e.mem.set_u32(pool + 0x10, count + 1);
    e.mem.set_u32(pool + 0x0c, element);
}

fn geometry_hull_doubles(e: &mut Engine, built: i32) -> Log {
    let log = logging(
        e,
        &[
            CONVEX_HULL_CONSTRUCTOR,
            BUILD_CONFIG_CONSTRUCTOR,
            CONVEX_HULL_GENERATE_GEOMETRY,
            CONVEX_HULL_BUILD_INDICES,
            CONVEX_HULL_FETCH_PLANES,
            CONVEX_HULL_DESTRUCTOR,
        ],
    );
    let sink = Rc::clone(&log);
    e.register_double(INERTIA_HULL_BUILD, move |e, a| {
        let mut words = a.to_vec();
        words.push(u32::from(e.mem.u8(a[2])));
        sink.borrow_mut().push((INERTIA_HULL_BUILD, words));
        Ret {
            eax: built as u32,
            ..Ret::default()
        }
    });
    log
}

fn logging(e: &mut Engine, addresses: &[u32]) -> Log {
    let log: Log = Rc::default();
    for &address in addresses {
        let sink = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            sink.borrow_mut().push((address, a.to_vec()));
            Ret::default()
        });
    }
    log
}

fn box_points() -> Vec<GeometryVec4> {
    let mut points = Vec::new();
    for sx in [1.0f32, -1.0] {
        for sy in [1.0f32, -1.0] {
            for sz in [1.0f32, -1.0] {
                points.push([1.0 + sx, 2.0 + 2.0 * sy, 3.0 + 3.0 * sz, 0.0]);
            }
        }
    }
    points.push([1.0, 2.0, 3.0, 0.0]);
    points
}

fn inertia_put_vec(e: &mut Engine, v: InertiaVec4) -> u32 {
    let at = e.mem.alloc(0x10);
    inertia_store_vec(e, at, v);
    at
}

fn add_right_triangle(e: &mut Engine, mesh: u32, leg: f32) -> u32 {
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [leg, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, leg, 0.0, 1.0]);
    add_triangle(e, mesh, a, b, c)
}

fn add_vertex(e: &mut Engine, mesh: u32, position: [f32; 4]) -> u32 {
    let vertex = e.mem.alloc(0x50);
    put_vec(e, vertex + 0x10, position);
    link_front_for_test(e, mesh + 0x08, vertex);
    vertex
}

fn scene(e: &mut Engine) -> Log {
    setup(e);
    let log = new_log();
    matrix_doubles(e, &log);
    heap(e, &log);
    let sink = Rc::clone(&log);
    e.register_double(MATH_ACOS, move |_, a| {
        sink.borrow_mut().push((MATH_ACOS, a.to_vec()));
        Ret {
            st0: f64::from(f32::from_bits(a[0])).acos(),
            ..Ret::default()
        }
    });
    let sink = Rc::clone(&log);
    e.register_double(QUATERNION_SET_AXIS_ANGLE, move |e, a| {
        let mut words = a.to_vec();
        words.extend((0..3).map(|lane| e.mem.u32(a[1] + 4 * lane)));
        sink.borrow_mut().push((QUATERNION_SET_AXIS_ANGLE, words));
        Ret::default()
    });
    let sink = Rc::clone(&log);
    e.register_double(ROTATION_FROM_QUATERNION, move |e, a| {
        sink.borrow_mut()
            .push((ROTATION_FROM_QUATERNION, a.to_vec()));
        for (row, vector) in IDENTITY_ROWS.into_iter().enumerate() {
            inertia_store_vec(e, a[0] + 0x10 * row as u32, vector);
        }
        Ret::default()
    });
    log
}

fn matrix_doubles(e: &mut Engine, log: &Log) {
    e.register_double(MATRIX_SCALE, |e, a| {
        let factor = e.mem.f32(a[1]);
        for lane in 0..12 {
            let at = a[0] + 0x10 * (lane / 4) + 4 * (lane % 4);
            e.mem.set_f32(at, e.mem.f32(at) * factor);
        }
        Ret::default()
    });
    for (address, combine) in [
        (MATRIX_SUB, (|a, b| a - b) as fn(f32, f32) -> f32),
        (MATRIX_ADD, |a, b| a + b),
    ] {
        e.register_double(address, move |e, a| {
            for lane in 0..12 {
                let offset = 0x10 * (lane / 4) + 4 * (lane % 4);
                let value = combine(e.mem.f32(a[0] + offset), e.mem.f32(a[1] + offset));
                e.mem.set_f32(a[0] + offset, value);
            }
            Ret::default()
        });
    }
    log_double(e, log, CHANGE_BASIS, 0);
}

fn setup(e: &mut Engine) {
    engine(e);
    exe_data(e);
}

fn exe_data(e: &mut Engine) {
    for (address, bits) in [
        (ZERO_F32, 0),
        (THREE_F32, 3.0f32.to_bits()),
        (HALF_F32, 0.5f32.to_bits()),
        (MINUS_ONE_F32, (-1.0f32).to_bits()),
        (LARGE_FLOAT, 0x7f7f_ffee),
        (JACOBI_THRESHOLD, 1.4210855e-14f32.to_bits()),
        (THIRD_F32, 0x3eaa_aaab),
        (FLAT_LIMIT, 0x3727_c5ac),
        (TINY_AREA, 0x36a7_c5ac),
        (RETRY_PARAMETER, 0x3c23_d70a),
        (MARGIN_SEED, 0.05f32.to_bits()),
    ] {
        e.mem.set_u32(address, bits);
    }
    for (address, words) in [
        (SIGN_MASK, [0x8000_0000; 4]),
        (ABS_MASK, [0x7fff_ffff; 4]),
        (AABB_ONES, [1.0f32.to_bits(); 4]),
        (CYLINDER_UP, [0, 0, 1.0f32.to_bits(), 0]),
    ] {
        for (lane, word) in words.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, word);
        }
    }
    for (address, value) in [
        (SPHERE_MOMENT_FACTOR, 0.4),
        (SPHERE_VOLUME_FACTOR, f64::from(4.1887903f32)),
        (INERTIA_THIRD, f64::from(0.33333334f32)),
        (EIGHT, 8.0),
        (ONE_D, 1.0),
        (TWO_D, 2.0),
        (THREE_D, 3.0),
        (FOUR_D, 4.0),
        (HALF_D, 0.5),
        (FIVE_D, 5.0),
        (FOUR_PI_D, f64::from(12.566371f32)),
        (MINIMUM_VOLUME_D, 1.1920928955078125e-5),
        (NINE_D, 9.0),
        (TWELVE_D, 12.0),
        (TENTH_D, 0.1),
        (PI_D, f64::from(std::f32::consts::PI)),
        (QUARTER_D, 0.25),
        (THREE_EIGHTHS_D, 0.375),
        (MINUS_THREE_EIGHTHS_D, -0.375),
        (NEARLY_ONE_D, f64::from(0.99999f32)),
    ] {
        e.mem.set_f64(address, value);
    }
    let divisors = [6.0, 12.0, 20.0, -6.0, -12.0, -20.0, 24.0, 60.0, -60.0];
    for ((_, address), value) in PROJECTION_DIVISORS.into_iter().zip(divisors) {
        e.mem.set_f64(address, value);
    }
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn install_rotated_dir(e: &mut Engine) {
    e.register_double(SET_ROTATED_DIR, |e, a| {
        let rows = [
            vec_at(e, a[1]),
            vec_at(e, a[1] + 0x10),
            vec_at(e, a[1] + 0x20),
        ];
        let v = vec_at(e, a[2]);
        let out: [f32; 4] = std::array::from_fn(|lane| {
            if lane < 3 {
                rows[0][lane] * v[0] + rows[1][lane] * v[1] + rows[2][lane] * v[2]
            } else {
                0.0
            }
        });
        put_vec(e, a[0], out);
        Ret::default()
    });
}

fn insert_grid_point(
    e: &mut Engine,
    triangulator: u32,
    x: u32,
    y: u32,
    flip: u8,
    constrained: u8,
) -> (u32, u32, u32) {
    let located = e.mem.alloc(0xc);
    let out = e.mem.alloc(0xc);
    e.call(0x00e2_4200, &args![triangulator, located, x, y]);
    e.call(
        0x00e2_7ea0,
        &args![triangulator, out, x, y, flip, located, constrained],
    );
    (e.mem.u32(out), e.mem.u32(out + 4), e.mem.u32(out + 8))
}

fn shape_list(e: &mut Engine, children: &[u32]) -> u32 {
    let list = e.mem.alloc(4 * children.len() as u32 + 4);
    for (index, child) in children.iter().enumerate() {
        e.mem.set_u32(list + 4 * index as u32, *child);
    }
    list
}

fn graph(e: &mut Engine, diagonal_a: [f32; 3], diagonal_b: [f32; 3]) -> (u32, u32) {
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x14, NODE + 0x14);
    e.register_double(NODE + 0x14, |e, a| {
        for axis in 0..3 {
            let diagonal = e.mem.f32(a[0] - 0xe0 + 0x20 + 4 * axis);
            e.mem.set_f32(a[1] + 0x14 * axis, diagonal);
        }
        Ret::default()
    });
    let [a, b] = [diagonal_a, diagonal_b].map(|diagonal| {
        let node = e.mem.alloc(0x100);
        e.mem.set_u32(node + 0xe0, vtable);
        for (axis, value) in diagonal.into_iter().enumerate() {
            e.mem.set_f32(node + 0x20 + 4 * axis as u32, value);
        }
        node
    });
    let entry = e.mem.alloc(0x20);
    e.mem.set_u32(entry + 0x14, a);
    e.mem.set_u32(entry + 0x18, b);
    let entries = e.mem.alloc(4);
    e.mem.set_u32(entries, entry);
    let list = e.mem.alloc(0x10);
    e.mem.set_u32(list, entries);
    e.mem.set_u32(list + 4, 1);
    e.mem.set_u32(list + 8, 0x8000_0001);
    (list, a)
}

fn install_vector_math(e: &mut Engine) {
    e.register_double(IS_NORMALIZED_3, |e, a| {
        let unit = (0..3).any(|lane| (e.mem.f32(a[0] + 4 * lane).abs() - 1.0).abs() < 1e-3);
        e.mem.set_u8(a[1], u8::from(unit));
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
    e.register_double(MATH_ACOS, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0])).acos(),
        ..Ret::default()
    });
    e.mem.set_f32(0x0101_7718, 3.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0101_41cc, 0.001);
}

fn install_determinant(e: &mut Engine, value: f32) {
    e.register_double(GET_DETERMINANT, move |e, a| {
        put_vec(e, a[1], [value, 0.0, 0.0, 0.0]);
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
}

fn new_shape(e: &mut Engine, triangle_subparts: u32) -> u32 {
    let shape = e.mem.alloc(0x100);
    e.mem.set_u32(shape + 0xb0, 8);
    e.mem.set_u32(shape + 0xb8, triangle_subparts);
    put(
        e,
        shape + 0x80,
        &[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x3f80_0000],
    );
    e.mem.set_u8(shape + 0xd8, 3);
    e.mem.set_u32(shape + 0xdc, 0xf1f1);
    e.mem.set_u32(shape + 0xe4, 0x3dcc_cccd);
    shape
}

fn inertia_double(e: &mut Engine, log: &Log, router: u32) {
    let sink = Rc::clone(log);
    e.register_double(SET_INERTIA, move |e, a| {
        let mut words = a.to_vec();
        words.extend([0, 0x14, 0x28].map(|diagonal| e.mem.u32(a[1] + diagonal)));
        words.push(e.mem.u32(router));
        sink.borrow_mut().push((SET_INERTIA, words));
        Ret::default()
    });
}

fn install_point_to_line(e: &mut Engine) {
    e.register_double(POINT_TO_LINE_DISTANCE, |e, a| {
        let (point, from, to) = (vec_at(e, a[0]), vec_at(e, a[1]), vec_at(e, a[2]));
        let along = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let offset = [point[0] - from[0], point[1] - from[1], point[2] - from[2]];
        let length: f32 = along.iter().map(|x| x * x).sum();
        let parameter = (0..3).map(|i| offset[i] * along[i]).sum::<f32>() / length;
        e.mem.set_f32(a[3], parameter);
        let squared: f32 = (0..3)
            .map(|i| (offset[i] - parameter * along[i]).powi(2))
            .sum();
        Ret {
            st0: f64::from(squared),
            ..Ret::default()
        }
    });
}

fn box_vertices(e: &mut Engine) -> u32 {
    let vertices = e.mem.alloc(0x30);
    for (index, vertex) in [
        [1.0, 2.0, 3.0],
        [-1.0, 5.0, 0.0],
        [4.0, -2.0, 7.0],
        [0.0, 0.0, -9.0],
    ]
    .into_iter()
    .enumerate()
    {
        for (lane, value) in vertex.into_iter().enumerate() {
            e.mem
                .set_f32(vertices + 12 * index as u32 + 4 * lane as u32, value);
        }
    }
    vertices
}

fn hull_of(e: &mut Engine, vertices: &[GeometryVec4], triangles: &[[u32; 3]]) {
    for address in [
        CONVEX_HULL_CONSTRUCTOR,
        BUILD_CONFIG_CONSTRUCTOR,
        CONVEX_HULL_DESTRUCTOR,
        GEOMETRY_DESTRUCTOR,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(INERTIA_HULL_BUILD, |_, _| Ret::default());
    let vertices = vertices.to_vec();
    let triangles = triangles.to_vec();
    e.register_double(CONVEX_HULL_GENERATE_GEOMETRY, move |e, a| {
        let geometry = a[2];
        let count = vertices.len() as u32;
        let data = e.mem.alloc(16 * count);
        for (i, v) in vertices.iter().enumerate() {
            store_vec4(e, data + 16 * i as u32, *v);
        }
        e.mem.set_u32(geometry, data);
        e.mem.set_u32(geometry + 4, count);
        e.mem.set_u32(geometry + 8, 0x8000_0000 | count);
        let total = triangles.len() as u32;
        let list = e.mem.alloc(16 * total);
        for (i, triangle) in triangles.iter().enumerate() {
            for (k, index) in triangle.iter().enumerate() {
                e.mem.set_u32(list + 16 * i as u32 + 4 * k as u32, *index);
            }
        }
        e.mem.set_u32(geometry + 0xc, list);
        e.mem.set_u32(geometry + 0x10, total);
        e.mem.set_u32(geometry + 0x14, 0x8000_0000 | total);
        Ret::default()
    });
}

fn numeric_engine(e: &mut Engine) {
    geometry_engine(e);
    for page in [
        0x0101_3000,
        0x0101_4000,
        0x0101_7000,
        0x0101_a000,
        0x0102_0000,
        0x0102_1000,
        0x0102_9000,
        0x0102_e000,
        0x0103_5000,
        0x0106_c000,
        0x0107_1000,
        0x0109_5000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(THREE_FLOAT, 3.0);
    e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);
    e.mem.set_f64(THREE_AS_DOUBLE, 3.0);
    e.mem.set_f64(FIVE_AS_DOUBLE, 5.0);
    e.mem.set_f64(GROWTH_AS_DOUBLE, f64::from(1.2f32));
    e.mem.set_f64(NINE_AS_DOUBLE, 9.0);
    e.mem.set_f64(TWELVE_AS_DOUBLE, 12.0);
    e.mem.set_f64(MINUS_ONE_AS_DOUBLE, -1.0);
    e.mem.set_f64(BOX_FACTOR, f64::from(1.001f32));
    e.mem.set_f32(FIRST_STEP, 0.001);
    e.mem.set_f32(GRADIENT_EPSILON, 0.0001);
    e.mem.set_f32(STOP_STEP, f32::from_bits(0x35a0_0000));
    e.mem.set_f32(JITTER_SCALE, 0.01);
    e.mem.set_f32(THIRD_FLOAT, f32::from_bits(0x3eaa_aaab));
    e.mem.set_f32(SPHERE_EPSILON, 0.00001);
    e.mem.set_f32(OFF_DIAGONAL_LIMIT, 0.000001);
    for lane in 0..4 {
        e.mem.set_u32(ABS_MASK_UTILITY + 4 * lane, 0x7fff_ffff);
    }
}

fn geometry_engine(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0106_e000,
        0x010c_4000,
        0x010d_1000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(HALF_FLOAT, 0.5);
    e.mem.set_f32(ONE_FLOAT_UTILITY, 1.0);
    e.mem.set_f64(HALF_AS_DOUBLE, 0.5);
    e.mem.set_f64(ONE_AS_DOUBLE, 1.0);
    e.mem.set_f32(BUILD_INDICES_FLOAT, 0.75);
    e.mem.set_f32(START_MINIMUM, 1e30);
    e.mem.set_f32(START_MAXIMUM, -1e30);
    for lane in 0..4 {
        e.mem.set_u32(GEOMETRY_SIGN_MASK + 4 * lane, 0x8000_0000);
    }
}

fn hull_doubles(e: &mut Engine, log: &Log, centre: u32, rows: u32) {
    for address in [
        CONVEX_HULL_CONSTRUCTOR,
        BUILD_CONFIG_CONSTRUCTOR,
        HULL_BUILD_MASS,
        HULL_EXPAND,
        CONVEX_HULL_DESTRUCTOR,
    ] {
        log_double(e, log, address, 0);
    }
    let sink = Rc::clone(log);
    e.register_double(INERTIA_HULL_BUILD, move |e, a| {
        let mut words = a.to_vec();
        words.extend((0..3).map(|word| e.mem.u32(a[1] + 4 * word)));
        sink.borrow_mut().push((INERTIA_HULL_BUILD, words));
        Ret::default()
    });
    log_double(e, log, INERTIA_HULL_DIMENSIONS, 3);
    log_double(e, log, HULL_CENTRE, centre);
    log_double(e, log, HULL_ROWS, rows);
    e.register_double(HULL_SURFACE_AREA, |_, _| Ret {
        st0: 10.0,
        ..Ret::default()
    });
    let mut volumes = 0;
    e.register_double(INERTIA_HULL_VOLUME, move |_, _| {
        volumes += 1;
        Ret {
            st0: if volumes == 1 { 1e-6 } else { 2.0 },
            ..Ret::default()
        }
    });
}

fn geometry_of(e: &mut Engine, positions: &[[f32; 4]], records: &[[u32; 4]]) -> u32 {
    let geometry = e.mem.alloc(0x18);
    let vertices = e.mem.alloc(16 * positions.len() as u32);
    for (slot, position) in positions.iter().enumerate() {
        put_vec(e, vertices + 16 * slot as u32, *position);
    }
    let triangles = e.mem.alloc(16 * records.len() as u32);
    for (slot, record) in records.iter().enumerate() {
        for (word, value) in record.iter().enumerate() {
            e.mem
                .set_u32(triangles + 16 * slot as u32 + 4 * word as u32, *value);
        }
    }
    e.mem.set_u32(geometry, vertices);
    e.mem.set_u32(geometry + 4, positions.len() as u32);
    e.mem.set_u32(geometry + 8, positions.len() as u32);
    e.mem.set_u32(geometry + 0xc, triangles);
    e.mem.set_u32(geometry + 0x10, records.len() as u32);
    e.mem.set_u32(geometry + 0x14, records.len() as u32);
    geometry
}

fn shape_of(e: &mut Engine, kind: u32, radius: f32) -> u32 {
    let shape = e.mem.alloc(0x80);
    e.mem.set_u32(shape + 0xc, kind);
    e.mem.set_f32(shape + 0x10, radius);
    shape
}

fn square_points(e: &mut Engine) -> u32 {
    let points: Vec<GeometryVec4> = SQUARE.iter().map(|p| [p[0], p[1], p[2], 0.0]).collect();
    geometry_rows_at(e, &points)
}

fn triangulator_triangles(e: &Engine, triangulator: u32) -> Vec<u32> {
    let mut list = Vec::new();
    let mut triangle = e.mem.u32(triangulator + 0x34);
    while triangle != 0 {
        list.push(triangle);
        triangle = e.mem.u32(triangle);
    }
    list
}

fn install_calc_aabb(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
    let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    e.register_double(CALC_AABB, move |e, a| {
        let (vectors, count, out) = (a[0], a[1], a[2]);
        let words: Vec<u32> = (0..4 * count)
            .map(|word| e.mem.u32(vectors + 4 * word))
            .collect();
        log.borrow_mut().push(words.clone());
        let mut minimum = [f32::MAX; 4];
        let mut maximum = [f32::MIN; 4];
        for vector in words.chunks(4) {
            for lane in 0..4 {
                let value = f32::from_bits(vector[lane]);
                minimum[lane] = minimum[lane].min(value);
                maximum[lane] = maximum[lane].max(value);
            }
        }
        put_vec(e, out, minimum);
        put_vec(e, out + 0x10, maximum);
        Ret::default()
    });
    seen
}

fn box_child(e: &mut Engine, low: ExtendedVec4, high: ExtendedVec4) -> u32 {
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + 0x1c, BOX_DOUBLE);
    let child = e.mem.alloc(0x20);
    e.mem.set_u32(child, vtable);
    extended_store_vec(e, child + 0x10, low);
    extended_store_vec(e, vtable + 0x20, high);
    child
}

fn install_clip_doubles(
    e: &mut Engine,
    segments: f64,
    lines: f64,
    inside: [f32; 3],
) -> Rc<RefCell<Vec<Vec<u32>>>> {
    install_vector_math(e);
    let reports = install_reporter(e, 0);
    e.call_log = Some(vec![]);
    e.register_double(STRING_BUFFER_APPEND_FLOAT, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    put_vec(e, ONES, [1.0; 4]);
    e.register_double(SEGMENT_DISTANCE, move |e, a| {
        e.mem.set_f32(a[4], 0.5);
        e.mem.set_f32(a[5], 0.5);
        Ret {
            st0: segments,
            ..Ret::default()
        }
    });
    e.register_double(POINT_TO_LINE_DISTANCE, move |_, _| Ret {
        st0: lines,
        ..Ret::default()
    });
    e.register_double(CHECK_POINT_INSIDE_TRIANGLE, move |e, a| {
        let point = vec_at(e, a[0]);
        Ret {
            eax: u32::from(point[..3] == inside),
            ..Ret::default()
        }
    });
    reports
}

fn install_tree_rebuild(e: &mut Engine) {
    e.register_double(TREE_CLEAR, |_, _| Ret::default());
    e.register_double(CALC_AABB_OF_POINTERS, |e, a| {
        let points: Vec<[f32; 4]> = (0..a[1])
            .map(|index| vec_at(e, e.mem.u32(a[0] + 4 * index)))
            .collect();
        let low: [f32; 4] = std::array::from_fn(|lane| {
            points
                .iter()
                .map(|point| point[lane])
                .fold(f32::MAX, f32::min)
        });
        let high: [f32; 4] = std::array::from_fn(|lane| {
            points
                .iter()
                .map(|point| point[lane])
                .fold(f32::MIN, f32::max)
        });
        put_vec(e, a[2], low);
        put_vec(e, a[2] + 0x10, high);
        Ret::default()
    });
    e.register_double(TREE_BUILD, |e, a| {
        let (remap, count) = (a[4], a[3]);
        let table = e.mem.alloc(4 * count.max(1));
        for index in 0..count {
            e.mem.set_u32(table + 4 * index, index);
        }
        e.mem.set_u32(remap, table);
        e.mem.set_u32(remap + 4, count);
        Ret::default()
    });
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_6408, 0.01);
}

fn near_rows(actual: [InertiaVec4; 3], expected: [[f64; 3]; 3]) {
    for row in 0..3 {
        for lane in 0..3 {
            near(actual[row][lane], expected[row][lane]);
        }
    }
}

fn sqrt_double(e: &mut Engine) {
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
}

fn sphere_volume(radius: f64) -> f64 {
    f64::from(4.1887903f32) * radius * radius * radius
}

fn container(
    e: &mut Engine,
    shape_type: u32,
    degenerate: Vec<bool>,
) -> (u32, Rc<RefCell<Vec<Vec<u32>>>>) {
    let shape = new_shape(e, 0);
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x14, CHILD_DOUBLE);
    e.mem.set_u32(vtable + 0xc, NEXT_DOUBLE);
    e.mem.set_u32(shape + 0x10, vtable);
    let triangle = e.mem.alloc(0x60);
    e.mem.set_u32(triangle + 0xc, shape_type);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&asked);
    e.register_double(CHILD_DOUBLE, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret {
            eax: triangle,
            ..Ret::default()
        }
    });
    e.register_double(NEXT_DOUBLE, |_, _| Ret {
        eax: 0x4242,
        ..Ret::default()
    });
    let flag = e.mem.alloc(4);
    let answers = RefCell::new(degenerate.into_iter());
    e.register_double(IS_DEGENERATE, move |e, a| {
        let answer = answers
            .borrow_mut()
            .next()
            .expect("unexpected isDegenerate");
        e.mem.set_u8(flag, u8::from(answer));
        assert_eq!(a[1..4], [triangle + 0x20, triangle + 0x30, triangle + 0x40]);
        assert_eq!(a[4], 0x33d6_bf95);
        Ret {
            eax: flag,
            ..Ret::default()
        }
    });
    (shape + 0x10, asked)
}

fn clockwise_octahedron(e: &mut Engine) -> u32 {
    let (mesh, _, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 1.0, 1.0],
            [0.0, 0.0, -1.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0, 1.0],
            [0.0, -1.0, 0.0, 1.0],
        ],
        &[
            [0, 3, 2],
            [0, 4, 3],
            [0, 5, 4],
            [0, 2, 5],
            [1, 2, 3],
            [1, 3, 4],
            [1, 4, 5],
            [1, 5, 2],
        ],
    );
    link_triangles(e, &triangles);
    mesh
}

fn new_empty_array(e: &mut Engine) -> u32 {
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 8, 0x8000_0000);
    array
}

fn prepare_expand_transformed_box_grows_the_box_by_the_moved_product(e: &mut Engine) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    move_double(e, &log);
    let first = e.mem.alloc(0x10);
    extended_store_vec(e, first, [1.0, 2.0, 3.0, 9.0]);
    let second = e.mem.alloc(0x10);
    extended_store_vec(e, second, [4.0, 5.0, 6.0, 9.0]);
    let transform = e.mem.alloc(0x40);
    extended_store_vec(e, transform + 0x30, [10.0, 20.0, 30.0, 0.0]);
    let aabb = e.mem.alloc(0x20);
    extended_store_vec(e, aabb, [100.0; 4]);
    extended_store_vec(e, aabb + 0x10, [-100.0; 4]);
    args![first, second, aabb, transform].to_vec()
}

fn prepare_shifting_to_the_centre_of_mass_subtracts_the_parallel_axis_terms_00cebe80(
    e: &mut Engine,
) -> Vec<u32> {
    setup(e);
    let offset = inertia_put_vec(e, [1.0, 2.0, 3.0, 0.0]);
    let inertia = put_rows(e, tensor([10.0, 20.0, 30.0], [0.0; 3]));
    args![offset, 2.0f32, inertia].to_vec()
}

fn prepare_the_checked_geometry_function_refuses_what_has_no_volume_00ced8e0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let cube = mesh(e, &CUBE_CORNERS, &CUBE_FACES);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![cube, 2.0f32, out].to_vec();
    }

    e.call(0x00ce_d8e0, &args![cube, 2.0f32, out]);
    let empty = mesh(e, &CUBE_CORNERS, &[]);
    let untouched = put_record(e, 7.0, 7.0, [7.0; 4], [[7.0; 4]; 3]);
    if stage == 1 {
        return args![empty, 2.0f32, untouched].to_vec();
    }

    e.call(0x00ce_d8e0, &args![empty, 2.0f32, untouched]);
    args![cube, 0.0f32, untouched].to_vec()
}

fn prepare_the_geometry_of_a_cube_has_the_inertia_of_a_cube_00ced6b0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let cube = mesh(e, &CUBE_CORNERS, &CUBE_FACES);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![cube, 2.0f32, out].to_vec();
    }

    e.call(0x00ce_d6b0, &args![cube, 2.0f32, out]);
    near_rows(
        rows_at(&e, out + INERTIA),
        [
            [1.0 / 3.0, 0.0, 0.0],
            [0.0, 1.0 / 3.0, 0.0],
            [0.0, 0.0, 1.0 / 3.0],
        ],
    );
    if stage == 1 {
        return args![cube, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_d6b0, &args![cube, 0.0f32, out]);
    near(e.mem.f32(out + MASS), 1.0);

    let empty = mesh(e, &CUBE_CORNERS, &[]);
    if stage == 2 {
        return args![empty, 3.0f32, out].to_vec();
    }

    e.call(0x00ce_d6b0, &args![empty, 3.0f32, out]);

    let mut corners = CUBE_CORNERS.to_vec();
    corners.push([10.0, 10.0, 10.0, 0.0]);
    let stretched = mesh(e, &corners, &CUBE_FACES);
    args![stretched, 2.0f32, out].to_vec()
}

fn prepare_the_float_comparisons_are_strict_and_nan_fails(e: &mut Engine, stage: u32) -> Vec<u32> {
    geometry_engine(e);
    let a = e.mem.alloc(4);
    let b = e.mem.alloc(4);
    e.mem.set_f32(a, 1.0);
    e.mem.set_f32(b, 1.25);
    if stage == 0 {
        return args![a, b, 0.5f32].to_vec();
    }

    e.call(0x00d5_ad60, &args![a, b, 0.5f32]);
    if stage == 1 {
        return args![a, b, 0.25f32].to_vec();
    }

    e.call(0x00d5_ad60, &args![a, b, 0.25f32]);
    args![a, b, f32::NAN].to_vec()
}

fn prepare_classify_transform_sets_the_transform_kind_from_translation_and_angle(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    box_engine(e);
    let subpart = e.mem.alloc(0x40);
    e.mem.set_u32(subpart + 0x3c, 0x1111);
    if stage == 0 {
        return args![subpart, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_6470, &args![subpart, 0u32]).u32();

    let (angle, translation, _expected) = [
        (0.0005, 0.0, 0x3f00_0000u32),
        (0.5, 0.0, 0x3f00_0002),
        (0.0005, 1.0, 0x3f00_0001),
        (0.5, f32::NAN, 0x3f00_0003),
    ][0];

    e.register_double(QUATERNION_GET_ANGLE, move |_, _| Ret {
        st0: angle,
        ..Ret::default()
    });
    e.mem.set_f32(subpart + 0x30, translation);
    if stage == 1 {
        return args![subpart, 1u32].to_vec();
    }

    let _got = e.call(0x00d5_6470, &args![subpart, 1u32]).u32();

    let (angle, translation, _expected) = [
        (0.0005, 0.0, 0x3f00_0000u32),
        (0.5, 0.0, 0x3f00_0002),
        (0.0005, 1.0, 0x3f00_0001),
        (0.5, f32::NAN, 0x3f00_0003),
    ][1];

    e.register_double(QUATERNION_GET_ANGLE, move |_, _| Ret {
        st0: angle,
        ..Ret::default()
    });
    e.mem.set_f32(subpart + 0x30, translation);
    if stage == 2 {
        return args![subpart, 1u32].to_vec();
    }

    let _got = e.call(0x00d5_6470, &args![subpart, 1u32]).u32();

    let (angle, translation, _expected) = [
        (0.0005, 0.0, 0x3f00_0000u32),
        (0.5, 0.0, 0x3f00_0002),
        (0.0005, 1.0, 0x3f00_0001),
        (0.5, f32::NAN, 0x3f00_0003),
    ][2];

    e.register_double(QUATERNION_GET_ANGLE, move |_, _| Ret {
        st0: angle,
        ..Ret::default()
    });
    e.mem.set_f32(subpart + 0x30, translation);
    if stage == 3 {
        return args![subpart, 1u32].to_vec();
    }

    let _ = e.call(0x00d5_6470, &args![subpart, 1u32]).u32();

    let (angle, translation, _expected) = [
        (0.0005, 0.0, 0x3f00_0000u32),
        (0.5, 0.0, 0x3f00_0002),
        (0.0005, 1.0, 0x3f00_0001),
        (0.5, f32::NAN, 0x3f00_0003),
    ][3];

    e.register_double(QUATERNION_GET_ANGLE, move |_, _| Ret {
        st0: angle,
        ..Ret::default()
    });
    e.mem.set_f32(subpart + 0x30, translation);
    args![subpart, 1u32].to_vec()
}

fn prepare_the_two_point_sphere_adds_the_margin_to_half_the_distance(e: &mut Engine) -> Vec<u32> {
    geometry_engine(e);
    let a = vector(e, [0.0; 4]);
    let b = vector(e, [2.0, 0.0, 0.0, 0.0]);
    let out = e.mem.alloc(16);
    args![out, a, b, 0.5f32].to_vec()
}

fn prepare_append_default_subpart_appends_a_default_convex_subpart(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let log = new_log();
    let _ = router(e, &log);
    reserve_double(e, &log);
    let shape = e.mem.alloc(0x100);
    if stage == 0 {
        return args![shape].to_vec();
    }

    let first = e.call(0x00d5_6880, &args![shape]).u32();

    e.mem.set_u32(first + 0x30, 0x77);
    args![shape].to_vec()
}

fn prepare_translate_convex_subpart_builds_a_translated_convex_subpart(e: &mut Engine) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    let _ = router(e, &log);
    reserve_double(e, &log);
    record(e, &log, REFERENCED_OBJECT_ADD, 0);
    record(e, &log, REFERENCED_OBJECT_RELEASE, 0);
    let (first, second) = (e.mem.alloc(0x10), e.mem.alloc(0x10));
    let shapes = shape_list(e, &[first, 0, second]);
    let translation = e.mem.alloc(0x10);
    extended_store_vec(e, translation, [1.0, 0.0, 0.0, 0.0]);
    let this = e.mem.alloc(0x40);
    args![this, shapes, 3i32, translation].to_vec()
}

fn prepare_build_welding_offsets_builds_the_welding_offsets_then_stores_the_info(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let log = new_log();
    let _ = router(e, &log);
    reserve_double(e, &log);
    let shape = new_shape(e, 2);
    let subparts = e.mem.alloc(0xc0);
    e.mem.set_u32(shape + 0xb4, subparts);
    e.mem.set_u32(subparts + 0x14, 2);
    e.mem.set_u32(subparts + 0x60 + 0x14, 3);
    if stage == 0 {
        return args![shape, 0x0100_0002u32, 0x1234u16].to_vec();
    }

    e.call(0x00d5_6070, &args![shape, 0x0100_0002u32, 0x1234u16]);

    let welding = e.mem.u32(shape + 0xcc);

    let _ = e.mem.bytes(welding, 10);
    args![shape, 0x8000_0002u32, 0x4321u16].to_vec()
}

fn prepare_get_num_child_shapes_in_triangles_subpart_skips_degenerate_children(
    e: &mut Engine,
) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 2);
    let vertices = vertices(e);
    let subparts = e.mem.alloc(0xc0);
    e.mem.set_u32(shape + 0xb4, subparts);
    let indices = e.mem.alloc(0x10);
    put(e, indices, &[0x0102_0100, 0x0000_0302]);
    triangle_subpart(e, subparts + 0x60, vertices, (indices, 3, 1, 0));
    e.mem.set_u32(subparts + 0x60 + 0x14, 2);
    let flag = e.mem.alloc(4);
    let answers = RefCell::new(vec![true, false].into_iter());
    e.register_double(IS_DEGENERATE, move |e, _| {
        let answer = answers
            .borrow_mut()
            .next()
            .expect("unexpected isDegenerate");
        e.mem.set_u8(flag, u8::from(answer));
        Ret {
            eax: flag,
            ..Ret::default()
        }
    });
    args![shape, subparts + 0x60, 1u32].to_vec()
}

fn prepare_clear_welding_data_clears_the_welding_array_for_type_6_and_rebuilds_it_otherwise(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let log = new_log();
    let _ = router(e, &log);
    reserve_double(e, &log);
    let shape = new_shape(e, 1);
    let data = e.mem.alloc(0x10);
    e.mem.set_u32(shape + 0xcc, data);
    e.mem.set_u32(shape + 0xd0, 3);
    e.mem.set_u32(shape + 0xd4, 4);
    if stage == 0 {
        return args![shape, 6u32].to_vec();
    }

    e.call(0x00d5_6200, &args![shape, 6u32]);

    e.mem.set_u32(shape + 0xd4, 0x8000_0004);
    if stage == 1 {
        return args![shape, 6u32].to_vec();
    }

    e.call(0x00d5_6200, &args![shape, 6u32]);

    e.mem.set_u32(shape + 0xb4, shape + 0x20);
    e.mem.set_u32(shape + 0x20 + 0x14, 4);
    e.mem.set_u32(shape + 0x20 + 0x4c, 99);
    args![shape, 3u32].to_vec()
}

fn prepare_first_key_is_the_first_child_unless_it_is_degenerate(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let (this, _asked) = container(e, 3, vec![false, true]);
    e.mem.set_u32(this - 0x10 + 0xb8, 1);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00d5_5b40, &args![this]);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00d5_5b40, &args![this]);

    let (this, _asked) = container(e, 1, vec![]);
    e.mem.set_u32(this - 0x10 + 0xc4, 3);
    if stage == 2 {
        return args![this].to_vec();
    }

    e.call(0x00d5_5b40, &args![this]);

    e.mem.set_u32(this - 0x10 + 0xc4, 0);
    args![this].to_vec()
}

fn prepare_the_second_form_also_builds_indices_and_fetches_planes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    geometry_engine(e);
    let log = geometry_hull_doubles(e, 0);
    if stage == 0 {
        return args![0x7000u32, 0x8000u32, 0x9000u32].to_vec();
    }

    e.call(0x00d5_a630, &args![0x7000u32, 0x8000u32, 0x9000u32]);
    let calls = log.borrow().clone();
    let _ = calls[0].1[0];

    geometry_engine(e);
    let _ = geometry_hull_doubles(e, -1);
    args![0x7000u32, 0x8000u32, 0x9000u32].to_vec()
}

fn prepare_expand_one_triangle_subparts_uses_the_embedded_subpart_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let log = new_log();
    let _ = router(e, &log);
    reserve_double(e, &log);
    let shape = e.mem.alloc(0x100);
    if stage == 0 {
        return args![shape].to_vec();
    }

    e.call(0x00d5_62f0, &args![shape]);

    e.mem.set_u8(shape + 0x20 + 0x20, 0x5a);
    args![shape].to_vec()
}

fn prepare_box_volume_mass_properties_follow_the_solid_box_formulas_00cebaf0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let half = inertia_put_vec(e, [1.0, 2.0, 3.0, 0.0]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![half, 6.0f32, out].to_vec();
    }

    e.call(0x00ce_baf0, &args![half, 6.0f32, out]);

    e.call(0x00ce_baf0, &args![half, 0.0f32, out]);
    args![half, 0x7f80_0001u32, out].to_vec()
}

fn prepare_box_child_subpart_boxes_the_children_with_the_subpart_transform(
    e: &mut Engine,
) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    box_double(e, &log);
    let sink = Rc::clone(&log);
    e.register_double(ROTATION_FROM_QUATERNION, move |e, a| {
        let mut words = a.to_vec();
        words.extend((0..4).map(|lane| e.mem.u32(a[0] + 0x30 + 4 * lane)));
        sink.borrow_mut().push((ROTATION_FROM_QUATERNION, words));
        Ret::default()
    });
    let first = box_child(e, [-1.0, -2.0, -3.0, 0.0], [1.0, 2.0, 3.0, 0.0]);
    let second = box_child(e, [0.0; 4], [5.0, 1.0, 1.0, 0.0]);
    let subpart = e.mem.alloc(0x40);
    let list = shape_list(e, &[first, second]);
    e.mem.set_u32(subpart + 0x14, list);
    e.mem.set_u32(subpart + 0x18, 2);
    extended_store_vec(e, subpart + 0x30, [7.0, 8.0, 9.0, 1.0]);
    let aabb = e.mem.alloc(0x20);
    args![aabb, subpart].to_vec()
}

fn prepare_test_children_checks_each_child_answer_against_the_kind_limit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 0);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + 0x18, ANSWER_DOUBLE);
    let child = e.mem.alloc(0x10);
    e.mem.set_u32(child, vtable);
    let subparts = e.mem.alloc(0x40);
    let list = shape_list(e, &[child]);
    e.mem.set_u32(subparts + 0x14, list);
    e.mem.set_u32(subparts + 0x18, 1);
    e.mem.set_u32(shape + 0xc0, subparts);
    if stage == 0 {
        return args![shape, 5u32, 0u32].to_vec();
    }

    e.call(0x00d5_5a90, &args![shape, 5u32, 0u32]);
    e.mem.set_u32(shape + 0xc4, 1);
    let log = new_log();
    let (word, limit) = [
        (0x3f00_0000u32, 0x200i32),
        (0x3f00_0001, 0x1d0),
        (0x3f00_0002, 0x1a0),
    ][0];

    e.mem.set_u32(subparts + 0x3c, word);
    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][0];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 1 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][1];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 2 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][2];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 3 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][3];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 4 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (word, limit) = [
        (0x3f00_0000u32, 0x200i32),
        (0x3f00_0001, 0x1d0),
        (0x3f00_0002, 0x1a0),
    ][1];

    e.mem.set_u32(subparts + 0x3c, word);
    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][0];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 5 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][1];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 6 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][2];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 7 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][3];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 8 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (word, limit) = [
        (0x3f00_0000u32, 0x200i32),
        (0x3f00_0001, 0x1d0),
        (0x3f00_0002, 0x1a0),
    ][2];

    e.mem.set_u32(subparts + 0x3c, word);
    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][0];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 9 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][1];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 10 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _got = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][2];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    if stage == 11 {
        return args![shape, 0x77u32, 0u32].to_vec();
    }

    let _ = e.call(0x00d5_5a90, &args![shape, 0x77u32, 0u32]).i32();

    let (answer, _expected) = [(limit, 0xf0), (limit + 1, -1), (0, 0xf0), (-1, -1)][3];

    record(e, &log, ANSWER_DOUBLE, answer as u32);
    args![shape, 0x77u32, 0u32].to_vec()
}

fn prepare_the_shape_properties_are_scaled_to_the_mass_and_retried_when_empty_00cf0690(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log = scene(e);
    let sphere = shape_of(e, 1, 1.0);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![sphere, 3.0f32, out].to_vec();
    }

    e.call(0x00cf_0690, &args![sphere, 3.0f32, out]);
    let _volume = sphere_volume(1.0);

    let sink = Rc::clone(&log);
    e.register_double(TRIANGLE_THICKNESS, move |_, a| {
        sink.borrow_mut().push((TRIANGLE_THICKNESS, a.to_vec()));
        Ret::default()
    });
    let triangle = shape_of(e, 3, 0.25);
    inertia_store_vec(e, triangle + 0x30, [1.0, 0.0, 0.0, 0.0]);
    inertia_store_vec(e, triangle + 0x40, [0.0, 1.0, 0.0, 0.0]);
    let untouched = put_record(e, 7.0, 7.0, [7.0; 4], [[7.0; 4]; 3]);
    if stage == 1 {
        return args![triangle, 3.0f32, untouched].to_vec();
    }

    e.call(0x00cf_0690, &args![triangle, 3.0f32, untouched]);

    let empty = container_shape(e, &log, Vec::new());
    args![empty, 3.0f32, untouched].to_vec()
}

fn prepare_get_child_shape_builds_a_scaled_triangle_from_an_embedded_list_subpart(
    e: &mut Engine,
) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 1);
    let vertices = vertices(e);
    let indices = e.mem.alloc(0x10);
    put(e, indices, &[0x0102_0100, 0x0000_0302]);

    triangle_subpart(e, shape + 0x20, vertices, (indices, 3, 1, 0));
    put(e, shape + 0x50, &[0x3f80_0000, 0, 0, 0x7777_7777]);
    let out = e.mem.alloc(0x60);
    args![shape + 0x10, 1u32, out].to_vec()
}

fn prepare_get_child_shape_reads_strips_welding_info_and_wide_indices(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 2);
    let vertices = vertices(e);
    let subparts = e.mem.alloc(0xc0);
    e.mem.set_u32(shape + 0xb4, subparts);

    let indices = e.mem.alloc(0x10);
    put(e, indices, &[0x0001_0000, 0x0003_0002, 0x0001_0000]);
    triangle_subpart(e, subparts + 0x60, vertices, (indices, 2, 2, 1));
    e.mem.set_u32(subparts + 0x60 + 0x4c, 2);
    let welding = e.mem.alloc(0x20);
    put(e, welding, &[0, 0, 0x1234_0000, 0]);
    e.mem.set_u32(shape + 0xcc, welding);
    e.mem.set_u32(shape + 0xd0, 8);
    let out = e.mem.alloc(0x60);
    if stage == 0 {
        return args![shape + 0x10, 0x0100_0003u32, out].to_vec();
    }

    e.call(0x00d5_5ce0, &args![shape + 0x10, 0x0100_0003u32, out]);

    let shape = new_shape(e, 1);
    let wide = e.mem.alloc(0x10);
    put(e, wide, &[5, 6, 7]);
    triangle_subpart(e, shape + 0x20, vertices, (wide, 12, 3, 0));
    if stage == 1 {
        return args![shape + 0x10, 0u32, out].to_vec();
    }

    e.call(0x00d5_5ce0, &args![shape + 0x10, 0u32, out]);

    e.mem.set_u8(shape + 0x68, 9);
    args![shape + 0x10, 0u32, out].to_vec()
}

fn prepare_get_child_shape_returns_convex_shapes_plain_or_wrapped(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 0);
    let subparts = e.mem.alloc(0x80);
    e.mem.set_u32(shape + 0xc0, subparts);
    e.mem.set_u32(shape + 0xc4, 2);
    let list = e.mem.alloc(0x10);
    let child = e.mem.alloc(0x20);
    e.mem.set_u32(list + 4, child);
    e.mem.set_f32(child + 0x10, 1.5);

    let subpart = subparts + 0x40;
    e.mem.set_u32(subpart + 0x14, list);
    put(
        e,
        subpart + 0x30,
        &[0x3f80_0000, 0xc000_0000, 0x4040_0000, 0],
    );
    let out = e.mem.alloc(0x60);
    let key = 0x8100_0001u32;
    if stage == 0 {
        return args![shape + 0x10, key, out].to_vec();
    }

    e.call(0x00d5_5ce0, &args![shape + 0x10, key, out]);

    e.mem.set_u32(subpart + 0x3c, 1);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    e.register_double(CONVEX_TRANSFORM_BASE, move |_, a| {
        log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    if stage == 1 {
        return args![shape + 0x10, key, out].to_vec();
    }

    let _ = e.call(0x00d5_5ce0, &args![shape + 0x10, key, out]).u32();

    args![shape + 0x10, key, 0u32].to_vec()
}

fn prepare_get_child_shape_builds_a_transformed_convex_shape_for_other_kinds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 0);
    let subparts = e.mem.alloc(0x80);
    e.mem.set_u32(shape + 0xc0, subparts);
    let list = e.mem.alloc(0x10);
    let child = e.mem.alloc(0x20);
    e.mem.set_u32(list, child);
    e.mem.set_u32(subparts + 0x14, list);
    e.mem.set_u32(subparts + 0x3c, 0x4000_0002);
    put(e, subparts + 0x30, &[0x11, 0x22, 0x33, 0x4000_0002]);
    let transforms = Rc::new(RefCell::new(Vec::new()));
    let transform_log = Rc::clone(&transforms);
    e.register_double(ROTATION_FROM_QUATERNION, move |_, a| {
        transform_log.borrow_mut().push(a.to_vec());
        Ret::default()
    });
    let built = Rc::new(RefCell::new(Vec::new()));
    let built_log = Rc::clone(&built);
    e.register_double(CONVEX_TRANSFORM, move |e, a| {
        let mut words = a.to_vec();
        words.extend((0..4).map(|i| e.mem.u32(a[2] + 0x30 + 4 * i)));
        built_log.borrow_mut().push(words);
        Ret {
            eax: 0x5151,
            ..Ret::default()
        }
    });
    let out = e.mem.alloc(0x60);
    if stage == 0 {
        return args![shape + 0x10, 0x8000_0000u32, out].to_vec();
    }

    let _ = e
        .call(0x00d5_5ce0, &args![shape + 0x10, 0x8000_0000u32, out])
        .u32();

    {
        let _transforms = transforms.borrow();

        let _built = built.borrow();
    }
    args![shape + 0x10, 0x8000_0000u32, 0u32].to_vec()
}

fn prepare_add_convex_subpart_adds_a_convex_subpart_and_grows_the_box(e: &mut Engine) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    router(e, &log);
    reserve_double(e, &log);
    box_double(e, &log);
    e.register_double(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
    e.register_double(SHAPES_SUBPART_COPY, |e, a| {
        for byte in 0..0x40 {
            let value = e.mem.u8(a[1] + byte);
            e.mem.set_u8(a[0] + byte, value);
        }
        Ret::default()
    });
    let shape = new_shape(e, 0);
    e.mem.set_u32(shape + 0xe0, 7);
    let child = box_child(e, [-2.0, -1.0, -1.0, 0.0], [3.0, 1.0, 1.0, 0.0]);
    let source = e.mem.alloc(0x40);
    let list = shape_list(e, &[child]);
    e.mem.set_u32(source + 0x14, list);
    e.mem.set_u32(source + 0x18, 1);
    args![shape, source].to_vec()
}

fn prepare_the_entries_are_copied_onto_the_router_stack_for_the_walk_00cee1c0(
    e: &mut Engine,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    let (router, _stack) = heap(e, &log);
    inertia_double(e, &log, router);
    let (list, a) = graph(e, [1.0; 3], [2.0, 3.0, 1.0]);
    let entries = e.mem.u32(list);
    args![entries, 1i32, a, 2.0f32].to_vec()
}

fn prepare_the_circumscribed_sphere_of_a_right_triangle(e: &mut Engine) -> Vec<u32> {
    geometry_engine(e);
    let a = vector(e, [0.0; 4]);
    let b = vector(e, [2.0, 0.0, 0.0, 0.0]);
    let c = vector(e, [0.0, 2.0, 0.0, 0.0]);
    let out = e.mem.alloc(16);
    args![out, a, b, c, 0.25f32].to_vec()
}

fn prepare_the_bounding_box_takes_the_minimum_and_maximum_of_every_lane_00cec7f0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let vertices = put_vecs(
        e,
        &[
            [-1.0, 2.0, 3.0, 9.0],
            [4.0, -5.0, 6.0, 9.0],
            [0.0, 0.0, 0.0, 9.0],
        ],
    );
    let centre = e.mem.alloc(0x10);
    let extent = e.mem.alloc(0x10);
    if stage == 0 {
        return args![vertices, 3i32, centre, extent].to_vec();
    }

    e.call(0x00ce_c7f0, &args![vertices, 3i32, centre, extent]);

    inertia_store_vec(e, centre, [7.0; 4]);
    inertia_store_vec(e, extent, [7.0; 4]);
    args![vertices, 0i32, centre, extent].to_vec()
}

fn prepare_the_geometry_from_planes_builds_from_the_vertices_or_clears_the_counts(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    geometry_engine(e);
    e.put_vtable(0x4400_7000, &[0, 0, 0, 0, 0x4400_7001]);
    let frees: Rc<RefCell<Vec<Vec<u32>>>> = Rc::default();
    let sink = Rc::clone(&frees);
    e.register_double(0x4400_7001, move |_, a| {
        sink.borrow_mut().push(a[1..].to_vec());
        Ret::default()
    });
    let allocator = e.mem.alloc(8);
    e.mem.set_u32(allocator, 0x4400_7000);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER_GETTER_UTILITY, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });

    e.register_double(CONVEX_VERTICES_FROM_PLANES, |e, a| {
        let data = e.mem.alloc(32);
        e.mem.set_u32(a[1], data);
        e.mem.set_u32(a[1] + 4, 2);
        e.mem.set_u32(a[1] + 8, 2);
        Ret::default()
    });
    let strided: Rc<RefCell<Vec<u32>>> = Rc::default();
    let sink = Rc::clone(&strided);
    e.register_double(INERTIA_HULL_BUILD, move |e, a| {
        sink.borrow_mut()
            .extend([e.mem.u32(a[1]), e.mem.u32(a[1] + 4), e.mem.u32(a[1] + 8)]);
        Ret::default()
    });
    for address in [
        CONVEX_HULL_CONSTRUCTOR,
        BUILD_CONFIG_CONSTRUCTOR,
        CONVEX_HULL_GENERATE_GEOMETRY,
        CONVEX_HULL_DESTRUCTOR,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    let geometry = e.mem.alloc(0x20);
    e.mem.set_u32(geometry + 4, 7);
    e.mem.set_u32(geometry + 0x10, 9);
    if stage == 0 {
        return args![0x6000u32, geometry].to_vec();
    }

    e.call(0x00d5_c110, &args![0x6000u32, geometry]);
    let _ = strided.borrow().clone();

    e.register_double(CONVEX_VERTICES_FROM_PLANES, |_, _| Ret::default());
    strided.borrow_mut().clear();
    args![0x6000u32, geometry].to_vec()
}

fn prepare_the_moved_rows_are_made_orthonormal_again(e: &mut Engine, stage: u32) -> Vec<u32> {
    numeric_engine(e);
    let work = e.mem.alloc(0x30);
    let source = geometry_rows_at(e, &[[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]]);
    let delta = geometry_rows_at(e, &[[0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]]);
    if stage == 0 {
        return args![work, source, delta, 1.0f32].to_vec();
    }

    e.call(0x00d5_b440, &args![work, source, delta, 1.0f32]);
    let h = std::f32::consts::FRAC_1_SQRT_2;
    let expected = [[h, h, 0.0, 0.0], [-h, h, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
    for (k, row) in expected.into_iter().enumerate() {
        let found = load_vec4(&e, work + 0x10 * k as u32);
        for (got, want) in found.iter().zip(row) {
            assert_close(*got, want, 1e-6);
        }
    }
    args![work, source, delta, 0.0f32].to_vec()
}

fn prepare_the_axes_are_the_solved_rows_made_right_handed(e: &mut Engine, stage: u32) -> Vec<u32> {
    numeric_engine(e);

    let errno = e.mem.alloc(4);
    e.register_double(0x00ec_85e3, move |_, _| errno.into_ret());
    let record = e.mem.alloc(4);
    let original = [
        [4.0f32, 1.0, 2.0, 0.0],
        [1.0, 3.0, 0.0, 0.0],
        [2.0, 0.0, 1.0, 0.0],
    ];
    let matrix = geometry_rows_at(e, &original);
    let outputs = [e.mem.alloc(16), e.mem.alloc(16), e.mem.alloc(16)];
    if stage == 0 {
        return args![record, matrix, outputs[0], outputs[1], outputs[2]].to_vec();
    }

    e.call(
        0x00d5_ac50,
        &args![record, matrix, outputs[0], outputs[1], outputs[2]],
    );

    let axes = outputs.map(|at| load_vec4(&e, at));
    assert_eigenvectors(&axes, &original);

    let [x, y, z] = axes;
    let cross = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    assert_close(
        cross[0] * z[0] + cross[1] * z[1] + cross[2] * z[2],
        1.0,
        1e-4,
    );

    let diagonal = geometry_rows_at(
        e,
        &[
            [3.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ],
    );
    if stage == 1 {
        return args![record, diagonal, outputs[0], outputs[1], outputs[2]].to_vec();
    }

    e.call(
        0x00d5_ac50,
        &args![record, diagonal, outputs[0], outputs[1], outputs[2]],
    );

    let unsolvable = geometry_rows_at(e, &[[f32::NAN; 4]; 3]);
    for at in outputs {
        store_vec4(e, at, [2.0; 4]);
    }
    e.mem.set_u8(record, 9);
    args![record, unsolvable, outputs[0], outputs[1], outputs[2]].to_vec()
}

fn prepare_get_mesh_material_reads_the_subpart_material_table(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 1);

    let table = e.mem.alloc(0x10);
    put(e, table, &[0x0303_0201]);
    e.mem.set_u8(shape + 0x21, 1);
    e.mem.set_u16(shape + 0x22, 4);
    e.mem.set_u32(shape + 0x24, table);
    e.mem.set_u16(shape + 0x28, 1);
    e.mem.set_u32(shape + 0x2c, 0x1000);
    if stage == 0 {
        return args![shape, 2u32].to_vec();
    }

    e.call(0x00d5_5530, &args![shape, 2u32]);

    e.mem.set_u8(shape + 0x21, 2);
    e.mem.set_u16(shape + 0x22, 0xfffe);
    e.mem.set_u16(shape + 0x28, 2);
    if stage == 1 {
        return args![shape, 1u32].to_vec();
    }

    e.call(0x00d5_5530, &args![shape, 1u32]);

    e.mem.set_u32(shape + 0x24, 0);
    args![shape, 1u32].to_vec()
}

fn prepare_get_mesh_material_picks_the_subpart_by_the_key(e: &mut Engine, stage: u32) -> Vec<u32> {
    extended_engine(e);
    let shape = new_shape(e, 2);
    let table = e.mem.alloc(0x10);
    put(e, table, &[0x0000_0007]);
    let subparts = e.mem.alloc(0xc0);
    e.mem.set_u32(shape + 0xb4, subparts);

    e.mem.set_u8(subparts + 0x60 + 1, 1);
    e.mem.set_u16(subparts + 0x60 + 2, 2);
    e.mem.set_u32(subparts + 0x60 + 4, table);
    e.mem.set_u16(subparts + 0x60 + 8, 1);
    e.mem.set_u32(subparts + 0x60 + 0xc, 0x2000);
    if stage == 0 {
        return args![shape, 0x0100_0000u32].to_vec();
    }

    e.call(0x00d5_5530, &args![shape, 0x0100_0000u32]);
    if stage == 1 {
        return args![shape, 0x0200_0000u32].to_vec();
    }

    e.call(0x00d5_5530, &args![shape, 0x0200_0000u32]);

    let convex = e.mem.alloc(0x80);
    e.mem.set_u32(shape + 0xc0, convex);
    e.mem.set_u8(convex + 0x40 + 1, 1);
    e.mem.set_u16(convex + 0x40 + 2, 1);
    e.mem.set_u32(convex + 0x40 + 4, table);
    e.mem.set_u16(convex + 0x40 + 8, 1);
    e.mem.set_u32(convex + 0x40 + 0xc, 0x10);
    args![shape, 0x8100_0000u32].to_vec()
}

fn prepare_the_inertial_tensor_of_a_cube_comes_out_as_mass_over_six_00cec6b0(
    e: &mut Engine,
) -> Vec<u32> {
    setup(e);
    let this = e.mem.alloc(0x90);
    e.mem.set_f32(this + 0x64, 1.0);
    for (offset, value) in [
        (0x68, 0.5),
        (0x6c, 0.5),
        (0x70, 0.5),
        (0x74, 1.0 / 3.0),
        (0x78, 1.0 / 3.0),
        (0x7c, 1.0 / 3.0),
        (0x80, 0.25),
        (0x84, 0.25),
        (0x88, 0.25),
    ] {
        e.mem.set_f32(this + offset, value);
    }
    let centre = e.mem.alloc(0x10);
    let inertia = e.mem.alloc(0x30);
    args![this, 2.0f32, 2.0f32, centre, inertia].to_vec()
}

fn prepare_box_triangle_subpart_boxes_the_triangles_of_every_index_width(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    move_double(e, &log);
    let vertices = box_vertices(e);
    let scale = e.mem.alloc(0x10);
    extended_store_vec(e, scale, [2.0, 1.0, 1.0, 1.0]);
    let aabb = e.mem.alloc(0x20);
    let subpart = e.mem.alloc(0x60);
    e.mem.set_u32(subpart + 0x14, 2);
    e.mem.set_u32(subpart + 0x18, vertices);
    e.mem.set_u32(subpart + 0x1c, 12);
    let (kind, width) = [(1u8, 1u32), (2, 2), (3, 4)][0];

    let indices = e.mem.alloc(0x20);
    for (slot, value) in [0u32, 1, 2, 1, 2, 3].into_iter().enumerate() {
        put_index(e, indices + width * slot as u32, width, value);
    }
    e.mem.set_u32(subpart + 0x40, indices);
    e.mem.set_u32(subpart + 0x44, 3 * width);
    e.mem.set_u8(subpart + 0x48, kind);
    log.borrow_mut().clear();
    if stage == 0 {
        return args![subpart, scale, aabb].to_vec();
    }

    e.call(0x00d5_5680, &args![subpart, scale, aabb]);

    let (kind, width) = [(1u8, 1u32), (2, 2), (3, 4)][1];

    let indices = e.mem.alloc(0x20);
    for (slot, value) in [0u32, 1, 2, 1, 2, 3].into_iter().enumerate() {
        put_index(e, indices + width * slot as u32, width, value);
    }
    e.mem.set_u32(subpart + 0x40, indices);
    e.mem.set_u32(subpart + 0x44, 3 * width);
    e.mem.set_u8(subpart + 0x48, kind);
    log.borrow_mut().clear();
    if stage == 1 {
        return args![subpart, scale, aabb].to_vec();
    }

    e.call(0x00d5_5680, &args![subpart, scale, aabb]);

    let (kind, width) = [(1u8, 1u32), (2, 2), (3, 4)][2];

    let indices = e.mem.alloc(0x20);
    for (slot, value) in [0u32, 1, 2, 1, 2, 3].into_iter().enumerate() {
        put_index(e, indices + width * slot as u32, width, value);
    }
    e.mem.set_u32(subpart + 0x40, indices);
    e.mem.set_u32(subpart + 0x44, 3 * width);
    e.mem.set_u8(subpart + 0x48, kind);
    log.borrow_mut().clear();
    if stage == 2 {
        return args![subpart, scale, aabb].to_vec();
    }

    e.call(0x00d5_5680, &args![subpart, scale, aabb]);

    e.mem.set_u32(subpart + 0x14, 0);
    args![subpart, scale, aabb].to_vec()
}

fn prepare_add_triangles_subpart_copies_the_subpart_and_grows_the_box(e: &mut Engine) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    move_double(e, &log);
    let shape = new_shape(e, 0);
    extended_store_vec(e, shape + 0x80, [1.0; 4]);
    e.mem.set_f32(shape + 0xe4, 0.5);
    e.mem.set_u32(shape + 0xe0, 5);
    let source = e.mem.alloc(0x60);
    let vertices = box_vertices(e);
    let indices = e.mem.alloc(0x10);
    put(e, indices, &[0x0102_0100, 0x0000_0302]);
    triangle_subpart(e, source, vertices, (indices, 3, 1, 0));
    e.mem.set_u32(source + 0x14, 2);
    e.register_double(TRIANGLES_SUBPART_COPY, |e, a| {
        for byte in 0..0x60 {
            let value = e.mem.u8(a[1] + byte);
            e.mem.set_u8(a[0] + byte, value);
        }
        Ret::default()
    });
    let flag = e.mem.alloc(4);
    let answers = RefCell::new(vec![false, true].into_iter());
    e.register_double(IS_DEGENERATE, move |e, _| {
        let answer = answers
            .borrow_mut()
            .next()
            .expect("unexpected isDegenerate");
        e.mem.set_u8(flag, u8::from(answer));
        Ret {
            eax: flag,
            ..Ret::default()
        }
    });
    args![shape, source].to_vec()
}

fn prepare_the_opposite_shift_adds_the_parallel_axis_terms_00cebf30(e: &mut Engine) -> Vec<u32> {
    setup(e);
    let offset = inertia_put_vec(e, [1.0, 2.0, 3.0, 0.0]);
    let inertia = put_rows(e, tensor([10.0, 20.0, 30.0], [0.0; 3]));
    args![offset, 2.0f32, inertia].to_vec()
}

fn prepare_the_minimum_bounding_sphere_copies_the_strided_points(e: &mut Engine) -> Vec<u32> {
    numeric_engine(e);
    let (_, _frees) = memory_system(e);
    let data = e.mem.alloc(0x60);
    for i in 0..3u32 {
        let scale = (i + 1) as f32;
        store_vec4(e, data + 16 * i, [scale, 2.0 * scale, 3.0 * scale, 99.0]);
    }
    let strided = e.mem.alloc(12);
    e.mem.set_u32(strided, data);
    e.mem.set_u32(strided + 4, 3);

    e.mem.set_u32(strided + 8, 0x12);
    let out = e.mem.alloc(16);
    args![out, strided, 0.125f32].to_vec()
}

fn prepare_a_hollow_box_is_the_outer_box_less_the_inner_one_00cece50(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    matrix_doubles(e, &log);
    let half = inertia_put_vec(e, [1.0, 2.0, 3.0, 0.0]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![half, 12.0f32, 0.5f32, out].to_vec();
    }

    e.call(0x00ce_ce50, &args![half, 12.0f32, 0.5f32, out]);

    let scale = 12.0 / 33.0;
    near_record(
        &e,
        out,
        (33.0, 12.0),
        [0.0; 3],
        [
            (48.0 * 13.0 / 3.0 - 15.0 * 8.5 / 3.0) * scale,
            (48.0 * 10.0 / 3.0 - 15.0 * 6.5 / 3.0) * scale,
            (48.0 * 5.0 / 3.0 - 15.0 * 2.5 / 3.0) * scale,
        ],
    );

    let thickness = [1.0f32, 0.0][0];
    if stage == 1 {
        return args![half, 12.0f32, thickness, out].to_vec();
    }

    e.call(0x00ce_ce50, &args![half, 12.0f32, thickness, out]);

    let thickness = [1.0f32, 0.0][1];
    if stage == 2 {
        return args![half, 12.0f32, thickness, out].to_vec();
    }

    e.call(0x00ce_ce50, &args![half, 12.0f32, thickness, out]);
    args![half, 0.0f32, 0.5f32, out].to_vec()
}

fn prepare_the_optimiser_turns_the_rows_to_the_points(e: &mut Engine, stage: u32) -> Vec<u32> {
    numeric_engine(e);
    let points = square_points(e);
    let angle = 10.0f64.to_radians();
    let (c, s) = (angle.cos() as f32, angle.sin() as f32);
    let source = geometry_rows_at(
        e,
        &[[c, s, 0.0, 0.0], [-s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
    );
    let work = e.mem.alloc(0x30);
    if stage == 0 {
        return args![work, 16u32, points, 6u32, source, 0i32].to_vec();
    }

    let start = e
        .call(0x00d5_b990, &args![work, 16u32, points, 6u32, source, 0i32])
        .f32();
    assert_close(start, c * c, 1e-3);
    for _k in 0..3 {}
    args![work, 16u32, points, 6u32, source, 20i32].to_vec()
}

fn prepare_the_two_longest_axes_of_the_bounds_are_picked_00cedae0(e: &mut Engine) -> Vec<u32> {
    setup(e);
    let log = new_log();
    e.register_double(ROTATION_BASIS, |e, a| {
        for (column, vector) in [
            [1.0, 2.0, 3.0, 0.0],
            [4.0, 5.0, 6.0, 0.0],
            [7.0, 8.0, 9.0, 0.0],
        ]
        .into_iter()
        .enumerate()
        {
            inertia_store_vec(e, a[2 + column], vector);
        }
        Ret::default()
    });
    let shape = logging_object(e, &log, SHAPE);
    let sink = Rc::clone(&log);
    e.register_double(SHAPE + 0x1c, move |e, a| {
        let mut words = a.to_vec();
        words.extend((0..12).map(|word| e.mem.u32(a[1] + 4 * word)));
        sink.borrow_mut().push((SHAPE + 0x1c, words));
        inertia_store_vec(e, a[3], [0.0; 4]);
        inertia_store_vec(e, a[3] + 0x10, [1.0, 3.0, 2.0, 0.0]);
        Ret::default()
    });
    let rotation = put_rows(e, tensor([1.0, 1.0, 1.0], [0.0; 3]));
    let first = e.mem.alloc(0x10);
    let second = e.mem.alloc(0x10);
    args![shape, rotation, first, second].to_vec()
}

fn prepare_a_cylinder_has_the_tensor_of_a_solid_cylinder_00cef6d0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log = scene(e);
    let ends = put_vecs(e, &[[0.0, 0.0, -1.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![ends, ends + 0x10, 1.0f32, 5.0f32, out].to_vec();
    }

    let _ = e.call(0x00ce_f6d0, &args![ends, ends + 0x10, 1.0f32, 5.0f32, out]);

    let pi = f64::from(std::f32::consts::PI);
    near_record(
        &e,
        out,
        (2.0 * pi, 5.0),
        [0.0; 3],
        [5.0 * (4.0 / 12.0 + 0.25), 5.0 * (4.0 / 12.0 + 0.25), 2.5],
    );

    let sideways = put_vecs(e, &[[-1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]]);
    if stage == 1 {
        return args![sideways, sideways + 0x10, 1.0f32, 5.0f32, out].to_vec();
    }

    e.call(
        0x00ce_f6d0,
        &args![sideways, sideways + 0x10, 1.0f32, 5.0f32, out],
    );
    assert_quarter_turn_about_y(&log);
    if stage == 2 {
        return args![ends, ends + 0x10, 1.0f32, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_f6d0, &args![ends, ends + 0x10, 1.0f32, 0.0f32, out]);
    if stage == 3 {
        return args![ends, ends + 0x10, 0.0f32, 1.0f32, out].to_vec();
    }

    e.call(0x00ce_f6d0, &args![ends, ends + 0x10, 0.0f32, 1.0f32, out]);
    args![ends, ends, 1.0f32, 1.0f32, out].to_vec()
}

fn prepare_recalc_aabb_extents_boxes_triangle_and_convex_subparts(e: &mut Engine) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    move_double(e, &log);
    box_double(e, &log);
    e.register_double(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
    let shape = new_shape(e, 1);
    extended_store_vec(e, shape + 0x80, [1.0; 4]);
    e.mem.set_f32(shape + 0xe4, 0.5);
    let vertices = box_vertices(e);
    let indices = e.mem.alloc(0x10);
    put(e, indices, &[0x0002_0100]);
    triangle_subpart(e, shape + 0x20, vertices, (indices, 3, 1, 0));
    e.mem.set_u32(shape + 0x20 + 0x14, 1);
    e.mem.set_u32(shape + 0xb4, shape + 0x20);
    let child = box_child(e, [-3.0, 0.0, 0.0, 0.0], [1.0, 1.0, 1.0, 0.0]);
    let convex = e.mem.alloc(0x40);
    let list = shape_list(e, &[child]);
    e.mem.set_u32(convex + 0x14, list);
    e.mem.set_u32(convex + 0x18, 1);
    e.mem.set_u32(shape + 0xc0, convex);
    e.mem.set_u32(shape + 0xc4, 1);
    args![shape].to_vec()
}

fn prepare_next_key_walks_children_subparts_then_convex_shapes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    extended_engine(e);
    let (this, _asked) = container(e, 3, vec![false, false, true, false, false, false]);
    let shape = this - 0x10;
    let subparts = e.mem.alloc(0xc0);
    e.mem.set_u32(shape + 0xb4, subparts);
    e.mem.set_u32(shape + 0xb8, 2);
    e.mem.set_u32(subparts + 0x14, 2);
    e.mem.set_u32(subparts + 0x60 + 0x14, 1);
    let convex = e.mem.alloc(0x80);
    e.mem.set_u32(shape + 0xc0, convex);
    e.mem.set_u32(convex + 0x18, 2);
    if stage == 0 {
        return args![this, 0u32].to_vec();
    }

    e.call(0x00d5_5bd0, &args![this, 0u32]);
    if stage == 1 {
        return args![this, 1u32].to_vec();
    }

    e.call(0x00d5_5bd0, &args![this, 1u32]);
    if stage == 2 {
        return args![this, 0x0100_0000u32].to_vec();
    }

    e.call(0x00d5_5bd0, &args![this, 0x0100_0000u32]);

    e.mem.set_u32(shape + 0xc4, 1);
    if stage == 3 {
        return args![this, 0x0100_0000u32].to_vec();
    }

    e.call(0x00d5_5bd0, &args![this, 0x0100_0000u32]);

    e.mem.set_u32(shape + 0xc4, 2);
    if stage == 4 {
        return args![this, 0x8000_0001u32].to_vec();
    }

    e.call(0x00d5_5bd0, &args![this, 0x8000_0001u32]);
    args![this, 0x8100_0001u32].to_vec()
}

fn prepare_the_recursive_sphere_holds_every_point(e: &mut Engine, stage: u32) -> Vec<u32> {
    numeric_engine(e);

    let points = geometry_rows_at(
        e,
        &[
            [0.0, 0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 2.0, 0.0],
        ],
    );
    let out = e.mem.alloc(16);
    if stage == 0 {
        return args![out, points, 4u32, 0u32, 0.0f32].to_vec();
    }

    e.call(0x00d5_beb0, &args![out, points, 4u32, 0u32, 0.0f32]);
    let sphere = load_vec4(&e, out);
    for centre in &sphere[..3] {
        assert_close(*centre, 2.0 / 3.0, 2e-3);
    }
    assert_close(sphere[3], (24.0f32 / 9.0).sqrt(), 2e-3);
    if stage == 1 {
        return args![out, points, 0u32, 0u32, 0.5f32].to_vec();
    }

    e.call(0x00d5_beb0, &args![out, points, 0u32, 0u32, 0.5f32]);

    let _ = load_vec4(&e, points);
    args![out, points + 0x10, 0u32, 1u32, 0.5f32].to_vec()
}

fn prepare_the_box_in_the_basis_takes_three_points_per_run(e: &mut Engine, stage: u32) -> Vec<u32> {
    geometry_engine(e);
    let basis = e.mem.alloc(0x30);
    for (i, row) in [
        [1.0f32, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]
    .into_iter()
    .enumerate()
    {
        store_vec4(e, basis + 0x10 * i as u32, row);
    }
    let points = e.mem.alloc(0x40);
    for (i, p) in [
        [0.0f32, 0.0, 0.0],
        [2.0, 4.0, 6.0],
        [1.0, 1.0, 1.0],
        [100.0, 100.0, 100.0],
    ]
    .into_iter()
    .enumerate()
    {
        store_vec4(e, points + 16 * i as u32, [p[0], p[1], p[2], 5.0]);
    }
    let half = e.mem.alloc(16);
    let centre = e.mem.alloc(16);
    if stage == 0 {
        return args![points, basis, 4u32, 16u32, half, centre].to_vec();
    }

    e.call(
        0x00d5_ae60,
        &args![points, basis, 4u32, 16u32, half, centre],
    );
    let _ = load_vec4(&e, half);

    args![points, basis, 2u32, 16u32, half, centre].to_vec()
}

fn prepare_the_four_point_sphere_is_the_circumsphere(e: &mut Engine) -> Vec<u32> {
    numeric_engine(e);
    let a = vector(e, [0.0; 4]);
    let b = vector(e, [2.0, 0.0, 0.0, 0.0]);
    let c = vector(e, [0.0, 2.0, 0.0, 0.0]);
    let d = vector(e, [0.0, 0.0, 2.0, 0.0]);
    let out = e.mem.alloc(16);
    args![out, a, b, c, d, 0.25f32].to_vec()
}

fn prepare_the_gradient_of_the_volume_is_negated_and_limited_to_one(e: &mut Engine) -> Vec<u32> {
    numeric_engine(e);
    let points = square_points(e);
    let angle = 10.0f64.to_radians();
    let (c, s) = (angle.cos() as f32, angle.sin() as f32);
    let params = geometry_rows_at(e, &[[c, s, 0.0, 0.0], [-s, c, 0.0, 0.0]]);
    let gradient = e.mem.alloc(0x20);
    args![params, points, 6u32, 16u32, 0.0001f32, gradient].to_vec()
}

fn prepare_two_spheres_are_combined_with_the_parallel_axis_shift_00ced090(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    matrix_doubles(e, &log);
    let list = element_list(e, &[[1.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![list, out].to_vec();
    }

    e.call(0x00ce_d090, &args![list, out]);

    e.mem.set_u32(list + 4, 0);
    if stage == 1 {
        return args![list, out].to_vec();
    }

    e.call(0x00ce_d090, &args![list, out]);
    let massless = element_list(e, &[[0.0; 4]]);
    let data = e.mem.u32(massless);
    e.mem.set_f32(data + MASS, 0.0);
    args![massless, out].to_vec()
}

fn prepare_convex_hull_properties_come_from_the_hull_builder_and_the_margin_loop_00cebbb0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    matrix_doubles(e, &log);
    let centre = inertia_put_vec(e, [1.0, 2.0, 3.0, 0.0]);
    let hull_rows = put_rows(e, tensor([1.0, 2.0, 3.0], [0.0; 3]));
    hull_doubles(e, &log, centre, hull_rows);
    let source = e.mem.alloc(0x10);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![source, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_bbb0, &args![source, 0.0f32, out]);

    let _ = (f64::from(0.05f32) / 5.0) as f32;
    let _ = logged_calls(&log, HULL_EXPAND);

    if stage == 1 {
        return args![source, 0.5f32, out].to_vec();
    }

    e.call(0x00ce_bbb0, &args![source, 0.5f32, out]);
    let surplus = 10.0 * 0.5 + 0.5 * (0.5 * 12.566371 * 0.5) / 3.0;
    near(e.mem.f32(out + VOLUME), 2.0 + surplus);
    let factor = surplus / (2.0 + surplus) + 1.0;
    near(e.mem.f32(out + INERTIA), factor);
    near(e.mem.f32(out + INERTIA + 0x14), 2.0 * factor);

    log_double(e, &log, INERTIA_HULL_DIMENSIONS, u32::MAX);
    args![source, 0.0f32, out].to_vec()
}

fn prepare_face_integrals_of_a_slanted_triangle_match_the_surface_integrals_00cec3d0(
    e: &mut Engine,
) -> Vec<u32> {
    setup(e);
    let this = e.mem.alloc(0x70);
    e.mem.set_u32(this + 4, 1);
    e.mem.set_u32(this + 8, 2);
    let corners = put_vecs(
        e,
        &[
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 3.0, 0.0],
        ],
    );
    let normal = inertia_put_vec(e, [6.0 / 7.0, 3.0 / 7.0, 2.0 / 7.0, 0.0]);
    args![this, corners, normal].to_vec()
}

fn prepare_a_symmetric_matrix_is_diagonalised_and_its_axes_are_orthonormal_00cec880(
    e: &mut Engine,
) -> Vec<u32> {
    setup(e);
    sqrt_double(e);
    let original = tensor([2.0, 2.0, 3.0], [1.0, 0.0, 0.0]);
    let matrix = put_rows(e, original);
    let axes = e.mem.alloc(0x30);
    args![matrix, axes].to_vec()
}

fn prepare_point_masses_give_the_summed_squares_about_their_mean_00cedcb0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    let (router, _) = heap(e, &log);
    let _ = e.mem.u32(router + 0x10);
    let points = e.mem.alloc(0x30);
    for (index, point) in [
        [1.0f32, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ]
    .into_iter()
    .enumerate()
    {
        for (lane, value) in point.into_iter().enumerate() {
            e.mem
                .set_f32(points + 12 * index as u32 + 4 * lane as u32, value);
        }
    }
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![points, 12i32, 4i32, 4.0f32, out].to_vec();
    }

    e.call(0x00ce_dcb0, &args![points, 12i32, 4i32, 4.0f32, out]);
    let _ = rows_at(&e, out + INERTIA);

    let _ = logged_calls(&log, GEOMETRY_ARRAY_RESERVE);

    let _ = logged_calls(&log, ALLOCATOR + 0x10);

    args![points, 12i32, 0i32, 4.0f32, out].to_vec()
}

fn prepare_the_volume_integrals_of_the_unit_cube_match_the_closed_forms_00ced390(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let cube = mesh(e, &CUBE_CORNERS, &CUBE_FACES);
    let this = e.mem.alloc(0x90);
    let offset = inertia_put_vec(e, [0.0; 4]);
    if stage == 0 {
        return args![this, cube, offset].to_vec();
    }

    e.call(0x00ce_d390, &args![this, cube, offset]);
    near(e.mem.f32(this + 0x64), 1.0);
    for lane in 0..3 {
        near(e.mem.f32(this + 0x68 + 4 * lane), 0.5);
        near(e.mem.f32(this + 0x74 + 4 * lane), 1.0 / 3.0);
        near(e.mem.f32(this + 0x80 + 4 * lane), 0.25);
    }

    inertia_store_vec(e, offset, [-0.5, -0.5, -0.5, 0.0]);
    if stage == 1 {
        return args![this, cube, offset].to_vec();
    }

    e.call(0x00ce_d390, &args![this, cube, offset]);
    near(e.mem.f32(this + 0x64), 1.0);
    for lane in 0..3 {
        near(e.mem.f32(this + 0x68 + 4 * lane), 0.0);
        near(e.mem.f32(this + 0x74 + 4 * lane), 1.0 / 12.0);
        near(e.mem.f32(this + 0x80 + 4 * lane), 0.0);
    }

    let empty = mesh(e, &CUBE_CORNERS, &[]);
    args![this, empty, offset].to_vec()
}

fn prepare_projection_integrals_of_a_right_triangle_match_the_closed_forms_00cec000(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let this = e.mem.alloc(0x40);
    e.mem.set_u32(this + 4, 1);
    let unit = put_vecs(e, &[[0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]]);
    if stage == 0 {
        return args![this, unit].to_vec();
    }

    e.call(0x00ce_c000, &args![this, unit]);
    let found = |offset: u32| e.mem.f32(this + offset);
    near(found(0xc), 1.0 / 2.0);
    near(found(0x10), 1.0 / 6.0);
    near(found(0x14), 1.0 / 6.0);
    near(found(0x18), 1.0 / 12.0);
    near(found(0x1c), 1.0 / 24.0);
    near(found(0x20), 1.0 / 12.0);
    near(found(0x24), 1.0 / 20.0);
    near(found(0x28), 1.0 / 60.0);
    near(found(0x2c), 1.0 / 60.0);
    near(found(0x30), 1.0 / 20.0);

    let shifted = put_vecs(
        e,
        &[
            [1.0, 1.0, 0.0, 0.0],
            [3.0, 1.0, 0.0, 0.0],
            [1.0, 2.0, 0.0, 0.0],
        ],
    );
    args![this, shifted].to_vec()
}

fn prepare_hkp_extended_mesh_shape_construct_ov2_copies_the_source_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    box_engine(e);
    let log = new_log();
    move_double(e, &log);
    e.register_double(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
    let _ = router(e, &log);
    reserve_double(e, &log);
    record(e, &log, SHAPE_COLLECTION_CONSTRUCT, 0);
    record(e, &log, CONTAINER_GET_NUM_CHILD_SHAPES, 11);
    let vertices = box_vertices(e);
    let indices = e.mem.alloc(0x10);
    put(e, indices, &[0x0002_0100]);
    let source = e.mem.alloc(0x80);
    extended_store_vec(e, source + 0x20, [1.0, 2.0, 3.0, 4.0]);
    e.mem.set_u32(source + 0x30, 9);
    let subparts = e.mem.alloc(0x70);
    e.mem.set_u32(source + 0x34, subparts);
    e.mem.set_u32(source + 0x38, 2);
    let welding = e.mem.alloc(0x10);
    e.mem.set_u16(welding, 0x11);
    e.mem.set_u16(welding + 2, 0x22);
    e.mem.set_u16(welding + 4, 0x33);
    e.mem.set_u32(source + 0x40, welding);
    e.mem.set_u32(source + 0x44, 3);
    e.mem.set_u8(source + 0x4c, 5);
    e.mem.set_f32(source + 0x50, 0.5);
    for (field, value) in [
        (0x00, vertices),
        (0x04, 12),
        (0x08, 0x11),
        (0x0c, indices),
        (0x14, 3),
        (0x1c, 1),
        (0x20, 0x22),
        (0x28, 0x33),
    ] {
        e.mem.set_u32(subparts + field, value);
    }
    e.mem.set_u8(subparts + 0x10, 1);
    e.mem.set_u8(subparts + 0x11, 1);
    e.mem.set_u16(subparts + 0x24, 4);
    e.mem.set_u16(subparts + 0x2c, 5);
    e.mem.set_u16(subparts + 0x30, 6);
    e.mem.set_u32(subparts + 0x38 + 0x34, 1);
    let this = e.mem.alloc(0x100);
    if stage == 0 {
        return args![this, source].to_vec();
    }

    let _ = e.call(0x00d5_6ab0, &args![this, source]).u32();

    let _ = e.mem.u32(this + 0xcc);

    let _ = e.mem.u32(this + 0xb4);

    e.mem.set_u32(source + 0x38, 1);
    e.mem.set_u32(source + 0x44, 0);
    let single = e.mem.alloc(0x100);
    args![single, source].to_vec()
}

fn prepare_inertia_is_raised_to_the_largest_of_the_linked_nodes_00cedec0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    let (router, _) = heap(e, &log);
    inertia_double(e, &log, router);

    let (list, a) = graph(e, [1.0; 3], [2.0, 3.0, 1.0]);
    if stage == 0 {
        return args![list, a, 2.0f32].to_vec();
    }

    e.call(0x00ce_dec0, &args![list, a, 2.0f32]);

    let seen = logged_calls(&log, SET_INERTIA);

    let _diagonal: Vec<f32> = seen[0][2..5]
        .iter()
        .map(|bits| f32::from_bits(*bits))
        .collect();

    let (list, a) = graph(e, [1.0; 3], [2.0, 3.0, 1.0]);
    e.mem.set_u8(a + 0xe8, 4);
    if stage == 1 {
        return args![list, a, 2.0f32].to_vec();
    }

    e.call(0x00ce_dec0, &args![list, a, 2.0f32]);

    let (list, a) = graph(e, [1.0, 7.0, 2.0], [0.0; 3]);
    e.mem.set_u32(list + 4, 0);
    args![list, a, 2.0f32].to_vec()
}

fn prepare_the_faces_of_a_plate_share_the_mass_by_area_00cefb90(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    matrix_doubles(e, &log);
    let (router, _) = heap(e, &log);
    let _ = e.mem.u32(router + 0x10);
    let square = mesh(
        e,
        &[
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
        ],
        &[[0, 1, 2], [0, 2, 3]],
    );
    let out = put_record(e, 7.0, 7.0, [7.0; 4], [[7.0; 4]; 3]);
    if stage == 0 {
        return args![square, 1e-6f32, 1u8, 12.0f32, out].to_vec();
    }

    let _ = e.call(0x00ce_fb90, &args![square, 1e-6f32, 1u8, 12.0f32, out]);

    let rows = rows_at(&e, out + INERTIA);
    near(rows[0][1], 0.0);
    near(rows[0][2], 0.0);
    near(rows[1][2], 0.0);
    let _ = logged_calls(&log, GEOMETRY_ARRAY_RESERVE);

    let other = put_record(e, 7.0, 7.0, [7.0; 4], [[7.0; 4]; 3]);
    if stage == 1 {
        return args![square, 1e-6f32, 0u8, 12.0f32, other].to_vec();
    }

    e.call(0x00ce_fb90, &args![square, 1e-6f32, 0u8, 12.0f32, other]);

    e.call(0x00ce_fb90, &args![square, 1e-6f32, 1u8, 0.0f32, out]);
    args![square, 0.0f32, 1u8, 12.0f32, out].to_vec()
}

fn prepare_a_capsule_is_a_cylinder_and_two_hemispheres_00ceeca0(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log = scene(e);
    let ends = put_vecs(e, &[[0.0, 0.0, -1.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![ends, ends + 0x10, 1.0f32, 10.0f32, out].to_vec();
    }

    let _ = e.call(0x00ce_eca0, &args![ends, ends + 0x10, 1.0f32, 10.0f32, out]);

    let _volume = f64::from(4.1887903f32) + 2.0 * f64::from(std::f32::consts::PI);

    let sideways = put_vecs(e, &[[-1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]]);
    if stage == 1 {
        return args![sideways, sideways + 0x10, 1.0f32, 10.0f32, out].to_vec();
    }

    e.call(
        0x00ce_eca0,
        &args![sideways, sideways + 0x10, 1.0f32, 10.0f32, out],
    );
    assert_quarter_turn_about_y(&log);
    if stage == 2 {
        return args![ends, ends + 0x10, 1.0f32, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_eca0, &args![ends, ends + 0x10, 1.0f32, 0.0f32, out]);
    args![ends, ends + 0x10, 0.0f32, 1.0f32, out].to_vec()
}

fn prepare_the_line_search_finds_the_lowest_volume_along_the_rows_delta(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    numeric_engine(e);
    let points = square_points(e);
    let rows = geometry_rows_at(e, &[[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]]);
    let delta = geometry_rows_at(e, &[[0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]]);
    if stage == 0 {
        return args![rows, 16u32, points, 6u32, 0.1f32, delta, 30i32].to_vec();
    }

    let step = e
        .call(
            0x00d5_b640,
            &args![rows, 16u32, points, 6u32, 0.1f32, delta, 30i32],
        )
        .f32();
    assert_close(step, 1.0, 0.01);

    let h = std::f32::consts::FRAC_1_SQRT_2;
    let lowest = geometry_rows_at(e, &[[h, h, 0.0, 0.0], [-h, h, 0.0, 0.0]]);
    args![lowest, 16u32, points, 6u32, 0.1f32, delta, 5i32].to_vec()
}

fn prepare_fit_grid_fits_the_points_into_the_grid(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let triangulator = new_triangulator(e);
    e.mem.set_f32(LARGEST_FLOAT, 1.0e30);
    e.mem.set_f32(SMALLEST_FLOAT, -1.0e30);
    e.mem.set_f64(MINIMUM_SIDE, 1.192_092_9e-5);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0102_9790, 32767.0);
    for (row, base) in [0x0126_a3e0u32, 0x0126_a3f0, 0x0126_a400, 0x0126_a410]
        .into_iter()
        .enumerate()
    {
        let mut lanes = [0.0; 4];
        lanes[row] = 1.0;
        put_vec(e, base, lanes);
    }

    let scaling: Rc<RefCell<Vec<Vec<f32>>>> = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&scaling);

    e.register_double(MATRIX_SET_PRODUCT, move |e, a| {
        seen.borrow_mut()
            .push((0..16).map(|word| e.mem.f32(a[1] + 4 * word)).collect());
        Ret::default()
    });
    e.register_double(MATRIX_SET_INVERSE, |_, _| Ret::default());

    let points = e.mem.alloc(0x40);
    let matrix = e.mem.alloc(0x40);
    for row in 0..4u32 {
        let mut lanes = [0.0; 4];
        lanes[row as usize] = 1.0;
        put_vec(e, matrix + 0x10 * row, lanes);
    }
    put_vec(e, points + 0x10, [0.0, 0.0, 0.0, 0.0]);
    put_vec(e, points + 0x20, [10.0, 20.0, 0.0, 0.0]);
    let descriptor = e.mem.alloc(0xc);
    e.mem.set_u32(descriptor, points + 0x10);
    e.mem.set_u32(descriptor + 4, 2);
    e.mem.set_u32(descriptor + 8, 0x10);
    if stage == 0 {
        return args![triangulator, descriptor, matrix, 1u8, 0u8].to_vec();
    }

    e.call(
        0x00e2_7850,
        &args![triangulator, descriptor, matrix, 1u8, 0u8],
    );

    let _ = scaling.borrow()[0].clone();

    args![triangulator, descriptor, matrix, 0u8, 1u8].to_vec()
}

fn prepare_group_regions_groups_triangles_into_regions_of_similar_planes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_vector_math(e);
    let mesh = new_mesh(e);
    let first = add_right_triangle(e, mesh, 3.0);
    let second = add_right_triangle(e, mesh, 2.0);
    let third = add_right_triangle(e, mesh, 1.0);
    let fourth = add_right_triangle(e, mesh, 1.5);
    put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 0.0]);
    put_vec(e, second + 0x20, [0.0, 0.0, 1.0, 0.001]);
    put_vec(e, third + 0x20, [0.0, 0.0, 1.0, 5.0]);
    put_vec(e, fourth + 0x20, [1.0, 0.0, 0.0, 0.0]);

    e.mem.set_u32(first + 0x14, second);
    e.mem.set_u32(second + 0x14, first);
    e.mem.set_u32(second + 0x18, third);
    e.mem.set_u32(third + 0x14, second + 1);
    e.mem.set_u32(first + 0x18, fourth);
    e.mem.set_u32(fourth + 0x14, first + 1);

    e.mem.set_u32(mesh + 0xd0, 7);
    e.mem.set_u32(mesh + 0xdc, 7);
    if stage == 0 {
        return args![mesh, 0.9f32, 0.01f32, 0u8].to_vec();
    }

    let _ = e
        .call(0x00e1_3b00, &args![mesh, 0.9f32, 0.01f32, 0u8])
        .u32();

    let part = |e: &Engine, triangle: u32| e.mem.u32(triangle + 0x34);

    let _ = [part(&e, first), part(&e, third), part(&e, fourth)];

    let _ = e.mem.u32(mesh + 0xcc);
    let seeds = e.mem.u32(mesh + 0xd8);
    for region in 0..3u32 {
        let _ = e.mem.u32(seeds + 4 * region);
    }

    let empty = new_mesh(e);
    e.mem.set_u32(empty + 0xd0, 4);
    args![empty, 0.9f32, 0.01f32, 0u8].to_vec()
}

fn prepare_mesh_segregate_vertices_based_on_part_id_00e18b70_gives_each_part_its_own_vertices(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_hk_map(e);
    let (mesh, _vertices, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [0.0, 2.0, 0.0, 1.0],
        ],
        &[[0, 1, 2], [0, 2, 3]],
    );
    e.mem.set_u32(triangles[0] + 0x30, 0);
    e.mem.set_u32(triangles[1] + 0x30, 1);
    args![mesh].to_vec()
}

fn prepare_mesh_fix_bindings_00e14d10_joins_matching_open_edges_and_reports_them(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    let reports = install_reporter(e, 0);
    e.register_double(STRING_BUFFER_APPEND_INT, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0; 4]);
    let b = add_vertex(e, mesh, [1.0, 0.0, 0.0, 0.0]);
    let c = add_vertex(e, mesh, [0.0, 1.0, 0.0, 0.0]);
    let d = add_vertex(e, mesh, [0.0, -1.0, 0.0, 0.0]);
    let _ = add_triangle(e, mesh, a, b, c);
    let _ = add_triangle(e, mesh, b, a, d);
    e.mem.set_u8(mesh + 0x101, 1);
    if stage == 0 {
        return args![mesh].to_vec();
    }

    e.call(0x00e1_4d10, &args![mesh]);

    let _reports = reports.borrow();

    let _numbers: Vec<u32> = calls(&e, STRING_BUFFER_APPEND_INT)
        .iter()
        .map(|call| call[1])
        .collect();

    let _texts: Vec<u32> = calls(&e, STRING_BUFFER_APPEND)
        .iter()
        .map(|call| call[1])
        .collect();

    let empty = new_mesh(e);
    e.mem.set_u8(empty + 0x101, 1);
    args![empty].to_vec()
}

fn prepare_join_boundary_loops_joins_the_open_edges_into_loops_with_the_largest_first(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_calc_aabb(e);
    let mesh = new_mesh(e);
    let large = add_right_triangle(e, mesh, 3.0);
    let small = add_right_triangle(e, mesh, 1.0);

    e.mem.set_u32(large + 0x30, 5);
    e.mem.set_u32(small + 0x30, 5);
    let out = new_empty_array(e);
    if stage == 0 {
        return args![mesh, out, 0xffff_ffffu32].to_vec();
    }

    let _ = e.call(0x00e1_7b00, &args![mesh, out, 0xffff_ffffu32]).u32();

    let loops: Vec<u32> = (0..2)
        .map(|index| e.mem.u32(e.mem.u32(out) + 4 * index))
        .collect();
    let _ = |e: &Engine, edge_loop: u32| e.mem.u32(e.mem.u32(edge_loop));

    let _edges: Vec<u32> = (0..3)
        .map(|index| e.mem.u32(e.mem.u32(loops[0]) + 8 * index + 4))
        .collect();

    let none = new_empty_array(e);
    if stage == 1 {
        return args![mesh, none, 9u32].to_vec();
    }

    e.call(0x00e1_7b00, &args![mesh, none, 9u32]);

    e.mem.set_u32(small + 0x30, 9);
    let only = new_empty_array(e);
    args![mesh, only, 9u32].to_vec()
}

fn prepare_mesh_fix_t_junctions_00e1ab00_splits_an_open_edge_at_a_vertex_on_it(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    install_vector_math(e);
    let _ = install_reporter(e, 0);
    e.register_double(STRING_BUFFER_APPEND_INT, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.mem.set_f32(0x0104_da4c, 1.0e-6);
    e.mem.set_f64(0x010d_5370, 1.0);
    install_point_to_line(e);
    let candidate = install_tree_query(e);
    let (mesh, _vertices, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [2.0, 0.0, 0.0, 1.0],
            [0.0, 2.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [8.0, 8.0, 0.0, 1.0],
            [8.0, 9.0, 0.0, 1.0],
        ],
        &[[0, 1, 2], [3, 4, 5]],
    );

    candidate.set(triangles[1]);
    e.mem.set_u8(mesh + 0x101, 1);
    args![mesh, 0.01f32, 1u8].to_vec()
}

fn prepare_mesh_locate_00e13210_describes_the_feature_nearest_to_a_point(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);
    let reports = install_reporter(e, 0);
    e.mem.set_f32(0x0104_da48, 1000.0);
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });

    let answer: Rc<Cell<(u32, [f32; 3])>> = Rc::new(Cell::new((0, [0.0; 3])));
    let query = Rc::clone(&answer);
    e.register_double(QUERY_NEAREST, move |e, a| {
        let (triangle, weights) = query.get();
        let collector = a[2];

        if triangle != 0 {
            e.mem.set_f32(collector + 0x20, 2.5);
            put_vec(e, collector + 0x30, [3.0, 0.0, 4.0, 0.0]);
            put_vec(
                e,
                collector + 0x40,
                [weights[0], weights[1], weights[2], 0.0],
            );
            e.mem.set_u32(collector + 0x50, triangle);
        }
        Ret::default()
    });
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [1.0, 2.0, 3.0, 1.0]);
    let b = add_vertex(e, mesh, [4.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 4.0, 0.0, 1.0]);
    put_vec(e, a + 0x20, [0.0, 0.0, -1.0, 0.0]);
    let triangle = add_triangle(e, mesh, a, b, c);
    put_vec(e, triangle + 0x20, [0.0, 0.0, 1.0, 0.0]);
    let neighbour = add_triangle(e, mesh, a, b, c);
    put_vec(e, neighbour + 0x20, [0.0, 1.0, 0.0, 0.0]);
    e.mem.set_u32(triangle + 0x14, neighbour);
    let point = e.mem.alloc(0x10);
    put_vec(e, point, [7.0, 8.0, 9.0, 0.0]);
    let record = e.mem.alloc(0x60);

    answer.set((triangle, [1.0, 0.0, 0.0]));
    if stage == 0 {
        return args![mesh, point, record].to_vec();
    }

    e.call(0x00e1_3210, &args![mesh, point, record]);
    {
        let _reports = reports.borrow();
    }

    let _ = 0.2f32;

    e.mem.set_u8(mesh + 0x101, 1);
    answer.set((triangle, [1.0, 1.0, 0.0]));
    if stage == 1 {
        return args![mesh, point, record].to_vec();
    }

    e.call(0x00e1_3210, &args![mesh, point, record]);

    answer.set((triangle, [1.0, 1.0, 1.0]));
    if stage == 2 {
        return args![mesh, point, record].to_vec();
    }

    e.call(0x00e1_3210, &args![mesh, point, record]);

    answer.set((0, [0.0; 3]));
    args![mesh, point, record].to_vec()
}

fn prepare_the_obb_of_a_box_hull_is_the_box(e: &mut Engine) -> Vec<u32> {
    numeric_engine(e);
    let (router, _frees) = memory_system(e);
    transform_doubles(e);
    let corners = box_points();
    hull_of(
        e,
        &corners[..8],
        &[
            [0, 1, 2],
            [1, 3, 2],
            [4, 5, 6],
            [5, 7, 6],
            [0, 1, 4],
            [1, 5, 4],
            [2, 3, 6],
            [3, 7, 6],
            [0, 2, 4],
            [2, 6, 4],
            [1, 3, 5],
            [3, 7, 5],
        ],
    );
    let _ = e.mem.u32(router);
    let half = e.mem.alloc(16);
    let transform = e.mem.alloc(0x40);
    args![0x7000u32, half, transform, 0i32].to_vec()
}

fn prepare_the_obb_of_other_hulls_is_the_smaller_of_the_two_bases(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    numeric_engine(e);
    let (router, _) = memory_system(e);
    transform_doubles(e);
    let vertices: [GeometryVec4; 4] = [
        [0.0, 0.0, 0.0, 0.0],
        [3.0, 0.0, 0.0, 0.0],
        [1.0, 2.0, 0.0, 0.0],
        [1.0, 1.0, 3.0, 0.0],
    ];
    let triangles = [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]];
    hull_of(e, &vertices, &triangles);
    let _ = e.mem.u32(router);
    let mut volumes = Vec::new();
    let mode = [0i32, 2][0];

    let half = e.mem.alloc(16);
    let transform = e.mem.alloc(0x40);
    if stage == 0 {
        return args![0x7000u32, half, transform, mode].to_vec();
    }

    e.call(0x00d5_d270, &args![0x7000u32, half, transform, mode]);

    let extents = load_vec4(&e, half);
    volumes.push(extents[0] * extents[1] * extents[2]);

    let rows = [0, 1, 2].map(|k| load_vec4(&e, transform + 0x10 * k));
    let centre = load_vec4(&e, transform + 0x30);
    for p in &vertices {
        for k in 0..3 {
            let _ = (p[0] - centre[0]) * rows[k][0]
                + (p[1] - centre[1]) * rows[k][1]
                + (p[2] - centre[2]) * rows[k][2];
        }
    }

    let mode = [0i32, 2][1];

    let half = e.mem.alloc(16);
    let transform = e.mem.alloc(0x40);
    args![0x7000u32, half, transform, mode].to_vec()
}

fn prepare_mesh_split_edge_00e18ed0_splits_an_edge_with_and_without_a_neighbour(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let positions = [
        [0.0, 0.0, 0.0, 1.0],
        [2.0, 0.0, 0.0, 1.0],
        [0.0, 2.0, 0.0, 1.0],
        [0.0, -2.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
    ];
    let out = e.mem.alloc(8);

    let (mesh, vertices, triangles) = pooled_mesh(e, &positions, &[[0, 1, 2], [2, 0, 3]]);
    let (t, n) = (triangles[0], triangles[1]);
    e.mem.set_u32(t + 0x1c, n);
    e.mem.set_u32(n + 0x14, t + 2);
    let m = vertices[4];
    if stage == 0 {
        return args![mesh, out, t, 0u32, m, 0u8].to_vec();
    }

    e.call(0x00e1_8ed0, &args![mesh, out, t, 0u32, m, 0u8]);

    let copy = e.mem.u32(mesh + 0x2c);

    let _corners: Vec<u32> = (0..3).map(|k| e.mem.u32(copy + 8 + 4 * k)).collect();

    let (mesh, vertices, triangles) = pooled_mesh(e, &positions, &[[0, 1, 2], [1, 0, 3]]);
    let (t, u) = (triangles[0], triangles[1]);
    e.mem.set_u32(t + 0x14, u);
    e.mem.set_u32(u + 0x14, t);
    let m = vertices[4];
    args![mesh, out, t, 0u32, m, 1u8].to_vec()
}

fn prepare_triangle_properties_cover_the_flat_the_degenerate_and_the_slab_case_00cee290(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    setup(e);
    let log = new_log();
    heap(e, &log);
    log_double(e, &log, GEOMETRY_DESTRUCTOR, 0);
    let corners = put_vecs(
        e,
        &[
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0, 0.0],
            [2.0, 2.0, 0.0, 0.0],
        ],
    );
    let at = |index: u32| corners + 0x10 * index;
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![at(0), at(1), at(2), 12.0f32, 0.0f32, out].to_vec();
    }

    let _ = e.call(
        0x00ce_e290,
        &args![at(0), at(1), at(2), 12.0f32, 0.0f32, out],
    );

    near_record(
        &e,
        out,
        (0.0, 12.0),
        [1.0 / 3.0, 1.0 / 3.0, 0.0],
        [2.0 / 3.0, 2.0 / 3.0, 4.0 / 3.0],
    );
    near(e.mem.f32(out + INERTIA + 4), 1.0 / 3.0);
    near(e.mem.f32(out + INERTIA + 0x10), 1.0 / 3.0);
    if stage == 1 {
        return args![at(0), at(3), at(4), 6.0f32, 1.0f32, out].to_vec();
    }

    let _ = e.call(
        0x00ce_e290,
        &args![at(0), at(3), at(4), 6.0f32, 1.0f32, out],
    );

    near(e.mem.f32(out + INERTIA + 4), -6.0);
    if stage == 2 {
        return args![at(0), at(1), at(2), 12.0f32, 0.2f32, out].to_vec();
    }

    let _ = e.call(
        0x00ce_e290,
        &args![at(0), at(1), at(2), 12.0f32, 0.2f32, out],
    );

    near_record(
        &e,
        out,
        (0.1, 12.0),
        [1.0 / 3.0, 1.0 / 3.0, 0.0],
        [2.0 / 3.0 + 0.04, 2.0 / 3.0 + 0.04, 4.0 / 3.0],
    );
    near(e.mem.f32(out + INERTIA + 4), 1.0 / 3.0);
    if stage == 3 {
        return args![at(0), at(1), at(2), 0.0f32, 0.2f32, out].to_vec();
    }

    e.call(
        0x00ce_e290,
        &args![at(0), at(1), at(2), 0.0f32, 0.2f32, out],
    );
    args![at(0), at(1), at(2), 1.0f32, -0.2f32, out].to_vec()
}

fn prepare_collapse_flat_edges_collapses_flat_edges_of_a_closed_mesh(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let hull_delete = |e: &mut Engine, mesh: u32| {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable, 0x0900_0090);
        let hull = e.mem.alloc(0x10);
        e.mem.set_u32(hull, vtable);
        e.mem.set_u32(mesh + 0xe4, hull);
    };
    e.register_double(0x0900_0090, |_, _| Ret::default());
    let limits = e.mem.alloc(8);

    e.mem.set_f32(limits, 2.0);
    e.mem.set_f32(limits + 4, 1000.0);
    let (mesh, _) = octahedron(e);
    hull_delete(e, mesh);
    if stage == 0 {
        return args![mesh, limits].to_vec();
    }

    e.call(0x00e1_7f40, &args![mesh, limits]);

    e.mem.set_f32(limits, -2.0);
    let (mesh, _) = octahedron(e);
    hull_delete(e, mesh);
    args![mesh, limits].to_vec()
}

fn prepare_a_sphere_adds_its_properties_at_the_transform_and_spheres_accumulate_00ceff00(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _log = scene(e);
    let sphere = shape_of(e, 1, 2.0);
    let above = transform_at(e, [0.0, 0.0, 5.0, 0.0]);
    let below = transform_at(e, [0.0, 0.0, -5.0, 0.0]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![sphere, above, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![sphere, above, 0.0f32, out]);
    let volume = sphere_volume(2.0);
    near_record(
        &e,
        out,
        (volume, volume),
        [0.0, 0.0, 5.0],
        [1.6 * volume; 3],
    );
    if stage == 1 {
        return args![sphere, below, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![sphere, below, 0.0f32, out]);
    near_record(
        &e,
        out,
        (2.0 * volume, 2.0 * volume),
        [0.0; 3],
        [53.2 * volume, 53.2 * volume, 3.2 * volume],
    );

    let _ = e.mem.bytes(out, 0x50);
    let kind = [0, 13, 29, 0x1234][0];

    let other = shape_of(e, kind, 2.0);
    if stage == 2 {
        return args![other, above, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![other, above, 0.0f32, out]);

    let kind = [0, 13, 29, 0x1234][1];

    let other = shape_of(e, kind, 2.0);
    if stage == 3 {
        return args![other, above, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![other, above, 0.0f32, out]);

    let kind = [0, 13, 29, 0x1234][2];

    let other = shape_of(e, kind, 2.0);
    if stage == 4 {
        return args![other, above, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![other, above, 0.0f32, out]);

    let kind = [0, 13, 29, 0x1234][3];

    let other = shape_of(e, kind, 2.0);
    args![other, above, 0.0f32, out].to_vec()
}

fn prepare_wrapper_shapes_recurse_with_the_composed_transform_00ceff00(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log = scene(e);
    transform_double(e, &log);
    let sphere = shape_of(e, 1, 1.0);
    let base = transform_at(e, [0.0, 0.0, 10.0, 0.0]);
    let _volume = sphere_volume(1.0);

    let (kind, child, translation_at, local) = [
        (11, 0x18, 0x20, [1.0, 0.0, 0.0]),
        (12, 0x18, 0x50, [0.0, 2.0, 0.0]),
        (15, 0x14, 0x60, [0.0, 0.0, 3.0]),
        (27, 0x18, 0x20, [0.0; 3]),
    ][0];

    let wrapper = shape_of(e, kind, 0.0);
    e.mem.set_u32(wrapper + child, sphere);
    inertia_store_vec(
        e,
        wrapper + translation_at,
        [local[0], local[1], local[2], 0.0],
    );
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![wrapper, base, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![wrapper, base, 0.0f32, out]);
    let _centre = [local[0], local[1], local[2] + 10.0].map(f64::from);

    let (kind, child, translation_at, local) = [
        (11, 0x18, 0x20, [1.0, 0.0, 0.0]),
        (12, 0x18, 0x50, [0.0, 2.0, 0.0]),
        (15, 0x14, 0x60, [0.0, 0.0, 3.0]),
        (27, 0x18, 0x20, [0.0; 3]),
    ][1];

    let wrapper = shape_of(e, kind, 0.0);
    e.mem.set_u32(wrapper + child, sphere);
    inertia_store_vec(
        e,
        wrapper + translation_at,
        [local[0], local[1], local[2], 0.0],
    );
    let out = e.mem.alloc(0x50);
    if stage == 1 {
        return args![wrapper, base, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![wrapper, base, 0.0f32, out]);
    let _centre = [local[0], local[1], local[2] + 10.0].map(f64::from);

    let (kind, child, translation_at, local) = [
        (11, 0x18, 0x20, [1.0, 0.0, 0.0]),
        (12, 0x18, 0x50, [0.0, 2.0, 0.0]),
        (15, 0x14, 0x60, [0.0, 0.0, 3.0]),
        (27, 0x18, 0x20, [0.0; 3]),
    ][2];

    let wrapper = shape_of(e, kind, 0.0);
    e.mem.set_u32(wrapper + child, sphere);
    inertia_store_vec(
        e,
        wrapper + translation_at,
        [local[0], local[1], local[2], 0.0],
    );
    let out = e.mem.alloc(0x50);
    if stage == 2 {
        return args![wrapper, base, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![wrapper, base, 0.0f32, out]);
    let _centre = [local[0], local[1], local[2] + 10.0].map(f64::from);

    let (kind, child, translation_at, local) = [
        (11, 0x18, 0x20, [1.0, 0.0, 0.0]),
        (12, 0x18, 0x50, [0.0, 2.0, 0.0]),
        (15, 0x14, 0x60, [0.0, 0.0, 3.0]),
        (27, 0x18, 0x20, [0.0; 3]),
    ][3];

    let wrapper = shape_of(e, kind, 0.0);
    e.mem.set_u32(wrapper + child, sphere);
    inertia_store_vec(
        e,
        wrapper + translation_at,
        [local[0], local[1], local[2], 0.0],
    );
    let out = e.mem.alloc(0x50);
    args![wrapper, base, 0.0f32, out].to_vec()
}

fn prepare_an_array_of_spheres_is_added_sphere_by_sphere_00ceff00(e: &mut Engine) -> Vec<u32> {
    let _log = scene(e);

    e.register_double(SPHERE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 1);
        e.mem.set_u32(a[0] + 0x10, a[1]);
        Ret::default()
    });
    let shape = shape_of(e, 21, 0.0);
    e.mem.set_u32(shape + 0x10, 2);
    inertia_store_vec(e, shape + 0x20, [3.0, 0.0, 0.0, 1.0]);
    inertia_store_vec(e, shape + 0x30, [-3.0, 0.0, 0.0, 1.0]);
    let origin = transform_at(e, [0.0; 4]);
    let out = e.mem.alloc(0x50);
    args![shape, origin, 0.0f32, out].to_vec()
}

fn prepare_the_children_of_a_container_are_added_in_key_order_00ceff00(e: &mut Engine) -> Vec<u32> {
    let log = scene(e);
    let small = shape_of(e, 1, 1.0);
    let large = shape_of(e, 1, 2.0);
    let shape = container_shape(e, &log, vec![small, large]);
    let origin = transform_at(e, [0.0; 4]);
    let out = e.mem.alloc(0x50);
    args![shape, origin, 0.0f32, out].to_vec()
}

fn prepare_boxes_capsules_and_cylinders_are_built_from_the_shape_record_00ceff00(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log = scene(e);
    let origin = transform_at(e, [0.0; 4]);

    let boxed = shape_of(e, 4, 0.5);
    inertia_store_vec(e, boxed + 0x20, [0.5, 1.0, 1.5, 0.0]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![boxed, origin, 0.0f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![boxed, origin, 0.0f32, out]);

    let capsule = shape_of(e, 5, 1.0);
    inertia_store_vec(e, capsule + 0x20, [0.0, 0.0, -1.0, 0.0]);
    inertia_store_vec(e, capsule + 0x30, [0.0, 0.0, 1.0, 0.0]);
    let capsule_out = e.mem.alloc(0x50);
    if stage == 1 {
        return args![capsule, origin, 0.0f32, capsule_out].to_vec();
    }

    e.call(0x00ce_ff00, &args![capsule, origin, 0.0f32, capsule_out]);
    let volume = sphere_volume(1.0) + 2.0 * f64::from(std::f32::consts::PI);
    near_record(
        &e,
        capsule_out,
        (volume, volume),
        [0.0; 3],
        [1.21 * volume, 1.21 * volume, 0.46 * volume],
    );

    let sink = Rc::clone(&log);
    e.register_double(CYLINDER_RADIUS, move |_, a| {
        sink.borrow_mut().push((CYLINDER_RADIUS, a.to_vec()));
        Ret {
            st0: 1.0,
            ..Ret::default()
        }
    });
    let cylinder = shape_of(e, 2, 0.5);
    inertia_store_vec(e, cylinder + 0x20, [0.0, 0.0, -1.0, 0.0]);
    inertia_store_vec(e, cylinder + 0x30, [0.0, 0.0, 1.0, 0.0]);
    let cylinder_out = e.mem.alloc(0x50);
    args![cylinder, origin, 0.0f32, cylinder_out].to_vec()
}

fn prepare_a_triangle_asks_00c98210_for_its_thickness_and_a_hull_gathers_its_vertices_00ceff00(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let log = scene(e);
    let origin = transform_at(e, [0.0; 4]);
    let sink = Rc::clone(&log);
    e.register_double(TRIANGLE_THICKNESS, move |_, a| {
        sink.borrow_mut().push((TRIANGLE_THICKNESS, a.to_vec()));
        Ret {
            st0: 1e-6,
            ..Ret::default()
        }
    });
    let triangle = shape_of(e, 3, 0.25);
    inertia_store_vec(e, triangle + 0x20, [0.0; 4]);
    inertia_store_vec(e, triangle + 0x30, [1.0, 0.0, 0.0, 0.0]);
    inertia_store_vec(e, triangle + 0x40, [0.0, 1.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x50);
    if stage == 0 {
        return args![triangle, origin, 0.75f32, out].to_vec();
    }

    e.call(0x00ce_ff00, &args![triangle, origin, 0.75f32, out]);

    let centre = inertia_load_vec(&e, out + CENTRE);
    near(centre[0], 1.0 / 3.0);
    near(centre[1], 1.0 / 3.0);

    let points = put_vecs(
        e,
        &[
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ],
    );
    e.register_double(GET_ORIGINAL_VERTICES, move |e, a| {
        e.mem.set_u32(a[1], points);
        e.mem.set_u32(a[1] + 4, 4);
        e.mem.set_u32(a[1] + 8, 4);
        Ret::default()
    });
    let centre_at = inertia_put_vec(e, [1.0, 2.0, 3.0, 0.0]);
    let rows_at_hull = put_rows(e, tensor([1.0, 2.0, 3.0], [0.0; 3]));
    hull_doubles(e, &log, centre_at, rows_at_hull);
    let convex = shape_of(e, 6, 0.0);
    let hull_out = e.mem.alloc(0x50);
    args![convex, origin, 0.0f32, hull_out].to_vec()
}

fn prepare_mesh_create_offset_00e1c940_moves_the_clone_along_its_vertex_normals(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    install_hk_map(e);
    install_vector_math(e);
    install_hull_functions(e, 3);
    install_calc_aabb(e);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.register_double(TREE_CONSTRUCTOR, |_, _| Ret::default());
    e.register_double(TREE_BUILD, |_, _| Ret::default());
    e.register_double(QUERY_TREE_COLLISION_POINTERS, |_, _| Ret::default());
    e.register_double(TREE_CLEAR, |_e, _a| Ret::default());
    e.register_double(NODE_MANAGER_DESTRUCTOR, |_, _| Ret::default());
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 1.0, 0.0, 1.0]);
    add_triangle(e, mesh, a, b, c);
    if stage == 0 {
        return args![mesh, 2.0f32, 1i32].to_vec();
    }

    let clone = e.call(0x00e1_c940, &args![mesh, 2.0f32, 1i32]).u32();

    let mut positions = Vec::new();
    let mut vertex = e.mem.u32(clone + 0x14);
    while vertex != 0 {
        positions.push(vec_at(&e, vertex + 0x10));

        vertex = e.mem.u32(vertex);
    }
    positions.sort_by(|x, y| x.partial_cmp(y).unwrap());
    for (_index, _expected) in [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0]].into_iter().enumerate() {}

    e.mem.set_u32(mesh + 0x38, 0x1234);
    args![mesh, 2.0f32, 2i32].to_vec()
}

fn prepare_sample_surface_samples_the_surface_with_a_subdivision_of_the_bounding_box(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);

    install_heap(e);
    e.mem.set_f32(0x010c_71d0, 0.5);
    e.mem.set_f32(0x010c_71d4, 0.5);
    e.mem.set_f32(0x010c_71d8, 0.5);
    e.mem.set_f32(0x010c_71dc, 0.5);
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });

    let dimensions: Rc<Cell<u32>> = Rc::new(Cell::new(3));
    let built = Rc::clone(&dimensions);
    e.register_double(CONVEX_HULL_CONSTRUCTOR, |_, _| Ret::default());
    e.register_double(CONVEX_HULL_DESTRUCTOR, |_, _| Ret::default());
    e.register_double(BUILD_CONFIG_CONSTRUCTOR, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register_double(INERTIA_HULL_BUILD, move |_, _| Ret {
        eax: built.get(),
        ..Ret::default()
    });
    e.register_double(HULL_POINT_QUERY, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register_double(BOX_LONGEST_AXIS, |_, _| Ret::default());

    let distance: Rc<Cell<f32>> = Rc::new(Cell::new(4.0));
    let squared = Rc::clone(&distance);
    e.register_double(0x00e1_3210, move |e, a| {
        e.mem.set_f32(a[2] + 0x40, squared.get());
        e.mem.set_u8(a[2] + 0x44, 0);
        Ret::default()
    });
    let mesh = new_mesh(e);
    add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    add_vertex(e, mesh, [2.0, 2.0, 2.0, 1.0]);
    let out = new_empty_array(e);
    if stage == 0 {
        return args![mesh, 0i32, 0.5f32, out, 0u8].to_vec();
    }

    e.call(0x00e1_4620, &args![mesh, 0i32, 0.5f32, out, 0u8]);

    distance.set(1.0);
    let out = new_empty_array(e);
    if stage == 1 {
        return args![mesh, 1i32, 0.5f32, out, 0u8].to_vec();
    }

    e.call(0x00e1_4620, &args![mesh, 1i32, 0.5f32, out, 0u8]);

    let mut centres: Vec<[f32; 4]> = (0..8)
        .map(|index| vec_at(&e, e.mem.u32(out) + 16 * index))
        .collect();
    centres.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut expected = Vec::new();
    for x in [0.5f32, 1.5] {
        for y in [0.5f32, 1.5] {
            for z in [0.5f32, 1.5] {
                expected.push([x, y, z, 0.5]);
            }
        }
    }

    dimensions.set(2);
    let out = new_empty_array(e);
    args![mesh, 1i32, 0.5f32, out, 0u8].to_vec()
}

fn prepare_the_mean_and_covariance_are_weighted_by_the_triangle_areas(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    numeric_engine(e);
    let (_, _frees) = memory_system(e);
    let vertices = geometry_rows_at(
        e,
        &[
            [0.0, 0.0, 0.0, 7.0],
            [2.0, 0.0, 0.0, 7.0],
            [0.0, 2.0, 0.0, 7.0],
        ],
    );
    let covariance = e.mem.alloc(0x30);
    let mean = e.mem.alloc(16);
    if stage == 0 {
        return args![vertices, 3i32, 16u32, covariance, mean, 0u32].to_vec();
    }

    e.call(
        0x00d5_c1a0,
        &args![vertices, 3i32, 16u32, covariance, mean, 0u32],
    );
    let third = 2.0f32 / 3.0;
    let found = load_vec4(&e, mean);
    assert_close(found[0], third, 1e-6);
    assert_close(found[1], third, 1e-6);
    assert_close(found[2], 0.0, 1e-6);

    let expected = [
        [4.0f32 / 9.0, -2.0 / 9.0, 0.0],
        [-2.0 / 9.0, 4.0 / 9.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    for (r, row) in expected.into_iter().enumerate() {
        let found = load_vec4(&e, covariance + 0x10 * r as u32);
        for (k, value) in row.into_iter().enumerate() {
            assert_close(found[k], value, 1e-5);
        }
    }

    if stage == 1 {
        return args![vertices, 2i32, 16u32, covariance, mean, 0u32].to_vec();
    }

    e.call(
        0x00d5_c1a0,
        &args![vertices, 2i32, 16u32, covariance, mean, 0u32],
    );

    let flat = geometry_rows_at(e, &[[1.0; 4], [1.0; 4], [1.0; 4]]);
    args![flat, 3i32, 16u32, covariance, mean, 0u32].to_vec()
}

fn prepare_filter_sample_edges_keeps_the_edges_whose_sample_line_hits_nothing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);
    install_heap(e);
    install_vector_math(e);
    e.mem.set_f64(0x0101_ffa0, 0.1);
    e.mem.set_f64(0x0101_1588, 0.5);

    let found: Rc<Cell<u8>> = Rc::new(Cell::new(0));
    let flag = Rc::clone(&found);
    e.register_double(0x00e1_3210, move |e, a| {
        put_vec(e, a[2], [0.0; 4]);
        e.mem.set_f32(a[2] + 0x40, 1.0);
        e.mem.set_u8(a[2] + 0x44, flag.get());
        Ret::default()
    });

    e.mem.set_u32(LINE_SHAPE_VTABLE + 0xc, 0x0900_0070);
    e.register_double(0x0900_0070, |_, a| Ret {
        eax: a[1],
        ..Ret::default()
    });
    let hit: Rc<Cell<u8>> = Rc::new(Cell::new(0));
    let hits = Rc::clone(&hit);
    e.register_double(QUERY_AABB, move |e, a| {
        e.mem.set_u8(a[2] + 0x10, hits.get());
        Ret::default()
    });
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 2.0, 0.0, 1.0]);
    for vertex in [a, b, c] {
        put_vec(e, vertex + 0x20, [0.0, 0.0, 1.0, 0.0]);
    }
    let triangle = add_triangle(e, mesh, a, b, c);
    put_vec(e, triangle + 0x20, [0.0, 0.0, 1.0, 0.0]);
    let out = new_empty_array(e);
    if stage == 0 {
        return args![mesh, 10.0f32, out].to_vec();
    }

    e.call(0x00e1_75b0, &args![mesh, 10.0f32, out]);

    let _ = [0.0, 0.0, 1.0, 1.0];
    let _ = [2.0, 0.0, 1.0, 1.0];
    let _ = [0.0, 2.0, 1.0, 1.0];

    let _points: Vec<[f32; 4]> = (0..6)
        .map(|index| vec_at(&e, e.mem.u32(out) + 16 * index))
        .collect();

    hit.set(1);
    let out = new_empty_array(e);
    if stage == 1 {
        return args![mesh, 10.0f32, out].to_vec();
    }

    e.call(0x00e1_75b0, &args![mesh, 10.0f32, out]);

    hit.set(0);
    found.set(1);
    let out = new_empty_array(e);
    args![mesh, 10.0f32, out].to_vec()
}

fn prepare_mesh_explode_parts_00e1b820_makes_one_mesh_per_part(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_hk_map(e);
    let _ = install_hull_functions(e, 3);
    e.register_double(0x00d9_c110, |_, _| Ret::default());
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
    e.mem.set_f32(0x0106_ea1c, 2.0);
    e.mem.set_f32(0x0101_41cc, 0.001);
    let source = new_mesh(e);
    e.mem.set_u32(source + 0x38, 0x4321);
    let vertices: Vec<u32> = (0..7)
        .map(|index| add_vertex(e, source, [index as f32, 0.0, 0.0, 1.0]))
        .collect();

    let first = add_triangle(e, source, vertices[0], vertices[1], vertices[2]);
    let second = add_triangle(e, source, vertices[0], vertices[2], vertices[3]);
    let third = add_triangle(e, source, vertices[4], vertices[5], vertices[6]);
    let unused = add_triangle(e, source, vertices[0], vertices[1], vertices[2]);
    for (triangle, part) in [
        (first, 0u32),
        (second, 0),
        (third, 1),
        (unused, 0xffff_ffff),
    ] {
        e.mem.set_u32(triangle + 0x30, part);
    }
    e.mem.set_u32(first + 0x1c, second);
    e.mem.set_u32(second + 0x14, first + 2);
    let array = new_empty_array(e);
    if stage == 0 {
        return args![source, array, 0u8, 0u8].to_vec();
    }

    let _ = e.call(0x00e1_b820, &args![source, array, 0u8, 0u8]).i32();

    let meshes: Vec<u32> = (0..2)
        .map(|index| e.mem.u32(e.mem.u32(array) + 4 * index))
        .collect();

    let list = triangle_list(&e, meshes[0]);
    assert_links_symmetric(&e, &list);
    let _linked: Vec<u32> = list
        .iter()
        .flat_map(|triangle| (0..3).map(move |edge| (triangle, edge)))
        .map(|(triangle, edge)| e.mem.u32(triangle + 0x14 + 4 * edge))
        .filter(|link| link & !3 != 0)
        .collect();

    let array = new_empty_array(e);
    if stage == 1 {
        return args![source, array, 1u8, 1u8].to_vec();
    }

    e.call(0x00e1_b820, &args![source, array, 1u8, 1u8]);

    let _meshes: Vec<u32> = (0..2)
        .map(|index| e.mem.u32(e.mem.u32(array) + 4 * index))
        .collect();

    let empty = new_mesh(e);
    args![empty, array, 0u8, 0u8].to_vec()
}

fn prepare_mesh_split_parts_00e1aec0_splits_the_second_part_where_the_first_cuts_it(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    e.register_double(IS_NORMALIZED_3, |e, a| {
        e.mem.set_u8(a[1], 0);
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    e.register_double(TREE_CLEAR, |_, _| Ret::default());
    e.register_double(TREE_BUILD, |_, _| Ret::default());
    e.register_double(TRIANGLES_INTERSECT, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.mem.set_f32(0x0101_41cc, 0.001);
    e.mem.set_f64(MINIMUM_CROSS_LENGTH, 1.0e-6);
    put_vec(e, ONES, [1.0; 4]);
    let (mesh, _, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [4.0, 0.0, 0.0, 1.0],
            [0.0, 4.0, 0.0, 1.0],
            [0.5, 0.5, -1.0, 1.0],
            [0.5, 0.5, 1.0, 1.0],
            [0.5, 2.0, 1.0, 1.0],
        ],
        &[[0, 1, 2], [3, 4, 5]],
    );
    let (first, second) = (triangles[0], triangles[1]);
    e.mem.set_u32(first + 0x30, 1);
    e.mem.set_u32(second + 0x30, 2);
    put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 0.0]);

    let nodes = [e.mem.alloc(0x30), e.mem.alloc(0x30)];
    e.mem.set_u32(nodes[0] + 0x20, first);
    e.mem.set_u32(nodes[1] + 0x20, second);
    e.register_double(NODE_AT, move |_, a| Ret {
        eax: nodes[a[1] as usize],
        ..Ret::default()
    });
    e.register_double(QUERY_TREE_COLLISION, |e, a| {
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, 0);
        e.mem.set_u32(data + 4, 1);
        e.mem.set_u32(a[2], data);
        e.mem.set_u32(a[2] + 4, 1);
        e.mem.set_u32(a[2] + 8, 0x8000_0002);
        Ret::default()
    });
    e.mem.set_u8(mesh + 0x101, 1);
    args![mesh, 1u32, 2u32].to_vec()
}

fn prepare_add_degenerate_triangles_adds_a_degenerate_triangle_for_each_sharp_edge(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_vector_math(e);
    install_determinant(e, 1.0);
    let other = new_mesh(e);
    let a = add_vertex(e, other, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, other, [1.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, other, [0.0, 1.0, 0.0, 1.0]);
    let d = add_vertex(e, other, [0.0, 0.0, 1.0, 1.0]);
    for vertex in [a, b] {
        put_vec(e, vertex + 0x20, [0.0, 0.0, 1.0, 0.0]);
    }
    let first = add_triangle(e, other, a, b, c);
    let second = add_triangle(e, other, b, a, d);
    e.mem.set_u32(first + 0x14, second);
    e.mem.set_u32(second + 0x14, first);
    put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 0.0]);
    put_vec(e, second + 0x20, [0.0, 1.0, 0.0, 0.0]);
    let this = new_mesh(e);
    if stage == 0 {
        return args![this, 0.5f32, 0.5f32, other].to_vec();
    }

    e.call(0x00e1_95c0, &args![this, 0.5f32, 0.5f32, other]);

    let end = e.mem.u32(this + 0x14);
    let _ = e.mem.u32(end);

    let triangle = e.mem.u32(this + 0x2c);
    let _corners: Vec<u32> = (0..3).map(|k| e.mem.u32(triangle + 8 + 4 * k)).collect();

    let quiet = new_mesh(e);
    args![quiet, 2.0f32, 0.5f32, other].to_vec()
}

fn prepare_sample_edges_samples_the_vertices_and_the_edges_of_the_mesh(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_vector_math(e);
    install_ftol(e);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f32(0x0104_da4c, 1.0e-7);
    put_vec(e, ONES, [1.0; 4]);

    e.register_double(0x00e1_3210, |e, a| {
        put_vec(e, a[2], [0.0; 4]);
        e.mem.set_f32(a[2] + 0x40, 1.0);
        e.mem.set_u8(a[2] + 0x44, 0);
        Ret::default()
    });
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 2.0, 0.0, 1.0]);
    for vertex in [a, b, c] {
        put_vec(e, vertex + 0x20, [0.0, 0.0, 1.0, 0.0]);
    }
    let triangle = add_triangle(e, mesh, a, b, c);
    put_vec(e, triangle + 0x20, [0.0, 0.0, 1.0, 0.0]);

    let params = e.mem.alloc(0x20);
    e.mem.set_f32(params, 1.0);
    e.mem.set_f32(params + 4, 1.0);
    e.mem.set_f32(params + 8, 0.5);
    e.mem.set_f32(params + 0xc, 0.0);
    e.mem.set_f32(params + 0x10, 0.5);
    e.mem.set_u32(params + 0x18, 1);
    let out = new_empty_array(e);

    e.mem.set_u8(params + 0x15, 1);
    if stage == 0 {
        return args![mesh, params, out].to_vec();
    }

    e.call(0x00e1_7010, &args![mesh, params, out]);

    let mut points: Vec<[f32; 4]> = (0..3)
        .map(|index| vec_at(&e, e.mem.u32(out) + 16 * index))
        .collect();
    points.sort_by(|x, y| x.partial_cmp(y).unwrap());

    e.mem.set_u8(params + 0x15, 0);
    e.mem.set_u8(params + 0x16, 1);
    e.mem.set_u8(params + 0x17, 1);
    let out = new_empty_array(e);
    if stage == 1 {
        return args![mesh, params, out].to_vec();
    }

    e.call(0x00e1_7010, &args![mesh, params, out]);

    let mut points: Vec<[f32; 4]> = (0..3)
        .map(|index| vec_at(&e, e.mem.u32(out) + 16 * index))
        .collect();
    points.sort_by(|x, y| x.partial_cmp(y).unwrap());

    let neighbour = add_triangle(e, mesh, a, b, c);
    put_vec(e, neighbour + 0x20, [0.0, 0.0, 3.0, 0.0]);
    e.mem.set_u32(triangle + 0x14, neighbour);
    let out = new_empty_array(e);
    if stage == 2 {
        return args![mesh, params, out].to_vec();
    }

    e.call(0x00e1_7010, &args![mesh, params, out]);

    e.mem.set_u8(params + 0x16, 0);
    let out = new_empty_array(e);
    args![mesh, params, out].to_vec()
}

fn prepare_mesh_clip_triangles_00e19d60_splits_at_the_first_contact(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let tolerance = 0.1f32;

    engine(e);
    install_heap(e);
    let reports = install_clip_doubles(e, 0.0, 10.0, [9.0; 3]);
    let (mesh_a, a) = single_triangle_mesh(
        e,
        [
            [0.0, 0.0, 0.0, 1.0],
            [2.0, 0.0, 0.0, 1.0],
            [0.0, 2.0, 0.0, 1.0],
        ],
    );
    let (mesh_b, b) = single_triangle_mesh(
        e,
        [
            [1.0, -1.0, 0.0, 1.0],
            [1.0, 1.0, 0.0, 1.0],
            [5.0, 5.0, 5.0, 1.0],
        ],
    );
    if stage == 0 {
        return args![mesh_a, a, mesh_b, b, tolerance].to_vec();
    }

    let _got = e
        .call(0x00e1_9d60, &args![mesh_a, a, mesh_b, b, tolerance])
        .u8();

    {
        let _reports = reports.borrow();
    }
    let _texts: Vec<u32> = calls(&e, STRING_BUFFER_APPEND)
        .iter()
        .map(|call| call[1])
        .collect();

    let _floats: Vec<u32> = calls(&e, STRING_BUFFER_APPEND_FLOAT)
        .iter()
        .map(|call| call[1])
        .collect();

    engine(e);
    install_heap(e);
    let _reports = install_clip_doubles(e, 10.0, 0.0, [9.0; 3]);
    let (mesh_a, a) = single_triangle_mesh(
        e,
        [
            [0.5, 0.0, 0.0, 1.0],
            [0.5, 0.0, 1.0, 1.0],
            [0.5, 1.0, 0.0, 1.0],
        ],
    );
    let (mesh_b, b) = single_triangle_mesh(
        e,
        [
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
        ],
    );
    if stage == 1 {
        return args![mesh_a, a, mesh_b, b, tolerance].to_vec();
    }

    let _got = e
        .call(0x00e1_9d60, &args![mesh_a, a, mesh_b, b, tolerance])
        .u8();

    engine(e);
    install_heap(e);
    let _reports = install_clip_doubles(e, 10.0, 10.0, [0.2, 0.2, 0.0]);
    let (mesh_a, a) = single_triangle_mesh(
        e,
        [
            [0.2, 0.2, -1.0, 1.0],
            [0.2, 0.2, 1.0, 1.0],
            [0.2, 0.6, 0.0, 1.0],
        ],
    );
    let (mesh_b, b) = single_triangle_mesh(
        e,
        [
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
        ],
    );
    if stage == 2 {
        return args![mesh_a, a, mesh_b, b, tolerance].to_vec();
    }

    let _ = e
        .call(0x00e1_9d60, &args![mesh_a, a, mesh_b, b, tolerance])
        .u8();

    engine(e);
    install_heap(e);
    let _ = install_clip_doubles(e, 10.0, 10.0, [9.0; 3]);
    let (mesh_a, a) = single_triangle_mesh(
        e,
        [
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
        ],
    );
    let (mesh_b, b) = single_triangle_mesh(
        e,
        [
            [0.0, 0.0, 5.0, 1.0],
            [1.0, 0.0, 5.0, 1.0],
            [0.0, 1.0, 5.0, 1.0],
        ],
    );
    args![mesh_a, a, mesh_b, b, tolerance].to_vec()
}

fn prepare_eight_points_on_a_sphere_with_right_angles_are_a_box(e: &mut Engine) -> Vec<u32> {
    numeric_engine(e);
    let (_, _frees) = memory_system(e);
    transform_doubles(e);
    let points = box_points();
    let data = geometry_rows_at(e, &points);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, data);
    e.mem.set_u32(list + 4, points.len() as u32);
    let half = geometry_rows_at(e, &[[0.0, 0.0, 0.0, 4.0]]);
    let transform = e.mem.alloc(0x40);
    args![list, half, transform, 0.01f32].to_vec()
}

fn prepare_other_than_eight_points_on_the_sphere_is_not_a_box(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    numeric_engine(e);
    let (_, frees) = memory_system(e);
    transform_doubles(e);
    let data = geometry_rows_at(e, &[[0.0; 4], [2.0, 0.0, 0.0, 0.0]]);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, data);
    e.mem.set_u32(list + 4, 2);
    let half = e.mem.alloc(16);
    let transform = e.mem.alloc(0x40);
    if stage == 0 {
        return args![list, half, transform, 0.01f32].to_vec();
    }

    let _sizes: Vec<u32> = frees.borrow().iter().map(|f| f.1).collect();

    let mut points = Vec::new();
    for (z, turn) in [(0.6f64, 0.0f64), (-0.6, 45.0)] {
        for k in 0..4 {
            let angle = (turn + 90.0 * f64::from(k)).to_radians();
            points.push([
                (0.8 * angle.cos()) as f32,
                (0.8 * angle.sin()) as f32,
                z as f32,
                0.0,
            ]);
        }
    }
    let data = geometry_rows_at(e, &points);
    e.mem.set_u32(list, data);
    e.mem.set_u32(list + 4, points.len() as u32);
    args![list, half, transform, 0.01f32].to_vec()
}

fn prepare_mesh_retriangulate_from_planes_00e21100_rebuilds_each_part_from_its_boundary(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_vector_math(e);
    install_tree_rebuild(e);
    install_projection(e);
    install_reporter(e, 0);

    let (mesh, vertices, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [10.0, 0.0, 0.0, 1.0],
            [0.0, 10.0, 0.0, 1.0],
        ],
        &[[0, 1, 2]],
    );
    let planes = e.mem.alloc(0x10);
    put_vec(e, planes, [0.0, 0.0, 1.0, 0.0]);
    e.mem.set_u32(mesh + 0xcc, planes);
    e.mem.set_u32(mesh + 0xd0, 1);
    e.mem.set_u32(triangles[0] + 0x30, 0);
    e.mem.set_u32(triangles[0] + 0x34, 0);
    e.mem.set_u32(triangles[0] + 0x38, 0x55);
    e.mem.set_u8(mesh + 0x101, 1);
    if stage == 0 {
        return args![mesh].to_vec();
    }

    e.call(0x00e2_1100, &args![mesh]);

    let list = triangle_list(&e, mesh);

    let mut corners = corners_of(&e, list[0]);
    corners.sort_unstable();
    let mut expected = vertices.clone();
    expected.sort_unstable();

    let empty = new_mesh(e);
    e.mem.set_u8(empty + 0x101, 1);
    args![empty].to_vec()
}

fn prepare_mesh_split_geometry_00e160f0_cuts_the_pieces_along_the_candidates(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);
    install_heap(e);
    e.mem.set_f32(SPLIT_TOLERANCE, 0.001);
    put_vec(e, ONES, [1.0; 4]);

    e.register_double(EXTENDED_SET_TRANSFORMED_POS, |e, a| {
        for word in 0..4 {
            let value = e.mem.u32(a[2] + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, value);
        }
        Ret::default()
    });
    e.register_double(CALC_AABB, |e, a| {
        let points: Vec<[f32; 4]> = (0..a[1])
            .map(|index| vec_at(e, a[0] + 0x10 * index))
            .collect();
        let low: [f32; 4] =
            std::array::from_fn(|lane| points.iter().map(|p| p[lane]).fold(f32::MAX, f32::min));
        let high: [f32; 4] =
            std::array::from_fn(|lane| points.iter().map(|p| p[lane]).fold(f32::MIN, f32::max));
        put_vec(e, a[2], low);
        put_vec(e, a[2] + 0x10, high);
        Ret::default()
    });

    let candidate: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let found = Rc::clone(&candidate);
    e.register_double(QUERY_AABB, move |e, a| {
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, found.get());
        e.mem.set_u32(a[2] + 4, data);
        e.mem.set_u32(a[2] + 8, 1);
        e.mem.set_u32(a[2] + 0xc, 0x8000_0004);
        Ret::default()
    });
    let hit: Rc<Cell<u32>> = Rc::new(Cell::new(1));
    let intersects = Rc::clone(&hit);
    e.register_double(TRIANGLES_INTERSECT, move |_, _| Ret {
        eax: intersects.get(),
        ..Ret::default()
    });
    let mesh = new_mesh(e);
    let leaf_vertex = add_vertex(e, mesh, [0.0; 4]);
    let leaf = add_triangle(e, mesh, leaf_vertex, leaf_vertex, leaf_vertex);

    put_vec(e, leaf + 0x20, [1.0, 0.0, 0.0, -1.0]);
    candidate.set(leaf);
    let geometry = new_geometry(
        e,
        [
            [0.0, 0.0, 0.0, 1.0],
            [4.0, 0.0, 0.0, 1.0],
            [0.0, 4.0, 0.0, 1.0],
        ],
    );
    let output = e.mem.alloc(0x18);
    e.mem.set_u32(output + 8, 0x8000_0000);
    e.mem.set_u32(output + 0x14, 0x8000_0000);
    let transform = e.mem.alloc(0x40);
    if stage == 0 {
        return args![mesh, transform, geometry, transform, output].to_vec();
    }

    e.call(
        0x00e1_60f0,
        &args![mesh, transform, geometry, transform, output],
    );

    let vertices = e.mem.u32(output);
    let _triangles: Vec<[[f32; 3]; 3]> = (0..3)
        .map(|piece| {
            std::array::from_fn(|corner| {
                let at = vec_at(&e, vertices + 0x30 * piece + 0x10 * corner as u32);
                [at[0], at[1], at[2]]
            })
        })
        .collect();

    let records = e.mem.u32(output + 0xc);
    let _words: Vec<u32> = (0..12).map(|word| e.mem.u32(records + 4 * word)).collect();

    hit.set(0);
    let output = e.mem.alloc(0x18);
    e.mem.set_u32(output + 8, 0x8000_0000);
    e.mem.set_u32(output + 0x14, 0x8000_0000);
    args![mesh, transform, geometry, transform, output].to_vec()
}

fn prepare_mesh_cut_00e1bd30_splits_the_triangles_along_the_plane(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_hk_map(e);
    let (mesh, _, triangles) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [2.0, 0.0, 1.0, 1.0],
            [0.0, 2.0, 1.0, 1.0],
        ],
        &[[0, 1, 2]],
    );
    let plane = e.mem.alloc(0x10);
    let out = e.mem.alloc(4);

    put_vec(e, plane, [0.0, 0.0, 1.0, 5.0]);
    e.mem.set_u32(triangles[0] + 0x30, 9);
    if stage == 0 {
        return args![mesh, out, plane, 0u8].to_vec();
    }

    let _ = e.call(0x00e1_bd30, &args![mesh, out, plane, 0u8]).u32();

    put_vec(e, plane, [0.0, 0.0, 1.0, -0.5]);
    if stage == 1 {
        return args![mesh, out, plane, 0u8].to_vec();
    }

    e.call(0x00e1_bd30, &args![mesh, out, plane, 0u8]);

    let list = triangle_list(&e, mesh);
    assert_links_symmetric(&e, &list);

    let (mesh, _, _) = pooled_mesh(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [2.0, 0.0, 1.0, 1.0],
            [0.0, 2.0, 1.0, 1.0],
        ],
        &[[0, 1, 2]],
    );
    args![mesh, out, plane, 1u8].to_vec()
}

fn prepare_triangulator_insert_point_00e27ea0_respects_marked_edges(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_reporter(e, 0);
    let triangulator = new_triangulator(e);
    let located = e.mem.alloc(0xc);
    let out = e.mem.alloc(0xc);

    e.call(
        0x00e2_4200,
        &args![triangulator, located, 0x7fffu32, 5000u32],
    );
    let (triangle, corner) = (e.mem.u32(located + 4), e.mem.u32(located + 8));

    mark_edge(e, triangle, corner);
    let _ = e.mem.u32(triangulator + 0x38);
    if stage == 0 {
        return args![triangulator, out, 0x7fffu32, 5000u32, 1u8, located, 0u8].to_vec();
    }

    e.call(
        0x00e2_7ea0,
        &args![triangulator, out, 0x7fffu32, 5000u32, 1u8, located, 0u8],
    );

    if stage == 1 {
        return args![triangulator, out, 0x7fffu32, 5000u32, 1u8, located, 1u8].to_vec();
    }

    e.call(
        0x00e2_7ea0,
        &args![triangulator, out, 0x7fffu32, 5000u32, 1u8, located, 1u8],
    );

    let _marks: u32 = triangulator_triangles(&e, triangulator)
        .iter()
        .map(|t| (e.mem.u16(*t + 0x20) & 7).count_ones())
        .sum();

    e.mem.set_u32(located, 9);
    args![triangulator, out, 0u32, 0u32, 1u8, located, 0u8].to_vec()
}

fn prepare_mesh_fill_holes_00e1f4e0_fills_open_rings_and_closes_what_is_left(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    install_hk_map(e);
    install_vector_math(e);
    install_projection(e);
    install_hull_functions(e, 3);
    let reports = install_reporter(e, 0);
    e.register_double(STRING_BUFFER_APPEND_INT, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    e.register_double(SQUARE_TO_DIRECTION, |e, a| {
        let point = vec_at(e, a[0]);
        put_vec(e, a[1], [point[0], point[1], 1.0, 0.0]);
        Ret::default()
    });
    e.register_double(INERTIA_HULL_BUILD, |_, _| Ret::default());
    e.register_double(CONVEX_HULL_DESTRUCTOR, |_, _| Ret::default());
    e.register_double(HULL_BEST_PLANE, |e, a| {
        put_vec(e, a[1], [0.0, 0.0, 1.0, 0.0]);
        Ret::default()
    });
    e.mem.set_f64(0x0101_5a40, 7.0);
    e.mem.set_u32(0x0104_da48, 0x4120_0000);

    let (mesh, vertices, triangles) = tetrahedron_without_base(e);
    let config = e.mem.alloc(0xc);
    e.mem.set_u32(config + 4, 1);
    e.mem.set_u8(mesh + 0x101, 1);
    if stage == 0 {
        return args![mesh, config].to_vec();
    }

    e.call(0x00e1_f4e0, &args![mesh, config]);
    let list = triangle_list(&e, mesh);

    assert_links_symmetric(&e, &list);
    e.call(0x00e1_2920, &args![mesh]);
    let added = list
        .iter()
        .copied()
        .find(|triangle| !triangles.contains(triangle))
        .unwrap();
    let mut corners = corners_of(&e, added);
    corners.sort_unstable();
    let mut expected = vec![vertices[0], vertices[1], vertices[2]];
    expected.sort_unstable();

    {
        let reports = reports.borrow();
        let _lines: Vec<u32> = reports.iter().map(|report| report[5]).collect();
    }
    let _numbers: Vec<u32> = calls(&e, STRING_BUFFER_APPEND_INT)
        .iter()
        .map(|call| call[1])
        .collect();

    let _texts: Vec<u32> = calls(&e, STRING_BUFFER_APPEND)
        .iter()
        .map(|call| call[1])
        .collect();

    let (mesh, vertices, triangles) = tetrahedron_without_base(e);
    e.mem.set_u32(config + 4, 0);
    e.mem.set_u32(config + 8, 1);
    let _ = calls(&e, HULL_BEST_PLANE).len();
    if stage == 1 {
        return args![mesh, config].to_vec();
    }

    e.call(0x00e1_f4e0, &args![mesh, config]);

    let list = triangle_list(&e, mesh);

    assert_links_symmetric(&e, &list);

    let ears: Vec<u32> = list
        .iter()
        .copied()
        .filter(|triangle| !triangles.contains(triangle))
        .collect();

    let mut closing = vec![];
    let mut flat = vec![];
    for ear in &ears {
        let mut corners = corners_of(&e, *ear);
        corners.sort_unstable();
        corners.dedup();
        if corners.len() == 3 {
            closing.push(*ear);
        } else {
            flat.push(*ear);
        }
    }

    let mut corners = corners_of(&e, closing[0]);
    corners.sort_unstable();
    let mut expected = vec![vertices[0], vertices[1], vertices[2]];
    expected.sort_unstable();

    for _triangle in &triangles {
        for _edge in 0..3u32 {}
    }
    let _ = |triangle: u32| {
        (0..3u32)
            .filter(|edge| e.mem.u32(triangle + 0x14 + 4 * edge) == 0)
            .count()
    };

    let _numbers: Vec<u32> = calls(&e, STRING_BUFFER_APPEND_INT)
        .iter()
        .skip(4)
        .map(|call| call[1])
        .collect();

    let (mesh, _, _) = tetrahedron_without_base(e);
    e.mem.set_u32(config + 8, 0);
    args![mesh, config].to_vec()
}

fn prepare_mesh_append_from_geometry_00e1ce10_welds_vertices_and_links_the_triangles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    install_vector_math(e);
    install_welding_tree(e);
    let _ = install_reporter(e, 0);
    e.register_double(STRING_BUFFER_APPEND_INT, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x10c, 0.001);

    let geometry = geometry_of(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
            [1.0, 1.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
        ],
        &[[0, 1, 2, 7], [4, 3, 2, 8], [0, 0, 2, 9]],
    );
    let transform = e.mem.alloc(0x40);
    if stage == 0 {
        return args![mesh, geometry, transform, 3u32].to_vec();
    }

    e.call(0x00e1_ce10, &args![mesh, geometry, transform, 3u32]);

    let list = triangle_list(&e, mesh);
    let (second, first) = (list[0], list[1]);

    assert_links_symmetric(&e, &[first, second]);

    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x10c, 0.001);
    e.mem.set_f32(mesh + 0x108, 0.5);
    let geometry = geometry_of(
        e,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [2.0, 0.0, 0.0, 1.0],
        ],
        &[[0, 1, 2, 0]],
    );
    args![mesh, geometry, transform, 0u32].to_vec()
}

fn prepare_the_symmetric_eigen_solver_finds_the_axes(e: &mut Engine, stage: u32) -> Vec<u32> {
    numeric_engine(e);
    let record = e.mem.alloc(4);
    let original = [
        [4.0f32, 1.0, 2.0, 0.0],
        [1.0, 3.0, 0.0, 0.0],
        [2.0, 0.0, 1.0, 0.0],
    ];
    let matrix = geometry_rows_at(e, &original);
    if stage == 0 {
        return args![record, matrix, 30i32].to_vec();
    }

    e.call(0x00d5_a6e0, &args![record, matrix, 30i32]);

    let axes = [0, 1, 2].map(|k| load_vec4(&e, matrix + 0x10 * k));
    assert_eigenvectors(&axes, &original);

    let matrix = geometry_rows_at(e, &original);
    e.mem.set_u8(record, 7);
    if stage == 1 {
        return args![record, matrix, 0i32].to_vec();
    }

    e.call(0x00d5_a6e0, &args![record, matrix, 0i32]);

    let diagonal = geometry_rows_at(
        e,
        &[
            [3.0, 0.0, 0.0, 0.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ],
    );
    e.mem.set_u8(record, 0);
    args![record, diagonal, 30i32].to_vec()
}

fn prepare_solve_symmetric_eigenvectors_answers_its_result_pointer(e: &mut Engine) -> Vec<u32> {
    numeric_engine(e);
    let record = e.mem.alloc(4);
    let original = [
        [4.0f32, 1.0, 2.0, 0.0],
        [1.0, 3.0, 0.0, 0.0],
        [2.0, 0.0, 1.0, 0.0],
    ];
    let matrix = geometry_rows_at(e, &original);
    args![record, matrix, 30i32].to_vec()
}

fn prepare_triangulator_insert_edge_00e26010_flips_through_many_triangles(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_reporter(e, 0);
    let triangulator = new_triangulator(e);
    let (from, to) = ((2000u32, 10000u32), (28000u32, 10000u32));
    for (x, y) in [
        from,
        (6000, 13000),
        (10000, 7000),
        (14000, 13000),
        (18000, 7000),
        (22000, 13000),
        (26000, 7000),
        to,
    ] {
        insert_grid_point(e, triangulator, x, y, 1, 0);
    }
    let _ = triangulator_triangles(&e, triangulator).len();
    let out = e.mem.alloc(0xc);
    args![triangulator, out, from.0, from.1, to.0, to.1, 1u8, 0u32].to_vec()
}

fn prepare_mesh_cut_and_cap_00e1de00_cuts_a_closed_mesh_and_closes_both_halves(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_hk_map(e);
    install_projection(e);
    install_rotated_dir(e);
    e.mem.set_f32(0x0104_da4c, 1.0e-7);
    e.mem.set_f32(0x0101_7718, 3.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    install_reporter(e, 0);
    let mesh = clockwise_octahedron(e);
    let plane = e.mem.alloc(0x10);
    put_vec(e, plane, [0.0, 0.0, 1.0, 0.0]);
    let out = e.mem.alloc(4);
    e.mem.set_u32(out, 0xdead);
    if stage == 0 {
        return args![mesh, out, plane].to_vec();
    }

    let _ = e.call(0x00e1_de00, &args![mesh, out, plane]).u32();

    let list = triangle_list(&e, mesh);

    assert_links_symmetric(&e, &list);
    e.call(0x00e1_2920, &args![mesh]);

    for side in [0u32, 1] {
        let of_side: Vec<u32> = list
            .iter()
            .copied()
            .filter(|t| e.mem.u32(t + 0x30) == side)
            .collect();

        let flat: Vec<u32> = of_side
            .iter()
            .copied()
            .filter(|t| {
                corners_of(&e, *t)
                    .iter()
                    .all(|vertex| e.mem.f32(vertex + 0x18) == 0.0)
            })
            .collect();

        for triangle in flat {
            let _ = vec_at(&e, triangle + 0x20);
        }
    }

    for triangle in &list {
        let _ = e.mem.u32(triangle + 0x30);
        for vertex in corners_of(&e, *triangle) {
            let _ = e.mem.f32(vertex + 0x18);
        }
    }

    let mesh = clockwise_octahedron(e);
    put_vec(e, plane, [0.0, 0.0, 1.0, -5.0]);
    args![mesh, out, plane].to_vec()
}

#[test]
fn mesh_expand_transformed_box() {
    Diff::new(entry!(
        0x00d5_5600,
        mesh_geometry::expand_transformed_box(u32, u32, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_expand_transformed_box_grows_the_box_by_the_moved_product(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_shift_inertia_to_com() {
    Diff::new(entry!(
        0x00ce_be80,
        mesh_geometry::hkp_inertia_tensor_computer_shift_inertia_to_com(Ptr, f32, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_shifting_to_the_centre_of_mass_subtracts_the_parallel_axis_terms_00cebe80(e)
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties_checked() {
    Diff::new(entry!(0x00ce_d8e0, mesh_geometry::hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties_checked(Ptr, f32, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00ce_baf0, 0x00ce_c000, 0x00ce_c3d0, 0x00ce_c6b0, 0x00ce_c7f0, 0x00ce_d390])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_checked_geometry_function_refuses_what_has_no_volume_00ced8e0(e, 0),
1=>prepare_the_checked_geometry_function_refuses_what_has_no_volume_00ced8e0(e, 1),
2=>prepare_the_checked_geometry_function_refuses_what_has_no_volume_00ced8e0(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties() {
    Diff::new(entry!(
        0x00ce_d6b0,
        mesh_geometry::hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties(
            Ptr, f32, Ptr
        )
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00ce_baf0,
        0x00ce_c000,
        0x00ce_c3d0,
        0x00ce_c6b0,
        0x00ce_c7f0,
        0x00ce_d390,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_geometry_of_a_cube_has_the_inertia_of_a_cube_00ced6b0(e, 0),
        1 => prepare_the_geometry_of_a_cube_has_the_inertia_of_a_cube_00ced6b0(e, 1),
        2 => prepare_the_geometry_of_a_cube_has_the_inertia_of_a_cube_00ced6b0(e, 2),
        3 => prepare_the_geometry_of_a_cube_has_the_inertia_of_a_cube_00ced6b0(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_compare_floats() {
    Diff::new(entry!(0x00d5_ad60, mesh_geometry::compare_floats(u32, u32, f32) -> bool))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_float_comparisons_are_strict_and_nan_fails(e, 0),
            1 => prepare_the_float_comparisons_are_strict_and_nan_fails(e, 1),
            2 => prepare_the_float_comparisons_are_strict_and_nan_fails(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_classify_transform() {
    Diff::new(entry!(0x00d5_6470, mesh_geometry::classify_transform(Ptr, u32) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_classify_transform_sets_the_transform_kind_from_translation_and_angle(e, 0)
            }
            1 => {
                prepare_classify_transform_sets_the_transform_kind_from_translation_and_angle(e, 1)
            }
            2 => {
                prepare_classify_transform_sets_the_transform_kind_from_translation_and_angle(e, 2)
            }
            3 => {
                prepare_classify_transform_sets_the_transform_kind_from_translation_and_angle(e, 3)
            }
            4 => {
                prepare_classify_transform_sets_the_transform_kind_from_translation_and_angle(e, 4)
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_two_point_sphere() {
    Diff::new(entry!(
        0x00d5_bb10,
        mesh_geometry::two_point_sphere(u32, u32, u32, f32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_two_point_sphere_adds_the_margin_to_half_the_distance(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_append_default_subpart() {
    Diff::new(entry!(0x00d5_6880, mesh_geometry::append_default_subpart(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_append_default_subpart_appends_a_default_convex_subpart(e, 0),
            1 => prepare_append_default_subpart_appends_a_default_convex_subpart(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_translate_convex_subpart() {
    Diff::new(
        entry!(0x00d5_6500, mesh_geometry::translate_convex_subpart(Ptr, u32, i32, u32) -> Ptr),
    )
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_translate_convex_subpart_builds_a_translated_convex_subpart(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_build_welding_offsets() {
    Diff::new(entry!(
        0x00d5_6070,
        mesh_geometry::build_welding_offsets(Ptr, u32, u16)
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_build_welding_offsets_builds_the_welding_offsets_then_stores_the_info(e, 0),
        1 => prepare_build_welding_offsets_builds_the_welding_offsets_then_stores_the_info(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_get_num_child_shapes_in_triangles_subpart() {
    Diff::new(entry!(0x00d5_6160, mesh_geometry::get_num_child_shapes_in_triangles_subpart(Ptr, u32, u32) -> i32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00d5_5ce0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_get_num_child_shapes_in_triangles_subpart_skips_degenerate_children(e))
       .run().assert_same();
}

#[test]
fn mesh_clear_welding_data() {
    Diff::new(entry!(0x00d5_6200, mesh_geometry::clear_welding_data(Ptr, u32)))
       .goes_by_address(MESH_CALLS)


       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_clear_welding_data_clears_the_welding_array_for_type_6_and_rebuilds_it_otherwise(e, 0),
1=>prepare_clear_welding_data_clears_the_welding_array_for_type_6_and_rebuilds_it_otherwise(e, 1),
2=>prepare_clear_welding_data_clears_the_welding_array_for_type_6_and_rebuilds_it_otherwise(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_first_child_key() {
    Diff::new(entry!(0x00d5_5b40, mesh_geometry::first_child_key(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_first_key_is_the_first_child_unless_it_is_degenerate(e, 0),
            1 => prepare_first_key_is_the_first_child_unless_it_is_degenerate(e, 1),
            2 => prepare_first_key_is_the_first_child_unless_it_is_degenerate(e, 2),
            3 => prepare_first_key_is_the_first_child_unless_it_is_degenerate(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_hk_geometry_utility_create_convex_geometry_ov2() {
    Diff::new(entry!(
        0x00d5_a630,
        mesh_geometry::hk_geometry_utility_create_convex_geometry_ov2(u32, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_second_form_also_builds_indices_and_fetches_planes(e, 0),
        1 => prepare_the_second_form_also_builds_indices_and_fetches_planes(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_expand_one_triangle_subparts() {
    Diff::new(entry!(0x00d5_62f0, mesh_geometry::expand_one_triangle_subparts(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_expand_one_triangle_subparts_uses_the_embedded_subpart_first(e, 0),
            1 => prepare_expand_one_triangle_subparts_uses_the_embedded_subpart_first(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_box_volume_mass_properties() {
    Diff::new(entry!(0x00ce_baf0, mesh_geometry::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(Ptr, f32, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_box_volume_mass_properties_follow_the_solid_box_formulas_00cebaf0(e, 0),
1=>prepare_box_volume_mass_properties_follow_the_solid_box_formulas_00cebaf0(e, 1),
2=>prepare_box_volume_mass_properties_follow_the_solid_box_formulas_00cebaf0(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_box_child_subpart() {
    Diff::new(entry!(
        0x00d5_58b0,
        mesh_geometry::box_child_subpart(u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_box_child_subpart_boxes_the_children_with_the_subpart_transform(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_test_children() {
    Diff::new(entry!(0x00d5_5a90, mesh_geometry::test_children(Ptr, u32, u32) -> i32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 0),
            1 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 1),
            2 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 2),
            3 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 3),
            4 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 4),
            5 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 5),
            6 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 6),
            7 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 7),
            8 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 8),
            9 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 9),
            10 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 10),
            11 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 11),
            12 => prepare_test_children_checks_each_child_answer_against_the_kind_limit(e, 12),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_shape_volume_mass_properties() {
    Diff::new(entry!(
        0x00cf_0690,
        mesh_geometry::hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(
            Ptr, f32, Ptr
        )
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00ce_ba60,
        0x00ce_baf0,
        0x00ce_bbb0,
        0x00ce_be80,
        0x00ce_bf30,
        0x00ce_bfd0,
        0x00ce_c000,
        0x00ce_c3d0,
        0x00ce_c6b0,
        0x00ce_c7f0,
        0x00ce_d090,
        0x00ce_d390,
        0x00ce_d6b0,
        0x00ce_e290,
        0x00ce_eca0,
        0x00ce_f6d0,
        0x00ce_ff00,
        0x00cf_0820,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_shape_properties_are_scaled_to_the_mass_and_retried_when_empty_00cf0690(
            e, 0,
        ),
        1 => prepare_the_shape_properties_are_scaled_to_the_mass_and_retried_when_empty_00cf0690(
            e, 1,
        ),
        2 => prepare_the_shape_properties_are_scaled_to_the_mass_and_retried_when_empty_00cf0690(
            e, 2,
        ),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_get_child_shape() {
    Diff::new(entry!(0x00d5_5ce0, mesh_geometry::get_child_shape(Ptr, u32, Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_get_child_shape_builds_a_scaled_triangle_from_an_embedded_list_subpart(e),
            1 => prepare_get_child_shape_reads_strips_welding_info_and_wide_indices(e, 0),
            2 => prepare_get_child_shape_reads_strips_welding_info_and_wide_indices(e, 1),
            3 => prepare_get_child_shape_reads_strips_welding_info_and_wide_indices(e, 2),
            4 => prepare_get_child_shape_returns_convex_shapes_plain_or_wrapped(e, 0),
            5 => prepare_get_child_shape_returns_convex_shapes_plain_or_wrapped(e, 1),
            6 => prepare_get_child_shape_returns_convex_shapes_plain_or_wrapped(e, 2),
            7 => prepare_get_child_shape_builds_a_transformed_convex_shape_for_other_kinds(e, 0),
            8 => prepare_get_child_shape_builds_a_transformed_convex_shape_for_other_kinds(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_add_convex_subpart() {
    Diff::new(entry!(0x00d5_6900, mesh_geometry::add_convex_subpart(Ptr, u32) -> i32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00d5_58b0, 0x00d5_6880])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_add_convex_subpart_adds_a_convex_subpart_and_grows_the_box(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_copy_diagonal() {
    Diff::new(entry!(
        0x00ce_e1c0,
        mesh_geometry::copy_diagonal(Ptr, i32, Ptr, f32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00ce_dec0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_entries_are_copied_onto_the_router_stack_for_the_walk_00cee1c0(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_three_point_sphere() {
    Diff::new(entry!(
        0x00d5_bb80,
        mesh_geometry::three_point_sphere(u32, u32, u32, u32, f32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_circumscribed_sphere_of_a_right_triangle(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_internal_inertia_tensor_computer_comp_geometry_aabb() {
    Diff::new(entry!(
        0x00ce_c7f0,
        mesh_geometry::internal_inertia_tensor_computer_comp_geometry_aabb(Ptr, i32, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_bounding_box_takes_the_minimum_and_maximum_of_every_lane_00cec7f0(e, 0),
        1 => prepare_the_bounding_box_takes_the_minimum_and_maximum_of_every_lane_00cec7f0(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hk_geometry_utility_create_geometry_from_plane_equations() {
    Diff::new(entry!(
        0x00d5_c110,
        mesh_geometry::hk_geometry_utility_create_geometry_from_plane_equations(u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00d5_a5e0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_geometry_from_planes_builds_from_the_vertices_or_clears_the_counts(e, 0),
        1 => prepare_the_geometry_from_planes_builds_from_the_vertices_or_clears_the_counts(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_orthonormalize_rows() {
    Diff::new(entry!(
        0x00d5_b440,
        mesh_geometry::orthonormalize_rows(u32, u32, u32, f32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_moved_rows_are_made_orthonormal_again(e, 0),
        1 => prepare_the_moved_rows_are_made_orthonormal_again(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_solve_basis() {
    Diff::new(entry!(0x00d5_ac50, mesh_geometry::solve_basis(u32, u32, u32, u32, u32) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00d5_a6e0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_axes_are_the_solved_rows_made_right_handed(e, 0),
            1 => prepare_the_axes_are_the_solved_rows_made_right_handed(e, 1),
            2 => prepare_the_axes_are_the_solved_rows_made_right_handed(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_get_mesh_material() {
    Diff::new(entry!(
        0x00d5_5530,
        mesh_geometry::get_mesh_material(Ptr<HkpExtendedMeshShape>, u32) -> u32
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_mesh_material_reads_the_subpart_material_table(e, 0),
        1 => prepare_get_mesh_material_reads_the_subpart_material_table(e, 1),
        2 => prepare_get_mesh_material_reads_the_subpart_material_table(e, 2),
        3 => prepare_get_mesh_material_picks_the_subpart_by_the_key(e, 0),
        4 => prepare_get_mesh_material_picks_the_subpart_by_the_key(e, 1),
        5 => prepare_get_mesh_material_picks_the_subpart_by_the_key(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_internal_inertia_tensor_computer_compute_inertial_tensor_internal() {
    Diff::new(entry!(
        0x00ce_c6b0,
        mesh_geometry::internal_inertia_tensor_computer_compute_inertial_tensor_internal(
            Ptr, f32, f32, Ptr, Ptr
        )
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_inertial_tensor_of_a_cube_comes_out_as_mass_over_six_00cec6b0(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_box_triangle_subpart() {
    Diff::new(entry!(
        0x00d5_5680,
        mesh_geometry::box_triangle_subpart(u32, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_box_triangle_subpart_boxes_the_triangles_of_every_index_width(e, 0),
        1 => prepare_box_triangle_subpart_boxes_the_triangles_of_every_index_width(e, 1),
        2 => prepare_box_triangle_subpart_boxes_the_triangles_of_every_index_width(e, 2),
        3 => prepare_box_triangle_subpart_boxes_the_triangles_of_every_index_width(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_add_triangles_subpart() {
    Diff::new(entry!(
        0x00d5_63a0,
        mesh_geometry::add_triangles_subpart(Ptr, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00d5_5680, 0x00d5_5ce0, 0x00d5_6160, 0x00d5_62f0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_add_triangles_subpart_copies_the_subpart_and_grows_the_box(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_apply_parallel_axis_shift() {
    Diff::new(entry!(
        0x00ce_bf30,
        mesh_geometry::apply_parallel_axis_shift(Ptr, f32, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_opposite_shift_adds_the_parallel_axis_terms_00cebf30(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_hk_geometry_utility_create_min_bounding_sphere() {
    Diff::new(entry!(0x00d5_c060, mesh_geometry::hk_geometry_utility_create_min_bounding_sphere(u32, u32, f32) -> u32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00d5_bb10, 0x00d5_bb80, 0x00d5_bce0, 0x00d5_beb0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_the_minimum_bounding_sphere_copies_the_strided_points(e))
       .run().assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_box_surface_mass_properties() {
    Diff::new(entry!(0x00ce_ce50, mesh_geometry::hkp_inertia_tensor_computer_compute_box_surface_mass_properties(Ptr, f32, f32, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00ce_baf0, 0x00ce_bfd0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_hollow_box_is_the_outer_box_less_the_inner_one_00cece50(e, 0),
1=>prepare_a_hollow_box_is_the_outer_box_less_the_inner_one_00cece50(e, 1),
2=>prepare_a_hollow_box_is_the_outer_box_less_the_inner_one_00cece50(e, 2),
3=>prepare_a_hollow_box_is_the_outer_box_less_the_inner_one_00cece50(e, 3),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_optimize_box_basis() {
    Diff::new(
        entry!(0x00d5_b990, mesh_geometry::optimize_box_basis(u32, u32, u32, u32, u32, i32) -> f32),
    )
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00d5_b0c0, 0x00d5_b2a0, 0x00d5_b440, 0x00d5_b640])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_optimiser_turns_the_rows_to_the_points(e, 0),
        1 => prepare_the_optimiser_turns_the_rows_to_the_points(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_longest_bounds_axes() {
    Diff::new(entry!(
        0x00ce_dae0,
        mesh_geometry::longest_bounds_axes(Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_two_longest_axes_of_the_bounds_are_picked_00cedae0(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties() {
    Diff::new(entry!(0x00ce_f6d0, mesh_geometry::hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties(Ptr, Ptr, f32, f32, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00ce_bf30, 0x00ce_d090])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_cylinder_has_the_tensor_of_a_solid_cylinder_00cef6d0(e, 0),
1=>prepare_a_cylinder_has_the_tensor_of_a_solid_cylinder_00cef6d0(e, 1),
2=>prepare_a_cylinder_has_the_tensor_of_a_solid_cylinder_00cef6d0(e, 2),
3=>prepare_a_cylinder_has_the_tensor_of_a_solid_cylinder_00cef6d0(e, 3),
4=>prepare_a_cylinder_has_the_tensor_of_a_solid_cylinder_00cef6d0(e, 4),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_recalc_aabb_extents() {
    Diff::new(entry!(0x00d5_5950, mesh_geometry::recalc_aabb_extents(Ptr)))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00d5_5680, 0x00d5_58b0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_recalc_aabb_extents_boxes_triangle_and_convex_subparts(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_next_child_key() {
    Diff::new(entry!(0x00d5_5bd0, mesh_geometry::next_child_key(Ptr, u32) -> u32))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_next_key_walks_children_subparts_then_convex_shapes(e, 0),
            1 => prepare_next_key_walks_children_subparts_then_convex_shapes(e, 1),
            2 => prepare_next_key_walks_children_subparts_then_convex_shapes(e, 2),
            3 => prepare_next_key_walks_children_subparts_then_convex_shapes(e, 3),
            4 => prepare_next_key_walks_children_subparts_then_convex_shapes(e, 4),
            5 => prepare_next_key_walks_children_subparts_then_convex_shapes(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_enclose_points() {
    Diff::new(entry!(0x00d5_beb0, mesh_geometry::enclose_points(u32, u32, u32, u32, f32) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00d5_bb10, 0x00d5_bb80, 0x00d5_bce0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_recursive_sphere_holds_every_point(e, 0),
            1 => prepare_the_recursive_sphere_holds_every_point(e, 1),
            2 => prepare_the_recursive_sphere_holds_every_point(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_box_in_basis() {
    Diff::new(entry!(
        0x00d5_ae60,
        mesh_geometry::box_in_basis(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_box_in_the_basis_takes_three_points_per_run(e, 0),
        1 => prepare_the_box_in_the_basis_takes_three_points_per_run(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_four_point_sphere() {
    Diff::new(entry!(
        0x00d5_bce0,
        mesh_geometry::four_point_sphere(u32, u32, u32, u32, u32, f32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_four_point_sphere_is_the_circumsphere(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_volume_gradient() {
    Diff::new(entry!(
        0x00d5_b2a0,
        mesh_geometry::volume_gradient(u32, u32, u32, u32, f32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00d5_b0c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_the_gradient_of_the_volume_is_negated_and_limited_to_one(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_combine_mass_properties() {
    Diff::new(entry!(0x00ce_d090, mesh_geometry::hkp_inertia_tensor_computer_combine_mass_properties(Ptr, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00ce_bf30])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_two_spheres_are_combined_with_the_parallel_axis_shift_00ced090(e, 0),
1=>prepare_two_spheres_are_combined_with_the_parallel_axis_shift_00ced090(e, 1),
2=>prepare_two_spheres_are_combined_with_the_parallel_axis_shift_00ced090(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_convex_hull_mass_properties() {
    Diff::new(entry!(0x00ce_bbb0, mesh_geometry::hkp_inertia_tensor_computer_compute_convex_hull_mass_properties(Ptr, f32, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_convex_hull_properties_come_from_the_hull_builder_and_the_margin_loop_00cebbb0(e, 0),
1=>prepare_convex_hull_properties_come_from_the_hull_builder_and_the_margin_loop_00cebbb0(e, 1),
2=>prepare_convex_hull_properties_come_from_the_hull_builder_and_the_margin_loop_00cebbb0(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_internal_inertia_tensor_computer_comp_face_integrals() {
    Diff::new(entry!(
        0x00ce_c3d0,
        mesh_geometry::internal_inertia_tensor_computer_comp_face_integrals(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00ce_c000])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_face_integrals_of_a_slanted_triangle_match_the_surface_integrals_00cec3d0(e)
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_diagonalize_symmetric_matrix() {
    Diff::new(entry!(
        0x00ce_c880,
        mesh_geometry::diagonalize_symmetric_matrix(Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_a_symmetric_matrix_is_diagonalised_and_its_axes_are_orthonormal_00cec880(e)
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_point_mass_inertia() {
    Diff::new(
        entry!(0x00ce_dcb0, mesh_geometry::point_mass_inertia(Ptr, i32, i32, f32, Ptr) -> u32),
    )
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_point_masses_give_the_summed_squares_about_their_mean_00cedcb0(e, 0),
        1 => prepare_point_masses_give_the_summed_squares_about_their_mean_00cedcb0(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_internal_inertia_tensor_computer_comp_volume_integrals() {
    Diff::new(entry!(
        0x00ce_d390,
        mesh_geometry::internal_inertia_tensor_computer_comp_volume_integrals(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00ce_c000, 0x00ce_c3d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_volume_integrals_of_the_unit_cube_match_the_closed_forms_00ced390(e, 0),
        1 => prepare_the_volume_integrals_of_the_unit_cube_match_the_closed_forms_00ced390(e, 1),
        2 => prepare_the_volume_integrals_of_the_unit_cube_match_the_closed_forms_00ced390(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_internal_inertia_tensor_computer_comp_projection_integrals() {
    Diff::new(entry!(
        0x00ce_c000,
        mesh_geometry::internal_inertia_tensor_computer_comp_projection_integrals(Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_projection_integrals_of_a_right_triangle_match_the_closed_forms_00cec000(e, 0),
        1 => prepare_projection_integrals_of_a_right_triangle_match_the_closed_forms_00cec000(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hkp_extended_mesh_shape_construct_ov2() {
    Diff::new(
        entry!(0x00d5_6ab0, mesh_geometry::hkp_extended_mesh_shape_construct_ov2(Ptr, u32) -> Ptr),
    )
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00d5_5680, 0x00d5_58b0, 0x00d5_5950])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hkp_extended_mesh_shape_construct_ov2_copies_the_source_data(e, 0),
        1 => prepare_hkp_extended_mesh_shape_construct_ov2_copies_the_source_data(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_raise_inertia_diagonal() {
    Diff::new(entry!(0x00ce_dec0, mesh_geometry::raise_inertia_diagonal(Ptr, Ptr, f32) -> f32))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_inertia_is_raised_to_the_largest_of_the_linked_nodes_00cedec0(e, 0),
            1 => prepare_inertia_is_raised_to_the_largest_of_the_linked_nodes_00cedec0(e, 1),
            2 => prepare_inertia_is_raised_to_the_largest_of_the_linked_nodes_00cedec0(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_plate_mass() {
    Diff::new(entry!(0x00ce_fb90, mesh_geometry::plate_mass(Ptr, f32, u8, f32, Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00ce_baf0,
            0x00ce_be80,
            0x00ce_bf30,
            0x00ce_c000,
            0x00ce_c3d0,
            0x00ce_c6b0,
            0x00ce_c7f0,
            0x00ce_d390,
            0x00ce_d6b0,
            0x00ce_e290,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_faces_of_a_plate_share_the_mass_by_area_00cefb90(e, 0),
            1 => prepare_the_faces_of_a_plate_share_the_mass_by_area_00cefb90(e, 1),
            2 => prepare_the_faces_of_a_plate_share_the_mass_by_area_00cefb90(e, 2),
            3 => prepare_the_faces_of_a_plate_share_the_mass_by_area_00cefb90(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties() {
    Diff::new(entry!(0x00ce_eca0, mesh_geometry::hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties(Ptr, Ptr, f32, f32, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00ce_ba60, 0x00ce_be80, 0x00ce_bf30, 0x00ce_d090])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_capsule_is_a_cylinder_and_two_hemispheres_00ceeca0(e, 0),
1=>prepare_a_capsule_is_a_cylinder_and_two_hemispheres_00ceeca0(e, 1),
2=>prepare_a_capsule_is_a_cylinder_and_two_hemispheres_00ceeca0(e, 2),
3=>prepare_a_capsule_is_a_cylinder_and_two_hemispheres_00ceeca0(e, 3),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_minimize_along_line() {
    Diff::new(entry!(0x00d5_b640, mesh_geometry::minimize_along_line(u32, u32, u32, u32, f32, u32, i32) -> f32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00d5_b0c0, 0x00d5_b440])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_line_search_finds_the_lowest_volume_along_the_rows_delta(e, 0),
1=>prepare_the_line_search_finds_the_lowest_volume_along_the_rows_delta(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_fit_grid() {
    Diff::new(entry!(
        0x00e2_7850,
        mesh_geometry::fit_grid(Ptr, Ptr, Ptr, u8, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_75d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fit_grid_fits_the_points_into_the_grid(e, 0),
        1 => prepare_fit_grid_fits_the_points_into_the_grid(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_group_regions() {
    Diff::new(entry!(0x00e1_3b00, mesh_geometry::group_regions(Ptr, f32, f32, u8) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e1_2890])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_group_regions_groups_triangles_into_regions_of_similar_planes(e, 0),
            1 => prepare_group_regions_groups_triangles_into_regions_of_similar_planes(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_segregate_vertices_based_on_part_id() {
    Diff::new(
        entry!(0x00e1_8b70, mesh_geometry::mesh_segregate_vertices_based_on_part_id(Ptr) -> u32),
    )
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_1960, 0x00e2_3530])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_mesh_segregate_vertices_based_on_part_id_00e18b70_gives_each_part_its_own_vertices(
            e,
        )
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_fix_bindings() {
    Diff::new(entry!(0x00e1_4d10, mesh_geometry::mesh_fix_bindings(Ptr)))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_mesh_fix_bindings_00e14d10_joins_matching_open_edges_and_reports_them(e, 0)
            }
            1 => {
                prepare_mesh_fix_bindings_00e14d10_joins_matching_open_edges_and_reports_them(e, 1)
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_join_boundary_loops() {
    Diff::new(entry!(0x00e1_7b00, mesh_geometry::join_boundary_loops(Ptr, Ptr, u32) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e1_53f0, 0x00e2_2640, 0x00e2_29f0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_join_boundary_loops_joins_the_open_edges_into_loops_with_the_largest_first(
                    e, 0,
                )
            }
            1 => {
                prepare_join_boundary_loops_joins_the_open_edges_into_loops_with_the_largest_first(
                    e, 1,
                )
            }
            2 => {
                prepare_join_boundary_loops_joins_the_open_edges_into_loops_with_the_largest_first(
                    e, 2,
                )
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_fix_t_junctions() {
    Diff::new(entry!(
        0x00e1_ab00,
        mesh_geometry::mesh_fix_t_junctions(Ptr, f32, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00e1_1910,
        0x00e1_4d10,
        0x00e1_5e50,
        0x00e1_8ed0,
        0x00e2_41a0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mesh_fix_t_junctions_00e1ab00_splits_an_open_edge_at_a_vertex_on_it(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_locate() {
    Diff::new(entry!(
        0x00e1_3210,
        mesh_geometry::mesh_locate(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_2ca0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_locate_00e13210_describes_the_feature_nearest_to_a_point(e, 0),
        1 => prepare_mesh_locate_00e13210_describes_the_feature_nearest_to_a_point(e, 1),
        2 => prepare_mesh_locate_00e13210_describes_the_feature_nearest_to_a_point(e, 2),
        3 => prepare_mesh_locate_00e13210_describes_the_feature_nearest_to_a_point(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hk_geometry_utility_calc_obb() {
    Diff::new(entry!(
        0x00d5_d270,
        mesh_geometry::hk_geometry_utility_calc_obb(u32, u32, u32, i32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00d5_a5e0,
        0x00d5_a6e0,
        0x00d5_ac50,
        0x00d5_ad60,
        0x00d5_ad90,
        0x00d5_ae60,
        0x00d5_b0c0,
        0x00d5_b2a0,
        0x00d5_b440,
        0x00d5_b640,
        0x00d5_b990,
        0x00d5_bb10,
        0x00d5_bb80,
        0x00d5_bce0,
        0x00d5_beb0,
        0x00d5_c060,
        0x00d5_c1a0,
        0x00d5_c6d0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_obb_of_a_box_hull_is_the_box(e),
        1 => prepare_the_obb_of_other_hulls_is_the_smaller_of_the_two_bases(e, 0),
        2 => prepare_the_obb_of_other_hulls_is_the_smaller_of_the_two_bases(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_split_edge() {
    Diff::new(entry!(
        0x00e1_8ed0,
        mesh_geometry::mesh_split_edge(Ptr, Ptr, u32, u32, u32, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_1910, 0x00e2_41a0])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_split_edge_00e18ed0_splits_an_edge_with_and_without_a_neighbour(e, 0),
        1 => prepare_mesh_split_edge_00e18ed0_splits_an_edge_with_and_without_a_neighbour(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties() {
    Diff::new(entry!(0x00ce_e290, mesh_geometry::hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(Ptr, Ptr, Ptr, f32, f32, Ptr) -> u32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00ce_baf0, 0x00ce_be80, 0x00ce_c000, 0x00ce_c3d0, 0x00ce_c6b0, 0x00ce_c7f0, 0x00ce_d390, 0x00ce_d6b0])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_triangle_properties_cover_the_flat_the_degenerate_and_the_slab_case_00cee290(e, 0),
1=>prepare_triangle_properties_cover_the_flat_the_degenerate_and_the_slab_case_00cee290(e, 1),
2=>prepare_triangle_properties_cover_the_flat_the_degenerate_and_the_slab_case_00cee290(e, 2),
3=>prepare_triangle_properties_cover_the_flat_the_degenerate_and_the_slab_case_00cee290(e, 3),
4=>prepare_triangle_properties_cover_the_flat_the_degenerate_and_the_slab_case_00cee290(e, 4),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_collapse_flat_edges() {
    Diff::new(entry!(
        0x00e1_7f40,
        mesh_geometry::collapse_flat_edges(Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_1da0, 0x00e1_4a90, 0x00e1_5ab0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collapse_flat_edges_collapses_flat_edges_of_a_closed_mesh(e, 0),
        1 => prepare_collapse_flat_edges_collapses_flat_edges_of_a_closed_mesh(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_compute_recursive_shape_volume_mass_properties() {
    Diff::new(entry!(0x00ce_ff00, mesh_geometry::compute_recursive_shape_volume_mass_properties(Ptr, Ptr, f32, Ptr)))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00ce_ba60, 0x00ce_baf0, 0x00ce_bbb0, 0x00ce_be80, 0x00ce_bf30, 0x00ce_bfd0, 0x00ce_c000, 0x00ce_c3d0, 0x00ce_c6b0, 0x00ce_c7f0, 0x00ce_d090, 0x00ce_d390, 0x00ce_d6b0, 0x00ce_e290, 0x00ce_eca0, 0x00ce_f6d0, 0x00cf_0820])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_a_sphere_adds_its_properties_at_the_transform_and_spheres_accumulate_00ceff00(e, 0),
1=>prepare_a_sphere_adds_its_properties_at_the_transform_and_spheres_accumulate_00ceff00(e, 1),
2=>prepare_a_sphere_adds_its_properties_at_the_transform_and_spheres_accumulate_00ceff00(e, 2),
3=>prepare_a_sphere_adds_its_properties_at_the_transform_and_spheres_accumulate_00ceff00(e, 3),
4=>prepare_a_sphere_adds_its_properties_at_the_transform_and_spheres_accumulate_00ceff00(e, 4),
5=>prepare_a_sphere_adds_its_properties_at_the_transform_and_spheres_accumulate_00ceff00(e, 5),
6=>prepare_wrapper_shapes_recurse_with_the_composed_transform_00ceff00(e, 0),
7=>prepare_wrapper_shapes_recurse_with_the_composed_transform_00ceff00(e, 1),
8=>prepare_wrapper_shapes_recurse_with_the_composed_transform_00ceff00(e, 2),
9=>prepare_wrapper_shapes_recurse_with_the_composed_transform_00ceff00(e, 3),
10=>prepare_an_array_of_spheres_is_added_sphere_by_sphere_00ceff00(e),
11=>prepare_the_children_of_a_container_are_added_in_key_order_00ceff00(e),
12=>prepare_boxes_capsules_and_cylinders_are_built_from_the_shape_record_00ceff00(e, 0),
13=>prepare_boxes_capsules_and_cylinders_are_built_from_the_shape_record_00ceff00(e, 1),
14=>prepare_boxes_capsules_and_cylinders_are_built_from_the_shape_record_00ceff00(e, 2),
15=>prepare_a_triangle_asks_00c98210_for_its_thickness_and_a_hull_gathers_its_vertices_00ceff00(e, 0),
16=>prepare_a_triangle_asks_00c98210_for_its_thickness_and_a_hull_gathers_its_vertices_00ceff00(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_mesh_create_offset() {
    Diff::new(entry!(0x00e1_c940, mesh_geometry::mesh_create_offset(Ptr, f32, i32) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00e1_1a60,
            0x00e1_1d80,
            0x00e1_1e10,
            0x00e1_3750,
            0x00e1_c5e0,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_create_offset_00e1c940_moves_the_clone_along_its_vertex_normals(e, 0),
            1 => prepare_mesh_create_offset_00e1c940_moves_the_clone_along_its_vertex_normals(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_sample_surface() {
    Diff::new(entry!(
        0x00e1_4620,
        mesh_geometry::sample_surface(Ptr, i32, f32, Ptr, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_1530, 0x00e1_2640, 0x00e1_3660])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_sample_surface_samples_the_surface_with_a_subdivision_of_the_bounding_box(e, 0)
        }
        1 => {
            prepare_sample_surface_samples_the_surface_with_a_subdivision_of_the_bounding_box(e, 1)
        }
        2 => {
            prepare_sample_surface_samples_the_surface_with_a_subdivision_of_the_bounding_box(e, 2)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_get_mean_and_covariance() {
    Diff::new(entry!(
        0x00d5_c1a0,
        mesh_geometry::get_mean_and_covariance(u32, i32, u32, u32, u32, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_mean_and_covariance_are_weighted_by_the_triangle_areas(e, 0),
        1 => prepare_the_mean_and_covariance_are_weighted_by_the_triangle_areas(e, 1),
        2 => prepare_the_mean_and_covariance_are_weighted_by_the_triangle_areas(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_filter_sample_edges() {
    Diff::new(entry!(
        0x00e1_75b0,
        mesh_geometry::filter_sample_edges(Ptr, f32, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_20e0, 0x00e1_44d0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_filter_sample_edges_keeps_the_edges_whose_sample_line_hits_nothing(e, 0),
        1 => prepare_filter_sample_edges_keeps_the_edges_whose_sample_line_hits_nothing(e, 1),
        2 => prepare_filter_sample_edges_keeps_the_edges_whose_sample_line_hits_nothing(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_explode_parts() {
    Diff::new(entry!(0x00e1_b820, mesh_geometry::mesh_explode_parts(Ptr, Ptr, u8, u8) -> i32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00e1_1960,
            0x00e1_1da0,
            0x00e1_3750,
            0x00e1_4a90,
            0x00e1_5ab0,
            0x00e1_7f40,
            0x00e1_b750,
            0x00e2_3530,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_explode_parts_00e1b820_makes_one_mesh_per_part(e, 0),
            1 => prepare_mesh_explode_parts_00e1b820_makes_one_mesh_per_part(e, 1),
            2 => prepare_mesh_explode_parts_00e1b820_makes_one_mesh_per_part(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_split_parts() {
    Diff::new(entry!(
        0x00e1_aec0,
        mesh_geometry::mesh_split_parts(Ptr, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_5e50, 0x00e1_91a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_mesh_split_parts_00e1aec0_splits_the_second_part_where_the_first_cuts_it(e)
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_add_degenerate_triangles() {
    Diff::new(entry!(
        0x00e1_95c0,
        mesh_geometry::add_degenerate_triangles(Ptr, f32, f32, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_1910, 0x00e1_3870, 0x00e2_3530])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_add_degenerate_triangles_adds_a_degenerate_triangle_for_each_sharp_edge(e, 0),
        1 => prepare_add_degenerate_triangles_adds_a_degenerate_triangle_for_each_sharp_edge(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_sample_edges() {
    Diff::new(entry!(
        0x00e1_7010,
        mesh_geometry::sample_edges(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_6e50])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sample_edges_samples_the_vertices_and_the_edges_of_the_mesh(e, 0),
        1 => prepare_sample_edges_samples_the_vertices_and_the_edges_of_the_mesh(e, 1),
        2 => prepare_sample_edges_samples_the_vertices_and_the_edges_of_the_mesh(e, 2),
        3 => prepare_sample_edges_samples_the_vertices_and_the_edges_of_the_mesh(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_clip_triangles() {
    Diff::new(
        entry!(0x00e1_9d60, mesh_geometry::mesh_clip_triangles(Ptr, u32, Ptr, u32, f32) -> u8),
    )
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_91a0, 0x00e1_9200])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_clip_triangles_00e19d60_splits_at_the_first_contact(e, 0),
        1 => prepare_mesh_clip_triangles_00e19d60_splits_at_the_first_contact(e, 1),
        2 => prepare_mesh_clip_triangles_00e19d60_splits_at_the_first_contact(e, 2),
        3 => prepare_mesh_clip_triangles_00e19d60_splits_at_the_first_contact(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_get_is_box_geometry() {
    Diff::new(entry!(0x00d5_c6d0, mesh_geometry::get_is_box_geometry(u32, u32, u32, f32) -> bool))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00d5_ad60,
            0x00d5_ad90,
            0x00d5_bb10,
            0x00d5_bb80,
            0x00d5_bce0,
            0x00d5_beb0,
            0x00d5_c060,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_eight_points_on_a_sphere_with_right_angles_are_a_box(e),
            1 => prepare_other_than_eight_points_on_the_sphere_is_not_a_box(e, 0),
            2 => prepare_other_than_eight_points_on_the_sphere_is_not_a_box(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_retriangulate_from_planes() {
    Diff::new(entry!(
        0x00e2_1100,
        mesh_geometry::mesh_retriangulate_from_planes(Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00e1_2230,
        0x00e1_4a90,
        0x00e1_4fe0,
        0x00e1_5e50,
        0x00e2_3530,
        0x00e2_3df0,
        0x00e2_4200,
        0x00e2_4650,
        0x00e2_47c0,
        0x00e2_4850,
        0x00e2_4b70,
        0x00e2_4fa0,
        0x00e2_5570,
        0x00e2_5cd0,
        0x00e2_5fb0,
        0x00e2_6010,
        0x00e2_7ae0,
        0x00e2_7b50,
        0x00e2_7c90,
        0x00e2_7ea0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_retriangulate_from_planes_00e21100_rebuilds_each_part_from_its_boundary(
            e, 0,
        ),
        1 => prepare_mesh_retriangulate_from_planes_00e21100_rebuilds_each_part_from_its_boundary(
            e, 1,
        ),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_split_geometry() {
    Diff::new(entry!(
        0x00e1_60f0,
        mesh_geometry::mesh_split_geometry(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_2970])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_split_geometry_00e160f0_cuts_the_pieces_along_the_candidates(e, 0),
        1 => prepare_mesh_split_geometry_00e160f0_cuts_the_pieces_along_the_candidates(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_cut() {
    Diff::new(entry!(0x00e1_bd30, mesh_geometry::mesh_cut(Ptr, Ptr, Ptr, u8) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00e1_1960,
            0x00e1_1990,
            0x00e1_4a90,
            0x00e1_8b70,
            0x00e2_2f90,
            0x00e2_3530,
            0x00e2_41a0,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_cut_00e1bd30_splits_the_triangles_along_the_plane(e, 0),
            1 => prepare_mesh_cut_00e1bd30_splits_the_triangles_along_the_plane(e, 1),
            2 => prepare_mesh_cut_00e1bd30_splits_the_triangles_along_the_plane(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_triangulator_insert_point() {
    Diff::new(entry!(0x00e2_7ea0, mesh_geometry::triangulator_insert_point(Ptr, Ptr, u32, u32, u8, Ptr, u8) -> Ptr))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00e2_3df0, 0x00e2_47c0, 0x00e2_4850, 0x00e2_5570, 0x00e2_5fb0, 0x00e2_7ae0])

       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_triangulator_insert_point_00e27ea0_respects_marked_edges(e, 0),
1=>prepare_triangulator_insert_point_00e27ea0_respects_marked_edges(e, 1),
2=>prepare_triangulator_insert_point_00e27ea0_respects_marked_edges(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_mesh_fill_holes() {
    Diff::new(entry!(
        0x00e1_f4e0,
        mesh_geometry::mesh_fill_holes(Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00e1_1710,
        0x00e1_24d0,
        0x00e1_3f10,
        0x00e2_3900,
        0x00e2_3bb0,
        0x00e2_3df0,
        0x00e2_41a0,
        0x00e2_4200,
        0x00e2_4650,
        0x00e2_47c0,
        0x00e2_4850,
        0x00e2_48b0,
        0x00e2_4b70,
        0x00e2_4fa0,
        0x00e2_5570,
        0x00e2_5cd0,
        0x00e2_5fb0,
        0x00e2_6010,
        0x00e2_7ae0,
        0x00e2_7b50,
        0x00e2_7c90,
        0x00e2_7ea0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_fill_holes_00e1f4e0_fills_open_rings_and_closes_what_is_left(e, 0),
        1 => prepare_mesh_fill_holes_00e1f4e0_fills_open_rings_and_closes_what_is_left(e, 1),
        2 => prepare_mesh_fill_holes_00e1f4e0_fills_open_rings_and_closes_what_is_left(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_append_from_geometry() {
    Diff::new(entry!(
        0x00e1_ce10,
        mesh_geometry::mesh_append_from_geometry(Ptr, Ptr, Ptr, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_1710, 0x00e1_4a90, 0x00e2_2f90, 0x00e2_3530])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_mesh_append_from_geometry_00e1ce10_welds_vertices_and_links_the_triangles(e, 0)
        }
        1 => {
            prepare_mesh_append_from_geometry_00e1ce10_welds_vertices_and_links_the_triangles(e, 1)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_solve_symmetric_eigenvectors() {
    Diff::new(
        entry!(0x00d5_a6e0, mesh_geometry::solve_symmetric_eigenvectors(u32, u32, i32) -> u32),
    )
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_symmetric_eigen_solver_finds_the_axes(e, 0),
        1 => prepare_the_symmetric_eigen_solver_finds_the_axes(e, 1),
        2 => prepare_the_symmetric_eigen_solver_finds_the_axes(e, 2),
        3 => prepare_solve_symmetric_eigenvectors_answers_its_result_pointer(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_triangulator_insert_edge() {
    Diff::new(entry!(0x00e2_6010, mesh_geometry::triangulator_insert_edge(Ptr, Ptr, i32, i32, i32, i32, u8, u32) -> Ptr))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00e2_4200, 0x00e2_4650, 0x00e2_5570, 0x00e2_5cd0])

       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_triangulator_insert_edge_00e26010_flips_through_many_triangles(e))
       .run().assert_same();
}

#[test]
fn mesh_mesh_cut_and_cap() {
    Diff::new(entry!(0x00e1_de00, mesh_geometry::mesh_cut_and_cap(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00e1_1960,
            0x00e1_1990,
            0x00e1_2920,
            0x00e1_2bc0,
            0x00e1_4a90,
            0x00e1_5ab0,
            0x00e1_8b70,
            0x00e1_bd30,
            0x00e2_2f90,
            0x00e2_3530,
            0x00e2_3df0,
            0x00e2_41a0,
            0x00e2_4200,
            0x00e2_4650,
            0x00e2_47c0,
            0x00e2_4850,
            0x00e2_48b0,
            0x00e2_4aa0,
            0x00e2_4b70,
            0x00e2_5570,
            0x00e2_5cd0,
            0x00e2_5fb0,
            0x00e2_6010,
            0x00e2_7ae0,
            0x00e2_7b50,
            0x00e2_7ea0,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_cut_and_cap_00e1de00_cuts_a_closed_mesh_and_closes_both_halves(e, 0),
            1 => prepare_mesh_cut_and_cap_00e1de00_cuts_a_closed_mesh_and_closes_both_halves(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

pub(crate) fn logging_object(e: &mut Engine, log: &Log, base: u32) -> u32 {
    let vtable = e.mem.alloc(0x40);
    for slot in (0..0x40).step_by(4) {
        log_double(e, log, base + slot, 0);
        e.mem.set_u32(vtable + slot, base + slot);
    }
    let object = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    object
}
pub(crate) fn log_double(e: &mut Engine, log: &Log, address: u32, eax: u32) {
    let log = Rc::clone(log);
    e.register_double(address, move |_, a| {
        log.borrow_mut().push((address, a.to_vec()));
        Ret {
            eax,
            ..Ret::default()
        }
    });
}
pub(crate) fn logged_calls(log: &Log, address: u32) -> Vec<Vec<u32>> {
    log.borrow()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, args)| args.clone())
        .collect()
}
fn edge_mark_owner(e: &Engine, triangle: u32, edge: u32, from: u32, to: u32) -> (u32, u32) {
    if !vertex_not_above(e, from, to) {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
        if link & 0xffff_fffc != 0 {
            return (link & 0xffff_fffc, link & 3);
        }
    }
    (triangle, edge)
}
fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn set_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
    let flags = u32::from(e.mem.u16(triangle + 0x20));
    let bit = 1u32.wrapping_shl(edge);
    e.mem.set_u16(
        triangle + 0x20,
        ((((bit | flags) ^ flags) & 7) ^ flags) as u16,
    );
}

const TRIANGLE_LINK_0: u32 = 0x14;
fn vertex_not_above(e: &Engine, from: u32, to: u32) -> bool {
    let (from_x, to_x) = (e.mem.i32(from + 8), e.mem.i32(to + 8));
    if from_x != to_x {
        return from_x < to_x;
    }
    e.mem.i32(from + 0xc) <= e.mem.i32(to + 0xc)
}
