use convex_hulls::{HkgpConvexHull, HkgpConvexHullImpl};
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::convex_hulls;
use std::cell::RefCell;
use std::rc::Rc;
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Vec4 = [f32; 4];
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ALLMUL: u32 = 0x00ec_c300;
const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0012;
const ARRAY_REDUCE: u32 = 0x00c9_09d0;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;
const ARRAY_SWAP: u32 = 0x00d9_ec10;
const BOX_PLANES: [[f32; 4]; 6] = [
    [-1.0, 0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, -1.0],
    [0.0, -1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, -1.0],
    [0.0, 0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0, -1.0],
];
const CHECK_SLOT_DOUBLE: u32 = 0x0900_0040;
const CONTAINMENT_MATRIX: u32 = 0x0126_a3e0;
const CUBE: [[f32; 3]; 8] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [1.0, 0.0, 1.0],
    [0.0, 1.0, 1.0],
    [1.0, 1.0, 1.0],
];
const FLOAT_MAX_DOUBLE: u32 = 0x0104_e138;
const FREE_ARRAY_SLOT_DOUBLE: u32 = 0x0900_0013;
const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;
const FTOL: u32 = 0x00ec_62c0;
const GRID_MAX_DOUBLE: u32 = 0x010d_3698;
const GRID_MAX_FLOAT: u32 = 0x010d_3690;
const GRID_MIN_DOUBLE: u32 = 0x010d_3688;
const GRID_MIN_FLOAT: u32 = 0x010d_3694;
const GRID_ROUND_DOWN: u32 = 0x0102_295c;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HALF_F32: u32 = 0x0101_6248;
const HALF_FLOAT: u32 = 0x0101_6248;
const ICOSAHEDRON: [[f32; 3]; 12] = [
    [0.0, 1.0, 1.618_034],
    [0.0, 1.0, -1.618_034],
    [0.0, -1.0, 1.618_034],
    [0.0, -1.0, -1.618_034],
    [1.0, 1.618_034, 0.0],
    [1.0, -1.618_034, 0.0],
    [-1.0, 1.618_034, 0.0],
    [-1.0, -1.618_034, 0.0],
    [1.618_034, 0.0, 1.0],
    [1.618_034, 0.0, -1.0],
    [-1.618_034, 0.0, 1.0],
    [-1.618_034, 0.0, -1.0],
];
const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
const LOCAL_NO_EFFECT: u32 = 0x00a2_9680;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_INSERT: u32 = 0x00cb_1870;
const MAP_REMOVE_KEY: u32 = 0x00cb_1fb0;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const MATRIX3_ADD_SCALED: u32 = 0x00cd_4d90;
const MATRIX3_CHANGE_BASIS: u32 = 0x00cd_5880;
const MATRIX3_DIAGONALIZE: u32 = 0x00cd_56c0;
const MATRIX3_GET_DETERMINANT: u32 = 0x00cd_51c0;
const MATRIX3_GET_IDENTITY: u32 = 0x00cd_4b50;
const MATRIX3_INVERT: u32 = 0x00cd_4f10;
const MATRIX3_SET_MUL: u32 = 0x00cd_55b0;
const MATRIX3_SKEW_SYMMETRIC: u32 = 0x00cd_4cc0;
const MATRIX3_SUB: u32 = 0x00cd_5180;
const MATRIX3_TRANSPOSE: u32 = 0x00cd_4b60;
const MATRIX4_MUL_ASSIGN: u32 = 0x00de_8e50;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const MESSAGE_NO_INDEX: u32 = 0x010d_3574;
const MESSAGE_NO_MASS_PROPERTIES: u32 = 0x010d_358c;
const NEGATIVE_FLOAT_MAX: u32 = 0x0104_e148;
const OBJECT_CLONE_DOUBLE: u32 = 0x0900_0031;
const OBJECT_SLOT_DOUBLE: u32 = 0x0900_0030;
const PROFILE_STREAM_AT: u32 = 0x0129_0000;
const REPORT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
const REPORT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
const REPORT_BUILDER_NUMBER: u32 = 0x00cc_02d0;
const REPORT_BUILDER_SIGNED_NUMBER: u32 = 0x00cc_0280;
const REPORT_BUILDER_TEXT: u32 = 0x00cc_01c0;
const REPORT_CLOSE: u32 = 0x0103_d078;
const REPORT_FILE: u32 = 0x010d_3540;
const REPORT_SINK: u32 = 0x0126_8360;
const REPORT_SINK_DOUBLE: u32 = 0x0900_0020;
const ROTATION_RENORMALIZE: u32 = 0x00cb_2fc0;
const ROTATION_SET: u32 = 0x00cb_2d90;
const SEARCH_START_NEAREST: u32 = 0x0104_da48;
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
const SIGN_MASK: u32 = 0x010c_44d0;
const SUPPORT_BUILD: u32 = 0x00de_dcf0;
const SUPPORT_QUERY: u32 = 0x00de_a810;
const THREE_F32: u32 = 0x0101_7718;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const VECTOR4_IS_NORMALIZED3: u32 = 0x00c7_f520;
const X87_SQRT: u32 = 0x00ec_6040;
const ZERO_F32: u32 = 0x0101_1d78;
const ZERO_VECTOR: u32 = 0x010c_7160;
const HULL_CALLS: &[u32] = &[
    0x00a2_9680,
    0x00c7_f640,
    0x00c7_f700,
    0x00c8_5750,
    0x00c9_08c0,
    0x00c9_0940,
    0x00cb_1600,
    0x00cb_1a90,
    0x00cb_1fb0,
    0x00cb_2d90,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cd_4b50,
    0x00d7_4c70,
    0x00d7_4d40,
    0x00d7_4e00,
    0x00d7_4e10,
    0x00d7_4e80,
    0x00d7_4ed0,
    0x00d7_4f10,
    0x00d7_4fb0,
    0x00d7_5050,
    0x00d7_5060,
    0x00d7_5120,
    0x00d7_5130,
    0x00d7_5140,
    0x00d7_5200,
    0x00d7_52c0,
    0x00d7_52d0,
    0x00d7_52e0,
    0x00d7_5490,
    0x00d7_5600,
    0x00d7_5b80,
    0x00d7_6100,
    0x00d7_6120,
    0x00d7_62f0,
    0x00d7_6320,
    0x00d7_6840,
    0x00d7_6ca0,
    0x00d7_6cf0,
    0x00d7_6d80,
    0x00d7_7200,
    0x00d7_7380,
    0x00d7_74a0,
    0x00d7_7840,
    0x00d7_7bd0,
    0x00d7_7be0,
    0x00d7_90a0,
    0x00d7_9250,
    0x00d7_9510,
    0x00d7_a0b0,
    0x00d7_a200,
    0x00d7_a350,
    0x00d7_a810,
    0x00d7_aa30,
    0x00d7_ac40,
    0x00d7_b600,
    0x00d7_c3e0,
    0x00d7_c610,
    0x00d7_c970,
    0x00d7_d220,
    0x00d7_d2a0,
    0x00d7_df60,
    0x00d7_ef20,
    0x00d7_efc0,
    0x00d7_f090,
    0x00d7_fb80,
    0x00d8_1510,
    0x00d8_27b0,
    0x00d8_2ad0,
    0x00ec_6040,
    0x00ec_62c0,
    0x00ec_c300,
];

fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(addr + 4 * lane as u32, value);
    }
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn aligned_points(e: &mut Engine, points: &[[f32; 3]]) -> u32 {
    let raw = e.mem.alloc(16 * points.len() as u32 + 16);
    let at = (raw + 15) & !15;
    for (index, p) in points.iter().enumerate() {
        put_vec(e, at + 16 * index as u32, [p[0], p[1], p[2], 1.0]);
    }
    at
}

fn array_hulls(e: &Engine, array: u32) -> Vec<u32> {
    (0..e.mem.u32(array + 4))
        .map(|index| e.mem.u32(e.mem.u32(array) + 4 * index))
        .collect()
}

fn assert_box(e: &Engine, hull: u32, low: [f32; 3], high: [f32; 3]) {
    let (got_low, got_high) = hull_box(e, hull);
    for lane in 0..3 {
        assert!(
            (got_low[lane] - low[lane]).abs() < 2e-3,
            "{got_low:?} {low:?}"
        );
        assert!(
            (got_high[lane] - high[lane]).abs() < 2e-3,
            "{got_high:?} {high:?}"
        );
    }
}

fn assert_close(got: f32, want: f32) {
    assert!(
        (got - want).abs() <= 1e-5 * want.abs().max(1.0),
        "got {got}, want {want}"
    );
}

fn assert_links_are_symmetric(e: &Engine, imp: u32) {
    let triangles = triangle_nodes(e, imp);
    for triangle in &triangles {
        for corner in 0..3u32 {
            let link = e.mem.u32(triangle + 0x14 + 4 * corner);
            let (neighbour, back) = (link & !3, link & 3);
            assert!(triangles.contains(&neighbour), "{link:x}");
            assert_eq!(
                e.mem.u32(neighbour + 0x14 + 4 * back),
                triangle + corner,
                "triangle {triangle:x} corner {corner}"
            );
        }
    }
}

fn assert_planes_cover_the_hull(e: &Engine, imp: u32, plane_count: i32) {
    assert_eq!(e.mem.i32(imp + 0x58), plane_count);
    let planes = e.mem.u32(imp + 0x54);
    let positions = vertex_positions(e, imp);
    for index in 0..plane_count as u32 {
        let plane = get_vec(e, planes + 16 * index);
        for p in &positions {
            let distance = plane[0] * p[0] + plane[1] * p[1] + plane[2] * p[2] + plane[3];
            assert!(distance < 2e-3, "{plane:?} {p:?}");
        }
    }
    for triangle in triangle_nodes(e, imp) {
        let number = e.mem.u32(triangle + 0x38);
        assert!((number as i32) >= 0 && (number as i32) < plane_count);
        let plane = get_vec(e, planes + 16 * number);
        for corner in 0..3u32 {
            let p = get_vec(e, e.mem.u32(triangle + 8 + 4 * corner) + 0x10);
            let distance = plane[0] * p[0] + plane[1] * p[1] + plane[2] * p[2] + plane[3];
            assert!(distance.abs() < 2e-3, "{plane:?} {p:?}");
        }
    }
}

fn assert_report(log: &Log, message: u32, number: u32, id: u32, line: u32) {
    let log = log.borrow();
    let addresses: Vec<u32> = log.iter().map(|(address, _)| *address).collect();
    assert_eq!(
        addresses,
        vec![
            REPORT_BUILDER_CONSTRUCT,
            REPORT_BUILDER_TEXT,
            REPORT_BUILDER_NUMBER,
            REPORT_BUILDER_TEXT,
            REPORT_SINK_DOUBLE,
            REPORT_BUILDER_DESTRUCT
        ]
    );
    let builder = log[0].1[0];
    let buffer = log[0].1[1];
    assert_eq!(log[0].1[2], 0x200);
    assert_eq!(log[1].1, vec![builder, message]);
    assert_eq!(log[2].1, vec![builder, number]);
    assert_eq!(log[3].1, vec![builder, REPORT_CLOSE]);
    assert_eq!(log[4].1[1..], [3, id, buffer, REPORT_FILE, line]);
    assert_eq!(log[5].1, vec![builder]);
}

fn assert_vec_close(got: [f32; 4], want: [f32; 4]) {
    for lane in 0..4 {
        assert_close(got[lane], want[lane]);
    }
}

fn bench(e: &mut Engine) -> Log {
    engine(e);
    let log = install_bench(e);
    e.mem.set_f32(ZERO_F32, 0.0);
    log
}

fn box_constants(e: &mut Engine) {
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.mem.set_f32(HALF_FLOAT, 0.5);
    e.mem.set_f32(ZERO_F32, 0.0);
}

fn box_hull(e: &mut Engine, low: [f32; 3], high: [f32; 3]) -> (u32, u32) {
    let corners: Vec<[f32; 3]> = CUBE
        .iter()
        .map(|c| {
            [
                low[0] + c[0] * (high[0] - low[0]),
                low[1] + c[1] * (high[1] - low[1]),
                low[2] + c[2] * (high[2] - low[2]),
            ]
        })
        .collect();
    built_hull(e, &corners)
}

fn built_hull(e: &mut Engine, points: &[[f32; 3]]) -> (u32, u32) {
    install_counter(e);
    let block = e.mem.alloc(0x14);
    let hull = e.call(0x00d7_6ca0, &args![block]).u32();
    let implementation = e.mem.u32(hull + 8);
    let at = aligned_points(e, points);
    e.call(
        0x00d8_1510,
        &args![implementation, at, points.len() as i32, 0u32, 0u32],
    );
    (hull, implementation)
}

fn bumped_cube() -> Vec<[f32; 3]> {
    let mut points = CUBE.to_vec();
    for (axis, value) in [(0, 0.0), (0, 1.0), (1, 0.0), (1, 1.0), (2, 0.0), (2, 1.0)] {
        let mut p = [0.5, 0.5, 0.5];
        p[axis] = if value == 0.0 { -0.002 } else { 1.002 };
        points.push(p);
    }
    points
}

fn check_object(e: &mut Engine, verdict: u8) -> (u32, Log) {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let calls = Rc::clone(&log);
    e.register_double(CHECK_SLOT_DOUBLE, move |e, a| {
        let pair = [e.mem.u32(a[2]), e.mem.u32(a[2] + 4)];
        calls
            .borrow_mut()
            .push((CHECK_SLOT_DOUBLE, vec![a[3], pair[0], pair[1]]));
        e.mem.set_u8(a[1], verdict);
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + 4, CHECK_SLOT_DOUBLE);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, vtable);
    (object, log)
}

fn config_words(e: &mut Engine, mass: u8, indices: u8) -> u32 {
    let at = e.mem.alloc(0x10);
    e.mem.set_f32(at + 4, 0.25);
    e.mem.set_u8(at + 9, indices);
    e.mem.set_u8(at + 0xa, mass);
    e.mem.set_u8(at + 0xb, 1);
    at
}

fn cursor(e: &mut Engine, triangle: u32, corner: u32) -> u32 {
    let at = e.mem.alloc(8);
    e.mem.set_u32(at, triangle);
    e.mem.set_u32(at + 4, corner);
    at
}

fn empty_array(e: &mut Engine) -> u32 {
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 8, 0x8000_0000);
    array
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn faces_of(e: &Engine, imp: u32, faces: u32, indices: u32) -> Vec<Vec<[f32; 3]>> {
    let by_number = |number: u32| -> [f32; 3] {
        let node = vertex_nodes(e, imp)
            .into_iter()
            .find(|n| e.mem.u32(n + 0x34) == number)
            .unwrap();
        let v = get_vec(e, node + 0x10);
        [v[0], v[1], v[2]]
    };
    let mut at = 0u32;
    let mut result = Vec::new();
    for face in 0..e.mem.u32(faces + 4) {
        let length = e.mem.u32(e.mem.u32(faces) + 4 * face);
        result.push(
            (0..length)
                .map(|k| by_number(e.mem.u32(e.mem.u32(indices) + 4 * (at + k))))
                .collect(),
        );
        at += length;
    }
    result
}

fn fresh_hull(e: &mut Engine) -> (u32, u32) {
    install_counter(e);
    let block = e.mem.alloc(0x14);
    let hull = e.call(0x00d7_6ca0, &args![block]).u32();
    (hull, e.mem.u32(hull + 8))
}

fn get_vec(e: &Engine, at: u32) -> [f32; 4] {
    load_vec(e, at)
}

fn grid(e: &mut Engine, imp: u32, offset: [f32; 4], scale: [f32; 4]) {
    put_vec(e, imp + 0xf0, offset);
    put_vec(e, imp + 0x110, scale);
    e.mem.set_f32(ZERO_F32, 0.0);
}

fn hull_box(e: &Engine, hull: u32) -> ([f32; 3], [f32; 3]) {
    let positions = hull_positions(e, hull);
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for p in positions {
        for lane in 0..3 {
            low[lane] = low[lane].min(p[lane]);
            high[lane] = high[lane].max(p[lane]);
        }
    }
    (low, high)
}

fn hull_positions(e: &Engine, hull: u32) -> Vec<[f32; 3]> {
    vertex_positions(e, e.mem.u32(hull + 8))
}

fn hull_with_impl(e: &mut Engine) -> (u32, u32) {
    let implementation = e.mem.alloc(0x1c0);
    let hull = e.mem.alloc(0x14);
    e.mem.set_u32(hull + 8, implementation);
    (hull, implementation)
}

fn implementation_with_pending(e: &mut Engine, points: &[[i32; 3]]) -> u32 {
    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp + 0xc, 1);
    put_vec(e, imp + 0x100, [1.0, 1.0, 1.0, 0.0]);
    put_vec(e, imp + 0x110, [1.0, 1.0, 1.0, 0.0]);
    let items = e.mem.alloc(0x40 * points.len() as u32);
    for (index, p) in points.iter().enumerate() {
        let item = items + 0x40 * index as u32;
        put_vec(e, item + 0x10, [p[0] as f32, p[1] as f32, p[2] as f32, 1.0]);
        for axis in 0..3 {
            e.mem.set_i32(item + 0x20 + 4 * axis as u32, p[axis]);
        }
        e.mem.set_u32(item + 0x34, 0xffff_ffff);
    }
    e.mem.set_u32(imp + 0x48, items);
    e.mem.set_i32(imp + 0x4c, points.len() as i32);
    e.mem.set_u32(imp + 0x50, 0x8000_0000 | points.len() as u32);
    e.mem.set_i32(imp + 0x1a8, 3);
    imp
}

fn implementation_with_planes(e: &mut Engine, planes: &[[f32; 4]]) -> u32 {
    let imp = e.mem.alloc(0x1c0);
    let block = plane_block(e, planes);
    e.mem.set_u32(imp + 0x54, block);
    e.mem.set_i32(imp + 0x58, planes.len() as i32);
    e.mem.set_u8(imp + 0x1b5, 1);
    imp
}

