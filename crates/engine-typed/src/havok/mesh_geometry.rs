//! Geometry construction, mesh queries and mass properties.
use super::animation_tracks::cross;
use super::bv_tree_agent3::{zip_with, zip_with as extended_zip_with};
use super::capsule_triangle_agent::copy_vec as inertia_copy_vec;
use super::height_field_bv_tree::{allocator as memory_allocator, allocator as router_allocator};
use super::ragdoll::inverse_length;
use super::sdk::{add4, load4, mul4, store4, sub4, Lanes as Vec4};
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
layout! {


    pub struct HkpExtendedMeshShape: 0x100 {

        0xb0 m_numBitsForSubpartIndex: u32,

        0xb4 m_trianglesSubpartsData: u32,

        0xb8 m_trianglesSubpartsSize: u32,

        0xc0 m_shapesSubpartsData: u32,

        0xc4 m_shapesSubpartsSize: u32,

        0xcc m_weldingInfoData: u32,

        0xd0 m_weldingInfoSize: u32,

        0xd8 m_weldingType: u8,

        0xdc m_defaultCollisionFilterInfo: u32,

        0xe4 m_radius: u32,
    }
}
#[derive(Debug, Default)]
pub(crate) struct X87 {
    stack: Vec<f64>,
}
impl X87 {
    fn new() -> Self {
        Self::default()
    }
    fn st(&self, i: usize) -> f64 {
        self.stack[self.stack.len() - 1 - i]
    }
    fn set(&mut self, i: usize, value: f64) {
        let at = self.stack.len() - 1 - i;
        self.stack[at] = value;
    }
    fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }
    fn set_st0(&mut self, value: f64) {
        self.set(0, value);
    }
    fn fld(&mut self, value: f64) {
        assert!(self.stack.len() < 8, "x87 stack overflow");
        self.stack.push(value);
    }
    fn fld_f32(&mut self, value: f32) {
        self.fld(float_to_x87(value));
    }
    fn fld_st(&mut self, i: usize) {
        let value = self.st(i);
        self.fld(value);
    }
    fn fld1(&mut self) {
        self.fld(1.0);
    }
    fn fldz(&mut self) {
        self.fld(0.0);
    }
    fn pop(&mut self) {
        self.stack.pop().expect("x87 stack underflow");
    }
    fn fxch(&mut self, i: usize) {
        let top = self.st(0);
        let other = self.st(i);
        self.set(0, other);
        self.set(i, top);
    }
    fn fst_f32(&self) -> f32 {
        x87_to_float(self.st(0))
    }
    fn fstp_f32(&mut self) -> f32 {
        let value = self.fst_f32();
        self.pop();
        value
    }
    fn fstp_st(&mut self, i: usize) {
        let value = self.st(0);
        self.set(i, value);
        self.pop();
    }
    fn chs(&mut self) {
        let value = self.st(0);
        self.set(0, -value);
    }
    fn add(&mut self, dst: usize, src: usize) {
        let value = self.st(dst) + self.st(src);
        self.set(dst, value);
    }
    fn sub(&mut self, dst: usize, src: usize) {
        let value = self.st(dst) - self.st(src);
        self.set(dst, value);
    }
    fn subr(&mut self, dst: usize, src: usize) {
        let value = self.st(src) - self.st(dst);
        self.set(dst, value);
    }
    fn mul(&mut self, dst: usize, src: usize) {
        let value = self.st(dst) * self.st(src);
        self.set(dst, value);
    }
    fn div(&mut self, dst: usize, src: usize) {
        let value = self.st(dst) / self.st(src);
        self.set(dst, value);
    }
    fn divr(&mut self, dst: usize, src: usize) {
        let value = self.st(src) / self.st(dst);
        self.set(dst, value);
    }
    fn addp(&mut self, i: usize) {
        self.add(i, 0);
        self.pop();
    }
    fn subp(&mut self, i: usize) {
        self.sub(i, 0);
        self.pop();
    }
    fn subrp(&mut self, i: usize) {
        self.subr(i, 0);
        self.pop();
    }
    fn mulp(&mut self, i: usize) {
        self.mul(i, 0);
        self.pop();
    }
    fn divp(&mut self, i: usize) {
        self.div(i, 0);
        self.pop();
    }
    fn divrp(&mut self, i: usize) {
        self.divr(i, 0);
        self.pop();
    }
    fn add_m(&mut self, operand: f64) {
        let value = self.st(0) + operand;
        self.set(0, value);
    }
    fn sub_m(&mut self, operand: f64) {
        let value = self.st(0) - operand;
        self.set(0, value);
    }
    fn mul_m(&mut self, operand: f64) {
        let value = self.st(0) * operand;
        self.set(0, value);
    }
    fn div_m(&mut self, operand: f64) {
        let value = self.st(0) / operand;
        self.set(0, value);
    }
    fn fcom(&self, i: usize) -> u8 {
        compare_flags(self.st(0), self.st(i))
    }
    fn fcom_m(&self, operand: f64) -> u8 {
        compare_flags(self.st(0), operand)
    }
    fn abs(&mut self) {
        let value = self.st(0).abs();
        self.set(0, value);
    }
    fn divr_m(&mut self, operand: f64) {
        let value = operand / self.st(0);
        self.set(0, value);
    }
    fn subr_m(&mut self, operand: f64) {
        let value = operand - self.st(0);
        self.set(0, value);
    }
}

struct CollapseState {
    smallest_dot: u32,
    area_before: u32,
    area_after: u32,
}
enum ReportPiece {
    Text(u32),
    Float(u32),
    Int(u32),
}
const AABB_ONES: u32 = 0x010e_c7f0;
const ABS_MASK: u32 = 0x0101_7d10;
const ABS_MASK_UTILITY: u32 = 0x0101_7d10;
const BOX_FACTOR: u32 = 0x010d_1020;
const BOX_LONGEST_AXIS: u32 = 0x00de_9590;
const BOX_START: u32 = 0x0126_7e30;
const BUILD_INDICES_FLOAT: u32 = 0x0106_ea1c;
const CALC_AABB: u32 = 0x00cb_eb70;
const CENTRE: u32 = 0x10;
const CHECK_POINT_INSIDE_TRIANGLE: u32 = 0x00de_a6b0;
const CLIP_SEPARATOR: u32 = 0x0106_3cd8;
const COLLECTOR_VTABLE_AFTER: u32 = 0x010c_d664;
const CONTAINER_GET_NUM_CHILD_SHAPES: u32 = 0x00d1_f1e0;
const CONVEX_HULL_BUILD_INDICES: u32 = 0x00d7_6990;
const CONVEX_HULL_FETCH_PLANES: u32 = 0x00d7_6250;
const CONVEX_HULL_GENERATE_GEOMETRY: u32 = 0x00d7_6410;
const CONVEX_TRANSFORM: u32 = 0x00d5_d7a0;
const CONVEX_TRANSFORM_VTABLE: u32 = 0x010d_0e5c;
const CONVEX_VERTICES_FROM_PLANES: u32 = 0x00dd_6270;
const CORNER_TOLERANCE: u32 = 0x0101_7d00;
const CUT_PRODUCT_LIMIT: u32 = 0x0101_2060;
const CYLINDER_UP: u32 = 0x0126_8390;
const DEGENERACY_TOLERANCE: u32 = 0x011b_2e90;
const DETERMINANT_LIMIT: u32 = 0x0104_da4c;
const EASY_ALLOC: u32 = 0x00c8_5690;
const EASY_FREE: u32 = 0x00c8_56c0;
const EIGHT: u32 = 0x0102_40b0;
const ELEMENT: u32 = 0x90;
const ELEMENT_NEXT: u32 = 0;
const ELEMENT_PREVIOUS: u32 = 4;
const EMPTY_BOX_FILL: u32 = 0x0104_da48;
const ERROR_REPORTER: u32 = 0x0126_8360;
const EXTENDED_ABS_MASK: u32 = 0x0101_7d10;
const EXTENDED_IDENTITY_TRANSFORM: u32 = 0x0126_8370;
const EXTENDED_MESH_CONTAINER_VTABLE: u32 = 0x010d_0ea8;
const EXTENDED_MESH_SHAPE_TYPE: u32 = 0xe;
const EXTENDED_MESH_SHAPE_VTABLE: u32 = 0x010d_0ecc;
const EXTENDED_SIGN_MASK: u32 = 0x010c_44d0;
const FILL_EAR_COUNT: u32 = 0xb8;
const FILL_PLANE: u32 = 0x160;
const FILL_POINTS: u32 = 0x54;
const FILL_RING_COUNT: u32 = 0xc4;
const FILL_VERTEX_LIST: u32 = 0x38;
const FIRST_STEP: u32 = 0x0101_7d00;
const FIVE_AS_DOUBLE: u32 = 0x0102_0998;
const FIVE_D: u32 = 0x0102_0998;
const FLAT_LIMIT: u32 = 0x0107_18c0;
const FOURTH_LANE: u32 = 0x0101_1d78;
const FOUR_D: u32 = 0x0101_db80;
const FOUR_PI_D: u32 = 0x010c_bf50;
const GEOMETRY_SIGN_MASK: u32 = 0x010c_44d0;
const GEOMETRY_X87_SQRT: u32 = 0x00ec_6040;
const GET_DETERMINANT: u32 = 0x00cd_51c0;
const GET_ORIGINAL_VERTICES: u32 = 0x00d5_9200;
const GRADIENT_EPSILON: u32 = 0x0101_41cc;
const GROWTH_AS_DOUBLE: u32 = 0x0102_90f0;
const HALF_AS_DOUBLE: u32 = 0x0101_1588;
const HALF_D: u32 = 0x0101_1588;
const HALF_F32: u32 = 0x0101_6248;
const HALF_FACTORS: u32 = 0x010c_71d0;
const HALF_FLOAT: u32 = 0x0101_6248;
const HALVES: u32 = 0x010c_71d0;
const HK_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const HK_MAP_INSERT: u32 = 0x00cb_1870;
const HK_MAP_RESERVE: u32 = 0x00cb_1fe0;
const HULL_BEST_PLANE: u32 = 0x00d7_6d90;
const HULL_CENTRE: u32 = 0x00d7_5600;
const HULL_EXPAND: u32 = 0x00d7_7be0;
const HULL_POINT_QUERY: u32 = 0x00d7_6100;
const HULL_ROWS: u32 = 0x00d7_5560;
const HULL_SURFACE_AREA: u32 = 0x00d7_5390;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const IDENTITY_ROWS: [Vec4; 3] = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
];
const INERTIA: u32 = 0x20;
const INERTIA_HULL_BUILD: u32 = 0x00d7_7200;
const INERTIA_HULL_VOLUME: u32 = 0x00d7_52e0;
const INERTIA_IDENTITY_TRANSFORM: ([Vec4; 3], Vec4) = (IDENTITY_ROWS, [0.0; 4]);
const INERTIA_SET_TRANSFORMED_POS: u32 = TRANSFORM_POINT;
const INERTIA_THIRD: u32 = 0x0109_9ee0;
const INVALID_TRIANGLES_TEXT: u32 = 0x010e_b0a4;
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
const MATRIX_ADD: u32 = 0x00cd_5140;
const MATRIX_SET_INVERSE: u32 = 0x00de_8c50;
const MATRIX_SET_PRODUCT: u32 = 0x00de_8da0;
const MATRIX_SCALE: u32 = 0x00cd_4c70;
const MATRIX_SET_MUL: u32 = 0x00cd_55b0;
const MATRIX_SUB: u32 = 0x00cd_5180;
const MESH_DIRTY_FLAG: u32 = 0x101;
const MESH_REGION_PLANES: u32 = 0xcc;
const MESH_REGION_SEEDS: u32 = 0xd8;
const MESH_SOURCE_FILE: u32 = 0x010e_aeb4;
const MESH_TRIANGLE_COUNT: u32 = 0x30;
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
const MESH_TRIANGLE_POOL: u32 = 0x20;
const MESH_VERTEX_HEAD: u32 = 0x14;
const MESH_VERTEX_POOL: u32 = 0x08;
const MINIMUM_CROSS_LENGTH: u32 = 0x0103_2980;
const MINIMUM_SIDE: u32 = 0x010c_bf48;
const MINIMUM_VOLUME_D: u32 = 0x010c_bf48;
const MINUS_ONE_AS_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_F32: u32 = 0x0101_2054;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MINUS_THREE_EIGHTHS_D: u32 = 0x010c_bf60;
const NEARLY_ONE_D: u32 = 0x010c_bf70;
const NINE_AS_DOUBLE: u32 = 0x0102_e438;
const NINE_D: u32 = 0x0102_e438;
const NORMALIZED_TOLERANCE: u32 = 0x0101_41cc;
const OFF_DIAGONAL_LIMIT: u32 = 0x0109_59f4;
const ONES: u32 = 0x010e_c7f0;
const ONE_AS_DOUBLE: u32 = 0x0101_2070;
const ONE_D: u32 = 0x0101_2070;
const ONE_FLOAT_UTILITY: u32 = 0x0101_2068;
const PI_D: u32 = 0x0101_ff40;
const POINT_TO_LINE_DISTANCE: u32 = 0x00de_94b0;
const POOL_COUNT: u32 = 0x10;
const POOL_HEAD: u32 = 0x0c;
const PRISM_POLICY_VTABLE: u32 = 0x010e_ae98;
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
const QUERY_NEAREST: u32 = 0x00d1_dbb0;
const QUERY_TREE_COLLISION: u32 = 0x00d1_d5a0;
const QUERY_TREE_COLLISION_POINTERS: u32 = 0x00d1_d890;
const RANDOM_VECTOR: u32 = 0x00d5_d660;
const REFERENCED_OBJECT_ADD: u32 = 0x00c9_0510;
const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
const REMOVING_TEXT: u32 = 0x010e_b098;
const RETRY_PARAMETER: u32 = 0x0101_3ea4;
const ROTATION_FIX: u32 = 0x00cd_4f10;
const SEGMENT_DISTANCE: u32 = 0x00de_a450;
const SHAPES_SUBPART_COPY: u32 = 0x00d4_ad60;
const SIGN_MASK: u32 = 0x010c_44d0;
const SLAB_TRIANGLES: [[u32; 3]; 8] = [
    [0, 2, 4],
    [1, 5, 3],
    [0, 3, 2],
    [0, 1, 3],
    [1, 0, 4],
    [1, 4, 5],
    [2, 5, 4],
    [2, 3, 5],
];
const SMALLEST_FLOAT: u32 = 0x0104_e148;
const SPHERE_EPSILON: u32 = 0x0107_18c0;
const SPHERE_VOLUME_FACTOR: u32 = 0x010c_bf40;
const SPLIT_PARTS_MESSAGE: u32 = 0x010e_b080;
const SPLIT_TOLERANCE: u32 = 0x0107_18c0;
const SQUARE_TO_DIRECTION: u32 = 0x00de_9650;
const START_MAXIMUM: u32 = 0x010d_1010;
const START_MINIMUM: u32 = 0x010d_1014;
const STOP_STEP: u32 = 0x010d_1018;
const STRING_BUFFER_APPEND_FLOAT: u32 = 0x00cc_0320;
const STRING_BUFFER_APPEND_INT: u32 = 0x00cc_0280;
const TENTH_D: u32 = 0x0101_ffa0;
const THIRD_F32: u32 = 0x0106_c2e0;
const THIRD_FLOAT: u32 = 0x0106_c2e0;
const THREE_AS_DOUBLE: u32 = 0x0102_1928;
const THREE_D: u32 = 0x0102_1928;
const THREE_EIGHTHS_D: u32 = 0x010c_bf68;
const THREE_FLOAT: u32 = 0x0101_7718;
const TINY_AREA: u32 = 0x010c_bf78;
const TOLERANCE: u32 = 0x0101_7d00;
const TRANSFORM_POINT: u32 = 0x00c7_f640;
const TREE_BUILD: u32 = 0x00d9_d650;
const TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
const TREE_INSERT: u32 = 0x00d9_d110;
const TREE_VTABLE_AFTER: u32 = 0x010d_40a4;
const TRIANGLES_INTERSECT: u32 = 0x00de_ab10;
const TRIANGLES_SUBPART_COPY: u32 = 0x00d4_abf0;
const TRIANGLE_INDEX: u32 = 0x30;
const TRIANGLE_LINK_0: u32 = 0x14;
const TRIANGLE_PART: u32 = 0x34;
const TRIANGLE_PLANE: u32 = 0x20;
const TRIANGLE_RADIUS: u32 = 0x011b_153c;
const TRIANGLE_THICKNESS: u32 = 0x00c9_8210;
const TRIANGLE_TYPE: u32 = 3;
const TRIANGLE_VERTEX_0: u32 = 0x08;
const TRIANGLE_VERTEX_1: u32 = 0x0c;
const TRIANGLE_VERTEX_2: u32 = 0x10;
const TRIANGLE_VTABLE: u32 = 0x010c_749c;
const TWELVE_AS_DOUBLE: u32 = 0x0103_5710;
const TWELVE_D: u32 = 0x0103_5710;
const TWO_D: u32 = 0x0101_1590;
const VERTEX_POSITION: u32 = 0x10;
const VOLUME: u32 = 0;
const WELDING_POLICY_VTABLE: u32 = 0x010e_ad18;
const ZERO_AS_DOUBLE: u32 = 0x0101_2060;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const ZERO_LANES: u32 = 0x010c_7160;
const ZERO_TRANSLATION: u32 = 0x0126_7e30;
const ZERO_VECTOR: u32 = 0x0126_7e30;

fn accumulate(e: &mut Engine, addr: u32, term: f64) -> f64 {
    let sum = rounded(term + load(e, addr));
    store(e, addr, sum);
    sum
}

fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn add_to_end_vertices(e: &mut Engine, array: u32, amount: u32) {
    let size = e.mem.i32(array + 4);
    for index in 0..size.max(0) as u32 {
        let data = e.mem.u32(array);
        let edge = e.mem.u32(data + 8 * index + 4);
        let triangle = e.mem.u32(data + 8 * index);
        let vertex = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
        let word = e.mem.u32(vertex + 0x44);
        e.mem.set_u32(vertex + 0x44, word.wrapping_add(amount));
    }
}

fn append_child_shapes(e: &mut Engine, this: u32, shapes: u32, count: i32) {
    let array = this + 0x14;
    let allocator = router_allocator(e);
    let old_size = e.mem.i32(array + 4);
    reserve_for(e, allocator, array, old_size.wrapping_add(count), 4);
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
    for _ in 0..count.max(0) {
        if slot != 0 {
            e.mem.set_u32(slot, 0);
        }
        slot = slot.wrapping_add(4);
    }
    let size = e.mem.i32(array + 4);
    e.mem.set_i32(array + 4, size.wrapping_add(count));
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add((old_size as u32).wrapping_mul(4));
    for index in 0..count.max(0) as u32 {
        let shape = e.mem.u32(shapes + 4 * index);
        if shape != 0 {
            e.call(REFERENCED_OBJECT_ADD, &args![shape]);
        }
        let old = e.mem.u32(slot);
        if old != 0 {
            e.call(REFERENCED_OBJECT_RELEASE, &args![old]);
        }
        e.mem.set_u32(slot, shape);
        slot = slot.wrapping_add(4);
    }
}

fn append_edge_bucket(e: &Engine, buckets: u32, first: u32, second: u32) -> u32 {
    let (low, high) = if (first as i32) <= (second as i32) {
        (first, second)
    } else {
        (second, first)
    };
    let mixed = (low.wrapping_mul(0x02b7_43e5) ^ high.wrapping_mul(0x05b2_3451)) as i32;
    let index = ((mixed % 0x0054_e9d7) as u32) % e.mem.u32(buckets + 4);
    e.mem.u32(buckets).wrapping_add(index.wrapping_mul(12))
}

fn apply_edge_flip(e: &mut Engine, triangle: u32, corner: u32) {
    let previous = previous_corner(corner);
    let p = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    let a = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(previous));
    let (first_owner, first_edge) = edge_mark_owner(e, triangle, previous, p, a);
    let first_marked = edge_is_marked(e, first_owner, first_edge);
    if first_marked {
        clear_edge_mark(e, first_owner, first_edge);
    }
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
    let edge = link & 3;
    let neighbour = link & 0xffff_fffc;
    let apex_slot = previous_corner(edge);
    let vertex_o = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    let vertex_q = e
        .mem
        .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * next_corner(apex_slot));
    let (second_owner, second_edge) = edge_mark_owner(e, neighbour, apex_slot, vertex_o, vertex_q);
    let second_marked = edge_is_marked(e, second_owner, second_edge);
    if second_marked {
        clear_edge_mark(e, second_owner, second_edge);
    }

    let new_vertex = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    e.mem
        .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, new_vertex);
    let old_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    e.mem
        .set_u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge, old_vertex);
    let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
    let across_edge = across & 3;
    let across_triangle = across & 0xffff_fffc;
    e.mem.set_u32(
        neighbour + TRIANGLE_LINK_0 + 4 * edge,
        across_triangle.wrapping_add(across_edge),
    );
    if across_triangle != 0 {
        e.mem.set_u32(
            across_triangle + TRIANGLE_LINK_0 + 4 * across_edge,
            edge.wrapping_add(neighbour),
        );
    }
    let around = e.mem.u32(neighbour + TRIANGLE_LINK_0 + 4 * apex_slot);
    let around_edge = around & 3;
    let around_triangle = around & 0xffff_fffc;
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * corner,
        around_triangle.wrapping_add(around_edge),
    );
    if around_triangle != 0 {
        e.mem.set_u32(
            around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
            corner.wrapping_add(triangle),
        );
    }
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * previous,
        neighbour.wrapping_add(apex_slot),
    );
    if neighbour != 0 {
        e.mem.set_u32(
            neighbour + TRIANGLE_LINK_0 + 4 * apex_slot,
            previous.wrapping_add(triangle),
        );
    }
    if first_marked {
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
        let slot = next_corner(link & 3);
        let owner = link & 0xffff_fffc;
        let from = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * slot);
        let to = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(slot));
        let (mark_owner, mark_edge) = edge_mark_owner(e, owner, slot, from, to);
        set_edge_mark(e, mark_owner, mark_edge);
    }
    if second_marked {
        let slot = next_corner(previous);
        let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
        let to = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(slot));
        let (mark_owner, mark_edge) = edge_mark_owner(e, triangle, slot, from, to);
        set_edge_mark(e, mark_owner, mark_edge);
    }
}

fn array_free_storage(e: &mut Engine, allocator: u32, array: u32, element_bytes: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

fn array_next_box_slot(e: &mut Engine, array: u32) -> u32 {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(0x20u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = (size << 5).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}

fn array_push_pair(e: &mut Engine, array: u32, first: u32, second: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(8u32)
            )
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let slot = data.wrapping_add(size.wrapping_mul(8));
    if slot != 0 {
        e.mem.set_u32(slot, first);
        e.mem.set_u32(slot + 4, second);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn array_push_triangle(e: &mut Engine, array: u32, source: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(0x30u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let destination = size
        .wrapping_mul(3)
        .wrapping_shl(4)
        .wrapping_add(e.mem.u32(array));
    if destination != 0 {
        for word in 0..12u32 {
            let value = e.mem.u32(source + 4 * word);
            e.mem.set_u32(destination + 4 * word, value);
        }
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn array_push_vec(e: &mut Engine, array: u32, source: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(0x10u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    copy_vec(e, data + size * 16, source);
    e.mem.set_u32(array + 4, size + 1);
}

fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size + 1);
}

fn array_reserve_for_append(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    count: i32,
    element_size: u32,
) -> i32 {
    let new_size = e.mem.i32(array + 4).wrapping_add(count);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(element_size)
            )
        );
    }
    new_size
}

fn assertion_report(e: &mut Engine, text: u32, hash: u32, file: u32, line: u32, int3_address: u32) {
    e.with_stack(0x20c, |e, frame| {
        let buffer = frame.addr() + 0xc;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(
                e,
                crate::word_as(frame),
                crate::word_as(buffer),
                0x200u32
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(frame),
                crate::word_as(text)
            )
        );
        let reporter = e.mem.u32(ERROR_REPORTER);
        let handled = e
            .vcall(reporter, 0x0c, &args![3u32, hash, buffer, file, line])
            .u32();
        if handled != 0 {
            panic!("INT3 at {int3_address:08x}");
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, crate::word_as(frame))
        );
    });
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

fn call_on_st0(e: &mut Engine, x: &mut X87, address: u32) {
    let argument = x.st(0);
    let answer = e.call(address, &args![argument]).f64();
    x.set_st0(answer);
}

fn clear_edge_buckets(e: &mut Engine, first: u32, count: i32) {
    for index in 0..count.max(0) as u32 {
        let bucket = first + 12 * index;
        let allocator = memory_allocator(e);
        let capacity = e.mem.u32(bucket + 8);
        e.mem.set_u32(bucket + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(bucket);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(20);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(bucket, 0);
        e.mem.set_u32(bucket + 8, 0x8000_0000);
    }
}

fn clear_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
    let flags = e.mem.u16(triangle + 0x20);
    let mask = u16::try_from((!1u32.wrapping_shl(edge) | 0xfff8) & 0xffff).unwrap();
    e.mem.set_u16(triangle + 0x20, flags & mask);
}

fn collapse_step(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    slot: u32,
    target: Vec4,
    planes: (u32, u32),
    state: &mut CollapseState,
) {
    let before = triangle_cross_length(e, triangle);
    state.area_before = x87_store32(x87_add(
        x87_load32(before.to_bits()),
        x87_m32(state.area_before),
    ));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_18e0, crate::havok::operations::hkgpmesh_query_triangle_vertex_0(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(triangle)), crate::word_as(Ptr::<()>::new(planes.0)), crate::word_as(1u8)); words this, Ptr::<()>::new(triangle), Ptr::<()>::new(planes.0), 1u8);
    let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    let saved = load4(e, vertex + VERTEX_POSITION);
    store4(e, vertex + VERTEX_POSITION, target);
    let after = triangle_cross_length(e, triangle);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_18e0, crate::havok::operations::hkgpmesh_query_triangle_vertex_0(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(triangle)), crate::word_as(Ptr::<()>::new(planes.1)), crate::word_as(1u8)); words this, Ptr::<()>::new(triangle), Ptr::<()>::new(planes.1), 1u8);
    store4(e, vertex + VERTEX_POSITION, saved);
    let condition = fcom_ah(
        x87_load32(after.to_bits()),
        x87_load32(e.mem.u32(DETERMINANT_LIMIT)),
    );
    if condition & 0x41 == 0 {
        let first = load4(e, planes.0);
        let second = load4(e, planes.1);
        let dot = sum_of_three(mul4(first, second));
        let compared = fcom_ah(x87_load32(dot.to_bits()), x87_load32(state.smallest_dot));
        if compared & 0x41 != 0 {
            state.smallest_dot = x87_quiet_bits(dot.to_bits());
        }
        state.area_after = x87_store32(x87_add(
            x87_load32(after.to_bits()),
            x87_m32(state.area_after),
        ));
    }
}

fn collect_fan(e: &mut Engine, array: u32, triangle: u32, edge: u32) {
    let mut current = triangle;
    let mut current_edge = edge;
    loop {
        array_push_pair(e, array, current, current_edge);
        let link = e
            .mem
            .u32(current + TRIANGLE_LINK_0 + 4 * previous_corner(current_edge));
        current_edge = link & 3;
        current = link & 0xffff_fffc;
        if current == 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
            let mut slot = next_corner(link & 3);
            let mut other = link & 0xffff_fffc;
            while other != 0 {
                array_push_pair(e, array, other, slot);
                let link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * slot);
                slot = next_corner(link & 3);
                other = link & 0xffff_fffc;
            }
            return;
        }
        if current.wrapping_add(current_edge) == edge.wrapping_add(triangle) {
            return;
        }
    }
}

fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}

fn construct_edge_record(e: &mut Engine, record: u32) {
    e.mem.set_u8(record, 0);
    e.mem.set_u32(record + 4, record + 0x10);
    e.mem.set_u32(record + 8, 0);
    e.mem.set_u32(record + 0xc, 0x8000_0004);
}

fn convex_child(e: &mut Engine, local: u32, child: u32, out: Ptr) -> Ptr {
    let list = e.mem.u32(local + 0x14);
    let shape = e.mem.u32(list.wrapping_add(child.wrapping_mul(4)));
    let kind = e.mem.u32(local + 0x3c) & 0xc0ff_ffff;
    if kind == 0 {
        return Ptr::new(shape);
    }
    if kind == 1 {
        if out.is_null() {
            return Ptr::NULL;
        }
        let radius = x87_quiet(e.mem.f32(shape + 0x10)).to_bits();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_e340,
            crate::havok::methods::hkp_convex_transform_shape_base_ctor(
                e,
                crate::word_as(out),
                0xbu32,
                crate::word_as(radius),
                crate::word_as(shape),
                0u32
            )
        );
        for lane in 0..4 {
            let word = e.mem.u32(local + 0x30 + 4 * lane) & e.mem.u32(LANE_MASK + 4 * lane);
            e.mem.set_u32(out.addr() + 0x20 + 4 * lane, word);
        }
        e.mem.set_u32(out.addr(), CONVEX_TRANSFORM_VTABLE);
        e.mem.set_u32(out.addr() + 0x1c, 0);
        return out;
    }
    e.with_stack(0x40, |e, transform| {
        for lane in 0..4 {
            let word = e.mem.u32(local + 0x30 + 4 * lane);
            e.mem.set_u32(transform.addr() + 0x30 + 4 * lane, word);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(transform),
                crate::word_as(local + 0x20)
            )
        );
        if out.is_null() {
            Ptr::NULL
        } else {
            Ptr::new(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    CONVEX_TRANSFORM,
                    crate::havok::geometry_vectors::hkp_convex_transform_shape_constructor(
                        e,
                        crate::word_as(out),
                        crate::word_as(shape),
                        crate::word_as(transform),
                        crate::word_as(0u32)
                    )
                ))
                .u32(),
            )
        }
    })
}

fn copy_location_record(e: &mut Engine, destination: u32, source: u32) {
    for offset in [0u32, 0x10, 0x20, 0x30] {
        copy_vec(e, destination + offset, source + offset);
    }
    let distance = x87_quiet_bits(e.mem.u32(source + 0x40));
    e.mem.set_u32(destination + 0x40, distance);
    let flag = e.mem.u8(source + 0x44);
    e.mem.set_u8(destination + 0x44, flag);
    for offset in [0x48u32, 0x4c, 0x50] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, word);
    }
}

fn copy_source_subpart(e: &mut Engine, origin: u32, target: u32) {
    for (from, to) in [
        (0x1c, 0x14),
        (0x20, 0x04),
        (0x28, 0x0c),
        (0x00, 0x18),
        (0x04, 0x1c),
        (0x08, 0x20),
        (0x0c, 0x40),
        (0x14, 0x44),
        (0x34, 0x4c),
    ] {
        let word = e.mem.u32(origin + from);
        e.mem.set_u32(target + to, word);
    }
    let half = e.mem.u16(origin + 0x24);
    e.mem.set_u16(target + 8, half);
    let byte = e.mem.u8(origin + 0x11);
    e.mem.set_u8(target + 1, byte);
    let half = e.mem.u16(origin + 0x2c);
    e.mem.set_u16(target + 2, half);
    let half = e.mem.u16(origin + 0x30);
    e.mem.set_u16(target + 0xa, half);
    let byte = e.mem.u8(origin + 0x10);
    e.mem.set_u8(target + 0x48, byte);
    for lane in 0..4 {
        e.mem.set_u32(target + 0x30 + 4 * lane, 0);
    }
    let byte = e.mem.u8(origin + 0x18);
    e.mem.set_u8(target + 0x49, byte);
}

fn copy_triangle_label(e: &mut Engine, triangle: u32, from: u32) {
    let own = e.mem.u16(triangle + 0x20);
    let source = e.mem.u16(from + 0x20);
    e.mem
        .set_u16(triangle + 0x20, ((own ^ source) & 0xf) ^ source);
    let tail = e.mem.u16(from + 0x22);
    e.mem.set_u16(triangle + 0x22, tail);
}

fn copy_vec(e: &mut Engine, destination: u32, source: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(source + 4 * lane);
        e.mem.set_u32(destination + 4 * lane, word);
    }
}

fn copy_vec4(e: &mut Engine, from: u32, to: u32) {
    let v = load4(e, from);
    store4(e, to, v);
}

fn corner_distances(plane: Vec4, corners: [Vec4; 3], epsilon: f32, zero: f32) -> [f32; 3] {
    let width = plane[3];
    corners.map(|corner| {
        let product = mul4(plane, corner);
        let distance = (product[2] + width) + (product[1] + product[0]);
        let magnitude = x87_quiet_bits(distance.to_bits()) & 0x7fff_ffff;
        let condition = fcom_ah(f64::from(x87_quiet(epsilon)), x87_load32(magnitude));
        if condition & 0x01 == 0 {
            zero
        } else {
            distance
        }
    })
}

fn corner_position(e: &Engine, triangle: u32, slot: u32) -> Vec4 {
    let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    load4(e, vertex + VERTEX_POSITION)
}

fn cross_i32(a: i32, b: i32, c: i32, d: i32) -> i32 {
    a.wrapping_mul(d).wrapping_sub(b.wrapping_mul(c))
}

fn cross_ps(first: Vec4, second: Vec4) -> Vec4 {
    let negative = mul4(shuffle_d2(second), shuffle_c9(first));
    let positive = mul4(shuffle_c9(second), shuffle_d2(first));
    sub4(negative, positive)
}

fn cylinder_diagonal(e: &mut Engine, r: f32, length: f32) -> (f64, f64) {
    let r2 = f64::from(r) * f64::from(r);
    let l = f64::from(length);
    let thick = ((l * (l * e.mem.f64(HALF_D))) * e.mem.f64(HALF_D)) / e.mem.f64(THREE_D);
    (
        f64::from(to_float(thick + r2 * e.mem.f64(QUARTER_D))),
        f64::from(to_float(r2 * e.mem.f64(HALF_D))),
    )
}

fn destroy_local_triangulator(e: &mut Engine, t: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e2_7df0, crate::havok::components::hkgp_triangulator_scalar_deleting_destructor(e, crate::word_as(Ptr::<()>::new(t)), crate::word_as(0u8)); words Ptr::<()>::new(t), 0u8);
}

fn differs_from_zero(value: f32) -> bool {
    parity_even(fcom_ah(0.0, f64::from(value)) & 0x44)
}

fn edge_is_marked(e: &Engine, triangle: u32, edge: u32) -> bool {
    (u32::from(e.mem.u16(triangle + 0x20)) & 7 & 1u32.wrapping_shl(edge)) as u8 != 0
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

fn empty_aabb(e: &mut Engine, aabb: u32) {
    let fill = e.mem.u32(EMPTY_BOX_FILL);
    for lane in 0..4 {
        e.mem.set_u32(aabb + 4 * lane, fill);
    }
    for lane in 0..4 {
        let mask = e.mem.u32(EXTENDED_SIGN_MASK + 4 * lane);
        e.mem.set_u32(aabb + 0x10 + 4 * lane, mask ^ fill);
    }
}

fn extended_shape_of(container: Ptr) -> Ptr<HkpExtendedMeshShape> {
    Ptr::new(container.addr().wrapping_sub(0x10))
}

fn fcom_ah(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        0x01
    } else {
        0x40
    }
}

fn fill_element(
    e: &mut Engine,
    slot: u32,
    (volume, mass): (f32, f32),
    centre: Vec4,
    rows: u32,
    (rotation, translation): ([Vec4; 3], Vec4),
) {
    e.mem.set_f32(slot + VOLUME, x87_quiet(volume));
    e.mem.set_f32(slot + MASS, x87_quiet(mass));
    store4(e, slot + CENTRE, centre);
    for row in 0..3 {
        inertia_copy_vec(e, rows + 0x10 * row, slot + INERTIA + 0x10 * row);
        store4(e, slot + 0x50 + 0x10 * row, rotation[row as usize]);
    }
    store4(e, slot + 0x80, translation);
}

fn fill_ring_attempt(e: &mut Engine, this: Ptr, s: u32, ring: u32, seed: u32) -> bool {
    let mesh = this.addr();
    let t = s + 0x200;
    let vertices = s + FILL_VERTEX_LIST;
    let points = s + FILL_POINTS;
    let plane = s + FILL_PLANE;
    let located = s + 0xd0;
    let result = s + 0xe0;
    let edge_out = s + 0x80;
    let descriptor = s + 0x154;
    let from = s + 0x1e0;
    let to = s + 0x1f0;
    let pairs = s + 0x2c;
    let list = s + 0xf8;
    let new_triangles = s + 0x68;
    let unlinked = s + 0x74;
    let scratch = s + 0x8e0;

    build_local_triangulator(e, t);
    let minus_one = e.mem.u32(0x0101_2054);
    let zero = e.mem.u32(0x0101_1d78);
    let one = e.mem.u32(0x0101_2068);
    for (lane, value) in [minus_one, minus_one, zero, zero].into_iter().enumerate() {
        e.mem
            .set_u32(from + 4 * u32::try_from(lane).unwrap(), value);
    }
    for (lane, value) in [one, one, zero, zero].into_iter().enumerate() {
        e.mem.set_u32(to + 4 * u32::try_from(lane).unwrap(), value);
    }
    {
        let parameters = args![
            Ptr::<()>::new(t),
            Ptr::<()>::new(from),
            Ptr::<()>::new(to),
            0.0f32,
            1
        ];
        e.inline_helper().call(0x00e2_7b50, &parameters);
    };
    let data = e.mem.u32(points);
    let size = e.mem.u32(points + 4);
    e.mem.set_u32(descriptor, data);
    e.mem.set_u32(descriptor + 4, size);
    e.mem.set_u32(descriptor + 8, 0x10);
    let mut ok = true;
    {
        let parameters = args![Ptr::<()>::new(t), Ptr::<()>::new(descriptor), plane, 1, 1];
        e.inline_helper().call(0x00e2_7c90, &parameters);
    };

    let mut index = 0i32;
    if e.mem.i32(vertices + 4) > 0 {
        loop {
            let vertex = e.mem.u32(
                e.mem
                    .u32(vertices)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let low = e.mem.i32(t + 0x65c);
            let position = load4(e, vertex + VERTEX_POSITION);
            let (x, y) = grid_position(e, t + 0x6a0, position, low);
            {
                let parameters = args![Ptr::<()>::new(t), Ptr::<()>::new(located), x, y];
                e.inline_helper().call(0x00e2_4200, &parameters).ptr::<()>()
            };
            typed_call!(crate::havok::FAMILY, 0x00e2_7ea0, crate::havok::mesh_geometry::triangulator_insert_point(e,
                Ptr::new(t),
                Ptr::new(result),
                x as u32,
                y as u32,
                1,
                Ptr::new(located),
                0); inline);
            if e.mem.u32(result) == 0 {
                let inserted = e.mem.u32(result + 4);
                let corner = e.mem.u32(result + 8);
                let placed = e.mem.u32(
                    inserted
                        .wrapping_add(TRIANGLE_VERTEX_0)
                        .wrapping_add(corner.wrapping_mul(4)),
                );
                let word = e.mem.u32(placed + 0x10);
                e.mem
                    .set_u32(placed + 0x10, (word & 1) | (index as u32).wrapping_mul(2));
            } else {
                ok = false;
            }
            index += 1;
            if index >= e.mem.i32(vertices + 4) {
                break;
            }
        }
    }

    e.mem.set_u32(pairs, 0);
    e.mem.set_u32(pairs + 4, 0);
    e.mem.set_u32(pairs + 8, 0x8000_0000);
    let mut entry_index = 0i32;
    if e.mem.i32(ring + 4) > 0 {
        loop {
            let entry = e
                .mem
                .u32(ring)
                .wrapping_add((entry_index as u32).wrapping_mul(0x40));
            let entry_triangle = e.mem.u32(entry);
            let entry_edge = e.mem.u32(entry + 4);
            array_push_pair(e, pairs, entry_triangle, entry_edge);
            array_push_pair(e, pairs, entry_triangle, next_corner(entry_edge));
            array_push_pair(e, pairs, entry_triangle, previous_corner(entry_edge));
            e.mem.set_u32(list, list + 0xc);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0004);
            array_push_word(e, list, entry_index as u32);
            let low = e.mem.i32(t + 0x65c);
            let end_vertex = e.mem.u32(
                entry_triangle
                    .wrapping_add(TRIANGLE_VERTEX_0)
                    .wrapping_add(next_corner(entry_edge).wrapping_mul(4)),
            );
            let end_position = load4(e, end_vertex + VERTEX_POSITION);
            let (x2, y2) = grid_position(e, t + 0x6a0, end_position, low);
            let start_vertex = e.mem.u32(
                entry_triangle
                    .wrapping_add(TRIANGLE_VERTEX_0)
                    .wrapping_add(entry_edge.wrapping_mul(4)),
            );
            let start_position = load4(e, start_vertex + VERTEX_POSITION);
            let (x1, y1) = grid_position(e, t + 0x6a0, start_position, low);
            typed_call!(crate::havok::FAMILY, 0x00e2_6010, crate::havok::mesh_geometry::triangulator_insert_edge(e, Ptr::new(t), Ptr::new(edge_out), x1, y1, x2, y2, 1, list); inline);
            if e.mem.u32(edge_out) != 0 {
                ok = false;
            }
            let allocator = memory_allocator(e);
            e.mem.set_u32(list + 4, 0);
            array_free_storage(e, allocator, list, 4);
            entry_index += 1;
            if entry_index >= e.mem.i32(ring + 4) {
                break;
            }
        }
    }
    if {
        let parameters = args![Ptr::<()>::new(t)];
        e.inline_helper().call(0x00e2_4b70, &parameters).i32()
    } < 2
    {
        ok = false;
    }
    {
        let parameters = args![Ptr::<()>::new(t)];
        e.inline_helper().call(0x00e2_4fa0, &parameters);
    };

    let mut pass = 0i32;
    loop {
        let mut triangle = e.mem.u32(t + 0x34);
        if ok {
            while triangle != 0 {
                if has_label_one(e, triangle) {
                    let mut corner = 0u32;
                    while ok && corner < 3 {
                        let across =
                            e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc;
                        if has_label_one(e, across) {
                            let first = ring_vertex_of(
                                e,
                                vertices,
                                e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner),
                            );
                            let next_vertex = e
                                .mem
                                .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
                            let second = ring_vertex_of(e, vertices, next_vertex);
                            let mut j = 0i32;
                            while j < e.mem.i32(pairs + 4) {
                                let at = e.mem.u32(pairs).wrapping_add((j as u32).wrapping_mul(8));
                                let pair_triangle = e.mem.u32(at);
                                let pair_edge = e.mem.u32(at + 4);
                                let start = e.mem.u32(pair_triangle + 8 + 4 * pair_edge);
                                let end = e.mem.u32(pair_triangle + 8 + 4 * next_corner(pair_edge));
                                let matches = (start == first && end == second)
                                    || (start == second && end == first);
                                if matches {
                                    ok &= try_flip_ring_edge(e, triangle, corner, &mut pass);
                                }
                                j += 1;
                            }
                        }
                        corner += 1;
                    }
                }
                if !ok {
                    break;
                }
                triangle = e.mem.u32(triangle);
            }
        }
        pass += 1;
        if pass >= 1 {
            break;
        }
    }
    let mut filled = false;
    let more_found = {
        let parameters = args![Ptr::<()>::new(t)];
        e.inline_helper().call(0x00e2_3bb0, &parameters).bool()
    };
    if !more_found && ok {
        let vertex_count = e.mem.i32(vertices + 4);
        e.mem.set_u32(new_triangles, 0);
        e.mem.set_u32(new_triangles + 4, 0);
        e.mem.set_u32(new_triangles + 8, 0x8000_0000);
        e.mem.set_u32(unlinked, 0);
        e.mem.set_u32(unlinked + 4, 0);
        e.mem.set_u32(unlinked + 8, 0x8000_0000);
        let mut local = e.mem.u32(t + 0x34);
        while local != 0 {
            if has_label_one(e, local) {
                let corners = [
                    ring_vertex_of(e, vertices, e.mem.u32(local + 8)),
                    ring_vertex_of(e, vertices, e.mem.u32(local + 0xc)),
                    ring_vertex_of(e, vertices, e.mem.u32(local + 0x10)),
                ];
                let element = {
                    let parameters = args![
                        Ptr::<()>::new(mesh + MESH_TRIANGLE_POOL),
                        Ptr::<()>::new(scratch)
                    ];
                    e.inline_helper().call(0x00e2_41a0, &parameters).u32()
                };

                let seed_part = e.mem.u32(seed + 0x30);
                e.mem.set_u32(element + 0x30, seed_part);
                for link in 0..3u32 {
                    e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * link, 0);
                }
                let seed_tag = e.mem.u32(seed + 0x38);
                e.mem.set_u32(element + 0x38, seed_tag);
                e.mem.set_u32(element + TRIANGLE_VERTEX_1, corners[1]);
                e.mem.set_u32(element + TRIANGLE_VERTEX_2, corners[2]);
                e.mem.set_u32(element + TRIANGLE_VERTEX_0, corners[0]);
                {
                    let parameters = args![
                        this,
                        Ptr::<()>::new(corners[0] + VERTEX_POSITION),
                        Ptr::<()>::new(corners[1] + VERTEX_POSITION),
                        Ptr::<()>::new(corners[2] + VERTEX_POSITION),
                        Ptr::<()>::new(element + TRIANGLE_PLANE),
                        1
                    ];
                    e.inline_helper().call(0x00e1_1710, &parameters).u8()
                };
                let delta = local.wrapping_sub(element);
                for corner in 0..3u32 {
                    let link = e
                        .mem
                        .u32((element + TRIANGLE_LINK_0 + 4 * corner).wrapping_add(delta));
                    let probe = s + 0x140;
                    e.mem.set_u32(probe, link & 0xffff_fffc);
                    e.mem.set_u32(probe + 4, link & 3);
                    let found = {
                        let parameters = args![Ptr::<()>::new(t), Ptr::<()>::new(probe)];
                        e.inline_helper().call(0x00e2_3900, &parameters).u32()
                    };
                    if found != 0 {
                        let words = e.mem.u32(found);
                        let ring_index = e.mem.u32(words);
                        let entry = e.mem.u32(ring).wrapping_add(ring_index.wrapping_mul(0x40));
                        let entry_triangle = e.mem.u32(entry);
                        let entry_edge = e.mem.u32(entry + 4);
                        e.mem.set_u32(
                            element + TRIANGLE_LINK_0 + 4 * corner,
                            entry_edge.wrapping_add(entry_triangle),
                        );
                        if entry_triangle != 0 {
                            e.mem.set_u32(
                                entry_triangle + TRIANGLE_LINK_0 + 4 * entry_edge,
                                corner.wrapping_add(element),
                            );
                        }
                    } else {
                        array_push_pair(e, unlinked, element, corner);
                    }
                }
                array_push_word(e, new_triangles, element);
            }
            local = e.mem.u32(local);
        }
        {
            let parameters = args![this, Ptr::<()>::new(unlinked)];
            e.inline_helper().call(0x00e1_24d0, &parameters);
        };
        let rings = e.mem.u32(s + FILL_RING_COUNT);
        if e.mem.u32(unlinked + 4) == 0 {
            e.mem.set_u32(s + FILL_RING_COUNT, rings.wrapping_add(1));
            filled = true;
        } else {
            let count = e.mem.i32(new_triangles + 4);
            for index in 0..count.max(0) as u32 {
                let made = e.mem.u32(e.mem.u32(new_triangles).wrapping_add(4 * index));
                {
                    let parameters = args![this, made];
                    e.inline_helper().call(0x00e1_3f10, &parameters);
                };
            }

            let allocator = memory_allocator(e);
            array_reserve_for_append(e, allocator, vertices, 0, 4);
            e.mem.set_i32(vertices + 4, vertex_count);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(new_triangles + 4, 0);
        array_free_storage(e, allocator, new_triangles, 4);
        e.mem.set_u32(new_triangles, 0);
        e.mem.set_u32(new_triangles + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(unlinked + 4, 0);
        array_free_storage(e, allocator, unlinked, 8);
        e.mem.set_u32(unlinked, 0);
        e.mem.set_u32(unlinked + 8, 0x8000_0000);
    }
    let allocator = memory_allocator(e);
    e.mem.set_u32(pairs + 4, 0);
    array_free_storage(e, allocator, pairs, 8);
    e.mem.set_u32(pairs, 0);
    e.mem.set_u32(pairs + 8, 0x8000_0000);
    destroy_local_triangulator(e, t);
    filled
}

fn fill_triangle(
    e: &mut Engine,
    shape: Ptr<HkpExtendedMeshShape>,
    subpart: u32,
    child: u32,
    out: u32,
) {
    let vertices = e.mem.u32(subpart + 0x18);
    let vertex_stride = e.mem.u32(subpart + 0x1c);
    let record = e
        .mem
        .u32(subpart + 0x44)
        .wrapping_mul(child)
        .wrapping_add(e.mem.u32(subpart + 0x40));
    let selector = i32::from(e.mem.u8(subpart + 0x49) as i8) & (child as i32);
    let index_type = i32::from(e.mem.u8(subpart + 0x48) as i8);
    let indices = read_triangle_indices(e, index_type, record, selector);

    e.mem.set_u16(out + 6, 1);
    let radius = x87_quiet_bits(e.mem.u32(TRIANGLE_RADIUS));
    e.mem.set_u32(out + 0x10, radius);
    e.mem.set_u32(out + 8, 0);
    e.mem.set_u32(out + 0xc, TRIANGLE_TYPE);
    e.mem.set_u32(out, TRIANGLE_VTABLE);
    e.mem.set_u16(out + 0x14, 0);
    e.mem.set_u8(out + 0x16, 6);
    for lane in 0..4 {
        e.mem.set_u32(out + 0x50 + 4 * lane, 0);
    }
    e.mem.set_u8(out + 0x17, 0);
    let welding_type = e.get(shape, HkpExtendedMeshShape::m_weldingType);
    e.mem.set_u8(out + 0x16, welding_type);
    let shape_radius = x87_quiet_bits(e.get(shape, HkpExtendedMeshShape::m_radius));
    e.mem.set_u32(out + 0x10, shape_radius);

    let extrusion: [f32; 4] =
        std::array::from_fn(|lane| e.mem.f32(subpart + 0x30 + 4 * u32::try_from(lane).unwrap()));
    let squares = extrusion.map(|lane| lane * lane);
    let length = squares[2] + (squares[1] + squares[0]);
    e.mem.set_u32(out + 0xc, TRIANGLE_TYPE);
    e.mem.set_u8(out + 0x17, u8::from(0.0 < length));
    for lane in 0..4 {
        let word = e.mem.u32(subpart + 0x30 + 4 * lane);
        e.mem.set_u32(out + 0x50 + 4 * lane, word);
    }

    let welding = if e.get(shape, HkpExtendedMeshShape::m_weldingInfoSize) == 0 {
        0
    } else {
        let first = e.mem.u32(subpart + 0x4c).wrapping_add(child);
        let data = e.get(shape, HkpExtendedMeshShape::m_weldingInfoData);
        e.mem.u16(data.wrapping_add(first.wrapping_mul(2)))
    };
    e.mem.set_u16(out + 0x14, welding);

    let scale: [f32; 4] = std::array::from_fn(|lane| {
        e.mem
            .f32(shape.addr() + 0x80 + 4 * u32::try_from(lane).unwrap())
    });
    e.with_stack(0x20, |e, scratch| {
        let stale = e.mem.f32(scratch.addr() + 0xc);
        for (slot, index) in indices.into_iter().enumerate() {
            let address = index.wrapping_mul(vertex_stride).wrapping_add(vertices);
            let mut vertex = [0.0f32; 4];
            for (lane, value) in vertex.iter_mut().take(3).enumerate() {
                let bits = x87_quiet_bits(e.mem.u32(address + 4 * u32::try_from(lane).unwrap()));
                *value = f32::from_bits(bits);
            }
            vertex[3] = stale;
            for (lane, value) in vertex.iter().enumerate() {
                e.mem.set_f32(
                    out + 0x20
                        + 0x10 * u32::try_from(slot).unwrap()
                        + 4 * u32::try_from(lane).unwrap(),
                    value * scale[lane],
                );
            }
        }
    });
}

fn finish_edge_records(e: &mut Engine, records: u32) {
    for record in [1u32, 0] {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e2_4760,
            crate::havok::components::hk_array_update_offset(
                e,
                crate::word_as(Ptr::<()>::new(records + 0x20 * record))
            )
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_inserted_edge(
    e: &mut Engine,
    this: Ptr,
    pair: u32,
    found: u32,
    triangle: u32,
    corner: u32,
    flip: u8,
    list: u32,
) -> (u32, u32) {
    let t = this.addr();
    let next = next_corner(corner);
    mark_edge(e, triangle, corner);
    e.mem.set_u32(pair, triangle);
    e.mem.set_u32(pair + 4, corner);
    if list != 0 {
        {
            let parameters = args![this, Ptr::<()>::new(pair), Ptr::<()>::new(list)];
            e.inline_helper().call(0x00e2_5cd0, &parameters);
        };
    }
    let (mut result_triangle, mut result_corner) = (triangle, corner);
    if flip != 0 {
        let first = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
        let second = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
        push_work(e, t, triangle, next);
        push_work(e, t, triangle, previous_corner(corner));
        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
        if link & 0xffff_fffc != 0 {
            push_work(e, t, link & 0xffff_fffc, next_corner(link & 3));
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
            push_work(e, t, link & 0xffff_fffc, previous_corner(link & 3));
        }
        {
            let parameters = args![this];
            e.inline_helper().call(0x00e2_5570, &parameters);
        };
        {
            let parameters = args![this, Ptr::<()>::new(found), triangle, corner, first, second];
            e.inline_helper().call(0x00e2_4650, &parameters);
        };
        result_triangle = e.mem.u32(found);
        result_corner = e.mem.u32(found + 4);
    }
    (result_triangle, result_corner)
}

fn finish_local_hk_map(e: &mut Engine, map: u32) {
    let allocator = memory_allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
}

fn finish_surface(
    e: &mut Engine,
    out: u32,
    mass: f32,
    thickness: f32,
    length: f32,
    centre: u32,
    rows: u32,
) {
    e.mem.set_f32(out + MASS, x87_quiet(mass));
    for row in 0..3 {
        inertia_copy_vec(e, rows + 0x10 * row, out + INERTIA + 0x10 * row);
    }
    let half = e.mem.f64(HALF_D);
    store(
        e,
        out + VOLUME,
        (f64::from(length) * half) * f64::from(thickness),
    );
    inertia_copy_vec(e, centre, out + CENTRE);
}

fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}

fn free_all_rings(e: &mut Engine, rings: u32) {
    let mut index = 0i32;
    while index < e.mem.i32(rings + 4) {
        let ring = e.mem.u32(
            e.mem
                .u32(rings)
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        if ring != 0 {
            free_ring(e, ring);
        }
        index += 1;
    }
}

fn free_ring(e: &mut Engine, ring: u32) {
    let allocator = memory_allocator(e);
    e.mem.set_u32(ring + 4, 0);
    array_free_storage(e, allocator, ring, 0x40);
    e.mem.set_u32(ring, 0);
    e.mem.set_u32(ring + 8, 0x8000_0000);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![ring, 0xcu32]);
}

fn geometry_normalised(v: Vec4, zero: f32, half: f32, three: f32) -> Vec4 {
    let inverse = refined_inverse_length(geometry_sum3(mul4(v, v)), zero, half, three);
    mul4([inverse; 4], v)
}

fn geometry_shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}

fn geometry_sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}

fn geometry_volume_mass_properties(
    e: &mut Engine,
    geometry: Ptr,
    mass: f32,
    out: Ptr,
    fallback: bool,
) -> bool {
    let (geometry, out) = (geometry.addr(), out.addr());
    e.with_stack(0x120, |e, frame| {
        let base = frame.addr();
        let (extent, centre, boxed, integrals) =
            (base + 0x20, base + 0x30, base + 0x40, base + 0x90);
        let vertices = e.mem.u32(geometry);
        let count = e.mem.i32(geometry + 4);
        typed_call!(crate::havok::FAMILY, 0x00ce_c7f0, crate::havok::mesh_geometry::internal_inertia_tensor_computer_comp_geometry_aabb(e,
            Ptr::new(vertices),
            count,
            Ptr::new(centre),
            Ptr::new(extent)); inline);
        typed_call!(crate::havok::FAMILY, 0x00ce_baf0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(e,
            Ptr::new(extent),
            mass,
            Ptr::new(boxed)); inline);
        let middle = load4(e, centre);
        store4(e, boxed + CENTRE, middle);
        let sign = load_bits(e, SIGN_MASK);
        store_bits(
            e,
            extent,
            std::array::from_fn(|lane| sign[lane] ^ middle[lane].to_bits()),
        );
        typed_call!(crate::havok::FAMILY, 0x00ce_d390, crate::havok::mesh_geometry::internal_inertia_tensor_computer_comp_volume_integrals(e,
            Ptr::new(integrals),
            Ptr::new(geometry),
            Ptr::new(extent)); inline);
        let volume = e.mem.f32(integrals + 0x64);
        if volume <= 0.0 {
            if fallback {
                e.mem
                    .set_f32(out + VOLUME, x87_quiet(e.mem.f32(boxed + VOLUME)));
                e.mem
                    .set_f32(out + MASS, x87_quiet(e.mem.f32(boxed + MASS)));
                store4(e, out + CENTRE, middle);
                for row in 0..3 {
                    inertia_copy_vec(e, boxed + INERTIA + 0x10 * row, out + INERTIA + 0x10 * row);
                }
            }
            return false;
        }
        let mass = x87_quiet(mass);
        e.mem.set_f32(out + VOLUME, x87_quiet(volume));
        e.mem.set_f32(out + MASS, mass);
        let density = to_float(f64::from(mass) / f64::from(volume));
        typed_call!(crate::havok::FAMILY, 0x00ce_c6b0, crate::havok::mesh_geometry::internal_inertia_tensor_computer_compute_inertial_tensor_internal(e,
            Ptr::new(integrals),
            mass,
            density,
            Ptr::new(out + CENTRE),
            Ptr::new(out + INERTIA)); inline);
        let moved = load4(e, out + CENTRE);
        store4(
            e,
            out + CENTRE,
            std::array::from_fn(|lane| moved[lane] + middle[lane]),
        );
        let tenth = e.mem.f64(TENTH_D);
        for index in 0..3u32 {
            let diagonal = out + INERTIA + 0x14 * index;
            let threshold = load(e, boxed + INERTIA + 0x14 * index) * tenth;
            if load(e, diagonal) < threshold {
                store(e, diagonal, threshold);
                e.mem
                    .set_f32(out + CENTRE + 4 * index, middle[index as usize]);
                for other in (0..3u32).filter(|other| *other != index) {
                    let entry = out + INERTIA + 0x10 * index + 4 * other;
                    let value = x87_quiet(e.mem.f32(entry));
                    let value = if value < 0.0 { 0.0 } else { value };
                    e.mem.set_f32(entry, value);
                    e.mem
                        .set_f32(out + INERTIA + 0x10 * other + 4 * index, value);
                }
            }
        }
        true
    })
}

fn grid_position(e: &mut Engine, matrix: u32, point: Vec4, low: i32) -> (i32, i32) {
    let high = 0x7fff_i32.wrapping_sub(low);
    let rows = [
        load4(e, matrix),
        load4(e, matrix + 0x10),
        load4(e, matrix + 0x20),
        load4(e, matrix + 0x30),
    ];
    let moved = add4(
        add4(
            add4(mul4([point[1]; 4], rows[1]), mul4([point[0]; 4], rows[0])),
            mul4([point[2]; 4], rows[2]),
        ),
        rows[3],
    );
    let x = limit_to_range(round_half_away(e, moved[0].to_bits()), low, high);
    let y = limit_to_range(round_half_away(e, moved[1].to_bits()), low, high);
    (x, y)
}

fn grow_aabb(e: &mut Engine, aabb: u32, low: Vec4, high: Vec4) {
    let new_low = extended_zip_with(load4(e, aabb), low, minps);
    store4(e, aabb, new_low);
    let new_high = extended_zip_with(load4(e, aabb + 0x10), high, maxps);
    store4(e, aabb + 0x10, new_high);
}

fn grow_by_scaled_corner(e: &mut Engine, first: u32, second: u32, transform: u32, aabb: u32) {
    let products: [f32; 3] = std::array::from_fn(|lane| {
        let offset = 4 * u32::try_from(lane).unwrap();
        x87_product(e.mem.f32(first + offset), e.mem.f32(second + offset))
    });
    let fourth = e.mem.u32(FOURTH_LANE);
    let moved = e.with_stack(0x20, |e, scratch| {
        let vector = scratch.addr();
        let out = vector + 0x10;
        store4(e, vector, [products[0], products[1], products[2], 0.0]);
        e.mem.set_u32(vector + 0xc, fourth);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(out),
                crate::word_as(transform),
                crate::word_as(vector)
            )
        );
        load4(e, out)
    });
    grow_aabb(e, aabb, moved, moved);
}

fn has_label_one(e: &Engine, triangle: u32) -> bool {
    e.mem.u16(triangle + 0x20) & 0xfff0 == 0x10
}

fn hk_map_init(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
}

fn hk_map_next_slot(e: &Engine, map: u32, start: i32) -> i32 {
    let mask = e.mem.i32(map + 8);
    let data = e.mem.u32(map);
    let mut index = start;
    while index <= mask
        && e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(8))) == 0xffff_ffff
    {
        index += 1;
    }
    index
}

fn init_extended_mesh_shape(e: &mut Engine, me: u32) {
    e.mem.set_u32(me, EXTENDED_MESH_SHAPE_VTABLE);
    e.mem.set_u32(me + 0x10, EXTENDED_MESH_CONTAINER_VTABLE);
    e.mem.set_u8(me + 0x20, 0);
    e.mem.set_u8(me + 0x21, 1);
    e.mem.set_u16(me + 0x28, 0);
    e.mem.set_u32(me + 0x2c, 0);
    e.mem.set_u32(me + 0x24, 0);
    e.mem.set_u32(me + 0x30, 0);
    e.mem.set_u8(me + 0x69, 0);
    e.mem.set_u32(me + 0x70, 0);
    e.mem.set_u16(me + 0x22, 0);
    for lane in 0..4 {
        e.mem.set_u32(me + 0x50 + 4 * lane, 0);
    }
    e.mem.set_u16(me + 0x2a, 1);
    for array in [0xb4, 0xc0, 0xcc] {
        e.mem.set_u32(me + array, 0);
        e.mem.set_u32(me + array + 4, 0);
        e.mem.set_u32(me + array + 8, 0x8000_0000);
    }
}

fn init_shapes_subpart(e: &mut Engine, this: u32) {
    e.mem.set_u8(this, 1);
    e.mem.set_u8(this + 1, 1);
    e.mem.set_u16(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u16(this + 2, 0);
    e.mem.set_u16(this + 0xa, 1);
    e.mem.set_u32(this + 0x14, 0);
    e.mem.set_u32(this + 0x18, 0);
    e.mem.set_u32(this + 0x1c, 0x8000_0000);
}

fn init_triangles_subpart(e: &mut Engine, at: u32) {
    e.mem.set_u16(at + 8, 0);
    e.mem.set_u16(at + 2, 0);
    e.mem.set_u8(at, 0);
    e.mem.set_u8(at + 1, 1);
    e.mem.set_u16(at + 0xa, 1);
    e.mem.set_u32(at + 0xc, 0);
    e.mem.set_u32(at + 4, 0);
    e.mem.set_u32(at + 0x10, 0);
    e.mem.set_u8(at + 0x49, 0);
    for lane in 0..4 {
        e.mem.set_u32(at + 0x30 + 4 * lane, 0);
    }
    e.mem.set_u32(at + 0x50, 0);
}

fn is_degenerate(e: &mut Engine, triangle: u32, result: u32) -> bool {
    let tolerance = x87_quiet_bits(e.mem.u32(DEGENERACY_TOLERANCE));
    let flag = e
        .call(
            IS_DEGENERATE,
            &args![
                result,
                triangle + 0x20,
                triangle + 0x30,
                triangle + 0x40,
                tolerance
            ],
        )
        .u32();
    e.mem.u8(flag) != 0
}

fn is_normalized_3(e: &mut Engine, vector: u32, flag: u32, tolerance: u32) -> bool {
    let at = e
        .call(IS_NORMALIZED_3, &args![vector, flag, tolerance])
        .u32();
    e.mem.u8(at) != 0
}

fn largest_axis(abs: Vec4) -> usize {
    if abs[1] > abs[0] {
        if abs[2] > abs[1] {
            2
        } else {
            1
        }
    } else if abs[2] > abs[0] {
        2
    } else {
        0
    }
}

fn limit_to_range(value: i32, low: i32, high: i32) -> i32 {
    if value < low {
        return low;
    }
    if value > high {
        high
    } else {
        value
    }
}

fn link_to_static_pair(e: &mut Engine, triangle: u32, edge: u32) {
    let (target, target_edge) = static_zero_pair(e);
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + edge.wrapping_mul(4),
        target_edge.wrapping_add(target),
    );
    let target = e.mem.u32(0x0126_ebe8);
    if target != 0 {
        let target_edge = e.mem.u32(0x0126_ebec);
        e.mem.set_u32(
            target
                .wrapping_add(TRIANGLE_LINK_0)
                .wrapping_add(target_edge.wrapping_mul(4)),
            edge.wrapping_add(triangle),
        );
    }
}

fn load(e: &Engine, addr: u32) -> f64 {
    f64::from(e.mem.f32(addr))
}

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| e.mem.u32(addr + 4 * u32::try_from(lane).unwrap()))
}

fn local_hk_map(e: &mut Engine, map: u32) {
    hk_map_init(e, map);
    let allocator = memory_allocator(e);
    e.call(HK_MAP_RESERVE, &args![map, allocator, 0u32]);
}

fn locate_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebfc) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebfc);
        e.mem.set_u32(0x0126_ebfc, guard | 1);
        e.mem.set_u32(0x0126_ebf4, 0);
        e.mem.set_u32(0x0126_ebf8, 0);
    }
    (e.mem.u32(0x0126_ebf4), e.mem.u32(0x0126_ebf8))
}

fn loop_ends(e: &Engine, edge_loop: u32) -> (u32, u32) {
    let data = e.mem.u32(edge_loop);
    let first_edge = e.mem.u32(data + 4);
    let first_triangle = e.mem.u32(data);
    let start = e.mem.u32(first_triangle + 8 + 4 * first_edge);
    let size = e.mem.u32(edge_loop + 4);
    let last = data.wrapping_add(size.wrapping_mul(8)).wrapping_sub(8);
    let last_edge = e.mem.u32(last + 4);
    let last_triangle = e.mem.u32(last);
    let end_slot = (9i32 >> (last_edge.wrapping_mul(2) & 31)) as u32 & 3;
    let end = e.mem.u32(last_triangle + 8 + 4 * end_slot);
    (start, end)
}

fn mark_edge(e: &mut Engine, triangle: u32, edge: u32) {
    let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
    let to = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
    let (owner, owner_edge) = edge_mark_owner(e, triangle, edge, from, to);
    set_edge_mark(e, owner, owner_edge);
}

fn max_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] > src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

fn merge_leaf(e: &mut Engine, leaf: u32, transform: u32, out: u32) {
    let volume = e.mem.f32(leaf + VOLUME);
    if volume == 0.0 {
        return;
    }
    {
        let parameters = args![Ptr::<()>::new(leaf), x87_quiet(volume)];
        e.inline_helper().call(0x00ce_bfd0, &parameters);
    };
    e.with_stack(0x130, |e, frame| {
        let array = frame.addr();
        e.mem.set_u32(array, array + 0x10);
        e.mem.set_u32(array + 8, 0x8000_0002);
        let slot = push_element(e, array);
        {let parameters=args![Ptr::<()>::new(slot), Ptr::<()>::new(out)]; e.inline_helper().call(0x00cf_0820,&parameters);};
        for row in 0..3 {
            store4(
                e,
                slot + 0x50 + 0x10 * row,
                INERTIA_IDENTITY_TRANSFORM.0[row as usize],
            );
        }
        store4(e, slot + 0x80, INERTIA_IDENTITY_TRANSFORM.1);
        let slot = push_element(e, array);
        {let parameters=args![Ptr::<()>::new(slot), Ptr::<()>::new(leaf)]; e.inline_helper().call(0x00cf_0820,&parameters);};
        for row in 0..4 {
            inertia_copy_vec(e, transform + 0x10 * row, slot + 0x50 + 0x10 * row);
        }
        typed_call!(crate::havok::FAMILY, 0x00ce_d090, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_combine_mass_properties(e, Ptr::new(array), Ptr::new(out)); inline);
        release_array(e, array, 0);
    });
}

fn mesh_vertex_of_pair(e: &Engine, pairs: u32, local_vertex: u32) -> u32 {
    let index = e.mem.u32(local_vertex + 0x10) >> 1;
    let pair = pairs.wrapping_add(index.wrapping_mul(8));
    let triangle = e.mem.u32(pair);
    let corner = e.mem.u32(pair + 4);
    e.mem.u32(
        triangle
            .wrapping_add(TRIANGLE_VERTEX_0)
            .wrapping_add(corner.wrapping_mul(4)),
    )
}

fn min_ps(dst: Vec4, src: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dst[lane] < src[lane] {
            dst[lane]
        } else {
            src[lane]
        }
    })
}

fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn new_triangulator_triangle(e: &mut Engine, this: u32, source: Ptr, vertices: [u32; 3]) -> u32 {
    let triangle = {
        let parameters = args![Ptr::<()>::new(this + 0x28), source];
        e.inline_helper().call(0x00e2_4850, &parameters).u32()
    };
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, vertices[0]);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, vertices[1]);
    e.mem.set_u32(triangle + TRIANGLE_VERTEX_2, vertices[2]);
    e.mem.set_u16(triangle + 0x20, 0);
    e.mem.set_u16(triangle + 0x22, 0);
    let cell = triangle_hint_cell(e, triangle);
    e.mem.set_u32(this + 0x25c + 4 * cell, triangle);
    let flags = e.mem.u16(triangle + 0x20);
    e.mem.set_u16(triangle + 0x20, flags | 8);
    triangle
}

fn new_triangulator_vertex(e: &mut Engine, this: u32, source: Ptr, x: u32, y: u32) -> u32 {
    let pool = this + 0x10;
    {
        let parameters = args![Ptr::<()>::new(pool), source];
        e.inline_helper().call(0x00e2_47c0, &parameters);
    };

    let vertex = e.mem.u32(pool + POOL_HEAD);
    e.mem.set_u32(vertex + 8, x);
    e.mem.set_u32(vertex + 0xc, y);
    e.mem.set_u32(vertex + 0x10, 0xffff_ffff);
    vertex
}

fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}

fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    let squares = zip_with(v, v, |a, b| a * b);
    scaled(v, inverse_length(e, sum3(squares)))
}

fn not_less(a: f32, b: f32) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Less)
}

fn off_diagonal_is_small(e: &mut Engine, s: u32, index: i32) -> bool {
    let value = e
        .mem
        .f32(s.wrapping_add((index.wrapping_mul(4).wrapping_add(0x38)) as u32));
    let mut y = X87::new();
    y.fld_f32(value);
    y.abs();
    let magnitude = y.fstp_f32();
    e.mem.set_f32(s + 0x30, magnitude);
    let limit = e.mem.f32(OFF_DIAGONAL_LIMIT);
    let flags = compare_flags(float_to_x87(magnitude), float_to_x87(limit));
    !test_parity_even(flags, 5)
}

fn offset_prism_points(e: &mut Engine, triangle: u32, points: u32) {
    for corner in 0..3u32 {
        let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
        let first = points + 0x20 * corner;
        copy_vec(e, first, vertex + VERTEX_POSITION);
        e.mem.set_u32(first + 12, 0x3f00_0000 + 2 * corner);
        let second = first + 0x10;
        let position = load4(e, vertex + VERTEX_POSITION);
        let depth = [e.mem.f32(vertex + 0x38); 4];
        let normal = load4(e, vertex + 0x20);
        store4(e, second, add4(mul4(depth, normal), position));
        e.mem.set_u32(second + 12, 0x3f00_0001 + 2 * corner);
    }
}

fn orientation(e: &Engine, from: u32, to: u32, x: i32, y: i32) -> i32 {
    let (xa, ya) = (e.mem.i32(from + 8), e.mem.i32(from + 0xc));
    let (xb, yb) = (e.mem.i32(to + 8), e.mem.i32(to + 0xc));
    xb.wrapping_sub(xa)
        .wrapping_mul(y.wrapping_sub(ya))
        .wrapping_sub(yb.wrapping_sub(ya).wrapping_mul(x.wrapping_sub(xa)))
}

fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
}

fn pool_link_front(e: &mut Engine, pool: u32, element: u32) {
    e.mem.set_u32(element + ELEMENT_PREVIOUS, 0);
    let head = e.mem.u32(pool + POOL_HEAD);
    e.mem.set_u32(element + ELEMENT_NEXT, head);
    let head = e.mem.u32(pool + POOL_HEAD);
    if head != 0 {
        e.mem.set_u32(head + ELEMENT_PREVIOUS, element);
    }
    let count = e.mem.u32(pool + POOL_COUNT);
    e.mem.set_u32(pool + POOL_COUNT, count.wrapping_add(1));
    e.mem.set_u32(pool + POOL_HEAD, element);
}

fn pool_take_element(
    e: &mut Engine,
    pool: u32,
    block_size: u32,
    new_block: impl FnOnce(&mut Engine) -> u32,
) -> u32 {
    let free_head = block_size - 8;
    let mut block = 0;
    let mut usable = false;
    if e.mem.i32(pool + 4) != 0 {
        let data = e.mem.u32(pool);
        block = e.mem.u32(data);
        usable = e.mem.u32(block + free_head) != 0;
    }
    if !usable {
        block = new_block(e);
    }
    let element = e.mem.u32(block + free_head);
    let next_free = e.mem.u32(element);
    let live = e.mem.u32(block + free_head + 4);
    e.mem.set_u32(block + free_head + 4, live.wrapping_add(1));
    e.mem.set_u32(block + free_head, next_free);
    element
}

fn previous_corner(k: u32) -> u32 {
    (0x12i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}

fn push_element(e: &mut Engine, array: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ELEMENT)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size + 1);
    e.mem.u32(array).wrapping_add(size.wrapping_mul(ELEMENT))
}

fn push_new_triangle(e: &mut Engine, array: u32, scratch: u32, corners: [Vec4; 3]) {
    for (slot, corner) in corners.into_iter().enumerate() {
        store4(e, scratch + 0x10 * u32::try_from(slot).unwrap(), corner);
    }
    array_push_triangle(e, array, scratch);
}

fn push_triangle(e: &mut Engine, array: u32, corners: [u32; 3]) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let size = e.mem.i32(array + 4);
    let flags = e.mem.u32(array + 8);
    let wanted = size + 1;
    let capacity = (flags & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let reserve = if wanted >= doubled { wanted } else { doubled };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(reserve as u32),
                crate::word_as(0x10u32)
            )
        );
    }
    e.mem.set_i32(array + 4, wanted);
    let slot = e.mem.u32(array).wrapping_add((size as u32) << 4);
    for (lane, corner) in corners.into_iter().enumerate() {
        e.mem
            .set_u32(slot + 4 * u32::try_from(lane).unwrap(), corner);
    }
    e.mem.set_u32(slot + 12, u32::MAX);
}

fn push_work(e: &mut Engine, this: u32, triangle: u32, corner: u32) {
    array_push_pair(e, this + 0x40, triangle, corner);
}

fn read_triangle_indices(e: &Engine, index_type: i32, record: u32, selector: i32) -> [u32; 3] {
    let second = ((selector.wrapping_add(1) << 16) >> 16) as u32;
    let third = (((selector ^ 1).wrapping_add(1) << 16) >> 16) as u32;
    match index_type {
        1 => [
            u32::from(e.mem.u8(record)),
            u32::from(e.mem.u8(record.wrapping_add(second))),
            u32::from(e.mem.u8(record.wrapping_add(third))),
        ],
        2 => [
            u32::from(e.mem.u16(record)),
            u32::from(e.mem.u16(record.wrapping_add(second.wrapping_mul(2)))),
            u32::from(e.mem.u16(record.wrapping_add(third.wrapping_mul(2)))),
        ],
        3 => [
            e.mem.u32(record),
            e.mem.u32(record.wrapping_add(second.wrapping_mul(4))),
            e.mem.u32(record.wrapping_add(third.wrapping_mul(4))),
        ],
        _ => [0, 0, 0],
    }
}

fn rebuild_welding_offsets(e: &mut Engine, me: u32) {
    let mut total = 0i32;
    if 0 < e.mem.i32(me + 0xb8) {
        let mut done = 0i32;
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xb4).wrapping_add(offset);
            e.mem.set_i32(subpart + 0x4c, total);
            total = total.wrapping_add(e.mem.i32(subpart + 0x14));
            done += 1;
            offset = offset.wrapping_add(0x60);
            if done >= e.mem.i32(me + 0xb8) {
                break;
            }
        }
    }
    let array = me + 0xcc;
    let allocator = router_allocator(e);
    if ((e.mem.u32(array + 8) & 0x3fff_ffff) as i32) < total {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(total),
                crate::word_as(2u32)
            )
        );
    }
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < total {
        let doubled = capacity.wrapping_mul(2);
        let wanted = if total >= doubled { total } else { doubled };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(2u32)
            )
        );
    }
    e.mem.set_i32(array + 4, total);
}

fn reciprocal_length_scale(e: &Engine, squared: f32) -> f32 {
    let three = e.mem.f32(0x0101_7718);
    let half = e.mem.f32(0x0101_6248);
    let zero = e.mem.f32(0x0101_1d78);
    let estimate = rsqrt_estimate(squared);
    let refined = (half * estimate) * (three - (squared * estimate) * estimate);
    if squared == zero {
        0.0
    } else {
        refined
    }
}

fn record_hint(e: &mut Engine, this: u32, triangle: u32) {
    let cell = triangle_hint_cell(e, triangle);
    e.mem.set_u32(this + 0x25c + 4 * cell, triangle);
    let flags = e.mem.u16(triangle + 0x20);
    e.mem.set_u16(triangle + 0x20, flags | 8);
}

fn refined_inverse_length(squared: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(squared);
    let step = three - (squared * estimate) * estimate;
    let value = (half * estimate) * step;
    if squared == zero {
        0.0
    } else {
        value
    }
}

fn release_array(e: &mut Engine, array: u32, element_shift: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, 0);
    if (flags as i32) >= 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff) << element_shift],
        );
    }
}

fn release_array_block(e: &mut Engine, block: u32, element_bytes: u32) {
    let allocator = memory_allocator(e);
    e.mem.set_u32(block + 4, 0);
    array_free_storage(e, allocator, block, element_bytes);
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + 8, 0x8000_0000);
    let allocator = memory_allocator(e);
    e.vcall(allocator, 8, &args![block, 0xcu32]);
}

fn release_box_buffers(e: &mut Engine, array: u32, block: u32, block_flags: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff) << 4;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    if (block_flags as i32) >= 0 {
        let bytes = (block_flags & 0x3fff_ffff) << 4;
        e.vcall(allocator, 0x10, &args![block, bytes]);
    }
}

fn release_fill_points(e: &mut Engine, s: u32) {
    let allocator = memory_allocator(e);
    let points = s + FILL_POINTS;
    e.mem.set_u32(points + 4, 0);
    array_free_storage(e, allocator, points, 16);
    e.mem.set_u32(points, 0);
    e.mem.set_u32(points + 8, 0x8000_0000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_6940,
        crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(s + 0x17c))
    );
}

fn release_obb_buffers(e: &mut Engine, s: u32) {
    let array = s + 0xc;
    let geometry = s + 0x24;
    let saved = e.mem.u32(s + 0x18);
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, saved);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff) << 4;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array + 8, 0x8000_0000);
    e.mem.set_u32(array, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_e530,
        crate::havok::convex_vertices_shape::hk_geometry_destructor(e, crate::word_as(geometry))
    );
}

fn remove_loop_entry(e: &mut Engine, list: u32, index: u32) {
    let size = e.mem.u32(list + 4).wrapping_sub(1);
    e.mem.set_u32(list + 4, size);
    if size != index {
        let data = e.mem.u32(list);
        let moved = e.mem.u32(data + 4 * size);
        e.mem.set_u32(data + 4 * index, moved);
    }
}

fn report_message(e: &mut Engine, pieces: &[ReportPiece], line: u32) {
    e.with_stack(0x220, |e, frame| {
        let object = frame.addr();
        let buffer = frame.addr() + 0x10;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(
                e,
                crate::word_as(object),
                crate::word_as(buffer),
                0x200u32
            )
        );
        let mut stream = object;
        for piece in pieces {
            stream = match piece {
                ReportPiece::Text(text) => engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(stream),
                        crate::word_as(*text)
                    )
                )
                .addr(),
                ReportPiece::Float(bits) => e
                    .call(STRING_BUFFER_APPEND_FLOAT, &args![stream, *bits])
                    .u32(),
                ReportPiece::Int(value) => e
                    .call(STRING_BUFFER_APPEND_INT, &args![stream, *value])
                    .u32(),
            };
        }
        let reporter = e.mem.u32(ERROR_REPORTER);
        e.vcall(
            reporter,
            0x0c,
            &args![0u32, 0xffff_ffffu32, buffer, MESH_SOURCE_FILE, line],
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, crate::word_as(object))
        );
    });
}

fn reserve_for(e: &mut Engine, allocator: u32, array: u32, wanted: i32, element_size: u32) {
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let grown = if wanted < doubled { doubled } else { wanted };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(grown),
                crate::word_as(element_size)
            )
        );
    }
}

fn reset_local_pairs(e: &mut Engine, array: u32) {
    let allocator = memory_allocator(e);
    e.mem.set_u32(array + 4, 0);
    array_free_storage(e, allocator, array, 8);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn ring_at(e: &Engine, rings: u32, index: i32) -> u32 {
    e.mem.u32(
        e.mem
            .u32(rings)
            .wrapping_add((index as u32).wrapping_mul(4)),
    )
}

fn ring_entry(e: &Engine, ring: u32, index: i32) -> u32 {
    e.mem
        .u32(ring)
        .wrapping_add((index as u32).wrapping_mul(0x40))
}

fn ring_entry_vertex(e: &Engine, entry: u32) -> u32 {
    let triangle = e.mem.u32(entry);
    let corner = e.mem.u32(entry + 4);
    e.mem.u32(
        triangle
            .wrapping_add(TRIANGLE_VERTEX_0)
            .wrapping_add(corner.wrapping_mul(4)),
    )
}

fn ring_vertex_of(e: &Engine, vertices: u32, local_vertex: u32) -> u32 {
    let index = e.mem.u32(local_vertex + 0x10) >> 1;
    e.mem
        .u32(e.mem.u32(vertices).wrapping_add(index.wrapping_mul(4)))
}

fn rotate_c9(v: Vec4) -> Vec4 {
    geometry_shufps(v, v, 0xc9)
}

fn rotate_d2(v: Vec4) -> Vec4 {
    geometry_shufps(v, v, 0xd2)
}

fn rotation_from(e: &mut Engine, scratch: u32, up: Vec4, direction: Vec4) -> [Vec4; 3] {
    let dot = sum3(mul(up, direction));
    let limit = e.mem.f64(NEARLY_ONE_D);
    if f64::from(x87_quiet(dot).abs()) < limit {
        let axis = normalised(e, cross(up, direction));
        store4(e, scratch + 0x10, axis);
        let angle = to_float(engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_4a70, crate::havok::maths::acos(e, crate::word_as(dot)); registers dot).f64());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                crate::word_as(scratch),
                crate::word_as(scratch + 0x10),
                crate::word_as(angle)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(scratch + 0x20),
                crate::word_as(scratch)
            )
        );
        [0, 1, 2].map(|row| load4(e, scratch + 0x20 + 0x10 * row))
    } else {
        IDENTITY_ROWS
    }
}

fn round_half_away(e: &mut Engine, bits: u32) -> i32 {
    let value = x87_load32(bits);
    let half = e.mem.f64(0x0101_1588);
    let adjusted = if parity_even(fcom_ah(value, 0.0) & 5) {
        x87_add(value, half)
    } else {
        x87_sub(value, half)
    };
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, adjusted)
    ))
    .i32()
}

fn rounded(value: f64) -> f64 {
    f64::from(to_float(value))
}

fn scale_rows(e: &mut Engine, matrix: u32, factor: f32) {
    e.with_stack(0x10, |e, vector| {
        store4(e, vector.addr(), [factor, 0.0, 0.0, 0.0]);
        e.call(MATRIX_SCALE, &args![matrix, vector]);
    });
}

fn scaled(v: Vec4, scale: f32) -> Vec4 {
    zip_with([scale; 4], v, |s, c| s * c)
}

fn set_array_of_arrays_size(e: &mut Engine, array: u32, count: i32) {
    let allocator = memory_allocator(e);
    let delta = count.wrapping_sub(e.mem.i32(array + 4));
    array_reserve_for_append(e, allocator, array, delta, 12);
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    let excess = size.wrapping_sub(count);
    let mut element = data.wrapping_add((count as u32).wrapping_mul(12));

    for _ in 0..excess.max(0) {
        let allocator = memory_allocator(e);
        e.mem.set_u32(element + 4, 0);
        array_free_storage(e, allocator, element, 8);
        e.mem.set_u32(element, 0);
        e.mem.set_u32(element + 8, 0x8000_0000);
        element = element.wrapping_add(12);
    }
    let size = e.mem.i32(array + 4);
    let missing = count.wrapping_sub(size);
    let mut element = e
        .mem
        .u32(array)
        .wrapping_add((size as u32).wrapping_mul(12));
    for _ in 0..missing.max(0) {
        if element != 0 {
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + 4, 0);
            e.mem.set_u32(element + 8, 0x8000_0000);
        }
        element = element.wrapping_add(12);
    }
    e.mem.set_i32(array + 4, count);
}

fn set_edge_mark(e: &mut Engine, triangle: u32, edge: u32) {
    let flags = u32::from(e.mem.u16(triangle + 0x20));
    let bit = 1u32.wrapping_shl(edge);
    e.mem.set_u16(
        triangle + 0x20,
        u16::try_from((((bit | flags) ^ flags) & 7) ^ flags).unwrap(),
    );
}

fn set_word_array_size(e: &mut Engine, array: u32, count: i32, fill: u32) {
    let allocator = memory_allocator(e);
    let delta = count.wrapping_sub(e.mem.i32(array + 4));
    array_reserve_for_append(e, allocator, array, delta, 4);
    let size = e.mem.i32(array + 4);
    let first = e.mem.u32(array).wrapping_add((size as u32).wrapping_mul(4));
    for word in 0..count.wrapping_sub(size).max(0) as u32 {
        e.mem.set_u32(first.wrapping_add(4 * word), fill);
    }
    e.mem.set_i32(array + 4, count);
}

fn shift_to_centre(e: &mut Engine, a: u32, p: f64, m: u32) {
    let (fadd, fsub, fmul) = (x87_add, x87_sub, x87_mul);
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let mem = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    let square = |e: &Engine, addr: u32| fmul(ld(e, addr), ld(e, addr));
    let sum = fadd(square(e, a + 8), square(e, a + 4));
    store(e, m, fsub(ld(e, m), fmul(sum, p)));
    let sum = fadd(square(e, a + 8), square(e, a));
    store(e, m + 0x14, fsub(mem(e, m + 0x14), fmul(sum, p)));
    let sum = fadd(square(e, a + 4), square(e, a));
    store(e, m + 0x28, fsub(mem(e, m + 0x28), fmul(sum, p)));
    let product = fmul(fmul(ld(e, a), p), mem(e, a + 4));
    let xy = rounded(fadd(product, mem(e, m + 4)));
    store(e, m + 4, xy);
    store(e, m + 0x10, xy);
    let product = fmul(fmul(p, mem(e, a + 4)), mem(e, a + 8));
    let yz = rounded(fadd(product, mem(e, m + 0x18)));
    store(e, m + 0x18, yz);
    store(e, m + 0x24, yz);
    let product = fmul(fmul(p, mem(e, a + 8)), mem(e, a));
    let zx = rounded(fadd(product, mem(e, m + 0x20)));
    store(e, m + 0x20, zx);
    store(e, m + 8, zx);
}

fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}

fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}

fn split_key(bits: u32, key: u32) -> (u32, u32) {
    (
        (key & 0x7fff_ffff) >> (32u32.wrapping_sub(bits) & 31),
        (0xffff_ffffu32 >> (bits & 31)) & key,
    )
}

fn squared_distance(a: Vec4, b: Vec4) -> f32 {
    let difference = sub4(a, b);
    sum_of_three(mul4(difference, difference))
}

fn static_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebf0) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebf0);
        e.mem.set_u32(0x0126_ebf0, guard | 1);
        e.mem.set_u32(0x0126_ebe8, 0);
        e.mem.set_u32(0x0126_ebec, 0);
    }
    (e.mem.u32(0x0126_ebe8), e.mem.u32(0x0126_ebec))
}

fn store(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_f32(addr, to_float(value));
}

fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * u32::try_from(lane).unwrap(), value);
    }
}

fn store_center_and_extents(e: &mut Engine, shape: u32, low: Vec4, high: Vec4) {
    let factors = load4(e, HALF_FACTORS);
    let center = extended_zip_with(
        extended_zip_with(high, low, |h, l| h + l),
        factors,
        |s, f| s * f,
    );
    store4(e, shape + 0xa0, center);
    let extents = extended_zip_with(
        extended_zip_with(high, low, |h, l| h - l),
        factors,
        |s, f| s * f,
    );
    store4(e, shape + 0x90, extents);
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn subtract_record(e: &mut Engine, outer: u32, hollow: u32, out: u32) {
    zero_vector(e, out + CENTRE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_cd00,
        crate::havok::character_controller::fn_00c6cd00(
            e,
            crate::word_as(out + INERTIA),
            crate::word_as(outer + INERTIA)
        )
    );
    e.call(MATRIX_SUB, &args![out + INERTIA, hollow + INERTIA]);
    store(
        e,
        out + MASS,
        load(e, outer + MASS) - load(e, hollow + MASS),
    );
    store(
        e,
        out + VOLUME,
        load(e, outer + VOLUME) - load(e, hollow + VOLUME),
    );
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}

fn take_edge_mark(e: &mut Engine, triangle: u32, edge: u32) -> bool {
    let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
    let to = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
    let (owner, owner_edge) = edge_mark_owner(e, triangle, edge, from, to);
    let marked = edge_is_marked(e, owner, owner_edge);
    if marked {
        clear_edge_mark(e, owner, owner_edge);
    }
    marked
}

fn take_over_link(e: &mut Engine, triangle: u32, link_slot: u32, old_link: u32, back_edge: u32) {
    let edge = old_link & 3;
    let neighbour = old_link & 0xffff_fffc;
    e.mem.set_u32(
        triangle + TRIANGLE_LINK_0 + 4 * link_slot,
        neighbour.wrapping_add(edge),
    );
    if neighbour != 0 {
        e.mem.set_u32(
            neighbour + TRIANGLE_LINK_0 + 4 * edge,
            triangle.wrapping_add(back_edge),
        );
    }
}

fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}

fn translation_differs(e: &Engine, vector: u32) -> bool {
    let tolerance = e.mem.f32(TOLERANCE);
    (0..3).any(|lane| {
        let difference = e.mem.f32(vector + 4 * lane) - e.mem.f32(ZERO_TRANSLATION + 4 * lane);
        let magnitude =
            f32::from_bits(difference.to_bits() & e.mem.u32(EXTENDED_ABS_MASK + 4 * lane));
        !matches!(
            magnitude.partial_cmp(&tolerance),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        )
    })
}

fn triangle_cross_length(e: &Engine, triangle: u32) -> f32 {
    let v0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
    let p0 = load4(e, v0 + VERTEX_POSITION);
    let v1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
    let p1 = load4(e, v1 + VERTEX_POSITION);
    let v2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
    let p2 = load4(e, v2 + VERTEX_POSITION);
    let cross = cross_ps(sub4(p1, p0), sub4(p2, p0));
    sum_of_three(mul4(cross, cross)).sqrt()
}

fn triangle_hint_cell(e: &Engine, triangle: u32) -> u32 {
    let third = |sum: i32| -> i32 {
        let high = ((i64::from(sum) * 0x5555_5556) >> 32) as i32;
        high.wrapping_add(((high as u32) >> 31) as i32)
    };
    let vertex = |slot: u32| e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    let sum = |offset: u32| {
        e.mem
            .i32(vertex(0) + offset)
            .wrapping_add(e.mem.i32(vertex(1) + offset))
            .wrapping_add(e.mem.i32(vertex(2) + offset))
    };
    let y = (third(sum(0xc)) >> 11).wrapping_shl(4);
    let x = third(sum(8)) >> 11;
    y.wrapping_add(x) as u32
}

fn try_flip_ring_edge(e: &mut Engine, triangle: u32, corner: u32, pass: &mut i32) -> bool {
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
    if link & 0xffff_fffc == 0 {
        return false;
    }
    let vertex_a = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
    let vertex_b = e
        .mem
        .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
    let (owner, owner_edge) = if vertex_not_above(e, vertex_a, vertex_b) {
        (triangle, corner)
    } else {
        (link & 0xffff_fffc, link & 3)
    };
    if edge_is_marked(e, owner, owner_edge) {
        return false;
    }
    let previous = previous_corner(corner);
    let edge = link & 3;
    let neighbour = link & 0xffff_fffc;
    let apex_slot = previous_corner(edge);
    let vertex_o = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * apex_slot);
    let vertex_p = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
    let (ox, oy) = (e.mem.i32(vertex_o + 8), e.mem.i32(vertex_o + 0xc));
    if orientation(e, vertex_p, vertex_a, ox, oy) <= 0 {
        return false;
    }
    let neighbour_b = e.mem.u32(neighbour + TRIANGLE_VERTEX_0 + 4 * edge);
    let (px, py) = (e.mem.i32(vertex_p + 8), e.mem.i32(vertex_p + 0xc));
    if orientation(e, vertex_o, neighbour_b, px, py) <= 0 {
        return false;
    }
    apply_edge_flip(e, triangle, corner);
    *pass = -1;
    true
}

fn unlink_from_pool(e: &mut Engine, pool: u32, element: u32) {
    let next = e.mem.u32(element + ELEMENT_NEXT);
    let previous = e.mem.u32(element + ELEMENT_PREVIOUS);
    if next != 0 {
        e.mem.set_u32(next + ELEMENT_PREVIOUS, previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous + ELEMENT_NEXT, next);
    } else {
        e.mem.set_u32(pool + POOL_HEAD, next);
    }
    let count = e.mem.u32(pool + POOL_COUNT);
    e.mem.set_u32(pool + POOL_COUNT, count.wrapping_sub(1));
}

fn vertex_not_above(e: &Engine, from: u32, to: u32) -> bool {
    let (from_x, to_x) = (e.mem.i32(from + 8), e.mem.i32(to + 8));
    if from_x != to_x {
        return from_x < to_x;
    }
    e.mem.i32(from + 0xc) <= e.mem.i32(to + 0xc)
}

fn write_symmetric(e: &mut Engine, rows: u32, diagonal: [f64; 3], pairs: [f64; 3]) {
    let [xx, yy, zz] = diagonal;
    let [xy, xz, yz] = pairs;
    for (row, values) in [[xx, xy, xz], [xy, yy, yz], [xz, yz, zz]]
        .into_iter()
        .enumerate()
    {
        store4(e, rows + 0x10 * u32::try_from(row).unwrap(), [0.0; 4]);
        for (lane, value) in values.into_iter().enumerate() {
            store(
                e,
                rows + 0x10 * u32::try_from(row).unwrap() + 4 * u32::try_from(lane).unwrap(),
                value,
            );
        }
    }
}

fn x87_product(a: f32, b: f32) -> f32 {
    to_float(x87_mul(f64::from(x87_quiet(a)), x87_m32(b.to_bits())))
}

fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::try_from(bits >> 63).unwrap() << 31;
        let payload = u32::try_from((bits >> 29) & 0x007f_ffff).unwrap();
        f32::from_bits(sign | 0x7f80_0000 | 0x0040_0000 | payload)
    } else {
        to_float(value)
    }
}

fn zero_vector(e: &mut Engine, addr: u32) {
    store4(e, addr, [0.0; 4]);
}

// Typed from 00cebaf0
pub fn hkp_inertia_tensor_computer_compute_box_volume_mass_properties(
    e: &mut Engine,
    half_extents: Ptr,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 {
        return 1;
    }
    let (h, out) = (half_extents.addr(), out.addr());
    let [x, y, z] = [0, 4, 8].map(|offset| f64::from(x87_quiet(e.mem.f32(h + offset))));
    let m = rounded(x87_mul(e.mem.f64(INERTIA_THIRD), f64::from(mass)));
    for row in 0..3 {
        zero_vector(e, out + INERTIA + 0x10 * row);
    }
    zero_vector(e, out + CENTRE);

    let (fadd, fmul) = (x87_add, x87_mul);
    store(e, out + 0x20, fmul(fadd(fmul(y, y), fmul(z, z)), m));
    store(e, out + 0x34, fmul(fadd(fmul(z, z), fmul(x, x)), m));
    store(e, out + 0x48, fmul(fadd(fmul(y, y), fmul(x, x)), m));
    let eight = e.mem.f64(EIGHT);
    store(e, out + VOLUME, fmul(fmul(z, fmul(y, x)), eight));
    e.mem.set_f32(out + MASS, x87_quiet(mass));
    0
}

// Typed from 00cebbb0
pub fn hkp_inertia_tensor_computer_compute_convex_hull_mass_properties(
    e: &mut Engine,
    source: Ptr,
    radius: f32,
    out: Ptr,
) -> u32 {
    let (source, out) = (source.addr(), out.addr());
    e.with_stack(0x90, |e, frame| {
        let hull = frame.addr();
        let config = hull + 0x40;
        let vector = hull + 0x70;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6ca0,
            crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(hull))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4d40,
            crate::havok::components::hkgp_convex_hull_build_config_build_config(
                e,
                crate::word_as(config)
            )
        );
        e.mem.set_u8(config, 1);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            INERTIA_HULL_BUILD,
            crate::havok::convex_hulls::build_from_strided_points(
                e,
                crate::word_as(hull),
                crate::word_as(source),
                crate::word_as(config)
            )
        );
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4e10,
            crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull))
        ))
        .u32()
            == u32::MAX
        {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6940,
                crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
            );
            return 1;
        }
        let mut margin = to_float(f64::from(e.global::<f32>(MARGIN_SEED)) / e.mem.f64(FIVE_D));
        let mut surplus = 0.0f32;
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4e10,
            crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull))
        ))
        .u32()
            == 3
        {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_62f0,
                crate::havok::operations::hkgp_convex_hull_build_mass_properties(
                    e,
                    crate::word_as(hull)
                )
            );
            if 0.0 < radius {
                let area = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    HULL_SURFACE_AREA,
                    crate::havok::convex_hulls::get_surface_area(e, crate::word_as(hull))
                ))
                .f64();
                let r = f64::from(radius);
                let shell = to_float(area * r);
                let ball = r * ((r * e.mem.f64(FOUR_PI_D)) * r);
                surplus = to_float(f64::from(shell) + ball / e.mem.f64(THREE_D));
            }
        }
        loop {
            let rebuild = if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_4e10,
                crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull))
            ))
            .u32()
                == 3
            {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    INERTIA_HULL_VOLUME,
                    crate::havok::convex_hulls::get_volume(e, crate::word_as(hull))
                ))
                .f64()
                    < e.mem.f64(MINIMUM_VOLUME_D)
            } else {
                true
            };
            if !rebuild {
                break;
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                INERTIA_HULL_BUILD,
                crate::havok::convex_hulls::build_from_strided_points(
                    e,
                    crate::word_as(hull),
                    crate::word_as(source),
                    crate::word_as(config)
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                HULL_EXPAND,
                crate::havok::convex_hulls::expand_by_planar_margin(
                    e,
                    crate::word_as(hull),
                    crate::word_as(margin)
                )
            );
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_4e10,
                crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull))
            ))
            .u32()
                == 3
            {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d7_62f0,
                    crate::havok::operations::hkgp_convex_hull_build_mass_properties(
                        e,
                        crate::word_as(hull)
                    )
                );
            }
            margin = to_float(f64::from(margin) + f64::from(margin));
        }
        let centre = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            HULL_CENTRE,
            crate::havok::convex_hulls::mass_block_at_150(e, crate::word_as(hull))
        ))
        .u32();
        inertia_copy_vec(e, centre, out + CENTRE);
        let rows = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            HULL_ROWS,
            crate::havok::convex_hulls::mass_block_at_170(e, crate::word_as(hull))
        ))
        .u32();
        for row in 0..3 {
            inertia_copy_vec(e, rows + 0x10 * row, out + INERTIA + 0x10 * row);
        }
        let volume = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            INERTIA_HULL_VOLUME,
            crate::havok::convex_hulls::get_volume(e, crate::word_as(hull))
        ))
        .f64();
        let total = to_float(volume + f64::from(surplus));
        e.mem.set_f32(out + VOLUME, total);
        e.mem.set_f32(out + MASS, 1.0);
        if 0.0 < total && 0.0 < surplus {
            let factor = to_float(f64::from(surplus) / f64::from(total) + e.mem.f64(ONE_D));
            store4(e, vector, [factor, 0.0, 0.0, 0.0]);
            e.call(MATRIX_SCALE, &args![out + INERTIA, vector]);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6940,
            crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
        );
        0
    })
}

// Typed from 00cebe80
pub fn hkp_inertia_tensor_computer_shift_inertia_to_com(
    e: &mut Engine,
    offset: Ptr,
    mass: f32,
    inertia: Ptr,
) {
    shift_to_centre(e, offset.addr(), x87_load32(mass.to_bits()), inertia.addr());
}

// Typed from 00cebf30
pub fn apply_parallel_axis_shift(e: &mut Engine, offset: Ptr, mass: f32, inertia: Ptr) {
    let (a, m) = (offset.addr(), inertia.addr());
    let (fadd, fsub, fmul) = (x87_add, x87_sub, x87_mul);
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let mem = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    let square = |e: &Engine, addr: u32| fmul(ld(e, addr), ld(e, addr));
    let p = x87_load32(mass.to_bits());
    let sum = fadd(square(e, a + 8), square(e, a + 4));
    store(e, m, fadd(fmul(sum, p), ld(e, m)));
    let sum = fadd(square(e, a + 8), square(e, a));
    store(e, m + 0x14, fadd(fmul(sum, p), mem(e, m + 0x14)));
    let sum = fadd(square(e, a + 4), square(e, a));
    store(e, m + 0x28, fadd(fmul(sum, p), mem(e, m + 0x28)));
    let product = fmul(fmul(ld(e, a), p), mem(e, a + 4));
    let xy = rounded(fsub(ld(e, m + 4), product));
    store(e, m + 4, xy);
    store(e, m + 0x10, xy);
    let product = fmul(fmul(ld(e, a + 4), p), mem(e, a + 8));
    let yz = rounded(fsub(ld(e, m + 0x18), product));
    store(e, m + 0x18, yz);
    store(e, m + 0x24, yz);
    let product = fmul(fmul(p, ld(e, a + 8)), ld(e, a));
    let zx = rounded(fsub(mem(e, m + 0x20), product));
    store(e, m + 0x20, zx);
    store(e, m + 8, zx);
}

// Typed from 00cec000
pub fn internal_inertia_tensor_computer_comp_projection_integrals(
    e: &mut Engine,
    this: Ptr,
    vertices: Ptr,
) {
    let (t, v) = (this.addr(), vertices.addr());
    for offset in (0xc..=0x30).step_by(4) {
        store(e, t + offset, 0.0);
    }
    let (index_a, index_b) = (e.mem.u32(t), e.mem.u32(t + 4));
    let (mut at_a, mut at_b) = (
        v.wrapping_add(index_a.wrapping_mul(4)),
        v.wrapping_add(index_b.wrapping_mul(4)),
    );
    let three = e.mem.f64(THREE_D);
    let four = e.mem.f64(FOUR_D);
    for corner in 1..=3u32 {
        let (a0, b0) = (load(e, at_a), load(e, at_b));
        let next = (corner % 3) * 4;
        let a1 = load(
            e,
            v.wrapping_add(index_a.wrapping_add(next).wrapping_mul(4)),
        );
        let b1 = load(
            e,
            v.wrapping_add(index_b.wrapping_add(next).wrapping_mul(4)),
        );
        let da = rounded(a1 - a0);
        let db = rounded(b1 - b0);
        let a_sq = rounded(a0 * a0);
        let a_cu = rounded(a_sq * a0);
        let b_sq = rounded(b0 * b0);
        let b_cu = rounded(b_sq * b0);
        let a1_sq = rounded(a1 * a1);
        let b1_sq = rounded(b1 * b1);
        let b1_cu = rounded(b1_sq * b1);
        let sum_a = rounded(a1 + a0);
        let ca = rounded(sum_a * a1 + a_sq);
        let ka = rounded(ca * a1 + a_cu);
        let cb = rounded((b1 + b0) * b1 + b_sq);
        let kb = rounded(cb * b1 + b_cu);
        let two = (a1 + a1) * a0;
        let pa = rounded((two + a1_sq * three) + a_sq);
        let pb = rounded(three * a_sq + (a1_sq + two));
        accumulate(e, t + 0xc, sum_a * db);
        accumulate(e, t + 0x10, ca * db);
        accumulate(e, t + 0x18, ka * db);
        let a_4 = rounded(a_cu * a0);
        let la = rounded(ka * a1 + a_4);
        accumulate(e, t + 0x24, la * db);
        accumulate(e, t + 0x14, cb * da);
        accumulate(e, t + 0x20, kb * da);
        let b_4 = rounded(b_cu * b0);
        let lb = rounded(kb * b1 + b_4);
        accumulate(e, t + 0x30, lb * da);
        accumulate(e, t + 0x1c, db * (pa * b1 + pb * b0));
        let a1_cu = rounded(a1_sq * a1);
        let qa = rounded(four * a1_cu + pa * a0);
        let qb = rounded(pb * a1 + a_cu * four);
        accumulate(e, t + 0x28, (qa * b1 + qb * b0) * db);
        let x = (b1_sq * three) * b0;
        let s = four * b1_cu + x;
        let s2 = s + (b1 + b1) * b_sq;
        let sb = rounded(s2 + b_cu);
        let w = (b1_sq + b1_sq) * b0 + b1_cu;
        let z = ((three * b1) * b_sq + w) + b_cu * four;
        let tb = rounded(z);
        accumulate(e, t + 0x2c, (a1 * sb + a0 * tb) * da);
        at_a = at_a.wrapping_add(0x10);
        at_b = at_b.wrapping_add(0x10);
    }
    let half = e.mem.f64(HALF_D);
    store(e, t + 0xc, load(e, t + 0xc) * half);
    for (offset, divisor) in PROJECTION_DIVISORS {
        let divisor = e.mem.f64(divisor);
        store(e, t + offset, load(e, t + offset) / divisor);
    }
}

// Typed from 00cec3d0
pub fn internal_inertia_tensor_computer_comp_face_integrals(
    e: &mut Engine,
    this: Ptr,
    vertices: Ptr,
    normal: Ptr,
) {
    typed_call!(crate::havok::FAMILY, 0x00ce_c000, crate::havok::mesh_geometry::internal_inertia_tensor_computer_comp_projection_integrals(e, this, vertices); inline);
    let (t, v, n) = (this.addr(), vertices.addr(), normal.addr());
    let [n0, n1, n2] = [0, 4, 8].map(|offset| load(e, n + offset));
    let [v0, v1, v2] = [0, 4, 8].map(|offset| load(e, v + offset));
    let w = rounded(((-n0 * v0) - (v1 * n1)) - (v2 * n2));
    let (index_a, index_b, index_c) = (e.mem.u32(t), e.mem.u32(t + 4), e.mem.u32(t + 8));
    let component = |e: &Engine, index: u32| load(e, n.wrapping_add(index.wrapping_mul(4)));
    let n_c = component(e, index_c);
    let n_b = component(e, index_b);
    let n_a = component(e, index_a);
    let k = rounded(1.0 / n_c);
    let k2 = rounded(k * k);
    let k3 = rounded(k2 * k);
    let [p1, pa, pb, paa, pab, pbb, paaa, paab, pabb, pbbb] =
        [0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30].map(|o| load(e, t + o));
    let c2 = e.mem.f64(TWO_D);
    let c3 = e.mem.f64(THREE_D);
    store(e, t + 0x34, pa * k);
    store(e, t + 0x38, pb * k);
    let p1w = w * p1;
    let negative_k2 = -k2;
    store(e, t + 0x3c, ((n_b * pb + n_a * pa) + p1w) * negative_k2);
    store(e, t + 0x40, paa * k);
    store(e, t + 0x44, pbb * k);
    let a_sq = rounded(n_a * n_a);
    let b_sq = rounded(n_b * n_b);
    let quadratic = (((n_a * c2) * n_b) * pab + a_sq * paa) + b_sq * pbb;
    let linear = n_b * pb + n_a * pa;
    store(e, t + 0x48, (quadratic + ((linear * c2 + p1w) * w)) * k3);
    store(e, t + 0x4c, k * paaa);
    store(e, t + 0x50, k * pbbb);
    let a_cu = rounded((n_a * n_a) * n_a);
    let b_cu = rounded((n_b * n_b) * n_b);
    let mut cubic = ((a_sq * c3) * n_b) * paab + a_cu * paaa;
    cubic += ((n_a * c3) * b_sq) * pabb;
    cubic += b_cu * pbbb;
    cubic += (((((n_a * c2) * n_b) * pab) + a_sq * paa) + b_sq * pbb) * (w * c3);
    cubic += (p1w + linear * c3) * (w * w);
    let k4 = rounded(k3 * k);
    store(e, t + 0x54, cubic * -k4);
    store(e, t + 0x58, k * paab);
    store(
        e,
        t + 0x5c,
        ((n_b * pbbb + n_a * pabb) + pbb * w) * negative_k2,
    );
    let mixed = (a_sq * paaa + ((n_a * c2) * n_b) * paab) + b_sq * pabb;
    let mixed = mixed + (((n_a * paa + pab * n_b) * c2 + pa * w) * w);
    store(e, t + 0x60, k3 * mixed);
}

// Typed from 00cec6b0
pub fn internal_inertia_tensor_computer_compute_inertial_tensor_internal(
    e: &mut Engine,
    this: Ptr,
    mass: f32,
    density: f32,
    center_of_mass: Ptr,
    inertia: Ptr,
) {
    let (t, com, m) = (this.addr(), center_of_mass.addr(), inertia.addr());
    let (fadd, fmul) = (x87_add, x87_mul);
    let ld = |e: &Engine, addr: u32| x87_load32(e.mem.u32(addr));
    let mem = |e: &Engine, addr: u32| x87_m32(e.mem.u32(addr));
    for lane in 0..3 {
        let quotient = x87_div(ld(e, t + 0x68 + 4 * lane), mem(e, t + 0x64));
        store(e, com + 4 * lane, quotient);
    }
    let rho = x87_load32(density.to_bits());
    store(e, m, fmul(fadd(ld(e, t + 0x7c), mem(e, t + 0x78)), rho));
    store(
        e,
        m + 0x14,
        fmul(fadd(ld(e, t + 0x7c), mem(e, t + 0x74)), rho),
    );
    store(
        e,
        m + 0x28,
        fmul(fadd(ld(e, t + 0x78), mem(e, t + 0x74)), rho),
    );

    let negative = rounded(-rho);
    let xy = rounded(fmul(ld(e, t + 0x80), negative));
    store(e, m + 4, xy);
    store(e, m + 0x10, xy);
    let yz = rounded(fmul(ld(e, t + 0x84), negative));
    store(e, m + 0x18, yz);
    store(e, m + 0x24, yz);
    let zx = rounded(fmul(negative, mem(e, t + 0x88)));
    store(e, m + 0x20, zx);
    store(e, m + 8, zx);
    shift_to_centre(e, com, x87_load32(mass.to_bits()), m);
}

// Typed from 00cec7f0
pub fn internal_inertia_tensor_computer_comp_geometry_aabb(
    e: &mut Engine,
    vertices: Ptr,
    count: i32,
    center: Ptr,
    extent: Ptr,
) {
    zero_vector(e, center.addr());
    zero_vector(e, extent.addr());
    let large = e.mem.u32(LARGE_FLOAT);
    let sign = load_bits(e, SIGN_MASK);
    let mut minimum: Vec4 = [f32::from_bits(large); 4];
    let mut maximum: Vec4 = std::array::from_fn(|lane| f32::from_bits(sign[lane] ^ large));
    for index in 0..count.max(0) as u32 {
        let vector = load4(e, vertices.addr().wrapping_add(0x10 * index));
        minimum = std::array::from_fn(|lane| minps(vector[lane], minimum[lane]));
        maximum = std::array::from_fn(|lane| maxps(vector[lane], maximum[lane]));
    }
    if count == 0 {
        return;
    }
    let half: f32 = e.global(HALF_F32);
    let ones = load4(e, AABB_ONES);
    let middle: Vec4 =
        std::array::from_fn(|lane| (ones[lane] - half) * minimum[lane] + half * maximum[lane]);
    store4(e, center.addr(), middle);
    let size: Vec4 = std::array::from_fn(|lane| maximum[lane] - minimum[lane]);
    store4(e, extent.addr(), size);
}

// Typed from 00cec880
pub fn diagonalize_symmetric_matrix(e: &mut Engine, matrix: Ptr, out: Ptr) {
    let (m, o) = (matrix.addr(), out.addr());
    for row in 0..3 {
        zero_vector(e, o + 0x10 * row);
    }
    for diagonal in [0, 0x14, 0x28] {
        e.mem.set_f32(o + diagonal, 1.0);
    }
    let one = e.mem.f64(ONE_D);
    for _ in 0..5 {
        let square = |e: &Engine, offset: u32| rounded(load(e, m + offset) * load(e, m + offset));
        let (mut best, mut p, mut q) = (square(e, 4), 0u32, 1u32);
        let second = square(e, 8);
        if best < second {
            best = second;
            q = 2;
        }
        let third = square(e, 0x18);
        if best < third {
            best = third;
            p = 1;
            q = 2;
        }
        let threshold = f64::from(e.global::<f32>(JACOBI_THRESHOLD));
        if threshold > best {
            break;
        }
        let diagonal_q = load(e, m + q * 20);
        let diagonal_p = load(e, m + p * 20);
        let off_diagonal = load(e, m + (p + 4 * q) * 4);
        let theta = rounded((diagonal_q - diagonal_p) / (off_diagonal + off_diagonal));
        let sign = if theta > 0.0 {
            1.0
        } else {
            f64::from(e.global::<f32>(MINUS_ONE_F32))
        };
        let root = rounded(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, rounded(theta * theta + one))
        ));
        let tangent = rounded(sign / (root + rounded(theta.abs())));
        let hypotenuse = rounded(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, rounded(tangent * tangent + one))
        ));
        let cosine = rounded(1.0 / hypotenuse);
        let sine = rounded(cosine * tangent);
        e.with_stack(0x60, |e, locals| {
            let (g, h) = (locals.addr(), locals.addr() + 0x30);
            for row in 0..3 {
                zero_vector(e, g + 0x10 * row);
            }
            for diagonal in [0, 0x14, 0x28] {
                e.mem.set_f32(g + diagonal, 1.0);
            }
            store(e, g + p * 20, cosine);
            store(e, g + q * 20, cosine);
            store(e, g + (q * 4 + p) * 4, -sine);
            store(e, g + (p * 4 + q) * 4, sine);
            e.call(MATRIX_SET_MUL, &args![h, g, m]);
            store(e, g + (q * 4 + p) * 4, sine);
            store(e, g + (p * 4 + q) * 4, -sine);
            e.call(MATRIX_SET_MUL, &args![m, h, g]);
            e.call(MATRIX_SET_MUL, &args![h, o, g]);
            for row in 0..3 {
                inertia_copy_vec(e, h + 0x10 * row, o + 0x10 * row);
            }
        });
    }
    let row0 = normalised(e, load4(e, o));
    store4(e, o, row0);
    let row1 = normalised(e, cross(load4(e, o + 0x20), row0));
    store4(e, o + 0x10, row1);
    let row2 = normalised(e, cross(row0, row1));
    store4(e, o + 0x20, row2);
}

// Typed from 00cece50
pub fn hkp_inertia_tensor_computer_compute_box_surface_mass_properties(
    e: &mut Engine,
    half_extents: Ptr,
    mass: f32,
    thickness: f32,
    out: Ptr,
) -> u32 {
    let h = half_extents.addr();
    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.f32(h + offset));
    let fits = thickness < x && y > thickness && z > thickness;
    if mass <= 0.0 || !fits || thickness <= 0.0 {
        return 1;
    }
    let out = out.addr();
    let reduce = |half: f32| to_float(f64::from(half) - f64::from(thickness));
    let inner = [reduce(x), reduce(y), reduce(z)];
    let eight = e.mem.f64(EIGHT);
    let outer_volume = to_float(((f64::from(x) * eight) * f64::from(y)) * f64::from(z));
    let inner_volume =
        to_float(((eight * f64::from(inner[0])) * f64::from(inner[1])) * f64::from(inner[2]));
    e.with_stack(0xd0, |e, frame| {
        let (inner_extents, outer, hollow) =
            (frame.addr(), frame.addr() + 0x10, frame.addr() + 0x60);
        store4(e, inner_extents, [inner[0], inner[1], inner[2], 0.0]);
        typed_call!(crate::havok::FAMILY, 0x00ce_baf0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(e,
            half_extents,
            outer_volume,
            Ptr::new(outer)); inline);
        typed_call!(crate::havok::FAMILY, 0x00ce_baf0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(e,
            Ptr::new(inner_extents),
            inner_volume,
            Ptr::new(hollow)); inline);
        subtract_record(e, outer, hollow, out);
        let scale = to_float(f64::from(mass) / (f64::from(outer_volume) - f64::from(inner_volume)));
        {let parameters=args![Ptr::<()>::new(out), scale]; e.inline_helper().call(0x00ce_bfd0,&parameters);};
    });
    0
}

// Typed from 00ced090
pub fn hkp_inertia_tensor_computer_combine_mass_properties(
    e: &mut Engine,
    list: Ptr,
    out: Ptr,
) -> u32 {
    let (list, out) = (list.addr(), out.addr());
    let count = e.mem.i32(list + 4);
    if count <= 0 {
        return 1;
    }
    e.with_stack(0x50, |e, frame| {
        let (position, rows, offset) = (frame.addr(), frame.addr() + 0x10, frame.addr() + 0x40);
        let element = |e: &Engine, index: i32| e.mem.u32(list).wrapping_add(0x90 * index as u32);
        let mut mass_sum = 0.0f32;
        let mut volume_sum = 0.0f32;
        let mut weighted: Vec4 = [0.0; 4];
        for index in 0..count {
            let item = element(e, index);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f640, crate::havok::maths::set_transformed_pos(e, crate::word_as(position), crate::word_as(item + 0x50), crate::word_as(item + 0x10)));
            let mass = e.mem.f32(item + MASS);
            let moved = load4(e, position);
            mass_sum = to_float(f64::from(mass_sum) + f64::from(mass));
            volume_sum = to_float(load(e, item + VOLUME) + f64::from(volume_sum));
            weighted = std::array::from_fn(|lane| mass * moved[lane] + weighted[lane]);
        }
        if mass_sum <= 0.0 {
            return 1;
        }
        let inverse = to_float(1.0 / f64::from(mass_sum));
        let centre = scaled(weighted, inverse);
        e.mem.set_f32(out + MASS, mass_sum);
        store4(e, out + CENTRE, centre);
        e.mem.set_f32(out + VOLUME, volume_sum);
        for row in 0..3 {
            zero_vector(e, out + INERTIA + 0x10 * row);
        }
        for index in 0..count {
            let item = element(e, index);
            for row in 0..3 {
                inertia_copy_vec(e, item + INERTIA + 0x10 * row, rows + 0x10 * row);
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_5880,
                crate::havok::entity_simulation::hk_matrix3_change_basis(
                    e, Ptr::new(rows), Ptr::new(item + 0x50)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f640, crate::havok::maths::set_transformed_pos(e, crate::word_as(position), crate::word_as(item + 0x50), crate::word_as(item + 0x10)));
            let moved = load4(e, position);
            store4(
                e,
                offset,
                std::array::from_fn(|lane| moved[lane] - centre[lane]),
            );
            typed_call!(crate::havok::FAMILY, 0x00ce_bf30, crate::havok::mesh_geometry::apply_parallel_axis_shift(e,
                Ptr::new(offset),
                x87_quiet(e.mem.f32(item + MASS)),
                Ptr::new(rows)); inline);
            e.call(MATRIX_ADD, &args![out + INERTIA, rows]);
        }
        0
    })
}

// Typed from 00ced390
pub fn internal_inertia_tensor_computer_comp_volume_integrals(
    e: &mut Engine,
    this: Ptr,
    mesh: Ptr,
    offset: Ptr,
) {
    let (t, mesh) = (this.addr(), mesh.addr());
    for slot in 0..10 {
        store(e, t + 0x64 + 4 * slot, 0.0);
    }
    let count = e.mem.i32(mesh + 0x10);
    if count > 0 {
        let shift = load4(e, offset.addr());
        e.with_stack(0x40, |e, frame| {
            let (corners, normal) = (frame.addr(), frame.addr() + 0x30);
            for face in 0..count as u32 {
                let entry = e.mem.u32(mesh + 0xc).wrapping_add(0x10 * face);
                let vertices = e.mem.u32(mesh);
                let [first, second, third] = [0, 4, 8].map(|offset| e.mem.u32(entry + offset));
                let moved = |e: &Engine, index: u32| {
                    let vertex = load4(e, vertices.wrapping_add(index << 4));
                    std::array::from_fn::<f32, 4, _>(|lane| vertex[lane] + shift[lane])
                };
                let (v0, v1, v2) = (moved(e, first), moved(e, second), moved(e, third));
                store4(e, corners, v0);
                store4(e, corners + 0x10, v1);
                store4(e, corners + 0x20, v2);
                let edge_1: Vec4 = std::array::from_fn(|lane| v1[lane] - v0[lane]);
                let edge_2: Vec4 = std::array::from_fn(|lane| v2[lane] - v0[lane]);
                let raw = cross(edge_1, edge_2);
                let length = sum3(mul(raw, raw)).sqrt();
                if length > 0.0 {
                    let unit = scaled(raw, to_float(1.0 / f64::from(length)));
                    store4(e, normal, unit);
                    let [ax, ay, az] = [unit[0].abs(), unit[1].abs(), unit[2].abs()];
                    let axis_c = if ay < ax && az < ax {
                        0
                    } else if ay > az {
                        1
                    } else {
                        2
                    };
                    let axis_a = (axis_c + 1) % 3;
                    let axis_b = (axis_a + 1) % 3;
                    e.mem.set_u32(t + 8, axis_c);
                    e.mem.set_u32(t, axis_a);
                    e.mem.set_u32(t + 4, axis_b);
                    typed_call!(crate::havok::FAMILY, 0x00ce_c3d0, crate::havok::mesh_geometry::internal_inertia_tensor_computer_comp_face_integrals(e,
                        this,
                        Ptr::new(corners),
                        Ptr::new(normal)); inline);
                    let selected = if axis_a == 0 {
                        load(e, t + 0x34)
                    } else if axis_b == 0 {
                        load(e, t + 0x38)
                    } else {
                        load(e, t + 0x3c)
                    };
                    accumulate(e, t + 0x64, f64::from(unit[0]) * selected);
                    let lanes = [axis_a, axis_b, axis_c];
                    for (group, base) in [0x68u32, 0x74, 0x80].into_iter().enumerate() {
                        for (position, lane) in lanes.into_iter().enumerate() {
                            let factor = t + 0x40 + 0xc * u32::try_from(group).unwrap() + 4 * u32::try_from(position).unwrap();
                            accumulate(
                                e,
                                t + base + 4 * lane,
                                f64::from(unit[lane as usize]) * load(e, factor),
                            );
                        }
                    }
                }
            }
        });
    }
    let half = e.mem.f64(HALF_D);
    for offset in [0x68, 0x6c, 0x70, 0x80, 0x84, 0x88] {
        store(e, t + offset, load(e, t + offset) * half);
    }
    let three = e.mem.f64(THREE_D);
    for offset in [0x74, 0x78, 0x7c] {
        store(e, t + offset, load(e, t + offset) / three);
    }
}

// Typed from 00ced6b0
pub fn hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties(
    e: &mut Engine,
    geometry: Ptr,
    mass: f32,
    out: Ptr,
) {
    let mass = if mass <= 0.0 { 1.0 } else { mass };
    geometry_volume_mass_properties(e, geometry, mass, out, true);
}

// Typed from 00ced8e0
pub fn hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties_checked(
    e: &mut Engine,
    geometry: Ptr,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 {
        return 1;
    }
    u32::from(!geometry_volume_mass_properties(
        e, geometry, mass, out, false,
    ))
}

// Typed from 00cedae0
pub fn longest_bounds_axes(e: &mut Engine, shape: Ptr, rotation: Ptr, out_1: Ptr, out_2: Ptr) {
    let rotation = rotation.addr();
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr();
        let (flag, column_a, column_c, column_b) =
            (base + 0xf, base + 0x10, base + 0x20, base + 0x30);
        let (matrix, bounds, copy) = (base + 0x40, base + 0x80, base + 0xa0);
        for row in 0..3 {
            inertia_copy_vec(e, rotation + 0x10 * row, copy + 0x10 * row);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_ac50,
            crate::havok::mesh_geometry::solve_basis(
                e,
                crate::word_as(flag),
                crate::word_as(copy),
                crate::word_as(column_a),
                crate::word_as(column_b),
                crate::word_as(column_c)
            )
        );
        let [a, b, c] = [column_a, column_b, column_c].map(|column| load4(e, column));
        for row in 0..3 {
            store4(
                e,
                matrix + 0x10 * u32::try_from(row).unwrap(),
                [a[row], b[row], c[row], 0.0],
            );
        }
        store4(e, matrix + 0x30, [0.0; 4]);
        e.vcall(shape.addr(), 0x1c, &args![matrix, 0.0f32, bounds]);
        let (minimum, maximum) = (load4(e, bounds), load4(e, bounds + 0x10));
        let mask = load_bits(e, ABS_MASK);
        let absolute = |extent: Vec4| -> Vec4 {
            std::array::from_fn(|lane| f32::from_bits(extent[lane].to_bits() & mask[lane]))
        };
        let mut extent: Vec4 = std::array::from_fn(|lane| maximum[lane] - minimum[lane]);
        let first = largest_axis(absolute(extent));
        extent[first] = 0.0;
        let second = largest_axis(absolute(extent));
        inertia_copy_vec(
            e,
            matrix + 0x10 * u32::try_from(first).unwrap(),
            out_1.addr(),
        );
        inertia_copy_vec(
            e,
            matrix + 0x10 * u32::try_from(second).unwrap(),
            out_2.addr(),
        );
    });
}

// Typed from 00cedcb0
pub fn point_mass_inertia(
    e: &mut Engine,
    points: Ptr,
    stride: i32,
    count: i32,
    mass: f32,
    out: Ptr,
) -> u32 {
    if count <= 0 {
        return 1;
    }
    let (points, out) = (points.addr(), out.addr());
    e.with_stack(12, |e, array| {
        let a = array.addr();
        e.mem.set_u32(a + 8, 0x8000_0000);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(a + 8) & 0x3fff_ffff;
        if (capacity as i32) < count {
            let doubled = capacity.wrapping_mul(2);
            let wanted = if count < doubled as i32 {
                doubled
            } else {
                count as u32
            };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(a),
                    crate::word_as(wanted),
                    crate::word_as(0x10u32)
                )
            );
        }
        e.mem.set_u32(a + 4, count as u32);
        let data = e.mem.u32(a);
        for index in 0..count {
            let point = points.wrapping_add((stride as u32).wrapping_mul(index as u32));
            let slot = data.wrapping_add(0x10 * index as u32);
            for lane in 0..3 {
                let coordinate = x87_quiet(e.mem.f32(point + 4 * lane));
                e.mem.set_f32(slot + 4 * lane, coordinate);
            }
            e.mem.set_f32(slot + 12, 0.0);
        }
        e.mem.set_f32(out + MASS, x87_quiet(mass));
        for offset in [CENTRE, INERTIA, INERTIA + 0x10, INERTIA + 0x20] {
            zero_vector(e, out + offset);
        }
        let points_f32 = count as f32;
        let per_point = to_float(f64::from(x87_quiet(mass)) / f64::from(points_f32));
        let mut sum: Vec4 = [0.0; 4];
        for index in 0..count {
            let vector = load4(e, data.wrapping_add(0x10 * index as u32));
            sum = std::array::from_fn(|lane| vector[lane] + sum[lane]);
        }
        let inverse = to_float(1.0 / f64::from(points_f32));
        let centre = scaled(sum, inverse);
        store4(e, out + CENTRE, centre);
        let weight = f64::from(per_point);
        for index in 0..count {
            let slot = data.wrapping_add(0x10 * index as u32);
            let delta = |e: &Engine, lane: u32| {
                f64::from(to_float(
                    load(e, slot + 4 * lane) - f64::from(centre[lane as usize]),
                ))
            };
            let (dx, dy, dz) = (delta(e, 0), delta(e, 1), delta(e, 2));
            let (dx2, dy2, dz2) = (dx * dx, dy * dy, dz * dz);
            accumulate(e, out + 0x20, (dy2 + dz2) * weight);
            accumulate(e, out + 0x34, (dz2 + dx2) * weight);
            accumulate(e, out + 0x48, (dy2 + dx2) * weight);
            let xy = (dy * dx) * weight;
            let xz = (dx * dz) * weight;
            let yz = (dz * dy) * weight;
            for (offset, product) in [
                (0x30, xy),
                (0x24, xy),
                (0x40, xz),
                (0x28, xz),
                (0x38, yz),
                (0x44, yz),
            ] {
                store(e, out + offset, load(e, out + offset) - product);
            }
        }
        release_array(e, a, 4);
    });
    0
}

// Typed from 00cedec0
pub fn raise_inertia_diagonal(e: &mut Engine, list: Ptr, node: Ptr, factor: f32) -> f32 {
    let (list, node) = (list.addr(), node.addr());
    let factor = x87_quiet(factor);
    e.with_stack(0x80, |e, frame| {
        let array = frame.addr();
        let (buffer, out) = (array + 0x10, array + 0x50);
        e.mem.set_u32(array, buffer);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0010);
        for index in (0..e.mem.i32(list + 4)).rev() {
            let entries = e.mem.u32(list);
            let entry = e.mem.u32(entries.wrapping_add(4 * index as u32));
            let first = e.mem.u32(entry + 0x14);
            let other = if first == node {
                e.mem.u32(entry + 0x18)
            } else if e.mem.u32(entry + 0x18) == node {
                first
            } else {
                continue;
            };
            if other == 0 {
                continue;
            }
            let remaining = e.mem.i32(list + 4) - 1;
            e.mem.set_i32(list + 4, remaining);
            if remaining != index {
                let last = e.mem.u32(entries.wrapping_add(4 * remaining as u32));
                e.mem.set_u32(entries.wrapping_add(4 * index as u32), last);
            }
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            if e.mem.u32(array + 4) == capacity {
                let allocator = e.mem.u32(router + 0x10);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0940, crate::havok::world::reserve_more(e, crate::word_as(allocator), crate::word_as(array), crate::word_as(4u32)));
            }
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            e.mem.set_u32(data.wrapping_add(4 * size), entry);
            e.mem.set_u32(array + 4, size + 1);
        }
        let mut sum = 0.0f32;
        let mut largest = 0.0f32;
        for index in (0..e.mem.i32(array + 4)).rev() {
            let entry = e.mem.u32(e.mem.u32(array).wrapping_add(4 * index as u32));
            let first = e.mem.u32(entry + 0x14);
            let child = if first == node {
                e.mem.u32(entry + 0x18)
            } else {
                first
            };
            let result = typed_call!(crate::havok::FAMILY, 0x00ce_dec0, crate::havok::mesh_geometry::raise_inertia_diagonal(e, Ptr::new(list), Ptr::new(child), factor); inline);
            sum = to_float(f64::from(result) + f64::from(sum));
            if largest < result {
                largest = result;
            }
        }
        if matches!(e.mem.u8(node + 0xe8), 4 | 5) {
            release_array(e, array, 2);
            return 0.0;
        }
        e.vcall(node + 0xe0, 0x14, &args![out]);
        let [d0, d1, d2] = [out, out + 0x14, out + 0x28].map(|slot| e.mem.f32(slot));
        let upper = if d2 < d1 { d1 } else { d2 };
        let a = if upper < d0 { d0 } else { upper };
        if sum == 0.0 {
            release_array(e, array, 2);
            return a;
        }
        let capped = to_float(f64::from(a) * f64::from(factor));
        let limited = if capped > sum { sum } else { capped };
        let floor = if largest < limited { limited } else { largest };
        for slot in [out, out + 0x14, out + 0x28] {
            if not_less(floor, e.mem.f32(slot)) {
                e.mem.set_f32(slot, floor);
            }
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_8920, crate::havok::rigid_body::rigid_body_motion_slot_1c(e, crate::word_as(node), crate::word_as(out)));
        let total = to_float(f64::from(a) + f64::from(sum));
        let bounded = if total > capped { capped } else { total };
        let answer = if floor < bounded { bounded } else { floor };
        release_array(e, array, 2);
        answer
    })
}

// Typed from 00cee1c0
pub fn copy_diagonal(e: &mut Engine, entries: Ptr, count: i32, node: Ptr, factor: f32) {
    let entries = entries.addr();
    e.with_stack(0x10, |e, frame| {
        let array = frame.addr();
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let top = e.mem.u32(router);
        let reserved = (count as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, reserved.wrapping_add(top));
        e.mem.set_u32(array + 8, count as u32 | 0x8000_0000);
        e.mem.set_u32(array, top);
        for index in 0..count {
            let entry = e.mem.u32(entries.wrapping_add(4 * index as u32));
            let size = e.mem.u32(array + 4);
            e.mem
                .set_u32(e.mem.u32(array).wrapping_add(4 * size), entry);
            e.mem.set_u32(array + 4, size + 1);
        }
        typed_call!(crate::havok::FAMILY, 0x00ce_dec0, crate::havok::mesh_geometry::raise_inertia_diagonal(e, Ptr::new(array), node, x87_quiet(factor)); inline);
        if top == e.mem.u32(array) {
            e.mem.set_u32(array + 4, 0);
        }
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, top);
        release_array(e, array, 2);
    });
}

// Typed from 00cee290
pub fn hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    mass: f32,
    thickness: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || thickness < 0.0 {
        return 1;
    }
    let (pa, pb, pc, out) = (a.addr(), b.addr(), c.addr(), out.addr());
    let [va, vb, vc] = [pa, pb, pc].map(|corner| load4(e, corner));
    let normal = cross(sub(vc, vb), sub(va, vb));
    let length = sum3(mul(normal, normal)).sqrt();
    let limit: f32 = e.global(FLAT_LIMIT);
    let third: f32 = e.global(THIRD_F32);
    let centre = scaled(add(add(va, vb), vc), third);
    let m = f64::from(x87_quiet(mass));
    e.with_stack(0x140, |e, frame| {
        let base = frame.addr();
        let (g, rows, record) = (base, base + 0x10, base + 0x40);
        let geometry = base + 0xa0;
        store4(e, g, centre);
        if limit > thickness {
            let nine = e.mem.f64(NINE_D);
            let f = m / e.mem.f64(TWELVE_D);
            let at = |corner: Vec4, lane: usize| f64::from(corner[lane]);
            let g64 = [0, 1, 2].map(|lane| at(centre, lane));
            let diagonal = |lane: usize| {
                let c9 = g64[lane] * nine;
                let sum = at(va, lane) * at(va, lane) + g64[lane] * c9;
                let sum = sum + at(vb, lane) * at(vb, lane);
                let sum = sum + at(vc, lane) * at(vc, lane);
                f64::from(to_float(sum * f))
            };
            let (ixx, iyy, izz) = (diagonal(0), diagonal(1), diagonal(2));
            let c9x = g64[0] * nine;
            let c9y = g64[1] * nine;
            let xy = (at(va, 0) * at(va, 1) + g64[1] * c9x) + at(vb, 0) * at(vb, 1);
            let xy = xy + at(vc, 1) * at(vc, 0);
            let xz = (at(va, 0) * at(va, 2) + c9x * g64[2]) + at(vb, 0) * at(vb, 2);
            let xz = xz + at(vc, 2) * at(vc, 0);
            let yz = (at(va, 2) * at(va, 1) + g64[2] * c9y) + at(vb, 2) * at(vb, 1);
            let yz = yz + at(vc, 2) * at(vc, 1);
            let xy = -f64::from(to_float(xy * f));
            let xz = -f64::from(to_float(xz * f));
            let yz = -f64::from(to_float(yz * f));
            let xx = izz + iyy;
            let yy = izz + ixx;
            let zz = ixx + iyy;
            write_symmetric(e, rows, [xx, yy, zz], [xy, xz, yz]);
            typed_call!(crate::havok::FAMILY, 0x00ce_be80, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_shift_inertia_to_com(e,
                Ptr::new(g),
                x87_quiet(mass),
                Ptr::new(rows)); inline);
            finish_surface(e, out, mass, thickness, length, g, rows);
        } else if limit > length {
            let g64 = [0, 1, 2].map(|lane| f64::from(centre[lane]));
            let [gx2, gy2, gz2] = g64.map(|value| value * value);
            let xx = (gy2 + gz2) * m;
            let yy = (gz2 + gx2) * m;
            let zz = (gy2 + gx2) * m;
            let negative = f64::from(to_float(-m));
            let xy = (g64[1] * g64[0]) * negative;
            let xz = (g64[0] * g64[2]) * negative;
            let yz = (g64[2] * g64[1]) * negative;
            let round = |value: f64| f64::from(to_float(value));
            write_symmetric(
                e,
                rows,
                [round(xx), round(yy), round(zz)],
                [round(xy), round(xz), round(yz)],
            );
            finish_surface(e, out, mass, thickness, length, g, rows);
        } else {
            let direction = normalised(e, normal);
            let half = to_float(f64::from(thickness) * e.mem.f64(HALF_D));
            let lower = to_float(-e.mem.f64(HALF_D) * f64::from(thickness));
            let corners = [va, vb, vc];
            let scratch = base + 0xc0;
            let vertices = base + 0xd0;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            for (index, corner) in corners.into_iter().enumerate() {
                for (step, shift) in [half, lower].into_iter().enumerate() {
                    let moved: Vec4 = std::array::from_fn(|lane| {
                        let offset = shift * direction[lane];
                        offset + corner[lane]
                    });
                    store4(
                        e,
                        vertices + 0x20 * u32::try_from(index).unwrap() + 0x10 * u32::try_from(step).unwrap(),
                        moved,
                    );
                }
            }
            let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.mem.set_u32(geometry + 8, 0x8000_0000);
            e.mem.set_u32(geometry + 0x14, 0x8000_0000);
            e.mem.set_i32(scratch, 6 << 4);
            let data = e.vcall(allocator, 0xc, &args![scratch]).u32();
            e.mem.set_u32(geometry, data);
            let granted = e.mem.i32(scratch);
            let capacity = (granted + ((granted >> 31) & 0xf)) >> 4;
            e.mem.set_i32(geometry + 8, capacity);
            e.mem.set_u32(geometry + 4, 6);
            for index in 0..6u32 {
                inertia_copy_vec(e, vertices + 0x10 * index, data + 0x10 * index);
            }
            for corners in SLAB_TRIANGLES {
                push_triangle(e, geometry + 0xc, corners);
            }
            typed_call!(crate::havok::FAMILY, 0x00ce_d6b0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties(e,
                Ptr::new(geometry),
                x87_quiet(mass),
                Ptr::new(record)); inline);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_e530, crate::havok::convex_vertices_shape::hk_geometry_destructor(e, crate::word_as(geometry)));
            inertia_copy_vec(e, record + CENTRE, g);
            for row in 0..3 {
                inertia_copy_vec(e, record + INERTIA + 0x10 * row, rows + 0x10 * row);
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            finish_surface(e, out, mass, thickness, length, g, rows);
        }
    });
    0
}

// Typed from 00ceeca0
pub fn hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    radius: f32,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || radius <= 0.0 {
        return 1;
    }
    let (pa, pb, out) = (a.addr(), b.addr(), out.addr());
    let (va, vb) = (load4(e, pa), load4(e, pb));
    let direction = sub(vb, va);
    let length = sum3(mul(direction, direction)).sqrt();
    e.with_stack(0x300, |e, frame| {
        let base = frame.addr();
        let (array, scratch, rows, midpoint) = (base, base + 0x10, base + 0x30, base + 0x60);
        let (offset, record, temp, buffer) = (base + 0x70, base + 0x80, base + 0xd0, base + 0x110);
        let up: Vec4 = [0.0, 0.0, 1.0, 0.0];
        let rotation = if length > 0.0 {
            rotation_from(e, scratch, up, normalised(e, direction))
        } else {
            IDENTITY_ROWS
        };
        for (index, row) in rotation.into_iter().enumerate() {
            store4(e, rows + 0x10 * u32::try_from(index).unwrap(), row);
        }
        let half: f32 = e.global(HALF_F32);
        let sum = add(va, vb);
        let mid: Vec4 = std::array::from_fn(|lane| half * sum[lane]);
        store4(e, midpoint, mid);
        e.mem.set_u32(array, buffer);
        e.mem.set_u32(array + 8, 0x8000_0003);
        let (r, l, m) = (f64::from(radius), f64::from(length), f64::from(mass));
        let sphere_volume = to_float(((r * e.mem.f64(SPHERE_VOLUME_FACTOR)) * r) * r);
        let cylinder_volume = to_float(((r * e.mem.f64(PI_D)) * r) * l);
        let total = to_float(f64::from(cylinder_volume) + f64::from(sphere_volume));
        let sphere_mass = to_float((f64::from(sphere_volume) * m) / f64::from(total));
        let cylinder_mass = to_float((f64::from(cylinder_volume) * m) / f64::from(total));

        let slot = push_element(e, array);
        let (ip, ip_z) = cylinder_diagonal(e, radius, length);
        for row in 0..3 {
            zero_vector(e, temp + 0x10 * row);
        }
        store(e, temp, ip);
        store(e, temp + 0x14, ip);
        store(e, temp + 0x28, ip_z);
        scale_rows(e, temp, cylinder_mass);
        fill_element(
            e,
            slot,
            (cylinder_volume, cylinder_mass),
            [0.0; 4],
            temp,
            (rotation, mid),
        );

        let half_mass = to_float(f64::from(sphere_mass) * e.mem.f64(HALF_D));
        let half_volume = to_float(f64::from(sphere_volume) * e.mem.f64(HALF_D));
        let half_length = l * e.mem.f64(HALF_D);

        let hemispheres = [
            (to_float(half_length), THREE_EIGHTHS_D),
            (to_float(-half_length), MINUS_THREE_EIGHTHS_D),
        ];
        for (half, centre_factor) in hemispheres {
            store4(e, offset, [0.0, 0.0, half, 0.0]);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f700, crate::havok::maths::set_rotated_dir(e, crate::word_as(offset), crate::word_as(rows), crate::word_as(offset)));
            let moved = load4(e, offset);
            let centre_z = to_float(f64::from(radius) * e.mem.f64(centre_factor));
            let translation: Vec4 = std::array::from_fn(|lane| mid[lane] + moved[lane]);
            for row in 0..3 {
                zero_vector(e, record + INERTIA + 0x10 * row);
            }
            {let parameters=args![radius,
                sphere_mass,
                Ptr::<()>::new(record)]; e.inline_helper().call(0x00ce_ba60,&parameters).u32()};
            for row in 0..3 {
                inertia_copy_vec(e, record + INERTIA + 0x10 * row, temp + 0x10 * row);
            }
            scale_rows(e, temp, 0.5);
            let centre: Vec4 = [0.0, 0.0, centre_z, 0.0];
            store4(e, scratch, centre);
            typed_call!(crate::havok::FAMILY, 0x00ce_be80, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_shift_inertia_to_com(e,
                Ptr::new(scratch),
                half_mass,
                Ptr::new(temp)); inline);
            let slot = push_element(e, array);
            fill_element(
                e,
                slot,
                (half_volume, half_mass),
                centre,
                temp,
                (rotation, translation),
            );
        }
        typed_call!(crate::havok::FAMILY, 0x00ce_d090, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_combine_mass_properties(e, Ptr::new(array), Ptr::new(out)); inline);
        release_array(e, array, 0);
    });
    0
}

// Typed from 00cef6d0
pub fn hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    radius: f32,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || radius <= 0.0 {
        return 1;
    }
    let (pa, pb, out) = (a.addr(), b.addr(), out.addr());
    let (va, vb) = (load4(e, pa), load4(e, pb));
    let direction = sub(vb, va);
    let length = sum3(mul(direction, direction)).sqrt();
    if length <= 0.0 || length.is_nan() {
        return 1;
    }
    e.with_stack(0x1c0, |e, frame| {
        let base = frame.addr();
        let (array, scratch, rows, buffer) = (base, base + 0x10, base + 0x30, base + 0x60);
        let up = load4(e, CYLINDER_UP);
        let rotation = rotation_from(e, scratch, up, normalised(e, direction));
        let half: f32 = e.global(HALF_F32);
        let sum = add(va, vb);
        let mid: Vec4 = std::array::from_fn(|lane| half * sum[lane]);
        let (r, l) = (f64::from(radius), f64::from(length));
        let volume = to_float(((r * e.mem.f64(PI_D)) * r) * l);
        let mass_q = x87_quiet(mass);
        e.mem.set_u32(array, buffer);
        e.mem.set_u32(array + 8, 0x8000_0001);
        let slot = push_element(e, array);
        for row in 0..3 {
            zero_vector(e, rows + 0x10 * row);
        }
        let (ip, ip_z) = cylinder_diagonal(e, radius, length);
        store(e, rows, ip);
        store(e, rows + 0x14, ip);
        store(e, rows + 0x28, ip_z);
        scale_rows(e, rows, mass_q);
        fill_element(e, slot, (volume, mass_q), [0.0; 4], rows, (rotation, mid));
        typed_call!(crate::havok::FAMILY, 0x00ce_d090, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_combine_mass_properties(e, Ptr::new(array), Ptr::new(out)); inline);
        release_array(e, array, 0);
    });
    0
}

// Typed from 00cefb90
pub fn plate_mass(
    e: &mut Engine,
    mesh: Ptr,
    thickness: f32,
    area_weighted: u8,
    mass: f32,
    out: Ptr,
) -> u32 {
    if mass <= 0.0 || thickness <= 0.0 {
        return 1;
    }
    let (mesh, out) = (mesh.addr(), out.addr());
    for offset in [CENTRE, INERTIA, INERTIA + 0x10, INERTIA + 0x20] {
        zero_vector(e, out + offset);
    }
    let count = e.mem.i32(mesh + 0x10);
    e.with_stack(0xd0, |e, frame| {
        let base = frame.addr();
        let (areas, corners, record) = (base, base + 0x10, base + 0x40);
        let (rows, offset) = (base + 0x90, base + 0xc0);
        e.mem.set_u32(areas + 8, 0x8000_0000);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(areas + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_mul(2);
            let wanted = if count < doubled { doubled } else { count };
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(areas), crate::word_as(wanted as u32), crate::word_as(4u32)));
        }
        e.mem.set_i32(areas + 4, count);
        let vertices = e.mem.u32(mesh);
        let faces = e.mem.u32(mesh + 0xc);
        let vertex = |e: &Engine, face: u32, word: u32| {
            let index = e.mem.u32(faces.wrapping_add(0x10 * face) + 4 * word);
            load4(e, vertices.wrapping_add(index << 4))
        };
        let weights = e.mem.u32(areas);
        let mut total = 0.0f32;
        for face in 0..count as u32 {
            let pivot = vertex(e, face, 1);
            let first_edge = sub(vertex(e, face, 2), pivot);
            let second_edge = sub(vertex(e, face, 0), pivot);
            let normal = cross(first_edge, second_edge);
            let length = sum3(mul(normal, normal)).sqrt();
            let limit: f32 = e.global(FLAT_LIMIT);
            let weight = if area_weighted == 0 {
                1.0
            } else if length < limit {
                e.global::<f32>(TINY_AREA)
            } else {
                to_float(f64::from(length) * e.mem.f64(HALF_D))
            };
            e.mem.set_f32(weights.wrapping_add(4 * face), weight);
            total = to_float(f64::from(weight) + f64::from(total));
        }
        let mass_q = x87_quiet(mass);
        for face in 0..count as u32 {
            for word in 0..3 {
                let corner = vertex(e, face, word);
                store4(e, corners + 0x10 * word, corner);
            }
            let weight = e.mem.f32(weights.wrapping_add(4 * face));
            let part = to_float((f64::from(weight) * f64::from(mass_q)) / f64::from(total));
            for step in 0..5 {
                zero_vector(e, record + 0x10 * step);
            }
            typed_call!(crate::havok::FAMILY, 0x00ce_e290, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(e,
                Ptr::new(corners),
                Ptr::new(corners + 0x10),
                Ptr::new(corners + 0x20),
                part,
                thickness,
                Ptr::new(record)); inline);
            for row in 0..3 {
                inertia_copy_vec(e, record + INERTIA + 0x10 * row, rows + 0x10 * row);
            }
            let centre = load4(e, record + CENTRE);
            let accumulated = load4(e, out + CENTRE);
            store4(
                e,
                out + CENTRE,
                std::array::from_fn(|lane| part * centre[lane] + accumulated[lane]),
            );
            inertia_copy_vec(e, record + CENTRE, offset);
            typed_call!(crate::havok::FAMILY, 0x00ce_bf30, crate::havok::mesh_geometry::apply_parallel_axis_shift(e, Ptr::new(offset), part, Ptr::new(rows)); inline);
            e.call(MATRIX_ADD, &args![out + INERTIA, rows]);
        }
        e.mem.set_f32(out + MASS, mass_q);
        let inverse = to_float(1.0 / f64::from(mass_q));
        let centre = load4(e, out + CENTRE);
        store4(e, out + CENTRE, scaled(centre, inverse));
        typed_call!(crate::havok::FAMILY, 0x00ce_be80, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_shift_inertia_to_com(e,
            Ptr::new(out + CENTRE),
            mass_q,
            Ptr::new(out + INERTIA)); inline);
        release_array(e, areas, 2);
    });
    0
}

// Typed from 00ceff00
pub fn compute_recursive_shape_volume_mass_properties(
    e: &mut Engine,
    shape: Ptr,
    transform: Ptr,
    param3: f32,
    out: Ptr,
) {
    let (shape, transform, out) = (shape.addr(), transform.addr(), out.addr());
    let kind = e.mem.u32(shape + 0xc);
    if kind == 0 || kind > 28 {
        return;
    }

    let case = match kind {
        1 => 0,
        2 => 1,
        3 => 2,
        4 => 3,
        5 => 4,
        6 => 5,
        7..=10 | 14 | 22..=23 => 6,
        11 => 7,
        12 => 8,
        13 | 16..=20 | 24..=26 => 13,
        15 => 9,
        21 => 10,
        27 => 11,
        28 => 12,
        _ => unreachable!(),
    };

    e.with_stack(0x320, |e, frame| {
        let base = frame.addr();
        let (leaf, first, second, third) = (base, base + 0x50, base + 0x60, base + 0x70);
        let (array, source, sphere) = (base + 0x90, base + 0xa0, base + 0xb0);
        let (local, result, copy) = (base + 0x100, base + 0x140, base + 0x180);
        let buffer = base + 0x120;
        let rho = e.mem.f32(shape + 0x10);
        match case {
            0 => {
                {let parameters=args![rho,
                    1.0f32,
                    Ptr::<()>::new(leaf)]; e.inline_helper().call(0x00ce_ba60,&parameters).u32()};
            }
            1 => {
                let radius = x87_quiet(rho);
                let (a, b) = (load4(e, shape + 0x20), load4(e, shape + 0x30));
                let unit = normalised(e, sub(b, a));
                let along = scaled(unit, radius);
                store4(e, first, sub(a, along));
                store4(e, second, add(along, b));
                let core = engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_71a0, crate::havok::fields::hkp_cylinder_shape_get_cylinder_radius(e, crate::word_as(shape)); registers shape).f64();
                let grown = to_float(core + f64::from(radius));
                typed_call!(crate::havok::FAMILY, 0x00ce_f6d0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties(e,
                    Ptr::new(first),
                    Ptr::new(second),
                    grown,
                    1.0,
                    Ptr::new(leaf)); inline);
            }
            2 => {
                for (slot, offset) in [(first, 0x20), (second, 0x30), (third, 0x40)] {
                    inertia_copy_vec(e, shape + offset, slot);
                }
                let thickness = to_float(e
                    .call(
                        TRIANGLE_THICKNESS,
                        &args![x87_quiet(rho), x87_quiet(param3)],
                    )
                    .f64());
                typed_call!(crate::havok::FAMILY, 0x00ce_e290, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(e,
                    Ptr::new(first),
                    Ptr::new(second),
                    Ptr::new(third),
                    1.0,
                    thickness,
                    Ptr::new(leaf)); inline);
            }
            3 => {
                let half = load4(e, shape + 0x20);
                store4(e, first, std::array::from_fn(|lane| rho + half[lane]));
                typed_call!(crate::havok::FAMILY, 0x00ce_baf0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_box_volume_mass_properties(e,
                    Ptr::new(first),
                    1.0,
                    Ptr::new(leaf)); inline);
            }
            4 => {
                typed_call!(crate::havok::FAMILY, 0x00ce_eca0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties(e,
                    Ptr::new(shape + 0x20),
                    Ptr::new(shape + 0x30),
                    rho,
                    1.0,
                    Ptr::new(leaf)); inline);
            }
            5 => {
                e.mem.set_u32(array + 8, 0x8000_0000);
                e.call(GET_ORIGINAL_VERTICES, &args![shape, array]);
                e.mem.set_u32(source, e.mem.u32(array));
                e.mem.set_u32(source + 4, e.mem.u32(array + 4));
                e.mem.set_u32(source + 8, 0x10);
                typed_call!(crate::havok::FAMILY, 0x00ce_bbb0, crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_convex_hull_mass_properties(e,
                    Ptr::new(source),
                    rho,
                    Ptr::new(leaf)); inline);
                release_array(e, array, 4);
            }
            6 => {
                let container = e.vcall(shape, 0x10, &args![]).u32();
                let mut key = e.vcall(container, 8, &args![]).u32();
                while key != u32::MAX {
                    let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
                    if child != 0 {
                        typed_call!(crate::havok::FAMILY, 0x00ce_ff00, crate::havok::mesh_geometry::compute_recursive_shape_volume_mass_properties(e,
                            Ptr::new(child),
                            Ptr::new(transform),
                            param3,
                            Ptr::new(out)); inline);
                    }
                    key = e.vcall(container, 0xc, &args![key]).u32();
                }
                return;
            }
            7 => {
                for (row, vector) in IDENTITY_ROWS.into_iter().enumerate() {
                    store4(e, local + 0x10 * u32::try_from(row).unwrap(), vector);
                }
                inertia_copy_vec(e, shape + 0x20, local + 0x30);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2240, crate::havok::maths::set_mul(e, crate::word_as(result), crate::word_as(transform), crate::word_as(local)));
                let child = e.mem.u32(shape + 0x18);
                typed_call!(crate::havok::FAMILY, 0x00ce_ff00, crate::havok::mesh_geometry::compute_recursive_shape_volume_mass_properties(e,
                    Ptr::new(child),
                    Ptr::new(result),
                    param3,
                    Ptr::new(out)); inline);
                return;
            }
            8 | 9 => {
                let (placement, child) = if case == 8 {
                    (0x20, 0x18)
                } else {
                    (0x30, 0x14)
                };
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2240, crate::havok::maths::set_mul(e, crate::word_as(result), crate::word_as(transform), crate::word_as(shape + placement)));
                let child = e.mem.u32(shape + child);
                typed_call!(crate::havok::FAMILY, 0x00ce_ff00, crate::havok::mesh_geometry::compute_recursive_shape_volume_mass_properties(e,
                    Ptr::new(child),
                    Ptr::new(result),
                    param3,
                    Ptr::new(out)); inline);
                return;
            }
            10 => {
                for index in 0..e.mem.i32(shape + 0x10) {
                    let entry = shape + 0x20 + 0x10 * index as u32;
                    for row in 0..4 {
                        inertia_copy_vec(e, transform + 0x10 * row, copy + 0x10 * row);
                    }
                    engine_core::typed_call!(crate::havok::FAMILY, INERTIA_SET_TRANSFORMED_POS, crate::havok::maths::set_transformed_pos(e, crate::word_as(copy + 0x30), crate::word_as(copy), crate::word_as(entry)));
                    let radius = e.mem.f32(entry + 0xc);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_8160, crate::havok::methods::hkp_sphere_shape_construct(e, crate::word_as(sphere), crate::word_as(radius)));
                    typed_call!(crate::havok::FAMILY, 0x00ce_ff00, crate::havok::mesh_geometry::compute_recursive_shape_volume_mass_properties(e,
                        Ptr::new(sphere),
                        Ptr::new(copy),
                        param3,
                        Ptr::new(out)); inline);
                }
                return;
            }
            11 => {
                let child = e.mem.u32(shape + 0x18);
                typed_call!(crate::havok::FAMILY, 0x00ce_ff00, crate::havok::mesh_geometry::compute_recursive_shape_volume_mass_properties(e,
                    Ptr::new(child),
                    Ptr::new(transform),
                    param3,
                    Ptr::new(out)); inline);
                return;
            }
            _ => return,
        }
        merge_leaf(e, leaf, transform, out);
    });
}

// Typed from 00cf0690
pub fn hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(
    e: &mut Engine,
    shape: Ptr,
    mass: f32,
    out: Ptr,
) {
    let out = out.addr();
    e.with_stack(0xa0, |e, frame| {
        let record = frame.addr();
        let transform = record + 0x50;
        for (row, vector) in IDENTITY_ROWS.into_iter().enumerate() {
            store4(e, transform + 0x10 * u32::try_from(row).unwrap(), vector);
        }
        typed_call!(crate::havok::FAMILY, 0x00ce_ff00, crate::havok::mesh_geometry::compute_recursive_shape_volume_mass_properties(e,
            shape,
            Ptr::new(transform),
            0.0,
            Ptr::new(record)); inline);
        if e.mem.f32(record + VOLUME) == 0.0 {
            let retry: f32 = e.global(RETRY_PARAMETER);
            typed_call!(crate::havok::FAMILY, 0x00ce_ff00, crate::havok::mesh_geometry::compute_recursive_shape_volume_mass_properties(e,
                shape,
                Ptr::new(transform),
                retry,
                Ptr::new(record)); inline);
            if e.mem.f32(record + VOLUME) == 0.0 {
                return;
            }
        }
        let scale = to_float(f64::from(mass) / f64::from(e.mem.f32(record + VOLUME)));
        {let parameters=args![Ptr::<()>::new(record), scale]; e.inline_helper().call(0x00ce_bfd0,&parameters);};
        {let parameters=args![Ptr::<()>::new(out), Ptr::<()>::new(record)]; e.inline_helper().call(0x00cf_0820,&parameters);};
    });
}

// Typed from 00d55530
pub fn get_mesh_material(e: &mut Engine, this: Ptr<HkpExtendedMeshShape>, key: u32) -> u32 {
    let bits = e.get(this, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
    let (index, child) = split_key(bits, key);
    let subpart = if (key as i32) < 0 {
        let array = e.get(this, HkpExtendedMeshShape::m_shapesSubpartsData);
        (index << 6).wrapping_add(array)
    } else {
        let count = e.get(this, HkpExtendedMeshShape::m_trianglesSubpartsSize);
        if count == 1 {
            this.addr() + 0x20
        } else if index >= count {
            return 0;
        } else {
            let array = e.get(this, HkpExtendedMeshShape::m_trianglesSubpartsData);
            index.wrapping_mul(0x60).wrapping_add(array)
        }
    };
    let materials = e.mem.u32(subpart + 4);
    let first = e.mem.u32(subpart + 0xc);
    let stride = i32::from(e.mem.u16(subpart + 2) as i16) as u32;
    if materials == 0 {
        return 0;
    }
    let record = u32::from(e.mem.u16(subpart + 8))
        .wrapping_mul(child)
        .wrapping_add(materials);
    let value = if e.mem.u8(subpart + 1) == 1 {
        u32::from(e.mem.u8(record))
    } else {
        u32::from(e.mem.u16(record))
    };
    value.wrapping_mul(stride).wrapping_add(first)
}

// Typed from 00d55600
pub fn expand_transformed_box(e: &mut Engine, first: u32, second: u32, aabb: u32, transform: u32) {
    grow_by_scaled_corner(e, first, second, transform, aabb);
}

// Typed from 00d55680
pub fn box_triangle_subpart(e: &mut Engine, subpart: u32, scale: u32, aabb: u32) {
    empty_aabb(e, aabb);
    let mut triangle = 0i32;
    if 0 < e.mem.i32(subpart + 0x14) {
        loop {
            let stride = e.mem.u32(subpart + 0x1c);
            let vertices = e.mem.u32(subpart + 0x18);
            let record = e
                .mem
                .u32(subpart + 0x44)
                .wrapping_mul(triangle as u32)
                .wrapping_add(e.mem.u32(subpart + 0x40));
            let [first, second, third] = match e.mem.i8(subpart + 0x48) {
                1 => [
                    u32::from(e.mem.u8(record)),
                    u32::from(e.mem.u8(record + 1)),
                    u32::from(e.mem.u8(record + 2)),
                ],
                2 => [
                    u32::from(e.mem.u16(record)),
                    u32::from(e.mem.u16(record + 2)),
                    u32::from(e.mem.u16(record + 4)),
                ],
                _ => [
                    e.mem.u32(record),
                    e.mem.u32(record + 4),
                    e.mem.u32(record + 8),
                ],
            };
            let corner = |index: u32| index.wrapping_mul(stride).wrapping_add(vertices);
            grow_by_scaled_corner(e, corner(first), scale, EXTENDED_IDENTITY_TRANSFORM, aabb);
            grow_by_scaled_corner(e, corner(second), scale, EXTENDED_IDENTITY_TRANSFORM, aabb);
            grow_by_scaled_corner(e, scale, corner(third), EXTENDED_IDENTITY_TRANSFORM, aabb);
            triangle += 1;
            if triangle >= e.mem.i32(subpart + 0x14) {
                break;
            }
        }
    }
}

// Typed from 00d558b0
pub fn box_child_subpart(e: &mut Engine, aabb: u32, subpart: u32) {
    empty_aabb(e, aabb);
    e.with_stack(0x60, |e, scratch| {
        let transform = scratch.addr();
        let child_box = transform + 0x40;
        for lane in 0..4 {
            let word = e.mem.u32(subpart + 0x30 + 4 * lane);
            e.mem.set_u32(transform + 0x30 + 4 * lane, word);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                crate::word_as(transform),
                crate::word_as(subpart + 0x20)
            )
        );
        let mut child = 0i32;
        if 0 < e.mem.i32(subpart + 0x18) {
            loop {
                let list = e.mem.u32(subpart + 0x14);
                let shape = e.mem.u32(list.wrapping_add((child as u32).wrapping_mul(4)));
                e.vcall(shape, 0x1c, &args![transform, 0u32, child_box]);
                let low = load4(e, child_box);
                let high = load4(e, child_box + 0x10);
                grow_aabb(e, aabb, low, high);
                child += 1;
                if child >= e.mem.i32(subpart + 0x18) {
                    break;
                }
            }
        }
    });
}

// Typed from 00d55950
pub fn recalc_aabb_extents(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let radius = [e.mem.f32(me + 0xe4); 4];
    let fill = e.mem.u32(EMPTY_BOX_FILL);
    let mut low = [f32::from_bits(fill); 4];
    let mut high: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(EXTENDED_SIGN_MASK + 4 * u32::try_from(lane).unwrap())
                ^ fill,
        )
    });
    if 0 < e.mem.i32(me + 0xb8) {
        let mut done = 0i32;
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xb4).wrapping_add(offset);
            let (corner_low, corner_high) = e.with_stack(0x20, |e, out| {
                typed_call!(crate::havok::FAMILY, 0x00d5_5680, crate::havok::mesh_geometry::box_triangle_subpart(e, subpart, me + 0x80, out.addr()); inline);
                (load4(e, out.addr()), load4(e, out.addr() + 0x10))
            });
            let new_low = extended_zip_with(corner_low, radius, |c, r| c - r);
            let new_high = extended_zip_with(corner_high, radius, |c, r| c + r);
            low = extended_zip_with(low, new_low, minps);
            high = extended_zip_with(high, new_high, maxps);
            done += 1;
            offset = offset.wrapping_add(0x60);
            if done >= e.mem.i32(me + 0xb8) {
                break;
            }
        }
    }
    if 0 < e.mem.i32(me + 0xc4) {
        let mut done = 0i32;
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xc0).wrapping_add(offset);
            let (box_low, box_high) = e.with_stack(0x20, |e, out| {
                typed_call!(crate::havok::FAMILY, 0x00d5_58b0, crate::havok::mesh_geometry::box_child_subpart(e, out.addr(), subpart); inline);
                (load4(e, out.addr()), load4(e, out.addr() + 0x10))
            });
            low = extended_zip_with(low, box_low, minps);
            high = extended_zip_with(high, box_high, maxps);
            offset = offset.wrapping_add(0x40);
            done += 1;
            if done >= e.mem.i32(me + 0xc4) {
                break;
            }
        }
    }
    store_center_and_extents(e, me, low, high);
}

// Typed from 00d55a90
pub fn test_children(e: &mut Engine, this: Ptr, query: u32, _unused_1: u32) -> i32 {
    let me = this.addr();
    let mut done = 0i32;
    if 0 < e.mem.i32(me + 0xc4) {
        let mut offset = 0u32;
        loop {
            let subpart = e.mem.u32(me + 0xc0).wrapping_add(offset);
            let mut child = 0i32;
            if 0 < e.mem.i32(subpart + 0x18) {
                loop {
                    let list = e.mem.u32(subpart + 0x14);
                    let shape = e.mem.u32(list.wrapping_add((child as u32).wrapping_mul(4)));
                    let answer = e.vcall(shape, 0x18, &args![query, 0x100u32]).i32();
                    let limit = match e.mem.u32(subpart + 0x3c) & 0xc0ff_ffff {
                        0 => 0x200,
                        1 => 0x1d0,
                        _ => 0x1a0,
                    };
                    if !(0..=limit).contains(&answer) {
                        return -1;
                    }
                    child += 1;
                    if child >= e.mem.i32(subpart + 0x18) {
                        break;
                    }
                }
            }
            offset = offset.wrapping_add(0x40);
            done += 1;
            if done >= e.mem.i32(me + 0xc4) {
                break;
            }
        }
    }
    0xf0
}

// Typed from 00d55b40
pub fn first_child_key(e: &mut Engine, this: Ptr) -> u32 {
    let shape = extended_shape_of(this);
    let triangles = e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsSize);
    let shapes = e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsSize);
    if shapes.wrapping_add(triangles) == 0 {
        return 0xffff_ffff;
    }
    let key = if triangles != 0 { 0 } else { 0x8000_0000 };
    e.with_stack(0x210, |e, buffer| {
        let child = e.vcall(this.addr(), 0x14, &args![key, buffer]).u32();
        if e.mem.u32(child + 0xc) == TRIANGLE_TYPE && is_degenerate(e, child, buffer.addr() + 0x200)
        {
            e.vcall(this.addr(), 0xc, &args![key]).u32()
        } else {
            key
        }
    })
}

// Typed from 00d55bd0
pub fn next_child_key(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let shape = extended_shape_of(this);
    let bits = e.get(shape, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
    let (mut index, mut child) = split_key(bits, key);
    let mut sign = key & 0x8000_0000;
    e.with_stack(0x210, |e, buffer| loop {
        child = child.wrapping_add(1);
        if sign == 0 {
            let array = e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsData);
            let count = e
                .mem
                .u32(array.wrapping_add(index.wrapping_mul(0x60)) + 0x14);
            if (child as i32) >= (count as i32) {
                index = index.wrapping_add(1);
                child = 0;
                if index >= e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsSize) {
                    if e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsSize) == 0 {
                        return 0xffff_ffff;
                    }
                    index = 0;
                    sign = 0x8000_0000;
                    child = 0xffff_ffff;
                    continue;
                }
            }
        } else {
            let array = e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsData);
            let count = e.mem.u32(array.wrapping_add(index << 6) + 0x18);
            if (child as i32) >= (count as i32) {
                index = index.wrapping_add(1);
                if index >= e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsSize) {
                    return 0xffff_ffff;
                }
                child = 0;
            }
        }
        let bits = e.get(shape, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
        let next = (index << (32u32.wrapping_sub(bits) & 31)) | sign | child;
        let found = e.vcall(this.addr(), 0x14, &args![next, buffer]).u32();
        if e.mem.u32(found + 0xc) != TRIANGLE_TYPE
            || !is_degenerate(e, found, buffer.addr() + 0x200)
        {
            return next;
        }
    })
}

// Typed from 00d55ce0
pub fn get_child_shape(e: &mut Engine, this: Ptr, key: u32, out: Ptr) -> Ptr {
    let shape = extended_shape_of(this);
    let bits = e.get(shape, HkpExtendedMeshShape::m_numBitsForSubpartIndex);
    let (index, child) = split_key(bits, key);
    if (key as i32) >= 0 {
        return e.with_stack(0x60, |e, local| {
            let subpart = if e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsSize) == 1 {
                this.addr() + 0x10
            } else {
                let array = e.get(shape, HkpExtendedMeshShape::m_trianglesSubpartsData);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d5_7090,
                    crate::havok::collision_agents::hkpextendedmeshshape_initialize_count(
                        e,
                        crate::word_as(local),
                        crate::word_as(index.wrapping_mul(0x60).wrapping_add(array))
                    )
                );
                local.addr()
            };
            fill_triangle(e, shape, subpart, child, out.addr());
            out
        });
    }
    e.with_stack(0x40, |e, local| {
        let array = e.get(shape, HkpExtendedMeshShape::m_shapesSubpartsData);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_70d0,
            crate::havok::collision_agents::hkpextendedmeshshape_initialize_count_2(
                e,
                crate::word_as(local),
                crate::word_as((index << 6).wrapping_add(array))
            )
        );
        convex_child(e, local.addr(), child, out)
    })
}

// Typed from 00d56070
pub fn build_welding_offsets(e: &mut Engine, this: Ptr, key: u32, info: u16) {
    let me = this.addr();
    if e.mem.u32(me + 0xd0) == 0 {
        rebuild_welding_offsets(e, me);
    }
    if (key as i32) >= 0 {
        let bits = e.mem.u32(me + 0xb0);
        let (index, child) = split_key(bits, key);
        let subparts = e.mem.u32(me + 0xb4);
        let first = e
            .mem
            .u32(index.wrapping_mul(0x60).wrapping_add(subparts) + 0x4c);
        let entry = child.wrapping_add(first);
        let welding = e.mem.u32(me + 0xcc);
        e.mem
            .set_u16(welding.wrapping_add(entry.wrapping_mul(2)), info);
    }
}

// Typed from 00d56160
pub fn get_num_child_shapes_in_triangles_subpart(
    e: &mut Engine,
    this: Ptr,
    part: u32,
    index: u32,
) -> i32 {
    let me = this.addr();
    let mut count = 0i32;
    let mut child = 0i32;
    if 0 < e.mem.i32(part + 0x14) {
        e.with_stack(0x210, |e, buffer| loop {
            let shift = 32u32.wrapping_sub(e.mem.u32(me + 0xb0));
            let key = (index << (shift & 31)) | child as u32;
            let shape = typed_call!(crate::havok::FAMILY, 0x00d5_5ce0, crate::havok::mesh_geometry::get_child_shape(e, Ptr::new(me + 0x10), key, buffer); inline);
            if !is_degenerate(e, shape.addr(), buffer.addr() + 0x200) {
                count += 1;
            }
            child += 1;
            if child >= e.mem.i32(part + 0x14) {
                break;
            }
        });
    }
    count
}

// Typed from 00d56200
pub fn clear_welding_data(e: &mut Engine, this: Ptr, welding_type: u32) {
    let me = this.addr();
    e.mem.set_u8(me + 0xd8, welding_type.to_le_bytes()[0]);
    if welding_type != 6 {
        rebuild_welding_offsets(e, me);
        return;
    }
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(me + 0xd4);
    e.mem.set_u32(me + 0xd0, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0xcc);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(2)],
        );
    }
    e.mem.set_u32(me + 0xcc, 0);
    e.mem.set_u32(me + 0xd4, 0x8000_0000);
}

// Typed from 00d562f0
pub fn expand_one_triangle_subparts(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    if e.mem.u32(me + 0xb8) == 0 {
        e.mem.set_u32(me + 0xb4, me + 0x20);
        e.mem.set_u32(me + 0xb8, 1);
        e.mem.set_u32(me + 0xbc, 0x8000_0001);
        return me + 0x20;
    }
    let array = me + 0xb4;
    let allocator = router_allocator(e);
    let size = e.mem.i32(array + 4);
    reserve_for(e, allocator, array, size.wrapping_add(1), 0x60);
    let at = e
        .mem
        .u32(array + 4)
        .wrapping_mul(0x60)
        .wrapping_add(e.mem.u32(array));
    if at != 0 {
        init_triangles_subpart(e, at);
    }
    let count = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
    (size as u32)
        .wrapping_mul(0x60)
        .wrapping_add(e.mem.u32(array))
}

// Typed from 00d563a0
pub fn add_triangles_subpart(e: &mut Engine, this: Ptr, subpart: u32) {
    let me = this.addr();
    let added = typed_call!(crate::havok::FAMILY, 0x00d5_62f0, crate::havok::mesh_geometry::expand_one_triangle_subparts(e, this); inline);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        TRIANGLES_SUBPART_COPY,
        crate::havok::inertia_vectors::hkpstorageextendedmeshshape_initialize_offset(
            e,
            crate::word_as(added),
            crate::word_as(subpart)
        )
    );
    let center = load4(e, me + 0xa0);
    let extents = load4(e, me + 0x90);
    let old_low = extended_zip_with(center, extents, |c, h| c - h);
    let old_high = extended_zip_with(extents, center, |h, c| h + c);
    let (corner_low, corner_high) = e.with_stack(0x20, |e, out| {
        typed_call!(crate::havok::FAMILY, 0x00d5_5680, crate::havok::mesh_geometry::box_triangle_subpart(e, added, me + 0x80, out.addr()); inline);
        (load4(e, out.addr()), load4(e, out.addr() + 0x10))
    });
    let radius = [e.mem.f32(me + 0xe4); 4];
    let new_high = extended_zip_with(corner_high, radius, |c, r| c + r);
    let new_low = extended_zip_with(corner_low, radius, |c, r| c - r);
    let low = extended_zip_with(old_low, new_low, minps);
    let high = extended_zip_with(old_high, new_high, maxps);
    store_center_and_extents(e, me, low, high);
    let last = e.mem.u32(me + 0xb8).wrapping_sub(1);
    let children = typed_call!(crate::havok::FAMILY, 0x00d5_6160, crate::havok::mesh_geometry::get_num_child_shapes_in_triangles_subpart(e, this, subpart, last); inline);
    let total = e.mem.u32(me + 0xe0);
    e.mem
        .set_u32(me + 0xe0, total.wrapping_add(children as u32));
}

// Typed from 00d56470
pub fn classify_transform(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    let me = this.addr();
    if flag == 0 {
        return this;
    }
    let differs = u32::from(translation_differs(e, me + 0x30));
    let angle = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_4c20,
        crate::havok::maths::quaternion_angle(e, crate::word_as(me + 0x20))
    );
    let rotated = if angle < e.mem.f32(TOLERANCE) { 0 } else { 2 };
    e.mem.set_u32(me + 0x3c, rotated | differs | 0x3f00_0000);
    this
}

// Typed from 00d56500
pub fn translate_convex_subpart(
    e: &mut Engine,
    this: Ptr,
    shapes: u32,
    count: i32,
    translation: u32,
) -> Ptr {
    let me = this.addr();
    init_shapes_subpart(e, me);
    for lane in 0..4 {
        let word = e.mem.u32(translation + 4 * lane);
        e.mem.set_u32(me + 0x30 + 4 * lane, word);
    }
    append_child_shapes(e, me, shapes, count);
    for lane in 0..4 {
        let word = e.mem.u32(IDENTITY_QUATERNION + 4 * lane);
        e.mem.set_u32(me + 0x20 + 4 * lane, word);
    }
    let differs = u32::from(translation_differs(e, translation));
    e.mem.set_u32(me + 0x3c, differs | 0x3f00_0000);
    this
}

// Typed from 00d56880
pub fn append_default_subpart(e: &mut Engine, this: Ptr) -> u32 {
    let array = this.addr() + 0xc0;
    let allocator = router_allocator(e);
    let size = e.mem.i32(array + 4);
    reserve_for(e, allocator, array, size.wrapping_add(1), 0x40);
    let at = (e.mem.u32(array + 4) << 6).wrapping_add(e.mem.u32(array));
    if at != 0 {
        init_shapes_subpart(e, at);
    }
    let count = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
    ((size as u32) << 6).wrapping_add(e.mem.u32(array))
}

// Typed from 00d56900
pub fn add_convex_subpart(e: &mut Engine, this: Ptr, subpart: u32) -> i32 {
    let me = this.addr();
    let added = typed_call!(crate::havok::FAMILY, 0x00d5_6880, crate::havok::mesh_geometry::append_default_subpart(e, this); inline);
    e.call(SHAPES_SUBPART_COPY, &args![added, subpart]);
    let center = load4(e, me + 0xa0);
    let extents = load4(e, me + 0x90);
    let old_low = extended_zip_with(center, extents, |c, h| c - h);
    let old_high = extended_zip_with(extents, center, |h, c| h + c);
    let (box_low, box_high) = e.with_stack(0x20, |e, out| {
        typed_call!(crate::havok::FAMILY, 0x00d5_58b0, crate::havok::mesh_geometry::box_child_subpart(e, out.addr(), added); inline);
        (load4(e, out.addr()), load4(e, out.addr() + 0x10))
    });
    let low = extended_zip_with(old_low, box_low, minps);
    let high = extended_zip_with(old_high, box_high, maxps);
    store_center_and_extents(e, me, low, high);
    let children = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_5520,
        crate::havok::fields::get_num_child_shapes_in_shapes_subpart(e, crate::word_as(subpart))
    );
    let total = e.mem.u32(me + 0xe0);
    e.mem.set_u32(me + 0xe0, total.wrapping_add(children));
    e.mem.i32(me + 0xc4).wrapping_sub(1)
}

// Typed from 00d56ab0
pub fn hkp_extended_mesh_shape_construct_ov2(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let me = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1410, crate::havok::lifecycle::hkp_shape_collection_constructor(e, crate::word_as(me), crate::word_as(EXTENDED_MESH_SHAPE_TYPE), 1u8); words me, EXTENDED_MESH_SHAPE_TYPE, 1u32);
    init_extended_mesh_shape(e, me);
    let triangles = me + 0xb4;
    for lane in 0..4 {
        let word = e.mem.u32(source + 0x20 + 4 * lane);
        e.mem.set_u32(me + 0x80 + 4 * lane, word);
    }
    let radius = x87_quiet(e.mem.f32(source + 0x50));
    e.mem.set_f32(me + 0xe4, radius);
    let key_bits = e.mem.u32(source + 0x30);
    e.mem.set_u32(me + 0xb0, key_bits);
    let welding_type = e.mem.u8(source + 0x4c);
    e.mem.set_u8(me + 0xd8, welding_type);
    let allocator = router_allocator(e);
    let capacity_word = e.mem.u32(me + 0xd4);
    let capacity = (capacity_word & 0x3fff_ffff) as i32;
    let welding_count = e.mem.i32(source + 0x44);
    if capacity < welding_count {
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(me + 0xcc);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(2)],
            );
        }
        let (block, granted) = e.with_stack(4, |e, size| {
            e.mem
                .set_u32(size.addr(), (welding_count as u32).wrapping_mul(2));
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        e.mem.set_u32(me + 0xcc, block);
        e.mem.set_i32(me + 0xd4, granted / 2);
    }
    e.mem.set_i32(me + 0xd0, welding_count);
    let destination = e.mem.u32(me + 0xcc);
    let origin = e.mem.u32(source + 0x40);
    for index in 0..welding_count.max(0) as u32 {
        let word = e.mem.u16(origin.wrapping_add(2 * index));
        e.mem.set_u16(destination.wrapping_add(2 * index), word);
    }
    let subparts = e.mem.i32(source + 0x38);
    if subparts == 1 {
        e.mem.set_u32(triangles, me + 0x20);
        e.mem.set_u32(triangles + 4, 1);
        e.mem.set_u32(triangles + 8, 0x8000_0001);
    } else {
        let allocator = router_allocator(e);
        reserve_for(e, allocator, triangles, subparts, 0x60);
        let size = e.mem.u32(triangles + 4);
        let mut at = size.wrapping_mul(0x60).wrapping_add(e.mem.u32(triangles));
        for _ in 0..subparts.wrapping_sub(size as i32).max(0) {
            if at != 0 {
                init_triangles_subpart(e, at);
            }
            at = at.wrapping_add(0x60);
        }
        e.mem.set_i32(triangles + 4, subparts);
    }
    e.mem.set_u32(me + 0xdc, 0);
    for index in 0..e.mem.i32(source + 0x38).max(0) as u32 {
        let origin = e.mem.u32(source + 0x34).wrapping_add(index * 0x38);
        let target = e.mem.u32(triangles).wrapping_add(index * 0x60);
        copy_source_subpart(e, origin, target);
    }
    typed_call!(crate::havok::FAMILY, 0x00d5_5950, crate::havok::mesh_geometry::recalc_aabb_extents(e, this); inline);
    let children = e
        .call(CONTAINER_GET_NUM_CHILD_SHAPES, &args![me + 0x10])
        .u32();
    e.mem.set_u32(me + 0xe0, children);
    this
}

// Typed from 00d5a630
pub fn hk_geometry_utility_create_convex_geometry_ov2(
    e: &mut Engine,
    vertices: u32,
    geometry: u32,
    planes: u32,
) {
    e.with_stack(0x14, |e, hull| {
        e.with_stack(0x10, |e, config| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6ca0,
                crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(hull))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_4d40,
                crate::havok::components::hkgp_convex_hull_build_config_build_config(
                    e,
                    crate::word_as(config)
                )
            );
            e.mem.set_u8(config.addr(), 1);
            let built = e
                .call(INERTIA_HULL_BUILD, &args![hull, vertices, config])
                .i32();
            if built != -1 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    CONVEX_HULL_GENERATE_GEOMETRY,
                    crate::havok::convex_hulls::generate_geometry(
                        e,
                        crate::word_as(hull),
                        crate::word_as(0u32),
                        crate::word_as(geometry)
                    )
                );
                let value = x87_to_float(float_to_x87(e.mem.f32(BUILD_INDICES_FLOAT)));
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    CONVEX_HULL_BUILD_INDICES,
                    crate::havok::data_containers::hkgp_convex_hull_build_indices(
                        e,
                        crate::word_as(hull),
                        crate::word_as(value),
                        crate::word_as(0u32)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    CONVEX_HULL_FETCH_PLANES,
                    crate::havok::convex_hulls::fetch_planes(
                        e,
                        crate::word_as(hull),
                        crate::word_as(planes)
                    )
                );
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6940,
                crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
            );
        });
    });
}

// Typed from 00d5a6e0
pub fn solve_symmetric_eigenvectors(
    e: &mut Engine,
    result: u32,
    matrix: u32,
    iterations: i32,
) -> u32 {
    e.with_stack(0x60, |e, frame| {
        let s = frame.addr();
        let load = |e: &Engine, offset: u32| e.mem.f32(s + offset);
        let store = |e: &mut Engine, offset: u32, value: f32| e.mem.set_f32(s + offset, value);
        let entry = |row: u32, lane: u32| matrix + 0x10 * row + 4 * lane;
        let mut x = X87::new();
        x.fldz();
        store(e, 0x24, x.fst_f32());
        x.fld_f32(load(e, 0x24));

        for row in 0..3u32 {
            let v = load4(e, matrix + 0x10 * row);
            let length = geometry_sum3(mul4(v, v)).sqrt();
            store(e, 0x30, length);
            x.fld_f32(length);
            let flags = x.fcom(1);
            if flags & 0x41 != 0 {
                x.pop();
            } else {
                x.fstp_st(1);
                let value = x.fstp_f32();
                store(e, 0x24, value);
                x.fld_f32(load(e, 0x24));
            }
        }
        x.fld_st(1);
        let flags = x.fcom(1);
        x.pop();
        if test_parity_even(flags, 0x44) {
            for lane in 0..3u32 {
                for row in 0..3u32 {
                    x.fld_f32(e.mem.f32(entry(row, lane)));
                    x.div(0, 1);
                    let value = x.fstp_f32();
                    e.mem.set_f32(entry(row, lane), value);
                }
            }
        }
        x.pop();
        let flags = x.fcom_m(float_to_x87(e.mem.f32(entry(2, 0))));
        x.fld_f32(e.mem.f32(entry(0, 0)));
        let copy = x.fstp_f32();
        store(e, 0x44, copy);
        if !test_parity_even(flags, 0x44) {
            x.fld_f32(e.mem.f32(entry(1, 1)));
            let value = x.fstp_f32();
            store(e, 0x48, value);
            x.fld_f32(e.mem.f32(entry(2, 2)));
            let value = x.fstp_f32();
            store(e, 0x4c, value);
            x.fld_f32(e.mem.f32(entry(1, 0)));
            let value = x.fstp_f32();
            store(e, 0x38, value);
            x.fld_f32(e.mem.f32(entry(2, 1)));
            for row in 0..3u32 {
                store4(e, matrix + 0x10 * row, [0.0; 4]);
            }
            let value = x.fstp_f32();
            store(e, 0x3c, value);
            let value = x.fstp_f32();
            store(e, 0x40, value);
            x.fld1();
            let one = x.fst_f32();
            e.mem.set_f32(entry(0, 0), one);
            e.mem.set_f32(entry(1, 1), x.fst_f32());
        } else {
            let value = x.fstp_f32();
            store(e, 0x40, value);
            x.fld_f32(e.mem.f32(entry(2, 0)));
            x.fld_f32(e.mem.f32(entry(1, 0)));
            x.mul(0, 0);
            x.fld_st(1);
            x.mulp(2);
            x.addp(1);
            let value = x.fstp_f32();
            store(e, 0x30, value);
            x.fld_f32(load(e, 0x30));
            call_on_st0(e, &mut x, GEOMETRY_X87_SQRT);
            let value = x.fstp_f32();
            store(e, 0x30, value);
            x.fld_f32(load(e, 0x30));
            let value = x.fstp_f32();
            store(e, 0x30, value);
            x.fld_f32(e.mem.f32(entry(1, 0)));
            x.fld_f32(load(e, 0x30));
            x.fld_st(0);
            x.divp(2);
            x.fxch(1);
            let value = x.fstp_f32();
            store(e, 0x2c, value);
            x.fld_f32(e.mem.f32(entry(2, 0)));
            x.div(0, 1);
            let value = x.fstp_f32();
            store(e, 0x30, value);
            x.fld_f32(e.mem.f32(entry(2, 2)));
            x.sub_m(float_to_x87(e.mem.f32(entry(1, 1))));
            x.fld_f32(load(e, 0x30));
            x.fld_st(0);
            x.mulp(2);
            x.fld_f32(load(e, 0x2c));
            x.fld_st(0);
            x.add(0, 1);
            x.mul_m(float_to_x87(e.mem.f32(entry(2, 1))));
            x.addp(3);
            x.fxch(2);
            let value = x.fstp_f32();
            store(e, 0x30, value);
            x.fld_f32(load(e, 0x30));
            x.fld_st(0);
            x.mul(0, 2);
            x.fld_f32(e.mem.f32(entry(1, 1)));
            x.add(0, 1);
            let value = x.fstp_f32();
            store(e, 0x48, value);
            x.subr_m(float_to_x87(e.mem.f32(entry(2, 2))));
            let value = x.fstp_f32();
            store(e, 0x4c, value);
            x.fxch(3);
            let value = x.fstp_f32();
            store(e, 0x38, value);
            x.fld_f32(e.mem.f32(entry(2, 1)));
            x.fld_st(2);
            x.mulp(4);
            x.subrp(3);
            x.fxch(2);
            let value = x.fstp_f32();
            store(e, 0x3c, value);
            x.fld1();
            e.mem.set_f32(entry(0, 0), x.fstp_f32());
            x.fldz();
            e.mem.set_f32(entry(1, 0), x.fst_f32());
            e.mem.set_f32(entry(2, 0), x.fst_f32());
            e.mem.set_f32(entry(0, 1), x.fst_f32());
            e.mem.set_f32(entry(0, 2), x.fstp_f32());
            e.mem.set_f32(entry(1, 1), x.fst_f32());
            x.fxch(1);
            e.mem.set_f32(entry(2, 1), x.fst_f32());
            e.mem.set_f32(entry(1, 2), x.fstp_f32());
            x.chs();
        }
        e.mem.set_f32(entry(2, 2), x.fstp_f32());

        x.fld_f32(e.mem.f32(OFF_DIAGONAL_LIMIT));
        let mut l = 0i32;
        e.mem.set_i32(s + 0x20, l);
        e.mem.set_i32(s + 0x2c, 2);
        loop {
            let mut round = 0i32;
            e.mem.set_i32(s + 0x28, round);
            if iterations > 0 {
                'rounds: loop {
                    let mut m = l;
                    'search: {
                        if e.mem.i32(s + 0x2c) >= 4 {
                            loop {
                                if off_diagonal_is_small(e, s, m) {
                                    break 'search;
                                }
                                if off_diagonal_is_small(e, s, m + 1) {
                                    m += 1;
                                    break 'search;
                                }
                                if off_diagonal_is_small(e, s, m + 2) {
                                    m += 2;
                                    break 'search;
                                }
                                if off_diagonal_is_small(e, s, m + 3) {
                                    m += 3;
                                    break 'search;
                                }
                                m += 4;
                                if m > -2 {
                                    break;
                                }
                            }
                        }
                        if m <= 1 {
                            loop {
                                if off_diagonal_is_small(e, s, m) {
                                    break 'search;
                                }
                                m += 1;
                                if m > 1 {
                                    break 'search;
                                }
                            }
                        }
                    }

                    if m == l {
                        break 'rounds;
                    }
                    x.pop();
                    let slot_d = |k: i32| (0x44 + 4 * k) as u32;
                    let slot_e = |k: i32| (0x38 + 4 * k) as u32;
                    x.fld_f32(load(e, slot_d(l + 1)));
                    x.sub_m(float_to_x87(load(e, slot_d(l))));
                    x.fld_f32(load(e, slot_e(l)));
                    x.add(0, 0);
                    x.divp(1);
                    let g = x.fstp_f32();
                    store(e, 0x18, g);
                    x.fld_f32(load(e, 0x18));
                    x.mul(0, 0);
                    x.add_m(e.mem.f64(ONE_AS_DOUBLE));
                    let value = x.fstp_f32();
                    store(e, 0x30, value);
                    x.fld_f32(load(e, 0x30));
                    call_on_st0(e, &mut x, GEOMETRY_X87_SQRT);
                    let value = x.fstp_f32();
                    store(e, 0x30, value);
                    x.fld_f32(load(e, 0x30));
                    let root = x.fstp_f32();
                    store(e, 0x14, root);
                    x.fldz();
                    x.fld_f32(load(e, 0x18));
                    let flags = x.fcom(1);
                    x.fld_f32(load(e, 0x14));
                    if test_parity_even(flags, 5) {
                        x.addp(1);
                    } else {
                        x.subp(1);
                    }
                    x.divr_m(float_to_x87(load(e, slot_e(l))));
                    x.fld_f32(load(e, slot_d(m)));
                    x.sub_m(float_to_x87(load(e, slot_d(l))));
                    let mut i = m - 1;
                    x.addp(1);
                    let value = x.fstp_f32();
                    store(e, 0x18, value);
                    x.fld1();
                    store(e, 0x1c, x.fst_f32());
                    let value = x.fstp_f32();
                    store(e, 0x14, value);
                    store(e, 0x24, x.fst_f32());
                    if i >= l {
                        x.pop();
                        x.fld_f32(load(e, 0x1c));
                        x.fld_f32(load(e, 0x14));
                        let mut row_pointer =
                            matrix.wrapping_add(((i as u32) << 4).wrapping_add(0x14));
                        loop {
                            x.fld_f32(load(e, slot_e(i)));
                            x.mulp(2);
                            x.fxch(1);
                            let f = x.fstp_f32();
                            store(e, 0x30, f);
                            x.mul_m(float_to_x87(load(e, slot_e(i))));
                            let b = x.fstp_f32();
                            store(e, 0x34, b);
                            x.fld_f32(load(e, 0x30));
                            x.fld_st(0);
                            x.abs();
                            let value = x.fstp_f32();
                            store(e, 0x1c, value);
                            x.fld_f32(load(e, 0x1c));
                            x.fld_f32(load(e, 0x18));
                            x.fld_st(0);
                            x.abs();
                            let value = x.fstp_f32();
                            store(e, 0x1c, value);
                            x.fld_f32(load(e, 0x1c));
                            let flags = x.fcom(2);
                            x.pop();
                            x.fstp_st(1);
                            if !test_parity_even(flags, 5) {
                                x.chs();
                                x.divrp(1);
                                let value = x.fstp_f32();
                                store(e, 0x18, value);
                                x.fld_f32(load(e, 0x18));
                                x.mul(0, 0);
                                x.add_m(e.mem.f64(ONE_AS_DOUBLE));
                                let value = x.fstp_f32();
                                store(e, 0x1c, value);
                                x.fld_f32(load(e, 0x1c));
                                call_on_st0(e, &mut x, GEOMETRY_X87_SQRT);
                                let value = x.fstp_f32();
                                store(e, 0x1c, value);
                                x.fld_f32(load(e, 0x1c));
                                x.divr_m(e.mem.f64(MINUS_ONE_AS_DOUBLE));
                                let value = x.fstp_f32();
                                store(e, 0x1c, value);
                                x.fld_f32(load(e, 0x18));
                                x.fld_f32(load(e, 0x1c));
                                x.fld_st(0);
                                x.mulp(2);
                                x.fxch(1);
                                let value = x.fstp_f32();
                                store(e, 0x14, value);
                                x.chs();
                                let value = x.fstp_f32();
                                store(e, 0x1c, value);
                                x.fld_f32(load(e, 0x30));
                                x.fld_f32(load(e, 0x1c));
                                x.fld_st(0);
                                x.divp(2);
                                x.fxch(1);
                                let value = x.fstp_f32();
                                store(e, slot_e(i + 1), value);
                                x.fld_f32(load(e, 0x14));
                            } else {
                                x.fxch(1);
                                x.chs();
                                x.divrp(1);
                                let value = x.fstp_f32();
                                store(e, 0x30, value);
                                x.fld_f32(load(e, 0x30));
                                x.mul(0, 0);
                                x.add_m(e.mem.f64(ONE_AS_DOUBLE));
                                let value = x.fstp_f32();
                                store(e, 0x1c, value);
                                x.fld_f32(load(e, 0x1c));
                                call_on_st0(e, &mut x, GEOMETRY_X87_SQRT);
                                let value = x.fstp_f32();
                                store(e, 0x1c, value);
                                x.fld_f32(load(e, 0x1c));
                                x.divr_m(e.mem.f64(MINUS_ONE_AS_DOUBLE));
                                let value = x.fstp_f32();
                                store(e, 0x14, value);
                                x.fld_f32(load(e, 0x30));
                                x.fld_f32(load(e, 0x14));
                                x.fld_st(0);
                                x.mulp(2);
                                x.fxch(1);
                                let value = x.fstp_f32();
                                store(e, 0x1c, value);
                                x.chs();
                                let value = x.fstp_f32();
                                store(e, 0x14, value);
                                x.fld_f32(load(e, 0x18));
                                x.fld_f32(load(e, 0x14));
                                x.fld_st(0);
                                x.divp(2);
                                x.fxch(1);
                                let value = x.fstp_f32();
                                store(e, slot_e(i + 1), value);
                                x.fld_f32(load(e, 0x1c));
                                x.fxch(1);
                            }

                            x.fld_f32(load(e, slot_d(i + 1)));
                            i -= 1;
                            x.sub_m(float_to_x87(load(e, 0x24)));
                            let value = x.fstp_f32();
                            store(e, 0x18, value);
                            x.fld_f32(load(e, slot_d(i + 1)));
                            x.fld_f32(load(e, 0x18));
                            x.fld_st(0);
                            x.subp(2);
                            x.fld_st(3);
                            x.mulp(2);
                            x.fld_f32(load(e, 0x34));
                            x.fld_st(0);
                            x.add(0, 1);
                            x.mul(0, 4);
                            x.addp(3);
                            x.fxch(2);
                            let value = x.fstp_f32();
                            store(e, 0x14, value);
                            x.fld_st(3);
                            x.fld_f32(load(e, 0x14));
                            x.fld_st(0);
                            x.mulp(2);
                            x.fxch(1);
                            let value = x.fstp_f32();
                            store(e, 0x24, value);
                            x.fld_f32(load(e, 0x24));
                            x.addp(2);
                            x.fxch(1);
                            let value = x.fstp_f32();
                            store(e, slot_d(i + 2), value);
                            x.mul(0, 2);
                            x.subrp(1);
                            let value = x.fstp_f32();
                            store(e, 0x18, value);

                            for (upper, lower) in [(-4i32, -0x14i32), (0, -0x10), (4, -0xc)] {
                                let upper_at = row_pointer.wrapping_add(upper as u32);
                                let lower_at = row_pointer.wrapping_add(lower as u32);
                                x.fld_f32(e.mem.f32(upper_at));
                                let value = x.fstp_f32();
                                store(e, 0x14, value);
                                x.fld_f32(e.mem.f32(lower_at));
                                x.mul(0, 2);
                                x.fld_st(1);
                                x.fld_f32(load(e, 0x14));
                                x.fld_st(0);
                                x.mulp(2);
                                x.fxch(2);
                                x.addp(1);
                                let value = x.fstp_f32();
                                e.mem.set_f32(upper_at, value);
                                x.fld_f32(e.mem.f32(lower_at));
                                x.mul(0, 2);
                                x.fld_st(3);
                                x.mulp(2);
                                x.subrp(1);
                                let value = x.fstp_f32();
                                e.mem.set_f32(lower_at, value);
                            }
                            row_pointer = row_pointer.wrapping_sub(0x10);
                            if i < e.mem.i32(s + 0x20) {
                                break;
                            }
                        }
                        x.pop();
                        x.pop();
                        x.fldz();
                    }

                    x.fld_f32(load(e, slot_d(l)));
                    x.sub_m(float_to_x87(load(e, 0x24)));
                    let value = x.fstp_f32();
                    store(e, slot_d(l), value);
                    x.fld_f32(load(e, 0x18));
                    let value = x.fstp_f32();
                    store(e, slot_e(l), value);
                    round += 1;
                    let value = x.fstp_f32();
                    store(e, slot_e(m), value);
                    x.fld_f32(e.mem.f32(OFF_DIAGONAL_LIMIT));
                    e.mem.set_i32(s + 0x28, round);
                    if round >= iterations {
                        break 'rounds;
                    }
                }
            }

            if round == iterations {
                x.pop();
                e.mem.set_u8(result, 0);
                return;
            }
            let remaining = e.mem.i32(s + 0x2c) - 1;
            l += 1;
            e.mem.set_i32(s + 0x20, l);
            e.mem.set_i32(s + 0x2c, remaining);
            if remaining <= -1 {
                x.pop();
                e.mem.set_u8(result, 1);
                return;
            }
        }
    });
    result
}

// Typed from 00d5ac50
pub fn solve_basis(
    e: &mut Engine,
    result: u32,
    matrix: u32,
    out_x: u32,
    out_y: u32,
    out_z: u32,
) -> u32 {
    typed_call!(crate::havok::FAMILY, 0x00d5_a6e0, crate::havok::mesh_geometry::solve_symmetric_eigenvectors(e, result, matrix, 0x1e); inline);
    if e.mem.u8(result) == 0 {
        let zero = e.mem.f32(ZERO_FLOAT);
        let one = e.mem.f32(ONE_FLOAT_UTILITY);
        store4(e, out_x, [one, zero, zero, zero]);
        store4(e, out_y, [zero, one, zero, zero]);
        store4(e, out_z, [zero, zero, one, zero]);
        return result;
    }
    for (offset, target) in [(0u32, out_x), (0x10, out_y), (0x20, out_z)] {
        for lane in 0..4 {
            let word = e.mem.u32(matrix + offset + 4 * lane);
            e.mem.set_u32(target + 4 * lane, word);
        }
    }
    let row_x = load4(e, out_x);
    let row_y = load4(e, out_y);
    let row_z = load4(e, out_z);
    let cross = sub4(
        mul4(rotate_c9(row_x), rotate_d2(row_y)),
        mul4(rotate_d2(row_x), rotate_c9(row_y)),
    );
    let triple = geometry_sum3(mul4(cross, row_z));
    let flags = compare_flags(0.0, float_to_x87(triple));
    if flags & 0x41 == 0 {
        for lane in 0..4 {
            let mask = e.mem.u32(GEOMETRY_SIGN_MASK + 4 * lane);
            let word = e.mem.u32(out_z + 4 * lane) ^ mask;
            e.mem.set_u32(out_z + 4 * lane, word);
        }
    }
    result
}

// Typed from 00d5ad60
pub fn compare_floats(e: &mut Engine, a: u32, b: u32, epsilon: f32) -> bool {
    let mut x = X87::new();
    x.fld_f32(e.mem.f32(a));
    x.sub_m(float_to_x87(e.mem.f32(b)));
    let difference = x.fstp_f32();
    x.fld_f32(difference);
    x.abs();
    let magnitude = x.fstp_f32();
    x.fld_f32(magnitude);
    x.fld_f32(epsilon);
    let flags = x.fcom(1);
    x.pop();
    x.pop();
    flags & 0x41 == 0
}

// Typed from 00d5ae60
pub fn box_in_basis(
    e: &mut Engine,
    vertices: u32,
    basis: u32,
    count: u32,
    stride: u32,
    half_extents: u32,
    centre: u32,
) {
    let product = i64::from(count as i32) * 0x5555_5556i64;
    let high = (product >> 32) as i32;
    let runs = high.wrapping_add(((high as u32) >> 31) as i32);
    let mut minimum = [e.mem.f32(START_MINIMUM); 4];
    let mut maximum = [e.mem.f32(START_MAXIMUM); 4];
    let zero = e.mem.f32(ZERO_FLOAT);
    if runs > 0 {
        let mut point_at = vertices;
        for _ in 0..runs {
            for point_index in 0..3 {
                let p = [
                    e.mem.f32(point_at),
                    e.mem.f32(point_at + 4),
                    e.mem.f32(point_at + 8),
                    zero,
                ];
                point_at = point_at.wrapping_add(stride);
                for axis in 0..3usize {
                    let row = load4(e, basis + 0x10 * u32::try_from(axis).unwrap());
                    let products = if point_index == 2 {
                        mul4(p, row)
                    } else {
                        mul4(row, p)
                    };
                    let dot = float_to_x87(geometry_sum3(products));
                    if compare_flags(float_to_x87(minimum[axis]), dot) & 0x41 == 0 {
                        minimum[axis] = x87_to_float(dot);
                    }
                    if !test_parity_even(compare_flags(float_to_x87(maximum[axis]), dot), 5) {
                        maximum[axis] = x87_to_float(dot);
                    }
                }
            }
        }
    }
    let half = [e.mem.f32(HALF_FLOAT); 4];
    let extent = sub4(maximum, minimum);
    let centre_local = mul4(half, add4(maximum, minimum));
    store4(e, half_extents, mul4(half, extent));
    let row0 = load4(e, basis);
    let row1 = load4(e, basis + 0x10);
    let row2 = load4(e, basis + 0x20);
    let first = mul4([centre_local[0]; 4], row0);
    let second = add4(mul4([centre_local[1]; 4], row1), first);
    let third = add4(mul4([centre_local[2]; 4], row2), second);
    store4(e, centre, third);
}

// Typed from 00d5b2a0
pub fn volume_gradient(
    e: &mut Engine,
    params: u32,
    vertices: u32,
    count: u32,
    stride: u32,
    epsilon: f32,
    gradient: u32,
) {
    e.with_stack(0x20, |e, work| {
        let w = work.addr();
        copy_vec4(e, params, w);
        copy_vec4(e, params + 0x10, w + 0x10);
        let base = x87_quiet({
            let parameters = args![params, stride, vertices, count];
            e.inline_helper().call(0x00d5_b0c0, &parameters).f32()
        });
        let mut x = X87::new();
        x.fld_f32(epsilon);
        x.fld1();
        x.divrp(1);
        let inverse = x.fstp_f32();
        for row in 0..2u32 {
            for lane in 0..3u32 {
                let slot = w + 0x10 * row + 4 * lane;
                x.fld_f32(epsilon);
                x.add_m(float_to_x87(e.mem.f32(slot)));
                let bumped = x.fstp_f32();
                e.mem.set_f32(slot, bumped);
                let value = x87_quiet({
                    let parameters = args![w, stride, vertices, count];
                    e.inline_helper().call(0x00d5_b0c0, &parameters).f32()
                });
                x.fld_f32(value);
                x.sub_m(float_to_x87(base));
                x.mul_m(float_to_x87(inverse));
                let slope = x.fstp_f32();
                e.mem.set_f32(gradient + 0x10 * row + 4 * lane, slope);
                x.fld_f32(e.mem.f32(params + 0x10 * row + 4 * lane));
                let restored = x.fstp_f32();
                e.mem.set_f32(slot, restored);
            }
            let minus_one = e.mem.f32(MINUS_ONE_FLOAT);
            let current = load4(e, gradient + 0x10 * row);
            store4(e, gradient + 0x10 * row, mul4([minus_one; 4], current));
        }
        let row0 = load4(e, gradient);
        let row1 = load4(e, gradient + 0x10);
        let total = geometry_sum3(mul4(row0, row0)) + geometry_sum3(mul4(row1, row1));
        x.fld1();
        x.fld_f32(total);
        let flags = x.fcom(1);
        x.fstp_st(1);
        if flags & 0x41 != 0 {
            x.pop();
            assert!(x.is_empty());
            return;
        }
        call_on_st0(e, &mut x, GEOMETRY_X87_SQRT);
        let length = x.fstp_f32();
        x.fld_f32(length);
        x.fld1();
        x.divrp(1);
        let scale = x.fstp_f32();
        store4(e, gradient, mul4([scale; 4], row0));
        let second = load4(e, gradient + 0x10);
        store4(e, gradient + 0x10, mul4([scale; 4], second));
        assert!(x.is_empty());
    });
}

// Typed from 00d5b440
pub fn orthonormalize_rows(e: &mut Engine, work: u32, source: u32, delta: u32, t: f32) {
    for row in 0..2u32 {
        let at = work + 0x10 * row;
        copy_vec4(e, source + 0x10 * row, at);
        let moved = mul4([t; 4], load4(e, delta + 0x10 * row));
        let sum = add4(moved, load4(e, at));
        store4(e, at, sum);
    }
    let zero = e.mem.f32(ZERO_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let w0 = load4(e, work);
    let n0 = geometry_normalised(w0, zero, half, three);
    let w1 = load4(e, work + 0x10);
    store4(e, work, n0);
    let dot = x87_quiet(geometry_sum3(mul4(n0, w1)));
    let reduced = sub4(load4(e, work + 0x10), mul4([dot; 4], n0));
    store4(e, work + 0x10, reduced);
    let n1 = geometry_normalised(load4(e, work + 0x10), zero, half, three);
    store4(e, work + 0x10, n1);
    let cross = sub4(
        mul4(rotate_d2(n1), rotate_c9(n0)),
        mul4(rotate_c9(n1), rotate_d2(n0)),
    );
    store4(e, work + 0x20, cross);
    let n2 = geometry_normalised(load4(e, work + 0x20), zero, half, three);
    store4(e, work + 0x20, n2);
}

// Typed from 00d5b640
#[allow(clippy::too_many_arguments)]
pub fn minimize_along_line(
    e: &mut Engine,
    rows: u32,
    stride: u32,
    vertices: u32,
    count: u32,
    step: f32,
    delta: u32,
    iterations: i32,
) -> f32 {
    e.with_stack(0x30, |e, work| {
        let w = work.addr();
        let move_to = |e: &mut Engine, t: f32| {
            typed_call!(crate::havok::FAMILY, 0x00d5_b440, crate::havok::mesh_geometry::orthonormalize_rows(e, w, rows, delta, t); inline);
        };
        let value_at =
            |e: &mut Engine| -> f32 { x87_quiet({let parameters=args![w, stride, vertices, count]; e.inline_helper().call(0x00d5_b0c0,&parameters).f32()}) };
        let failed = |e: &Engine| x87_quiet(e.mem.f32(MINUS_ONE_FLOAT));
        let load = float_to_x87;
        let step = x87_quiet(step);



        let mut best;
        let mut low;
        let mut high;
        let mut high_value;
        let mut left = 0.0f32;
        let start = x87_quiet({let parameters=args![rows, stride, vertices, count]; e.inline_helper().call(0x00d5_b0c0,&parameters).f32()});
        move_to(e, step);
        let stepped = value_at(e);
        let start_above = compare_flags(load(start), load(stepped)) & 0x41 == 0;
        if start_above {
            low = step;
            high = step;
            best = stepped;
            high_value = 0.0f32;
            if iterations > 0 {
                let mut counter = 0i32;
                loop {
                    let mut x = X87::new();
                    x.fld_f32(high);
                    x.mul_m(e.mem.f64(GROWTH_AS_DOUBLE));
                    high = x.fstp_f32();
                    move_to(e, high);
                    high_value = value_at(e);
                    if compare_flags(load(high_value), load(best)) & 0x41 == 0 {
                        break;
                    }
                    best = x87_quiet(high_value);
                    low = x87_quiet(high);
                    if counter == iterations.wrapping_sub(1) {
                        return x87_quiet(high);
                    }
                    counter += 1;
                    if counter >= iterations {
                        break;
                    }
                }
            }
        } else {
            high = step;
            low = step;
            high_value = stepped;
            best = 0.0f32;
            if iterations > 0 {
                let mut counter = 0i32;
                loop {
                    let mut x = X87::new();
                    x.fld_f32(low);
                    x.add_m(e.mem.f64(ZERO_AS_DOUBLE));
                    x.mul_m(e.mem.f64(HALF_AS_DOUBLE));
                    low = x.fstp_f32();
                    move_to(e, low);
                    best = value_at(e);
                    if compare_flags(load(start), load(best)) & 0x41 == 0
                        && compare_flags(load(stepped), load(best)) & 0x41 == 0
                    {
                        break;
                    }
                    if counter == iterations.wrapping_sub(1) {
                        return failed(e);
                    }
                    counter += 1;
                    if counter >= iterations {
                        break;
                    }
                }
            }
        }

        let zero = e.mem.f64(ZERO_AS_DOUBLE);
        let ordered = test_parity_even(compare_flags(load(low), zero), 5)
            && test_parity_even(compare_flags(load(high), load(low)), 5)
            && test_parity_even(compare_flags(load(start), load(best)), 5)
            && test_parity_even(compare_flags(load(high_value), load(best)), 5);
        if !ordered {
            return failed(e);
        }
        let mut x = X87::new();
        x.fld(e.mem.f64(FIVE_AS_DOUBLE));
        call_on_st0(e, &mut x, GEOMETRY_X87_SQRT);
        let root = x.fstp_f32();
        x.fld_f32(root);
        x.subr_m(e.mem.f64(THREE_AS_DOUBLE));
        x.mul_m(e.mem.f64(HALF_AS_DOUBLE));
        let ratio = x.fstp_f32();
        if iterations <= 0 {
            return x87_quiet(low);
        }
        let mut remaining = iterations;
        loop {
            let mut x = X87::new();
            x.fld_f32(ratio);
            x.fld_f32(low);
            x.fld_st(0);
            x.sub_m(load(left));
            let lower_gap = x.fstp_f32();
            x.fld_f32(high);
            x.sub(0, 1);
            let upper_gap = x.fstp_f32();
            x.fld_f32(lower_gap);
            x.fld_f32(upper_gap);
            let flags = x.fcom(1);
            if test_parity_even(flags, 5) {
                x.fstp_st(1);
                x.mulp(2);
                x.addp(1);
                let t = x.fstp_f32();
                move_to(e, t);
                let value = value_at(e);
                if compare_flags(load(best), load(value)) & 0x41 != 0 {
                    high = x87_quiet(t);
                } else {
                    left = x87_quiet(low);
                    low = x87_quiet(t);
                    best = x87_quiet(value);
                }
            } else {
                x.pop();
                x.mulp(2);
                x.subrp(1);
                let t = x.fstp_f32();
                move_to(e, t);
                let value = value_at(e);
                if compare_flags(load(best), load(value)) & 0x41 != 0 {
                    left = x87_quiet(t);
                } else {
                    high = x87_quiet(low);
                    low = x87_quiet(t);
                    best = x87_quiet(value);
                }
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
        x87_quiet(low)
    })
}

// Typed from 00d5b990
pub fn optimize_box_basis(
    e: &mut Engine,
    work: u32,
    stride: u32,
    vertices: u32,
    count: u32,
    source: u32,
    iterations: i32,
) -> f32 {
    let mut step = x87_quiet(e.mem.f32(FIRST_STEP));
    let mut best = x87_quiet({
        let parameters = args![source, stride, vertices, count];
        e.inline_helper().call(0x00d5_b0c0, &parameters).f32()
    });
    for row in 0..3u32 {
        copy_vec4(e, source + 0x10 * row, work + 0x10 * row);
    }
    if iterations <= 0 {
        return best;
    }
    e.with_stack(0x50, |e, frame| {
        let gradient = frame.addr();
        let saved = gradient + 0x20;
        let mut round = 0i32;
        loop {
            let epsilon = x87_quiet(e.mem.f32(GRADIENT_EPSILON));
            for row in 0..3u32 {
                copy_vec4(e, work + 0x10 * row, saved + 0x10 * row);
            }
            typed_call!(crate::havok::FAMILY, 0x00d5_b2a0, crate::havok::mesh_geometry::volume_gradient(e, work, vertices, count, stride, epsilon, gradient); inline);
            let answer = x87_quiet(typed_call!(crate::havok::FAMILY, 0x00d5_b640, crate::havok::mesh_geometry::minimize_along_line(e, work, stride, vertices, count, step, gradient, iterations); inline));
            step = answer;
            if !test_parity_even(compare_flags(float_to_x87(answer), 0.0), 5) {
                return best;
            }
            typed_call!(crate::havok::FAMILY, 0x00d5_b440, crate::havok::mesh_geometry::orthonormalize_rows(e, work, work, gradient, answer); inline);
            let old = best;
            best = x87_quiet({let parameters=args![work, stride, vertices, count]; e.inline_helper().call(0x00d5_b0c0,&parameters).f32()});
            if compare_flags(float_to_x87(best), float_to_x87(old)) & 0x41 == 0 {
                for row in 0..3u32 {
                    copy_vec4(e, saved + 0x10 * row, work + 0x10 * row);
                }
                return old;
            }
            let stop = x87_quiet(e.mem.f32(STOP_STEP));
            if compare_flags(float_to_x87(stop), float_to_x87(step)) & 0x41 == 0 {
                return best;
            }
            round += 1;
            if round >= iterations {
                return best;
            }
        }
    })
}

// Typed from 00d5bb10
pub fn two_point_sphere(e: &mut Engine, out: u32, a: u32, b: u32, margin: f32) {
    let va = load4(e, a);
    let vb = load4(e, b);
    let half = [e.mem.f32(HALF_FLOAT); 4];
    let h = mul4(half, sub4(vb, va));
    let length = geometry_sum3(mul4(h, h)).sqrt();
    let mut x = X87::new();
    x.fld_f32(length);
    x.add_m(float_to_x87(margin));
    store4(e, out, add4(va, h));
    let radius = x.fstp_f32();
    e.mem.set_f32(out + 0xc, radius);
}

// Typed from 00d5bb80
pub fn three_point_sphere(e: &mut Engine, out: u32, a: u32, b: u32, c: u32, margin: f32) {
    let va = load4(e, a);
    let u = sub4(load4(e, b), va);
    let v = sub4(load4(e, c), va);
    let n = sub4(
        mul4(rotate_c9(u), rotate_d2(v)),
        mul4(rotate_d2(u), rotate_c9(v)),
    );
    let squared = geometry_sum3(mul4(n, n));
    let mut x = X87::new();
    x.fld_f32(squared);
    x.divr_m(e.mem.f64(HALF_AS_DOUBLE));
    let k = x.fstp_f32();
    let vv = geometry_sum3(mul4(v, v));
    let uu = geometry_sum3(mul4(u, u));
    let first = mul4(
        sub4(
            mul4(rotate_c9(n), rotate_d2(u)),
            mul4(rotate_d2(n), rotate_c9(u)),
        ),
        [vv; 4],
    );
    let second = mul4(
        sub4(
            mul4(rotate_d2(n), rotate_c9(v)),
            mul4(rotate_c9(n), rotate_d2(v)),
        ),
        [uu; 4],
    );
    let numerator = add4(add4(first, [0.0; 4]), second);
    let offset = mul4(numerator, [k; 4]);
    let radius = geometry_sum3(mul4(offset, offset)).sqrt();
    x.fld_f32(radius);
    x.add_m(float_to_x87(margin));
    store4(e, out, add4(va, offset));
    let result = x.fstp_f32();
    e.mem.set_f32(out + 0xc, result);
}

// Typed from 00d5bce0
pub fn four_point_sphere(e: &mut Engine, out: u32, a: u32, b: u32, c: u32, d: u32, margin: f32) {
    let va = load4(e, a);
    let vb = load4(e, b);
    let vd = load4(e, d);
    let vc = load4(e, c);
    let u2 = sub4(vc, va);
    let u3 = sub4(vd, va);
    let u1 = sub4(vb, va);
    let s3 = geometry_sum3(mul4(u3, u3));
    let s2 = geometry_sum3(mul4(u2, u2));
    let s1 = geometry_sum3(mul4(u1, u1));
    let mut x = X87::new();
    x.fld_f32(u3[2]);
    x.fld_st(0);
    x.fld_f32(u2[1]);
    x.fld_st(0);
    x.mulp(2);
    x.fld_f32(u3[1]);
    x.fld_st(0);
    x.fld_f32(u2[2]);
    x.fld_st(0);
    x.mulp(2);
    x.fxch(4);
    x.subrp(1);
    x.mul_m(float_to_x87(u1[0]));
    x.fld_f32(u2[0]);
    x.fld_st(0);
    x.mulp(6);
    x.fld_f32(u3[0]);
    x.fld_st(0);
    x.mulp(6);
    x.fxch(6);
    x.subrp(5);
    x.fld_f32(u1[1]);
    x.mulp(5);
    x.fxch(1);
    x.subrp(4);
    x.mulp(1);
    x.fxch(3);
    x.mulp(1);
    x.subp(2);
    x.fld_f32(u1[2]);
    x.mulp(2);
    x.addp(1);
    let determinant = x.fstp_f32();
    x.fld_f32(determinant);
    x.divr_m(e.mem.f64(HALF_AS_DOUBLE));
    let k = x.fstp_f32();
    let cross = |left: Vec4, right: Vec4| {
        sub4(
            mul4(rotate_c9(left), rotate_d2(right)),
            mul4(rotate_d2(left), rotate_c9(right)),
        )
    };
    let first = mul4(cross(u1, u2), [s3; 4]);
    let with_zero = add4(first, [0.0; 4]);
    let second = mul4(cross(u3, u1), [s2; 4]);
    let third = mul4(cross(u2, u3), [s1; 4]);
    let offset = mul4(add4(add4(with_zero, second), third), [k; 4]);
    let radius = geometry_sum3(mul4(offset, offset)).sqrt();
    x.fld_f32(radius);
    x.add_m(float_to_x87(margin));
    store4(e, out, add4(va, offset));
    let result = x.fstp_f32();
    e.mem.set_f32(out + 0xc, result);
}

// Typed from 00d5beb0
pub fn enclose_points(
    e: &mut Engine,
    out: u32,
    points: u32,
    count: u32,
    support: u32,
    margin: f32,
) -> u32 {
    let margin = x87_quiet(margin);
    e.with_stack(0x10, |e, sphere| {
        let at = sphere.addr();
        let below = |n: u32| points.wrapping_sub(0x10 * n);
        if support > 3 {
            typed_call!(crate::havok::FAMILY, 0x00d5_bce0, crate::havok::mesh_geometry::four_point_sphere(e, at, below(1), below(2), below(3), below(4), margin); inline);
            copy_vec4(e, at, out);
            return;
        }
        let initial = match support {
            0 => [0.0, 0.0, 0.0, x87_quiet(e.mem.f32(MINUS_ONE_FLOAT))],
            1 => {
                let mut point = load4(e, below(1));
                point[3] = margin;
                point
            }
            2 => {
                typed_call!(crate::havok::FAMILY, 0x00d5_bb10, crate::havok::mesh_geometry::two_point_sphere(e, at, below(1), below(2), margin); inline);
                load4(e, at)
            }
            _ => {
                typed_call!(crate::havok::FAMILY, 0x00d5_bb80, crate::havok::mesh_geometry::three_point_sphere(e, at, below(1), below(2), below(3), margin); inline);
                load4(e, at)
            }
        };
        store4(e, out, initial);
        let count = count as i32;
        let mut index = 0i32;
        let mut current = points;
        while index < count {
            let centre = load4(e, out);
            let point = load4(e, current);
            let offset = sub4(point, centre);
            let distance = geometry_sum3(mul4(offset, offset)).sqrt();
            let radius = e.mem.f32(out + 0xc);
            let flags = compare_flags(float_to_x87(radius), float_to_x87(distance));
            if !test_parity_even(flags, 5) {
                let mut cursor = current;
                for _ in 0..index {
                    let lower = cursor.wrapping_sub(0x10);
                    let moved = load4(e, cursor);
                    copy_vec4(e, lower, cursor);
                    store4(e, lower, moved);
                    cursor = lower;
                }
                typed_call!(crate::havok::FAMILY, 0x00d5_beb0, crate::havok::mesh_geometry::enclose_points(e,
                    at,
                    points.wrapping_add(0x10),
                    index as u32,
                    support.wrapping_add(1),
                    margin); inline);
                copy_vec4(e, at, out);
            }
            index += 1;
            current = current.wrapping_add(0x10);
        }
    });
    out
}

// Typed from 00d5c060
pub fn hk_geometry_utility_create_min_bounding_sphere(
    e: &mut Engine,
    out: u32,
    vertices: u32,
    epsilon: f32,
) -> u32 {
    let count = e.mem.u32(vertices + 4);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e
        .call(EASY_ALLOC, &args![allocator, count.wrapping_shl(4)])
        .u32();
    let stride_words = {
        let stride = e.mem.i32(vertices + 8);
        let adjusted = stride.wrapping_add(((stride >> 31) as u32 & 3) as i32);
        (adjusted >> 2) as u32
    };
    let stride = stride_words.wrapping_mul(4);
    let mut index = 0i32;
    if e.mem.i32(vertices + 4) > 0 {
        let mut source = 0u32;
        let mut target = block;
        loop {
            for lane in 0..3 {
                let data = e.mem.u32(vertices);
                let value = x87_to_float(float_to_x87(
                    e.mem.f32(data.wrapping_add(source).wrapping_add(4 * lane)),
                ));
                e.mem.set_f32(target + 4 * lane, value);
            }
            index += 1;
            target = target.wrapping_add(0x10);
            source = source.wrapping_add(stride);
            if index >= e.mem.i32(vertices + 4) {
                break;
            }
        }
    }
    let radius = x87_to_float(float_to_x87(epsilon));
    let count = e.mem.u32(vertices + 4);
    typed_call!(crate::havok::FAMILY, 0x00d5_beb0, crate::havok::mesh_geometry::enclose_points(e, out, block, count, 0u32, radius); inline);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        EASY_FREE,
        crate::havok::world_shapes::hk_memory_router_easy_free(
            e,
            crate::word_as(allocator),
            crate::word_as(block)
        )
    );
    out
}

// Typed from 00d5c110
pub fn hk_geometry_utility_create_geometry_from_plane_equations(
    e: &mut Engine,
    planes: u32,
    geometry: u32,
) {
    e.with_stack(0xc, |e, array| {
        let at = array.addr();
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            CONVEX_VERTICES_FROM_PLANES,
            crate::havok::allocator_tables::get_convex_vertices_from_plane_equations(
                e,
                crate::word_as(planes),
                crate::word_as(array)
            )
        );
        let count = e.mem.i32(at + 4);
        if count > 0 {
            let data = e.mem.u32(at);
            e.with_stack(0xc, |e, strided| {
                let record = strided.addr();
                e.mem.set_u32(record + 4, count as u32);
                e.mem.set_u32(record, data);
                e.mem.set_u32(record + 8, 0x10);
                {
                    let parameters = args![record, geometry];
                    e.inline_helper().call(0x00d5_a5e0, &parameters);
                };
            });
        } else {
            e.mem.set_u32(geometry + 0x10, 0);
            e.mem.set_u32(geometry + 4, 0);
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(at + 8);
        e.mem.set_u32(at + 4, 0);
        if (capacity as i32) >= 0 {
            let bytes = (capacity & 0x3fff_ffff) << 4;
            let data = e.mem.u32(at);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00d5c1a0
pub fn get_mean_and_covariance(
    e: &mut Engine,
    vertices: u32,
    count: i32,
    stride: u32,
    covariance: u32,
    mean: u32,
    jitter: u8,
) {
    let triangles = count / 3;
    let zero = e.mem.f32(ZERO_FLOAT);
    e.with_stack(0x40, |e, frame| {
        let array = frame.addr();
        let generator = array + 0x10;
        let random = array + 0x20;
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let size = e.mem.i32(array + 4);
        let wanted = size.wrapping_add(triangles);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < wanted {
            let doubled = capacity.wrapping_add(capacity);
            let new_capacity = if wanted < doubled { doubled } else { wanted };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(array),
                    crate::word_as(new_capacity),
                    crate::word_as(0x10u32)
                )
            );
        }
        e.mem.set_i32(array + 4, size.wrapping_add(triangles));
        let mut record = e.mem.u32(array).wrapping_add((size as u32) << 4);
        let zero_vector = [0.0f32; 4];
        store4(e, covariance, zero_vector);
        store4(e, covariance + 0x10, zero_vector);
        store4(e, covariance + 0x20, zero_vector);
        let mut total = 0.0f32;
        let mut weighted = zero_vector;
        if triangles <= 0 {
            store4(e, mean, zero_vector);
            for (offset, one) in [(0u32, 1.0f32), (0x14, 1.0), (0x28, 1.0)] {
                e.mem.set_f32(covariance + offset, one);
            }
        } else {
            let mut vertex = vertices;
            let nine = e.mem.f64(NINE_AS_DOUBLE);
            let third = e.mem.f32(THIRD_FLOAT);
            for _ in 0..triangles {
                let mut read = |e: &Engine| {
                    let v = [
                        e.mem.f32(vertex),
                        e.mem.f32(vertex + 4),
                        e.mem.f32(vertex + 8),
                        zero,
                    ];
                    vertex = vertex.wrapping_add(stride);
                    v
                };
                let a = read(e);
                let b = read(e);
                let c = read(e);
                let ab = if jitter != 0 {
                    e.mem.set_u32(generator, count as u32);
                    e.mem.set_u32(generator + 4, count as u32);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        RANDOM_VECTOR,
                        crate::havok::constraint_context::initialize_two_pow_minus_32(
                            e,
                            crate::word_as(generator),
                            crate::word_as(random)
                        )
                    );
                    let scale = e.mem.f32(JITTER_SCALE);
                    let r = load4(e, random);
                    sub4(add4(mul4([scale; 4], r), a), b)
                } else {
                    sub4(a, b)
                };
                let ac = sub4(a, c);
                let normal = sub4(
                    mul4(rotate_d2(ac), rotate_c9(ab)),
                    mul4(rotate_c9(ac), rotate_d2(ab)),
                );
                let length = geometry_sum3(mul4(normal, normal)).sqrt();
                let mut x = X87::new();
                x.fld_f32(length);
                x.mul_m(e.mem.f64(HALF_AS_DOUBLE));
                let area = x.fstp_f32();
                let sum = add4(b, a);
                let positive = compare_flags(float_to_x87(area), 0.0) & 0x41 == 0;
                let centroid = mul4([third; 4], add4(sum, c));
                if positive {
                    store4(e, record, centroid);
                    x.fld_f32(area);
                    x.add_m(float_to_x87(total));
                    total = x.fstp_f32();
                    weighted = add4(mul4([area; 4], centroid), weighted);
                    for k in 0..3usize {
                        for r in 0..3usize {
                            x.fld_f32(centroid[k]);
                            x.mul_m(nine);
                            x.mul_m(float_to_x87(centroid[r]));
                            x.fld_f32(a[r]);
                            x.mul_m(float_to_x87(a[k]));
                            x.addp(1);
                            x.fld_f32(b[r]);
                            x.mul_m(float_to_x87(b[k]));
                            x.addp(1);
                            x.fld_f32(c[k]);
                            x.mul_m(float_to_x87(c[r]));
                            x.addp(1);
                            x.mul_m(float_to_x87(area));
                            let slot = covariance
                                + 0x10 * u32::try_from(r).unwrap()
                                + 4 * u32::try_from(k).unwrap();
                            x.add_m(float_to_x87(e.mem.f32(slot)));
                            let value = x.fstp_f32();
                            e.mem.set_f32(slot, value);
                        }
                    }
                } else {
                    store4(e, record, centroid);
                    for k in 0..3usize {
                        for r in 0..3usize {
                            x.fld_f32(b[k]);
                            x.mul_m(float_to_x87(b[r]));
                            x.fld_f32(a[r]);
                            x.mul_m(float_to_x87(a[k]));
                            x.addp(1);
                            x.fld_f32(c[k]);
                            x.mul_m(float_to_x87(c[r]));
                            x.addp(1);
                            let slot = covariance
                                + 0x10 * u32::try_from(r).unwrap()
                                + 4 * u32::try_from(k).unwrap();
                            x.add_m(float_to_x87(e.mem.f32(slot)));
                            let value = x.fstp_f32();
                            e.mem.set_f32(slot, value);
                        }
                    }
                }
                assert!(x.is_empty());
                record = record.wrapping_add(0x10);
            }
            if test_parity_even(compare_flags(float_to_x87(total), 0.0), 0x41) {
                let mut x = X87::new();
                x.fld_f32(total);
                x.fld1();
                x.divrp(1);
                let inverse = x.fstp_f32();
                let mean_vector = mul4([inverse; 4], weighted);
                let twelve = e.mem.f64(TWELVE_AS_DOUBLE);
                for k in 0..3usize {
                    for r in 0..3usize {
                        let slot = covariance
                            + 0x10 * u32::try_from(r).unwrap()
                            + 4 * u32::try_from(k).unwrap();
                        x.fld_f32(e.mem.f32(slot));
                        x.div_m(twelve);
                        x.fld_f32(mean_vector[r]);
                        x.mul_m(float_to_x87(mean_vector[k]));
                        x.mul_m(float_to_x87(total));
                        x.subp(1);
                        let value = x.fstp_f32();
                        e.mem.set_f32(slot, value);
                    }
                }
                store4(e, mean, mean_vector);
            } else {
                store4(e, mean, zero_vector);
                store4(e, covariance, zero_vector);
                store4(e, covariance + 0x10, zero_vector);
                store4(e, covariance + 0x20, zero_vector);
                for (offset, one) in [(0u32, 1.0f32), (0x14, 1.0), (0x28, 1.0)] {
                    e.mem.set_f32(covariance + offset, one);
                }
            }
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let flags = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(array);
            let bytes = (flags & 0x3fff_ffff) << 4;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

// Typed from 00d5c6d0
pub fn get_is_box_geometry(
    e: &mut Engine,
    list: u32,
    half_extents: u32,
    transform: u32,
    tolerance: f32,
) -> bool {
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr();
        let array = base;
        let size_variable = base + 0x10;
        let strided = base + 0x20;
        let sphere_at = base + 0x30;
        let rows = base + 0x40;
        let output = base + 0x70;
        let local_transform = base + 0x80;
        let bounds_at = base + 0xc0;
        let data = e.mem.u32(list);
        let count = e.mem.i32(list + 4);
        e.mem.set_u32(strided, data);
        e.mem.set_i32(strided + 4, count);
        e.mem.set_u32(strided + 8, 0x10);
        let epsilon = x87_quiet(e.mem.f32(SPHERE_EPSILON));
        typed_call!(crate::havok::FAMILY, 0x00d5_c060, crate::havok::mesh_geometry::hk_geometry_utility_create_min_bounding_sphere(e, sphere_at, strided, epsilon); inline);
        let sphere = load4(e, sphere_at);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.mem.set_u32(size_variable, 0x80);
        let block = e.vcall(allocator, 0xc, &args![size_variable]).u32();
        let granted = e.mem.i32(size_variable);
        let adjusted = granted.wrapping_add(((granted >> 31) as u32 & 0xf) as i32);
        let units = adjusted >> 4;
        let block_flags = if units == 0 {
            0x8000_0000
        } else {
            units as u32
        };
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        if count > 0 {
            let mut offset = 0u32;
            for _ in 0..count {
                let point = e.mem.u32(list).wrapping_add(offset);
                let v = load4(e, point);
                let d = sub4(v, sphere);
                let distance = geometry_sum3(mul4(d, d)).sqrt();
                let mut x = X87::new();
                x.fld_f32(distance);
                x.sub_m(float_to_x87(sphere[3]));
                let difference = x.fstp_f32();
                x.fld_f32(difference);
                x.abs();
                let magnitude = x.fstp_f32();
                x.fld_f32(magnitude);
                x.fld_f32(tolerance);
                let flags = x.fcom(1);
                x.pop();
                x.pop();
                if flags & 0x41 == 0 {
                    let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                    let mut size = e.mem.u32(array + 4);
                    if size == capacity {
                        let allocator = e.mem.u32(router + 0x10);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0940, crate::havok::world::reserve_more(e, crate::word_as(allocator), crate::word_as(array), crate::word_as(0x10u32)));
                        size = e.mem.u32(array + 4);
                    }
                    let target = e.mem.u32(array).wrapping_add(size << 4);
                    store4(e, target, v);
                    e.mem.set_u32(array + 4, size.wrapping_add(1));
                }
                offset = offset.wrapping_add(0x10);
            }
        }
        if count <= 0 || e.mem.i32(array + 4) != 8 {
            release_box_buffers(e, array, block, block_flags);
            return false;
        }
        let corners = e.mem.u32(array);
        for k in 0..8u32 {
            copy_vec4(e, corners + 0x10 * k, block + 0x10 * k);
        }

        let corner = |e: &Engine, k: u32| load4(e, block + 0x10 * k);
        let mut e01 = sub4(corner(e, 0), corner(e, 1));
        let mut e02 = sub4(corner(e, 0), corner(e, 2));
        for k in 3..8u32 {
            let delta = sub4(corner(e, 0), corner(e, k));
            let distance = geometry_sum3(mul4(delta, delta));
            let s1 = geometry_sum3(mul4(e01, e01));
            let s2 = geometry_sum3(mul4(e02, e02));
            if compare_flags(float_to_x87(s1), float_to_x87(distance)) & 0x41 == 0 {
                if compare_flags(float_to_x87(s2), float_to_x87(s1)) & 0x41 == 0 {
                    e02 = e01;
                }
                e01 = delta;
            } else if compare_flags(float_to_x87(s2), float_to_x87(distance)) & 0x41 == 0 {
                e02 = delta;
            }
        }
        let dot = geometry_sum3(mul4(e02, e01));
        let limit = e.mem.f32(SPHERE_EPSILON);
        if !test_parity_even(compare_flags(float_to_x87(limit), float_to_x87(dot)), 5) {
            release_box_buffers(e, array, block, block_flags);
            return false;
        }

        let zero = e.mem.f32(ZERO_FLOAT);
        let half = e.mem.f32(HALF_FLOAT);
        let three = e.mem.f32(THREE_FLOAT);
        let normal = sub4(
            mul4(rotate_d2(e02), rotate_c9(e01)),
            mul4(rotate_c9(e02), rotate_d2(e01)),
        );
        let inverse1 = refined_inverse_length(geometry_sum3(mul4(e01, e01)), zero, half, three);
        let inverse2 = refined_inverse_length(geometry_sum3(mul4(e02, e02)), zero, half, three);
        let inverse3 = refined_inverse_length(geometry_sum3(mul4(normal, normal)), zero, half, three);
        store4(e, rows, mul4([inverse1; 4], e01));
        store4(e, rows + 0x10, mul4([inverse2; 4], e02));
        store4(e, rows + 0x20, mul4([inverse3; 4], normal));
        let small = x87_quiet(e.mem.f32(JITTER_SCALE));
        e.call(ROTATION_FIX, &args![rows, small]);
        for k in 0..8u32 {
            let vertex = block + 0x10 * k;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f700, crate::havok::maths::set_rotated_dir(e, crate::word_as(vertex), crate::word_as(rows), crate::word_as(vertex)));
        }


        for axis in 0..3u32 {
            let first = x87_quiet(e.mem.f32(block + 4 * axis));
            e.mem.set_f32(bounds_at + 8 * axis, first);
            e.mem.set_f32(bounds_at + 8 * axis + 4, first);
        }
        for k in 1..8u32 {
            for axis in 0..3u32 {
                let value = e.mem.f32(block + 0x10 * k + 4 * axis);
                let minimum = e.mem.f32(bounds_at + 8 * axis);
                let maximum = e.mem.f32(bounds_at + 8 * axis + 4);
                if !test_parity_even(compare_flags(float_to_x87(value), float_to_x87(minimum)), 5) {
                    e.mem.set_f32(bounds_at + 8 * axis, x87_quiet(value));
                } else if compare_flags(float_to_x87(value), float_to_x87(maximum)) & 0x41 == 0 {
                    e.mem.set_f32(bounds_at + 8 * axis + 4, x87_quiet(value));
                }
            }
        }
        let corner_epsilon = x87_quiet(e.mem.f32(CORNER_TOLERANCE));
        for k in 0..8u32 {
            for axis in 0..3u32 {
                let coordinate = block + 0x10 * k + 4 * axis;
                let lower = bounds_at + 8 * axis;
                if !typed_call!(crate::havok::FAMILY, 0x00d5_ad60, crate::havok::mesh_geometry::compare_floats(e, coordinate, lower, corner_epsilon); inline)
                    && !typed_call!(crate::havok::FAMILY, 0x00d5_ad60, crate::havok::mesh_geometry::compare_floats(e, coordinate, lower + 4, corner_epsilon); inline)
                {
                    release_box_buffers(e, array, block, block_flags);
                    return false;
                }
            }
        }

        let bound = |e: &Engine, axis: u32| {
            (
                e.mem.f32(bounds_at + 8 * axis),
                e.mem.f32(bounds_at + 8 * axis + 4),
            )
        };
        let mut extents = load4(e, half_extents);
        let mut centre = [0.0f32, 0.0, 0.0, zero];
        let half_double = e.mem.f64(HALF_AS_DOUBLE);
        for axis in 0..3u32 {
            let (minimum, maximum) = bound(e, axis);
            extents[axis as usize] = x87_to_float(float_to_x87(maximum) - float_to_x87(minimum));
            centre[axis as usize] =
                x87_to_float((float_to_x87(minimum) + float_to_x87(maximum)) * half_double);
        }
        store4(e, half_extents, mul4([half; 4], extents));
        let minus_one = e.mem.f32(MINUS_ONE_FLOAT);
        let negated = mul4(centre, [minus_one; 4]);
        for k in 0..3u32 {
            copy_vec4(e, rows + 0x10 * k, local_transform + 0x10 * k);
        }
        store4(e, local_transform + 0x30, negated);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_21e0, crate::havok::maths::set_inverse(e, crate::word_as(transform), crate::word_as(local_transform)));
        let tolerance_copy = x87_quiet(tolerance);
        let axis_aligned = (0..3u32).all(|k| {let parameters=args![rows + 0x10 * k, tolerance_copy]; e.inline_helper().call(0x00d5_ad90,&parameters).bool()});
        if axis_aligned {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f700, crate::havok::maths::set_rotated_dir(e, crate::word_as(half_extents), crate::word_as(transform), crate::word_as(half_extents)));
            e.mem.set_f32(half_extents + 0xc, 0.0);
            let absolute = load4(e, half_extents);
            let mask = load_bits(e, ABS_MASK_UTILITY);
            let masked = [0, 1, 2, 3].map(|i| f32::from_bits(absolute[i].to_bits() & mask[i]));
            store4(e, half_extents, masked);
            store4(e, transform, [1.0, 0.0, 0.0, 0.0]);
            store4(e, transform + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store4(e, transform + 0x20, [0.0, 0.0, 1.0, 0.0]);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_21e0, crate::havok::maths::set_inverse(e, crate::word_as(local_transform), crate::word_as(transform)));

        if count > 0 {
            let mut offset = 0u32;
            let factor = e.mem.f64(BOX_FACTOR);
            for _ in 0..count {
                let point = e.mem.u32(list).wrapping_add(offset);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f640, crate::havok::maths::set_transformed_pos(e, crate::word_as(output), crate::word_as(local_transform), crate::word_as(point)));
                for axis in 0..3u32 {
                    let mut x = X87::new();
                    x.fld_f32(e.mem.f32(output + 4 * axis));
                    x.abs();
                    let magnitude = x.fstp_f32();
                    x.fld_f32(magnitude);
                    x.fld_f32(e.mem.f32(half_extents + 4 * axis));
                    x.mul_m(factor);
                    let flags = x.fcom(1);
                    if !test_parity_even(flags, 5) {
                        release_box_buffers(e, array, block, block_flags);
                        return false;
                    }
                }
                offset = offset.wrapping_add(0x10);
            }
        }
        release_box_buffers(e, array, block, block_flags);
        true
    })
}

// Typed from 00d5d270
pub fn hk_geometry_utility_calc_obb(
    e: &mut Engine,
    vertices: u32,
    half_extents: u32,
    transform: u32,
    mode: i32,
) {
    e.with_stack(0x120, |e, frame| {
        let s = frame.addr();
        let array = s + 0xc;
        let geometry = s + 0x24;
        let basis_identity = s + 0x80;
        let basis_principal = s + 0xb0;
        let covariance = s + 0xe0;
        for offset in [0u32, 0xc] {
            e.mem.set_u32(geometry + offset, 0);
            e.mem.set_u32(geometry + offset + 4, 0);
            e.mem.set_u32(geometry + offset + 8, 0x8000_0000);
        }
        {let parameters=args![vertices, geometry]; e.inline_helper().call(0x00d5_a5e0,&parameters);};
        let triangles = e.mem.i32(geometry + 0x10);
        let total = triangles.wrapping_mul(3);
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let bump = e.mem.u32(router);
        let rounded = (((total as u32) << 4).wrapping_add(0x7f)) & 0xffff_ff80;
        e.mem.set_u32(router, rounded.wrapping_add(bump));
        let count_now = e.mem.i32(geometry + 0x10);
        e.mem.set_u32(array + 8, (total as u32) | 0x8000_0000);
        e.mem.set_u32(array, bump);
        e.mem.set_u32(s + 0x18, bump);
        let total = count_now.wrapping_mul(3);
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < total {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if total < doubled { doubled } else { total };
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(array), crate::word_as(wanted), crate::word_as(0x10u32)));
        }
        e.mem.set_i32(array + 4, total);
        if e.mem.i32(geometry + 0x10) > 0 {
            for t in 0..e.mem.u32(geometry + 0x10) {
                for k in 0..3u32 {
                    let triangle = e.mem.u32(geometry + 0xc).wrapping_add(0x10 * t);
                    let index = e.mem.u32(triangle + 4 * k);
                    let source = e.mem.u32(geometry).wrapping_add(index << 4);
                    let target = e.mem.u32(array).wrapping_add(0x30 * t + 0x10 * k);
                    copy_vec4(e, source, target);
                }
            }
        }
        let tolerance = x87_quiet(e.mem.f32(JITTER_SCALE));
        if typed_call!(crate::havok::FAMILY, 0x00d5_c6d0, crate::havok::mesh_geometry::get_is_box_geometry(e, geometry, half_extents, transform, tolerance); inline) {
            release_obb_buffers(e, s);
            return;
        }
        let count = e.mem.i32(array + 4);
        let points = e.mem.u32(array);
        let zero = e.mem.f32(ZERO_FLOAT);
        let one = e.mem.f32(ONE_FLOAT_UTILITY);
        store4(e, basis_identity, [one, zero, zero, zero]);
        store4(e, basis_identity + 0x10, [zero, one, zero, zero]);
        store4(e, basis_identity + 0x20, [zero, zero, one, zero]);
        typed_call!(crate::havok::FAMILY, 0x00d5_ae60, crate::havok::mesh_geometry::box_in_basis(e,
            points,
            basis_identity,
            count as u32,
            0x10,
            s + 0x50,
            s + 0x70); inline);
        let volume = |e: &Engine, half: u32| {
            let mut x = X87::new();
            x.fld_f32(e.mem.f32(half + 4));
            x.mul_m(float_to_x87(e.mem.f32(half)));
            x.mul_m(float_to_x87(e.mem.f32(half + 8)));
            x.fstp_f32()
        };
        let first_volume = volume(e, s + 0x50);
        e.mem.set_f32(s + 0x3c, first_volume);
        typed_call!(crate::havok::FAMILY, 0x00d5_c1a0, crate::havok::mesh_geometry::get_mean_and_covariance(e, points, count, 0x10, covariance, s + 0x60, 0); inline);
        typed_call!(crate::havok::FAMILY, 0x00d5_ac50, crate::havok::mesh_geometry::solve_basis(e,
            s + 0x23,
            covariance,
            basis_principal,
            basis_principal + 0x10,
            basis_principal + 0x20); inline);
        typed_call!(crate::havok::FAMILY, 0x00d5_ae60, crate::havok::mesh_geometry::box_in_basis(e,
            points,
            basis_principal,
            count as u32,
            0x10,
            s + 0x40,
            s + 0x60); inline);
        let second_volume = volume(e, s + 0x40);
        e.mem.set_f32(s + 0x1c, second_volume);
        if mode == 2 {
            let refined = typed_call!(crate::havok::FAMILY, 0x00d5_b990, crate::havok::mesh_geometry::optimize_box_basis(e,
                basis_identity,
                0x10,
                points,
                count as u32,
                basis_identity,
                0x14); inline);
            e.mem.set_f32(s + 0x3c, x87_quiet(refined));
            typed_call!(crate::havok::FAMILY, 0x00d5_ae60, crate::havok::mesh_geometry::box_in_basis(e,
                points,
                basis_identity,
                count as u32,
                0x10,
                s + 0x50,
                s + 0x70); inline);
            let refined = typed_call!(crate::havok::FAMILY, 0x00d5_b990, crate::havok::mesh_geometry::optimize_box_basis(e,
                basis_principal,
                0x10,
                points,
                count as u32,
                basis_principal,
                0x14); inline);
            e.mem.set_f32(s + 0x1c, x87_quiet(refined));
            typed_call!(crate::havok::FAMILY, 0x00d5_ae60, crate::havok::mesh_geometry::box_in_basis(e,
                points,
                basis_principal,
                count as u32,
                0x10,
                s + 0x40,
                s + 0x60); inline);
        }
        let identity_volume = e.mem.f32(s + 0x3c);
        let principal_volume = e.mem.f32(s + 0x1c);
        let flags = compare_flags(
            float_to_x87(principal_volume),
            float_to_x87(identity_volume),
        );
        let (half, centre, basis) = if flags & 0x41 == 0 {
            (s + 0x50, s + 0x70, basis_identity)
        } else {
            (s + 0x40, s + 0x60, basis_principal)
        };
        copy_vec4(e, half, half_extents);
        for row in 0..3u32 {
            copy_vec4(e, basis + 0x10 * row, transform + 0x10 * row);
        }
        copy_vec4(e, centre, transform + 0x30);
        release_obb_buffers(e, s);
    });
}

// Typed from 00e13210
pub fn mesh_locate(e: &mut Engine, this: Ptr, point: Ptr, record: Ptr) {
    let t = this.addr();
    let r = record.addr();
    if e.mem.u8(t + MESH_DIRTY_FLAG) == 0 {
        assertion_report(e, 0x010e_aedc, 0x672b_48d7, 0x010e_aeb4, 0x525, 0x00e1_3279);
    }
    e.with_stack(0x100, |e, frame| {
        let collector = frame.addr();
        let scratch = collector + 0x70;
        let distance = x87_quiet_bits(e.mem.u32(0x0104_da48));
        e.mem.set_u32(collector + 0x20, distance);
        for word in 0..4u32 {
            let value = e.mem.u32(point.addr() + 4 * word);
            e.mem.set_u32(collector + 0x10 + 4 * word, value);
        }
        e.mem.set_u32(collector, 0x010e_adc8);
        e.mem.set_u32(collector + 0x50, 0);
        copy_vec(e, collector + 0x30, ZERO_VECTOR);
        e.call(QUERY_NEAREST, &args![t + 0x40, point, collector]);
        let triangle = e.mem.u32(collector + 0x50);
        {
            let parameters = args![Ptr::<()>::new(scratch)];
            e.inline_helper().call(0x00e2_2ca0, &parameters).ptr::<()>()
        };
        copy_location_record(e, r, scratch);
        if triangle == 0 {
            copy_vec(e, r, ZERO_VECTOR);
            let distance = x87_quiet_bits(e.mem.u32(0x0104_da48));
            copy_vec(e, r + 0x20, ZERO_VECTOR);
            e.mem.set_u32(r + 0x40, distance);
            e.mem.set_u8(r + 0x44, 0);
            let (low, high) = static_zero_pair(e);
            e.mem.set_u32(r + 0x48, 0);
            e.mem.set_u32(r + 0x4c, low);
            e.mem.set_u32(r + 0x50, high);
            return;
        }
        let best = x87_quiet_bits(e.mem.u32(collector + 0x20));
        e.mem.set_u32(r + 0x40, best);
        copy_vec(e, r + 0x20, collector + 0x40);
        copy_vec(e, r, collector + 0x30);
        let closest = load4(e, collector + 0x30);
        let squared = sum_of_three(mul4(closest, closest));
        if parity_even(fcom_ah(f64::from(x87_quiet(squared)), 0.0) & 0x44) {
            let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, f64::from(x87_quiet(squared)))
            ))
            .st0;
            let root = x87_load32(x87_store32(root));
            let inverse = f32::from_bits(x87_store32(x87_div(1.0, root)));
            store4(e, r, mul4([inverse; 4], closest));
        }
        let weights = load4(e, r + 0x20);
        let mask = u32::from(differs_from_zero(e.mem.f32(collector + 0x40)))
            + if differs_from_zero(e.mem.f32(collector + 0x44)) {
                2
            } else {
                0
            }
            + if differs_from_zero(e.mem.f32(collector + 0x48)) {
                4
            } else {
                0
            };
        let vertex_1 = e.mem.u32(triangle + TRIANGLE_VERTEX_1);
        let vertex_2 = e.mem.u32(triangle + TRIANGLE_VERTEX_2);
        let vertex_0 = e.mem.u32(triangle + TRIANGLE_VERTEX_0);
        let first = mul4([weights[0]; 4], load4(e, vertex_0 + VERTEX_POSITION));
        store4(e, r + 0x30, first);
        let weights = load4(e, r + 0x20);
        let second = mul4([weights[1]; 4], load4(e, vertex_1 + VERTEX_POSITION));
        let sum = add4(second, load4(e, r + 0x30));
        store4(e, r + 0x30, sum);
        let weights = load4(e, r + 0x20);
        let third = mul4([weights[2]; 4], load4(e, vertex_2 + VERTEX_POSITION));
        let sum = add4(third, load4(e, r + 0x30));
        store4(e, r + 0x30, sum);
        e.mem.set_u8(r + 0x44, 0);
        copy_vec(e, r + 0x10, triangle + TRIANGLE_PLANE);
        e.mem.set_u32(r + 0x48, 1);
        e.mem.set_u32(r + 0x4c, triangle);
        e.mem.set_u32(r + 0x50, 0);

        let feature = match mask {
            1 => Some((vertex_0, 0, 3)),
            2 => Some((vertex_1, 1, 3)),
            4 => Some((vertex_2, 2, 3)),
            3 | 5 | 6 => {
                let edge = match mask {
                    3 => 0,
                    6 => 1,
                    _ => 2,
                };
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
                if link & 0xffff_fffc != 0 {
                    let current = load4(e, r + 0x10);
                    let across = load4(e, (link & 0xffff_fffc) + TRIANGLE_PLANE);
                    store4(e, r + 0x10, add4(across, current));
                }
                Some((0, edge, 2))
            }
            _ => None,
        };
        if let Some((vertex, index, kind)) = feature {
            if kind == 3 {
                copy_vec(e, r + 0x10, vertex + 0x20);
            }
            e.mem.set_u32(r + 0x48, kind);
            e.mem.set_u32(r + 0x4c, triangle);
            e.mem.set_u32(r + 0x50, index);
        }
        let direction = load4(e, r);
        let normal = load4(e, r + 0x10);
        let dot = sum_of_three(mul4(normal, direction));
        let condition = fcom_ah(0.0, f64::from(dot));
        e.mem.set_u8(r + 0x44, u8::from(condition & 0x41 == 0));
    });
}

// Typed from 00e13b00
pub fn group_regions(
    e: &mut Engine,
    this: Ptr,
    min_dot: f32,
    tolerance: f32,
    same_part: u8,
) -> u32 {
    let t = this.addr();
    e.mem.set_u32(t + MESH_REGION_PLANES + 4, 0);
    e.mem.set_u32(t + MESH_REGION_SEEDS + 4, 0);
    if e.mem.u32(t + MESH_TRIANGLE_COUNT) == 0 {
        return 0;
    }
    e.with_stack(0x40, |e, frame| {
        let sorted = frame.addr();
        let pending = frame.addr() + 0x10;
        let plane = frame.addr() + 0x20;
        let flag = frame.addr() + 0x30;
        e.mem.set_u32(sorted, 0);
        e.mem.set_u32(sorted + 4, 0);
        e.mem.set_u32(sorted + 8, 0x8000_0000);
        {
            let parameters = args![this, Ptr::<()>::new(sorted), 1];
            e.inline_helper().call(0x00e1_2890, &parameters);
        };
        e.mem.set_u32(pending, 0);
        e.mem.set_u32(pending + 4, 0);
        e.mem.set_u32(pending + 8, 0x8000_0000);
        let count = e.mem.i32(sorted + 4);
        let mut index = 0i32;
        if count > 0 {
            loop {
                let seed = e.mem.u32(e.mem.u32(sorted) + 4 * index as u32);
                if e.mem.i32(seed + TRIANGLE_PART) < 0 {
                    let tolerance_bits = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                    if is_normalized_3(e, seed + TRIANGLE_PLANE, flag, tolerance_bits) {
                        for word in 0..4u32 {
                            let value = e.mem.u32(seed + TRIANGLE_PLANE + 4 * word);
                            e.mem.set_u32(plane + 4 * word, value);
                        }
                        let region = e.mem.u32(t + MESH_REGION_PLANES + 4);
                        e.mem.set_u32(seed + TRIANGLE_PART, region);
                        e.mem.set_u32(pending + 4, 0);
                        for edge in 0..3u32 {
                            array_push_pair(e, pending, seed, edge);
                        }
                        array_push_vec(e, t + MESH_REGION_PLANES, plane);
                        array_push_word(e, t + MESH_REGION_SEEDS, seed);
                        while e.mem.u32(pending + 4) != 0 {
                            let size = e.mem.u32(pending + 4);
                            let data = e.mem.u32(pending);
                            let top = data.wrapping_add(size.wrapping_mul(8));
                            let edge = e.mem.u32(top.wrapping_sub(4));
                            let owner = e.mem.u32(top.wrapping_sub(8));
                            let link = e.mem.u32(owner.wrapping_add(4 * edge) + TRIANGLE_LINK_0);
                            let neighbour = link & 0xffff_fffc;
                            let neighbour_edge = link & 3;
                            e.mem.set_u32(pending + 4, size.wrapping_sub(1));
                            if neighbour == 0 || e.mem.u32(neighbour + TRIANGLE_PART) != 0xffff_ffff
                            {
                                continue;
                            }
                            if same_part != 0
                                && e.mem.u32(neighbour + 0x38) != e.mem.u32(seed + 0x38)
                            {
                                continue;
                            }
                            let across = load4(e, neighbour + TRIANGLE_PLANE);
                            let region_plane = load4(e, plane);
                            let dot = sum_of_three(mul4(across, region_plane));
                            let condition =
                                fcom_ah(f64::from(x87_quiet(min_dot)), x87_load32(dot.to_bits()));
                            if parity_even(condition & 0x41) {
                                continue;
                            }
                            let difference = x87_store32(x87_sub(
                                x87_load32(e.mem.u32(plane + 0xc)),
                                x87_m32(e.mem.u32(neighbour + TRIANGLE_PLANE + 0xc)),
                            ));
                            let magnitude = x87_quiet_bits(difference) & 0x7fff_ffff;
                            let condition =
                                fcom_ah(f64::from(x87_quiet(tolerance)), x87_load32(magnitude));
                            if condition & 0x01 != 0 {
                                continue;
                            }
                            let part = e.mem.u32(seed + TRIANGLE_PART);
                            let shift = (neighbour_edge * 2) & 31;
                            e.mem.set_u32(neighbour + TRIANGLE_PART, part);
                            let next = (9i32 >> shift) as u32 & 3;
                            array_push_pair(e, pending, neighbour, next);
                            let previous = (0x12i32 >> shift) as u32 & 3;
                            array_push_pair(e, pending, neighbour, previous);
                        }
                    }
                }
                index += 1;
                if index >= e.mem.i32(sorted + 4) {
                    break;
                }
            }
        }
        let regions = e.mem.u32(t + MESH_REGION_PLANES + 4);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pending + 4, 0);
        array_free_storage(e, allocator, pending, 8);
        e.mem.set_u32(pending, 0);
        e.mem.set_u32(pending + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(sorted + 4, 0);
        array_free_storage(e, allocator, sorted, 4);
        regions
    })
}

// Typed from 00e14620
pub fn sample_surface(e: &mut Engine, this: Ptr, max_depth: i32, scale: f32, out: Ptr, invert: u8) {
    let t = this.addr();
    e.with_stack(0xc0, |e, frame| {
        let s = frame.addr();
        let hull = s + 0x7c;
        let positions = s + 0x20;
        let strided = s + 0x60;
        let stack = s + 0x14;
        let bounds = s + 0x40;
        let centre = s + 0x60;
        let found_flag = s + 0x13;
        e.mem.set_u32(s + 0x74, t);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6ca0,
            crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(hull))
        );
        e.mem.set_u32(positions, 0);
        e.mem.set_u32(positions + 4, 0);
        e.mem.set_u32(positions + 8, 0x8000_0000);
        {
            let parameters = args![this, Ptr::<()>::new(positions)];
            e.inline_helper().call(0x00e1_2640, &parameters).i32()
        };
        let data = e.mem.u32(positions);
        let count = e.mem.u32(positions + 4);
        e.mem.set_u32(strided, data);
        e.mem.set_u32(strided + 4, count);
        e.mem.set_u32(strided + 8, 0x10);
        let config = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4d40,
            crate::havok::components::hkgp_convex_hull_build_config_build_config(
                e,
                crate::word_as(s + 0x90)
            )
        )
        .addr();
        let dimensions = e
            .call(INERTIA_HULL_BUILD, &args![hull, strided, config])
            .u32();
        let allocator = memory_allocator(e);
        e.mem.set_u32(positions + 4, 0);
        array_free_storage(e, allocator, positions, 16);
        if dimensions != 3 {
            e.mem.set_u32(positions, 0);
            e.mem.set_u32(positions + 8, 0x8000_0000);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6940,
                crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
            );
            return;
        }
        e.mem.set_u32(stack, 0);
        e.mem.set_u32(stack + 4, 0);
        e.mem.set_u32(stack + 8, 0x8000_0000);
        {
            let parameters = args![this, Ptr::<()>::new(bounds)];
            e.inline_helper().call(0x00e1_1530, &parameters).ptr::<()>()
        };
        let slot = array_next_box_slot(e, stack);
        for word in 0..8u32 {
            let value = e.mem.u32(bounds + 4 * word);
            e.mem.set_u32(slot + 4 * word, value);
        }
        let first = e.mem.u32(stack);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            BOX_LONGEST_AXIS,
            crate::havok::vector_geometry::split_longest_axis(e, crate::word_as(first))
        );
        let first = e.mem.u32(stack);
        e.mem.set_u32(first + 0xc, 0x3f00_0000);
        loop {
            let size = e.mem.u32(stack + 4);
            let data = e.mem.u32(stack);
            let top = (size << 5).wrapping_add(data).wrapping_sub(0x20);
            for word in 0..8u32 {
                let value = e.mem.u32(top + 4 * word);
                e.mem.set_u32(bounds + 4 * word, value);
            }
            let maximum = load4(e, bounds + 0x10);
            let minimum = load4(e, bounds);
            let tag = e.mem.u32(bounds + 0xc);
            let sum = add4(maximum, minimum);
            e.mem.set_u32(stack + 4, size.wrapping_sub(1));
            store4(e, s + 0x90, sum);
            let middle = mul4(sum, load4(e, HALVES));
            store4(e, centre, middle);
            let offset = sub4(middle, maximum);
            let squared = mul4(offset, offset);
            let level = tag & 0xc0ff_ffff;
            let radius = sum_of_three(squared);
            e.mem.set_u8(found_flag, 0);
            e.mem.set_f32(s + 0x78, radius);
            let distance = {
                let parameters = args![this, centre, Ptr::<()>::new(s + 0xa0), found_flag];
                e.inline_helper().call(0x00e1_3660, &parameters).f32()
            };
            let distance_bits = x87_store32(f64::from(distance));
            e.mem.set_u32(s + 0x3c, distance_bits);
            let found = e.mem.u8(found_flag);
            let set = if invert != 0 { found == 0 } else { found != 0 };
            let condition = fcom_ah(
                x87_load32(e.mem.u32(s + 0x78)),
                x87_load32(e.mem.u32(s + 0x3c)),
            );
            if !parity_even(condition & 0x05) {
                if !set {
                    let inside = e
                        .call(HULL_POINT_QUERY, &args![hull, centre, 0u32, 0u32])
                        .bool();
                    if inside {
                        for word in 0..4u32 {
                            let value = e.mem.u32(centre + 4 * word);
                            e.mem.set_u32(s + 0x20 + 4 * word, value);
                        }
                        let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_6040,
                            crate::crt::math::ci_sqrt(e, x87_load32(e.mem.u32(s + 0x3c)))
                        ))
                        .st0;
                        let root_bits = x87_store32(root);
                        e.mem.set_u32(s + 0x3c, root_bits);
                        let scaled =
                            x87_store32(x87_mul(x87_load32(root_bits), x87_m32(scale.to_bits())));
                        e.mem.set_u32(s + 0x2c, scaled);
                        array_push_vec(e, out.addr(), s + 0x20);
                    }
                }
            } else if (level as i32) < max_depth {
                let sub_tag = level.wrapping_add(1) | 0x3f00_0000;
                let corner_w = e.mem.f32(0x0101_1d78);
                for corner in 0..8u32 {
                    let slot = array_next_box_slot(e, stack);

                    let (x_high, y_high, z_high) = match corner {
                        0 => (false, false, false),
                        1 => (true, false, false),
                        2 => (true, true, false),
                        3 => (false, true, false),
                        4 => (false, false, true),
                        5 => (true, false, true),
                        6 => (true, true, true),
                        _ => (false, true, true),
                    };
                    let corner_vector: Vec4 = if corner <= 7 {
                        [
                            e.mem.f32(bounds + if x_high { 0x10 } else { 0 }),
                            e.mem.f32(bounds + 4 + if y_high { 0x10 } else { 0 }),
                            e.mem.f32(bounds + 8 + if z_high { 0x10 } else { 0 }),
                            corner_w,
                        ]
                    } else {
                        mul4(load4(e, s + 0x90), load4(e, HALVES))
                    };
                    let middle = load4(e, centre);
                    store4(e, slot, min_ps(middle, corner_vector));
                    let middle = load4(e, centre);
                    store4(e, slot + 0x10, max_ps(middle, corner_vector));
                    e.mem.set_u32(slot + 0xc, sub_tag);
                }
            }
            if e.mem.u32(stack + 4) == 0 {
                break;
            }
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(stack + 4, 0);
        array_free_storage(e, allocator, stack, 32);
        e.mem.set_u32(stack, 0);
        e.mem.set_u32(stack + 8, 0x8000_0000);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6940,
            crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
        );
    });
}

// Typed from 00e14d10
pub fn mesh_fix_bindings(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.with_stack(0x10, |e, stack| {
        let array = stack.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, 0x8000_0000);
        let mut fixed = 0u32;
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
        if capacity < 0x400 {
            let mut wanted = capacity.wrapping_add(capacity);
            if wanted <= 0x400 {
                wanted = 0x400;
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(array),
                    crate::word_as(wanted),
                    crate::word_as(8u32)
                )
            );
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for edge in 0..3u32 {
                if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc == 0 {
                    array_push_pair(e, array, triangle, edge);
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let open = e.mem.i32(array + 4);
        let mut i = 0i32;
        let mut count = open;
        if open > 0 {
            while i < count {
                let mut j = i + 1;
                if j < count {
                    let data = e.mem.u32(array);
                    let slot_i = data.wrapping_add((i as u32).wrapping_mul(8));
                    let mut entry = slot_i.wrapping_add(8);
                    loop {
                        let triangle_j = e.mem.u32(entry);
                        let mut joined = triangle_j == 0;
                        if !joined {
                            let edge_j = e.mem.u32(entry + 4);
                            let edge_i = e.mem.u32(slot_i + 4);
                            let triangle_i = e.mem.u32(slot_i);
                            let end_j = (9i32 >> (edge_j.wrapping_mul(2) & 31)) as u32 & 3;
                            if e.mem.u32(triangle_i + 8 + 4 * edge_i)
                                == e.mem.u32(triangle_j + 8 + 4 * end_j)
                            {
                                let end_i = (9i32 >> (edge_i.wrapping_mul(2) & 31)) as u32 & 3;
                                joined = e.mem.u32(triangle_i + 8 + 4 * end_i)
                                    == e.mem.u32(triangle_j + 8 + 4 * edge_j);
                            }
                        }
                        if joined {
                            let edge_j = e.mem.u32(entry + 4);
                            let triangle_i = e.mem.u32(slot_i);
                            let edge_i = e.mem.u32(slot_i + 4);
                            e.mem.set_u32(
                                triangle_i
                                    .wrapping_add(edge_i.wrapping_mul(4))
                                    .wrapping_add(TRIANGLE_LINK_0),
                                edge_j.wrapping_add(triangle_j),
                            );
                            let other = e.mem.u32(entry);
                            if other != 0 {
                                let edge_i = e.mem.u32(slot_i + 4);
                                let triangle_i = e.mem.u32(slot_i);
                                let edge_j = e.mem.u32(entry + 4);
                                e.mem.set_u32(
                                    other
                                        .wrapping_add(edge_j.wrapping_mul(4))
                                        .wrapping_add(TRIANGLE_LINK_0),
                                    edge_i.wrapping_add(triangle_i),
                                );
                            }
                            count = e.mem.i32(array + 4).wrapping_sub(1);
                            e.mem.set_i32(array + 4, count);
                            if count != j {
                                let data = e.mem.u32(array);
                                let from = data.wrapping_add((count as u32).wrapping_mul(8));
                                let to = data.wrapping_add((j as u32).wrapping_mul(8));
                                for word in 0..2u32 {
                                    let value = e.mem.u32(from + 4 * word);
                                    e.mem.set_u32(to + 4 * word, value);
                                }
                            }
                            fixed = fixed.wrapping_add(1);
                            count = e.mem.i32(array + 4);
                            i -= 1;
                            break;
                        }
                        j += 1;
                        entry = entry.wrapping_add(8);
                        count = e.mem.i32(array + 4);
                        if j >= count {
                            break;
                        }
                    }
                }
                i += 1;
            }
        }
        if open != 0 {
            e.with_stack(0x220, |e, report| {
                let object = report.addr();
                let buffer = report.addr() + 0x10;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_1600,
                    crate::havok::methods::hk_err_stream_construct(
                        e,
                        crate::word_as(object),
                        crate::word_as(buffer),
                        0x200u32
                    )
                );
                let stream = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(object),
                        engine_core::Ptr::new(0x010e_af30)
                    )
                )
                .addr();
                let stream = e
                    .call(STRING_BUFFER_APPEND_INT, &args![stream, open as u32])
                    .u32();
                let stream = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_01c0,
                    crate::havok::operations::hkostream_query_offset(
                        e,
                        crate::word_as(stream),
                        engine_core::Ptr::new(0x010e_af44)
                    )
                )
                .addr();
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    STRING_BUFFER_APPEND_INT,
                    crate::havok::display_streams::insert_signed_word(
                        e,
                        crate::word_as(stream),
                        crate::word_as(fixed.wrapping_mul(2))
                    )
                );
                let reporter = e.mem.u32(ERROR_REPORTER);
                e.vcall(
                    reporter,
                    0x0c,
                    &args![0u32, 0xffff_ffffu32, buffer, 0x010e_aeb4u32, 0xcc2u32],
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_00e0,
                    crate::havok::methods::hk_ostream_destruct(e, crate::word_as(object))
                );
            });
        }
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
        let allocator = memory_allocator(e);
        e.mem.set_u32(array + 4, 0);
        array_free_storage(e, allocator, array, 8);
    });
}

// Typed from 00e160f0
pub fn mesh_split_geometry(
    e: &mut Engine,
    this: Ptr,
    transform_in: Ptr,
    geometry: Ptr,
    transform_out: Ptr,
    output: Ptr,
) {
    let t = this.addr();
    let g = geometry.addr();
    e.with_stack(0x300, |e, frame| {
        let s = frame.addr();
        let queue = s + 0x18;
        let pieces = s + 0x28;
        let collector = s + 0x3c;
        let candidates = collector + 4;
        let corners = s + 0x170;
        let bounds = s + 0x140;
        let other = s + 0x50;
        let scratch = s + 0x200;
        let tolerance = e.mem.f32(SPLIT_TOLERANCE);
        e.mem.set_u32(queue + 8, 0x8000_0000);
        e.mem.set_u32(pieces + 8, 0x8000_0000);
        e.mem.set_u32(collector + 0xc, 0x8000_0000);
        e.mem.set_u32(queue, 0);
        e.mem.set_u32(queue + 4, 0);
        e.mem.set_u32(pieces, 0);
        e.mem.set_u32(pieces + 4, 0);
        e.mem.set_u32(collector, 0x010e_af00);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 8, 0);
        let mut index = 0i32;
        if e.mem.i32(g + 0x10) > 0 {
            loop {
                e.mem.set_u32(pieces + 4, 0);
                e.mem.set_u32(collector + 8, 0);
                for corner in 0..3u32 {
                    let records = e.mem.u32(g + 0xc);
                    let vertex = e.mem.u32(records + 16 * index as u32 + 4 * corner);
                    let position = (vertex << 4).wrapping_add(e.mem.u32(g));
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_f640,
                        crate::havok::maths::set_transformed_pos(
                            e,
                            crate::word_as(corners + 0x10 * corner),
                            crate::word_as(transform_in),
                            crate::word_as(position)
                        )
                    );
                }
                array_push_triangle(e, pieces, corners);
                e.call(CALC_AABB, &args![corners, 3u32, bounds]);
                let padding = e.mem.f32(0x0101_1d78);
                let maximum = load4(e, bounds + 0x10);
                store4(e, bounds + 0x10, add4([padding; 4], maximum));
                let minimum = load4(e, bounds);
                store4(e, bounds, sub4(minimum, [padding; 4]));
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d1_d570,
                    crate::havok::operations::hk_aabb_tree_query_utils_query_aabb_uint(
                        e,
                        crate::word_as(t + 0x40),
                        crate::word_as(bounds),
                        crate::word_as(collector)
                    )
                );
                let mut candidate = 0i32;
                let found = e.mem.i32(collector + 8);
                if found > 0 {
                    loop {
                        let leaf = e.mem.u32(e.mem.u32(candidates) + 4 * candidate as u32);
                        for corner in 0..3u32 {
                            let vertex = e.mem.u32(leaf + 8 + 4 * corner);
                            for word in 0..4u32 {
                                let value = e.mem.u32(vertex + VERTEX_POSITION + 4 * word);
                                e.mem.set_u32(other + 0x10 * corner + 4 * word, value);
                            }
                        }
                        let hit = e.call(TRIANGLES_INTERSECT, &args![corners, other]).u32();
                        if hit == 0 {
                            let last = e.mem.i32(collector + 8).wrapping_sub(1);
                            e.mem.set_i32(collector + 8, last);
                            if last != candidate {
                                let data = e.mem.u32(candidates);
                                let moved = e.mem.u32(data + 4 * last as u32);
                                e.mem.set_u32(data + 4 * candidate as u32, moved);
                            }
                            candidate -= 1;
                        }
                        candidate += 1;
                        if candidate >= e.mem.i32(collector + 8) {
                            break;
                        }
                    }
                }
                let mut k = 0i32;
                if e.mem.i32(collector + 8) > 0 {
                    loop {
                        let leaf = e.mem.u32(e.mem.u32(candidates) + 4 * k as u32);
                        let plane: Vec4 = std::array::from_fn(|lane| {
                            e.mem
                                .f32(leaf + TRIANGLE_PLANE + 4 * u32::try_from(lane).unwrap())
                        });
                        let width = plane[3];
                        let mut j = 0i32;
                        if e.mem.i32(pieces + 4) > 0 {
                            loop {
                                let piece = (j as u32)
                                    .wrapping_mul(3)
                                    .wrapping_shl(4)
                                    .wrapping_add(e.mem.u32(pieces));
                                let a = load4(e, piece);
                                let b = load4(e, piece + 0x10);
                                let c = load4(e, piece + 0x20);
                                let zero = e.mem.f32(0x0101_1d78);
                                let [da, db, dc] =
                                    corner_distances(plane, [a, b, c], tolerance, zero);
                                let ones = load4(e, ONES);
                                let t1 = da / (da - db);
                                let point_1 = add4(mul4(sub4(ones, [t1; 4]), a), mul4([t1; 4], b));
                                let t2 = db / (db - dc);
                                let point_2 = add4(mul4(sub4(ones, [t2; 4]), b), mul4([t2; 4], c));
                                let t3 = dc / (dc - da);
                                let point_3 = add4(mul4(sub4(ones, [t3; 4]), c), mul4([t3; 4], a));
                                let mut mask = 0u32;
                                for (bit, product) in [(1u32, da * db), (2, db * dc), (4, dc * da)]
                                {
                                    if fcom_ah(0.0, f64::from(product)) & 0x41 == 0 {
                                        mask += bit;
                                    }
                                }
                                let epsilon = f64::from(x87_quiet(tolerance));
                                for (bit, point) in [(1u32, point_1), (2, point_2), (4, point_3)] {
                                    if mask & bit == 0 {
                                        continue;
                                    }
                                    let mut drop_point = false;
                                    for corner in [a, b, c] {
                                        let offset = sub4(point, corner);
                                        let distance = sum_of_three(mul4(offset, offset)).sqrt();
                                        let condition =
                                            fcom_ah(epsilon, x87_load32(distance.to_bits()));
                                        if condition & 0x01 == 0 {
                                            drop_point = true;
                                            break;
                                        }
                                    }
                                    if !drop_point {
                                        let product = mul4(point, plane);
                                        let along =
                                            (product[1] + product[0]) + (product[2] + width);
                                        let magnitude =
                                            x87_quiet_bits(along.to_bits()) & 0x7fff_ffff;
                                        let condition = fcom_ah(epsilon, x87_load32(magnitude));
                                        drop_point = !parity_even(condition & 0x05);
                                    }
                                    if drop_point {
                                        mask &= !bit;
                                    }
                                }
                                match mask {
                                    1 => {
                                        push_new_triangle(e, queue, scratch, [point_1, c, a]);
                                        store4(e, piece, point_1);
                                    }
                                    2 => {
                                        push_new_triangle(e, queue, scratch, [point_2, a, b]);
                                        store4(e, piece + 0x10, point_2);
                                    }
                                    3 => {
                                        push_new_triangle(e, queue, scratch, [point_1, point_2, a]);
                                        let piece_c = load4(e, piece + 0x20);
                                        let piece_a = load4(e, piece);
                                        push_new_triangle(
                                            e,
                                            queue,
                                            scratch,
                                            [point_2, piece_c, piece_a],
                                        );
                                        store4(e, piece, point_1);
                                        store4(e, piece + 0x20, point_2);
                                    }
                                    4 => {
                                        push_new_triangle(e, queue, scratch, [point_3, b, c]);
                                        store4(e, piece + 0x20, point_3);
                                    }
                                    5 => {
                                        push_new_triangle(e, queue, scratch, [point_3, point_1, c]);
                                        let piece_b = load4(e, piece + 0x10);
                                        let piece_c = load4(e, piece + 0x20);
                                        push_new_triangle(
                                            e,
                                            queue,
                                            scratch,
                                            [point_1, piece_b, piece_c],
                                        );
                                        store4(e, piece + 0x10, point_1);
                                        store4(e, piece + 0x20, point_3);
                                    }
                                    6 => {
                                        push_new_triangle(e, queue, scratch, [point_2, point_3, b]);
                                        let piece_a = load4(e, piece);
                                        let piece_b = load4(e, piece + 0x10);
                                        push_new_triangle(
                                            e,
                                            queue,
                                            scratch,
                                            [point_3, piece_a, piece_b],
                                        );
                                        store4(e, piece, point_3);
                                        store4(e, piece + 0x10, point_2);
                                    }
                                    _ => {}
                                }
                                j += 1;
                                if j >= e.mem.i32(pieces + 4) {
                                    break;
                                }
                            }
                        }
                        let allocator = memory_allocator(e);
                        let source = e.mem.u32(queue);
                        let count = e.mem.i32(queue + 4);
                        {
                            let parameters =
                                args![Ptr::<()>::new(pieces), allocator, source, count];
                            e.inline_helper().call(0x00e2_2970, &parameters);
                        };
                        k += 1;
                        e.mem.set_u32(queue + 4, 0);
                        if k >= e.mem.i32(collector + 8) {
                            break;
                        }
                    }
                }
                let piece_count = e.mem.i32(pieces + 4);
                let out = output.addr();
                let allocator = memory_allocator(e);
                array_reserve_for_append(e, allocator, out, piece_count.wrapping_mul(3), 0x10);
                let triangles = out + 0xc;
                let allocator = memory_allocator(e);
                array_reserve_for_append(e, allocator, triangles, piece_count, 0x10);
                let mut offset = 0u32;
                let mut m = 0i32;
                if piece_count > 0 {
                    loop {
                        let base = e.mem.u32(out + 4);
                        let allocator = memory_allocator(e);
                        let size = e.mem.i32(out + 4);
                        array_reserve_for_append(e, allocator, out, 3, 0x10);
                        let grown = e.mem.i32(out + 4).wrapping_add(3);
                        e.mem.set_i32(out + 4, grown);
                        let destination = ((size as u32) << 4).wrapping_add(e.mem.u32(out));
                        for corner in 0..3u32 {
                            let position = e.mem.u32(pieces).wrapping_add(offset) + 0x10 * corner;
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00c7_f640,
                                crate::havok::maths::set_transformed_pos(
                                    e,
                                    crate::word_as(destination + 0x10 * corner),
                                    crate::word_as(transform_out),
                                    crate::word_as(position)
                                )
                            );
                        }
                        let allocator = memory_allocator(e);
                        let capacity = e.mem.u32(triangles + 8) & 0x3fff_ffff;
                        if e.mem.u32(triangles + 4) == capacity {
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00c9_0940,
                                crate::havok::world::reserve_more(
                                    e,
                                    crate::word_as(allocator),
                                    crate::word_as(triangles),
                                    crate::word_as(0x10u32)
                                )
                            );
                        }
                        let count = e.mem.u32(triangles + 4);
                        offset = offset.wrapping_add(0x30);
                        let record = (count << 4).wrapping_add(e.mem.u32(triangles));
                        e.mem.set_u32(triangles + 4, count.wrapping_add(1));
                        e.mem.set_u32(record, base);
                        e.mem.set_u32(record + 4, base.wrapping_add(1));
                        e.mem.set_u32(record + 8, base.wrapping_add(2));
                        e.mem.set_u32(record + 0xc, 0xffff_ffff);
                        m += 1;
                        if m >= e.mem.i32(pieces + 4) {
                            break;
                        }
                    }
                }
                index += 1;
                if index >= e.mem.i32(g + 0x10) {
                    break;
                }
            }
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(collector + 8, 0);
        array_free_storage(e, allocator, candidates, 4);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 0xc, 0x8000_0000);
        e.mem.set_u32(collector, COLLECTOR_VTABLE_AFTER);
        let allocator = memory_allocator(e);
        e.mem.set_u32(queue + 4, 0);
        array_free_storage(e, allocator, queue, 0x30);
        e.mem.set_u32(queue, 0);
        e.mem.set_u32(queue + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pieces + 4, 0);
        array_free_storage(e, allocator, pieces, 0x30);
    });
}

// Typed from 00e17010
pub fn sample_edges(e: &mut Engine, this: Ptr, params: Ptr, out: Ptr) {
    let t = this.addr();
    let p = params.addr();
    let o = out.addr();
    let f0 = e.mem.u32(p);
    let area_a = x87_store32(x87_mul(x87_load32(e.mem.u32(p + 8)), x87_m32(f0)));
    let area_b = x87_store32(x87_mul(x87_load32(e.mem.u32(p + 0xc)), x87_m32(f0)));
    let limit = f32::from_bits(x87_quiet_bits(f0));
    e.with_stack(0x100, |e, frame| {
        let s = frame.addr();
        let point = s + 0x50;
        let direction = s + 0x40;
        let flag = s + 0x33;
        let flag_across = s + 0x23;
        if e.mem.u8(p + 0x15) != 0 {
            let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
            while vertex != 0 {
                let normal = load4(e, vertex + 0x20);
                let position = load4(e, vertex + VERTEX_POSITION);
                let sample = add4(mul4([f32::from_bits(area_b); 4], normal), position);
                store4(e, point, sample);
                let count = e.mem.i32(p + 0x18);
                let result = {
                    let parameters = args![this, limit, Ptr::<()>::new(point), count];
                    e.inline_helper().call(0x00e1_6e50, &parameters).f32()
                };
                let condition = fcom_ah(x87_load32(area_a), x87_load32(result.to_bits()));
                if !parity_even(condition & 0x05) {
                    let magnitude = x87_quiet_bits(result.to_bits()) & 0x7fff_ffff;
                    e.mem.set_u32(point + 0xc, magnitude);
                    array_push_vec(e, o, point);
                }
                vertex = e.mem.u32(vertex + ELEMENT_NEXT);
            }
        }
        if e.mem.u8(p + 0x16) == 0 {
            return;
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                for k in 0..3u32 {
                    let next_slot = (9i32 >> ((2 * k) & 31)) as u32 & 3;
                    let start = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * k);
                    let end = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_slot);
                    let link_slot = triangle + TRIANGLE_LINK_0 + 4 * k;
                    let mut left_to_neighbour = false;
                    for lane in 0..3u32 {
                        let from = x87_load32(e.mem.u32(start + VERTEX_POSITION + 4 * lane));
                        let to = x87_load32(e.mem.u32(end + VERTEX_POSITION + 4 * lane));
                        if fcom_ah(to, from) & 0x41 == 0 {
                            break;
                        }
                        if !parity_even(fcom_ah(to, from) & 0x05) {
                            left_to_neighbour = e.mem.u32(link_slot) & 0xffff_fffc != 0;
                            break;
                        }
                    }
                    if left_to_neighbour {
                        continue;
                    }
                    let plane: Vec4 = load4(e, triangle + TRIANGLE_PLANE);
                    store4(e, direction, plane);
                    let link = e.mem.u32(link_slot);
                    if link & 0xffff_fffc != 0 {
                        let across = link & 0xffff_fffc;
                        let across_edge = link & 3;
                        let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                        if !is_normalized_3(e, across + TRIANGLE_PLANE, flag_across, tolerance) {
                            continue;
                        }
                        let across_plane = load4(e, across + TRIANGLE_PLANE);
                        let dot = sum_of_three(mul4(across_plane, plane));
                        let condition =
                            fcom_ah(x87_load32(e.mem.u32(p + 0x10)), x87_load32(dot.to_bits()));
                        if !parity_even(condition & 0x05) {
                            continue;
                        }
                        let plane = load4(e, direction);
                        store4(e, direction, add4(across_plane, plane));
                        if e.mem.u8(p + 0x14) != 0 {
                            let previous_slot = (0x12i32 >> ((2 * k) & 31)) as u32 & 3;
                            let previous =
                                e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_slot);
                            let across_previous_slot =
                                (0x12i32 >> ((2 * across_edge) & 31)) as u32 & 3;
                            let across_previous = e
                                .mem
                                .u32(across + TRIANGLE_VERTEX_0 + 4 * across_previous_slot);
                            let origin = load4(e, start + VERTEX_POSITION);
                            let towards_end = load4(e, end + VERTEX_POSITION);
                            let towards_previous = load4(e, previous + VERTEX_POSITION);
                            let towards_across = load4(e, across_previous + VERTEX_POSITION);
                            let matrix = s + 0xb0;
                            store4(e, matrix, sub4(towards_end, origin));
                            store4(e, matrix + 0x10, sub4(towards_previous, origin));
                            store4(e, matrix + 0x20, sub4(towards_across, origin));
                            let at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::havok::FAMILY,
                                GET_DETERMINANT,
                                crate::havok::vector_geometry::matrix3_get_determinant(
                                    e,
                                    crate::word_as(matrix),
                                    crate::word_as(s + 0xe0)
                                )
                            ))
                            .u32();
                            let determinant = e.mem.u32(at);
                            let condition = fcom_ah(
                                x87_load32(e.mem.u32(DETERMINANT_LIMIT)),
                                x87_m32(determinant),
                            );
                            if condition & 0x41 == 0 {
                                continue;
                            }
                        }
                    }
                    let vector = load4(e, direction);
                    let squared = sum_of_three(mul4(vector, vector));
                    if !parity_even(fcom_ah(x87_load32(squared.to_bits()), 0.0) & 0x44) {
                        continue;
                    }
                    let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_6040,
                        crate::crt::math::ci_sqrt(e, x87_load32(squared.to_bits()))
                    ))
                    .st0;
                    let inverse = x87_store32(x87_div(1.0, x87_load32(x87_store32(root))));
                    store4(e, direction, mul4([f32::from_bits(inverse); 4], vector));
                    let start_position = load4(e, start + VERTEX_POSITION);
                    let end_position = load4(e, end + VERTEX_POSITION);
                    let along = sub4(start_position, end_position);
                    let length = sum_of_three(mul4(along, along)).sqrt();
                    let samples_double = x87_add(
                        x87_div(x87_load32(length.to_bits()), x87_m32(e.mem.u32(p + 4))),
                        e.mem.f64(0x0101_1588),
                    );
                    let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_62c0,
                        crate::crt::math::ftol2_sse(e, samples_double)
                    ))
                    .i32();
                    let mut samples = whole.wrapping_add(3);
                    if samples > 0x40 {
                        samples = 0x40;
                    }
                    if samples < 0 {
                        continue;
                    }
                    let mut sample = 0i32;
                    loop {
                        let fraction = if e.mem.u8(p + 0x17) != 0 {
                            e.mem.f64(0x0101_1588)
                        } else {
                            x87_div(f64::from(sample), f64::from(samples))
                        };
                        let fraction = f32::from_bits(x87_store32(fraction));
                        let ones = load4(e, ONES);
                        let from_start = mul4(sub4(ones, [fraction; 4]), start_position);
                        let to_end = mul4(end_position, [fraction; 4]);
                        let pushed = mul4([f32::from_bits(area_b); 4], load4(e, direction));
                        let moved = add4(add4(from_start, to_end), pushed);
                        store4(e, s + 0xa0, moved);
                        let count = e.mem.i32(p + 0x18);
                        let result = {
                            let parameters = args![this, limit, Ptr::<()>::new(s + 0xa0), count];
                            e.inline_helper().call(0x00e1_6e50, &parameters).f32()
                        };
                        let difference =
                            x87_store32(x87_sub(x87_load32(result.to_bits()), x87_m32(f0)));
                        let magnitude = x87_quiet_bits(difference) & 0x7fff_ffff;
                        let condition = fcom_ah(x87_load32(area_a), x87_load32(magnitude));
                        if condition & 0x41 == 0 {
                            let result_magnitude = x87_quiet_bits(result.to_bits()) & 0x7fff_ffff;
                            e.mem.set_u32(s + 0xa0 + 0xc, result_magnitude);
                            array_push_vec(e, o, s + 0xa0);
                        }
                        if e.mem.u8(p + 0x17) != 0 {
                            break;
                        }
                        sample += 1;
                        if sample > samples {
                            break;
                        }
                    }
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
    });
}

// Typed from 00e175b0
pub fn filter_sample_edges(e: &mut Engine, this: Ptr, size: f32, out: Ptr) {
    let t = this.addr();
    let o = out.addr();
    let step = f32::from_bits(x87_store32(x87_mul(
        x87_load32(size.to_bits()),
        e.mem.f64(0x0101_ffa0),
    )));
    e.with_stack(0x100, |e, frame| {
        let s = frame.addr();
        let samples = s + 0x20;
        let point = s + 0x30;
        let direction = s + 0x50;
        let flag = s + 0x2f;
        let flag_across = s + 0x2e;
        let shape = s + 0x70;
        e.mem.set_u32(samples, 0);
        e.mem.set_u32(samples + 4, 0);
        e.mem.set_u32(samples + 8, 0x8000_0000);
        let limit = f32::from_bits(x87_quiet_bits(size.to_bits()));
        let mut vertex = e.mem.u32(t + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let normal = load4(e, vertex + 0x20);
            let position = load4(e, vertex + VERTEX_POSITION);
            store4(e, point, add4(mul4([step; 4], normal), position));
            let result = {
                let parameters = args![
                    this,
                    limit,
                    Ptr::<()>::new(vertex + 0x20),
                    Ptr::<()>::new(point),
                    2
                ];
                e.inline_helper().call(0x00e1_44d0, &parameters).f32()
            };
            if fcom_ah(f64::from(result), 0.0) & 0x41 != 0 {
                e.mem.set_u32(vertex + 0x44, 0xffff_ffff);
            } else {
                let magnitude = x87_quiet_bits(result.to_bits()) & 0x7fff_ffff;
                e.mem.set_u32(point + 0xc, magnitude);
                array_push_vec(e, samples, point);
                let index = e.mem.u32(samples + 4).wrapping_sub(1);
                e.mem.set_u32(vertex + 0x44, index);
            }
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if is_normalized_3(e, triangle + TRIANGLE_PLANE, flag, tolerance) {
                for k in 0..3u32 {
                    let next_slot = (9i32 >> ((2 * k) & 31)) as u32 & 3;
                    let start = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * k);
                    let end = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_slot);
                    let link_slot = triangle + TRIANGLE_LINK_0 + 4 * k;
                    let mut left_to_neighbour = false;
                    for lane in 0..3u32 {
                        let from = x87_load32(e.mem.u32(start + VERTEX_POSITION + 4 * lane));
                        let to = x87_load32(e.mem.u32(end + VERTEX_POSITION + 4 * lane));
                        if fcom_ah(to, from) & 0x41 == 0 {
                            break;
                        }
                        if !parity_even(fcom_ah(to, from) & 0x05) {
                            left_to_neighbour = e.mem.u32(link_slot) & 0xffff_fffc != 0;
                            break;
                        }
                    }
                    if left_to_neighbour {
                        continue;
                    }
                    let plane = load4(e, triangle + TRIANGLE_PLANE);
                    store4(e, direction, plane);
                    let link = e.mem.u32(link_slot);
                    if link & 0xffff_fffc != 0 {
                        let across = link & 0xffff_fffc;
                        let across_edge = link & 3;
                        let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
                        if !is_normalized_3(e, across + TRIANGLE_PLANE, flag_across, tolerance) {
                            continue;
                        }
                        let across_plane = load4(e, across + TRIANGLE_PLANE);
                        let dot = sum_of_three(mul4(across_plane, plane));
                        let condition = fcom_ah(x87_load32(dot.to_bits()), e.mem.f64(0x010c_c5d0));
                        if condition & 0x41 == 0 {
                            continue;
                        }
                        let previous_slot = (0x12i32 >> ((2 * k) & 31)) as u32 & 3;
                        let previous = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_slot);
                        let across_previous_slot = (0x12i32 >> ((2 * across_edge) & 31)) as u32 & 3;
                        let across_previous = e
                            .mem
                            .u32(across + TRIANGLE_VERTEX_0 + 4 * across_previous_slot);
                        let origin = load4(e, start + VERTEX_POSITION);
                        let towards_end = load4(e, end + VERTEX_POSITION);
                        let towards_previous = load4(e, previous + VERTEX_POSITION);
                        let towards_across = load4(e, across_previous + VERTEX_POSITION);
                        store4(e, direction, add4(across_plane, plane));
                        let matrix = s + 0x70;
                        store4(e, matrix, sub4(towards_end, origin));
                        store4(e, matrix + 0x10, sub4(towards_previous, origin));
                        store4(e, matrix + 0x20, sub4(towards_across, origin));
                        let at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::havok::FAMILY,
                            GET_DETERMINANT,
                            crate::havok::vector_geometry::matrix3_get_determinant(
                                e,
                                crate::word_as(matrix),
                                crate::word_as(s + 0xd0)
                            )
                        ))
                        .u32();
                        let determinant = e.mem.u32(at);
                        let condition = fcom_ah(
                            x87_load32(e.mem.u32(DETERMINANT_LIMIT)),
                            x87_m32(determinant),
                        );
                        if condition & 0x41 == 0 {
                            continue;
                        }
                    }
                    let vector = load4(e, direction);
                    let squared = sum_of_three(mul4(vector, vector));
                    if !parity_even(fcom_ah(0.0, f64::from(squared)) & 0x44) {
                        continue;
                    }
                    let first = e.mem.i32(start + 0x44);
                    if first < 0 {
                        continue;
                    }
                    let second = e.mem.i32(end + 0x44);
                    if second < 0 {
                        continue;
                    }
                    let data = e.mem.u32(samples);
                    let first_point = data.wrapping_add((first as u32) << 4);
                    let second_point = data.wrapping_add((second as u32) << 4);
                    e.mem.set_u32(shape, LINE_SHAPE_VTABLE);
                    copy_vec(e, shape + 0x10, first_point);
                    copy_vec(e, shape + 0x20, second_point);
                    e.mem.set_u32(shape + 0x1c, 0x3f00_0000);
                    e.mem.set_u32(shape + 0x2c, 0x3f00_0001);
                    let hit = {
                        let parameters = args![this, Ptr::<()>::new(shape), 0.0f32, 1];
                        e.inline_helper().call(0x00e1_20e0, &parameters).u8()
                    };
                    if hit == 0 {
                        array_push_vec(e, o, first_point);
                        array_push_vec(e, o, second_point);
                    }
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(samples + 4, 0);
        array_free_storage(e, allocator, samples, 16);
    });
}

// Typed from 00e17b00
pub fn join_boundary_loops(e: &mut Engine, this: Ptr, out: Ptr, part: u32) -> u32 {
    let t = this.addr();
    e.with_stack(0x10, |e, frame| {
        let list = frame.addr();
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            if part == 0xffff_ffff || e.mem.u32(triangle + TRIANGLE_INDEX) == part {
                for edge in 0..3u32 {
                    if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc != 0 {
                        continue;
                    }
                    let allocator = memory_allocator(e);
                    let block = e.vcall(allocator, 4, &args![0xcu32]).u32();
                    if block != 0 {
                        e.mem.set_u32(block, 0);
                        e.mem.set_u32(block + 4, 0);
                        e.mem.set_u32(block + 8, 0x8000_0000);
                    }
                    array_push_pair(e, block, triangle, edge);
                    array_push_word(e, list, block);
                }
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        if e.mem.u32(list + 4) == 0 {
            let allocator = memory_allocator(e);
            e.mem.set_u32(list + 4, 0);
            array_free_storage(e, allocator, list, 4);
            return 0;
        }
        let mut marker = 0i32;
        loop {
            let mut size = e.mem.i32(list + 4);
            if size > 0 {
                let mut i = 0u32;
                loop {
                    let mut j = i + 1;
                    if (j as i32) < size {
                        loop {
                            let data = e.mem.u32(list);
                            let loop_i = e.mem.u32(data + 4 * i);
                            let (start_i, end_i) = loop_ends(e, loop_i);
                            if start_i != end_i {
                                let loop_j = e.mem.u32(data + 4 * j);
                                let (start_j, end_j) = loop_ends(e, loop_j);
                                if start_j != end_j {
                                    if start_j == end_i {
                                        let size_j = e.mem.u32(loop_j + 4);
                                        let data_j = e.mem.u32(loop_j);
                                        let allocator = memory_allocator(e);
                                        {
                                            let parameters = args![
                                                Ptr::<()>::new(loop_i),
                                                allocator,
                                                data_j,
                                                size_j as i32
                                            ];
                                            e.inline_helper().call(0x00e2_2640, &parameters);
                                        };
                                        let data = e.mem.u32(list);
                                        let loop_j = e.mem.u32(data + 4 * j);
                                        if loop_j != 0 {
                                            release_array_block(e, loop_j, 8);
                                        }
                                        remove_loop_entry(e, list, j);
                                        j = j.wrapping_sub(1);
                                        marker = -1;
                                    } else if start_i == end_j {
                                        let size_i = e.mem.u32(loop_i + 4);
                                        let data_i = e.mem.u32(loop_i);
                                        let allocator = memory_allocator(e);
                                        {
                                            let parameters = args![
                                                Ptr::<()>::new(loop_j),
                                                allocator,
                                                data_i,
                                                size_i as i32
                                            ];
                                            e.inline_helper().call(0x00e2_2640, &parameters);
                                        };
                                        let data = e.mem.u32(list);
                                        let moved_j = e.mem.u32(data + 4 * j);
                                        let moved_i = e.mem.u32(data + 4 * i);
                                        e.mem.set_u32(data + 4 * i, moved_j);
                                        e.mem.set_u32(data + 4 * j, moved_i);
                                        let data = e.mem.u32(list);
                                        let old_i = e.mem.u32(data + 4 * j);
                                        if old_i != 0 {
                                            release_array_block(e, old_i, 8);
                                        }
                                        remove_loop_entry(e, list, j);
                                        j = j.wrapping_sub(1);
                                        marker = -1;
                                    }
                                }
                            }
                            size = e.mem.i32(list + 4);
                            j = j.wrapping_add(1);
                            if (j as i32) >= size {
                                break;
                            }
                        }
                    }
                    i += 1;
                    if (i as i32) >= size {
                        break;
                    }
                }
            }
            marker += 1;
            if marker >= 1 {
                break;
            }
        }
        let data = e.mem.u32(list);
        let mut best_index = 0u32;
        let first = e.mem.u32(data);
        let mut best = x87_store32(f64::from({
            let parameters = args![Ptr::<()>::new(first)];
            e.inline_helper().call(0x00e1_53f0, &parameters).f32()
        }));
        let count = e.mem.i32(list + 4);
        if count > 1 {
            for index in 1..count as u32 {
                let data = e.mem.u32(list);
                let candidate = e.mem.u32(data + 4 * index);
                let area = {
                    let parameters = args![Ptr::<()>::new(candidate)];
                    e.inline_helper().call(0x00e1_53f0, &parameters).f32()
                };
                let area_bits = x87_store32(f64::from(area));
                let condition = fcom_ah(x87_load32(best), x87_load32(area_bits));
                if !parity_even(condition & 0x05) {
                    best = area_bits;
                    best_index = index;
                }
            }
            if best_index != 0 {
                let data = e.mem.u32(list);
                let chosen = e.mem.u32(data + 4 * best_index);
                let front = e.mem.u32(data);
                e.mem.set_u32(data, chosen);
                e.mem.set_u32(data + 4 * best_index, front);
            }
        }
        let count = e.mem.i32(list + 4);
        let words = e.mem.u32(list);
        let allocator = memory_allocator(e);
        {
            let parameters = args![out, allocator, words, count];
            e.inline_helper().call(0x00e2_29f0, &parameters);
        };
        let result = e.mem.u32(list + 4);
        let allocator = memory_allocator(e);
        e.mem.set_u32(list + 4, 0);
        array_free_storage(e, allocator, list, 4);
        result
    })
}

// Typed from 00e17f40
pub fn collapse_flat_edges(e: &mut Engine, this: Ptr, limits: Ptr) {
    let t = this.addr();
    let l = limits.addr();
    e.with_stack(0x200, |e, frame| {
        let s = frame.addr();
        let first_fan = s;
        let first_buffer = s + 0x10;
        let second_fan = s + 0x90;
        let second_buffer = s + 0xa0;
        let planes = (s + 0x120, s + 0x130);
        let planes_across = (s + 0x140, s + 0x150);
        loop {
            let mut changed = false;
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                let mut next_triangle = e.mem.u32(triangle);
                for k in 0..3u32 {
                    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * k);
                    let across_edge = link & 3;
                    let across = link & 0xffff_fffc;
                    if across == 0 {
                        continue;
                    }
                    let mut state = CollapseState {
                        smallest_dot: 0x3f80_0000,
                        area_before: 0,
                        area_after: 0,
                    };
                    let target_vertex =
                        e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(k));
                    let target = load4(e, target_vertex + VERTEX_POSITION);
                    let mut current = triangle;
                    let mut current_edge = k;
                    loop {
                        collapse_step(e, this, current, current_edge, target, planes, &mut state);
                        let link = e
                            .mem
                            .u32(current + TRIANGLE_LINK_0 + 4 * previous_corner(current_edge));
                        current_edge = link & 3;
                        current = link & 0xffff_fffc;
                        if current == 0 {
                            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * k);
                            let mut slot = next_corner(link & 3);
                            let mut other = link & 0xffff_fffc;
                            while other != 0 {
                                collapse_step(
                                    e,
                                    this,
                                    other,
                                    slot,
                                    target,
                                    planes_across,
                                    &mut state,
                                );
                                let link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * slot);
                                slot = next_corner(link & 3);
                                other = link & 0xffff_fffc;
                            }
                            break;
                        }
                        if current.wrapping_add(current_edge) == k.wrapping_add(triangle) {
                            break;
                        }
                    }
                    let condition =
                        fcom_ah(x87_load32(e.mem.u32(l)), x87_load32(state.smallest_dot));
                    if parity_even(condition & 0x41) {
                        continue;
                    }
                    let difference = x87_store32(x87_sub(
                        x87_load32(state.area_before),
                        x87_m32(state.area_after),
                    ));
                    let magnitude = x87_quiet_bits(difference) & 0x7fff_ffff;
                    let condition = fcom_ah(x87_load32(e.mem.u32(l + 4)), x87_load32(magnitude));
                    if condition & 0x01 != 0 {
                        continue;
                    }
                    e.mem.set_u32(first_fan, first_buffer);
                    e.mem.set_u32(first_fan + 4, 0);
                    e.mem.set_u32(first_fan + 8, 0x8000_0010);
                    collect_fan(e, first_fan, triangle, k);
                    let first_size = e.mem.i32(first_fan + 4);
                    let mut open = false;
                    for index in 0..first_size.max(0) as u32 {
                        let data = e.mem.u32(first_fan);
                        let edge = e.mem.u32(data + 8 * index + 4);
                        let owner = e.mem.u32(data + 8 * index);
                        if e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc == 0
                            || e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * next_corner(edge))
                                & 0xffff_fffc
                                == 0
                        {
                            open = true;
                            break;
                        }
                    }
                    if open {
                        reset_local_pairs(e, first_fan);
                        continue;
                    }
                    e.mem.set_u32(second_fan, second_buffer);
                    e.mem.set_u32(second_fan + 4, 0);
                    e.mem.set_u32(second_fan + 8, 0x8000_0010);
                    collect_fan(e, second_fan, across, across_edge);
                    for fan in [first_fan, second_fan] {
                        let size = e.mem.i32(fan + 4);
                        for index in 0..size.max(0) as u32 {
                            let data = e.mem.u32(fan);
                            let edge = e.mem.u32(data + 8 * index + 4);
                            let owner = e.mem.u32(data + 8 * index);
                            let vertex =
                                e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
                            e.mem.set_u32(vertex + 0x44, 0);
                        }
                    }
                    add_to_end_vertices(e, first_fan, 1);
                    add_to_end_vertices(e, second_fan, 2);
                    let mut shared = 0;
                    let size = e.mem.i32(first_fan + 4);
                    for index in 0..size.max(0) as u32 {
                        let data = e.mem.u32(first_fan);
                        let edge = e.mem.u32(data + 8 * index + 4);
                        let owner = e.mem.u32(data + 8 * index);
                        let vertex = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
                        if e.mem.u32(vertex + 0x44) == 3 {
                            shared += 1;
                        }
                    }
                    if shared != 2 {
                        reset_local_pairs(e, second_fan);
                        reset_local_pairs(e, first_fan);
                        continue;
                    }
                    if next_triangle == triangle || next_triangle == across {
                        let moved = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next_corner(k));
                        next_triangle = moved & 0xffff_fffc;
                    }
                    {
                        let parameters = args![this, triangle, k, 0];
                        e.inline_helper().call(0x00e1_5ab0, &parameters);
                    };
                    changed = true;
                    reset_local_pairs(e, second_fan);
                    reset_local_pairs(e, first_fan);
                    break;
                }
                triangle = next_triangle;
            }
            if !changed {
                break;
            }
        }
        {
            let parameters = args![this];
            e.inline_helper().call(0x00e1_4a90, &parameters).u32()
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e1_14c0,
            crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this))
        );
        {
            let parameters = args![this, u32::MAX];
            e.inline_helper().call(0x00e1_1da0, &parameters);
        };
    });
}

// Typed from 00e18b70
pub fn mesh_segregate_vertices_based_on_part_id(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let parts = {
        let parameters = args![this];
        e.inline_helper().call(0x00e1_1960, &parameters).i32()
    };
    let mut made = 0u32;
    e.with_stack(0x10, |e, map| {
        let map = map.addr();
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let allocator = memory_allocator(e);
        e.call(HK_MAP_RESERVE, &args![map, allocator, 0u32]);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for corner in 0..3u32 {
                let slot = triangle + TRIANGLE_VERTEX_0 + 4 * corner;
                let vertex = e.mem.u32(slot);
                let mut array = e
                    .call(HK_MAP_GET_WITH_DEFAULT, &args![map, vertex, 0u32])
                    .u32();
                if array == 0 {
                    let allocator = memory_allocator(e);
                    let block = e.vcall(allocator, 4, &args![0xcu32]).u32();
                    if block != 0 {
                        e.mem.set_u32(block, 0);
                        e.mem.set_u32(block + 4, 0);
                        e.mem.set_u32(block + 8, 0x8000_0000);
                        array = block;
                    }
                    let allocator = memory_allocator(e);
                    array_reserve_for_append(e, allocator, array, parts, 4);
                    let size = e.mem.i32(array + 4);
                    let data = e.mem.u32(array);
                    let missing = parts.wrapping_sub(size);
                    let mut fill = data.wrapping_add((size as u32).wrapping_mul(4));
                    if missing > 0 {
                        for _ in 0..missing {
                            e.mem.set_u32(fill, 0);
                            fill = fill.wrapping_add(4);
                        }
                    }
                    e.mem.set_i32(array + 4, parts);
                    let key = e.mem.u32(slot);
                    let allocator = memory_allocator(e);
                    e.call(HK_MAP_INSERT, &args![map, allocator, key, array]);
                }
                let vertex = e.mem.u32(slot);
                let part = e.mem.u32(triangle + TRIANGLE_INDEX);
                let data = e.mem.u32(array);
                e.mem
                    .set_u32(data.wrapping_add(part.wrapping_mul(4)), vertex);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut slot = hk_map_next_slot(e, map, 0);
        while slot <= e.mem.i32(map + 8) {
            let data = e.mem.u32(map);
            let array = e
                .mem
                .u32(data.wrapping_add((slot as u32).wrapping_mul(8)) + 4);
            let mut first = 0u32;
            let mut index = 0u32;
            while (index as i32) < e.mem.i32(array + 4) {
                let words = e.mem.u32(array);
                let entry = words.wrapping_add(4 * index);
                if e.mem.u32(entry) != 0 {
                    if first == 0 {
                        first = e.mem.u32(entry);
                    } else {
                        let pool = t + MESH_VERTEX_POOL;
                        let element =
                            pool_take_element(e, pool, 0xa08, |e| {let parameters=args![Ptr::<()>::new(pool)]; e.inline_helper().call(0x00e2_3530,&parameters).u32()});
                        for word in 0..14u32 {
                            let value = e.mem.u32(first + 0x10 + 4 * word);
                            e.mem.set_u32(element + 0x10 + 4 * word, value);
                        }
                        pool_link_front(e, pool, element);
                        made = made.wrapping_add(1);
                        let words = e.mem.u32(array);
                        e.mem.set_u32(words.wrapping_add(4 * index), element);
                    }
                }
                index += 1;
            }
            slot = hk_map_next_slot(e, map, slot + 1);
        }
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for corner in 0..3u32 {
                let slot = triangle + TRIANGLE_VERTEX_0 + 4 * corner;
                let vertex = e.mem.u32(slot);
                let array = e
                    .call(HK_MAP_GET_WITH_DEFAULT, &args![map, vertex, 0u32])
                    .u32();
                let part = e.mem.u32(triangle + TRIANGLE_INDEX);
                let data = e.mem.u32(array);
                let replacement = e.mem.u32(data.wrapping_add(part.wrapping_mul(4)));
                e.mem.set_u32(slot, replacement);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let mut slot = hk_map_next_slot(e, map, 0);
        while slot <= e.mem.i32(map + 8) {
            let data = e.mem.u32(map);
            let array = e
                .mem
                .u32(data.wrapping_add((slot as u32).wrapping_mul(8)) + 4);
            if array != 0 {
                release_array_block(e, array, 4);
            }
            slot = hk_map_next_slot(e, map, slot + 1);
        }
        let allocator = memory_allocator(e);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    });
    made
}

// Typed from 00e18ed0
pub fn mesh_split_edge(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    triangle: u32,
    edge: u32,
    vertex: u32,
    recompute: u8,
) {
    let t = this.addr();
    let pool = Ptr::<()>::new(t + MESH_TRIANGLE_POOL);
    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * edge);
    let previous = previous_corner(edge);
    if link & 0xffff_fffc == 0 {
        let first = {
            let parameters = args![pool, Ptr::<()>::new(triangle)];
            e.inline_helper().call(0x00e2_41a0, &parameters).u32()
        };
        let previous_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
        let edge_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge);
        e.mem.set_u32(first + TRIANGLE_VERTEX_0, vertex);
        e.mem.set_u32(first + TRIANGLE_VERTEX_1, previous_vertex);
        e.mem.set_u32(first + TRIANGLE_VERTEX_2, edge_vertex);
        e.mem
            .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge, vertex);
        let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
        let across_edge = across & 3;
        let across_triangle = across & 0xffff_fffc;
        e.mem.set_u32(
            first + TRIANGLE_LINK_0 + 4,
            across_edge.wrapping_add(across_triangle),
        );
        if across_triangle != 0 {
            e.mem.set_u32(
                across_triangle + TRIANGLE_LINK_0 + 4 * across_edge,
                first.wrapping_add(1),
            );
        }
        e.mem
            .set_u32(first + TRIANGLE_LINK_0, previous.wrapping_add(triangle));
        if triangle != 0 {
            e.mem
                .set_u32(triangle + TRIANGLE_LINK_0 + 4 * previous, first);
        }
        link_to_static_pair(e, first, 2);
        if recompute != 0 {
            {
                let parameters = args![this, Ptr::<()>::new(first)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
            {
                let parameters = args![this, Ptr::<()>::new(triangle)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
        }
    } else {
        let across_edge = link & 3;
        let across = link & 0xffff_fffc;
        let first = {
            let parameters = args![pool, Ptr::<()>::new(triangle)];
            e.inline_helper().call(0x00e2_41a0, &parameters).u32()
        };
        let second = {
            let parameters = args![pool, Ptr::<()>::new(across)];
            e.inline_helper().call(0x00e2_41a0, &parameters).u32()
        };
        let across_previous = previous_corner(across_edge);
        let across_next = next_corner(across_edge);
        let a_previous = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
        e.mem.set_u32(first + TRIANGLE_VERTEX_0, vertex);
        e.mem.set_u32(first + TRIANGLE_VERTEX_1, a_previous);
        let b_next = e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * across_next);
        e.mem.set_u32(first + TRIANGLE_VERTEX_2, b_next);
        e.mem.set_u32(second + TRIANGLE_VERTEX_0, vertex);
        let a_next = e
            .mem
            .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
        let b_previous = e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * across_previous);
        e.mem.set_u32(second + TRIANGLE_VERTEX_1, b_previous);
        e.mem.set_u32(second + TRIANGLE_VERTEX_2, a_next);
        e.mem
            .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * edge, vertex);
        e.mem
            .set_u32(across + TRIANGLE_VERTEX_0 + 4 * across_edge, vertex);
        let around = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
        let around_edge = around & 3;
        let around_triangle = around & 0xffff_fffc;
        e.mem.set_u32(
            first + TRIANGLE_LINK_0 + 4,
            around_edge.wrapping_add(around_triangle),
        );
        if around_triangle != 0 {
            e.mem.set_u32(
                around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
                first.wrapping_add(1),
            );
        }
        let around = e.mem.u32(across + TRIANGLE_LINK_0 + 4 * across_previous);
        let around_edge = around & 3;
        let around_triangle = around & 0xffff_fffc;
        e.mem.set_u32(
            second + TRIANGLE_LINK_0 + 4,
            around_edge.wrapping_add(around_triangle),
        );
        if around_triangle != 0 {
            e.mem.set_u32(
                around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
                second.wrapping_add(1),
            );
        }
        e.mem
            .set_u32(first + TRIANGLE_LINK_0, triangle.wrapping_add(previous));
        if triangle != 0 {
            e.mem
                .set_u32(triangle + TRIANGLE_LINK_0 + 4 * previous, first);
        }
        e.mem.set_u32(
            second + TRIANGLE_LINK_0,
            across_previous.wrapping_add(across),
        );
        if across != 0 {
            e.mem
                .set_u32(across + TRIANGLE_LINK_0 + 4 * across_previous, second);
        }
        e.mem.set_u32(
            first + TRIANGLE_LINK_0 + 8,
            across_edge.wrapping_add(across),
        );
        if across != 0 {
            e.mem.set_u32(
                across + TRIANGLE_LINK_0 + 4 * across_edge,
                first.wrapping_add(2),
            );
        }
        e.mem
            .set_u32(second + TRIANGLE_LINK_0 + 8, edge.wrapping_add(triangle));
        if triangle != 0 {
            e.mem.set_u32(
                triangle + TRIANGLE_LINK_0 + 4 * edge,
                second.wrapping_add(2),
            );
        }
        if recompute != 0 {
            {
                let parameters = args![this, Ptr::<()>::new(first)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
            {
                let parameters = args![this, Ptr::<()>::new(second)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
            {
                let parameters = args![this, Ptr::<()>::new(triangle)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
            {
                let parameters = args![this, Ptr::<()>::new(across)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
        }
    }
    e.mem.set_u32(out.addr(), triangle);
    e.mem.set_u32(out.addr() + 4, previous);
}

// Typed from 00e195c0
pub fn add_degenerate_triangles(
    e: &mut Engine,
    this: Ptr,
    threshold: f32,
    offset: f32,
    other: Ptr,
) {
    let t = this.addr();
    let o = other.addr();
    e.with_stack(0x80, |e, frame| {
        let pairs = frame.addr();
        let floats = frame.addr() + 0x10;

        let scratch = frame.addr() + 0x20;
        e.mem.set_u32(pairs, 0);
        e.mem.set_u32(pairs + 4, 0);
        e.mem.set_u32(floats, 0);
        e.mem.set_u32(floats + 4, 0);
        e.mem.set_u32(pairs + 8, 0x8000_0000);
        e.mem.set_u32(floats + 8, 0x8000_0000);
        let count = e.mem.i32(o + MESH_TRIANGLE_COUNT).wrapping_mul(3);
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, pairs, count, 8);
        let count = e.mem.i32(o + MESH_TRIANGLE_COUNT).wrapping_mul(3);
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, floats, count, 4);
        let mut triangle = e.mem.u32(o + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            for k in 0..3u32 {
                let start = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * k);
                let end = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(k));
                let link_slot = triangle + TRIANGLE_LINK_0 + 4 * k;
                let mut left_to_neighbour = false;
                for lane in 0..3u32 {
                    let from = x87_load32(e.mem.u32(start + VERTEX_POSITION + 4 * lane));
                    let to = x87_load32(e.mem.u32(end + VERTEX_POSITION + 4 * lane));
                    if fcom_ah(to, from) & 0x41 == 0 {
                        break;
                    }
                    if !parity_even(fcom_ah(to, from) & 0x05) {
                        left_to_neighbour = e.mem.u32(link_slot) & 0xffff_fffc != 0;
                        break;
                    }
                }
                if left_to_neighbour || e.mem.u32(link_slot) & 0xffff_fffc == 0 {
                    continue;
                }
                let determinant = {
                    let parameters = args![Ptr::<()>::new(triangle), k];
                    e.inline_helper().call(0x00e1_3870, &parameters).f32()
                };
                let zero = e.mem.f32(0x0101_1d78);
                if fcom_ah(f64::from(determinant), f64::from(zero)) & 0x41 != 0 {
                    continue;
                }
                array_push_pair(e, pairs, triangle, k);
                let allocator = memory_allocator(e);
                let capacity = e.mem.u32(floats + 8) & 0x3fff_ffff;
                if e.mem.u32(floats + 4) == capacity {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            crate::word_as(allocator),
                            crate::word_as(floats),
                            crate::word_as(4u32)
                        )
                    );
                }
                let size = e.mem.u32(floats + 4);
                let data = e.mem.u32(floats);
                e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), 0);
                e.mem.set_u32(floats + 4, size.wrapping_add(1));
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let total = e.mem.i32(pairs + 4);
        for index in 0..total.max(0) as u32 {
            let data = e.mem.u32(pairs);
            let owner = e.mem.u32(data + 8 * index);
            let edge = e.mem.u32(data + 8 * index + 4);
            let link = e.mem.u32(owner + TRIANGLE_LINK_0 + 4 * edge) & 0xffff_fffc;
            let dot = sum_of_three(mul4(
                load4(e, link + TRIANGLE_PLANE),
                load4(e, owner + TRIANGLE_PLANE),
            ));
            let angle = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_4a70,
                crate::havok::maths::acos(e, crate::word_as(x87_quiet_bits(dot.to_bits())))
            ))
            .st0;
            let values = e.mem.u32(floats);
            e.mem
                .set_u32(values.wrapping_add(4 * index), x87_store32(angle));
        }
        let mut largest = 0u32;
        let values = e.mem.u32(floats);
        for index in 0..total.max(0) as u32 {
            let value = x87_quiet_bits(e.mem.u32(values.wrapping_add(4 * index)));
            let condition = fcom_ah(x87_load32(largest), x87_load32(value));
            if !parity_even(condition & 0x05) {
                largest = value;
            }
        }
        if total > 0 {
            for index in 0..total as u32 {
                let values = e.mem.u32(floats);
                let value = e.mem.u32(values.wrapping_add(4 * index));
                let scaled = x87_store32(x87_div(x87_load32(value), x87_load32(largest)));
                e.mem.set_u32(values.wrapping_add(4 * index), scaled);
            }
        }
        for index in 0..total.max(0) as u32 {
            let values = e.mem.u32(floats);
            let value = e.mem.u32(values.wrapping_add(4 * index));
            let condition = fcom_ah(x87_load32(threshold.to_bits()), x87_load32(value));
            if parity_even(condition & 0x05) {
                continue;
            }
            let data = e.mem.u32(pairs);
            let owner = e.mem.u32(data + 8 * index);
            let edge = e.mem.u32(data + 8 * index + 4);
            let first = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * edge);
            let first_position = load4(e, first + VERTEX_POSITION);
            let first_normal = load4(e, first + 0x20);
            let second = e.mem.u32(owner + TRIANGLE_VERTEX_0 + 4 * next_corner(edge));
            let second_position = load4(e, second + VERTEX_POSITION);
            let second_normal = load4(e, second + 0x20);
            let moved_first = add4(mul4([offset; 4], first_normal), first_position);
            let moved_second = add4(mul4([offset; 4], second_normal), second_position);
            let vertex_pool = t + MESH_VERTEX_POOL;
            let mut made = [0u32; 2];
            for slot in made.iter_mut() {
                let element = pool_take_element(e, vertex_pool, 0xa08, |e| {
                    let parameters = args![Ptr::<()>::new(vertex_pool)];
                    e.inline_helper().call(0x00e2_3530, &parameters).u32()
                });
                for word in 0..12u32 {
                    let value = e.mem.u32(scratch + 4 * word);
                    e.mem.set_u32(element + 0x10 + 4 * word, value);
                }
                e.mem.set_u32(element + 0x40, 0xffff_ffff);
                e.mem.set_u32(element + 0x44, 0xffff_ffff);
                pool_link_front(e, vertex_pool, element);
                *slot = element;
            }
            store4(e, made[0] + VERTEX_POSITION, moved_first);
            store4(e, made[1] + VERTEX_POSITION, moved_second);
            let triangle_pool = t + MESH_TRIANGLE_POOL;
            let element = pool_take_element(e, triangle_pool, 0xa08, |e| {
                let parameters = args![Ptr::<()>::new(triangle_pool)];
                e.inline_helper().call(0x00e2_3530, &parameters).u32()
            });
            for word in 0..15u32 {
                let value = e.mem.u32(scratch + 4 * word);
                e.mem.set_u32(element + 8 + 4 * word, value);
            }
            pool_link_front(e, triangle_pool, element);
            e.mem.set_u32(element + TRIANGLE_VERTEX_0, made[0]);
            e.mem.set_u32(element + TRIANGLE_VERTEX_1, made[1]);
            e.mem.set_u32(element + TRIANGLE_VERTEX_2, made[0]);
            {
                let parameters = args![this, Ptr::<()>::new(element)];
                e.inline_helper().call(0x00e1_1910, &parameters).bool()
            };
            for link in 0..3u32 {
                link_to_static_pair(e, element, link);
            }
        }
        let allocator = memory_allocator(e);
        e.mem.set_u32(floats + 4, 0);
        array_free_storage(e, allocator, floats, 4);
        e.mem.set_u32(floats, 0);
        e.mem.set_u32(floats + 8, 0x8000_0000);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pairs + 4, 0);
        array_free_storage(e, allocator, pairs, 8);
    });
}

// Typed from 00e19d60
pub fn mesh_clip_triangles(
    e: &mut Engine,
    mesh_a: Ptr,
    triangle_a: u32,
    mesh_b: Ptr,
    triangle_b: u32,
    tolerance: f32,
) -> u8 {
    let tolerance_q = x87_load32(tolerance.to_bits());
    let tol2_bits = x87_store32(x87_mul(tolerance_q, tolerance_q));
    let tol2 = x87_load32(tol2_bits);
    let meshes = [mesh_a, mesh_b];
    let triangles = [triangle_a, triangle_b];
    e.with_stack(0x200, |e, frame| {
        let s = frame.addr();
        let out = s + 0x10;
        let split_point = s + 0xb0;
        let segment_p0 = s + 0x70;
        let segment_p1 = s + 0x90;
        let segment_q0 = s + 0x40;
        let segment_q1 = s + 0x50;
        let parameter_s = s + 0x24;
        let parameter_t = s + 0x2c;
        let ones = load4(e, ONES);

        for i in 0..3u32 {
            let p0 = corner_position(e, triangle_a, i);
            let p1 = corner_position(e, triangle_a, next_corner(i));
            store4(e, segment_p0, p0);
            store4(e, segment_p1, p1);
            for j in 0..3u32 {
                let q0 = corner_position(e, triangle_b, j);
                let q1 = corner_position(e, triangle_b, next_corner(j));
                store4(e, segment_q0, q0);
                store4(e, segment_q1, q1);
                let distance = e
                    .call(
                        SEGMENT_DISTANCE,
                        &args![
                            segment_p0,
                            segment_p1,
                            segment_q0,
                            segment_q1,
                            parameter_s,
                            parameter_t
                        ],
                    )
                    .st0;
                if fcom_ah(tolerance_q, distance) & 0x41 != 0 {
                    continue;
                }
                let along = e.mem.f32(parameter_s);
                let point = add4(mul4(sub4(ones, [along; 4]), p0), mul4(p1, [along; 4]));
                store4(e, split_point, point);
                let from_p0 = squared_distance(p0, point);
                let mut first_ok = fcom_ah(tol2, x87_load32(from_p0.to_bits())) & 0x01 != 0;
                let mut second_ok = first_ok;
                let from_p1 = squared_distance(p1, point);
                if !parity_even(fcom_ah(x87_load32(from_p1.to_bits()), tol2) & 0x41) {
                    first_ok = false;
                }
                let from_q0 = squared_distance(q0, point);
                if !parity_even(fcom_ah(x87_load32(from_q0.to_bits()), tol2) & 0x41) {
                    second_ok = false;
                }
                let from_q1 = squared_distance(q1, point);
                if !parity_even(fcom_ah(x87_load32(from_q1.to_bits()), tol2) & 0x41) {
                    second_ok = false;
                }
                if first_ok && second_ok {
                    {
                        let parameters = args![
                            mesh_a,
                            Ptr::<()>::new(out),
                            triangle_a,
                            i,
                            Ptr::<()>::new(split_point),
                            0
                        ];
                        e.inline_helper().call(0x00e1_91a0, &parameters).ptr::<()>()
                    };
                    {
                        let parameters = args![
                            mesh_b,
                            Ptr::<()>::new(out),
                            triangle_b,
                            j,
                            Ptr::<()>::new(split_point),
                            0
                        ];
                        e.inline_helper().call(0x00e1_91a0, &parameters).ptr::<()>()
                    };
                    let along_bits = x87_quiet_bits(e.mem.u32(parameter_s));
                    let across_bits = x87_quiet_bits(e.mem.u32(parameter_t));
                    report_message(
                        e,
                        &[
                            ReportPiece::Text(0x010e_b040),
                            ReportPiece::Float(along_bits),
                            ReportPiece::Text(CLIP_SEPARATOR),
                            ReportPiece::Float(across_bits),
                        ],
                        0x89f,
                    );
                    return 0;
                }
            }
        }

        for pass in [1usize, 0] {
            let vertex_triangle = triangles[1 - pass];
            let edge_triangle = triangles[pass];
            let edge_mesh = meshes[pass];
            for v in 0..3u32 {
                let vertex = e.mem.u32(vertex_triangle + TRIANGLE_VERTEX_0 + 4 * v);
                let at = vertex + VERTEX_POSITION;
                for edge in 0..3u32 {
                    let point = load4(e, at);
                    let end_0 = corner_position(e, edge_triangle, edge);
                    store4(e, segment_q0, end_0);
                    let end_1 = corner_position(e, edge_triangle, next_corner(edge));
                    store4(e, segment_q1, end_1);
                    e.mem.set_f32(s + 0x68, 1.0);
                    let near_0 = squared_distance(point, end_0);
                    if !parity_even(fcom_ah(x87_load32(near_0.to_bits()), tol2) & 0x05) {
                        continue;
                    }
                    let near_1 = squared_distance(point, end_1);
                    if !parity_even(fcom_ah(x87_load32(near_1.to_bits()), tol2) & 0x05) {
                        continue;
                    }
                    let distance = e
                        .call(
                            POINT_TO_LINE_DISTANCE,
                            &args![at, segment_q0, segment_q1, s + 0x68],
                        )
                        .st0;
                    if fcom_ah(tol2, distance) & 0x41 == 0 {
                        {
                            let parameters = args![
                                edge_mesh,
                                Ptr::<()>::new(out),
                                edge_triangle,
                                edge,
                                Ptr::<()>::new(at),
                                0
                            ];
                            e.inline_helper().call(0x00e1_91a0, &parameters).ptr::<()>()
                        };
                        report_message(e, &[ReportPiece::Text(0x010e_b028)], 0x8b7);
                        return 1;
                    }
                }
            }
        }

        let zero = e.mem.f32(0x0101_1d78);
        let three = e.mem.f32(0x0101_7718);
        let half = e.mem.f32(0x0101_6248);
        let plane_at = s + 0x90;
        let flag = s + 0x73;
        for (q, r) in [(0usize, 1usize), (1, 0)] {
            let plane_triangle = triangles[q];
            let other_triangle = triangles[1 - q];
            let v0 = corner_position(e, plane_triangle, 0);
            let v1 = corner_position(e, plane_triangle, 1);
            let v2 = corner_position(e, plane_triangle, 2);
            store4(e, s + 0xc0, v0);
            store4(e, s + 0xd0, v1);
            store4(e, s + 0xe0, v2);
            let normal = cross_ps(sub4(v1, v0), sub4(v2, v0));
            let squared = sum_of_three(mul4(normal, normal));
            let estimate = rsqrt_estimate(squared);
            let refined = (half * estimate) * (three - (squared * estimate) * estimate);
            let scale = if squared == zero { 0.0 } else { refined };
            let plane_normal = mul4([scale; 4], normal);
            store4(e, plane_at, plane_normal);
            let offset = e.mem.f32(ZERO_LANES) - sum_of_three(mul4(plane_normal, v0));
            e.mem
                .set_u32(plane_at + 0xc, x87_quiet_bits(offset.to_bits()));
            let tolerance_bits = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if !is_normalized_3(e, plane_at, flag, tolerance_bits) {
                continue;
            }
            let plane = load4(e, plane_at);
            for i in 0..3u32 {
                let a0 = corner_position(e, other_triangle, i);
                let a1 = corner_position(e, other_triangle, next_corner(i));
                let signed_distance = |position: Vec4| {
                    let products = mul4(position, plane);
                    (products[2] + (products[1] + products[0])) + plane[3]
                };
                let clamp = |distance: f32| {
                    let magnitude = x87_quiet_bits(distance.to_bits()) & 0x7fff_ffff;
                    if !parity_even(fcom_ah(x87_load32(magnitude), tolerance_q) & 0x41) {
                        0
                    } else {
                        x87_quiet_bits(distance.to_bits())
                    }
                };
                let d0_bits = clamp(signed_distance(a0));
                let d1_bits = clamp(signed_distance(a1));
                let product = x87_mul(x87_load32(d1_bits), x87_load32(d0_bits));
                if parity_even(fcom_ah(product, e.mem.f64(0x0101_2060)) & 0x05) {
                    continue;
                }
                let fraction = x87_store32(x87_div(
                    x87_load32(d0_bits),
                    x87_sub(x87_load32(d0_bits), x87_load32(d1_bits)),
                ));
                let fraction_v = f32::from_bits(fraction);
                let point = add4(
                    mul4(sub4(ones, [fraction_v; 4]), a0),
                    mul4([fraction_v; 4], a1),
                );
                let from_a0 = squared_distance(point, a0);
                store4(e, split_point, point);
                if fcom_ah(x87_load32(from_a0.to_bits()), tol2) & 0x41 != 0 {
                    continue;
                }
                let from_a1 = squared_distance(point, a1);
                if fcom_ah(x87_load32(from_a1.to_bits()), tol2) & 0x41 != 0 {
                    continue;
                }
                let inside = e
                    .call(
                        CHECK_POINT_INSIDE_TRIANGLE,
                        &args![
                            split_point,
                            s + 0xc0,
                            s + 0xd0,
                            s + 0xe0,
                            x87_quiet_bits(e.mem.u32(0x010c_8440))
                        ],
                    )
                    .bool();
                if !inside {
                    continue;
                }
                {
                    let parameters = args![
                        meshes[r],
                        Ptr::<()>::new(s + 0x70),
                        other_triangle,
                        i,
                        Ptr::<()>::new(split_point),
                        0
                    ];
                    e.inline_helper().call(0x00e1_91a0, &parameters).ptr::<()>()
                };
                {
                    let parameters =
                        args![meshes[q], plane_triangle, Ptr::<()>::new(split_point), 0];
                    e.inline_helper().call(0x00e1_9200, &parameters).u32()
                };
                let t = x87_store32(x87_div(
                    x87_load32(d0_bits),
                    x87_sub(x87_load32(d0_bits), x87_load32(d1_bits)),
                ));
                report_message(
                    e,
                    &[
                        ReportPiece::Text(0x010e_b010),
                        ReportPiece::Float(x87_quiet_bits(t)),
                    ],
                    0x8d7,
                );
                return 1;
            }
        }
        0
    })
}

// Typed from 00e1ab00
pub fn mesh_fix_t_junctions(e: &mut Engine, this: Ptr, tolerance: f32, report: u8) {
    let t = this.addr();
    let tolerance_q = x87_load32(tolerance.to_bits());
    let tol2_bits = x87_store32(x87_mul(tolerance_q, tolerance_q));
    let tol2 = x87_load32(tol2_bits);
    let mut fixes = 0u32;
    {
        let parameters = args![this];
        e.inline_helper().call(0x00e1_5e50, &parameters);
    };
    e.with_stack(0x100, |e, frame| {
        let s = frame.addr();
        let collector = s + 0x4c;
        let candidates = collector + 4;
        let bounds = s + 0x80;
        let out = s + 0x74;
        loop {
            let mut changed = false;
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                for k in 0..3u32 {
                    if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * k) & 0xffff_fffc != 0 {
                        continue;
                    }
                    e.mem.set_u32(collector, 0x010e_af00);
                    e.mem.set_u32(collector + 4, 0);
                    e.mem.set_u32(collector + 8, 0);
                    e.mem.set_u32(collector + 0xc, 0x8000_0000);
                    let two_tolerance =
                        f32::from_bits(x87_store32(x87_add(tolerance_q, tolerance_q)));
                    let start_slot = triangle + TRIANGLE_VERTEX_0 + 4 * k;
                    let end_slot = triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(k);
                    let start_position = load4(e, e.mem.u32(start_slot) + VERTEX_POSITION);
                    let end_position = load4(e, e.mem.u32(end_slot) + VERTEX_POSITION);
                    let minimum = min_ps(start_position, end_position);
                    let maximum = max_ps(start_position, end_position);
                    store4(e, bounds + 0x10, add4([two_tolerance; 4], maximum));
                    store4(e, bounds, sub4(minimum, [two_tolerance; 4]));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_d570, crate::havok::operations::hk_aabb_tree_query_utils_query_aabb_uint(e, crate::word_as(t + 0x40), crate::word_as(bounds), crate::word_as(collector)));
                    let mut index = 0i32;
                    if e.mem.i32(collector + 8) > 0 {
                        loop {
                            if changed {
                                break;
                            }
                            let other = e.mem.u32(e.mem.u32(candidates) + 4 * index as u32);
                            if other != triangle {
                                for m in 0..3u32 {
                                    let own_link = e.mem.u32(other + TRIANGLE_LINK_0 + 4 * m);
                                    let previous = previous_corner(m);
                                    if own_link & 0xffff_fffc != 0
                                        && e.mem.u32(other + TRIANGLE_LINK_0 + 4 * previous)
                                            & 0xffff_fffc
                                            != 0
                                    {
                                        continue;
                                    }
                                    let vertex = e.mem.u32(other + TRIANGLE_VERTEX_0 + 4 * m);
                                    let start = e.mem.u32(start_slot);
                                    let point_position = load4(e, vertex + VERTEX_POSITION);
                                    let from_start = squared_distance(
                                        point_position,
                                        load4(e, start + VERTEX_POSITION),
                                    );
                                    if fcom_ah(x87_load32(from_start.to_bits()), tol2) & 0x41 != 0 {
                                        continue;
                                    }
                                    let end = e.mem.u32(end_slot);
                                    let from_end = squared_distance(
                                        point_position,
                                        load4(e, end + VERTEX_POSITION),
                                    );
                                    if fcom_ah(x87_load32(from_end.to_bits()), tol2) & 0x41 != 0 {
                                        continue;
                                    }
                                    e.mem.set_f32(s + 0x60, 0.0);
                                    let distance = e
                                        .call(
                                            POINT_TO_LINE_DISTANCE,
                                            &args![
                                                vertex + VERTEX_POSITION,
                                                start + VERTEX_POSITION,
                                                end + VERTEX_POSITION,
                                                s + 0x60
                                            ],
                                        )
                                        .st0;
                                    let distance_bits = x87_store32(distance);
                                    let parameter = x87_load32(e.mem.u32(s + 0x60));
                                    let epsilon = x87_load32(e.mem.u32(DETERMINANT_LIMIT));
                                    if fcom_ah(parameter, epsilon) & 0x41 != 0 {
                                        continue;
                                    }
                                    if parity_even(
                                        fcom_ah(parameter, e.mem.f64(0x010d_5370)) & 0x05,
                                    ) {
                                        continue;
                                    }
                                    if fcom_ah(tol2, x87_load32(distance_bits)) & 0x01 != 0 {
                                        continue;
                                    }
                                    typed_call!(crate::havok::FAMILY, 0x00e1_8ed0, crate::havok::mesh_geometry::mesh_split_edge(e, this, Ptr::new(out), triangle, k, vertex, 0); inline);
                                    {let parameters=args![this]; e.inline_helper().call(0x00e1_5e50,&parameters);};
                                    fixes = fixes.wrapping_add(1);
                                    changed = true;
                                    break;
                                }
                            }
                            index += 1;
                            if index >= e.mem.i32(collector + 8) {
                                break;
                            }
                        }
                    }
                    let allocator = memory_allocator(e);
                    e.mem.set_u32(collector + 8, 0);
                    array_free_storage(e, allocator, candidates, 4);
                    e.mem.set_u32(candidates, 0);
                    e.mem.set_u32(collector + 0xc, 0x8000_0000);
                    e.mem.set_u32(collector, 0x010c_d664);
                }
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            if !changed {
                break;
            }
        }
    });
    if report != 0 && fixes != 0 {
        report_message(
            e,
            &[ReportPiece::Text(0x010e_b06c), ReportPiece::Int(fixes)],
            0xca0,
        );
        typed_call!(crate::havok::FAMILY, 0x00e1_4d10, crate::havok::mesh_geometry::mesh_fix_bindings(e, this); inline);
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
    }
}

// Typed from 00e1aec0
pub fn mesh_split_parts(e: &mut Engine, this: Ptr, first_part: u32, second_part: u32) {
    let t = this.addr();
    e.with_stack(0x1c0, |e, frame| {
        let s = frame.addr();
        let pairs = s + 0x34;
        let points = s + 0x80;
        let corners_first = s + 0xb0;
        let corners_second = s + 0xe0;
        let epsilon_slot = s + 0x120;
        let first_out = s + 0x1a8;
        let second_out = s + 0x1b8;
        e.mem.set_u32(pairs, 0);
        e.mem.set_u32(pairs + 4, 0);
        e.mem.set_u32(pairs + 8, 0x8000_0000);
        let tolerance = f32::from_bits(e.mem.u32(NORMALIZED_TOLERANCE));
        store4(e, epsilon_slot, [tolerance, 0.0, 0.0, 0.0]);
        loop {
            let mut split = false;
            {
                let parameters = args![this];
                e.inline_helper().call(0x00e1_5e50, &parameters);
            };
            e.mem.set_u32(pairs + 4, 0);
            e.call(QUERY_TREE_COLLISION, &args![t + 0x40, t + 0x40, pairs]);
            let mut index = 0u32;
            if e.mem.i32(pairs + 4) > 0 {
                loop {
                    let data = e.mem.u32(pairs);
                    let key = e.mem.u32(data + 8 * index);
                    let node = engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00d9_a4c0,
                        crate::havok::methods::get_stride(
                            e,
                            crate::word_as(t + 0x5c),
                            crate::word_as(key)
                        )
                    );
                    let mut first_triangle = e.mem.u32(node + 0x20);
                    let data = e.mem.u32(pairs);
                    let key = e.mem.u32(data + 8 * index + 4);
                    let node = engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00d9_a4c0,
                        crate::havok::methods::get_stride(
                            e,
                            crate::word_as(t + 0x5c),
                            crate::word_as(key)
                        )
                    );
                    let mut second_triangle = e.mem.u32(node + 0x20);
                    if e.mem.u32(second_triangle + TRIANGLE_INDEX) == first_part {
                        std::mem::swap(&mut first_triangle, &mut second_triangle);
                    }
                    if e.mem.u32(first_triangle + TRIANGLE_INDEX) == first_part
                        && e.mem.u32(second_triangle + TRIANGLE_INDEX) == second_part
                        && fcom_ah(
                            x87_load32(triangle_cross_length(e, second_triangle).to_bits()),
                            e.mem.f64(MINIMUM_CROSS_LENGTH),
                        ) & 0x41
                            == 0
                    {
                        for corner in 0..3u32 {
                            let vertex = e.mem.u32(first_triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            copy_vec(e, corners_first + 0x10 * corner, vertex + VERTEX_POSITION);
                            let vertex =
                                e.mem.u32(second_triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            copy_vec(e, corners_second + 0x10 * corner, vertex + VERTEX_POSITION);
                        }
                        let hit = e
                            .call(TRIANGLES_INTERSECT, &args![corners_first, corners_second])
                            .u32();
                        if hit != 0 {
                            let plane = load4(e, first_triangle + TRIANGLE_PLANE);
                            let a = corner_position(e, second_triangle, 0);
                            let b = corner_position(e, second_triangle, 1);
                            let c = corner_position(e, second_triangle, 2);
                            let zero = e.mem.f32(0x0101_1d78);
                            let epsilon = e.mem.f32(epsilon_slot);
                            let [da, db, dc] = corner_distances(plane, [a, b, c], epsilon, zero);
                            let ones = load4(e, ONES);
                            let t1 = da / (da - db);
                            let point_1 = add4(mul4(sub4(ones, [t1; 4]), a), mul4([t1; 4], b));
                            let t2 = db / (db - dc);
                            let point_2 = add4(mul4(sub4(ones, [t2; 4]), b), mul4([t2; 4], c));
                            let t3 = dc / (dc - da);
                            let point_3 = add4(mul4(sub4(ones, [t3; 4]), c), mul4([t3; 4], a));
                            let mut mask = 0u32;
                            for (bit, product) in [(1u32, da * db), (2, db * dc), (4, dc * da)] {
                                if fcom_ah(0.0, f64::from(product)) & 0x41 == 0 {
                                    mask += bit;
                                }
                            }
                            let epsilon = e.mem.f32(epsilon_slot);
                            let limit = x87_load32(epsilon.to_bits());
                            let corners = [a, b, c];
                            let candidates = [point_1, point_2, point_3];
                            for (corner, point) in candidates.into_iter().enumerate() {
                                let bit = 1u32 << corner;
                                if mask & bit == 0 {
                                    continue;
                                }

                                let offset = sub4(point, corners[corner]);
                                let near = sum_of_three(mul4(offset, offset)).sqrt();
                                let mut remove =
                                    fcom_ah(limit, x87_load32(near.to_bits())) & 0x01 == 0;
                                if !remove {
                                    let offset = sub4(point, corners[(corner + 1) % 3]);
                                    let next = sum_of_three(mul4(offset, offset)).sqrt();
                                    remove = fcom_ah(limit, x87_load32(next.to_bits())) & 0x01 == 0;
                                }
                                if remove {
                                    mask &= !bit;
                                }
                            }
                            let width = plane[3];
                            for (corner, point) in candidates.into_iter().enumerate() {
                                if mask & (1u32 << corner) == 0 {
                                    continue;
                                }
                                let product = mul4(point, plane);
                                let along = (product[1] + product[0]) + (product[2] + width);
                                let magnitude = x87_quiet_bits(along.to_bits()) & 0x7fff_ffff;
                                let condition = fcom_ah(limit, x87_load32(magnitude));
                                if !parity_even(condition & 0x05) {
                                    mask = 0;
                                    break;
                                }
                            }
                            store4(e, points, point_1);
                            store4(e, points + 0x10, point_2);
                            store4(e, points + 0x20, point_3);
                            let this_mesh = this;
                            let split_at =
                                |e: &mut Engine, out: u32, triangle: u32, edge: u32, point: u32| {
                                    let parameters = args![
                                        this_mesh,
                                        Ptr::<()>::new(out),
                                        triangle,
                                        edge,
                                        Ptr::<()>::new(point),
                                        0
                                    ];
                                    e.inline_helper().call(0x00e1_91a0, &parameters).ptr::<()>()
                                };
                            match mask {
                                0 => {}
                                1 => {
                                    split_at(e, first_out, second_triangle, 0, points);
                                    split = true;
                                }
                                2 => {
                                    split_at(e, first_out, second_triangle, 1, points + 0x10);
                                    split = true;
                                }
                                3 => {
                                    let result =
                                        split_at(e, first_out, second_triangle, 0, points).addr();
                                    let triangle = e.mem.u32(result);
                                    let edge = previous_corner(e.mem.u32(result + 4));
                                    split_at(e, second_out, triangle, edge, points + 0x10);
                                    split = true;
                                }
                                4 => {
                                    split_at(e, first_out, second_triangle, 2, points + 0x20);
                                    split = true;
                                }
                                5 => {
                                    let result =
                                        split_at(e, first_out, second_triangle, 2, points + 0x20)
                                            .addr();
                                    let triangle = e.mem.u32(result);
                                    let edge = previous_corner(e.mem.u32(result + 4));
                                    split_at(e, second_out, triangle, edge, points);
                                    split = true;
                                }
                                6 => {
                                    let result =
                                        split_at(e, first_out, second_triangle, 1, points + 0x10)
                                            .addr();
                                    let triangle = e.mem.u32(result);
                                    let edge = previous_corner(e.mem.u32(result + 4));
                                    split_at(e, second_out, triangle, edge, points + 0x20);
                                    split = true;
                                }

                                _ => report_message(
                                    e,
                                    &[
                                        ReportPiece::Text(SPLIT_PARTS_MESSAGE),
                                        ReportPiece::Int(mask),
                                    ],
                                    0xd06,
                                ),
                            }
                        }
                    }
                    index += 1;
                    if index as i32 >= e.mem.i32(pairs + 4) {
                        break;
                    }
                }
            }
            if !split {
                break;
            }
        }
        e.mem.set_u8(t + MESH_DIRTY_FLAG, 0);
        let allocator = memory_allocator(e);
        e.mem.set_u32(pairs + 4, 0);
        array_free_storage(e, allocator, pairs, 8);
    });
}

// Typed from 00e1b820
pub fn mesh_explode_parts(
    e: &mut Engine,
    this: Ptr,
    array: Ptr,
    collapse: u8,
    rebuild_hull: u8,
) -> i32 {
    let t = this.addr();
    let array = array.addr();
    let parts = {
        let parameters = args![this];
        e.inline_helper().call(0x00e1_1960, &parameters).i32()
    };
    if parts == 0 {
        return 0;
    }
    e.with_stack(0x20, |e, frame| {
        let maps = frame.addr();
        let link_map = frame.addr() + 0xc;
        let limits = frame.addr() + 0x18;
        e.mem.set_u32(maps, 0);
        e.mem.set_u32(maps + 4, 0);
        e.mem.set_u32(maps + 8, 0x8000_0000);
        local_hk_map(e, link_map);
        let allocator = memory_allocator(e);
        let old_size = e.mem.u32(array + 4);
        array_reserve_for_append(e, allocator, array, parts, 4);
        let new_size = e.mem.u32(array + 4).wrapping_add(parts as u32);
        e.mem.set_u32(array + 4, new_size);
        let triangle_count = e.mem.u32(t + 0x30);
        let slots = e.mem.u32(array).wrapping_add(old_size.wrapping_mul(4));
        let allocator = memory_allocator(e);
        e.call(
            HK_MAP_RESERVE,
            &args![link_map, allocator, triangle_count.wrapping_mul(3)],
        );
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, maps, parts, 4);
        e.mem.set_u32(maps + 4, parts as u32);
        for index in 0..parts.max(0) as u32 {
            e.mem.set_u32(slots + 4 * index, 0);
            let allocator = memory_allocator(e);
            let map = e.vcall(allocator, 4, &args![0xcu32]).u32();
            if map != 0 {
                local_hk_map(e, map);
            }
            let data = e.mem.u32(maps);
            e.mem.set_u32(data + 4 * index, map);
        }
        let mut source = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while source != 0 {
            let part = e.mem.u32(source + TRIANGLE_INDEX);
            if part != 0xffff_ffff {
                let slot = slots.wrapping_add(part.wrapping_mul(4));
                if e.mem.u32(slot) == 0 {
                    let allocator = memory_allocator(e);
                    let block = e.vcall(allocator, 4, &args![0x110u32]).u32();
                    e.mem.set_u16(block + 4, 0x110);
                    let mesh = {let parameters=args![Ptr::<()>::new(block)]; e.inline_helper().call(0x00e1_b750,&parameters).ptr::<()>()}.addr();
                    e.mem.set_u32(slot, mesh);
                    let word = e.mem.u32(t + 0x38);
                    e.mem.set_u32(mesh + 0x38, word);
                }
                let mesh = e.mem.u32(slot);
                let part_index = e.mem.u32(source + TRIANGLE_INDEX);
                let part_map = e
                    .mem
                    .u32(e.mem.u32(maps).wrapping_add(part_index.wrapping_mul(4)));
                let pool = mesh + MESH_TRIANGLE_POOL;
                let element = pool_take_element(e, pool, 0xa08, |e| {let parameters=args![Ptr::<()>::new(pool)]; e.inline_helper().call(0x00e2_3530,&parameters).u32()});
                for word in 0..15u32 {
                    let value = e.mem.u32(source + 8 + 4 * word);
                    e.mem.set_u32(element + 8 + 4 * word, value);
                }
                pool_link_front(e, pool, element);
                let delta = source.wrapping_sub(element);
                for corner in 0..3u32 {
                    let old = e.mem.u32(source + TRIANGLE_VERTEX_0 + 4 * corner);
                    let mut vertex = e
                        .call(HK_MAP_GET_WITH_DEFAULT, &args![part_map, old, 0u32])
                        .u32();
                    if vertex == 0 {
                        let owner = e.mem.u32(slots.wrapping_add(part.wrapping_mul(4)));
                        let vertex_pool = owner + MESH_VERTEX_POOL;
                        vertex = pool_take_element(e, vertex_pool, 0xa08, |e| {
                            {let parameters=args![Ptr::<()>::new(vertex_pool)]; e.inline_helper().call(0x00e2_3530,&parameters).u32()}
                        });
                        for word in 0..14u32 {
                            let value = e.mem.u32(old + 0x10 + 4 * word);
                            e.mem.set_u32(vertex + 0x10 + 4 * word, value);
                        }
                        pool_link_front(e, vertex_pool, vertex);
                        let allocator = memory_allocator(e);
                        e.call(HK_MAP_INSERT, &args![part_map, allocator, old, vertex]);
                    }
                    e.mem
                        .set_u32(element + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                    e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * corner, 0);
                }
                for edge in 0..3u32 {
                    let link = e.mem.u32(source + TRIANGLE_LINK_0 + 4 * edge);
                    let neighbour = link & 0xffff_fffc;
                    if neighbour == 0
                        || e.mem.u32(neighbour + TRIANGLE_INDEX)
                            != e.mem.u32(source + TRIANGLE_INDEX)
                    {
                        continue;
                    }
                    let old = (link & 3).wrapping_add(neighbour);
                    let mapped = e
                        .call(HK_MAP_GET_WITH_DEFAULT, &args![link_map, old, 0u32])
                        .u32();
                    let mapped_edge = mapped & 3;
                    let mapped_triangle = mapped & 0xffff_fffc;
                    let link_slot = element + TRIANGLE_LINK_0 + 4 * edge;
                    if mapped_triangle != 0 {
                        e.mem
                            .set_u32(link_slot, mapped_edge.wrapping_add(mapped_triangle));
                        e.mem.set_u32(
                            mapped_triangle + TRIANGLE_LINK_0 + 4 * mapped_edge,
                            element.wrapping_add(edge),
                        );
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fb0, crate::havok::operations::hkmap_query_m_hash_mod(e, crate::word_as(link_map), crate::word_as(old)));
                    } else {
                        let allocator = memory_allocator(e);
                        e.call(
                            HK_MAP_INSERT,
                            &args![
                                link_map,
                                allocator,
                                element.wrapping_add(edge).wrapping_add(delta),
                                element.wrapping_add(edge)
                            ],
                        );
                        e.mem.set_u32(link_slot, old);
                    }
                }
            }
            source = e.mem.u32(source + ELEMENT_NEXT);
        }
        for index in 0..parts.max(0) as u32 {
            let map = e.mem.u32(e.mem.u32(maps) + 4 * index);
            if map != 0 {
                let allocator = memory_allocator(e);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a90, crate::havok::operations::hk_map_base_u32_clear_and_deallocate(e, crate::word_as(map), crate::word_as(allocator)));
                engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
                let allocator = memory_allocator(e);
                e.vcall(allocator, 8, &args![map, 0xcu32]);
            }
            if collapse != 0 {
                let first = e.mem.u32(0x0106_ea1c);
                e.mem.set_u32(limits, x87_store32(x87_load32(first)));
                let second = e.mem.u32(0x0101_41cc);
                e.mem.set_u32(limits + 4, x87_store32(x87_load32(second)));
                let mesh = e.mem.u32(slots + 4 * index);
                typed_call!(crate::havok::FAMILY, 0x00e1_7f40, crate::havok::mesh_geometry::collapse_flat_edges(e, Ptr::new(mesh), Ptr::new(limits)); inline);
            }
            if rebuild_hull != 0 {
                let mesh = e.mem.u32(slots + 4 * index);
                {let parameters=args![Ptr::<()>::new(mesh)]; e.inline_helper().call(0x00e1_3750,&parameters).bool()};
            }
        }

        memory_allocator(e);
        memory_allocator(e);
        finish_local_hk_map(e, link_map);
        let allocator = memory_allocator(e);
        e.mem.set_u32(maps + 4, 0);
        array_free_storage(e, allocator, maps, 4);
    });
    parts
}

// Typed from 00e1bd30
pub fn mesh_cut(e: &mut Engine, this: Ptr, out: Ptr, plane: Ptr, segregate: u8) -> Ptr {
    let t = this.addr();
    let classes = {
        let parameters = args![this, plane, 0];
        e.inline_helper().call(0x00e1_1990, &parameters).u32()
    };
    if classes != 3 {
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            e.mem.set_u32(triangle + TRIANGLE_INDEX, 0);
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        e.mem.set_u32(out.addr(), 1);
        return out;
    }
    copy_vec(e, t + 0xf0, plane.addr());
    loop {
        let mut changed = false;
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let mut corner = 0u32;
            while corner < 3 {
                let a = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                let b = e
                    .mem
                    .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
                let mut neighbour_skip = false;
                for lane in 0..3u32 {
                    let a_lane = x87_load32(e.mem.u32(a + VERTEX_POSITION + 4 * lane));
                    let b_lane = x87_load32(e.mem.u32(b + VERTEX_POSITION + 4 * lane));
                    let condition = fcom_ah(b_lane, a_lane);
                    if condition & 0x41 == 0 {
                        break;
                    }
                    if !parity_even(condition & 0x05) {
                        neighbour_skip =
                            e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc != 0;
                        break;
                    }
                }
                if !neighbour_skip {
                    let first_bits = x87_store32(x87_load32(e.mem.u32(a + 0x30)));
                    let second_bits = x87_store32(x87_load32(e.mem.u32(b + 0x30)));
                    let first = x87_load32(first_bits);
                    let second = x87_load32(second_bits);
                    let product = x87_mul(second, first);
                    let condition = fcom_ah(product, e.mem.f64(CUT_PRODUCT_LIMIT));
                    if !parity_even(condition & 0x05) {
                        let ratio_bits = x87_store32(x87_div(first, x87_sub(first, second)));
                        let ratio = f32::from_bits(ratio_bits);
                        let vertex_pool = t + MESH_VERTEX_POOL;
                        let vertex = pool_take_element(e, vertex_pool, 0xa08, |e| {
                            let parameters = args![Ptr::<()>::new(vertex_pool)];
                            e.inline_helper().call(0x00e2_3530, &parameters).u32()
                        });
                        e.mem.set_u32(vertex + 0x40, 0xffff_ffff);
                        e.mem.set_u32(vertex + 0x44, 0xffff_ffff);
                        pool_link_front(e, vertex_pool, vertex);
                        let start = load4(e, a + VERTEX_POSITION);
                        let end = load4(e, b + VERTEX_POSITION);
                        let moved = add4(mul4(sub4(end, start), [ratio; 4]), start);
                        store4(e, vertex + VERTEX_POSITION, moved);
                        copy_vec(e, vertex + 0x30, ZERO_VECTOR);
                        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                        let triangle_pool = Ptr::<()>::new(t + MESH_TRIANGLE_POOL);
                        let previous = previous_corner(corner);
                        if link & 0xffff_fffc == 0 {
                            let copy = {
                                let parameters = args![triangle_pool, Ptr::<()>::new(triangle)];
                                e.inline_helper().call(0x00e2_41a0, &parameters).u32()
                            };
                            let start_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            e.mem.set_u32(copy + TRIANGLE_VERTEX_0, start_vertex);
                            e.mem.set_u32(copy + TRIANGLE_VERTEX_1, vertex);
                            let before = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                            e.mem.set_u32(copy + TRIANGLE_VERTEX_2, before);
                            e.mem
                                .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                            let across = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                            let across_edge = across & 3;
                            let across_triangle = across & 0xffff_fffc;
                            e.mem.set_u32(
                                copy + TRIANGLE_LINK_0 + 8,
                                across_triangle.wrapping_add(across_edge),
                            );
                            if across_triangle != 0 {
                                e.mem.set_u32(
                                    across_triangle + TRIANGLE_LINK_0 + 4 * across_edge,
                                    copy.wrapping_add(2),
                                );
                            }
                            e.mem.set_u32(
                                copy + TRIANGLE_LINK_0 + 4,
                                previous.wrapping_add(triangle),
                            );
                            e.mem.set_u32(
                                triangle + TRIANGLE_LINK_0 + 4 * previous,
                                copy.wrapping_add(1),
                            );
                            link_to_static_pair(e, copy, 0);
                        } else {
                            let edge = link & 3;
                            let across = link & 0xffff_fffc;
                            let first_copy = {
                                let parameters = args![triangle_pool, Ptr::<()>::new(triangle)];
                                e.inline_helper().call(0x00e2_41a0, &parameters).u32()
                            };
                            let second_copy = {
                                let parameters = args![triangle_pool, Ptr::<()>::new(across)];
                                e.inline_helper().call(0x00e2_41a0, &parameters).u32()
                            };
                            let start_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                            e.mem.set_u32(first_copy + TRIANGLE_VERTEX_0, start_vertex);
                            e.mem.set_u32(first_copy + TRIANGLE_VERTEX_1, vertex);
                            let before = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                            e.mem.set_u32(first_copy + TRIANGLE_VERTEX_2, before);
                            let across_vertex = e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * edge);
                            e.mem
                                .set_u32(second_copy + TRIANGLE_VERTEX_0, across_vertex);
                            e.mem.set_u32(second_copy + TRIANGLE_VERTEX_1, vertex);
                            let across_before = previous_corner(edge);
                            let across_apex =
                                e.mem.u32(across + TRIANGLE_VERTEX_0 + 4 * across_before);
                            e.mem.set_u32(second_copy + TRIANGLE_VERTEX_2, across_apex);
                            e.mem.set_u32(across + TRIANGLE_VERTEX_0 + 4 * edge, vertex);
                            e.mem
                                .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                            let outer = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                            let outer_edge = outer & 3;
                            let outer_triangle = outer & 0xffff_fffc;
                            e.mem.set_u32(
                                first_copy + TRIANGLE_LINK_0 + 8,
                                outer_triangle.wrapping_add(outer_edge),
                            );
                            if outer_triangle != 0 {
                                e.mem.set_u32(
                                    outer_triangle + TRIANGLE_LINK_0 + 4 * outer_edge,
                                    first_copy.wrapping_add(2),
                                );
                            }
                            e.mem.set_u32(
                                first_copy + TRIANGLE_LINK_0 + 4,
                                previous.wrapping_add(triangle),
                            );
                            e.mem.set_u32(
                                triangle + TRIANGLE_LINK_0 + 4 * previous,
                                first_copy.wrapping_add(1),
                            );
                            e.mem
                                .set_u32(first_copy + TRIANGLE_LINK_0, across.wrapping_add(edge));
                            e.mem
                                .set_u32(across + TRIANGLE_LINK_0 + 4 * edge, first_copy);
                            let around = e.mem.u32(across + TRIANGLE_LINK_0 + 4 * across_before);
                            let around_edge = around & 3;
                            let around_triangle = around & 0xffff_fffc;
                            e.mem.set_u32(
                                second_copy + TRIANGLE_LINK_0 + 8,
                                around_triangle.wrapping_add(around_edge),
                            );
                            if around_triangle != 0 {
                                e.mem.set_u32(
                                    around_triangle + TRIANGLE_LINK_0 + 4 * around_edge,
                                    second_copy.wrapping_add(2),
                                );
                            }
                            e.mem.set_u32(
                                second_copy + TRIANGLE_LINK_0 + 4,
                                across.wrapping_add(across_before),
                            );
                            e.mem.set_u32(
                                across + TRIANGLE_LINK_0 + 4 * across_before,
                                second_copy.wrapping_add(1),
                            );
                            e.mem.set_u32(
                                second_copy + TRIANGLE_LINK_0,
                                corner.wrapping_add(triangle),
                            );
                            e.mem
                                .set_u32(triangle + TRIANGLE_LINK_0 + 4 * corner, second_copy);
                        }
                        corner = corner.wrapping_sub(1);
                        changed = true;
                    }
                }
                corner = corner.wrapping_add(1);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        if !changed {
            break;
        }
    }
    e.with_stack(0x10, |e, coplanar| {
        let coplanar = coplanar.addr();
        e.mem.set_u32(coplanar, 0);
        e.mem.set_u32(coplanar + 4, 0);
        e.mem.set_u32(coplanar + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let first = x87_store32(x87_load32(
                e.mem.u32(e.mem.u32(triangle + TRIANGLE_VERTEX_0) + 0x30),
            ));
            let second = x87_store32(x87_load32(
                e.mem.u32(e.mem.u32(triangle + TRIANGLE_VERTEX_1) + 0x30),
            ));
            let third = x87_store32(x87_load32(
                e.mem.u32(e.mem.u32(triangle + TRIANGLE_VERTEX_2) + 0x30),
            ));
            let sum_bits = x87_store32(x87_add(
                x87_add(x87_load32(second), x87_m32(first)),
                x87_m32(third),
            ));
            let sum = x87_load32(sum_bits);
            let equal = fcom_ah(sum, 0.0);
            if !parity_even(equal & 0x44) {
                array_push_word(e, coplanar, triangle);
            } else {
                let below = fcom_ah(sum, 0.0) & 0x01 != 0;
                e.mem.set_u32(triangle + TRIANGLE_INDEX, u32::from(below));
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let count = e.mem.i32(coplanar + 4);
        for index in 0..count.max(0) as u32 {
            for link_offset in [0x14u32, 0x18, 0x1c] {
                let removed = e.mem.u32(e.mem.u32(coplanar) + 4 * index);
                let link = e.mem.u32(removed + link_offset);
                if link & 0xffff_fffc != 0 {
                    e.mem
                        .set_u32((link & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (link & 3), 0);
                }
                e.mem.set_u32(removed + link_offset, 0);
            }
        }
        for index in 0..count.max(0) as u32 {
            let removed = e.mem.u32(e.mem.u32(coplanar) + 4 * index);
            unlink_from_pool(e, t + MESH_TRIANGLE_POOL, removed);
            {let parameters=args![Ptr::<()>::new(t + MESH_TRIANGLE_POOL), removed]; e.inline_helper().call(0x00e2_2f90,&parameters);};
        }
        if count > 0 {
            {let parameters=args![this]; e.inline_helper().call(0x00e1_4a90,&parameters).u32()};
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_14c0, crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this)));
        }
        if segregate != 0 {
            let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                for link_offset in [0x14u32, 0x18, 0x1c] {
                    let link = e.mem.u32(triangle + link_offset);
                    if link & 0xffff_fffc != 0
                        && e.mem.u32(triangle + TRIANGLE_INDEX)
                            != e.mem.u32((link & 0xffff_fffc) + TRIANGLE_INDEX)
                    {
                        e.mem
                            .set_u32((link & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (link & 3), 0);
                        e.mem.set_u32(triangle + link_offset, 0);
                    }
                }
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            typed_call!(crate::havok::FAMILY, 0x00e1_8b70, crate::havok::mesh_geometry::mesh_segregate_vertices_based_on_part_id(e, this); inline);
        }
        e.mem.set_u32(out.addr(), 0);
        let allocator = memory_allocator(e);
        e.mem.set_u32(coplanar + 4, 0);
        array_free_storage(e, allocator, coplanar, 4);
    });
    out
}

// Typed from 00e1c940
pub fn mesh_create_offset(e: &mut Engine, this: Ptr, offset: f32, iterations: i32) -> Ptr {
    let clone = {
        let parameters = args![this];
        e.inline_helper().call(0x00e1_c5e0, &parameters).ptr::<()>()
    };
    let c = clone.addr();

    e.with_stack(0x150, |e, frame| {
        let s = frame.addr();
        let triangles = s + 0x14;
        let boxes = s + 0x20;
        let remap = s + 0x2c;
        let collector = s + 0x40;
        let points = s + 0x50;
        let bounds = s + 0xb0;
        let tree = s + 0xd0;
        let flag_word = e.mem.u32(this.addr() + 0x38);
        e.mem.set_u32(collector, PRISM_POLICY_VTABLE);
        e.mem.set_u32(collector + 4, 0);
        e.mem.set_u32(collector + 8, 0);
        e.mem.set_u32(collector + 12, flag_word);
        {
            let parameters = args![clone];
            e.inline_helper().call(0x00e1_1a60, &parameters);
        };
        {
            let parameters = args![clone];
            e.inline_helper().call(0x00e1_1e10, &parameters);
        };
        {
            let parameters = args![clone, 0, 0.0f32];
            e.inline_helper().call(0x00e1_1d80, &parameters);
        };
        let half_bits = x87_store32(x87_mul(
            x87_load32(offset.to_bits()),
            e.mem.f64(0x0101_1588),
        ));
        {
            let parameters = args![clone, 1, f32::from_bits(x87_store32(x87_load32(half_bits)))];
            e.inline_helper().call(0x00e1_1d80, &parameters);
        };
        {
            let parameters = args![clone, 2, offset];
            e.inline_helper().call(0x00e1_1d80, &parameters);
        };
        {
            let parameters = args![clone, 3, 1.0f32];
            e.inline_helper().call(0x00e1_1d80, &parameters);
        };
        e.call(TREE_CONSTRUCTOR, &args![tree]);
        if e.mem.u32(collector + 12) != 0 {
            e.mem.set_u32(triangles, 0);
            e.mem.set_u32(triangles + 4, 0);
            e.mem.set_u32(boxes, 0);
            e.mem.set_u32(boxes + 4, 0);
            e.mem.set_u32(triangles + 8, 0x8000_0000);
            e.mem.set_u32(boxes + 8, 0x8000_0000);
            let mut triangle = e.mem.u32(c + MESH_TRIANGLE_HEAD);
            while triangle != 0 {
                offset_prism_points(e, triangle, points);
                e.call(CALC_AABB, &args![points, 6u32, bounds]);
                let allocator = memory_allocator(e);
                let capacity = e.mem.u32(boxes + 8) & 0x3fff_ffff;
                if e.mem.u32(boxes + 4) == capacity {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            crate::word_as(allocator),
                            crate::word_as(boxes),
                            crate::word_as(0x20u32)
                        )
                    );
                }
                let destination = (e.mem.u32(boxes + 4) << 5).wrapping_add(e.mem.u32(boxes));
                if destination != 0 {
                    for word in 0..8u32 {
                        let value = e.mem.u32(bounds + 4 * word);
                        e.mem.set_u32(destination + 4 * word, value);
                    }
                }
                let size = e.mem.u32(boxes + 4);
                e.mem.set_u32(boxes + 4, size.wrapping_add(1));
                array_push_word(e, triangles, triangle);
                triangle = e.mem.u32(triangle + ELEMENT_NEXT);
            }
            e.mem.set_u32(remap + 8, 0x8000_0000);
            e.mem.set_u32(remap, 0);
            e.mem.set_u32(remap + 4, 0);
            let aabbs = e.mem.u32(boxes);
            let words = e.mem.u32(triangles);
            let count = e.mem.u32(boxes + 4);
            e.call(TREE_BUILD, &args![tree, aabbs, words, count, remap]);
            let allocator = memory_allocator(e);
            e.mem.set_u32(remap + 4, 0);
            array_free_storage(e, allocator, remap, 4);
            e.mem.set_u32(remap, 0);
            e.mem.set_u32(remap + 8, 0x8000_0000);
            let allocator = memory_allocator(e);
            e.mem.set_u32(triangles + 4, 0);
            array_free_storage(e, allocator, triangles, 4);
            e.mem.set_u32(triangles, 0);
            e.mem.set_u32(triangles + 8, 0x8000_0000);
            let allocator = memory_allocator(e);
            e.mem.set_u32(boxes + 4, 0);
            array_free_storage(e, allocator, boxes, 0x20);
        }
        let half = e.mem.f64(0x0101_1588);
        if iterations > 0 {
            for _ in 0..iterations {
                let mut vertex = e.mem.u32(c + MESH_VERTEX_HEAD);
                while vertex != 0 {
                    e.mem.set_u32(vertex + 0x3c, 1.0f32.to_bits());
                    let sum = x87_add(
                        x87_load32(e.mem.u32(vertex + 0x38)),
                        x87_m32(e.mem.u32(vertex + 0x30)),
                    );
                    e.mem
                        .set_u32(vertex + 0x34, x87_store32(x87_mul(sum, half)));
                    vertex = e.mem.u32(vertex + ELEMENT_NEXT);
                }
                if e.mem.u32(collector + 12) != 0 {
                    e.call(QUERY_TREE_COLLISION_POINTERS, &args![tree, tree, collector]);
                }
                let mut vertex = e.mem.u32(c + MESH_VERTEX_HEAD);
                while vertex != 0 {
                    let condition = fcom_ah(1.0, x87_m32(e.mem.u32(vertex + 0x3c)));
                    let middle = x87_load32(e.mem.u32(vertex + 0x34));
                    if !parity_even(condition & 0x44) {
                        let sum = x87_add(middle, x87_m32(e.mem.u32(vertex + 0x30)));
                        e.mem
                            .set_u32(vertex + 0x30, x87_store32(x87_mul(sum, half)));
                    } else {
                        let sum = x87_add(middle, x87_m32(e.mem.u32(vertex + 0x38)));
                        e.mem
                            .set_u32(vertex + 0x38, x87_store32(x87_mul(sum, half)));
                    }
                    vertex = e.mem.u32(vertex + ELEMENT_NEXT);
                }
            }
        }
        let mut vertex = e.mem.u32(c + MESH_VERTEX_HEAD);
        while vertex != 0 {
            let condition = fcom_ah(1.0, x87_m32(e.mem.u32(vertex + 0x3c)));
            let distance = if !parity_even(condition & 0x44) {
                e.mem.f32(vertex + 0x34)
            } else {
                e.mem.f32(vertex + 0x30)
            };
            let normal = load4(e, vertex + 0x20);
            let position = load4(e, vertex + VERTEX_POSITION);
            store4(
                e,
                vertex + VERTEX_POSITION,
                add4(mul4([distance; 4], normal), position),
            );
            vertex = e.mem.u32(vertex + ELEMENT_NEXT);
        }
        {
            let parameters = args![clone];
            e.inline_helper().call(0x00e1_1a60, &parameters);
        };
        {
            let parameters = args![clone];
            e.inline_helper().call(0x00e1_3750, &parameters).bool()
        };
        e.mem.set_u32(tree, TREE_VTABLE_AFTER);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_be30,
            crate::havok::operations::hk_aabb_tree_aabb_uint_clear(e, crate::word_as(tree))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_c010,
            crate::havok::components::hk_aabb_tree_aabb_uint_node_manager_destruct(
                e,
                crate::word_as(tree + 0x1c)
            )
        );
    });
    clone
}

// Typed from 00e1ce10
pub fn mesh_append_from_geometry(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    transform: Ptr,
    part: u32,
) {
    let t = this.addr();
    let g = geometry.addr();
    e.with_stack(0x1d0, |e, frame| {
        let s = frame.addr();
        let tree = s + 0x150;
        let vertex_map = s + 0x40;
        let buckets = s + 0x28;
        let invalid = s + 0x1c;
        let point = s + 0x50;
        let positions = s + 0x70;
        let collector = s + 0xb0;
        e.mem.set_u32(vertex_map, 0);
        e.mem.set_u32(vertex_map + 4, 0);
        e.mem.set_u32(vertex_map + 8, 0x8000_0000);
        e.call(TREE_CONSTRUCTOR, &args![tree]);
        e.mem.set_u32(buckets + 8, 0x8000_0000);
        e.mem.set_u32(buckets, 0);
        e.mem.set_u32(buckets + 4, 0);
        let vertex_count = e.mem.i32(g + 4);
        let allocator = memory_allocator(e);
        array_reserve_for_append(e, allocator, vertex_map, vertex_count, 4);
        let size = e.mem.i32(vertex_map + 4);
        if vertex_count.wrapping_sub(size) > 0 {
            let start = e
                .mem
                .u32(vertex_map)
                .wrapping_add((size as u32).wrapping_mul(4));
            for word in 0..vertex_count.wrapping_sub(size) as u32 {
                e.mem.set_u32(start + 4 * word, 0);
            }
        }
        e.mem.set_i32(vertex_map + 4, vertex_count);


        let bucket_count = e.mem.i32(buckets + 4);
        if bucket_count > 0 {
            let first = e.mem.u32(buckets);
            clear_edge_buckets(e, first, bucket_count);
        }
        e.mem.set_u32(buckets + 4, 0);
        let allocator = memory_allocator(e);
        let capacity = (e.mem.u32(buckets + 8) & 0x3fff_ffff) as i32;
        if capacity < 0x2000 {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if doubled > 0x2000 { doubled } else { 0x2000 };
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(buckets), crate::word_as(wanted), crate::word_as(0xcu32)));
        }
        let size = e.mem.i32(buckets + 4);
        if size.wrapping_sub(0x2000) > 0 {
            let first = e.mem.u32(buckets).wrapping_add(0x18000);
            clear_edge_buckets(e, first, size.wrapping_sub(0x2000));
        }
        let missing = 0x2000i32.wrapping_sub(size);
        let mut slot = e
            .mem
            .u32(buckets)
            .wrapping_add((size as u32).wrapping_mul(12));
        for _ in 0..missing.max(0) {
            if slot != 0 {
                e.mem.set_u32(slot, 0);
                e.mem.set_u32(slot + 4, 0);
                e.mem.set_u32(slot + 8, 0x8000_0000);
            }
            slot = slot.wrapping_add(12);
        }
        e.mem.set_u32(buckets + 4, 0x2000);
        for bucket in 0..0x2000u32 {
            let data = e.mem.u32(buckets);
            e.mem.set_u32(data + 12 * bucket + 4, 0);
        }

        let count = e.mem.i32(g + 4);
        for index in 0..count.max(0) as u32 {
            let position = e.mem.u32(g).wrapping_add(16 * index);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f640, crate::havok::maths::set_transformed_pos(e, crate::word_as(point), crate::word_as(transform.addr()), crate::word_as(position)));
            let tolerance_raw = e.mem.u32(t + 0x10c);
            let tolerance_bits = x87_store32(x87_load32(tolerance_raw));
            let tolerance = x87_load32(tolerance_bits);
            let squared_bits = x87_store32(x87_mul(tolerance, tolerance));
            let centre = load4(e, point);
            let spread = [f32::from_bits(tolerance_raw); 4];
            let mut low = sub4(centre, spread);
            low[3] = 0.0;
            store4(e, positions, low);
            let mut high = add4(spread, centre);
            high[3] = 0.0;
            store4(e, positions + 0x10, high);
            copy_vec(e, collector + 0x10, point);
            e.mem.set_u32(collector + 0x20, squared_bits);
            e.mem.set_u32(collector, WELDING_POLICY_VTABLE);
            e.mem.set_u32(collector + 0x24, 0);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_d570, crate::havok::operations::hk_aabb_tree_query_utils_query_aabb_uint(e, crate::word_as(tree), crate::word_as(positions), crate::word_as(collector)));
            let found = e.mem.u32(collector + 0x24);
            if found != 0 {
                let data = e.mem.u32(vertex_map);
                e.mem.set_u32(data + 4 * index, found);
            } else {
                let pool = t + MESH_VERTEX_POOL;
                let vertex = pool_take_element(e, pool, 0xa08, |e| {let parameters=args![Ptr::<()>::new(pool)]; e.inline_helper().call(0x00e2_3530,&parameters).u32()});
                e.mem.set_u32(vertex + 0x40, 0xffff_ffff);
                e.mem.set_u32(vertex + 0x44, 0xffff_ffff);
                pool_link_front(e, pool, vertex);
                copy_vec(e, vertex + VERTEX_POSITION, point);
                copy_vec(e, vertex + 0x30, ZERO_VECTOR);
                let data = e.mem.u32(vertex_map);
                e.mem.set_u32(data + 4 * index, vertex);
                engine_core::typed_call!(crate::havok::FAMILY, TREE_INSERT, crate::havok::geometry_vectors::hkaabbtree_update_offset_2(e, crate::word_as(tree), crate::word_as(positions), crate::word_as(vertex)));
            }
        }

        let triangle_count = e.mem.i32(g + 0x10);
        for index in 0..triangle_count.max(0) as u32 {
            let record = e.mem.u32(g + 0xc).wrapping_add(16 * index);
            let map = e.mem.u32(vertex_map);
            let first = e.mem.u32(map.wrapping_add(4 * e.mem.u32(record)));
            let second = e.mem.u32(map.wrapping_add(4 * e.mem.u32(record + 4)));
            let third = e.mem.u32(map.wrapping_add(4 * e.mem.u32(record + 8)));
            if first == second || second == third || third == first {
                continue;
            }
            copy_vec(e, positions, first + VERTEX_POSITION);
            copy_vec(e, positions + 0x10, second + VERTEX_POSITION);
            copy_vec(e, positions + 0x20, third + VERTEX_POSITION);
            let pool = t + MESH_TRIANGLE_POOL;
            let triangle = pool_take_element(e, pool, 0xa08, |e| {let parameters=args![Ptr::<()>::new(pool)]; e.inline_helper().call(0x00e2_3530,&parameters).u32()});
            pool_link_front(e, pool, triangle);
            e.mem.set_u32(triangle + TRIANGLE_INDEX, part);
            for link in 0..3u32 {
                e.mem.set_u32(triangle + TRIANGLE_LINK_0 + 4 * link, 0);
            }
            let tag = e.mem.u32(e.mem.u32(g + 0xc) + 16 * index + 0xc);
            e.mem.set_u32(triangle + 0x38, tag);
            e.mem.set_u32(triangle + TRIANGLE_VERTEX_0, first);
            e.mem.set_u32(triangle + TRIANGLE_VERTEX_1, second);
            e.mem.set_u32(triangle + TRIANGLE_VERTEX_2, third);
            {let parameters=args![this,
                Ptr::<()>::new(positions),
                Ptr::<()>::new(positions + 0x10),
                Ptr::<()>::new(positions + 0x20),
                Ptr::<()>::new(triangle + TRIANGLE_PLANE),
                1]; e.inline_helper().call(0x00e1_1710,&parameters).u8()};
            let mut previous = 2u32;
            for corner in 0..3u32 {
                let vertex_u = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                let vertex_w = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                let mut bucket = append_edge_bucket(e, buckets, vertex_w, vertex_u);
                let entry_count = e.mem.i32(bucket + 4);
                let entries = e.mem.u32(bucket);
                let mut entry = 0u32;
                for position in 0..entry_count.max(0) as u32 {
                    let candidate = entries.wrapping_add(20 * position);
                    let (a, b) = (e.mem.u32(candidate), e.mem.u32(candidate + 4));
                    if (vertex_w == a && vertex_u == b) || (vertex_w == b && vertex_u == a) {
                        entry = candidate;
                        break;
                    }
                }
                if entry == 0 {
                    bucket = append_edge_bucket(e, buckets, vertex_w, vertex_u);
                    let allocator = memory_allocator(e);
                    let capacity = e.mem.u32(bucket + 8) & 0x3fff_ffff;
                    if e.mem.u32(bucket + 4) == capacity {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0940, crate::havok::world::reserve_more(e, crate::word_as(allocator), crate::word_as(bucket), crate::word_as(0x14u32)));
                    }
                    let slot = e
                        .mem
                        .u32(bucket)
                        .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(20));
                    if slot != 0 {
                        for word in 0..5u32 {
                            e.mem.set_u32(slot + 4 * word, 0);
                        }
                    }
                    let size = e.mem.u32(bucket + 4);
                    let slot = e.mem.u32(bucket).wrapping_add(size.wrapping_mul(20));
                    e.mem.set_u32(bucket + 4, size.wrapping_add(1));
                    e.mem.set_u32(slot, vertex_w);
                    e.mem.set_u32(slot + 4, vertex_u);
                    for word in 2..5u32 {
                        e.mem.set_u32(slot + 4 * word, 0);
                    }
                    entry = e
                        .mem
                        .u32(bucket)
                        .wrapping_add(e.mem.u32(bucket + 4).wrapping_mul(20))
                        .wrapping_sub(20);
                }
                let users = e.mem.u32(entry + 0x10).wrapping_add(1);
                e.mem.set_u32(entry + 0x10, users);
                match users {
                    1 => {
                        e.mem.set_u32(entry + 8, triangle);
                        e.mem.set_u32(entry + 0xc, previous);
                    }
                    2 => {
                        if vertex_w == e.mem.u32(entry + 4) && vertex_u == e.mem.u32(entry) {
                            let first_triangle = e.mem.u32(entry + 8);
                            let first_edge = e.mem.u32(entry + 0xc);
                            e.mem.set_u32(
                                triangle + TRIANGLE_LINK_0 + 4 * previous,
                                first_edge.wrapping_add(first_triangle),
                            );
                            if first_triangle != 0 {
                                e.mem.set_u32(
                                    first_triangle + TRIANGLE_LINK_0 + 4 * first_edge,
                                    previous.wrapping_add(triangle),
                                );
                            }
                            let (pair_triangle, pair_edge) = static_zero_pair(e);
                            e.mem.set_u32(entry + 8, pair_triangle);
                            e.mem.set_u32(entry + 0xc, pair_edge);
                        } else {
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_1520, crate::havok::fields::hkgpmesh_write_u8_at_100_4(e, crate::word_as(this), crate::word_as(vertex_w + VERTEX_POSITION), crate::word_as(vertex_u + VERTEX_POSITION)));
                        }
                    }
                    _ => {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_1510, crate::havok::fields::hkgpmesh_write_u8_at_100_3(e, crate::word_as(this), crate::word_as(vertex_w + VERTEX_POSITION), crate::word_as(vertex_u + VERTEX_POSITION)));
                    }
                }
                previous = corner;
            }
        }

        e.mem.set_u32(invalid, 0);
        e.mem.set_u32(invalid + 4, 0);
        e.mem.set_u32(invalid + 8, 0x8000_0000);
        let mut triangle = e.mem.u32(t + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let made = engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_18e0, crate::havok::operations::hkgpmesh_query_triangle_vertex_0(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(triangle)), crate::word_as(Ptr::<()>::new(point)), crate::word_as(1u8)); words this, Ptr::<()>::new(triangle), Ptr::<()>::new(point), 1u8);
            let tolerance = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if made == 0 || !is_normalized_3(e, point, s + 0x6f, tolerance) {
                array_push_word(e, invalid, triangle);
            }
            triangle = e.mem.u32(triangle + ELEMENT_NEXT);
        }
        let removed = e.mem.i32(invalid + 4);
        if removed != 0 {
            report_message(
                e,
                &[
                    ReportPiece::Text(REMOVING_TEXT),
                    ReportPiece::Int(removed as u32),
                    ReportPiece::Text(INVALID_TRIANGLES_TEXT),
                ],
                0x695,
            );
        }
        for index in 0..removed.max(0) as u32 {
            for link_offset in [0x14u32, 0x18, 0x1c] {
                let bad = e.mem.u32(e.mem.u32(invalid) + 4 * index);
                let link = e.mem.u32(bad + link_offset);
                if link & 0xffff_fffc != 0 {
                    e.mem
                        .set_u32((link & 0xffff_fffc) + TRIANGLE_LINK_0 + 4 * (link & 3), 0);
                }
                e.mem.set_u32(bad + link_offset, 0);
            }
        }
        for index in 0..removed.max(0) as u32 {
            let bad = e.mem.u32(e.mem.u32(invalid) + 4 * index);
            unlink_from_pool(e, t + MESH_TRIANGLE_POOL, bad);
            {let parameters=args![Ptr::<()>::new(t + MESH_TRIANGLE_POOL), bad]; e.inline_helper().call(0x00e2_2f90,&parameters);};
        }
        {let parameters=args![this]; e.inline_helper().call(0x00e1_4a90,&parameters).u32()};
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_14c0, crate::havok::methods::hkgpmesh_destruct(e, crate::word_as(this)));
        let allocator = memory_allocator(e);
        e.mem.set_u32(invalid + 4, 0);
        array_free_storage(e, allocator, invalid, 4);
        e.mem.set_u32(invalid, 0);
        e.mem.set_u32(invalid + 8, 0x8000_0000);
        let saved_allocator = memory_allocator(e);
        let bucket_count = e.mem.i32(buckets + 4);
        if bucket_count > 0 {
            let first = e.mem.u32(buckets);
            clear_edge_buckets(e, first, bucket_count);
        }
        e.mem.set_u32(buckets + 4, 0);
        array_free_storage(e, saved_allocator, buckets, 12);
        e.mem.set_u32(buckets, 0);
        e.mem.set_u32(buckets + 8, 0x8000_0000);
        e.mem.set_u32(tree, TREE_VTABLE_AFTER);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_be30, crate::havok::operations::hk_aabb_tree_aabb_uint_clear(e, crate::word_as(tree)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_c010, crate::havok::components::hk_aabb_tree_aabb_uint_node_manager_destruct(e, crate::word_as(tree + 0x1c)));
        let allocator = memory_allocator(e);
        e.mem.set_u32(vertex_map + 4, 0);
        array_free_storage(e, allocator, vertex_map, 4);
    });
}

// Typed from 00e1de00
pub fn mesh_cut_and_cap(e: &mut Engine, this: Ptr, out: Ptr, plane: Ptr) -> Ptr {
    let mesh = this.addr();
    let o = out.addr();
    let p = plane.addr();
    e.with_stack(0x910, |e, frame| {
        let s = frame.addr();
        let rings = s + 0x24;
        let map_vertices = s + 0x48;
        let map_links = s + 0x54;
        let maximum = s + 0x60;
        let minimum = s + 0x70;
        let result = s + 0xe4;
        let rotation = s + 0x1f0;
        let located = s + 0x1a4;
        let edge_out = s + 0x180;
        let found_out = s + 0xb8;
        let from = s + 0x1b0;
        let to = s + 0x1c0;
        let plane_copy = s + 0xa0;
        let t = s + 0x220;
        e.mem.set_u32(rings, 0);
        e.mem.set_u32(rings + 4, 0);
        e.mem.set_u32(rings + 8, 0x8000_0000);
        let closed = {let parameters=args![this]; e.inline_helper().call(0x00e1_2920,&parameters).bool()};
        typed_call!(crate::havok::FAMILY, 0x00e1_bd30, crate::havok::mesh_geometry::mesh_cut(e, this, out, plane, 1); inline);
        'cleanup: {
            if e.mem.u32(o) != 0 {
                break 'cleanup;
            }
            if closed {
                let mut side = 0u32;
                'sides: loop {
                    free_all_rings(e, rings);
                    e.mem.set_u32(rings + 4, 0);

                    let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                    if triangle == 0 {
                        e.mem.set_u32(o, 3);
                        break 'cleanup;
                    }
                    while triangle != 0 {
                        if e.mem.u32(triangle + TRIANGLE_INDEX) == side {
                            for corner in 0..3u32 {
                                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                                if link & 0xffff_fffc != 0 {
                                    continue;
                                }

                                let first = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                                let value = x87_m32(e.mem.u32(first + 0x30));
                                if parity_even(fcom_ah(0.0, value) & 0x44) {
                                    continue;
                                }
                                let second = e
                                    .mem
                                    .u32(triangle + TRIANGLE_VERTEX_0 + 4 * next_corner(corner));
                                let value = x87_m32(e.mem.u32(second + 0x30));
                                if parity_even(fcom_ah(0.0, value) & 0x44) {
                                    continue;
                                }

                                let mut known = false;
                                let mut ring_index = 0i32;
                                while ring_index < e.mem.i32(rings + 4) {
                                    let ring = ring_at(e, rings, ring_index);
                                    let size = e.mem.i32(ring + 4);
                                    let mut entry = 0i32;
                                    while entry < size {
                                        let at = ring_entry(e, ring, entry);
                                        if e.mem.u32(at + 4).wrapping_add(e.mem.u32(at))
                                            == triangle.wrapping_add(corner)
                                        {
                                            known = true;
                                            break;
                                        }
                                        entry += 1;
                                    }
                                    ring_index += 1;
                                }
                                if known {
                                    continue;
                                }
                                let ring = {let parameters=args![triangle, corner]; e.inline_helper().call(0x00e2_48b0,&parameters).u32()};
                                if ring != 0 {
                                    array_push_word(e, rings, ring);
                                }
                            }
                        }
                        triangle = e.mem.u32(triangle);
                    }
                    if e.mem.i32(rings + 4) == 0 {
                        e.mem.set_u32(o, 3);
                        break 'cleanup;
                    }


                    let mut ring_index = 0i32;
                    let mut count = e.mem.i32(rings + 4);
                    while ring_index < count {
                        let ring = ring_at(e, rings, ring_index);
                        let size = e.mem.i32(ring + 4);
                        let mut remove = false;
                        if size == 2 {
                            let first = ring_entry(e, ring, 0);
                            let second = ring_entry(e, ring, 1);
                            let value = e.mem.u32(second).wrapping_add(e.mem.u32(second + 4));
                            let slot = e
                                .mem
                                .u32(first)
                                .wrapping_add(TRIANGLE_LINK_0)
                                .wrapping_add(e.mem.u32(first + 4).wrapping_mul(4));
                            e.mem.set_u32(slot, value);
                            let second_triangle = e.mem.u32(second);
                            if second_triangle != 0 {
                                let value = e.mem.u32(first + 4).wrapping_add(e.mem.u32(first));
                                let slot = second_triangle
                                    .wrapping_add(TRIANGLE_LINK_0)
                                    .wrapping_add(e.mem.u32(second + 4).wrapping_mul(4));
                                e.mem.set_u32(slot, value);
                            }
                            remove = true;
                        } else if size == 3 {
                            let first = e.mem.u32(ring_entry(e, ring, 0));
                            if first == e.mem.u32(ring_entry(e, ring, 1))
                                && first == e.mem.u32(ring_entry(e, ring, 2))
                            {
                                remove = true;
                            }
                        }
                        if remove {
                            free_ring(e, ring);
                            count = e.mem.i32(rings + 4).wrapping_sub(1);
                            e.mem.set_i32(rings + 4, count);
                            if count != ring_index {
                                let last = ring_at(e, rings, count);
                                let slot = e
                                    .mem
                                    .u32(rings)
                                    .wrapping_add((ring_index as u32).wrapping_mul(4));
                                e.mem.set_u32(slot, last);
                            }
                            ring_index -= 1;
                        }
                        ring_index += 1;
                    }
                    if count != 0 {

                        let bits = [e.mem.u32(p), e.mem.u32(p + 4), e.mem.u32(p + 8)];
                        let magnitude = |value: u32| x87_quiet_bits(value) & 0x7fff_ffff;
                        let abs_x = magnitude(bits[0]);
                        let abs_y = magnitude(bits[1]);
                        let abs_z = magnitude(bits[2]);
                        let start = [
                            e.mem.u32(BOX_START),
                            e.mem.u32(BOX_START + 4),
                            e.mem.u32(BOX_START + 8),
                            e.mem.u32(BOX_START + 12),
                        ];
                        for (lane, value) in start.into_iter().enumerate() {
                            e.mem.set_u32(minimum + 4 * u32::try_from(lane).unwrap(), value);
                            e.mem.set_u32(maximum + 4 * u32::try_from(lane).unwrap(), value);
                        }
                        let mut smaller = abs_x;
                        let mut axis_b = 1usize;
                        let mut other = 0usize;
                        if fcom_ah(x87_load32(abs_x), x87_load32(abs_y)) & 0x41 == 0 {
                            smaller = abs_y;
                            axis_b = 0;
                            other = 1;
                        }
                        let mut axis_c = 2usize;
                        if fcom_ah(x87_load32(smaller), x87_load32(abs_z)) & 0x41 == 0 {
                            axis_c = other;
                        }
                        let mut raw = [0u32; 4];
                        raw[axis_b] = x87_quiet_bits(bits[axis_c]);
                        raw[axis_c] = x87_quiet_bits(bits[axis_b]) ^ 0x8000_0000;
                        let raw = raw.map(f32::from_bits);
                        let squared = sum_of_three(mul4(raw, raw));
                        let scale = reciprocal_length_scale(e, squared);
                        let a = mul4([scale; 4], raw);
                        let normal = load4(e, p);
                        let normal_d2 = [normal[2], normal[0], normal[1], normal[3]];
                        let normal_c9 = [normal[1], normal[2], normal[0], normal[3]];
                        let a_d2 = [a[2], a[0], a[1], a[3]];
                        let a_c9 = [a[1], a[2], a[0], a[3]];
                        let first = sub4(mul4(normal_c9, a_d2), mul4(normal_d2, a_c9));
                        let squared = sum_of_three(mul4(first, first));
                        let scale = reciprocal_length_scale(e, squared);
                        let b = mul4([scale; 4], first);
                        let b_d2 = [b[2], b[0], b[1], b[3]];
                        let b_c9 = [b[1], b[2], b[0], b[3]];
                        let second = sub4(mul4(b_d2, a_c9), mul4(b_c9, a_d2));
                        let squared = sum_of_three(mul4(second, second));
                        let scale = reciprocal_length_scale(e, squared);
                        let c = mul4([scale; 4], second);
                        let a = if side != 0 {
                            let minus_one = e.mem.f32(0x0101_2054);
                            mul4([minus_one; 4], a)
                        } else {
                            a
                        };
                        let zero = e.mem.f32(0x0101_1d78);
                        store4(e, rotation, [a[0], b[0], c[0], zero]);
                        store4(e, rotation + 0x10, [a[1], b[1], c[1], zero]);
                        store4(e, rotation + 0x20, [a[2], b[2], c[2], zero]);

                        let mut ring_index = 0i32;
                        let mut largest = load4(e, maximum);
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut entry_index = 0i32;
                            while entry_index < e.mem.i32(ring + 4) {
                                let entry = ring_entry(e, ring, entry_index);
                                let vertex = ring_entry_vertex(e, entry);
                                engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f700, crate::havok::maths::set_rotated_dir(e, crate::word_as(entry + 0x10), crate::word_as(rotation), crate::word_as(vertex + VERTEX_POSITION)));
                                let rotated = load4(e, entry + 0x10);
                                if ring_index == 0 && entry_index == 0 {
                                    store4(e, minimum, rotated);
                                    largest = rotated;
                                } else {
                                    let lowest = min_ps(load4(e, minimum), rotated);
                                    store4(e, minimum, lowest);
                                    largest = max_ps(load4(e, maximum), rotated);
                                }
                                store4(e, maximum, largest);
                                entry_index += 1;
                            }
                            ring_index += 1;
                        }
                        let extent = sub4(largest, load4(e, minimum));
                        let limit = x87_load32(e.mem.u32(0x0104_da4c));
                        if fcom_ah(limit, x87_m32(extent[0].to_bits())) & 0x41 == 0
                            || fcom_ah(limit, x87_m32(extent[1].to_bits())) & 0x41 == 0
                        {
                            e.mem.set_u32(o, 4);
                            memory_allocator(e);
                            break 'sides;
                        }

                        let minus_one = e.mem.u32(0x0101_2054);
                        let zero = e.mem.u32(0x0101_1d78);
                        let one = e.mem.u32(0x0101_2068);
                        for (lane, value) in
                            [minus_one, minus_one, zero, zero].into_iter().enumerate()
                        {
                            e.mem.set_u32(from + 4 * u32::try_from(lane).unwrap(), value);
                        }
                        for (lane, value) in [one, one, zero, zero].into_iter().enumerate() {
                            e.mem.set_u32(to + 4 * u32::try_from(lane).unwrap(), value);
                        }
                        build_local_triangulator(e, t);
                        {let parameters=args![Ptr::<()>::new(t), Ptr::<()>::new(from), Ptr::<()>::new(to), 0.0f32, 1]; e.inline_helper().call(0x00e2_7b50,&parameters);};
                        {let parameters=args![Ptr::<()>::new(t), Ptr::<()>::new(minimum), Ptr::<()>::new(maximum), 0.0f32, 1]; e.inline_helper().call(0x00e2_7b50,&parameters);};

                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut entry_index = 0i32;
                            while entry_index < e.mem.i32(ring + 4) {
                                let entry = ring_entry(e, ring, entry_index);
                                let low = e.mem.i32(t + 0x65c);
                                let point = load4(e, entry + 0x10);
                                let (x, y) = grid_position(e, t + 0x6a0, point, low);
                                e.mem.set_u32(entry + 0x28, x as u32);
                                e.mem.set_u32(entry + 0x2c, y as u32);
                                entry_index += 1;
                            }
                            ring_index += 1;
                        }


                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let size = e.mem.i32(ring + 4);
                            if size > 0 {
                                let mut entry_index = 0i32;
                                loop {
                                    let entry = ring_entry(e, ring, entry_index);
                                    entry_index += 1;
                                    let next = ring_entry(e, ring, entry_index.wrapping_rem(size));
                                    if e.mem.u32(entry + 0x28) == e.mem.u32(next + 0x28)
                                        && e.mem.u32(entry + 0x2c) == e.mem.u32(next + 0x2c)
                                    {
                                        let first = e.mem.u32(entry);
                                        let second = e.mem.u32(entry + 4);
                                        {let parameters=args![this, first, second, 0]; e.inline_helper().call(0x00e1_5ab0,&parameters);};
                                        destroy_local_triangulator(e, t);
                                        memory_allocator(e);
                                        continue 'sides;
                                    }
                                    if entry_index >= size {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }

                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring_a = ring_at(e, rings, ring_index);
                            if e.mem.i32(ring_a + 4) > 0 {
                                let mut index_a = 0i32;
                                loop {
                                    let entry_a = ring_entry(e, ring_a, index_a);
                                    let mut other_index = 0i32;
                                    if e.mem.i32(rings + 4) > 0 {
                                        loop {
                                            let ring_b = ring_at(e, rings, other_index);
                                            if e.mem.i32(ring_b + 4) > 0 {
                                                let mut index_b = 0i32;
                                                loop {
                                                    let entry_b = ring_entry(e, ring_b, index_b);
                                                    if entry_a != entry_b
                                                        && e.mem.u32(entry_a + 0x28)
                                                            == e.mem.u32(entry_b + 0x28)
                                                        && e.mem.u32(entry_a + 0x2c)
                                                            == e.mem.u32(entry_b + 0x2c)
                                                    {
                                                        let vertex_b =
                                                            ring_entry_vertex(e, entry_b);
                                                        let vertex_a =
                                                            ring_entry_vertex(e, entry_a);
                                                        if vertex_a != vertex_b {
                                                            {let parameters=args![this, vertex_a, vertex_b]; e.inline_helper().call(0x00e1_2bc0,&parameters);};
                                                        }
                                                    }
                                                    index_b += 1;
                                                    if index_b >= e.mem.i32(ring_b + 4) {
                                                        break;
                                                    }
                                                }
                                            }
                                            other_index += 1;
                                            if other_index >= e.mem.i32(rings + 4) {
                                                break;
                                            }
                                        }
                                    }
                                    index_a += 1;
                                    if index_a >= e.mem.i32(ring_a + 4) {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }


                        local_hk_map(e, map_vertices);
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            if e.mem.i32(ring + 4) > 0 {
                                let mut entry_index = 0i32;
                                loop {
                                    let entry = ring_entry(e, ring, entry_index);
                                    let x = e.mem.i32(entry + 0x28);
                                    let y = e.mem.i32(entry + 0x2c);
                                    {let parameters=args![Ptr::<()>::new(t), Ptr::<()>::new(located), x, y]; e.inline_helper().call(0x00e2_4200,&parameters).ptr::<()>()};
                                    typed_call!(crate::havok::FAMILY, 0x00e2_7ea0, crate::havok::mesh_geometry::triangulator_insert_point(e,
                                        Ptr::new(t),
                                        Ptr::new(result),
                                        x as u32,
                                        y as u32,
                                        1,
                                        Ptr::new(located),
                                        0); inline);
                                    let status = e.mem.i32(result);
                                    if !(0..=1).contains(&status) {
                                        e.mem.set_u32(o, 5);
                                        finish_local_hk_map(e, map_vertices);
                                        destroy_local_triangulator(e, t);
                                        memory_allocator(e);
                                        break 'sides;
                                    }
                                    let value = e.mem.u32(entry + 4).wrapping_add(e.mem.u32(entry));
                                    let inserted = e.mem.u32(result + 4);
                                    let corner = e.mem.u32(result + 8);
                                    let vertex = e.mem.u32(
                                        inserted
                                            .wrapping_add(TRIANGLE_VERTEX_0)
                                            .wrapping_add(corner.wrapping_mul(4)),
                                    );
                                    let allocator = memory_allocator(e);
                                    e.call(
                                        HK_MAP_INSERT,
                                        &args![map_vertices, allocator, vertex, value],
                                    );
                                    entry_index += 1;
                                    if entry_index >= e.mem.i32(ring + 4) {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }

                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut entry_index = 0i32;
                            loop {
                                let size = e.mem.i32(ring + 4);
                                if entry_index >= size {
                                    break;
                                }
                                let entry = ring_entry(e, ring, entry_index);
                                entry_index += 1;
                                let next = ring_entry(e, ring, entry_index.wrapping_rem(size));
                                let x1 = e.mem.i32(entry + 0x28);
                                let y1 = e.mem.i32(entry + 0x2c);
                                let x2 = e.mem.i32(next + 0x28);
                                let y2 = e.mem.i32(next + 0x2c);
                                typed_call!(crate::havok::FAMILY, 0x00e2_6010, crate::havok::mesh_geometry::triangulator_insert_edge(e,
                                    Ptr::new(t),
                                    Ptr::new(edge_out),
                                    x1,
                                    y1,
                                    x2,
                                    y2,
                                    1,
                                    0); inline);
                                if e.mem.u32(edge_out) != 0 {
                                    e.mem.set_u32(o, 6);
                                    finish_local_hk_map(e, map_vertices);
                                    destroy_local_triangulator(e, t);
                                    memory_allocator(e);
                                    break 'sides;
                                }
                            }
                            ring_index += 1;
                        }
                        {let parameters=args![Ptr::<()>::new(t)]; e.inline_helper().call(0x00e2_4b70,&parameters).i32()};


                        local_hk_map(e, map_links);
                        let mut ring_index = 0i32;
                        while ring_index < e.mem.i32(rings + 4) {
                            let ring = ring_at(e, rings, ring_index);
                            let mut size = e.mem.i32(ring + 4);
                            let mut entry_index = 0i32;
                            if size > 0 {
                                loop {
                                    let entry = ring_entry(e, ring, entry_index);
                                    let entry_triangle = e.mem.u32(entry);
                                    let entry_edge = e.mem.u32(entry + 4);
                                    let next_index = entry_index + 1;
                                    let next = ring_entry(e, ring, next_index.wrapping_rem(size));
                                    let x1 = e.mem.i32(entry + 0x28);
                                    let y1 = e.mem.i32(entry + 0x2c);
                                    let x2 = e.mem.i32(next + 0x28);
                                    let y2 = e.mem.i32(next + 0x2c);
                                    {let parameters=args![Ptr::<()>::new(t),
                                        Ptr::<()>::new(found_out),
                                        x1,
                                        y1,
                                        x2,
                                        y2]; e.inline_helper().call(0x00e2_4aa0,&parameters).ptr::<()>()};
                                    let allocator = memory_allocator(e);
                                    let key =
                                        e.mem.u32(found_out + 4).wrapping_add(e.mem.u32(found_out));
                                    let value = entry_edge.wrapping_add(entry_triangle);
                                    e.call(HK_MAP_INSERT, &args![map_links, allocator, key, value]);
                                    size = e.mem.i32(ring + 4);
                                    entry_index = next_index;
                                    if entry_index >= size {
                                        break;
                                    }
                                }
                            }
                            ring_index += 1;
                        }

                        for word in 0..4u32 {
                            let value = e.mem.u32(p + 4 * word);
                            e.mem.set_u32(plane_copy + 4 * word, value);
                        }
                        if side == 0 {
                            let minus_one = e.mem.f32(0x0101_2054);
                            let negated = mul4([minus_one; 4], load4(e, plane_copy));
                            store4(e, plane_copy, negated);
                        }

                        let mut local = e.mem.u32(t + 0x34);
                        while local != 0 {
                            if e.mem.u8(local + 0x20) & 0x10 != 0 {
                                let pool = mesh + MESH_TRIANGLE_POOL;
                                let element = pool_take_element(e, pool, 0xa08, |e| {
                                    {let parameters=args![Ptr::<()>::new(pool)]; e.inline_helper().call(0x00e2_3530,&parameters).u32()}
                                });


                                pool_link_front(e, pool, element);
                                let mut corners = [0u32; 3];
                                for (corner, found) in corners.iter_mut().enumerate() {
                                    let key =
                                        e.mem.u32(local + TRIANGLE_VERTEX_0 + 4 * u32::try_from(corner).unwrap());
                                    *found = e
                                        .call(
                                            HK_MAP_GET_WITH_DEFAULT,
                                            &args![map_vertices, key, 0u32],
                                        )
                                        .u32();
                                }
                                for (corner, found) in corners.into_iter().enumerate() {
                                    let vertex = e.mem.u32(
                                        (found & 0xffff_fffc)
                                            .wrapping_add(TRIANGLE_VERTEX_0)
                                            .wrapping_add((found & 3).wrapping_mul(4)),
                                    );
                                    e.mem.set_u32(
                                        element + TRIANGLE_VERTEX_0 + 4 * u32::try_from(corner).unwrap(),
                                        vertex,
                                    );
                                }
                                e.mem.set_u32(element + TRIANGLE_INDEX, side);
                                copy_vec(e, element + TRIANGLE_PLANE, plane_copy);
                                let delta = local.wrapping_sub(element);
                                for k in 0..3u32 {
                                    let link = e.mem.u32(local + TRIANGLE_LINK_0 + 4 * k);
                                    let key = (link & 3).wrapping_add(link & 0xffff_fffc);
                                    let found = e
                                        .call(HK_MAP_GET_WITH_DEFAULT, &args![map_links, key, 0u32])
                                        .u32();
                                    let found_edge = found & 3;
                                    let found_triangle = found & 0xffff_fffc;
                                    let slot = element + TRIANGLE_LINK_0 + 4 * k;
                                    if found_triangle == 0 {
                                        let allocator = memory_allocator(e);
                                        let value = element.wrapping_add(k);
                                        e.call(
                                            HK_MAP_INSERT,
                                            &args![
                                                map_links,
                                                allocator,
                                                value.wrapping_add(delta),
                                                value
                                            ],
                                        );
                                        e.mem.set_u32(slot, 0);
                                    } else {
                                        e.mem
                                            .set_u32(slot, found_edge.wrapping_add(found_triangle));
                                        e.mem.set_u32(
                                            found_triangle + TRIANGLE_LINK_0 + 4 * found_edge,
                                            element.wrapping_add(k),
                                        );
                                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1fb0, crate::havok::operations::hkmap_query_m_hash_mod(e, crate::word_as(map_links), crate::word_as(key)));
                                    }
                                }
                            }
                            local = e.mem.u32(local);
                        }
                        finish_local_hk_map(e, map_links);
                        finish_local_hk_map(e, map_vertices);
                        destroy_local_triangulator(e, t);
                        memory_allocator(e);
                    }
                    side += 1;
                    if side >= 2 {
                        break;
                    }
                }
            }

            if e.mem.u32(o) == 0 {
                let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                while triangle != 0 {
                    for corner in 0..3u32 {
                        let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                        let neighbour = link & 0xffff_fffc;
                        if neighbour != 0 {
                            let own = e
                                .mem
                                .u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous_corner(corner));
                            let other = e
                                .mem
                                .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * previous_corner(link & 3));
                            if own == other {
                                e.mem.set_u32(o, 7);
                                break 'cleanup;
                            }
                        }
                    }
                    triangle = e.mem.u32(triangle);
                }
                if closed && !{let parameters=args![this]; e.inline_helper().call(0x00e1_2920,&parameters).bool()} {
                    e.mem.set_u32(o, 9);
                }
            }
        }
        free_all_rings(e, rings);
        e.mem.set_u32(rings + 4, 0);
        {let parameters=args![this]; e.inline_helper().call(0x00e1_4a90,&parameters).u32()};
        let allocator = memory_allocator(e);
        e.mem.set_u32(rings + 4, 0);
        array_free_storage(e, allocator, rings, 4);
    });
    out
}

// Typed from 00e1f4e0
pub fn mesh_fill_holes(e: &mut Engine, this: Ptr, config: Ptr) {
    let mesh = this.addr();
    let cfg = config.addr();
    e.with_stack(0xb40, |e, frame| {
        let s = frame.addr();
        let triangles_before = e.mem.u32(mesh + 0x30);
        let vertices_before = e.mem.u32(mesh + 0x18);
        let directions = s + 0xa8;
        let plane = s + FILL_PLANE;
        let point = s + 0x80;
        let vertices = s + FILL_VERTEX_LIST;
        let points = s + FILL_POINTS;
        let hull = s + 0x17c;
        let build_config = s + 0x1a0;
        let strided = s + 0x148;
        let scratch = s + 0x8e0;
        e.mem.set_u32(s + FILL_RING_COUNT, 0);
        e.mem.set_u32(s + FILL_EAR_COUNT, 0);
        e.mem.set_u32(directions, 0);
        e.mem.set_u32(directions + 4, 0);
        e.mem.set_u32(directions + 8, 0x8000_0000);
        store4(e, plane, [0.0; 4]);
        for y in 0..8i32 {
            copy_vec(e, point, plane);
            let seventh = e.mem.f64(0x0101_5a40);
            let height = x87_store32(x87_div(f64::from(y), seventh));
            e.mem.set_u32(point + 4, height);
            for x in 0..8i32 {
                let width = x87_store32(x87_div(f64::from(x), e.mem.f64(0x0101_5a40)));
                e.mem.set_u32(point, width);
                let allocator = memory_allocator(e);
                let capacity = e.mem.u32(directions + 8) & 0x3fff_ffff;
                if e.mem.u32(directions + 4) == capacity {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0940, crate::havok::world::reserve_more(e, crate::word_as(allocator), crate::word_as(directions), crate::word_as(0x10u32)));
                }
                let count = e.mem.u32(directions + 4);
                let slot = (count << 4).wrapping_add(e.mem.u32(directions));
                e.mem.set_u32(directions + 4, count.wrapping_add(1));
                e.call(SQUARE_TO_DIRECTION, &args![point, slot]);
            }
        }
        if e.mem.u32(cfg + 4) != 0 {
            e.mem.set_u32(vertices, 0);
            e.mem.set_u32(vertices + 4, 0);
            e.mem.set_u32(vertices + 8, 0x8000_0000);
            'restart: loop {
                let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                while triangle != 0 {
                    for corner in 0..3u32 {
                        if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc != 0 {
                            continue;
                        }
                        let ring = {let parameters=args![triangle, corner]; e.inline_helper().call(0x00e2_48b0,&parameters).u32()};
                        if ring == 0 || e.mem.i32(ring + 4) < 3 {
                            continue;
                        }

                        e.mem.set_u32(vertices + 4, 0);
                        for entry_index in 0..e.mem.i32(ring + 4).max(0) as u32 {
                            let entry =
                                e.mem.u32(ring).wrapping_add(entry_index.wrapping_mul(0x40));
                            let entry_triangle = e.mem.u32(entry);
                            let entry_edge = e.mem.u32(entry + 4);
                            let vertex = e.mem.u32(
                                entry_triangle
                                    .wrapping_add(TRIANGLE_VERTEX_0)
                                    .wrapping_add(entry_edge.wrapping_mul(4)),
                            );
                            array_push_word(e, vertices, vertex);
                        }
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_6ca0, crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(hull)));
                        let count = e.mem.i32(vertices + 4);
                        e.mem.set_u32(points, 0);
                        e.mem.set_u32(points + 4, 0);
                        e.mem.set_u32(points + 8, 0x8000_0000);
                        let allocator = memory_allocator(e);
                        array_reserve_for_append(e, allocator, points, count, 0x10);
                        e.mem.set_i32(points + 4, count);
                        for index in 0..count.max(0) as u32 {
                            let vertex = e.mem.u32(e.mem.u32(vertices) + 4 * index);
                            let target = e.mem.u32(points).wrapping_add(16 * index);
                            copy_vec(e, target, vertex + VERTEX_POSITION);
                        }
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4d40, crate::havok::components::hkgp_convex_hull_build_config_build_config(e, crate::word_as(build_config)));
                        let data = e.mem.u32(points);
                        let size = e.mem.u32(points + 4);
                        e.mem.set_u32(strided, data);
                        e.mem.set_u32(strided + 4, size);
                        e.mem.set_u32(strided + 8, 0x10);
                        e.mem.set_u8(build_config, 1);
                        engine_core::typed_call!(crate::havok::FAMILY, INERTIA_HULL_BUILD, crate::havok::convex_hulls::build_from_strided_points(e, crate::word_as(hull), crate::word_as(strided), crate::word_as(build_config)));
                        let dimensions = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4e10, crate::havok::methods::hkgp_convex_hull_get_dimensions(e, crate::word_as(hull)));
                        let mut filled = false;
                        if dimensions >= 2 {
                            engine_core::typed_call!(crate::havok::FAMILY, HULL_BEST_PLANE, crate::havok::convex_hulls::get_best_projection_plane(e, crate::word_as(hull), crate::word_as(plane)));
                            let mut iteration = 0i32;
                            while iteration < e.mem.i32(directions + 4).wrapping_add(1) {
                                filled = fill_ring_attempt(e, this, s, ring, triangle);
                                if !filled {
                                    let source = e
                                        .mem
                                        .u32(directions)
                                        .wrapping_add((iteration as u32).wrapping_shl(4))
                                        .wrapping_sub(0x10);
                                    copy_vec(e, plane, source);
                                }
                                iteration += 1;
                                if filled {
                                    break;
                                }
                            }
                        }
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00e2_3af0, crate::havok::components::hkgpmesh_destruct(e, crate::word_as(Ptr::<()>::new(ring)), crate::word_as(1u8)); words Ptr::<()>::new(ring), 1u8);
                        release_fill_points(e, s);
                        if filled {
                            continue 'restart;
                        }
                    }
                    triangle = e.mem.u32(triangle);
                }
                break;
            }
            let allocator = memory_allocator(e);
            e.mem.set_u32(vertices + 4, 0);
            array_free_storage(e, allocator, vertices, 4);
        }
        if e.mem.u32(cfg + 8) != 0 {
            let mut strict = true;
            'search: loop {
                let (first_triangle, first_edge) = static_zero_pair(e);
                let (second_triangle, second_edge) = static_zero_pair(e);
                let mut best = (first_triangle, first_edge, second_triangle, second_edge);
                let mut best_angle = x87_quiet_bits(e.mem.u32(0x0104_da48));
                let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
                while triangle != 0 {
                    for corner in 0..3u32 {
                        if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner) & 0xffff_fffc != 0 {
                            continue;
                        }
                        let next = next_corner(corner);
                        if e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next) & 0xffff_fffc == 0 {
                            continue;
                        }

                        let mut current = triangle;
                        let mut index = next;
                        let (other, other_edge) = loop {
                            let link = e.mem.u32(current + TRIANGLE_LINK_0 + 4 * index);
                            let across = link & 0xffff_fffc;
                            index = next_corner(link & 3);
                            current = across;
                            if e.mem.u32(across + TRIANGLE_LINK_0 + 4 * index) & 0xffff_fffc == 0 {
                                break (across, index);
                            }
                        };
                        if other == triangle {
                            continue;
                        }
                        let end_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
                        let start_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                        let far_vertex = e.mem.u32(
                            other
                                .wrapping_add(TRIANGLE_VERTEX_0)
                                .wrapping_add(next_corner(other_edge).wrapping_mul(4)),
                        );
                        let origin = load4(e, end_vertex + VERTEX_POSITION);
                        let u = sub4(load4(e, start_vertex + VERTEX_POSITION), origin);
                        let w = sub4(load4(e, far_vertex + VERTEX_POSITION), origin);
                        let normal = sub4(
                            mul4(shuffle_d2(w), shuffle_c9(u)),
                            mul4(shuffle_c9(w), shuffle_d2(u)),
                        );
                        if strict {
                            let first_facing = sum_of_three(mul4(
                                load4(e, triangle + TRIANGLE_PLANE),
                                normal,
                            ));
                            if parity_even(fcom_ah(0.0, x87_m32(first_facing.to_bits())) & 0x05) {
                                continue;
                            }
                            let second_facing =
                                sum_of_three(mul4(load4(e, other + TRIANGLE_PLANE), normal));
                            if parity_even(fcom_ah(0.0, x87_m32(second_facing.to_bits())) & 0x05) {
                                continue;
                            }
                        }
                        let squared_u = sum_of_three(mul4(u, u));
                        if !parity_even(fcom_ah(x87_load32(squared_u.to_bits()), 0.0) & 0x44) {
                            continue;
                        }
                        let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e, x87_load32(squared_u.to_bits()))))
                            .st0;
                        let inverse_u = x87_store32(x87_div(1.0, x87_load32(x87_store32(root))));
                        let unit_u = mul4([f32::from_bits(inverse_u); 4], u);
                        let squared_w = sum_of_three(mul4(w, w));
                        if !parity_even(fcom_ah(x87_load32(squared_w.to_bits()), 0.0) & 0x44) {
                            continue;
                        }
                        let root = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e, x87_load32(squared_w.to_bits()))))
                            .st0;
                        let inverse_w = x87_store32(x87_div(1.0, x87_load32(x87_store32(root))));
                        let unit_w = mul4([f32::from_bits(inverse_w); 4], w);
                        let cosine = sum_of_three(mul4(unit_w, unit_u));
                        let angle = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_4a70, crate::havok::maths::acos(e, crate::word_as(x87_quiet_bits(cosine.to_bits())))))
                            .st0;
                        let angle_bits = x87_store32(angle);
                        if fcom_ah(x87_load32(best_angle), x87_load32(angle_bits)) & 0x41 == 0 {
                            best_angle = angle_bits;
                            best = (triangle, corner, other, other_edge);
                        }
                    }
                    triangle = e.mem.u32(triangle);
                }
                let (first, first_edge, second, second_edge) = best;
                if first == 0 {
                    if !strict {
                        break 'search;
                    }
                    strict = false;
                    continue 'search;
                }

                let first_start = e.mem.u32(first + TRIANGLE_VERTEX_0 + 4 * first_edge);
                let first_end = e
                    .mem
                    .u32(first + TRIANGLE_VERTEX_0 + 4 * next_corner(first_edge));
                let second_far = e.mem.u32(
                    second
                        .wrapping_add(TRIANGLE_VERTEX_0)
                        .wrapping_add(next_corner(second_edge).wrapping_mul(4)),
                );
                let element =
                    {let parameters=args![Ptr::<()>::new(mesh + MESH_TRIANGLE_POOL), Ptr::<()>::new(scratch)]; e.inline_helper().call(0x00e2_41a0,&parameters).u32()};


                let part = e.mem.u32(first + 0x30);
                e.mem.set_u32(element + 0x30, part);
                for link in 0..3u32 {
                    e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * link, 0);
                }
                let tag = e.mem.u32(first + 0x38);
                e.mem.set_u32(element + 0x38, tag);
                e.mem.set_u32(element + TRIANGLE_VERTEX_0, first_end);
                e.mem.set_u32(element + TRIANGLE_VERTEX_1, first_start);
                e.mem.set_u32(element + TRIANGLE_VERTEX_2, second_far);
                {let parameters=args![this,
                    Ptr::<()>::new(first_end + VERTEX_POSITION),
                    Ptr::<()>::new(first_start + VERTEX_POSITION),
                    Ptr::<()>::new(second_far + VERTEX_POSITION),
                    Ptr::<()>::new(element + TRIANGLE_PLANE),
                    1]; e.inline_helper().call(0x00e1_1710,&parameters).u8()};
                e.mem
                    .set_u32(first + TRIANGLE_LINK_0 + 4 * first_edge, element);
                e.mem
                    .set_u32(element + TRIANGLE_LINK_0, first_edge.wrapping_add(first));
                e.mem.set_u32(
                    element + TRIANGLE_LINK_0 + 8,
                    second_edge.wrapping_add(second),
                );
                if second != 0 {
                    e.mem.set_u32(
                        second + TRIANGLE_LINK_0 + 4 * second_edge,
                        element.wrapping_add(2),
                    );
                }
                let ears = e.mem.u32(s + FILL_EAR_COUNT);
                e.mem.set_u32(s + FILL_EAR_COUNT, ears.wrapping_add(1));
                strict = true;
            }
        }
        e.mem.set_u8(mesh + MESH_DIRTY_FLAG, 0);
        let created_triangles = e.mem.u32(mesh + 0x30).wrapping_sub(triangles_before);
        let created_vertices = e.mem.u32(mesh + 0x18).wrapping_sub(vertices_before);
        report_message(e, &[ReportPiece::Text(0x010e_b128)], 0xc62);
        report_message(
            e,
            &[
                ReportPiece::Text(0x010e_b100),
                ReportPiece::Int(created_triangles),
                ReportPiece::Text(0x010e_b10c),
                ReportPiece::Int(created_vertices),
                ReportPiece::Text(0x010e_b11c),
            ],
            0xc63,
        );
        let rings = e.mem.u32(s + FILL_RING_COUNT);
        let ears = e.mem.u32(s + FILL_EAR_COUNT);
        report_message(
            e,
            &[
                ReportPiece::Text(0x010e_b0ec),
                ReportPiece::Int(rings),
                ReportPiece::Text(0x010e_b0f8),
                ReportPiece::Int(ears),
            ],
            0xc64,
        );
        let allocator = memory_allocator(e);
        e.mem.set_u32(directions + 4, 0);
        array_free_storage(e, allocator, directions, 16);
    });
}

// Typed from 00e21100
pub fn mesh_retriangulate_from_planes(e: &mut Engine, this: Ptr) {
    let mesh = this.addr();
    let count = e.mem.i32(mesh + 0xd0);
    if count == 0 {
        return;
    }
    e.with_stack(0x870, |e, frame| {
        let s = frame.addr();


        let a = s + 0x1c;
        let c = s + 0x28;
        let b = s + 0x34;
        let list = s + 0x58;
        let result = s + 0x94;
        let points = s + 0xa0;
        let located = s + 0x144;
        let to = s + 0x150;
        let from = s + 0x160;
        let edge_out = s + 0x174;
        let t = s + 0x180;
        e.mem.set_u32(a, 0);
        e.mem.set_u32(a + 4, 0);
        e.mem.set_u32(a + 8, 0x8000_0000);
        e.mem.set_u32(b, 0);
        e.mem.set_u32(b + 4, 0);
        e.mem.set_u32(b + 8, 0x8000_0000);
        set_array_of_arrays_size(e, a, count);
        let count_again = e.mem.i32(mesh + 0xd0);
        set_word_array_size(e, b, count_again, 0xffff_ffff);
        let mut triangle = e.mem.u32(mesh + MESH_TRIANGLE_HEAD);
        while triangle != 0 {
            let part = e.mem.i32(triangle + TRIANGLE_PART);
            if part >= 0 {
                let label = e.mem.u32(triangle + 0x38);
                let labels = e.mem.u32(b);
                e.mem
                    .set_u32(labels.wrapping_add((part as u32).wrapping_mul(4)), label);
                for corner in 0..3u32 {
                    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                    if link & 0xffff_fffc == 0
                        || e.mem.i32((link & 0xffff_fffc) + TRIANGLE_PART) != part
                    {
                        let part_pairs = e.mem.u32(a).wrapping_add((part as u32).wrapping_mul(12));
                        array_push_pair(e, part_pairs, triangle, corner);
                    }
                }
            }
            triangle = e.mem.u32(triangle);
        }
        let mut part = 0i32;
        if e.mem.i32(a + 4) > 0 {



            let minus_one = e.mem.u32(0x0101_2054);
            let zero = e.mem.u32(0x0101_1d78);
            let one = e.mem.u32(0x0101_2068);
            e.mem.set_u32(s + 0xa8, 0x10);
            for (lane, value) in [minus_one, minus_one, zero, zero].into_iter().enumerate() {
                e.mem.set_u32(from + 4 * u32::try_from(lane).unwrap(), value);
            }
            for (lane, value) in [one, one, zero, zero].into_iter().enumerate() {
                e.mem.set_u32(to + 4 * u32::try_from(lane).unwrap(), value);
            }
            loop {
                let part_pairs = e.mem.u32(a).wrapping_add((part as u32).wrapping_mul(12));

                e.mem.set_u32(c, 0);
                e.mem.set_u32(c + 4, 0);
                e.mem.set_u32(c + 8, 0x8000_0000);
                let pair_count = e.mem.i32(part_pairs + 4);
                let allocator = memory_allocator(e);
                array_reserve_for_append(e, allocator, c, pair_count, 0x10);
                e.mem.set_i32(c + 4, pair_count);
                let mut index = 0i32;
                while index < e.mem.i32(part_pairs + 4) {
                    let pair = e
                        .mem
                        .u32(part_pairs)
                        .wrapping_add((index as u32).wrapping_mul(8));
                    let pair_triangle = e.mem.u32(pair);
                    let pair_corner = e.mem.u32(pair + 4);
                    let vertex = e.mem.u32(
                        pair_triangle
                            .wrapping_add(TRIANGLE_VERTEX_0)
                            .wrapping_add(pair_corner.wrapping_mul(4)),
                    );
                    let target = e.mem.u32(c).wrapping_add((index as u32).wrapping_mul(16));
                    copy_vec(e, target, vertex + VERTEX_POSITION);
                    index += 1;
                }
                build_local_triangulator(e, t);
                {let parameters=args![Ptr::<()>::new(t), Ptr::<()>::new(from), Ptr::<()>::new(to), 0.0f32, 1]; e.inline_helper().call(0x00e2_7b50,&parameters);};
                let vector_data = e.mem.u32(c);
                let vector_count = e.mem.u32(c + 4);
                e.mem.set_u32(points, vector_data);
                e.mem.set_u32(points + 4, vector_count);
                let plane_offset = (part as u32).wrapping_mul(16);
                let planes = e.mem.u32(mesh + 0xcc);
                {let parameters=args![Ptr::<()>::new(t),
                    Ptr::<()>::new(points),
                    planes.wrapping_add(plane_offset),
                    1,
                    1]; e.inline_helper().call(0x00e2_7c90,&parameters);};

                let mut index = 0i32;
                if e.mem.i32(c + 4) > 0 {
                    loop {
                        let point = load4(
                            e,
                            e.mem.u32(c).wrapping_add((index as u32).wrapping_mul(16)),
                        );
                        let low = e.mem.i32(t + 0x65c);
                        let (x, y) = grid_position(e, t + 0x6a0, point, low);
                        {let parameters=args![Ptr::<()>::new(t), Ptr::<()>::new(located), x, y]; e.inline_helper().call(0x00e2_4200,&parameters).ptr::<()>()};
                        typed_call!(crate::havok::FAMILY, 0x00e2_7ea0, crate::havok::mesh_geometry::triangulator_insert_point(e,
                            Ptr::new(t),
                            Ptr::new(result),
                            x as u32,
                            y as u32,
                            1,
                            Ptr::new(located),
                            0); inline);
                        if e.mem.u32(result) == 0 {
                            let inserted = e.mem.u32(result + 4);
                            let corner = e.mem.u32(result + 8);
                            let vertex = e.mem.u32(
                                inserted
                                    .wrapping_add(TRIANGLE_VERTEX_0)
                                    .wrapping_add(corner.wrapping_mul(4)),
                            );
                            let word = e.mem.u32(vertex + 0x10);
                            e.mem.set_u32(
                                vertex + 0x10,
                                (word & 1) | (index as u32).wrapping_mul(2),
                            );
                        }
                        index += 1;
                        if index >= e.mem.i32(c + 4) {
                            break;
                        }
                    }
                }

                let mut k = 0i32;
                if e.mem.i32(part_pairs + 4) > 0 {
                    loop {
                        let pair = e
                            .mem
                            .u32(part_pairs)
                            .wrapping_add((k as u32).wrapping_mul(8));
                        let pair_triangle = e.mem.u32(pair);
                        let pair_corner = e.mem.u32(pair + 4);
                        let low = e.mem.i32(t + 0x65c);
                        let start = e.mem.u32(
                            pair_triangle
                                .wrapping_add(TRIANGLE_VERTEX_0)
                                .wrapping_add(pair_corner.wrapping_mul(4)),
                        );
                        let start_point = load4(e, start + VERTEX_POSITION);
                        let (x1, y1) = grid_position(e, t + 0x6a0, start_point, low);
                        let next = next_corner(pair_corner);
                        let end = e.mem.u32(
                            pair_triangle
                                .wrapping_add(TRIANGLE_VERTEX_0)
                                .wrapping_add(next.wrapping_mul(4)),
                        );
                        let end_point = load4(e, end + VERTEX_POSITION);
                        let (x2, y2) = grid_position(e, t + 0x6a0, end_point, low);
                        e.mem.set_u32(list, list + 0xc);
                        e.mem.set_u32(list + 4, 0);
                        e.mem.set_u32(list + 8, 0x8000_0004);
                        array_push_word(e, list, pair);
                        typed_call!(crate::havok::FAMILY, 0x00e2_6010, crate::havok::mesh_geometry::triangulator_insert_edge(e,
                            Ptr::new(t),
                            Ptr::new(edge_out),
                            x1,
                            y1,
                            x2,
                            y2,
                            1,
                            list); inline);
                        let allocator = memory_allocator(e);
                        e.mem.set_u32(list + 4, 0);
                        array_free_storage(e, allocator, list, 4);
                        k += 1;
                        if k >= e.mem.i32(part_pairs + 4) {
                            break;
                        }
                    }
                }
                if {let parameters=args![Ptr::<()>::new(t)]; e.inline_helper().call(0x00e2_4b70,&parameters).i32()} > 1 {
                    {let parameters=args![Ptr::<()>::new(t)]; e.inline_helper().call(0x00e2_4fa0,&parameters);};
                    {let parameters=args![this, part as u32, count as u32]; e.inline_helper().call(0x00e1_2230,&parameters);};
                    let mut local = e.mem.u32(t + 0x34);
                    while local != 0 {

                        if e.mem.u8(local + 0x20) & 0x10 != 0 {
                            let pairs = e.mem.u32(part_pairs);
                            let first_vertex = e.mem.u32(local + 8);
                            let second_vertex = e.mem.u32(local + 0xc);
                            let third_vertex = e.mem.u32(local + 0x10);
                            let vertex_0 = mesh_vertex_of_pair(e, pairs, first_vertex);
                            let vertex_1 = mesh_vertex_of_pair(e, pairs, second_vertex);
                            let vertex_2 = mesh_vertex_of_pair(e, pairs, third_vertex);
                            let pool = mesh + MESH_TRIANGLE_POOL;
                            let element = pool_take_element(e, pool, 0xa08, |e| {
                                {let parameters=args![Ptr::<()>::new(pool)]; e.inline_helper().call(0x00e2_3530,&parameters).u32()}
                            });


                            pool_link_front(e, pool, element);
                            e.mem.set_u32(element + TRIANGLE_INDEX, 0xffff_ffff);
                            for link in 0..3u32 {
                                e.mem.set_u32(element + TRIANGLE_LINK_0 + 4 * link, 0);
                            }
                            let planes = e.mem.u32(mesh + 0xcc);
                            copy_vec(
                                e,
                                element + TRIANGLE_PLANE,
                                planes.wrapping_add((part as u32).wrapping_mul(16)),
                            );
                            e.mem.set_u32(element + TRIANGLE_PART, part as u32);
                            let labels = e.mem.u32(b);
                            let label = e
                                .mem
                                .u32(labels.wrapping_add((part as u32).wrapping_mul(4)));
                            e.mem.set_u32(element + 0x38, label);
                            e.mem.set_u32(element + TRIANGLE_VERTEX_0, vertex_0);
                            e.mem.set_u32(element + TRIANGLE_VERTEX_1, vertex_1);
                            e.mem.set_u32(element + TRIANGLE_VERTEX_2, vertex_2);
                        }
                        local = e.mem.u32(local);
                    }

                    memory_allocator(e);
                }


                engine_core::typed_call!(crate::havok::FAMILY, 0x00e2_7df0, crate::havok::components::hkgp_triangulator_scalar_deleting_destructor(e, crate::word_as(Ptr::<()>::new(t)), crate::word_as(0u8)); words Ptr::<()>::new(t), 0u8);

                let allocator = memory_allocator(e);
                e.mem.set_u32(c + 4, 0);
                array_free_storage(e, allocator, c, 16);
                part += 1;
                e.mem.set_u32(c, 0);
                e.mem.set_u32(c + 8, 0x8000_0000);
                if part >= e.mem.i32(a + 4) {
                    break;
                }
            }
        }
        {let parameters=args![this, count as u32]; e.inline_helper().call(0x00e1_4fe0,&parameters);};
        {let parameters=args![this]; e.inline_helper().call(0x00e1_4a90,&parameters).u32()};
        {let parameters=args![this]; e.inline_helper().call(0x00e1_5e50,&parameters);};
        e.mem.set_u8(mesh + 0x101, 0);

        let allocator = memory_allocator(e);
        e.mem.set_u32(b + 4, 0);
        array_free_storage(e, allocator, b, 4);
        e.mem.set_u32(b, 0);
        e.mem.set_u32(b + 8, 0x8000_0000);

        let allocator = memory_allocator(e);
        let mut element = e.mem.u32(a);
        for _ in 0..e.mem.i32(a + 4).max(0) {
            let allocator = memory_allocator(e);
            e.mem.set_u32(element + 4, 0);
            array_free_storage(e, allocator, element, 8);
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + 8, 0x8000_0000);
            element = element.wrapping_add(12);
        }
        e.mem.set_u32(a + 4, 0);
        array_free_storage(e, allocator, a, 12);
    });
}

// Typed from 00e26010
#[allow(clippy::too_many_arguments)]
pub fn triangulator_insert_edge(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    flip: u8,
    list: u32,
) -> Ptr {
    let t = this.addr();
    let o = out.addr();
    let finish_with = |e: &mut Engine, code: u32, triangle: u32, corner: u32| {
        e.mem.set_u32(o, code);
        e.mem.set_u32(o + 4, triangle);
        e.mem.set_u32(o + 8, corner);
    };
    let fail_with = |e: &mut Engine, code: u32| {
        let (low, high) = locate_zero_pair(e);
        e.mem.set_u32(o, code);
        e.mem.set_u32(o + 4, low);
        e.mem.set_u32(o + 8, high);
    };
    if x1 == x2 && y1 == y2 {
        fail_with(e, 9);
        return out;
    }
    e.with_stack(0x30, |e, frame| {
        let s = frame.addr();
        let located = s;
        let pair = s + 0x10;
        let found = s + 0x20;
        let vertex = |e: &Engine, triangle: u32, index: u32| {
            e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * index)
        };
        let x_of = |e: &Engine, v: u32| e.mem.i32(v + 8);
        let y_of = |e: &Engine, v: u32| e.mem.i32(v + 0xc);
        {
            let parameters = args![this, Ptr::<()>::new(located), x1, y1];
            e.inline_helper().call(0x00e2_4200, &parameters).ptr::<()>()
        };
        if e.mem.u32(located) != 2 {
            fail_with(e, 6);
            return;
        }
        let mut triangle = e.mem.u32(located + 4);
        let mut corner = e.mem.u32(located + 8);
        let a = vertex(e, triangle, corner);

        let mut turn = orientation(e, a, vertex(e, triangle, next_corner(corner)), x2, y2);
        while turn < 0 {
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
            triangle = link & 0xffff_fffc;
            corner = next_corner(link & 3);
            let base = vertex(e, triangle, corner);
            turn = orientation(e, base, vertex(e, triangle, next_corner(corner)), x2, y2);
        }
        if triangle == 0 {
            fail_with(e, 8);
            return;
        }

        loop {
            let before = previous_corner(corner);
            let before_vertex = vertex(e, triangle, before);
            let corner_vertex = vertex(e, triangle, next_corner(before));
            if orientation(e, before_vertex, corner_vertex, x2, y2) > 0 {
                break;
            }
            let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * before);
            corner = link & 3;
            triangle = link & 0xffff_fffc;
            if triangle == 0 {
                fail_with(e, 8);
                return;
            }
        }
        let wedge_triangle = triangle;
        let wedge_corner = corner;
        let wedge_next = next_corner(wedge_corner);
        let next_vertex = vertex(e, wedge_triangle, wedge_next);
        if x_of(e, next_vertex) == x2 && y_of(e, next_vertex) == y2 {
            let from = vertex(e, wedge_triangle, wedge_corner);
            let (owner, owner_edge) =
                edge_mark_owner(e, wedge_triangle, wedge_corner, from, next_vertex);
            if edge_is_marked(e, owner, owner_edge) {
                finish_with(e, 1, wedge_triangle, wedge_corner);
                return;
            }
            let (result_triangle, result_corner) = finish_inserted_edge(
                e,
                this,
                pair,
                found,
                wedge_triangle,
                wedge_corner,
                flip,
                list,
            );
            record_hint(e, t, result_triangle);
            finish_with(e, 0, result_triangle, result_corner);
            return;
        }

        if x2 == x1 {
            if x2 == 0 {
                if y2 < y1 {
                    fail_with(e, 8);
                    return;
                }
            } else if x2 == 0x7fff && y1 < y2 {
                fail_with(e, 8);
                return;
            }
        }
        if y2 == y1 {
            if y2 == 0 {
                if x1 < x2 {
                    fail_with(e, 8);
                    return;
                }
            } else if y2 == 0x7fff && x2 < x1 {
                fail_with(e, 8);
                return;
            }
        }

        let mut walk_triangle = wedge_triangle;
        let mut walk_index = wedge_next;
        let apex_vertex = vertex(e, wedge_triangle, next_corner(wedge_next));
        let mut beyond = orientation(e, next_vertex, apex_vertex, x2, y2);
        while beyond < 0 {
            let from = vertex(e, walk_triangle, walk_index);
            let to = vertex(e, walk_triangle, next_corner(walk_index));
            let (owner, owner_edge) = edge_mark_owner(e, walk_triangle, walk_index, from, to);
            if edge_is_marked(e, owner, owner_edge) {
                let v = vertex(e, walk_triangle, walk_index);
                let (vx, vy) = (x_of(e, v), y_of(e, v));
                if cross_i32(
                    x1.wrapping_sub(vx),
                    y1.wrapping_sub(vy),
                    x2.wrapping_sub(vx),
                    y2.wrapping_sub(vy),
                ) == 0
                {
                    finish_with(e, 4, walk_triangle, walk_index);
                    return;
                }
                let following = next_corner(walk_index);
                let w = vertex(e, walk_triangle, following);
                let (wx, wy) = (x_of(e, w), y_of(e, w));
                if cross_i32(
                    x1.wrapping_sub(wx),
                    y1.wrapping_sub(wy),
                    x2.wrapping_sub(wx),
                    y2.wrapping_sub(wy),
                ) == 0
                {
                    finish_with(e, 4, walk_triangle, following);
                    return;
                }
                finish_with(e, 3, walk_triangle, walk_index);
                return;
            }
            let link = e.mem.u32(walk_triangle + TRIANGLE_LINK_0 + 4 * walk_index);
            let neighbour_edge = link & 3;
            let neighbour = link & 0xffff_fffc;
            let apex_slot = previous_corner(neighbour_edge);
            let apex = vertex(e, neighbour, apex_slot);
            let side = orientation(e, a, apex, x2, y2);
            let new_index = if side < 0 {
                next_corner(neighbour_edge)
            } else {
                if side <= 0 {
                    let v = vertex(e, neighbour, apex_slot);
                    if x_of(e, v) != x2 || y_of(e, v) != y2 {
                        finish_with(e, 4, neighbour, previous_corner(neighbour_edge));
                        return;
                    }
                }
                apex_slot
            };
            walk_triangle = neighbour;
            walk_index = new_index;
            let base = vertex(e, walk_triangle, walk_index);
            beyond = orientation(
                e,
                base,
                vertex(e, walk_triangle, next_corner(walk_index)),
                x2,
                y2,
            );
        }

        let target = vertex(e, walk_triangle, walk_index);
        if a == target {
            fail_with(e, 9);
            return;
        }
        let target_next = vertex(e, walk_triangle, next_corner(walk_index));
        if orientation(e, target, target_next, x2, y2) != 0 {
            fail_with(e, 7);
            return;
        }
        if x_of(e, target) != x2 || y_of(e, target) != y2 {
            finish_with(e, 4, walk_triangle, walk_index);
            return;
        }
        let (ax, ay) = (x_of(e, a), y_of(e, a));
        if (ax == x2 && (ax == 0 || ax == 0x7fff)) || (ay == y2 && (ay == 0 || ay == 0x7fff)) {
            finish_with(e, 8, walk_triangle, walk_index);
            return;
        }
        let wedge_orientation = orientation(e, a, next_vertex, x2, y2);
        if wedge_orientation == 0 {
            finish_with(e, 4, wedge_triangle, wedge_next);
            return;
        }
        if wedge_orientation < 0 {
            finish_with(e, 4, walk_triangle, walk_index);
            return;
        }

        let (target_x, target_y) = (x_of(e, target), y_of(e, target));
        let toward = |e: &Engine, w: u32| {
            cross_i32(
                target_x.wrapping_sub(ax),
                target_y.wrapping_sub(ay),
                x_of(e, w).wrapping_sub(ax),
                y_of(e, w).wrapping_sub(ay),
            )
        };
        let mut current_triangle = wedge_triangle;
        let mut current_corner = wedge_corner;
        let mut backward = 0i32;
        if vertex(e, current_triangle, wedge_next) != target {
            loop {
                let c = current_corner;
                let nc = next_corner(c);
                let before_vertex = vertex(e, current_triangle, next_corner(nc));
                let (mut rotated_triangle, mut rotated_index) = (current_triangle, nc);
                if toward(e, before_vertex) > 0 {
                    loop {
                        let link = e
                            .mem
                            .u32(rotated_triangle + TRIANGLE_LINK_0 + 4 * rotated_index);
                        rotated_triangle = link & 0xffff_fffc;
                        rotated_index = next_corner(link & 3);
                        let w = vertex(e, rotated_triangle, next_corner(rotated_index));
                        if toward(e, w) <= 0 {
                            break;
                        }
                    }
                }
                let corner_vertex = vertex(e, current_triangle, c);
                let rotated_next = vertex(e, rotated_triangle, next_corner(rotated_index));
                let rotated_vertex = vertex(e, rotated_triangle, rotated_index);
                let (cx, cy) = (x_of(e, corner_vertex), y_of(e, corner_vertex));
                let check = cross_i32(
                    x_of(e, rotated_vertex).wrapping_sub(cx),
                    y_of(e, rotated_vertex).wrapping_sub(cy),
                    x_of(e, rotated_next).wrapping_sub(cx),
                    y_of(e, rotated_next).wrapping_sub(cy),
                );
                let (mut position_triangle, mut position_index) = (rotated_triangle, rotated_index);
                if check <= 0 {
                    backward += 1;
                } else {
                    let mut counter = 0i32;
                    let mut index = nc;
                    let mut walking = current_triangle;
                    while vertex(e, walking, next_corner(index)) != rotated_next {
                        let link = e.mem.u32(walking + TRIANGLE_LINK_0 + 4 * index);
                        let mut blocked = link & 0xffff_fffc == 0;
                        if !blocked {
                            let from = vertex(e, walking, index);
                            let to = vertex(e, walking, next_corner(index));
                            let (owner, owner_edge) = edge_mark_owner(e, walking, index, from, to);
                            blocked = edge_is_marked(e, owner, owner_edge);
                        }
                        if !blocked {
                            let neighbour_edge = link & 3;
                            let neighbour = link & 0xffff_fffc;
                            let current = vertex(e, walking, index);
                            let before = vertex(e, walking, previous_corner(index));
                            let apex = vertex(e, neighbour, previous_corner(neighbour_edge));
                            let across = vertex(e, neighbour, neighbour_edge);
                            let (bx, by) = (x_of(e, before), y_of(e, before));
                            let first = cross_i32(
                                x_of(e, current).wrapping_sub(bx),
                                y_of(e, current).wrapping_sub(by),
                                x_of(e, apex).wrapping_sub(bx),
                                y_of(e, apex).wrapping_sub(by),
                            );
                            blocked = first <= 0;
                            if !blocked {
                                let (qx, qy) = (x_of(e, apex), y_of(e, apex));
                                let second = cross_i32(
                                    x_of(e, across).wrapping_sub(qx),
                                    y_of(e, across).wrapping_sub(qy),
                                    x_of(e, before).wrapping_sub(qx),
                                    y_of(e, before).wrapping_sub(qy),
                                );
                                blocked = second <= 0;
                            }
                        }
                        if blocked {
                            counter += 1;
                            walking = link & 0xffff_fffc;
                            index = next_corner(link & 3);
                        } else {
                            apply_edge_flip(e, walking, index);

                            let after = e
                                .mem
                                .u32(walking + TRIANGLE_LINK_0 + 4 * previous_corner(index));
                            let after_edge = after & 3;
                            let after_triangle = after & 0xffff_fffc;
                            if counter == 0 {
                                walking = after_triangle;
                                index = previous_corner(after_edge);
                            } else {
                                let following = e.mem.u32(
                                    after_triangle + TRIANGLE_LINK_0 + 4 * next_corner(after_edge),
                                );
                                walking = following & 0xffff_fffc;
                                index = following & 3;
                                counter -= 1;
                            }
                        }
                    }
                    let following = e
                        .mem
                        .u32(walking + TRIANGLE_LINK_0 + 4 * next_corner(index));
                    position_index = following & 3;
                    position_triangle = following & 0xffff_fffc;
                    if backward != 0 {
                        let w = vertex(e, position_triangle, previous_corner(position_index));
                        if toward(e, w) > 0 {
                            loop {
                                let link = e.mem.u32(
                                    position_triangle
                                        + TRIANGLE_LINK_0
                                        + 4 * previous_corner(position_index),
                                );
                                position_index = link & 3;
                                position_triangle = link & 0xffff_fffc;
                                let w =
                                    vertex(e, position_triangle, previous_corner(position_index));
                                if toward(e, w) <= 0 {
                                    break;
                                }
                            }
                        }
                        position_index = previous_corner(position_index);
                        backward -= 1;
                    }
                }
                current_triangle = position_triangle;
                current_corner = position_index;
                if vertex(e, current_triangle, next_corner(current_corner)) == target {
                    break;
                }
            }
        }
        let (result_triangle, result_corner) = finish_inserted_edge(
            e,
            this,
            pair,
            found,
            current_triangle,
            current_corner,
            flip,
            list,
        );
        record_hint(e, t, result_triangle);
        finish_with(e, 0, result_triangle, result_corner);
    });
    out
}

// Typed from 00e27850
pub fn fit_grid(e: &mut Engine, this: Ptr, points: Ptr, matrix: Ptr, flag: u8, square: u8) {
    let t = this.addr();
    let (points, matrix) = (points.addr(), matrix.addr());
    let largest = e.mem.f32(LARGEST_FLOAT);
    let smallest = e.mem.f32(SMALLEST_FLOAT);
    let zero = e.mem.f32(0x0101_1d78);
    let mut minimum = [largest, largest, largest, zero];
    let mut maximum = [smallest, smallest, smallest, zero];
    let count = e.mem.i32(points + 4);
    if count > 0 {
        let stride = e.mem.u32(points + 8);
        let mut point = e.mem.u32(points);
        let rows = [
            load4(e, matrix),
            load4(e, matrix + 0x10),
            load4(e, matrix + 0x20),
            load4(e, matrix + 0x30),
        ];
        for _ in 0..count {
            let x = e.mem.f32(point);
            let y = e.mem.f32(point + 4);
            let z = e.mem.f32(point + 8);
            point = point.wrapping_add(stride);
            let transformed = add4(
                add4(
                    add4(mul4([x; 4], rows[0]), mul4([y; 4], rows[1])),
                    mul4([z; 4], rows[2]),
                ),
                rows[3],
            );
            maximum = max_ps(maximum, transformed);
            minimum = min_ps(minimum, transformed);
        }
    }
    let widen = e.mem.f64(MINIMUM_SIDE);
    let difference = x87_sub(
        x87_load32(maximum[0].to_bits()),
        x87_load32(minimum[0].to_bits()),
    );
    if fcom_ah(widen, difference) & 0x41 == 0 {
        minimum[0] = f32::from_bits(x87_store32(x87_sub(
            x87_load32(minimum[0].to_bits()),
            widen,
        )));
        maximum[0] = f32::from_bits(x87_store32(x87_add(
            x87_load32(maximum[0].to_bits()),
            widen,
        )));
    }
    let difference = x87_sub(
        x87_load32(maximum[1].to_bits()),
        x87_load32(minimum[1].to_bits()),
    );
    if !parity_even(fcom_ah(difference, widen) & 0x05) {
        minimum[1] = f32::from_bits(x87_store32(x87_sub(
            x87_load32(minimum[1].to_bits()),
            widen,
        )));
        maximum[1] = f32::from_bits(x87_store32(x87_add(
            widen,
            x87_load32(maximum[1].to_bits()),
        )));
    }
    let mut range = sub4(maximum, minimum);
    if square != 0 {
        let condition = fcom_ah(
            x87_load32(range[1].to_bits()),
            x87_load32(range[0].to_bits()),
        );
        let wide = if parity_even(condition & 0x05) { 1 } else { 0 };
        let narrow = 1 - wide;
        let half = x87_store32(x87_mul(
            x87_sub(
                x87_load32(range[wide].to_bits()),
                x87_m32(range[narrow].to_bits()),
            ),
            e.mem.f64(0x0101_1588),
        ));
        minimum[narrow] = f32::from_bits(x87_store32(x87_sub(
            x87_load32(minimum[narrow].to_bits()),
            x87_load32(half),
        )));

        range[narrow] = x87_quiet(range[wide]);
    }
    let flag = u32::from(flag != 0);
    e.mem.set_u32(t + 0x65c, flag);
    e.with_stack(0x40, |e, frame| {
        let out = frame.addr();
        for word in 0..16u32 {
            let value = e.mem.u32(0x0126_a3e0 + 4 * word);
            e.mem.set_u32(out + 4 * word, value);
        }
        let flag_value = f64::from(flag);
        let scale_bits = x87_store32(x87_sub(
            e.mem.f64(0x0102_9790),
            x87_add(flag_value, flag_value),
        ));
        let scale = x87_load32(scale_bits);
        e.mem.set_u32(
            out,
            x87_store32(x87_div(scale, x87_m32(range[0].to_bits()))),
        );
        e.mem.set_u32(
            out + 0x14,
            x87_store32(x87_div(scale, x87_m32(range[1].to_bits()))),
        );
        let first = x87_load32(e.mem.u32(out));
        e.mem.set_u32(
            out + 0x30,
            x87_store32(x87_sub(
                flag_value,
                x87_mul(first, x87_m32(minimum[0].to_bits())),
            )),
        );
        let second = x87_load32(e.mem.u32(out + 0x14));
        e.mem.set_u32(
            out + 0x34,
            x87_store32(x87_sub(
                flag_value,
                x87_mul(second, x87_m32(minimum[1].to_bits())),
            )),
        );
        e.call(MATRIX_SET_PRODUCT, &args![t + 0x6a0, out, matrix]);
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        MATRIX_SET_INVERSE,
        crate::havok::geometry_vectors::hk_matrix4_update(
            e,
            crate::word_as(t + 0x660),
            crate::word_as(t + 0x6a0),
            crate::word_as(0.0f32)
        )
    );
    {
        let parameters = args![this, 1];
        e.inline_helper().call(0x00e2_75d0, &parameters);
    };
}

// Typed from 00e27ea0
#[allow(clippy::too_many_arguments)]
pub fn triangulator_insert_point(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    x: u32,
    y: u32,
    flip: u8,
    located: Ptr,
    constrained: u8,
) -> Ptr {
    let t = this.addr();
    let o = out.addr();
    let kind = e.mem.u32(located.addr());
    let triangle = e.mem.u32(located.addr() + 4);
    let corner = e.mem.u32(located.addr() + 8);
    e.with_stack(0xc0, |e, frame| {
        let s = frame.addr();
        let pair = s + 0x4c;
        let source = Ptr::new(s + 0x5c);
        let records = s + 0x80;
        e.mem.set_u32(pair, triangle);
        e.mem.set_u32(pair + 4, corner);
        let next = next_corner(corner);
        let previous = previous_corner(corner);
        match kind {
            0 => {
                let vertex = new_triangulator_vertex(e, t, source, x, y);
                let first_marked = take_edge_mark(e, triangle, next);
                let second_marked = take_edge_mark(e, triangle, previous);
                let first_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
                let second_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                let first =
                    new_triangulator_triangle(e, t, source, [first_vertex, second_vertex, vertex]);
                let corner_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                let second =
                    new_triangulator_triangle(e, t, source, [second_vertex, corner_vertex, vertex]);
                e.mem
                    .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous, vertex);
                copy_triangle_label(e, first, triangle);
                copy_triangle_label(e, second, triangle);
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * next);
                take_over_link(e, first, 0, link, 0);
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                take_over_link(e, second, 0, link, 0);
                e.mem
                    .set_u32(first + TRIANGLE_LINK_0 + 4, second.wrapping_add(2));
                e.mem
                    .set_u32(second + TRIANGLE_LINK_0 + 8, first.wrapping_add(1));
                e.mem
                    .set_u32(first + TRIANGLE_LINK_0 + 8, next.wrapping_add(triangle));
                e.mem
                    .set_u32(triangle + TRIANGLE_LINK_0 + 4 * next, first.wrapping_add(2));
                e.mem.set_u32(
                    second + TRIANGLE_LINK_0 + 4,
                    previous.wrapping_add(triangle),
                );
                e.mem.set_u32(
                    triangle + TRIANGLE_LINK_0 + 4 * previous,
                    second.wrapping_add(1),
                );
                if first_marked {
                    mark_edge(e, first, 0);
                }
                if second_marked {
                    mark_edge(e, second, 0);
                }
                let mut result = (first, 2u32);
                if flip != 0 {
                    let found_vertex = e.mem.u32(first + TRIANGLE_VERTEX_2);
                    push_work(e, t, first, 0);
                    push_work(e, t, second, 0);
                    push_work(e, t, triangle, corner);
                    {
                        let parameters = args![this];
                        e.inline_helper().call(0x00e2_5570, &parameters);
                    };
                    e.with_stack(8, |e, found| {
                        {
                            let parameters = args![this, found, first, 2, found_vertex];
                            e.inline_helper().call(0x00e2_3df0, &parameters).ptr::<()>()
                        };
                        result = (e.mem.u32(found.addr()), e.mem.u32(found.addr() + 4));
                    });
                }
                e.mem.set_u32(o, 0);
                e.mem.set_u32(o + 4, result.0);
                e.mem.set_u32(o + 8, result.1);
            }
            1 => {
                if constrained == 0 {
                    let from = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                    let to = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * next);
                    let (owner, owner_edge) = edge_mark_owner(e, triangle, corner, from, to);
                    if edge_is_marked(e, owner, owner_edge) {
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00e2_2c80,
                            crate::havok::lifecycle::hkgpmesh_initialize_field_4(
                                e,
                                crate::word_as(out),
                                2u32,
                                crate::word_as(Ptr::<()>::new(pair))
                            )
                        );
                        return;
                    }
                }
                let vertex = new_triangulator_vertex(e, t, source, x, y);
                let was_marked = take_edge_mark(e, triangle, corner);
                for record in 0..2u32 {
                    construct_edge_record(e, records + 0x20 * record);
                }
                if was_marked {
                    {
                        let parameters = args![this, triangle, corner, Ptr::<()>::new(records)];
                        e.inline_helper().call(0x00e2_7ae0, &parameters);
                    };
                }
                let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * corner);
                let mut result_triangle = triangle;
                let mut result_corner = corner;
                if link & 0xffff_fffc == 0 {
                    let before_marked = take_edge_mark(e, triangle, previous);
                    let before_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                    let corner_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                    let new = new_triangulator_triangle(
                        e,
                        t,
                        source,
                        [before_vertex, corner_vertex, vertex],
                    );
                    copy_triangle_label(e, new, triangle);
                    e.mem
                        .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                    let link = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                    take_over_link(e, new, 0, link, 0);
                    let (pair_triangle, pair_edge) = locate_zero_pair(e);
                    e.mem.set_u32(
                        new + TRIANGLE_LINK_0 + 4,
                        pair_edge.wrapping_add(pair_triangle),
                    );
                    if pair_triangle != 0 {
                        e.mem.set_u32(
                            pair_triangle + TRIANGLE_LINK_0 + 4 * pair_edge,
                            new.wrapping_add(1),
                        );
                    }
                    e.mem
                        .set_u32(new + TRIANGLE_LINK_0 + 8, previous.wrapping_add(triangle));
                    e.mem.set_u32(
                        triangle + TRIANGLE_LINK_0 + 4 * previous,
                        new.wrapping_add(2),
                    );
                    if before_marked {
                        mark_edge(e, new, 0);
                    }
                    if constrained != 0 && was_marked {
                        mark_edge(e, new, 1);
                        let across = e.mem.u32(new + TRIANGLE_LINK_0 + 8);
                        let across_triangle = across & 0xffff_fffc;
                        let across_edge = next_corner(across & 3);
                        mark_edge(e, across_triangle, across_edge);
                        {
                            let parameters = args![this, new, 1, Ptr::<()>::new(records)];
                            e.inline_helper().call(0x00e2_5fb0, &parameters);
                        };
                        let across = e.mem.u32(new + TRIANGLE_LINK_0 + 8);
                        {
                            let parameters = args![
                                this,
                                across & 0xffff_fffc,
                                next_corner(across & 3),
                                Ptr::<()>::new(records)
                            ];
                            e.inline_helper().call(0x00e2_5fb0, &parameters);
                        };
                    }
                    if flip == 0 {
                        e.mem.set_u32(o, 0);
                        e.mem.set_u32(o + 4, triangle);
                        e.mem.set_u32(o + 8, corner);
                        finish_edge_records(e, records);
                        return;
                    }
                    push_work(e, t, triangle, next);
                    push_work(e, t, new, 0);
                } else {
                    let neighbour_edge = link & 3;
                    let neighbour = link & 0xffff_fffc;
                    let before_marked = take_edge_mark(e, triangle, previous);
                    let neighbour_before = previous_corner(neighbour_edge);
                    let neighbour_marked = take_edge_mark(e, neighbour, neighbour_before);
                    let before_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * previous);
                    let corner_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                    let first = new_triangulator_triangle(
                        e,
                        t,
                        source,
                        [before_vertex, corner_vertex, vertex],
                    );
                    let neighbour_vertex = e
                        .mem
                        .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * neighbour_edge);
                    let neighbour_before_vertex = e
                        .mem
                        .u32(neighbour + TRIANGLE_VERTEX_0 + 4 * neighbour_before);
                    let second = new_triangulator_triangle(
                        e,
                        t,
                        source,
                        [neighbour_before_vertex, neighbour_vertex, vertex],
                    );
                    copy_triangle_label(e, first, triangle);
                    copy_triangle_label(e, second, neighbour);
                    e.mem
                        .set_u32(neighbour + TRIANGLE_VERTEX_0 + 4 * neighbour_edge, vertex);
                    e.mem
                        .set_u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner, vertex);
                    let old = e.mem.u32(triangle + TRIANGLE_LINK_0 + 4 * previous);
                    take_over_link(e, first, 0, old, 0);
                    let old = e
                        .mem
                        .u32(neighbour + TRIANGLE_LINK_0 + 4 * neighbour_before);
                    take_over_link(e, second, 0, old, 0);
                    e.mem.set_u32(
                        first + TRIANGLE_LINK_0 + 4,
                        neighbour.wrapping_add(neighbour_edge),
                    );
                    e.mem.set_u32(
                        neighbour + TRIANGLE_LINK_0 + 4 * neighbour_edge,
                        first.wrapping_add(1),
                    );
                    e.mem
                        .set_u32(second + TRIANGLE_LINK_0 + 4, triangle.wrapping_add(corner));
                    e.mem.set_u32(
                        triangle + TRIANGLE_LINK_0 + 4 * corner,
                        second.wrapping_add(1),
                    );
                    e.mem
                        .set_u32(first + TRIANGLE_LINK_0 + 8, previous.wrapping_add(triangle));
                    e.mem.set_u32(
                        triangle + TRIANGLE_LINK_0 + 4 * previous,
                        first.wrapping_add(2),
                    );
                    e.mem.set_u32(
                        second + TRIANGLE_LINK_0 + 8,
                        neighbour.wrapping_add(neighbour_before),
                    );
                    e.mem.set_u32(
                        neighbour + TRIANGLE_LINK_0 + 4 * neighbour_before,
                        second.wrapping_add(2),
                    );
                    if before_marked {
                        mark_edge(e, first, 0);
                    }
                    if neighbour_marked {
                        mark_edge(e, second, 0);
                    }
                    if constrained != 0 && was_marked {
                        mark_edge(e, first, 1);
                        mark_edge(e, second, 1);
                        {
                            let parameters = args![this, first, 1, Ptr::<()>::new(records)];
                            e.inline_helper().call(0x00e2_5fb0, &parameters);
                        };
                        let across = e.mem.u32(second + TRIANGLE_LINK_0 + 4);
                        {
                            let parameters = args![
                                this,
                                across & 0xffff_fffc,
                                across & 3,
                                Ptr::<()>::new(records)
                            ];
                            e.inline_helper().call(0x00e2_5fb0, &parameters);
                        };
                    }
                    if flip == 0 {
                        e.mem.set_u32(o, 0);
                        e.mem.set_u32(o + 4, triangle);
                        e.mem.set_u32(o + 8, corner);
                        finish_edge_records(e, records);
                        return;
                    }
                    push_work(e, t, triangle, next);
                    push_work(e, t, neighbour, next_corner(neighbour_edge));
                    push_work(e, t, first, 0);
                    push_work(e, t, second, 0);
                }
                let found_vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                {
                    let parameters = args![this];
                    e.inline_helper().call(0x00e2_5570, &parameters);
                };
                e.with_stack(8, |e, found| {
                    {
                        let parameters = args![this, found, triangle, corner, found_vertex];
                        e.inline_helper().call(0x00e2_3df0, &parameters).ptr::<()>()
                    };
                    result_triangle = e.mem.u32(found.addr());
                    result_corner = e.mem.u32(found.addr() + 4);
                });
                e.mem.set_u32(o, 0);
                e.mem.set_u32(o + 4, result_triangle);
                e.mem.set_u32(o + 8, result_corner);
                finish_edge_records(e, records);
            }
            2 => {
                let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * corner);
                if e.mem.u8(vertex + 0x10) & 1 != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e2_2c80,
                        crate::havok::lifecycle::hkgpmesh_initialize_field_4(
                            e,
                            crate::word_as(out),
                            1u32,
                            crate::word_as(Ptr::<()>::new(pair))
                        )
                    );
                } else {
                    let flags = e.mem.u32(vertex + 0x10);
                    e.mem.set_u32(vertex + 0x10, flags | 1);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e2_2c80,
                        crate::havok::lifecycle::hkgpmesh_initialize_field_4(
                            e,
                            crate::word_as(out),
                            0u32,
                            crate::word_as(Ptr::<()>::new(pair))
                        )
                    );
                }
            }
            _ => {
                let (low, high) = locate_zero_pair(e);
                e.mem.set_u32(o, 10);
                e.mem.set_u32(o + 4, low);
                e.mem.set_u32(o + 8, high);
            }
        }
    });
    out
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ce_baf0, hkp_inertia_tensor_computer_compute_box_volume_mass_properties(Ptr, f32, Ptr) -> u32),
        entry!(0x00ce_bbb0, hkp_inertia_tensor_computer_compute_convex_hull_mass_properties(Ptr, f32, Ptr) -> u32),
        entry!(
            0x00ce_be80,
            hkp_inertia_tensor_computer_shift_inertia_to_com(Ptr, f32, Ptr)
        ),
        entry!(0x00ce_bf30, apply_parallel_axis_shift(Ptr, f32, Ptr)),
        entry!(
            0x00ce_c000,
            internal_inertia_tensor_computer_comp_projection_integrals(Ptr, Ptr)
        ),
        entry!(
            0x00ce_c3d0,
            internal_inertia_tensor_computer_comp_face_integrals(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00ce_c6b0,
            internal_inertia_tensor_computer_compute_inertial_tensor_internal(
                Ptr, f32, f32, Ptr, Ptr
            )
        ),
        entry!(
            0x00ce_c7f0,
            internal_inertia_tensor_computer_comp_geometry_aabb(Ptr, i32, Ptr, Ptr)
        ),
        entry!(0x00ce_c880, diagonalize_symmetric_matrix(Ptr, Ptr)),
        entry!(0x00ce_ce50, hkp_inertia_tensor_computer_compute_box_surface_mass_properties(Ptr, f32, f32, Ptr) -> u32),
        entry!(0x00ce_d090, hkp_inertia_tensor_computer_combine_mass_properties(Ptr, Ptr) -> u32),
        entry!(
            0x00ce_d390,
            internal_inertia_tensor_computer_comp_volume_integrals(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00ce_d6b0,
            hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties(Ptr, f32, Ptr)
        ),
        entry!(0x00ce_d8e0, hkp_inertia_tensor_computer_compute_geometry_volume_mass_properties_checked(Ptr, f32, Ptr) -> u32),
        entry!(0x00ce_dae0, longest_bounds_axes(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00ce_dcb0, point_mass_inertia(Ptr, i32, i32, f32, Ptr) -> u32),
        entry!(0x00ce_dec0, raise_inertia_diagonal(Ptr, Ptr, f32) -> f32),
        entry!(0x00ce_e1c0, copy_diagonal(Ptr, i32, Ptr, f32)),
        entry!(0x00ce_e290, hkp_inertia_tensor_computer_compute_triangle_surface_mass_properties(Ptr, Ptr, Ptr, f32, f32, Ptr) -> u32),
        entry!(0x00ce_eca0, hkp_inertia_tensor_computer_compute_capsule_volume_mass_properties(Ptr, Ptr, f32, f32, Ptr) -> u32),
        entry!(0x00ce_f6d0, hkp_inertia_tensor_computer_compute_cylinder_volume_mass_properties(Ptr, Ptr, f32, f32, Ptr) -> u32),
        entry!(0x00ce_fb90, plate_mass(Ptr, f32, u8, f32, Ptr) -> u32),
        entry!(
            0x00ce_ff00,
            compute_recursive_shape_volume_mass_properties(Ptr, Ptr, f32, Ptr)
        ),
        entry!(
            0x00cf_0690,
            hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(Ptr, f32, Ptr)
        ),
        entry!(
            0x00d5_5530,
            get_mesh_material(Ptr<HkpExtendedMeshShape>, u32) -> u32
        ),
        entry!(0x00d5_5600, expand_transformed_box(u32, u32, u32, u32)),
        entry!(0x00d5_5680, box_triangle_subpart(u32, u32, u32)),
        entry!(0x00d5_58b0, box_child_subpart(u32, u32)),
        entry!(0x00d5_5950, recalc_aabb_extents(Ptr)),
        entry!(0x00d5_5a90, test_children(Ptr, u32, u32) -> i32),
        entry!(0x00d5_5b40, first_child_key(Ptr) -> u32),
        entry!(0x00d5_5bd0, next_child_key(Ptr, u32) -> u32),
        entry!(0x00d5_5ce0, get_child_shape(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d5_6070, build_welding_offsets(Ptr, u32, u16)),
        entry!(0x00d5_6160, get_num_child_shapes_in_triangles_subpart(Ptr, u32, u32) -> i32),
        entry!(0x00d5_6200, clear_welding_data(Ptr, u32)),
        entry!(0x00d5_62f0, expand_one_triangle_subparts(Ptr) -> u32),
        entry!(0x00d5_63a0, add_triangles_subpart(Ptr, u32)),
        entry!(0x00d5_6470, classify_transform(Ptr, u32) -> Ptr),
        entry!(0x00d5_6500, translate_convex_subpart(Ptr, u32, i32, u32) -> Ptr),
        entry!(0x00d5_6880, append_default_subpart(Ptr) -> u32),
        entry!(0x00d5_6900, add_convex_subpart(Ptr, u32) -> i32),
        entry!(0x00d5_6ab0, hkp_extended_mesh_shape_construct_ov2(Ptr, u32) -> Ptr),
        entry!(
            0x00d5_a630,
            hk_geometry_utility_create_convex_geometry_ov2(u32, u32, u32)
        ),
        entry!(0x00d5_a6e0, solve_symmetric_eigenvectors(u32, u32, i32) -> u32),
        entry!(0x00d5_ac50, solve_basis(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00d5_ad60, compare_floats(u32, u32, f32) -> bool),
        entry!(0x00d5_ae60, box_in_basis(u32, u32, u32, u32, u32, u32)),
        entry!(0x00d5_b2a0, volume_gradient(u32, u32, u32, u32, f32, u32)),
        entry!(0x00d5_b440, orthonormalize_rows(u32, u32, u32, f32)),
        entry!(0x00d5_b640, minimize_along_line(u32, u32, u32, u32, f32, u32, i32) -> f32),
        entry!(0x00d5_b990, optimize_box_basis(u32, u32, u32, u32, u32, i32) -> f32),
        entry!(0x00d5_bb10, two_point_sphere(u32, u32, u32, f32)),
        entry!(0x00d5_bb80, three_point_sphere(u32, u32, u32, u32, f32)),
        entry!(0x00d5_bce0, four_point_sphere(u32, u32, u32, u32, u32, f32)),
        entry!(0x00d5_beb0, enclose_points(u32, u32, u32, u32, f32) -> u32),
        entry!(0x00d5_c060, hk_geometry_utility_create_min_bounding_sphere(u32, u32, f32) -> u32),
        entry!(
            0x00d5_c110,
            hk_geometry_utility_create_geometry_from_plane_equations(u32, u32)
        ),
        entry!(
            0x00d5_c1a0,
            get_mean_and_covariance(u32, i32, u32, u32, u32, u8)
        ),
        entry!(0x00d5_c6d0, get_is_box_geometry(u32, u32, u32, f32) -> bool),
        entry!(
            0x00d5_d270,
            hk_geometry_utility_calc_obb(u32, u32, u32, i32)
        ),
        entry!(0x00e1_3210, mesh_locate(Ptr, Ptr, Ptr)),
        entry!(0x00e1_3b00, group_regions(Ptr, f32, f32, u8) -> u32),
        entry!(0x00e1_4620, sample_surface(Ptr, i32, f32, Ptr, u8)),
        entry!(0x00e1_4d10, mesh_fix_bindings(Ptr)),
        entry!(0x00e1_60f0, mesh_split_geometry(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00e1_7010, sample_edges(Ptr, Ptr, Ptr)),
        entry!(0x00e1_75b0, filter_sample_edges(Ptr, f32, Ptr)),
        entry!(0x00e1_7b00, join_boundary_loops(Ptr, Ptr, u32) -> u32),
        entry!(0x00e1_7f40, collapse_flat_edges(Ptr, Ptr)),
        entry!(0x00e1_8b70, mesh_segregate_vertices_based_on_part_id(Ptr) -> u32),
        entry!(0x00e1_8ed0, mesh_split_edge(Ptr, Ptr, u32, u32, u32, u8)),
        entry!(0x00e1_95c0, add_degenerate_triangles(Ptr, f32, f32, Ptr)),
        entry!(0x00e1_9d60, mesh_clip_triangles(Ptr, u32, Ptr, u32, f32) -> u8),
        entry!(0x00e1_ab00, mesh_fix_t_junctions(Ptr, f32, u8)),
        entry!(0x00e1_aec0, mesh_split_parts(Ptr, u32, u32)),
        entry!(0x00e1_b820, mesh_explode_parts(Ptr, Ptr, u8, u8) -> i32),
        entry!(0x00e1_bd30, mesh_cut(Ptr, Ptr, Ptr, u8) -> Ptr),
        entry!(0x00e1_c940, mesh_create_offset(Ptr, f32, i32) -> Ptr),
        entry!(0x00e1_ce10, mesh_append_from_geometry(Ptr, Ptr, Ptr, u32)),
        entry!(0x00e1_de00, mesh_cut_and_cap(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e1_f4e0, mesh_fill_holes(Ptr, Ptr)),
        entry!(0x00e2_1100, mesh_retriangulate_from_planes(Ptr)),
        entry!(0x00e2_6010, triangulator_insert_edge(Ptr, Ptr, i32, i32, i32, i32, u8, u32) -> Ptr),
        entry!(0x00e2_7850, fit_grid(Ptr, Ptr, Ptr, u8, u8)),
        entry!(0x00e2_7ea0, triangulator_insert_point(Ptr, Ptr, u32, u32, u8, Ptr, u8) -> Ptr),
    ]
}