fn install_bench(e: &mut Engine) -> Log {
    install_constants(e);
    install_identity(e);
    install_maps(e);
    install_math(e);
    install_counter(e);
    install_support_points(e);
    let frees: Log = Rc::new(RefCell::new(Vec::new()));
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
    e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
    e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT_DOUBLE);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0xc, allocator);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.register_double(ALLOCATE_SLOT_DOUBLE, |e, a| Ret {
        eax: e.mem.alloc(a[1]),
        ..Ret::default()
    });
    let block_log = Rc::clone(&frees);
    e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
        block_log.borrow_mut().push((FREE_SLOT_DOUBLE, a.to_vec()));
        Ret::default()
    });
    let free_log = Rc::clone(&frees);
    e.register_double(FREE_ARRAY_SLOT_DOUBLE, move |_, a| {
        free_log
            .borrow_mut()
            .push((FREE_ARRAY_SLOT_DOUBLE, a.to_vec()));
        Ret::default()
    });
    fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4).min(capacity);
        let raw = e.mem.alloc(capacity * element + 16);
        let block = (raw + 15) & !15;
        for byte in 0..size * element {
            let value = e.mem.u8(old + byte);
            e.mem.set_u8(block + byte, value);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }
    e.register_double(ARRAY_RESERVE, |e, a| {
        move_array(e, a[1], a[2], a[3]);
        Ret::default()
    });
    e.register_double(ARRAY_RESERVE_MORE, |e, a| {
        let size = e.mem.u32(a[1] + 4);
        move_array(e, a[1], (size * 2).max(4), a[2]);
        Ret::default()
    });
    e.register_double(ARRAY_REDUCE, |e, a| {
        move_array(e, a[1], a[4], a[2]);
        Ret::default()
    });
    e.register_double(ARRAY_SWAP, |e, a| {
        for word in 0..3 {
            let mine = e.mem.u32(a[0] + 4 * word);
            let theirs = e.mem.u32(a[1] + 4 * word);
            e.mem.set_u32(a[0] + 4 * word, theirs);
            e.mem.set_u32(a[1] + 4 * word, mine);
        }
        Ret::default()
    });
    e.register_double(VECTOR4_IS_NORMALIZED3, |e, a| {
        let v = load_vec(e, a[0]);
        let squared = f64::from(v[0]) * f64::from(v[0])
            + f64::from(v[1]) * f64::from(v[1])
            + f64::from(v[2]) * f64::from(v[2]);
        let normalised = v.iter().all(|lane| lane.is_finite())
            && (squared - 1.0).abs() < f64::from(f32::from_bits(a[2]));
        e.mem.set_u8(a[1], u8::from(normalised));
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    e.register_double(FTOL, |_, a| Ret {
        eax: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32) as i32 as u32,
        ..Ret::default()
    });
    e.register_double(X87_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    e.register_double(ALLMUL, |_, a| {
        let product = (u64::from(a[0]) | u64::from(a[1]) << 32)
            .wrapping_mul(u64::from(a[2]) | u64::from(a[3]) << 32);
        Ret {
            eax: product as u32,
            edx: (product >> 32) as u32,
            ..Ret::default()
        }
    });
    frees
}

fn install_constants(e: &mut Engine) {
    const WORDS: &[(u32, &[u32])] = &[
        (0x0101_1588, &[0x0000_0000, 0x3fe0_0000]),
        (0x0101_1590, &[0x0000_0000, 0x4000_0000]),
        (0x0101_1d78, &[0]),
        (0x0101_2054, &[0xbf80_0000]),
        (0x0101_2068, &[0x3f80_0000]),
        (0x0101_41cc, &[0x38d1_b717]),
        (0x0101_6248, &[0x3f00_0000]),
        (0x0101_7718, &[0x4040_0000]),
        (0x0101_7d10, &[0x7fff_ffff; 4]),
        (0x0101_a6b0, &[0x0000_0000, 0xbff0_0000]),
        (0x0101_dae8, &[0x8000_0000, 0x3ee4_f8b5]),
        (0x0101_db80, &[0x0000_0000, 0x4010_0000]),
        (0x0102_0758, &[0x0000_0000, 0x4024_0000]),
        (0x0102_295c, &[0xbf00_0000]),
        (0x0102_29c0, &[0x0000_0000, 0x3df0_0000]),
        (0x0102_fc70, &[0x0000_0000, 0x4034_0000]),
        (0x0103_2980, &[0xe000_0000, 0x3f1a_36e2]),
        (0x0103_4208, &[0x0000_0000, 0x4018_0000]),
        (0x0104_da48, &[0x7f7f_ffee, 0x3400_0000]),
        (
            0x0104_e138,
            &[0xc000_0000, 0x47ef_fffd, 0xc000_0000, 0xc7ef_fffd],
        ),
        (0x0104_e148, &[0xff7f_ffee]),
        (0x0106_c288, &[0x33d6_bf95]),
        (0x0106_ea1c, &[0x3f7f_f972]),
        (0x0109_9378, &[0x4f80_0000]),
        (0x0109_9ee0, &[0x6000_0000, 0x3fd5_5555]),
        (0x010c_44d0, &[0x8000_0000; 4]),
        (0x010c_4990, &[0x8000_0000]),
        (0x010c_7160, &[0; 4]),
        (0x010c_7170, &[0x3f80_0000; 4]),
        (0x010c_92e0, &[1, 2, 4, 8]),
        (0x010d_1018, &[0x35a0_0000]),
        (
            0x010d_35e0,
            &[0x0000_0000, 0x4013_580a, 0x6000_0000, 0x3fe5_5555],
        ),
        (
            0x010d_3688,
            &[0x0000_0000, 0xc0c0_0000, 0x45ff_f800, 0xc600_0000],
        ),
        (0x010d_3698, &[0x0000_0000, 0x40bf_ff00]),
        (
            0x010d_36cc,
            &[0x00d7_d1c0, 0x00c9_0350, 0x00c9_0360, 0x00d7_c950],
        ),
        (0x010d_36e0, &[0x00d7_f060, 0x00c9_0350, 0x00c9_0360]),
        (0x010d_37d8, &[0x0000_0000, 0x3eb4_0000]),
        (0x010e_c7f0, &[0x3f80_0000; 4]),
    ];
    for (address, words) in WORDS {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(address + 4 * index as u32, *word);
        }
    }

    for diagonal in 0..4u32 {
        e.mem
            .set_u32(CONTAINMENT_MATRIX + 0x14 * diagonal, 0x3f80_0000);
    }
}

fn install_counter(e: &mut Engine) {
    e.register_double(INTERLOCKED_EXCHANGE_ADD, |e, a| {
        let old = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], old.wrapping_add(a[1]));
        Ret {
            eax: old,
            ..Ret::default()
        }
    });
}

fn install_identity(e: &mut Engine) {
    let identity = e.mem.alloc(0x30);
    for column in 0..3u32 {
        put_vec(e, identity + 0x10 * column, {
            let mut v = [0.0; 4];
            v[column as usize] = 1.0;
            v
        });
    }
    e.register_double(MATRIX3_GET_IDENTITY, move |_, _| Ret {
        eax: identity,
        ..Ret::default()
    });
}

fn install_map(e: &mut Engine) -> Rc<RefCell<std::collections::HashMap<u32, u32>>> {
    let pairs = Rc::new(RefCell::new(std::collections::HashMap::new()));
    e.register_double(MAP_RESERVE, |_, _| Ret::default());
    e.register_double(MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
    e.register_double(LOCAL_NO_EFFECT, |_, _| Ret::default());
    let insert_pairs = Rc::clone(&pairs);
    e.register_double(MAP_INSERT, move |e, a| {
        insert_pairs.borrow_mut().insert(a[2], a[3]);
        let count = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[0] + 4, count + 1);
        Ret::default()
    });
    let get_pairs = Rc::clone(&pairs);
    e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
        eax: get_pairs.borrow().get(&a[1]).copied().unwrap_or(a[2]),
        ..Ret::default()
    });
    pairs
}

fn install_maps(e: &mut Engine) {
    type Pairs = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
    let pairs: Pairs = Rc::new(RefCell::new(std::collections::HashMap::new()));
    e.register_double(MAP_RESERVE, |_, _| Ret::default());
    e.register_double(LOCAL_NO_EFFECT, |_, _| Ret::default());
    let insert = Rc::clone(&pairs);
    e.register_double(MAP_INSERT, move |_, a| {
        insert.borrow_mut().insert((a[0], a[2]), a[3]);
        Ret::default()
    });
    let get = Rc::clone(&pairs);
    e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
        eax: get.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
        ..Ret::default()
    });
    let remove = Rc::clone(&pairs);
    e.register_double(MAP_REMOVE_KEY, move |_, a| Ret {
        eax: u32::from(remove.borrow_mut().remove(&(a[0], a[1])).is_none()),
        ..Ret::default()
    });
    e.register_double(MAP_CLEAR_AND_DEALLOCATE, move |_, a| {
        pairs.borrow_mut().retain(|(map, _), _| *map != a[0]);
        Ret::default()
    });
}

fn install_math(e: &mut Engine) {
    e.mem
        .set_u32(PROFILE_STREAM_AT + 4, PROFILE_STREAM_AT + 0x10);
    e.mem
        .set_u32(PROFILE_STREAM_AT + 0xc, PROFILE_STREAM_AT + 0x10 + 12 * 8);
    e.register_double(TLS_GET_VALUE, |_, _| Ret {
        eax: PROFILE_STREAM_AT,
        ..Ret::default()
    });
    fn transformed(e: &mut Engine, a: &[u32], translate: bool) -> Ret {
        let position = load_vec(e, a[2]);
        let columns = [0u32, 0x10, 0x20, 0x30].map(|offset| load_vec(e, a[1] + offset));
        let by_y = mul(splat(position[1]), columns[1]);
        let by_x = mul(splat(position[0]), columns[0]);
        let by_z = mul(splat(position[2]), columns[2]);
        let tail = if translate {
            add(by_z, columns[3])
        } else {
            by_z
        };
        let sum = add(add(by_y, by_x), tail);
        store_vec(e, a[0], sum);
        Ret::default()
    }
    e.register_double(SET_TRANSFORMED_POS, |e, a| transformed(e, a, true));
    e.register_double(SET_ROTATED_DIR, |e, a| transformed(e, a, false));
    e.register_double(MATRIX3_INVERT, |e, a| {
        let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
        let m = |row: usize, column: usize| f64::from(columns[column][row]);
        let determinant = m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
            - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
            + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0));
        if determinant.abs() < f64::from(f32::from_bits(a[1])) {
            return Ret {
                eax: 1,
                ..Ret::default()
            };
        }
        let cofactor = |row: usize, column: usize| {
            let (r1, r2) = ((row + 1) % 3, (row + 2) % 3);
            let (c1, c2) = ((column + 1) % 3, (column + 2) % 3);
            m(r1, c1) * m(r2, c2) - m(r1, c2) * m(r2, c1)
        };
        for column in 0..3 {
            let mut inverse = [0.0f32; 4];
            for (row, value) in inverse.iter_mut().take(3).enumerate() {
                *value = (cofactor(column, row) / determinant) as f32;
            }
            put_vec(e, a[0] + 0x10 * column as u32, inverse);
        }
        Ret::default()
    });
    e.register_double(MATRIX3_GET_DETERMINANT, |e, a| {
        let columns = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[0] + offset));
        let c = |column: usize, row: usize| columns[column][row];
        let determinant = (c(1, 2) * c(0, 1) - c(0, 2) * c(1, 1)) * c(2, 0)
            + (c(0, 2) * c(2, 1) - c(2, 2) * c(0, 1)) * c(1, 0)
            + (c(2, 2) * c(1, 1) - c(1, 2) * c(2, 1)) * c(0, 0);
        put_vec(e, a[1], [determinant, 0.0, 0.0, 0.0]);
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    e.register_double(MATRIX3_SKEW_SYMMETRIC, |e, a| {
        let v = get_vec(e, a[1]);
        put_vec(e, a[0], [0.0, v[2], -v[1], 0.0]);
        put_vec(e, a[0] + 0x10, [-v[2], 0.0, v[0], 0.0]);
        put_vec(e, a[0] + 0x20, [v[1], -v[0], 0.0, 0.0]);
        Ret::default()
    });
    e.register_double(MATRIX3_SET_MUL, |e, a| {
        let first = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[1] + offset));
        let second = [0u32, 0x10, 0x20].map(|offset| get_vec(e, a[2] + offset));
        for (column, b) in second.iter().enumerate() {
            let sum = add(
                add(mul(splat(b[0]), first[0]), mul(splat(b[1]), first[1])),
                mul(splat(b[2]), first[2]),
            );
            put_vec(e, a[0] + 0x10 * column as u32, sum);
        }
        Ret::default()
    });
    e.register_double(MATRIX3_TRANSPOSE, |e, a| {
        for (low, high) in [(1u32, 4u32), (2, 8), (6, 9)] {
            let (first, second) = (a[0] + 4 * low, a[0] + 4 * high);
            let (x, y) = (e.mem.u32(first), e.mem.u32(second));
            e.mem.set_u32(first, y);
            e.mem.set_u32(second, x);
        }
        Ret::default()
    });
    e.register_double(MATRIX3_SUB, |e, a| {
        for column in 0..3u32 {
            let difference = sub(
                get_vec(e, a[0] + 0x10 * column),
                get_vec(e, a[1] + 0x10 * column),
            );
            put_vec(e, a[0] + 0x10 * column, difference);
        }
        Ret::default()
    });
    e.register_double(MATRIX3_ADD_SCALED, |e, a| {
        let scale = e.mem.f32(a[1]);
        for column in 0..3u32 {
            let sum = add(
                mul(splat(scale), get_vec(e, a[2] + 0x10 * column)),
                get_vec(e, a[0] + 0x10 * column),
            );
            put_vec(e, a[0] + 0x10 * column, sum);
        }
        Ret::default()
    });
    e.register_double(MATRIX3_DIAGONALIZE, |e, a| {
        let diagonal = [
            e.mem.f32(a[0]),
            e.mem.f32(a[0] + 0x14),
            e.mem.f32(a[0] + 0x28),
            0.0,
        ];
        put_vec(e, a[2], diagonal);
        for column in 0..3u32 {
            let mut identity = [0.0; 4];
            identity[column as usize] = 1.0;
            put_vec(e, a[1] + 0x10 * column, identity);
        }
        Ret::default()
    });

    e.register_double(MATRIX4_MUL_ASSIGN, |e, a| {
        let this = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[0] + offset));
        let other = [0u32, 0x10, 0x20, 0x30].map(|offset| get_vec(e, a[1] + offset));
        for row in 0..4 {
            let mut product = [0.0f32; 4];
            for (column, value) in product.iter_mut().enumerate() {
                *value = (0..4).map(|k| other[row][k] * this[k][column]).sum();
            }
            put_vec(e, a[0] + 0x10 * row as u32, product);
        }
        Ret::default()
    });
    e.register_double(MATRIX3_CHANGE_BASIS, |_, _| Ret::default());
    e.register_double(ROTATION_RENORMALIZE, |_, _| Ret::default());
    e.register_double(ROTATION_SET, |e, a| {
        for column in 0..3u32 {
            let mut identity = [0.0; 4];
            identity[column as usize] = 1.0;
            put_vec(e, a[0] + 0x10 * column, identity);
        }
        Ret::default()
    });
}

fn install_memory(e: &mut Engine) -> (Log, Log) {
    let reserves: Log = Rc::new(RefCell::new(Vec::new()));
    let frees: Log = Rc::new(RefCell::new(Vec::new()));
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x10, FREE_SLOT_DOUBLE);
    let allocator = e.mem.alloc(0x10);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    let free_log = Rc::clone(&frees);
    e.register_double(FREE_SLOT_DOUBLE, move |_, a| {
        free_log.borrow_mut().push((FREE_SLOT_DOUBLE, a.to_vec()));
        Ret::default()
    });
    let reserve_log = Rc::clone(&reserves);
    e.register_double(ARRAY_RESERVE, move |e, a| {
        reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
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
    (reserves, frees)
}

fn install_report(e: &mut Engine, answer: u32) -> Log {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    for address in [
        REPORT_BUILDER_CONSTRUCT,
        REPORT_BUILDER_TEXT,
        REPORT_BUILDER_NUMBER,
        REPORT_BUILDER_SIGNED_NUMBER,
        REPORT_BUILDER_DESTRUCT,
    ] {
        let log = Rc::clone(&log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
    }
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0xc, REPORT_SINK_DOUBLE);
    let sink = e.mem.alloc(0x10);
    e.mem.set_u32(sink, vtable);
    e.mem.set_u32(REPORT_SINK, sink);
    let sink_log = Rc::clone(&log);
    e.register_double(REPORT_SINK_DOUBLE, move |_, a| {
        sink_log.borrow_mut().push((REPORT_SINK_DOUBLE, a.to_vec()));
        Ret {
            eax: answer,
            ..Ret::default()
        }
    });
    log
}

fn install_support(e: &mut Engine) -> Log {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let build_log = Rc::clone(&log);
    e.register_double(SUPPORT_BUILD, move |e, a| {
        let (array, _) = (a[0], a[1]);
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        let mut words = vec![size];
        for word in 0..size * 4 {
            words.push(e.mem.u32(data + 4 * word));
        }
        build_log.borrow_mut().push((SUPPORT_BUILD, words));
        Ret::default()
    });
    let query_log = Rc::clone(&log);
    e.register_double(SUPPORT_QUERY, move |e, a| {
        let input = load_vec(e, a[1]);
        query_log.borrow_mut().push((
            SUPPORT_QUERY,
            [a.to_vec(), input.map(f32::to_bits).to_vec()].concat(),
        ));
        store_vec(e, a[2], input.map(|lane| lane * 2.0));
        Ret::default()
    });
    log
}

fn install_support_points(e: &mut Engine) {
    type Points = Rc<RefCell<Vec<[f32; 4]>>>;
    let points: Points = Rc::new(RefCell::new(Vec::new()));
    let built = Rc::clone(&points);
    e.register_double(SUPPORT_BUILD, move |e, a| {
        let size = e.mem.u32(a[0] + 4);
        let data = e.mem.u32(a[0]);
        *built.borrow_mut() = (0..size)
            .map(|index| get_vec(e, data + 16 * index))
            .collect();
        e.mem.set_u32(a[1] + 4, 1);
        Ret::default()
    });
    e.register_double(SUPPORT_QUERY, move |e, a| {
        let direction = get_vec(e, a[1]);
        let dot = |p: &[f32; 4]| p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2];
        let mut best = points.borrow()[0];
        for point in points.borrow().iter() {
            if dot(point) > dot(&best) {
                best = *point;
            }
        }
        put_vec(e, a[2], best);
        Ret::default()
    });
}

fn new_pool(e: &mut Engine) -> u32 {
    let pool = e.mem.alloc(0x14);
    e.mem.set_u32(pool + 8, 0x8000_0000);
    pool
}

fn owned_object(e: &mut Engine, copy: u32) -> (u32, Log) {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let delete_log = Rc::clone(&log);
    e.register_double(OBJECT_SLOT_DOUBLE, move |_, a| {
        delete_log
            .borrow_mut()
            .push((OBJECT_SLOT_DOUBLE, a.to_vec()));
        Ret::default()
    });
    let clone_log = Rc::clone(&log);
    e.register_double(OBJECT_CLONE_DOUBLE, move |_, a| {
        clone_log
            .borrow_mut()
            .push((OBJECT_CLONE_DOUBLE, a.to_vec()));
        Ret {
            eax: copy,
            ..Ret::default()
        }
    });
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable, OBJECT_SLOT_DOUBLE);
    e.mem.set_u32(vtable + 4, OBJECT_CLONE_DOUBLE);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, vtable);
    (object, log)
}

fn plane_at(e: &mut Engine, plane: [f32; 4]) -> u32 {
    let at = e.mem.alloc(0x10);
    put_vec(e, at, plane);
    at
}

fn plane_block(e: &mut Engine, planes: &[[f32; 4]]) -> u32 {
    let at = e.mem.alloc(16 * planes.len() as u32 + 16);
    for (index, plane) in planes.iter().enumerate() {
        put_vec(e, at + 16 * index as u32, *plane);
    }
    at
}

fn point_array(e: &mut Engine, points: &[[f32; 3]]) -> u32 {
    let data = aligned_points(e, points);
    let array = e.mem.alloc(8);
    e.mem.set_u32(array, data);
    e.mem.set_i32(array + 4, points.len() as i32);
    array
}

fn pool_block(e: &Engine, pool: u32, index: u32) -> u32 {
    e.mem.u32(e.mem.u32(pool) + 4 * index)
}

fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
    store_vec(e, at, v);
}

fn read_box(e: &Engine, at: u32) -> ([f32; 4], [f32; 4]) {
    (get_vec(e, at), get_vec(e, at + 0x10))
}

fn shrink_parameters(e: &mut Engine, mode: i32, limit: f32) -> u32 {
    let at = e.mem.alloc(8);
    e.mem.set_i32(at, mode);
    e.mem.set_f32(at + 4, limit);
    at
}

fn sorted(points: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let mut points = points.to_vec();
    points.sort_by(|a, b| a.partial_cmp(b).unwrap());
    points
}

fn strided_points(e: &mut Engine, points: &[[f32; 3]], stride: u32) -> u32 {
    let data = e.mem.alloc(stride * points.len() as u32 + 16);
    for (index, p) in points.iter().enumerate() {
        let at = data + stride * index as u32;
        for (lane, value) in p.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
    }
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source, data);
    e.mem.set_i32(source + 4, points.len() as i32);
    e.mem.set_u32(source + 8, stride);
    source
}

fn triangle_node(e: &mut Engine, keys: [[i32; 3]; 3], next: u32, links: [u32; 3]) -> u32 {
    let triangle = e.mem.alloc(0x50);
    e.mem.set_u32(triangle, next);
    for (corner, key) in keys.iter().enumerate() {
        let vertex = e.mem.alloc(0x40);
        for (axis, value) in key.iter().enumerate() {
            e.mem.set_i32(vertex + 0x20 + 4 * axis as u32, *value);
        }
        e.mem.set_u32(triangle + 8 + 4 * corner as u32, vertex);
        e.mem
            .set_u32(triangle + 0x14 + 4 * corner as u32, links[corner]);
    }
    triangle
}

fn triangle_nodes(e: &Engine, imp: u32) -> Vec<u32> {
    let mut nodes = Vec::new();
    let mut node = e.mem.u32(imp + 0x3c);
    while node != 0 {
        nodes.push(node);
        node = e.mem.u32(node);
    }
    nodes
}

fn vertex_list(e: &mut Engine, imp: u32, positions: &[[f32; 4]]) -> Vec<u32> {
    let nodes: Vec<u32> = positions.iter().map(|_| e.mem.alloc(0x30)).collect();
    for (index, position) in positions.iter().enumerate() {
        put_vec(e, nodes[index] + 0x10, *position);
        let next = nodes.get(index + 1).copied().unwrap_or(0);
        e.mem.set_u32(nodes[index], next);
    }
    e.mem
        .set_u32(imp + 0x24, nodes.first().copied().unwrap_or(0));
    e.mem.set_i32(imp + 0x28, positions.len() as i32);
    nodes
}

fn vertex_nodes(e: &Engine, imp: u32) -> Vec<u32> {
    let mut nodes = Vec::new();
    let mut node = e.mem.u32(imp + 0x24);
    while node != 0 {
        nodes.push(node);
        node = e.mem.u32(node);
    }
    nodes
}

fn vertex_positions(e: &Engine, imp: u32) -> Vec<[f32; 3]> {
    let positions: Vec<[f32; 3]> = vertex_nodes(e, imp)
        .iter()
        .map(|node| {
            let v = get_vec(e, node + 0x10);
            [v[0], v[1], v[2]]
        })
        .collect();
    sorted(&positions)
}

fn prepare_plane_accessors_report_missing_indices(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log = install_report(e, 0);
    let (hull, imp) = hull_with_impl(e);
    let planes = e.mem.alloc(0x40);
    e.mem.set_u32(imp + 0x54, planes);
    e.mem.set_i32(imp + 0x58, 7);
    e.mem.set_u8(imp + 0x1b5, 1);
    if stage == 0 {
        return args![hull].to_vec();
    }

    e.call(0x00d7_4f10, &args![hull]);
    if stage == 1 {
        return args![hull, 2i32].to_vec();
    }

    e.call(0x00d7_4fb0, &args![hull, 2i32]);

    e.mem.set_u8(imp + 0x1b5, 0);
    e.mem.set_u32(imp + 0x1b0, 0x55);
    if stage == 2 {
        return args![hull].to_vec();
    }

    e.call(0x00d7_4f10, &args![hull]);
    assert_report(&log, MESSAGE_NO_INDEX, 0x55, 0x79f9_d886, 0x148);
    log.borrow_mut().clear();
    args![hull, 3i32].to_vec()
}

fn prepare_mass_property_getters_read_floats_or_report(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log = install_report(e, 0);
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_f32(imp + 0x1a0, 2.5);
    e.mem.set_f32(imp + 0x1a4, 7.5);
    e.mem.set_u8(imp + 0x1b4, 1);
    if stage == 0 {
        return args![hull].to_vec();
    }

    e.call(0x00d7_52e0, &args![hull]);
    if stage == 1 {
        return args![hull].to_vec();
    }

    e.call(0x00d7_5390, &args![hull]);

    e.mem.set_u8(imp + 0x1b4, 0);
    e.mem.set_u32(imp + 0x1b0, 9);
    if stage == 2 {
        return args![hull].to_vec();
    }

    e.call(0x00d7_52e0, &args![hull]);
    assert_report(&log, MESSAGE_NO_MASS_PROPERTIES, 9, 0x79f9_d887, 0x14e);
    log.borrow_mut().clear();
    if stage == 3 {
        return args![hull].to_vec();
    }

    e.call(0x00d7_5390, &args![hull]);
    assert_report(&log, MESSAGE_NO_MASS_PROPERTIES, 9, 0x79f9_d887, 0x14e);

    e.mem.set_u32(imp + 0x1a0, 0x7f80_0001);
    args![hull].to_vec()
}

fn prepare_nearest_and_farthest_vertex_searches(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.mem.set_f32(ZERO_F32, 0.0);
    e.mem.set_u32(SEARCH_START_NEAREST, 0x7f7f_ffff);
    let (hull, imp) = hull_with_impl(e);
    vertex_list(
        e,
        imp,
        &[
            [10.0, 0.0, 0.0, 1.0],
            [1.0, 1.0, 0.0, 2.0],
            [-5.0, 0.0, 0.0, 3.0],
        ],
    );
    let query = e.mem.alloc(0x10);
    let out = e.mem.alloc(0x10);
    put_vec(e, query, [0.0, 0.0, 0.0, 9.0]);
    if stage == 0 {
        return args![hull, 0u32, query, out].to_vec();
    }

    e.call(0x00d7_5cb0, &args![hull, 0u32, query, out]);
    if stage == 1 {
        return args![hull, 0u32, query, out].to_vec();
    }

    e.call(0x00d7_5e30, &args![hull, 0u32, query, out]);

    e.mem.set_u32(imp + 0x24, 0);
    if stage == 2 {
        return args![hull, 0u32, query, out].to_vec();
    }

    e.call(0x00d7_5cb0, &args![hull, 0u32, query, out]);

    grid(e, imp, [0.0; 4], [1.0, 1.0, 1.0, 1.0]);
    let nodes = vertex_list(e, imp, &[[0.0; 4]; 3]);
    for (node, x) in nodes.iter().zip([7, 2, -4]) {
        e.mem.set_i32(node + 0x20, x);
    }
    put_vec(e, query, [1.0, 0.0, 0.0, 9.0]);
    if stage == 3 {
        return args![hull, 1u32, query, out].to_vec();
    }

    e.call(0x00d7_5cb0, &args![hull, 1u32, query, out]);
    if stage == 4 {
        return args![hull, 1u32, query, out].to_vec();
    }

    e.call(0x00d7_5e30, &args![hull, 1u32, query, out]);

    put_vec(e, query, [f32::NAN, 0.0, 0.0, 9.0]);
    args![hull, 1u32, query, out].to_vec()
}

fn prepare_mass_block_at_170_and_answer_block_addresses(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_u8(imp + 0x1b4, 1);
    if stage == 0 {
        return args![hull].to_vec();
    }

    e.call(0x00d7_5560, &args![hull]);
    args![hull].to_vec()
}

fn prepare_position_from_grid_cell_maps_grid_coordinates_to_a_position(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (hull, imp) = hull_with_impl(e);
    grid(e, imp, [10.0, 20.0, 30.0, 40.0], [0.5, 0.25, 2.0, 3.0]);
    let vertex = e.mem.alloc(0x30);
    e.mem.set_i32(vertex + 0x20, 4);
    e.mem.set_i32(vertex + 0x24, -8);
    e.mem.set_i32(vertex + 0x28, 5);
    let out = e.mem.alloc(0x10);
    args![hull, out, vertex].to_vec()
}

fn prepare_support_point_builds_the_support_structure_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (_reserves, _frees) = install_memory(e);
    let log = install_support(e);
    let (hull, imp) = hull_with_impl(e);
    vertex_list(e, imp, &[[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]]);
    let input = e.mem.alloc(0x10);
    let out = e.mem.alloc(0x10);
    put_vec(e, input, [1.0, 2.0, 3.0, 4.0]);
    if stage == 0 {
        return args![hull, input, out].to_vec();
    }

    e.call(0x00d7_6320, &args![hull, input, out]);

    {
        let calls = log.borrow();

        let _positions: Vec<f32> = calls[0].1[1..]
            .iter()
            .map(|bits| f32::from_bits(*bits))
            .collect();
    }

    e.mem.set_u32(imp + 0x64, 1);
    args![hull, input, out].to_vec()
}

fn prepare_support_point_keeps_a_non_owning_empty_array(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (_reserves, _frees) = install_memory(e);
    let _ = install_support(e);
    let (hull, _) = hull_with_impl(e);
    let input = e.mem.alloc(0x10);
    let out = e.mem.alloc(0x10);
    args![hull, input, out].to_vec()
}

fn prepare_support_functions_evaluate_the_plane_at_the_support_point(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_memory(e);
    let _ = install_support(e);
    e.mem.set_f32(ZERO_F32, 0.0);
    for lane in 0..4 {
        e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
    }
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_u32(imp + 0x64, 1);
    let plane = e.mem.alloc(0x10);
    put_vec(e, plane, [1.0, 2.0, 3.0, 5.0]);
    if stage == 0 {
        return args![hull, plane].to_vec();
    }

    e.call(0x00d7_68b0, &args![hull, plane]);
    args![hull, plane].to_vec()
}

fn prepare_start_edge_cursor_sets_the_cursor_and_advances_it_only_off_a_rising_edge(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let at = e.mem.alloc(8);

    let flat = triangle_node(e, [[0, 0, 0], [1, 0, 0], [2, 0, 0]], 0, [0x100; 3]);
    if stage == 0 {
        return args![at, flat, 0u32].to_vec();
    }

    let _ = e.call(0x00d7_d220, &args![at, flat, 0u32]).u32();

    let rising = triangle_node(e, [[3, 0, 0], [1, 0, 0], [2, 0, 0]], 0, [0x100; 3]);
    if stage == 1 {
        return args![at, rising, 0u32].to_vec();
    }

    e.call(0x00d7_d220, &args![at, rising, 0u32]);

    let free = triangle_node(e, [[3, 0, 0], [1, 0, 0], [2, 0, 0]], 0, [0; 3]);
    if stage == 2 {
        return args![at, free, 0u32].to_vec();
    }

    e.call(0x00d7_d220, &args![at, free, 0u32]);
    args![at, 0u32, 1u32].to_vec()
}

fn prepare_strided_plane_points_builds_a_strided_array_in_the_given_plane(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _imp) = fresh_hull(e);
    let config = config_words(e, 0, 1);
    let normal = e.mem.alloc(0x10);
    put_vec(e, normal, [0.0, 0.0, 1.0, 0.0]);
    let source = strided_points(e, &CUBE[..4], 12);
    if stage == 0 {
        return args![hull, source, normal, config].to_vec();
    }

    let _ = e
        .call(0x00d7_7380, &args![hull, source, normal, config])
        .i32();

    let _ = bench(e);
    let (hull, _imp) = fresh_hull(e);
    let config = config_words(e, 0, 1);
    let normal = e.mem.alloc(0x10);
    put_vec(e, normal, [0.0, 0.0, 1.0, 0.0]);
    let aligned = aligned_points(e, &CUBE[..4]);
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source, aligned);
    e.mem.set_i32(source + 4, 4);
    e.mem.set_u32(source + 8, 0x10);
    args![hull, source, normal, config].to_vec()
}

fn prepare_copy_mass_properties_copies_the_mass_property_block(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_u8(imp + 0x1b4, 1);
    for row in 0..5u32 {
        let at = imp + 0x120 + 0x10 * row;
        put_vec(e, at, [row as f32, 1.0, 2.0, 3.0]);
    }
    let matrix = e.mem.alloc(0x40);
    let vector = e.mem.alloc(0x10);
    args![hull, matrix, vector].to_vec()
}

fn prepare_mass_properties_of_a_cube(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    if stage == 0 {
        return args![imp].to_vec();
    }

    let _ = e.call(0x00d7_b600, &args![imp]).bool();

    assert_close(e.mem.f32(imp + 0x1a0), 1.0);
    assert_close(e.mem.f32(imp + 0x1a4), 6.0);
    assert_vec_close(get_vec(&e, imp + 0x150), [0.5, 0.5, 0.5, 0.0]);

    let diagonal = get_vec(&e, imp + 0x160);
    assert_vec_close(diagonal, [1.0 / 6.0, 1.0 / 6.0, 1.0 / 6.0, 0.0]);

    let first = get_vec(&e, imp + 0x170);
    assert_close(first[0], 1.0 / 6.0);

    assert_vec_close(get_vec(&e, imp + 0x120), [1.0, 0.0, 0.0, 0.0]);
    assert_vec_close(get_vec(&e, imp + 0x140), [0.0, 0.0, 1.0, 0.0]);

    e.mem.set_f32(imp + 0x1a0, 7.0);
    args![imp].to_vec()
}

fn prepare_mass_properties_of_a_box_scale_with_its_extents(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let slab: Vec<[f32; 3]> = CUBE
        .iter()
        .map(|p| [p[0] * 2.0, p[1], p[2] * 4.0])
        .collect();
    let (_, imp) = built_hull(e, &slab);
    args![imp].to_vec()
}

fn prepare_mass_properties_of_a_polygon_use_its_area_and_centre(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let square = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let at = aligned_points(e, &square);
    if stage == 0 {
        return args![imp, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 4i32, 0u32, 0u32]);
    args![imp].to_vec()
}

fn prepare_mass_properties_of_a_point_or_segment_are_empty(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &[[1.0, 2.0, 3.0]]);

    for row in 0..4u32 {
        put_vec(e, 0x0126_8370 + 0x10 * row, [row as f32 + 1.0; 4]);
    }
    args![imp].to_vec()
}

fn prepare_mass_properties_of_a_flat_solid_reset_the_rotation(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);

    put_vec(e, imp + 0x110, [1e-9, 1e-9, 1e-9, 0.0]);
    e.call_log = Some(Vec::new());
    args![imp].to_vec()
}

fn prepare_mass_properties_report_a_failed_diagonalization(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    e.register_double(MATRIX3_DIAGONALIZE, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    let _ = install_report(e, 0);
    e.mem.set_u32(imp + 0x1b0, 0x31);
    args![imp].to_vec()
}

fn prepare_decimate_with_containment_keeps_the_original_points_inside(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_hull, imp) = built_hull(e, &ICOSAHEDRON);
    if stage == 0 {
        return args![imp].to_vec();
    }

    e.call(0x00d7_b600, &args![imp]);
    args![imp, 8i32, 1u32].to_vec()
}

fn prepare_ensure_containment_grows_the_hull_to_hold_the_points(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    if stage == 0 {
        return args![imp].to_vec();
    }

    e.call(0x00d7_b600, &args![imp]);
    let points = point_array(e, &[[2.0, 0.5, 0.5], [0.5, 0.5, 0.5]]);
    if stage == 1 {
        return args![imp, points].to_vec();
    }

    e.call(0x00d8_27b0, &args![imp, points]);

    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for p in vertex_positions(&e, imp) {
        for lane in 0..3 {
            low[lane] = low[lane].min(p[lane]);
            high[lane] = high[lane].max(p[lane]);
        }
    }

    assert_close(e.mem.f32(imp + 0x1a0), 2.0);

    let (_, imp) = built_hull(e, &CUBE);
    let inside = point_array(e, &[[0.5, 0.5, 0.5]]);
    let _ = vertex_nodes(&e, imp);
    args![imp, inside].to_vec()
}

fn prepare_list_allocation_copies_and_links_vertices_and_triangles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);

    let list = new_pool(e);
    let vertex = e.mem.alloc(0x40);
    for word in 0..10u32 {
        e.mem.set_u32(vertex + 0x10 + 4 * word, 0x100 + word);
    }

    e.mem.set_u32(vertex + 0x2c, 0x7f80_0001);
    if stage == 0 {
        return args![list, vertex].to_vec();
    }

    let _ = e.call(0x00d7_ef20, &args![list, vertex]).u32();
    let _ = pool_block(&e, list, 0);

    if stage == 1 {
        return args![list, vertex].to_vec();
    }

    let _ = e.call(0x00d7_ef20, &args![list, vertex]).u32();

    let list = new_pool(e);
    let triangle = e.mem.alloc(0x50);
    for word in 0..16u32 {
        e.mem.set_u32(triangle + 8 + 4 * word, 0x200 + word);
    }
    args![list, triangle].to_vec()
}

fn prepare_hull_build_of_a_strided_array_copies_unpacked_points(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _imp) = fresh_hull(e);
    let config = config_words(e, 0, 1);
    let aligned = aligned_points(e, &CUBE);
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source, aligned);
    e.mem.set_i32(source + 4, 8);
    e.mem.set_u32(source + 8, 0x10);
    if stage == 0 {
        return args![hull, source, config].to_vec();
    }

    let _ = e.call(0x00d7_7200, &args![hull, source, config]).i32();

    let _ = bench(e);
    let (hull, _imp) = fresh_hull(e);
    let config = config_words(e, 0, 1);
    let source = strided_points(e, &CUBE, 12);
    args![hull, source, config].to_vec()
}

fn prepare_largest_plane_distance_is_the_largest_signed_distance_to_the_planes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_u32(NEGATIVE_FLOAT_MAX, 0xff7f_ffee);
    let planes = e.mem.alloc(0x20);
    put_vec(e, planes, [0.0, 1.0, 0.0, -2.0]);
    put_vec(e, planes + 0x10, [1.0, 0.0, 0.0, -1.0]);
    e.mem.set_u32(imp + 0x54, planes);
    e.mem.set_u8(imp + 0x1b5, 1);
    let point = e.mem.alloc(0x10);
    put_vec(e, point, [3.0, 5.0, 0.0, 7.0]);
    e.mem.set_i32(imp + 0x58, 2);
    if stage == 0 {
        return args![hull, point].to_vec();
    }

    e.call(0x00d7_5880, &args![hull, point]);

    e.mem.set_i32(imp + 0x58, 0);
    if stage == 1 {
        return args![hull, point].to_vec();
    }

    e.call(0x00d7_5880, &args![hull, point]);

    e.mem.set_i32(imp + 0x58, 2);
    put_vec(e, point, [f32::NAN, 5.0, 0.0, 7.0]);
    args![hull, point].to_vec()
}

fn prepare_split_of_a_cube_makes_two_halves(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let plane = plane_at(e, [1.0, 0.0, 0.0, -0.5]);
    let outs = e.mem.alloc(8);
    if stage == 0 {
        return args![imp, plane, outs, outs + 4, 1e-4f32.to_bits()].to_vec();
    }

    let _ = e
        .call(
            0x00d8_3430,
            &args![imp, plane, outs, outs + 4, 1e-4f32.to_bits()],
        )
        .u32();

    let (positive, negative) = (e.mem.u32(outs), e.mem.u32(outs + 4));
    assert_box(&e, positive, [0.5, 0.0, 0.0], [1.0, 1.0, 1.0]);
    assert_box(&e, negative, [0.0, 0.0, 0.0], [0.5, 1.0, 1.0]);
    for _hull in [positive, negative] {}

    let negative_only = e.mem.alloc(4);
    args![imp, plane, 0u32, negative_only, 1e-4f32.to_bits()].to_vec()
}

fn prepare_split_of_a_cube_with_a_nan_tolerance_still_splits(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let plane = plane_at(e, [1.0, 0.0, 0.0, -0.5]);
    let outs = e.mem.alloc(8);
    args![imp, plane, outs, outs + 4, f32::NAN.to_bits()].to_vec()
}

fn prepare_split_of_a_cube_by_a_plane_that_misses_it_or_touches_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let outs = e.mem.alloc(8);
    let tolerance = 1e-4f32.to_bits();

    let behind = plane_at(e, [1.0, 0.0, 0.0, -5.0]);
    if stage == 0 {
        return args![imp, behind, outs, outs + 4, tolerance].to_vec();
    }

    e.call(0x00d8_3430, &args![imp, behind, outs, outs + 4, tolerance]);

    let front = plane_at(e, [1.0, 0.0, 0.0, 5.0]);
    if stage == 1 {
        return args![imp, front, outs, outs + 4, tolerance].to_vec();
    }

    e.call(0x00d8_3430, &args![imp, front, outs, outs + 4, tolerance]);

    let face = plane_at(e, [1.0, 0.0, 0.0, 0.0]);
    if stage == 2 {
        return args![imp, face, outs, outs + 4, tolerance].to_vec();
    }

    e.call(0x00d8_3430, &args![imp, face, outs, outs + 4, tolerance]);
    let face = plane_at(e, [1.0, 0.0, 0.0, -1.0]);
    args![imp, face, outs, outs + 4, tolerance].to_vec()
}

fn prepare_split_of_a_polygon_cuts_the_edges(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let rectangle = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let at = aligned_points(e, &rectangle);
    if stage == 0 {
        return args![imp, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 4i32, 0u32, 0u32]);

    let plane = plane_at(e, [1.0, 0.0, 0.0, -1.0]);
    let outs = e.mem.alloc(8);
    if stage == 1 {
        return args![imp, plane, outs, outs + 4, 1e-4f32.to_bits()].to_vec();
    }

    let _ = e
        .call(
            0x00d8_3430,
            &args![imp, plane, outs, outs + 4, 1e-4f32.to_bits()],
        )
        .u32();

    let (first, second) = (e.mem.u32(outs), e.mem.u32(outs + 4));

    assert_box(&e, first, [1.0, 0.0, 0.0], [2.0, 2.0, 0.0]);
    assert_box(&e, second, [0.0, 0.0, 0.0], [1.0, 2.0, 0.0]);

    let behind = plane_at(e, [1.0, 0.0, 0.0, -5.0]);
    if stage == 2 {
        return args![imp, behind, outs, outs + 4, 1e-4f32.to_bits()].to_vec();
    }

    e.call(
        0x00d8_3430,
        &args![imp, behind, outs, outs + 4, 1e-4f32.to_bits()],
    );
    let front = plane_at(e, [1.0, 0.0, 0.0, 5.0]);
    args![imp, front, outs, outs + 4, 1e-4f32.to_bits()].to_vec()
}

fn prepare_split_of_other_dimensions_is_reported(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &[[1.0, 2.0, 3.0]]);
    let _ = install_report(e, 0);
    let plane = plane_at(e, [1.0, 0.0, 0.0, 0.0]);
    let outs = e.mem.alloc(8);
    e.mem.set_u32(outs, 0x1234);
    args![imp, plane, outs, outs + 4, 1e-4f32.to_bits()].to_vec()
}

fn prepare_fetch_planes_appends_every_plane(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (_reserves, _) = install_memory(e);
    install_report(e, 0);
    let (hull, imp) = hull_with_impl(e);
    let planes = e.mem.alloc(0x30);
    for plane in 0..3u32 {
        put_vec(e, planes + 0x10 * plane, [plane as f32, 1.0, 2.0, 3.0]);
    }
    e.mem.set_u32(imp + 0x54, planes);
    e.mem.set_i32(imp + 0x58, 3);
    e.mem.set_u8(imp + 0x1b5, 1);
    let array = e.mem.alloc(0x10);
    args![hull, array].to_vec()
}

fn prepare_release_clusters_deletes_its_clusters_and_leaves_the_pieces(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let points = point_array(e, &[[0.1, 0.5, 0.5], [0.9, 0.5, 0.5]]);
    let out = empty_array(e);
    args![hull, points, out, 0.2f32.to_bits()].to_vec()
}

fn prepare_cut_answers_whether_any_piece_lies_inside_the_cutter(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let (cutter, _) = box_hull(e, [0.25; 3], [0.75; 3]);
    let array = empty_array(e);
    if stage == 0 {
        return args![hull, cutter, array, 1e-4f32.to_bits()].to_vec();
    }

    let _ = e
        .call(0x00d7_9510, &args![hull, cutter, array, 1e-4f32.to_bits()])
        .bool();

    let (far, _) = box_hull(e, [5.0; 3], [6.0; 3]);
    args![hull, far, array, 1e-4f32.to_bits()].to_vec()
}

fn prepare_vertex_average_averages_the_vertex_positions_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.mem.set_f64(FLOAT_MAX_DOUBLE, f64::from(f32::MAX));
    let (_, imp) = hull_with_impl(e);
    vertex_list(
        e,
        imp,
        &[
            [1.0, 2.0, 3.0, 9.0],
            [3.0, 4.0, 5.0, 9.0],
            [5.0, 6.0, 7.0, 9.0],
            [7.0, 8.0, 9.0, 9.0],
        ],
    );
    e.mem.set_f32(imp + 0x7c, f32::MAX);
    if stage == 0 {
        return args![imp].to_vec();
    }

    e.call(0x00d7_a180, &args![imp]);

    put_vec(e, imp + 0x70, [1.0, 1.0, 1.0, 0.0]);
    if stage == 1 {
        return args![imp].to_vec();
    }

    e.call(0x00d7_a180, &args![imp]);

    e.mem.set_u32(imp + 0x24, 0);
    e.mem.set_i32(imp + 0x28, 0);
    put_vec(e, imp + 0x70, [7.0, 7.0, 7.0, f32::MAX]);
    args![imp].to_vec()
}

fn prepare_fetch_positions_appends_to_the_array_and_grows_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (reserves, _) = install_memory(e);
    let (hull, imp) = hull_with_impl(e);
    grid(e, imp, [1.0, 2.0, 3.0, 4.0], [10.0, 10.0, 10.0, 10.0]);
    let nodes = vertex_list(e, imp, &[[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]]);
    e.mem.set_i32(nodes[1] + 0x20, 1);
    e.mem.set_i32(nodes[1] + 0x24, 2);
    e.mem.set_i32(nodes[1] + 0x28, 3);

    let array = e.mem.alloc(0x10);
    let data = e.mem.alloc(0x10);
    put_vec(e, data, [9.0; 4]);
    e.mem.set_u32(array, data);
    e.mem.set_i32(array + 4, 1);
    e.mem.set_u32(array + 8, 0x8000_0001);
    if stage == 0 {
        return args![hull, 0u32, array].to_vec();
    }

    e.call(0x00d7_6120, &args![hull, 0u32, array]);

    let _ = reserves.borrow()[0].1.clone();

    let _ = e.mem.u32(array);

    let roomy = e.mem.alloc(0x10);
    let block = e.mem.alloc(0x40);
    e.mem.set_u32(roomy, block);
    e.mem.set_u32(roomy + 8, 4);
    reserves.borrow_mut().clear();
    args![hull, 1u32, roomy].to_vec()
}

fn prepare_centroid_averages_the_grid_positions_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);

    if stage == 0 {
        return args![imp].to_vec();
    }

    let _ = e.call(0x00d7_aa30, &args![imp]).u32();

    let centre = get_vec(&e, imp + 0x80);
    assert_vec_close(
        [centre[0], centre[1], centre[2], centre[3]],
        [0.5, 0.5, 0.5, 0.0],
    );

    put_vec(e, imp + 0x80, [9.0, 9.0, 9.0, 0.0]);
    if stage == 1 {
        return args![imp].to_vec();
    }

    e.call(0x00d7_aa30, &args![imp]);

    let (_, empty) = fresh_hull(e);
    args![empty].to_vec()
}

fn prepare_most_distant_vertex_finds_the_vertex_farthest_from_a_point(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let point = plane_at(e, [0.0, 0.0, 0.0, 1.0]);
    let out = e.mem.alloc(0x10);
    if stage == 0 {
        return args![imp, out, point].to_vec();
    }

    let _ = e.call(0x00d7_a350, &args![imp, out, point]).u32();

    let result = get_vec(&e, out);
    assert_close(result[0], 3.0);
    assert_close(result[1], 1.0);

    put_vec(e, point, [2.0, 2.0, 2.0, 0.0]);
    args![imp, out, point].to_vec()
}

fn prepare_vertex_in_cell_finds_a_vertex_in_the_grid_cell(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.mem.set_f64(GRID_MAX_DOUBLE, 8191.0);
    e.mem.set_f32(GRID_MAX_FLOAT, 8191.0);
    e.mem.set_f64(GRID_MIN_DOUBLE, -8192.0);
    e.mem.set_f32(GRID_MIN_FLOAT, -8192.0);
    e.mem.set_f32(GRID_ROUND_DOWN, -0.5);
    e.mem.set_f32(HALF_FLOAT, 0.5);
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let ftol_log = Rc::clone(&log);
    e.register_double(FTOL, move |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ftol_log.borrow_mut().push((FTOL, a.to_vec()));
        Ret {
            eax: value as i32 as u32,
            ..Ret::default()
        }
    });
    let (hull, imp) = hull_with_impl(e);
    put_vec(e, imp + 0xf0, [0.0; 4]);
    put_vec(e, imp + 0x100, [1.0; 4]);
    let nodes = vertex_list(e, imp, &[[0.0; 4]; 2]);
    for (node, (x, y)) in nodes.iter().zip([(8, 8), (3, 5)]) {
        e.mem.set_i32(node + 0x20, x);
        e.mem.set_i32(node + 0x24, y);
    }
    let point = e.mem.alloc(0x10);
    put_vec(e, point, [3.2, 4.7, 9.9, 0.0]);
    if stage == 0 {
        return args![hull, point].to_vec();
    }

    e.call(0x00d7_5fc0, &args![hull, point]);

    let converted: Vec<f64> = log
        .borrow()
        .iter()
        .map(|(_, a)| f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32))
        .collect();

    assert_close(converted[0] as f32, 3.7);
    assert_close(converted[1] as f32, 5.2);
    assert_close(converted[2] as f32, 10.4);

    put_vec(e, point, [3.2, 6.0, 0.0, 0.0]);
    if stage == 1 {
        return args![hull, point].to_vec();
    }

    e.call(0x00d7_5fc0, &args![hull, point]);
    e.mem.set_i32(nodes[0] + 0x20, -2);
    e.mem.set_i32(nodes[0] + 0x24, 8191);
    put_vec(e, point, [-2.4, 9000.0, 0.0, 0.0]);
    if stage == 2 {
        return args![hull, point].to_vec();
    }

    e.call(0x00d7_5fc0, &args![hull, point]);
    e.mem.set_i32(nodes[0] + 0x20, -8192);
    e.mem.set_i32(nodes[0] + 0x24, 4);
    put_vec(e, point, [-9000.0, 3.5, 0.0, 0.0]);
    if stage == 3 {
        return args![hull, point].to_vec();
    }

    e.call(0x00d7_5fc0, &args![hull, point]);

    e.mem.set_u32(imp + 0x24, 0);
    args![hull, point].to_vec()
}

fn prepare_extreme_transformed_vertex_finds_the_transformed_vertex_farthest_along_a_direction(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let matrix = e.mem.alloc(0x40);

    put_vec(e, matrix, [2.0, 0.0, 0.0, 0.0]);
    put_vec(e, matrix + 0x10, [0.0, 1.0, 0.0, 0.0]);
    put_vec(e, matrix + 0x20, [0.0, 0.0, 1.0, 0.0]);
    put_vec(e, matrix + 0x30, [0.0, 1.0, 0.0, 1.0]);
    let direction = plane_at(e, [1.0, 1.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x10);
    if stage == 0 {
        return args![imp, matrix, direction, out].to_vec();
    }

    e.call(0x00d7_a0b0, &args![imp, matrix, direction, out]);
    let got = get_vec(&e, out);
    assert_vec_close([got[0], got[1], got[3], 0.0], [2.0, 2.0, 1.0, 0.0]);

    let (_, empty) = fresh_hull(e);
    put_vec(e, out, [7.0; 4]);
    args![empty, matrix, direction, out].to_vec()
}

fn prepare_largest_inner_split_finds_the_split_with_the_largest_inner_part(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let (other, _) = box_hull(e, [0.5, 0.0, 0.0], [1.5, 1.0, 1.0]);
    let (check, _log) = check_object(e, 1);
    let (merged, part) = (e.mem.alloc(4), e.mem.alloc(4));
    args![hull, other, check, merged, part].to_vec()
}

fn prepare_largest_inner_split_without_a_counting_split_answers_minus_one(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let (other, _) = box_hull(e, [0.5, 0.0, 0.0], [1.5, 1.0, 1.0]);

    let (check, _log) = check_object(e, 0);
    let (merged, part) = (e.mem.alloc(4), e.mem.alloc(4));
    e.mem.set_u32(merged, 0x99);
    e.mem.set_u32(part, 0x99);
    args![hull, other, check, merged, part].to_vec()
}

fn prepare_triangle_plane_builds_the_plane_of_a_triangle(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.mem.set_f32(ZERO_F32, 0.0);
    e.mem.set_f32(THREE_F32, 3.0);
    e.mem.set_f32(HALF_F32, 0.5);
    e.mem.set_u32(ZERO_VECTOR, 0);
    let (hull, _) = hull_with_impl(e);
    let triangle = e.mem.alloc(0x20);
    let vertices: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x30)).collect();
    for (index, vertex) in vertices.iter().enumerate() {
        e.mem.set_u32(triangle + 8 + 4 * index as u32, *vertex);
    }
    let out = e.mem.alloc(0x10);
    put_vec(e, vertices[0] + 0x10, [0.0, 0.0, 2.0, 0.0]);
    put_vec(e, vertices[1] + 0x10, [3.0, 0.0, 2.0, 0.0]);
    put_vec(e, vertices[2] + 0x10, [0.0, 4.0, 2.0, 0.0]);
    if stage == 0 {
        return args![hull, out, triangle].to_vec();
    }

    let _ = e.call(0x00d7_5b80, &args![hull, out, triangle]).u32();

    assert_vec_close(get_vec(&e, out), [0.0, 0.0, 1.0, -2.0]);

    put_vec(e, vertices[1] + 0x10, [0.0, 0.0, 2.0, 0.0]);
    args![hull, out, triangle].to_vec()
}

fn prepare_directional_width_is_the_width_of_the_hull_along_a_direction(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [1.0, 1.0, 0.0, 0.0]);
    let (low, high) = (e.mem.alloc(8), e.mem.alloc(8));
    if stage == 0 {
        return args![imp, direction, low, high].to_vec();
    }

    let width = e.call(0x00d7_c610, &args![imp, direction, low, high]).f32();
    assert_close(width, 2.0);
    assert_close(e.mem.f32(high), 2.0);
    assert_close(e.mem.f32(low), 0.0);

    put_vec(e, direction, [0.0, 0.0, 2.0, 0.0]);
    args![imp, direction, low, high].to_vec()
}

fn prepare_simplified_hull_finds_a_simplified_copy_within_the_tolerance(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, imp) = built_hull(e, &ICOSAHEDRON);
    e.call(0x00d7_62f0, &args![hull]);
    let volume = e.mem.f32(imp + 0x1a0);
    if stage == 0 {
        return args![hull, 0.3f32.to_bits(), 0u32].to_vec();
    }

    let copy = e
        .call(0x00d7_8b90, &args![hull, 0.3f32.to_bits(), 0u32])
        .u32();

    let copied = e.mem.u32(copy + 8);

    let _ = e.mem.i32(copied + 0x28);

    e.call(0x00d7_62f0, &args![copy]);
    let _ = (e.mem.f32(copied + 0x1a0) - volume).abs() / volume;

    let (flat, _) = built_hull(e, &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
    args![flat, 0.3f32.to_bits(), 0u32].to_vec()
}

fn prepare_edge_cursor_stops_on_a_canonical_edge(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);

    let flat = triangle_node(e, [[0, 0, 0], [1, 0, 0], [2, 0, 0]], 0, [0; 3]);
    let at = cursor(e, flat, 0);
    if stage == 0 {
        return args![at].to_vec();
    }

    e.call(0x00d7_c970, &args![at]);

    let stairs = triangle_node(e, [[0, 0, 0], [2, 0, 0], [1, 0, 0]], 0, [0, 0x100, 0]);
    let at = cursor(e, stairs, 0);
    if stage == 1 {
        return args![at].to_vec();
    }

    e.call(0x00d7_c970, &args![at]);

    let tagged = triangle_node(e, [[0, 0, 0], [2, 0, 0], [1, 0, 0]], 0, [0, 3, 0]);
    let at = cursor(e, tagged, 0);
    if stage == 2 {
        return args![at].to_vec();
    }

    e.call(0x00d7_c970, &args![at]);

    let at = cursor(e, 0, 2);
    args![at].to_vec()
}

fn prepare_edge_cursor_moves_on_to_the_next_triangle(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);

    let second = triangle_node(e, [[0, 0, 0], [1, 0, 0], [2, 0, 0]], 0, [0; 3]);
    let first = triangle_node(
        e,
        [[1, 0, 0], [3, 0, 0], [2, 0, 0]],
        second,
        [0x100, 0x100, 0x100],
    );
    let at = cursor(e, first, 0);
    if stage == 0 {
        return args![at].to_vec();
    }

    e.call(0x00d7_c970, &args![at]);

    let last = triangle_node(
        e,
        [[1, 0, 0], [3, 0, 0], [2, 0, 0]],
        0,
        [0x100, 0x100, 0x100],
    );
    let at = cursor(e, last, 0);
    args![at].to_vec()
}

fn prepare_sort_extent_axes_orders_the_rows_by_extent_and_normalises_them(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_memory(e);
    install_support(e);
    e.mem.set_f32(ZERO_F32, 0.0);
    e.mem.set_u32(ZERO_VECTOR, 0);
    e.register_double(X87_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    for lane in 0..4 {
        e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
    }
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_u8(imp + 0x1b4, 1);
    e.mem.set_u32(imp + 0x64, 1);
    put_vec(e, imp + 0x120, [1.0, 0.0, 0.0, 7.0]);
    put_vec(e, imp + 0x130, [0.0, 3.0, 0.0, 7.0]);
    put_vec(e, imp + 0x140, [0.0, 0.0, 2.0, 7.0]);
    put_vec(e, imp + 0x150, [1.0, 1.0, 1.0, 5.0]);
    let out = e.mem.alloc(0x30);
    args![hull, out].to_vec()
}

fn prepare_implementation_reset_returns_to_the_initial_state(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    put_vec(e, imp + 0xe0, [0.0, 0.0, 1.0, 5.0]);
    e.mem.set_u8(imp + 0x1b4, 1);
    e.mem.set_u32(imp + 0x1ac, 9);
    e.mem.set_u32(imp + 0x1a0, 0x3f80_0000);

    for row in 0..4u32 {
        put_vec(e, 0x0126_8370 + 0x10 * row, [row as f32 + 1.0; 4]);
    }
    if stage == 0 {
        return args![imp, 1u32].to_vec();
    }

    e.call(0x00d7_ac40, &args![imp, 1u32]);

    for _offset in [0x58, 0x4c, 0x64, 0x1ac, 0x1a0, 0x1a4] {}

    let _ = f32::from_bits(0x7f7f_ffee);
    let _ = f32::from_bits(0xff7f_ffee);

    for _row in 0..4u32 {}

    for _offset in [0xd0, 0xf0, 0x100, 0x110, 0x160] {}

    args![imp, 0u32].to_vec()
}

fn prepare_direction_scale_matrix_builds_the_scaling_matrix_along_a_direction(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let vector = e.mem.alloc(0x10);
    let out = e.mem.alloc(0x40);
    put_vec(e, vector, [0.6, 0.0, 0.8, 2.0]);
    for word in 0..16 {
        e.mem.set_u32(out + 4 * word, 0xdead_beef);
    }
    args![vector, 3.0f32, out].to_vec()
}

fn prepare_minkowski_sum_builds_the_hull_of_sums_of_points(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let first = strided_points(e, &CUBE, 12);
    let second = strided_points(e, &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]], 12);
    let scale = e.mem.alloc(4);
    e.mem.set_f32(scale, 2.0);
    if stage == 0 {
        return args![first, second, scale].to_vec();
    }

    let hull = e.call(0x00d7_8ca0, &args![first, second, scale]).u32();

    assert_box(&e, hull, [0.0; 3], [3.0, 1.0, 1.0]);

    let flat = strided_points(e, &CUBE[..4], 12);
    let point = strided_points(e, &[[0.0, 0.0, 0.0]], 12);
    if stage == 1 {
        return args![flat, point, scale].to_vec();
    }

    let _ = e.call(0x00d7_8ca0, &args![flat, point, scale]).u32();

    let none = strided_points(e, &[], 12);
    args![none, point, scale].to_vec()
}

fn prepare_splitting_into_pieces_halves_each_piece_per_round(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 8, 0x8000_0000);
    if stage == 0 {
        return args![hull, 1i32, array, 1e-4f32.to_bits()].to_vec();
    }

    e.call(0x00d7_90d0, &args![hull, 1i32, array, 1e-4f32.to_bits()]);

    let pieces: Vec<u32> = (0..2)
        .map(|i| e.mem.u32(e.mem.u32(array) + 4 * i))
        .collect();

    let mut volumes = Vec::new();
    for piece in &pieces {
        e.call(0x00d7_62f0, &args![*piece]);
        volumes.push(e.mem.f32(e.mem.u32(piece + 8) + 0x1a0));
    }
    assert_close(volumes[0] + volumes[1], 1.0);
    assert_close(volumes[0], 0.5);
    if stage == 1 {
        return args![hull, 2i32, array, 1e-4f32.to_bits()].to_vec();
    }

    e.call(0x00d7_90d0, &args![hull, 2i32, array, 1e-4f32.to_bits()]);
    args![hull, 0i32, array, 1e-4f32.to_bits()].to_vec()
}

fn prepare_furthest_triangle_plane_finds_the_triangle_plane_the_point_is_furthest_in_front_of(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let matrix = e.mem.alloc(0x40);
    for (row, vector) in [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
    .iter()
    .enumerate()
    {
        put_vec(e, matrix + 0x10 * row as u32, *vector);
    }
    let points = e.mem.alloc(8);
    let data = e.mem.alloc(0x20);
    put_vec(e, data, [0.5, 0.5, 0.5, 1.0]);
    put_vec(e, data + 0x10, [2.0, 0.5, 0.5, 1.0]);
    e.mem.set_u32(points, data);
    e.mem.set_u32(points + 4, 2);
    let out = e.mem.alloc(0x10);
    if stage == 0 {
        return args![imp, points, matrix, out].to_vec();
    }

    let _ = e.call(0x00d7_a810, &args![imp, points, matrix, out]).f32();

    let plane = get_vec(&e, out);
    assert_vec_close([plane[0], plane[1], plane[2], 0.0], [1.0, 0.0, 0.0, 0.0]);

    e.mem.set_i32(points + 4, 1);
    put_vec(e, out, [9.0; 4]);
    args![imp, points, matrix, out].to_vec()
}

fn prepare_build_from_planes_intersects_every_triple(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _imp) = fresh_hull(e);
    let config = config_words(e, 0, 1);
    let planes = plane_block(e, &BOX_PLANES);
    args![hull, planes, 6i32, config].to_vec()
}

fn prepare_build_from_planes_with_too_few_vertices_fails(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = fresh_hull(e);
    let config = config_words(e, 0, 1);

    let planes = plane_block(e, &[BOX_PLANES[0], BOX_PLANES[2], BOX_PLANES[4]]);
    if stage == 0 {
        return args![hull, planes, 3i32, config].to_vec();
    }

    e.call(0x00d7_74a0, &args![hull, planes, 3i32, config]);

    let planes = plane_block(e, &BOX_PLANES[..2]);
    args![hull, planes, 2i32, config].to_vec()
}

fn prepare_build_from_planes_in_a_plane_makes_a_polygon(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _imp) = fresh_hull(e);
    let config = config_words(e, 0, 1);
    let planes = plane_block(e, &BOX_PLANES[..4]);
    let third = e.mem.alloc(0x10);
    put_vec(e, third, [0.0, 0.0, 1.0, 0.0]);
    if stage == 0 {
        return args![hull, planes, 4i32, third, config].to_vec();
    }

    let _ = e
        .call(0x00d7_7840, &args![hull, planes, 4i32, third, config])
        .i32();

    let two = plane_block(e, &BOX_PLANES[..2]);
    args![hull, two, 2i32, third, config].to_vec()
}

fn prepare_classify_plane_classifies_the_vertices_against_a_plane(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let plane = plane_at(e, [1.0, 0.0, 0.0, -0.25]);
    let counts = e.mem.alloc(8);
    let range = e.mem.alloc(8);
    if stage == 0 {
        return args![imp, plane, 1e-4f32.to_bits(), counts, range].to_vec();
    }

    let _answer = e
        .call(
            0x00d7_a200,
            &args![imp, plane, 1e-4f32.to_bits(), counts, range],
        )
        .u32();

    assert_close(e.mem.f32(range), -0.25);
    assert_close(e.mem.f32(range + 4), 0.75);

    for node in vertex_nodes(&e, imp) {
        let p = get_vec(&e, node + 0x10);
        assert_close(e.mem.f32(node + 0x2c), p[0] - 0.25);
    }

    let touching = plane_at(e, [1.0, 0.0, 0.0, 0.0]);
    if stage == 1 {
        return args![imp, touching, 1e-4f32.to_bits(), counts, 0u32].to_vec();
    }

    let _ = e
        .call(
            0x00d7_a200,
            &args![imp, touching, 1e-4f32.to_bits(), counts, 0u32],
        )
        .u32();

    let nodes = vertex_nodes(&e, imp);
    let _ = nodes.iter().filter(|n| e.mem.u32(*n + 0x2c) == 0).count();

    let behind = plane_at(e, [1.0, 0.0, 0.0, -5.0]);
    if stage == 2 {
        return args![imp, behind, 1e-4f32.to_bits(), counts, range].to_vec();
    }

    e.call(
        0x00d7_a200,
        &args![imp, behind, 1e-4f32.to_bits(), counts, range],
    );
    args![imp, behind, 100.0f32.to_bits(), counts, range].to_vec()
}

fn prepare_oriented_rectangle_of_a_cube_is_the_cube(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let sizes = e.mem.alloc(0x10);
    let frame = e.mem.alloc(0x40);
    args![imp, sizes, frame].to_vec()
}

fn prepare_oriented_rectangle_of_a_polygon_searches_along_the_normal(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let rectangle = [
        [0.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [4.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let at = aligned_points(e, &rectangle);
    if stage == 0 {
        return args![imp, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 4i32, 0u32, 0u32]);

    let sizes = e.mem.alloc(0x10);
    let frame = e.mem.alloc(0x40);
    args![imp, sizes, frame].to_vec()
}

fn prepare_random_samples_lie_inside_the_hull(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let generator = e.mem.alloc(0x10);
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 8, 0x8000_0000);
    if stage == 0 {
        return args![hull, generator, 6i32, array].to_vec();
    }

    e.call(0x00d7_6fa0, &args![hull, generator, 6i32, array]);

    let data = e.mem.u32(array);
    for sample in 0..6u32 {
        let _ = get_vec(&e, data + 16 * sample);
        for _lane in 0..3 {}
    }
    args![hull, generator, 0i32, array].to_vec()
}

fn prepare_random_samples_give_up_with_a_report_when_nothing_fits(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (hull, imp) = built_hull(e, &CUBE);

    for plane in 0..6u32 {
        let at = e.mem.u32(imp + 0x54) + 16 * plane;
        put_vec(e, at, [0.0, 0.0, 0.0, 1.0]);
    }
    let _ = install_report(e, 0);
    let generator = e.mem.alloc(0x10);
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 8, 0x8000_0000);
    args![hull, generator, 2i32, array].to_vec()
}

fn prepare_best_projection_plane_by_dimension(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    e.register_double(X87_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    let (hull, imp) = hull_with_impl(e);
    let out = e.mem.alloc(0x10);
    put_vec(e, out, [9.0; 4]);

    e.mem.set_i32(imp + 0x1a8, 0);
    if stage == 0 {
        return args![hull, out].to_vec();
    }

    e.call(0x00d7_6d90, &args![hull, out]);

    e.mem.set_i32(imp + 0x1a8, 2);
    put_vec(e, imp + 0xe0, [1.0, 2.0, 3.0, 4.0]);
    if stage == 1 {
        return args![hull, out].to_vec();
    }

    e.call(0x00d7_6d90, &args![hull, out]);

    e.mem.set_i32(imp + 0x1a8, 1);
    put_vec(e, imp + 0xd0, [0.0, 3.0, 4.0, 0.0]);
    if stage == 2 {
        return args![hull, out].to_vec();
    }

    e.call(0x00d7_6d90, &args![hull, out]);
    assert_vec_close(get_vec(&e, out), [0.0, 0.8, -0.6, 0.0]);

    put_vec(e, imp + 0xd0, [5.0, 3.0, 1.0, 0.0]);
    if stage == 3 {
        return args![hull, out].to_vec();
    }

    e.call(0x00d7_6d90, &args![hull, out]);
    let norm = 34.0f32.sqrt();
    assert_vec_close(get_vec(&e, out), [3.0 / norm, -5.0 / norm, 0.0, 0.0]);

    put_vec(e, imp + 0xd0, [5.0, 3.0, 9.0, 0.0]);
    if stage == 4 {
        return args![hull, out].to_vec();
    }

    e.call(0x00d7_6d90, &args![hull, out]);
    let norm = 106.0f32.sqrt();
    assert_vec_close(get_vec(&e, out), [9.0 / norm, 0.0, -5.0 / norm, 0.0]);

    put_vec(e, imp + 0xd0, [2.0, 4.0, 6.0, 0.0]);
    args![hull, out].to_vec()
}

fn prepare_segment_clip_finds_the_parameters_where_it_crosses_the_planes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (first, second) = (e.mem.alloc(4), e.mem.alloc(4));
    let limit = 100.0f32.to_bits();
    let (start, end) = (
        plane_at(e, [-1.0, 0.5, 0.5, 1.0]),
        plane_at(e, [3.0, 0.5, 0.5, 1.0]),
    );

    let imp = implementation_with_planes(e, &[[1.0, 0.0, 0.0, -1.0]]);
    if stage == 0 {
        return args![imp, start, end, first, second, limit].to_vec();
    }

    let imp = implementation_with_planes(e, &[[-1.0, 0.0, 0.0, 0.0]]);
    if stage == 1 {
        return args![imp, start, end, first, second, limit].to_vec();
    }

    let (start, end) = (
        plane_at(e, [3.0, 0.5, 0.5, 1.0]),
        plane_at(e, [4.0, 0.5, 0.5, 1.0]),
    );
    let imp = implementation_with_planes(e, &[[1.0, 0.0, 0.0, -1.0]]);
    if stage == 2 {
        return args![imp, start, end, first, second, 0.5f32.to_bits()].to_vec();
    }

    let (start, end) = (
        plane_at(e, [0.25, 0.5, 0.5, 1.0]),
        plane_at(e, [0.75, 0.5, 0.5, 1.0]),
    );
    if stage == 3 {
        return args![imp, start, end, first, second, limit].to_vec();
    }

    let none = implementation_with_planes(e, &[]);
    args![none, start, end, first, second, limit].to_vec()
}

fn prepare_plane_merging_adds_a_plane_for_every_sharp_edge(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let out = empty_array(e);
    if stage == 0 {
        return args![imp, 0.5f32.to_bits(), out].to_vec();
    }

    e.call(0x00d7_caa0, &args![imp, 0.5f32.to_bits(), out]);

    let planes = e.mem.u32(out);
    let positions = vertex_positions(&e, imp);
    for index in 0..12 {
        let plane = get_vec(&e, planes + 16 * index);
        let length = (plane[0] * plane[0] + plane[1] * plane[1] + plane[2] * plane[2]).sqrt();
        assert_close(length, 1.0);

        let first = e.mem.u32(imp + 0x24);
        let at = get_vec(&e, first + 0x10);
        let _ = plane[0] * at[0] + plane[1] * at[1] + plane[2] * at[2] + plane[3];

        let _ = &positions;
    }

    e.mem.set_u8(imp + 0xd, 1);
    let tight = empty_array(e);
    if stage == 1 {
        return args![imp, 0.5f32.to_bits(), tight].to_vec();
    }

    e.call(0x00d7_caa0, &args![imp, 0.5f32.to_bits(), tight]);

    for index in 0..12 {
        let plane = get_vec(&e, e.mem.u32(tight) + 16 * index);
        let _distances: Vec<f32> = positions
            .iter()
            .map(|p| plane[0] * p[0] + plane[1] * p[1] + plane[2] * p[2] + plane[3])
            .collect();
    }

    let none = empty_array(e);
    args![imp, (-0.5f32).to_bits(), none].to_vec()
}

fn prepare_plane_merging_needs_indices_and_a_solid(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let out = empty_array(e);

    e.mem.set_i32(imp + 0x1a8, 2);
    args![imp, 0.5f32.to_bits(), out].to_vec()
}

fn prepare_cutting_by_several_cutters_leaves_what_is_outside_all_of_them(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = box_hull(e, [0.0; 3], [3.0, 1.0, 1.0]);

    let (first, _) = box_hull(e, [-1.0, -1.0, -1.0], [1.0, 2.0, 2.0]);
    let (second, _) = box_hull(e, [2.0, -1.0, -1.0], [4.0, 2.0, 2.0]);
    let cutters = e.mem.alloc(0x10);
    let data = e.mem.alloc(8);
    e.mem.set_u32(data, first);
    e.mem.set_u32(data + 4, second);
    e.mem.set_u32(cutters, data);
    e.mem.set_u32(cutters + 4, 2);
    e.mem.set_u32(cutters + 8, 2);
    let out = empty_array(e);
    if stage == 0 {
        return args![hull, cutters, out, 1e-4f32.to_bits()].to_vec();
    }

    let _ = e
        .call(0x00d7_9580, &args![hull, cutters, out, 1e-4f32.to_bits()])
        .bool();

    let pieces = array_hulls(&e, out);

    assert_box(&e, pieces[0], [1.0, 0.0, 0.0], [2.0, 1.0, 1.0]);

    let (big, _) = box_hull(e, [-5.0; 3], [5.0; 3]);
    e.mem.set_u32(data, big);
    e.mem.set_u32(cutters + 4, 1);
    let out = empty_array(e);
    args![hull, cutters, out, 1e-4f32.to_bits()].to_vec()
}

fn prepare_combine_hulls_builds_the_hull_of_several_hulls_and_merges_their_owned_objects(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (first, _) = box_hull(e, [0.0; 3], [1.0; 3]);
    let (second, _) = box_hull(e, [2.0, 0.0, 0.0], [3.0, 1.0, 1.0]);
    let hulls = e.mem.alloc(8);
    e.mem.set_u32(hulls, first);
    e.mem.set_u32(hulls + 4, second);
    if stage == 0 {
        return args![0u32, hulls, 2i32].to_vec();
    }

    let union = e.call(0x00d7_8ea0, &args![0u32, hulls, 2i32]).u32();

    assert_box(&e, union, [0.0; 3], [3.0, 1.0, 1.0]);

    let (object_one, log_one) = owned_object(e, 0x6000);
    e.mem.set_u32(first + 0x10, object_one);
    let added = e.mem.alloc(0x10);
    e.mem.set_u32(added, e.mem.u32(object_one));
    e.mem.set_u32(second + 0x10, added);

    let clone = e.mem.alloc(0x10);
    let vtable = e.mem.alloc(0x10);
    const ADD_SLOT_DOUBLE: u32 = 0x0900_0050;
    let adds: Log = Rc::new(RefCell::new(Vec::new()));
    let add_log = Rc::clone(&adds);
    e.register_double(ADD_SLOT_DOUBLE, move |_, a| {
        add_log.borrow_mut().push((ADD_SLOT_DOUBLE, a.to_vec()));
        Ret::default()
    });
    e.mem.set_u32(vtable + 8, ADD_SLOT_DOUBLE);
    e.mem.set_u32(clone, vtable);
    let clone_log = Rc::clone(&log_one);
    e.register_double(OBJECT_CLONE_DOUBLE, move |_, a| {
        clone_log
            .borrow_mut()
            .push((OBJECT_CLONE_DOUBLE, a.to_vec()));
        Ret {
            eax: clone,
            ..Ret::default()
        }
    });
    if stage == 1 {
        return args![0u32, hulls, 2i32].to_vec();
    }

    let _ = e.call(0x00d7_8ea0, &args![0u32, hulls, 2i32]).u32();

    if stage == 2 {
        return args![0u32, hulls, 0i32].to_vec();
    }

    e.call(0x00d7_8ea0, &args![0u32, hulls, 0i32]);

    let _ = bench(e);
    let (empty, _) = fresh_hull(e);
    let hulls = e.mem.alloc(4);
    e.mem.set_u32(hulls, empty);
    args![0u32, hulls, 1i32].to_vec()
}

fn prepare_edge_length_total_by_dimension(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);

    let triangles = triangle_nodes(&e, imp);
    let saved: Vec<u32> = triangles.iter().map(|t| e.mem.u32(t + 0x38)).collect();
    for triangle in &triangles {
        e.mem.set_u32(triangle + 0x38, 0xffff_ffff);
    }
    if stage == 0 {
        return args![imp].to_vec();
    }

    let all = e.call(0x00d7_cf00, &args![imp]).f32();
    assert_close(all, 12.0 + 6.0 * 2.0f32.sqrt());

    for (triangle, number) in triangles.iter().zip(&saved) {
        e.mem.set_u32(triangle + 0x38, *number);
    }
    if stage == 1 {
        return args![imp].to_vec();
    }

    assert_close(e.call(0x00d7_cf00, &args![imp]).f32(), 12.0);

    let (_, square) = fresh_hull(e);
    e.mem.set_u8(square, 1);
    let at = aligned_points(
        e,
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 3.0, 0.0],
            [0.0, 3.0, 0.0],
        ],
    );
    if stage == 2 {
        return args![square, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![square, at, 4i32, 0u32, 0u32]);
    if stage == 3 {
        return args![square].to_vec();
    }

    assert_close(e.call(0x00d7_cf00, &args![square]).f32(), 10.0);
    let (_, segment) = built_hull(e, &[[0.0, 0.0, 0.0], [3.0, 4.0, 0.0]]);
    if stage == 4 {
        return args![segment].to_vec();
    }

    assert_close(e.call(0x00d7_cf00, &args![segment]).f32(), 5.0);
    let (_, point) = built_hull(e, &[[1.0, 1.0, 1.0]]);
    args![point].to_vec()
}

fn prepare_cutting_a_hull_by_the_planes_of_another_keeps_the_inside_apart(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let (cutter, _) = box_hull(e, [0.25; 3], [0.75; 3]);
    let slot = e.mem.alloc(4);
    let array = empty_array(e);
    e.mem.set_u32(slot, 0x77);
    if stage == 0 {
        return args![hull, cutter, slot, array, 1e-4f32.to_bits()].to_vec();
    }

    e.call(
        0x00d7_9250,
        &args![hull, cutter, slot, array, 1e-4f32.to_bits()],
    );

    assert_box(&e, e.mem.u32(slot), [0.25; 3], [0.75; 3]);
    let outside = array_hulls(&e, array);

    for piece in &outside {
        let (_low, _high) = hull_box(&e, *piece);
    }
    if stage == 1 {
        return args![hull, cutter, 0u32, 0u32, 1e-4f32.to_bits()].to_vec();
    }

    e.call(
        0x00d7_9250,
        &args![hull, cutter, 0u32, 0u32, 1e-4f32.to_bits()],
    );

    let (far, _) = box_hull(e, [5.0; 3], [6.0; 3]);
    args![hull, far, slot, array, 1e-4f32.to_bits()].to_vec()
}

fn prepare_cached_bounding_box_builds_and_caches_the_box_of_the_positions(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    box_constants(e);
    let (hull, imp) = hull_with_impl(e);
    vertex_list(
        e,
        imp,
        &[
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 2.0, 3.0, 0.0],
            [-1.0, 5.0, 0.0, 0.0],
        ],
    );
    let out = e.mem.alloc(0x20);
    if stage == 0 {
        return args![hull, out, 0u32, 1.0f32, 0.0f32].to_vec();
    }

    e.call(0x00d7_5920, &args![hull, out, 0u32, 1.0f32, 0.0f32]);
    let _ = ([-1.0, 0.0, 0.0, 0.0], [1.0, 5.0, 3.0, 0.0]);

    put_vec(e, imp + 0x90, [0.0; 4]);
    put_vec(e, imp + 0xa0, [1.0, 1.0, 1.0, 1.0]);
    args![hull, out, 0u32, 1.0f32, -1.0f32].to_vec()
}

fn prepare_cached_bounding_box_rescales_and_pads_the_box(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    box_constants(e);
    let (hull, imp) = hull_with_impl(e);

    put_vec(e, imp + 0x90, [0.0, 0.0, 0.0, 0.0]);
    put_vec(e, imp + 0xa0, [2.0, 4.0, 6.0, 0.0]);
    let out = e.mem.alloc(0x20);
    if stage == 0 {
        return args![hull, out, 0u32, 2.0f32, 0.0f32].to_vec();
    }

    e.call(0x00d7_5920, &args![hull, out, 0u32, 2.0f32, 0.0f32]);
    if stage == 1 {
        return args![hull, out, 0u32, 1.0f32, 1.0f32].to_vec();
    }

    e.call(0x00d7_5920, &args![hull, out, 0u32, 1.0f32, 1.0f32]);
    let step = 0.5 * (4.0f32 + 16.0 + 36.0).sqrt();
    let (low, high) = read_box(&e, out);
    assert_vec_close(low, [-step, -step, -step, 0.0]);
    assert_vec_close(high, [2.0 + step, 4.0 + step, 6.0 + step, 0.0]);
    args![hull, out, 0u32, 0.5f32, 1.0f32].to_vec()
}

fn prepare_cached_bounding_box_builds_the_box_of_the_grid_positions(e: &mut Engine) -> Vec<u32> {
    engine(e);
    box_constants(e);
    let (hull, imp) = hull_with_impl(e);
    grid(e, imp, [100.0, 0.0, 0.0, 0.0], [2.0, 1.0, 1.0, 1.0]);
    let nodes = vertex_list(e, imp, &[[0.0; 4]; 3]);
    for (node, coordinates) in nodes.iter().zip([[1, 1, 1], [5, -2, 3], [3, 0, -4]]) {
        for (lane, value) in coordinates.iter().enumerate() {
            e.mem.set_i32(node + 0x20 + 4 * lane as u32, *value);
        }
    }
    let out = e.mem.alloc(0x20);
    args![hull, out, 1u32, 1.0f32, 0.0f32].to_vec()
}

fn prepare_clear_horizon_removes_the_triangles_a_point_sees(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);

    let point = e.mem.alloc(0x30);
    e.mem.set_i32(point + 0x20, 20000);
    e.mem.set_i32(point + 0x24, 0);
    e.mem.set_i32(point + 0x28, 0);
    e.mem.set_u32(imp + 0x1ac, 1);
    let visible: Vec<u32> = triangle_nodes(&e, imp)
        .into_iter()
        .filter(|t| {
            (0..3).all(|c| {
                let v = e.mem.u32(t + 8 + 4 * c);
                e.mem.i32(v + 0x20) == 8191
            })
        })
        .collect();

    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, visible[0]);
    e.mem.set_u32(edge + 4, 0);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![imp, point, edge, out].to_vec();
    }

    e.call(0x00d7_c3e0, &args![imp, point, edge, out]);

    let remaining = triangle_nodes(&e, imp);

    let _ = remaining
        .iter()
        .map(|t| (0..3).filter(|c| e.mem.u32(t + 0x14 + 4 * c) == 0).count())
        .sum::<usize>();

    let _ = e.mem.i32(imp + 0x40);
    e.mem.set_u32(edge, 0);
    args![imp, point, edge, out].to_vec()
}

fn prepare_clear_horizon_stops_at_a_triangle_the_point_does_not_see(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let point = e.mem.alloc(0x30);

    e.mem.set_u32(imp + 0x1ac, 1);
    let first = triangle_nodes(&e, imp)[0];
    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, first);
    e.mem.set_u32(edge + 4, 2);
    let out = e.mem.alloc(8);
    args![imp, point, edge, out].to_vec()
}

fn prepare_build_of_a_cube_makes_a_solid_with_indices(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    install_counter(e);
    let block = e.mem.alloc(0x14);
    let hull = e.call(0x00d7_6ca0, &args![block]).u32();
    let imp = e.mem.u32(hull + 8);
    let points = aligned_points(e, &CUBE);
    args![imp, points, 8i32, 0u32, 0u32].to_vec()
}

fn prepare_build_of_a_tetrahedron_with_the_unit_grid(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);

    e.mem.set_u8(imp + 0xc, 1);
    let points: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [0.0, 10.0, 0.0],
        [0.0, 0.0, 10.0],
    ];
    let at = aligned_points(e, &points);
    args![imp, at, 4i32, 0u32, 0u32].to_vec()
}

fn prepare_build_of_a_square_is_a_polygon_without_its_inner_point(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let square = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.5, 0.5, 0.0],
    ];

    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let at = aligned_points(e, &square);
    args![imp, at, 5i32, 0u32, 0u32].to_vec()
}

fn prepare_build_of_no_points_only_resets(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let points = aligned_points(e, &CUBE);
    args![imp, points, 0i32, 0u32, 0u32].to_vec()
}

fn prepare_build_copies_unaligned_points_to_an_aligned_array(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    let aligned = aligned_points(e, &CUBE);

    let raw = e.mem.alloc(16 * 8 + 32);
    let unaligned = ((raw + 15) & !15) + 8;
    for word in 0..32 {
        let value = e.mem.u32(aligned + 4 * word);
        e.mem.set_u32(unaligned + 4 * word, value);
    }
    args![imp, unaligned, 8i32, 0u32, 0u32].to_vec()
}

fn prepare_build_takes_the_grid_of_another_implementation(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    let source = e.mem.alloc(0x1c0);
    put_vec(e, source + 0xf0, [0.5, 0.5, 0.5, 0.0]);
    put_vec(e, source + 0x100, [100.0, 100.0, 100.0, 0.0]);
    put_vec(e, source + 0x110, [0.01, 0.01, 0.01, 0.0]);
    let points = aligned_points(e, &CUBE);
    args![imp, points, 8i32, 0u32, source].to_vec()
}

fn prepare_build_keeping_the_normal_makes_a_polygon_in_that_plane(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    put_vec(e, imp + 0xe0, [0.0, 0.0, 1.0, 0.0]);
    let points = aligned_points(e, &CUBE[..4]);
    args![imp, points, 4i32, 1u32, 0u32].to_vec()
}

fn prepare_build_of_coplanar_points_falls_back_to_a_polygon_or_fails(e: &mut Engine) -> Vec<u32> {
    let square = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];

    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let at = aligned_points(e, &square);
    args![imp, at, 4i32, 0u32, 0u32].to_vec()
}

fn prepare_shrinking_the_planes_of_a_polygon_uses_the_third_plane(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let square = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let at = aligned_points(e, &square);
    if stage == 0 {
        return args![imp, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 4i32, 0u32, 0u32]);

    let params = shrink_parameters(e, 1, 0.0);
    args![hull, (-0.5f32).to_bits(), params].to_vec()
}

fn prepare_build_indices_makes_the_planes_of_a_solid(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);

    e.mem.set_u8(imp + 9, 0);
    let at = aligned_points(e, &CUBE);
    if stage == 0 {
        return args![imp, at, 8i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 8i32, 0u32, 0u32]);
    if stage == 1 {
        return args![imp].to_vec();
    }

    e.call(0x00d7_d2a0, &args![imp]);

    assert_planes_cover_the_hull(&e, imp, 6);

    let _numbers: Vec<u32> = vertex_nodes(&e, imp)
        .iter()
        .map(|n| e.mem.u32(n + 0x34))
        .collect();

    let _ = e.mem.u32(imp + 0x54);
    args![imp].to_vec()
}

fn prepare_build_indices_merges_nearly_coplanar_triangles(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, _imp) = built_hull(e, &bumped_cube());

    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    e.mem.set_f32(imp + 4, 1.5);
    let at = aligned_points(e, &bumped_cube());
    args![imp, at, 14i32, 0u32, 0u32].to_vec()
}

fn prepare_build_indices_of_a_polygon_makes_one_plane_per_edge(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let at = aligned_points(
        e,
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ],
    );
    args![imp, at, 4i32, 0u32, 0u32].to_vec()
}

fn prepare_indexed_faces_of_a_polygon_are_one_face_of_all_the_vertices(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let at = aligned_points(
        e,
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ],
    );
    if stage == 0 {
        return args![imp, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 4i32, 0u32, 0u32]);
    let (faces, indices) = (empty_array(e), empty_array(e));
    args![imp, faces, indices, 0u32, 0u32].to_vec()
}

fn prepare_expanding_a_polygon_makes_a_prism(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (hull, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let at = aligned_points(
        e,
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ],
    );
    if stage == 0 {
        return args![imp, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 4i32, 0u32, 0u32]);
    if stage == 1 {
        return args![hull, 0.5f32.to_bits()].to_vec();
    }

    let _ = e.call(0x00d7_7be0, &args![hull, 0.5f32.to_bits()]).bool();

    assert_box(&e, hull, [0.0, 0.0, -0.5], [2.0, 2.0, 0.5]);

    let (hull, imp) = fresh_hull(e);
    e.mem.set_u8(imp, 1);
    let at = aligned_points(
        e,
        &[
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ],
    );
    if stage == 2 {
        return args![imp, at, 4i32, 0u32, 0u32].to_vec();
    }

    e.call(0x00d8_1510, &args![imp, at, 4i32, 0u32, 0u32]);
    args![hull, 0.0f32.to_bits()].to_vec()
}

fn prepare_shrinking_the_planes_moves_every_face_inwards(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _imp) = built_hull(e, &CUBE);
    let params = shrink_parameters(e, 1, 0.0);
    args![hull, (-0.1f32).to_bits(), params].to_vec()
}

fn prepare_shrinking_the_vertices_pulls_the_far_ones_towards_the_centre(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);

    let params = shrink_parameters(e, 0, 0.5);
    if stage == 0 {
        return args![hull, (-0.2f32).to_bits(), params].to_vec();
    }

    e.call(0x00d7_8720, &args![hull, (-0.2f32).to_bits(), params]);
    let half = 0.5 * (0.866_025_4 - 0.2) / 0.866_025_4;
    assert_box(&e, hull, [0.5 - half; 3], [0.5 + half; 3]);

    let (hull, _) = built_hull(e, &CUBE);
    let params = shrink_parameters(e, 0, 2.0);
    if stage == 1 {
        return args![hull, (-0.2f32).to_bits(), params].to_vec();
    }

    e.call(0x00d7_8720, &args![hull, (-0.2f32).to_bits(), params]);
    assert_box(&e, hull, [0.0; 3], [1.0; 3]);

    let params = shrink_parameters(e, 5, 0.0);
    args![hull, 0.0f32.to_bits(), params].to_vec()
}

fn prepare_implementation_clone_copies_the_hull_and_relinks_the_triangles(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    e.mem.set_u32(imp, 0x11);
    e.mem.set_u32(imp + 8, 0x22);
    put_vec(e, imp + 0xd0, [1.0, 2.0, 3.0, 4.0]);
    e.mem.set_u8(imp + 0x1b4, 1);
    e.mem.set_u32(imp + 0x1a0, 0x7fc0_0000);
    assert_links_are_symmetric(&e, imp);
    args![imp].to_vec()
}

fn prepare_smallest_rectangle_finds_the_smallest_rectangle_along_a_direction(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = bench(e);
    let slab: Vec<[f32; 3]> = CUBE
        .iter()
        .map(|p| [p[0] * 4.0, p[1], p[2] * 2.0])
        .collect();
    let (_, imp) = built_hull(e, &slab);
    let direction = e.mem.alloc(0x10);

    put_vec(e, direction, [0.0, 1.0, 0.0, 0.0]);
    let sizes = e.mem.alloc(0x10);
    let frame = e.mem.alloc(0x40);
    args![imp, direction, sizes, frame].to_vec()
}

fn prepare_clustering_cuts_the_hull_into_cells_around_far_apart_points(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let points = point_array(e, &[[0.1, 0.5, 0.5], [0.9, 0.5, 0.5], [0.12, 0.5, 0.5]]);
    let out = empty_array(e);
    args![hull, points, out, 0.2f32.to_bits()].to_vec()
}

fn prepare_clustering_with_one_centre_keeps_the_whole_hull(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = built_hull(e, &CUBE);
    let points = point_array(e, &[[0.5, 0.5, 0.5]]);
    let out = empty_array(e);
    if stage == 0 {
        return args![hull, points, out, 0.1f32.to_bits()].to_vec();
    }

    e.call(0x00d7_9ab0, &args![hull, points, out, 0.1f32.to_bits()]);
    let cells = array_hulls(&e, out);

    assert_box(&e, cells[0], [0.0; 3], [1.0; 3]);

    let none = point_array(e, &[]);
    let out = empty_array(e);
    args![hull, none, out, 0.1f32.to_bits()].to_vec()
}

fn prepare_generate_geometry_of_a_polygon_is_a_fan(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (_reserves, _frees) = install_memory(e);
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_i32(imp + 0x1a8, 2);
    grid(e, imp, [1.0, 0.0, 0.0, 0.0], [2.0, 1.0, 1.0, 1.0]);
    let nodes = vertex_list(
        e,
        imp,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [4.0, 0.0, 0.0, 1.0],
            [4.0, 4.0, 0.0, 1.0],
        ],
    );
    e.mem.set_i32(nodes[1] + 0x20, 3);
    let geometry = e.mem.alloc(0x18);

    let old = e.mem.alloc(0x20);
    e.mem.set_u32(geometry, old);
    e.mem.set_i32(geometry + 4, 2);
    e.mem.set_u32(geometry + 8, 2);
    e.mem.set_u32(geometry + 0x14, 0x8000_0000);
    if stage == 0 {
        return args![hull, 0u32, geometry].to_vec();
    }

    e.call(0x00d7_6410, &args![hull, 0u32, geometry]);

    let _ = e.mem.u32(geometry);

    let triangles = e.mem.u32(geometry + 0xc);
    let _words: Vec<u32> = [0, 1, 2, 4, 5, 6]
        .iter()
        .map(|w| e.mem.u32(triangles + 4 * w))
        .collect();

    let again = e.mem.alloc(0x18);
    e.mem.set_u32(again + 0x14, 0x8000_0000);
    e.mem.set_u32(again + 8, 0x8000_0000);
    args![hull, 1u32, again].to_vec()
}

fn prepare_generate_geometry_of_a_solid_maps_vertices_to_indices(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_memory(e);
    let pairs = install_map(e);
    let (hull, imp) = hull_with_impl(e);
    e.mem.set_i32(imp + 0x1a8, 3);
    let nodes = vertex_list(
        e,
        imp,
        &[
            [0.0, 0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0, 1.0],
        ],
    );

    let triangle = e.mem.alloc(0x20);
    e.mem.set_u32(triangle + 8, nodes[2]);
    e.mem.set_u32(triangle + 0xc, nodes[0]);
    e.mem.set_u32(triangle + 0x10, nodes[1]);
    e.mem.set_u32(imp + 0x3c, triangle);
    e.mem.set_i32(imp + 0x40, 1);
    let geometry = e.mem.alloc(0x18);
    let old = e.mem.alloc(0x10);
    e.mem.set_u32(geometry, old);
    e.mem.set_i32(geometry + 4, 1);
    e.mem.set_u32(geometry + 8, 1);
    e.mem.set_u32(geometry + 0x14, 0x8000_0000);
    if stage == 0 {
        return args![hull, 0u32, geometry].to_vec();
    }

    e.call(0x00d7_6410, &args![hull, 0u32, geometry]);

    let _ = e.mem.u32(geometry);

    let triangles = e.mem.u32(geometry + 0xc);
    let _words: Vec<u32> = (0..4).map(|w| e.mem.u32(triangles + 4 * w)).collect();

    pairs.borrow_mut().remove(&nodes[0]);
    let second = e.mem.alloc(0x18);
    e.mem.set_u32(second + 0x14, 0x8000_0000);
    e.mem.set_u32(second + 8, 0x8000_0000);

    e.mem.set_u32(imp + 0x24, 0);
    e.mem.set_i32(imp + 0x28, 0);
    pairs.borrow_mut().clear();
    if stage == 1 {
        return args![hull, 0u32, second].to_vec();
    }

    e.call(0x00d7_6410, &args![hull, 0u32, second]);
    let triangles = e.mem.u32(second + 0xc);
    let _words: Vec<u32> = (0..4).map(|w| e.mem.u32(triangles + 4 * w)).collect();

    e.mem.set_i32(imp + 0x1a8, 1);
    let untouched = e.mem.alloc(0x18);
    args![hull, 0u32, untouched].to_vec()
}

fn prepare_simplify_decimates_removes_thin_triangles_and_merges_faces(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
    let parameters = e.mem.alloc(0x20);
    e.mem.set_i32(parameters, 4);
    if stage == 0 {
        return args![imp, parameters].to_vec();
    }

    e.call(0x00d8_3f30, &args![imp, parameters]);

    let _ = bench(e);
    let (_, imp) = built_hull(e, &ICOSAHEDRON);
    let parameters = e.mem.alloc(0x20);
    e.mem.set_i32(parameters, 8);
    if stage == 1 {
        return args![imp, parameters].to_vec();
    }

    e.call(0x00d8_3f30, &args![imp, parameters]);

    let _ = bench(e);
    let (_, imp) = built_hull(e, &ICOSAHEDRON);
    let parameters = e.mem.alloc(0x20);
    e.mem.set_f32(parameters + 8, 1.8);
    if stage == 2 {
        return args![imp, parameters].to_vec();
    }

    e.call(0x00d8_3f30, &args![imp, parameters]);
    let _ = e.mem.i32(imp + 0x28);

    let _ = bench(e);
    let (_, imp) = built_hull(e, &bumped_cube());

    let parameters = e.mem.alloc(0x20);
    e.mem.set_u8(parameters + 0x10, 1);
    args![imp, parameters].to_vec()
}

fn prepare_decimate_removes_the_lightest_vertices_down_to_the_target(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &ICOSAHEDRON);
    if stage == 0 {
        return args![imp, 9i32, 0u32].to_vec();
    }

    let _ = e.call(0x00d8_2ad0, &args![imp, 9i32, 0u32]).bool();

    for _position in vertex_positions(&e, imp) {}
    if stage == 1 {
        return args![imp, 20i32, 0u32].to_vec();
    }

    e.call(0x00d8_2ad0, &args![imp, 20i32, 0u32]);
    args![imp, 1i32, 0u32].to_vec()
}

fn prepare_decimate_reports_a_hull_that_is_not_a_solid(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let _ = install_report(e, 0);

    e.mem.set_i32(imp + 0x1a8, 2);
    args![imp, 7i32, 0u32].to_vec()
}

fn prepare_expanding_a_solid_moves_its_vertices_out_along_the_planes(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _imp) = built_hull(e, &CUBE);
    e.call(0x00d7_62f0, &args![hull]);
    args![hull, 0.2f32.to_bits()].to_vec()
}

fn prepare_expanding_a_segment_or_a_point_makes_a_small_solid(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _imp) = built_hull(e, &[[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]]);
    if stage == 0 {
        return args![hull, 1.0f32.to_bits()].to_vec();
    }

    e.call(0x00d7_7be0, &args![hull, 1.0f32.to_bits()]);

    let (_low, _high) = hull_box(&e, hull);

    let _ = bench(e);
    let (hull, _imp) = built_hull(e, &[[1.0, 2.0, 3.0]]);
    args![hull, 1.0f32.to_bits()].to_vec()
}

fn prepare_expanding_an_empty_hull_reports_the_dimension(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (hull, _) = fresh_hull(e);
    let _ = install_report(e, 0);
    args![hull, 1.0f32.to_bits()].to_vec()
}

fn prepare_indexed_faces_of_a_cube_are_six_quadrilaterals(e: &mut Engine, stage: u32) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    let (faces, indices) = (empty_array(e), empty_array(e));
    if stage == 0 {
        return args![imp, faces, indices, 0u32, 0u32].to_vec();
    }

    let _ = e
        .call(0x00d7_df60, &args![imp, faces, indices, 0u32, 0u32])
        .i32();

    let outlines = faces_of(&e, imp, faces, indices);

    for outline in &outlines {
        let _ = (0..3).any(|axis| outline.iter().all(|p| p[axis] == outline[0][axis]));

        let mut distinct = outline.clone();
        distinct.sort_by(|a, b| a.partial_cmp(b).unwrap());
        distinct.dedup();
    }

    let (reordered_faces, reordered_indices) = (empty_array(e), empty_array(e));
    args![imp, reordered_faces, reordered_indices, 0u32, 1u32].to_vec()
}

fn prepare_indexed_faces_ignore_the_vertices_inside_a_face(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &bumped_cube());
    let (faces, indices) = (empty_array(e), empty_array(e));
    args![imp, faces, indices, 0u32, 0u32].to_vec()
}

fn prepare_indexed_faces_can_answer_the_ids_stored_in_the_vertices(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let (_, imp) = built_hull(e, &CUBE);
    for (number, node) in vertex_nodes(&e, imp).iter().enumerate() {
        e.mem
            .set_u32(node + 0x1c, 0x3f00_0000 | (100 + number as u32));
    }
    let (faces, indices) = (empty_array(e), empty_array(e));
    args![imp, faces, indices, 1u32, 0u32].to_vec()
}

fn prepare_flush_pending_builds_the_solid_from_the_pending_points(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let imp = implementation_with_pending(
        e,
        &[
            [0, 0, 0],
            [100, 0, 0],
            [0, 100, 0],
            [0, 0, 100],
            [10, 10, 10],
            [100, 100, 100],
        ],
    );
    args![imp].to_vec()
}

fn prepare_flush_pending_of_coplanar_points_finds_no_solid(e: &mut Engine) -> Vec<u32> {
    let _ = bench(e);
    let imp = implementation_with_pending(
        e,
        &[
            [0, 0, 0],
            [100, 0, 0],
            [0, 100, 0],
            [100, 100, 0],
            [50, 50, 0],
        ],
    );
    args![imp].to_vec()
}

fn prepare_flush_pending_with_fewer_than_four_points_is_an_internal_error(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = bench(e);
    let imp = implementation_with_pending(e, &[[0, 0, 0], [100, 0, 0], [0, 100, 0]]);
    let _ = install_report(e, 0);
    args![imp].to_vec()
}

#[test]
fn hull_plane_count() {
    Diff::new(entry!(
        0x00d7_4f10,
        convex_hulls::plane_count(Ptr<HkgpConvexHull>) -> i32
    ))
    .goes_by_address(HULL_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_plane_accessors_report_missing_indices(e, 0),
        1 => prepare_plane_accessors_report_missing_indices(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_get_volume() {
    Diff::new(entry!(
        0x00d7_52e0,
        convex_hulls::get_volume(Ptr<HkgpConvexHull>) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mass_property_getters_read_floats_or_report(e, 0),
        1 => prepare_mass_property_getters_read_floats_or_report(e, 2),
        2 => prepare_mass_property_getters_read_floats_or_report(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_get_surface_area() {
    Diff::new(entry!(
        0x00d7_5390,
        convex_hulls::get_surface_area(Ptr<HkgpConvexHull>) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mass_property_getters_read_floats_or_report(e, 1),
        1 => prepare_mass_property_getters_read_floats_or_report(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_farthest_vertex() {
    Diff::new(entry!(
        0x00d7_5e30,
        convex_hulls::farthest_vertex(Ptr<HkgpConvexHull>, u32, Ptr, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_nearest_and_farthest_vertex_searches(e, 1),
        1 => prepare_nearest_and_farthest_vertex_searches(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_nearest_vertex() {
    Diff::new(entry!(
        0x00d7_5cb0,
        convex_hulls::nearest_vertex(Ptr<HkgpConvexHull>, u32, Ptr, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_nearest_and_farthest_vertex_searches(e, 0),
        1 => prepare_nearest_and_farthest_vertex_searches(e, 2),
        2 => prepare_nearest_and_farthest_vertex_searches(e, 3),
        3 => prepare_nearest_and_farthest_vertex_searches(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_mass_block_at_170() {
    Diff::new(entry!(
        0x00d7_5560,
        convex_hulls::mass_block_at_170(Ptr<HkgpConvexHull>) -> u32
    ))
    .goes_by_address(HULL_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mass_block_at_170_and_answer_block_addresses(e, 0))
    .run()
    .assert_same();
}

#[test]
fn hull_mass_block_at_150() {
    Diff::new(entry!(
        0x00d7_5600,
        convex_hulls::mass_block_at_150(Ptr<HkgpConvexHull>) -> u32
    ))
    .goes_by_address(HULL_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mass_block_at_170_and_answer_block_addresses(e, 1))
    .run()
    .assert_same();
}

#[test]
fn hull_position_from_grid_cell() {
    Diff::new(entry!(
        0x00d7_4e80,
        convex_hulls::position_from_grid_cell(Ptr<HkgpConvexHull>, Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_position_from_grid_cell_maps_grid_coordinates_to_a_position(e))
    .run()
    .assert_same();
}

#[test]
fn hull_plane_at_index() {
    Diff::new(entry!(
        0x00d7_4fb0,
        convex_hulls::plane_at_index(Ptr<HkgpConvexHull>, i32) -> u32
    ))
    .goes_by_address(HULL_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_plane_accessors_report_missing_indices(e, 1),
        1 => prepare_plane_accessors_report_missing_indices(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_support_point() {
    Diff::new(entry!(
        0x00d7_6320,
        convex_hulls::support_point(Ptr<HkgpConvexHull>, Ptr, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_support_point_builds_the_support_structure_once(e, 0),
        1 => prepare_support_point_builds_the_support_structure_once(e, 1),
        2 => prepare_support_point_keeps_a_non_owning_empty_array(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_upper_support_distance() {
    Diff::new(entry!(
        0x00d7_68b0,
        convex_hulls::upper_support_distance(Ptr<HkgpConvexHull>, Ptr) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_6320])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_support_functions_evaluate_the_plane_at_the_support_point(e, 0))
    .run()
    .assert_same();
}

#[test]
fn hull_start_edge_cursor() {
    Diff::new(entry!(0x00d7_d220, convex_hulls::start_edge_cursor(Ptr, u32, u32) -> Ptr))
        .goes_by_address(HULL_CALLS)
        .translation_calls_plainly(&[0x00d7_c970])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_start_edge_cursor_sets_the_cursor_and_advances_it_only_off_a_rising_edge(
                e, 0,
            ),
            1 => prepare_start_edge_cursor_sets_the_cursor_and_advances_it_only_off_a_rising_edge(
                e, 1,
            ),
            2 => prepare_start_edge_cursor_sets_the_cursor_and_advances_it_only_off_a_rising_edge(
                e, 2,
            ),
            3 => prepare_start_edge_cursor_sets_the_cursor_and_advances_it_only_off_a_rising_edge(
                e, 3,
            ),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn hull_strided_plane_points() {
    Diff::new(entry!(
        0x00d7_7380,
        convex_hulls::strided_plane_points(Ptr<HkgpConvexHull>, Ptr, Ptr, Ptr) -> i32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_7320])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_strided_plane_points_builds_a_strided_array_in_the_given_plane(e, 0),
        1 => prepare_strided_plane_points_builds_a_strided_array_in_the_given_plane(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_copy_mass_properties() {
    Diff::new(entry!(
        0x00d7_5490,
        convex_hulls::copy_mass_properties(Ptr<HkgpConvexHull>, Ptr, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_copy_mass_properties_copies_the_mass_property_block(e))
    .run()
    .assert_same();
}

#[test]
fn hull_impl_build_mass_properties() {
    Diff::new(entry!(
        0x00d7_b600,
        convex_hulls::impl_build_mass_properties(Ptr<HkgpConvexHullImpl>) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_aa30])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mass_properties_of_a_cube(e, 0),
        1 => prepare_mass_properties_of_a_cube(e, 1),
        2 => prepare_mass_properties_of_a_box_scale_with_its_extents(e),
        3 => prepare_mass_properties_of_a_polygon_use_its_area_and_centre(e, 1),
        4 => prepare_mass_properties_of_a_point_or_segment_are_empty(e),
        5 => prepare_mass_properties_of_a_flat_solid_reset_the_rotation(e),
        6 => prepare_mass_properties_report_a_failed_diagonalization(e),
        7 => prepare_decimate_with_containment_keeps_the_original_points_inside(e, 0),
        8 => prepare_ensure_containment_grows_the_hull_to_hold_the_points(e, 0),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_allocate_triangle_copy() {
    Diff::new(entry!(0x00d7_efc0, convex_hulls::allocate_triangle_copy(Ptr, Ptr) -> u32))
        .goes_by_address(HULL_CALLS)
        .translation_calls_plainly(&[0x00d7_c340])
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_list_allocation_copies_and_links_vertices_and_triangles(e, 2))
        .run()
        .assert_same();
}

#[test]
fn hull_build_from_strided_points() {
    Diff::new(entry!(
        0x00d7_7200,
        convex_hulls::build_from_strided_points(Ptr<HkgpConvexHull>, Ptr, Ptr) -> i32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_71c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hull_build_of_a_strided_array_copies_unpacked_points(e, 0),
        1 => prepare_hull_build_of_a_strided_array_copies_unpacked_points(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_largest_plane_distance() {
    Diff::new(entry!(
        0x00d7_5880,
        convex_hulls::largest_plane_distance(Ptr<HkgpConvexHull>, Ptr) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_4f10, 0x00d7_4fb0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_largest_plane_distance_is_the_largest_signed_distance_to_the_planes(e, 0),
        1 => prepare_largest_plane_distance_is_the_largest_signed_distance_to_the_planes(e, 1),
        2 => prepare_largest_plane_distance_is_the_largest_signed_distance_to_the_planes(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_allocate_vertex_copy() {
    Diff::new(entry!(0x00d7_ef20, convex_hulls::allocate_vertex_copy(Ptr, Ptr) -> u32))
        .goes_by_address(HULL_CALLS)
        .translation_calls_plainly(&[0x00d7_c2a0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_list_allocation_copies_and_links_vertices_and_triangles(e, 0),
            1 => prepare_list_allocation_copies_and_links_vertices_and_triangles(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn hull_impl_split_by_plane() {
    Diff::new(entry!(
        0x00d8_3430,
        convex_hulls::impl_split_by_plane(Ptr<HkgpConvexHullImpl>, u32, u32, u32, f32) -> u32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_a200,
        0x00d7_aa30,
        0x00d7_ac40,
        0x00d7_adb0,
        0x00d7_aea0,
        0x00d7_af90,
        0x00d7_b270,
        0x00d7_b600,
        0x00d7_c2a0,
        0x00d7_c340,
        0x00d7_c3e0,
        0x00d7_d2a0,
        0x00d7_ef20,
        0x00d7_efc0,
        0x00d7_fb80,
        0x00d8_1510,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_split_of_a_cube_makes_two_halves(e, 0),
        1 => prepare_split_of_a_cube_makes_two_halves(e, 1),
        2 => prepare_split_of_a_cube_with_a_nan_tolerance_still_splits(e),
        3 => prepare_split_of_a_cube_by_a_plane_that_misses_it_or_touches_it(e, 0),
        4 => prepare_split_of_a_cube_by_a_plane_that_misses_it_or_touches_it(e, 1),
        5 => prepare_split_of_a_cube_by_a_plane_that_misses_it_or_touches_it(e, 2),
        6 => prepare_split_of_a_cube_by_a_plane_that_misses_it_or_touches_it(e, 3),
        7 => prepare_split_of_a_polygon_cuts_the_edges(e, 1),
        8 => prepare_split_of_a_polygon_cuts_the_edges(e, 2),
        9 => prepare_split_of_a_polygon_cuts_the_edges(e, 3),
        10 => prepare_split_of_other_dimensions_is_reported(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_fetch_planes() {
    Diff::new(entry!(
        0x00d7_6250,
        convex_hulls::fetch_planes(Ptr<HkgpConvexHull>, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_4f10, 0x00d7_4fb0])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_fetch_planes_appends_every_plane(e))
    .run()
    .assert_same();
}

#[test]
fn hull_lower_support_distance() {
    Diff::new(entry!(
        0x00d7_6840,
        convex_hulls::lower_support_distance(Ptr<HkgpConvexHull>, Ptr) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_6320])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_support_functions_evaluate_the_plane_at_the_support_point(e, 1))
    .run()
    .assert_same();
}

#[test]
fn hull_release_clusters() {
    Diff::new(entry!(
        0x00d7_a010,
        convex_hulls::release_clusters(Ptr<HkgpConvexHull>, Ptr, Ptr, f32)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_9f90])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_release_clusters_deletes_its_clusters_and_leaves_the_pieces(e))
    .run()
    .assert_same();
}

#[test]
fn hull_intersects_cutter() {
    Diff::new(entry!(
        0x00d7_9510,
        convex_hulls::intersects_cutter(Ptr<HkgpConvexHull>, Ptr<HkgpConvexHull>, Ptr, f32) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_4f10, 0x00d7_6320, 0x00d7_6840, 0x00d7_9250])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cut_answers_whether_any_piece_lies_inside_the_cutter(e, 0),
        1 => prepare_cut_answers_whether_any_piece_lies_inside_the_cutter(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_vertex_average() {
    Diff::new(entry!(
        0x00d7_a180,
        convex_hulls::vertex_average(Ptr<HkgpConvexHullImpl>) -> Ptr
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_vertex_average_averages_the_vertex_positions_once(e, 0),
        1 => prepare_vertex_average_averages_the_vertex_positions_once(e, 1),
        2 => prepare_vertex_average_averages_the_vertex_positions_once(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_fetch_positions() {
    Diff::new(entry!(
        0x00d7_6120,
        convex_hulls::fetch_positions(Ptr<HkgpConvexHull>, u32, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fetch_positions_appends_to_the_array_and_grows_it(e, 0),
        1 => prepare_fetch_positions_appends_to_the_array_and_grows_it(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_get_centroid() {
    Diff::new(entry!(
        0x00d7_aa30,
        convex_hulls::impl_get_centroid(Ptr<HkgpConvexHullImpl>) -> Ptr
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_centroid_averages_the_grid_positions_once(e, 0),
        1 => prepare_centroid_averages_the_grid_positions_once(e, 1),
        2 => prepare_centroid_averages_the_grid_positions_once(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_most_distant_vertex() {
    Diff::new(entry!(
        0x00d7_a350,
        convex_hulls::most_distant_vertex(Ptr<HkgpConvexHullImpl>, Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_most_distant_vertex_finds_the_vertex_farthest_from_a_point(e, 0),
        1 => prepare_most_distant_vertex_finds_the_vertex_farthest_from_a_point(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_vertex_in_cell() {
    Diff::new(entry!(
        0x00d7_5fc0,
        convex_hulls::vertex_in_cell(Ptr<HkgpConvexHull>, Ptr) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_vertex_in_cell_finds_a_vertex_in_the_grid_cell(e, 0),
        1 => prepare_vertex_in_cell_finds_a_vertex_in_the_grid_cell(e, 1),
        2 => prepare_vertex_in_cell_finds_a_vertex_in_the_grid_cell(e, 2),
        3 => prepare_vertex_in_cell_finds_a_vertex_in_the_grid_cell(e, 3),
        4 => prepare_vertex_in_cell_finds_a_vertex_in_the_grid_cell(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_extreme_transformed_vertex() {
    Diff::new(entry!(0x00d7_a0b0, convex_hulls::extreme_transformed_vertex(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr)))
       .goes_by_address(HULL_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_extreme_transformed_vertex_finds_the_transformed_vertex_farthest_along_a_direction(e, 0),
1=>prepare_extreme_transformed_vertex_finds_the_transformed_vertex_farthest_along_a_direction(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn hull_largest_inner_split() {
    Diff::new(entry!(
        0x00d7_9850,
        convex_hulls::largest_inner_split(
            Ptr<HkgpConvexHull>,
            Ptr<HkgpConvexHull>,
            Ptr,
            Ptr,
            Ptr,
        ) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_4f10, 0x00d7_4fb0, 0x00d7_52e0, 0x00d7_9060])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_largest_inner_split_finds_the_split_with_the_largest_inner_part(e),
        1 => prepare_largest_inner_split_without_a_counting_split_answers_minus_one(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_triangle_plane() {
    Diff::new(entry!(
        0x00d7_5b80,
        convex_hulls::triangle_plane(Ptr<HkgpConvexHull>, Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_triangle_plane_builds_the_plane_of_a_triangle(e, 0),
        1 => prepare_triangle_plane_builds_the_plane_of_a_triangle(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_directional_width() {
    Diff::new(entry!(
        0x00d7_c610,
        convex_hulls::directional_width(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_directional_width_is_the_width_of_the_hull_along_a_direction(e, 0),
        1 => prepare_directional_width_is_the_width_of_the_hull_along_a_direction(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_simplified_hull() {
    Diff::new(entry!(
        0x00d7_8b90,
        convex_hulls::simplified_hull(Ptr<HkgpConvexHull>, f32, u32) -> Ptr<HkgpConvexHull>
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_52e0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_simplified_hull_finds_a_simplified_copy_within_the_tolerance(e, 0),
        1 => prepare_simplified_hull_finds_a_simplified_copy_within_the_tolerance(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_next_canonical_edge() {
    Diff::new(entry!(0x00d7_c970, convex_hulls::next_canonical_edge(Ptr)))
        .goes_by_address(HULL_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_edge_cursor_stops_on_a_canonical_edge(e, 0),
            1 => prepare_edge_cursor_stops_on_a_canonical_edge(e, 1),
            2 => prepare_edge_cursor_stops_on_a_canonical_edge(e, 2),
            3 => prepare_edge_cursor_stops_on_a_canonical_edge(e, 3),
            4 => prepare_edge_cursor_moves_on_to_the_next_triangle(e, 0),
            5 => prepare_edge_cursor_moves_on_to_the_next_triangle(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn hull_sort_extent_axes() {
    Diff::new(entry!(
        0x00d7_6a20,
        convex_hulls::sort_extent_axes(Ptr<HkgpConvexHull>, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_5490, 0x00d7_69c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_sort_extent_axes_orders_the_rows_by_extent_and_normalises_them(e))
    .run()
    .assert_same();
}

#[test]
fn hull_impl_reset() {
    Diff::new(entry!(
        0x00d7_ac40,
        convex_hulls::impl_reset(Ptr<HkgpConvexHullImpl>, u8)
    ))
    .goes_by_address(HULL_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_implementation_reset_returns_to_the_initial_state(e, 0),
        1 => prepare_implementation_reset_returns_to_the_initial_state(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_direction_scale_matrix() {
    Diff::new(entry!(
        0x00d7_4c70,
        convex_hulls::direction_scale_matrix(Ptr, f32, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_direction_scale_matrix_builds_the_scaling_matrix_along_a_direction(e))
    .run()
    .assert_same();
}

#[test]
fn hull_minkowski_sum() {
    Diff::new(
        entry!(0x00d7_8ca0, convex_hulls::minkowski_sum(Ptr, Ptr, Ptr) -> Ptr<HkgpConvexHull>),
    )
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_71c0, 0x00d7_7200])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_minkowski_sum_builds_the_hull_of_sums_of_points(e, 0),
        1 => prepare_minkowski_sum_builds_the_hull_of_sums_of_points(e, 1),
        2 => prepare_minkowski_sum_builds_the_hull_of_sums_of_points(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_split_into_pieces() {
    Diff::new(entry!(
        0x00d7_90d0,
        convex_hulls::split_into_pieces(Ptr<HkgpConvexHull>, i32, Ptr, f32)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_56a0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_splitting_into_pieces_halves_each_piece_per_round(e, 0),
        1 => prepare_splitting_into_pieces_halves_each_piece_per_round(e, 1),
        2 => prepare_splitting_into_pieces_halves_each_piece_per_round(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_furthest_triangle_plane() {
    Diff::new(entry!(0x00d7_a810, convex_hulls::furthest_triangle_plane(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr) -> f32))
       .goes_by_address(HULL_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_furthest_triangle_plane_finds_the_triangle_plane_the_point_is_furthest_in_front_of(e, 0),
1=>prepare_furthest_triangle_plane_finds_the_triangle_plane_the_point_is_furthest_in_front_of(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn hull_build_from_planes() {
    Diff::new(entry!(
        0x00d7_74a0,
        convex_hulls::build_from_planes(Ptr<HkgpConvexHull>, Ptr, i32, Ptr) -> i32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_71c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_build_from_planes_intersects_every_triple(e),
        1 => prepare_build_from_planes_with_too_few_vertices_fails(e, 0),
        2 => prepare_build_from_planes_with_too_few_vertices_fails(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_build_from_plane_slice() {
    Diff::new(entry!(
        0x00d7_7840,
        convex_hulls::build_from_plane_slice(Ptr<HkgpConvexHull>, Ptr, i32, Ptr, Ptr) -> i32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_7320, 0x00d7_7380])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_build_from_planes_in_a_plane_makes_a_polygon(e, 0),
        1 => prepare_build_from_planes_in_a_plane_makes_a_polygon(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_classify_plane() {
    Diff::new(entry!(
        0x00d7_a200,
        convex_hulls::classify_plane(Ptr<HkgpConvexHullImpl>, Ptr, f32, Ptr, Ptr) -> u32
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_classify_plane_classifies_the_vertices_against_a_plane(e, 0),
        1 => prepare_classify_plane_classifies_the_vertices_against_a_plane(e, 1),
        2 => prepare_classify_plane_classifies_the_vertices_against_a_plane(e, 2),
        3 => prepare_classify_plane_classifies_the_vertices_against_a_plane(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_get_oriented_rectangle() {
    Diff::new(entry!(
        0x00d8_1340,
        convex_hulls::impl_get_oriented_rectangle(Ptr<HkgpConvexHullImpl>, Ptr, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_c610, 0x00d7_c970, 0x00d7_d220, 0x00d7_f090])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_oriented_rectangle_of_a_cube_is_the_cube(e),
        1 => prepare_oriented_rectangle_of_a_polygon_searches_along_the_normal(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_create_random_samples() {
    Diff::new(entry!(
        0x00d7_6fa0,
        convex_hulls::create_random_samples(Ptr<HkgpConvexHull>, Ptr, i32, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_a4b0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_random_samples_lie_inside_the_hull(e, 0),
        1 => prepare_random_samples_lie_inside_the_hull(e, 1),
        2 => prepare_random_samples_give_up_with_a_report_when_nothing_fits(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_get_best_projection_plane() {
    Diff::new(entry!(
        0x00d7_6d90,
        convex_hulls::get_best_projection_plane(Ptr<HkgpConvexHull>, Ptr) -> Ptr
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_best_projection_plane_by_dimension(e, 0),
        1 => prepare_best_projection_plane_by_dimension(e, 1),
        2 => prepare_best_projection_plane_by_dimension(e, 2),
        3 => prepare_best_projection_plane_by_dimension(e, 3),
        4 => prepare_best_projection_plane_by_dimension(e, 4),
        5 => prepare_best_projection_plane_by_dimension(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_clip_segment() {
    Diff::new(entry!(
        0x00d7_a5a0,
        convex_hulls::clip_segment(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr, Ptr, f32) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_segment_clip_finds_the_parameters_where_it_crosses_the_planes(e, 0),
        1 => prepare_segment_clip_finds_the_parameters_where_it_crosses_the_planes(e, 1),
        2 => prepare_segment_clip_finds_the_parameters_where_it_crosses_the_planes(e, 2),
        3 => prepare_segment_clip_finds_the_parameters_where_it_crosses_the_planes(e, 3),
        4 => prepare_segment_clip_finds_the_parameters_where_it_crosses_the_planes(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_merge_planes() {
    Diff::new(entry!(
        0x00d7_caa0,
        convex_hulls::merge_planes(Ptr<HkgpConvexHullImpl>, f32, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_plane_merging_adds_a_plane_for_every_sharp_edge(e, 0),
        1 => prepare_plane_merging_adds_a_plane_for_every_sharp_edge(e, 1),
        2 => prepare_plane_merging_adds_a_plane_for_every_sharp_edge(e, 2),
        3 => prepare_plane_merging_needs_indices_and_a_solid(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_cut_away_hulls() {
    Diff::new(entry!(
        0x00d7_9580,
        convex_hulls::cut_away_hulls(Ptr<HkgpConvexHull>, Ptr, Ptr, f32) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_4f10,
        0x00d7_6320,
        0x00d7_6840,
        0x00d7_6990,
        0x00d7_9250,
        0x00d7_9510,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cutting_by_several_cutters_leaves_what_is_outside_all_of_them(e, 0),
        1 => prepare_cutting_by_several_cutters_leaves_what_is_outside_all_of_them(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_combine_hulls() {
    Diff::new(
        entry!(0x00d7_8ea0, convex_hulls::combine_hulls(u32, Ptr, i32) -> Ptr<HkgpConvexHull>),
    )
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_6120, 0x00d7_71c0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_combine_hulls_builds_the_hull_of_several_hulls_and_merges_their_owned_objects(
            e, 0,
        ),
        1 => prepare_combine_hulls_builds_the_hull_of_several_hulls_and_merges_their_owned_objects(
            e, 1,
        ),
        2 => prepare_combine_hulls_builds_the_hull_of_several_hulls_and_merges_their_owned_objects(
            e, 2,
        ),
        3 => prepare_combine_hulls_builds_the_hull_of_several_hulls_and_merges_their_owned_objects(
            e, 3,
        ),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_total_edge_length() {
    Diff::new(entry!(
        0x00d7_cf00,
        convex_hulls::total_edge_length(Ptr<HkgpConvexHullImpl>) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_edge_length_total_by_dimension(e, 0),
        1 => prepare_edge_length_total_by_dimension(e, 1),
        2 => prepare_edge_length_total_by_dimension(e, 3),
        3 => prepare_edge_length_total_by_dimension(e, 4),
        4 => prepare_edge_length_total_by_dimension(e, 5),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_clip_by_hull() {
    Diff::new(entry!(
        0x00d7_9250,
        convex_hulls::clip_by_hull(Ptr<HkgpConvexHull>, Ptr<HkgpConvexHull>, Ptr, Ptr, f32)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_4f10, 0x00d7_6320, 0x00d7_6840])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cutting_a_hull_by_the_planes_of_another_keeps_the_inside_apart(e, 0),
        1 => prepare_cutting_a_hull_by_the_planes_of_another_keeps_the_inside_apart(e, 1),
        2 => prepare_cutting_a_hull_by_the_planes_of_another_keeps_the_inside_apart(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_cached_bounding_box() {
    Diff::new(entry!(
        0x00d7_5920,
        convex_hulls::cached_bounding_box(Ptr<HkgpConvexHull>, Ptr, u32, f32, f32)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_4e80])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_cached_bounding_box_builds_and_caches_the_box_of_the_positions(e, 0),
        1 => prepare_cached_bounding_box_builds_and_caches_the_box_of_the_positions(e, 1),
        2 => prepare_cached_bounding_box_rescales_and_pads_the_box(e, 0),
        3 => prepare_cached_bounding_box_rescales_and_pads_the_box(e, 1),
        4 => prepare_cached_bounding_box_rescales_and_pads_the_box(e, 2),
        5 => prepare_cached_bounding_box_builds_the_box_of_the_grid_positions(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_clear_horizon() {
    Diff::new(entry!(
        0x00d7_c3e0,
        convex_hulls::impl_clear_horizon(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_adb0, 0x00d7_aea0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clear_horizon_removes_the_triangles_a_point_sees(e, 0),
        1 => prepare_clear_horizon_removes_the_triangles_a_point_sees(e, 1),
        2 => prepare_clear_horizon_stops_at_a_triangle_the_point_does_not_see(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_ensure_containment() {
    Diff::new(entry!(
        0x00d8_27b0,
        convex_hulls::impl_ensure_containment(Ptr<HkgpConvexHullImpl>, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_4c70,
        0x00d7_a0b0,
        0x00d7_a810,
        0x00d7_aa30,
        0x00d7_ac40,
        0x00d7_adb0,
        0x00d7_aea0,
        0x00d7_af90,
        0x00d7_b270,
        0x00d7_b600,
        0x00d7_c2a0,
        0x00d7_c340,
        0x00d7_c3e0,
        0x00d7_d2a0,
        0x00d7_ef20,
        0x00d7_efc0,
        0x00d7_fb80,
        0x00d8_1510,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_ensure_containment_grows_the_hull_to_hold_the_points(e, 1),
        1 => prepare_ensure_containment_grows_the_hull_to_hold_the_points(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_build() {
    Diff::new(entry!(
        0x00d8_1510,
        convex_hulls::impl_build(Ptr<HkgpConvexHullImpl>, Ptr, i32, u32, u32) -> i32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_aa30,
        0x00d7_ac40,
        0x00d7_adb0,
        0x00d7_aea0,
        0x00d7_af90,
        0x00d7_b270,
        0x00d7_b600,
        0x00d7_c2a0,
        0x00d7_c340,
        0x00d7_c3e0,
        0x00d7_d2a0,
        0x00d7_ef20,
        0x00d7_efc0,
        0x00d7_fb80,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
    ])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mass_properties_of_a_polygon_use_its_area_and_centre(e, 0),
        1 => prepare_split_of_a_polygon_cuts_the_edges(e, 0),
        2 => prepare_oriented_rectangle_of_a_polygon_searches_along_the_normal(e, 0),
        3 => prepare_edge_length_total_by_dimension(e, 2),
        4 => prepare_build_of_a_cube_makes_a_solid_with_indices(e),
        5 => prepare_build_of_a_tetrahedron_with_the_unit_grid(e),
        6 => prepare_build_of_a_square_is_a_polygon_without_its_inner_point(e),
        7 => prepare_build_of_no_points_only_resets(e),
        8 => prepare_build_copies_unaligned_points_to_an_aligned_array(e),
        9 => prepare_build_takes_the_grid_of_another_implementation(e),
        10 => prepare_build_keeping_the_normal_makes_a_polygon_in_that_plane(e),
        11 => prepare_build_of_coplanar_points_falls_back_to_a_polygon_or_fails(e),
        12 => prepare_shrinking_the_planes_of_a_polygon_uses_the_third_plane(e, 0),
        13 => prepare_build_indices_makes_the_planes_of_a_solid(e, 0),
        14 => prepare_build_indices_merges_nearly_coplanar_triangles(e),
        15 => prepare_build_indices_of_a_polygon_makes_one_plane_per_edge(e),
        16 => prepare_indexed_faces_of_a_polygon_are_one_face_of_all_the_vertices(e, 0),
        17 => prepare_expanding_a_polygon_makes_a_prism(e, 0),
        18 => prepare_expanding_a_polygon_makes_a_prism(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_inset_planes() {
    Diff::new(entry!(
        0x00d7_8720,
        convex_hulls::inset_planes(Ptr<HkgpConvexHull>, f32, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_4e50,
        0x00d7_4f10,
        0x00d7_4fb0,
        0x00d7_5600,
        0x00d7_6990,
        0x00d7_71c0,
        0x00d7_7200,
        0x00d7_7320,
        0x00d7_7380,
        0x00d7_74a0,
        0x00d7_7840,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_shrinking_the_planes_of_a_polygon_uses_the_third_plane(e, 1),
        1 => prepare_shrinking_the_planes_moves_every_face_inwards(e),
        2 => prepare_shrinking_the_vertices_pulls_the_far_ones_towards_the_centre(e, 0),
        3 => prepare_shrinking_the_vertices_pulls_the_far_ones_towards_the_centre(e, 1),
        4 => prepare_shrinking_the_vertices_pulls_the_far_ones_towards_the_centre(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_clone() {
    Diff::new(entry!(
        0x00d7_f720,
        convex_hulls::impl_clone(Ptr<HkgpConvexHullImpl>) -> Ptr<HkgpConvexHullImpl>
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_c2a0,
        0x00d7_c340,
        0x00d7_ef20,
        0x00d7_efc0,
        0x00d7_f6a0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_implementation_clone_copies_the_hull_and_relinks_the_triangles(e))
    .run()
    .assert_same();
}

#[test]
fn hull_smallest_rectangle() {
    Diff::new(entry!(
        0x00d7_f090,
        convex_hulls::smallest_rectangle(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, Ptr) -> f32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_c610, 0x00d7_c970, 0x00d7_d220])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_smallest_rectangle_finds_the_smallest_rectangle_along_a_direction(e))
    .run()
    .assert_same();
}

#[test]
fn hull_cluster_cells() {
    Diff::new(entry!(
        0x00d7_9ab0,
        convex_hulls::cluster_cells(Ptr<HkgpConvexHull>, Ptr, Ptr, f32)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_6990, 0x00d7_a350, 0x00d7_aaf0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clustering_cuts_the_hull_into_cells_around_far_apart_points(e),
        1 => prepare_clustering_with_one_centre_keeps_the_whole_hull(e, 0),
        2 => prepare_clustering_with_one_centre_keeps_the_whole_hull(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_generate_geometry() {
    Diff::new(entry!(
        0x00d7_6410,
        convex_hulls::generate_geometry(Ptr<HkgpConvexHull>, u32, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_generate_geometry_of_a_polygon_is_a_fan(e, 0),
        1 => prepare_generate_geometry_of_a_polygon_is_a_fan(e, 1),
        2 => prepare_generate_geometry_of_a_solid_maps_vertices_to_indices(e, 0),
        3 => prepare_generate_geometry_of_a_solid_maps_vertices_to_indices(e, 1),
        4 => prepare_generate_geometry_of_a_solid_maps_vertices_to_indices(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_simplify() {
    Diff::new(entry!(
        0x00d8_3f30,
        convex_hulls::impl_simplify(Ptr<HkgpConvexHullImpl>, Ptr)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_4c70,
        0x00d7_a0b0,
        0x00d7_a420,
        0x00d7_a810,
        0x00d7_aa30,
        0x00d7_ac40,
        0x00d7_adb0,
        0x00d7_aea0,
        0x00d7_af90,
        0x00d7_b160,
        0x00d7_b270,
        0x00d7_b600,
        0x00d7_c2a0,
        0x00d7_c340,
        0x00d7_c3e0,
        0x00d7_d2a0,
        0x00d7_df60,
        0x00d7_ef20,
        0x00d7_efc0,
        0x00d7_fb80,
        0x00d8_1510,
        0x00d8_27b0,
        0x00d8_2ad0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_simplify_decimates_removes_thin_triangles_and_merges_faces(e, 0),
        1 => prepare_simplify_decimates_removes_thin_triangles_and_merges_faces(e, 1),
        2 => prepare_simplify_decimates_removes_thin_triangles_and_merges_faces(e, 2),
        3 => prepare_simplify_decimates_removes_thin_triangles_and_merges_faces(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_decimate_vertices() {
    Diff::new(entry!(
        0x00d8_2ad0,
        convex_hulls::impl_decimate_vertices(Ptr<HkgpConvexHullImpl>, i32, u32) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_4c70,
        0x00d7_a0b0,
        0x00d7_a810,
        0x00d7_aa30,
        0x00d7_ac40,
        0x00d7_adb0,
        0x00d7_aea0,
        0x00d7_af90,
        0x00d7_b160,
        0x00d7_b270,
        0x00d7_b600,
        0x00d7_c2a0,
        0x00d7_c340,
        0x00d7_c3e0,
        0x00d7_d2a0,
        0x00d7_ef20,
        0x00d7_efc0,
        0x00d7_fb80,
        0x00d8_1510,
        0x00d8_27b0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_decimate_with_containment_keeps_the_original_points_inside(e, 1),
        1 => prepare_decimate_removes_the_lightest_vertices_down_to_the_target(e, 0),
        2 => prepare_decimate_removes_the_lightest_vertices_down_to_the_target(e, 1),
        3 => prepare_decimate_removes_the_lightest_vertices_down_to_the_target(e, 2),
        4 => prepare_decimate_reports_a_hull_that_is_not_a_solid(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_expand_by_planar_margin() {
    Diff::new(entry!(
        0x00d7_7be0,
        convex_hulls::expand_by_planar_margin(Ptr<HkgpConvexHull>, f32) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_4e50,
        0x00d7_5b80,
        0x00d7_6120,
        0x00d7_6990,
        0x00d7_71c0,
        0x00d7_7200,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_expanding_a_polygon_makes_a_prism(e, 1),
        1 => prepare_expanding_a_polygon_makes_a_prism(e, 3),
        2 => prepare_expanding_a_solid_moves_its_vertices_out_along_the_planes(e),
        3 => prepare_expanding_a_segment_or_a_point_makes_a_small_solid(e, 0),
        4 => prepare_expanding_a_segment_or_a_point_makes_a_small_solid(e, 1),
        5 => prepare_expanding_an_empty_hull_reports_the_dimension(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_generate_indexed_faces() {
    Diff::new(entry!(
        0x00d7_df60,
        convex_hulls::impl_generate_indexed_faces(Ptr<HkgpConvexHullImpl>, Ptr, Ptr, u8, u8) -> i32
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_a420])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_indexed_faces_of_a_polygon_are_one_face_of_all_the_vertices(e, 1),
        1 => prepare_indexed_faces_of_a_cube_are_six_quadrilaterals(e, 0),
        2 => prepare_indexed_faces_of_a_cube_are_six_quadrilaterals(e, 1),
        3 => prepare_indexed_faces_ignore_the_vertices_inside_a_face(e),
        4 => prepare_indexed_faces_can_answer_the_ids_stored_in_the_vertices(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_flush_pending() {
    Diff::new(entry!(
        0x00d7_fb80,
        convex_hulls::impl_flush_pending(Ptr<HkgpConvexHullImpl>) -> bool
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[
        0x00d7_adb0,
        0x00d7_aea0,
        0x00d7_c2a0,
        0x00d7_c340,
        0x00d7_c3e0,
        0x00d7_ef20,
        0x00d7_efc0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_flush_pending_builds_the_solid_from_the_pending_points(e),
        1 => prepare_flush_pending_of_coplanar_points_finds_no_solid(e),
        2 => prepare_flush_pending_with_fewer_than_four_points_is_an_internal_error(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn hull_impl_build_indices() {
    Diff::new(entry!(
        0x00d7_d2a0,
        convex_hulls::impl_build_indices(Ptr<HkgpConvexHullImpl>)
    ))
    .goes_by_address(HULL_CALLS)
    .translation_calls_plainly(&[0x00d7_aa30, 0x00d7_b270])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_build_indices_makes_the_planes_of_a_solid(e, 1),
        1 => prepare_build_indices_makes_the_planes_of_a_solid(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
