use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::mesh_pools;
use std::cell::RefCell;
use std::rc::Rc;
type HeapLog = Rc<RefCell<Vec<(u32, u32, u32)>>>;
type MapStore = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ABSTRACT_RESET_SLOT: u32 = 0x0900_00a0;
const ARRAY_GROW: u32 = 0x00c9_0940;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const CALC_AABB: u32 = 0x00cb_eb70;
const CALC_AABB_OF_POINTERS: u32 = 0x00cb_ebf0;
const CHECK_POINT_INSIDE_TRIANGLE: u32 = 0x00de_a6b0;
const CRT_COSINE: u32 = 0x00ec_9f70;
const CRT_FTOL: u32 = 0x00ec_62c0;
const CRT_SINE: u32 = 0x00ec_a0a0;
const CRT_SQRT: u32 = 0x00ec_6040;
const GET_DETERMINANT: u32 = 0x00cd_51c0;
const GSK_CLOSEST_POINT: u32 = 0x00e4_c730;
const HK_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const HK_MAP_FIND_KEY: u32 = 0x00cb_18f0;
const HK_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const HK_MAP_INSERT: u32 = 0x00cb_1870;
const HK_MAP_NO_EFFECT: u32 = 0x00a2_9680;
const HK_MAP_REMOVE: u32 = 0x00cb_1fb0;
const HK_MAP_RESERVE: u32 = 0x00cb_1fe0;
const HULL_PLANE_VECTOR: u32 = 0x00d7_5600;
const HULL_SPHERICITY: u32 = 0x00d7_5440;
const HULL_VOLUME: u32 = 0x00d7_52e0;
const IS_NORMALIZED_3: u32 = 0x00c7_f520;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const MATH_ACOS: u32 = 0x00c7_4a70;
const MATRIX_CALL: u32 = 0x00de_8c50;
const MATRIX_PRODUCT: u32 = 0x00de_8da0;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const MINIMUM_SIDE: u32 = 0x010c_bf48;
const QUERY_AABB: u32 = 0x00d1_d570;
const SET_ROTATED_DIR: u32 = 0x00c7_f700;
const SET_TRANSFORMED_POS: u32 = 0x00c7_f640;
const SMALLEST_FLOAT: u32 = 0x0104_e148;
const SQUARE_TO_DIRECTION: u32 = 0x00de_9650;
const TREE_BUILD: u32 = 0x00d9_d650;
const TREE_CLEAR: u32 = 0x00d9_be30;
const TREE_CONSTRUCTOR: u32 = 0x00d9_c110;
const TRIANGLE_LINK_0: u32 = 0x14;
const VCALL_THIS: u32 = 0x7777_0000;
const MESH_CALLS: &[u32] = &[
    0x00a2_9680,
    0x00c7_4a70,
    0x00c8_5750,
    0x00c9_08c0,
    0x00c9_0940,
    0x00cb_1600,
    0x00cb_1a90,
    0x00cb_1fb0,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00d1_d570,
    0x00d7_4d40,
    0x00d7_4e10,
    0x00d7_52d0,
    0x00d7_6ca0,
    0x00d9_be30,
    0x00e1_14a0,
    0x00e1_14c0,
    0x00e1_14f0,
    0x00e1_1500,
    0x00e1_24d0,
    0x00e1_2960,
    0x00e1_3750,
    0x00e1_4160,
    0x00e1_b750,
    0x00e1_c5e0,
    0x00e2_2a50,
    0x00e2_2f90,
    0x00e2_3530,
    0x00e2_35d0,
    0x00e2_3670,
    0x00e2_3710,
    0x00e2_3900,
    0x00e2_3df0,
    0x00e2_4140,
    0x00e2_41a0,
    0x00e2_4200,
    0x00e2_4650,
    0x00e2_47c0,
    0x00e2_4850,
    0x00e2_4e40,
    0x00e2_5ba0,
    0x00e2_5cd0,
    0x00e2_5f00,
    0x00e2_7400,
    0x00e2_7450,
    0x00e2_75d0,
    0x00ec_6040,
    0x00ec_9f70,
    0x00ec_a0a0,
];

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

fn vertex_not_above(e: &Engine, from: u32, to: u32) -> bool {
    let (from_x, to_x) = (e.mem.i32(from + 8), e.mem.i32(to + 8));
    if from_x != to_x {
        return from_x < to_x;
    }
    e.mem.i32(from + 0xc) <= e.mem.i32(to + 0xc)
}

fn add_right_triangle(e: &mut Engine, mesh: u32, leg: f32) -> u32 {
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [leg, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, leg, 0.0, 1.0]);
    add_triangle(e, mesh, a, b, c)
}

fn add_triangle(e: &mut Engine, mesh: u32, a: u32, b: u32, c: u32) -> u32 {
    let triangle = e.mem.alloc(0x50);
    e.mem.set_u32(triangle + 8, a);
    e.mem.set_u32(triangle + 0xc, b);
    e.mem.set_u32(triangle + 0x10, c);
    link_front_for_test(e, mesh + 0x20, triangle);
    triangle
}

fn add_vertex(e: &mut Engine, mesh: u32, position: [f32; 4]) -> u32 {
    let vertex = e.mem.alloc(0x50);
    put_vec(e, vertex + 0x10, position);
    link_front_for_test(e, mesh + 0x08, vertex);
    vertex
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

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(logged, _)| *logged == address)
        .map(|(_, words)| words.clone())
        .collect()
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

fn collide_fixture(
    e: &mut Engine,
    vertices: Vec<[f32; 4]>,
    answer: f32,
) -> (
    u32,
    u32,
    Rc<RefCell<Vec<[f32; 4]>>>,
    Rc<RefCell<Vec<(Vec<u32>, u32, u32)>>>,
) {
    e.mem.set_f64(0x0101_7cf8, -1000.0);
    e.mem.set_f32(0x0109_59f4, -5.0);
    put_vec(e, 0x010c_44d0, [f32::from_bits(0x8000_0000); 4]);
    let shape_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(shape_vtable + 8, 0x0900_0300);
    let shape = e.mem.alloc(0x10);
    e.mem.set_u32(shape, shape_vtable);
    let other_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(other_vtable + 4, 0x0900_0400);
    let other = e.mem.alloc(0x10);
    e.mem.set_u32(other, other_vtable);
    let directions: Rc<RefCell<Vec<[f32; 4]>>> = Rc::new(RefCell::new(Vec::new()));
    let queue = Rc::new(RefCell::new(vertices));
    let seen = Rc::clone(&directions);
    e.register_double(0x0900_0300, move |e, a| {
        seen.borrow_mut().push(vec_at(e, a[1]));
        let vertex = queue.borrow_mut().remove(0);
        put_vec(e, a[2], vertex);
        Ret::default()
    });
    let queries: Rc<RefCell<Vec<(Vec<u32>, u32, u32)>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&queries);
    e.register_double(0x0900_0400, move |e, a| {
        log.borrow_mut()
            .push((a.to_vec(), e.mem.u32(a[2]), e.mem.u32(a[2] + 4)));
        Ret {
            st0: f64::from(answer),
            ..Ret::default()
        }
    });
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0; 4]);
    let triangle = add_triangle(e, mesh, a, a, a);
    put_vec(e, triangle + 0x20, [0.0, 0.0, 1.0, 0.0]);
    let node = e.mem.alloc(0x30);
    e.mem.set_u32(node + 0x20, triangle);
    let this = e.mem.alloc(0x20);
    e.mem.set_f32(this + 4, 0.1);
    e.mem.set_u32(this + 8, other);
    e.mem.set_u32(this + 0xc, shape);
    e.mem.set_u8(this + 0x11, 1);
    (this, node, directions, queries)
}

fn corner_vertex(e: &Engine, triangle: u32, corner: u32) -> u32 {
    e.mem.u32(triangle + 8 + 4 * corner)
}

fn edge_hash(e: &Engine, a: u32, b: u32) -> u32 {
    let first = e
        .mem
        .u32(a + 0xc)
        .wrapping_mul(0x0034_42a5)
        .wrapping_add(e.mem.u32(a + 8).wrapping_mul(0x2152_8000));
    let second = e
        .mem
        .u32(b + 0xc)
        .wrapping_mul(0x0019_58e9)
        .wrapping_sub(e.mem.u32(b + 8).wrapping_mul(0x538b_8000));
    first ^ second
}

fn edge_table(e: &mut Engine, mesh: u32, entries: &[(u32, u32, u32)]) {
    let table = e.mem.alloc(0x10);
    let bucket = e.mem.alloc(12);
    let storage = e.mem.alloc(12 * entries.len().max(1) as u32);
    for (index, (start, end, value)) in entries.iter().enumerate() {
        let at = storage + 12 * index as u32;
        e.mem.set_u32(at, *start);
        e.mem.set_u32(at + 4, *end);
        e.mem.set_u32(at + 8, *value);
    }
    e.mem.set_u32(bucket, storage);
    e.mem.set_u32(bucket + 4, entries.len() as u32);
    e.mem.set_u32(table, bucket);
    e.mem.set_u32(table + 4, 1);
    e.mem.set_u32(mesh + 0x24c, table);
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn flat_quadrilateral(e: &mut Engine) -> (u32, Vec<u32>, Vec<u32>) {
    triangulation_from(
        e,
        &[(0, 0), (100, 0), (100, 100), (0, 120)],
        &[[0, 1, 3], [1, 2, 3]],
    )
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

fn install_ftol(e: &mut Engine) {
    e.register_double(CRT_FTOL, |_, a| Ret {
        eax: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)) as i32 as u32,
        ..Ret::default()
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
    e.register_double(MEMORY_ROUTER, move |_, _| Ret {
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
    e.register_double(ARRAY_RESERVE, array_reserve_double);
    e.register_double(ARRAY_GROW, array_grow_double);
    log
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

fn install_hull(e: &mut Engine, mesh: u32) -> u32 {
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable, 0x0900_0020);
    let hull = e.mem.alloc(0x10);
    e.mem.set_u32(hull, vtable);
    e.register_double(0x0900_0020, |_, _| Ret::default());
    e.mem.set_u32(mesh + 0xe4, hull);
    hull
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

fn install_locate_by_height(e: &mut Engine) -> Rc<RefCell<Vec<[f32; 4]>>> {
    let points: Rc<RefCell<Vec<[f32; 4]>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&points);
    e.register_double(0x00e1_3210, move |e, a| {
        let point = vec_at(e, a[1]);
        log.borrow_mut().push(point);
        e.mem.set_f32(a[2] + 0x40, point[2]);
        Ret::default()
    });
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
    e.mem.set_f32(0x0104_a494, 0.5);
    e.mem.set_f32(0x0106_c2e0, 0.5);
    points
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
    e.register_double(MATRIX_CALL, |e, a| {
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
    e.register_double(MATRIX_PRODUCT, |e, a| {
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
        e.call(0x00e2_4a80, &args![Ptr::<()>::new(a[0])]);
        Ret::default()
    });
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

fn install_translation_only(e: &mut Engine) {
    e.register_double(SET_TRANSFORMED_POS, |e, a| {
        let position = vec_at(e, a[2]);
        let shift = vec_at(e, a[1] + 0x30);
        put_vec(
            e,
            a[0],
            [
                position[0] + shift[0],
                position[1] + shift[1],
                position[2] + shift[2],
                position[3],
            ],
        );
        Ret::default()
    });
    e.mem.set_f32(0x0101_1d78, 0.0);
    e.mem.set_f32(0x0101_2068, 1.0);
    e.mem.set_f32(0x0102_295c, -0.5);
    e.mem.set_f32(0x010c_7170 + 12, 1.0);
    e.mem.set_f32(0x0101_2054, -1.0);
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

fn map_slot_of(e: &Engine, map: u32, key: u32) -> Option<u32> {
    let (data, mask) = (e.mem.u32(map), e.mem.u32(map + 8));
    if mask == 0xffff_ffff {
        return None;
    }
    (0..=mask)
        .map(|slot| data + 8 * slot)
        .find(|slot| e.mem.u32(*slot) == key)
}

fn new_array(e: &mut Engine) -> u32 {
    e.mem.alloc(0x10)
}

fn new_empty_array(e: &mut Engine) -> u32 {
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array + 8, 0x8000_0000);
    array
}

fn new_mesh(e: &mut Engine) -> u32 {
    e.mem.alloc(0x260)
}

fn new_triangulator(e: &mut Engine) -> u32 {
    let triangulator = e.mem.alloc(0x700);
    build_local_triangulator(e, triangulator);
    e.mem.set_u32(0x010e_b088 + 0xc, ABSTRACT_RESET_SLOT);
    e.register_double(ABSTRACT_RESET_SLOT, |e, a| {
        e.call(0x00e2_4a80, &args![Ptr::<()>::new(a[0])]);
        Ret::default()
    });
    e.call(0x00e2_75d0, &args![Ptr::<()>::new(triangulator), 1]);
    triangulator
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

fn plane_inputs(e: &mut Engine) -> (u32, u32, u32, u32) {
    let positions = e.mem.alloc(0x40);
    put_vec(e, positions, [0.0, 0.0, 0.0, 0.0]);
    put_vec(e, positions + 0x10, [1.0, 0.0, 0.0, 0.0]);
    put_vec(e, positions + 0x20, [0.0, 1.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x10);
    (positions, positions + 0x10, positions + 0x20, out)
}

fn pool_with_one_block(e: &mut Engine, maker: u32) -> (u32, u32) {
    let pool = e.mem.alloc(0x14);
    let block = e.call(maker, &args![pool]).u32();
    (pool, block)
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

fn prism_nodes(e: &mut Engine, first: [u32; 3], second: [u32; 3]) -> (u32, u32, u32, u32) {
    let make = |e: &mut Engine, vertices: [u32; 3]| {
        let prism = e.mem.alloc(0x20);
        for (slot, vertex) in vertices.iter().enumerate() {
            e.mem.set_u32(prism + 8 + 4 * slot as u32, *vertex);
        }
        let node = e.mem.alloc(0x30);
        e.mem.set_u32(node + 0x20, prism);
        (node, prism)
    };
    let (node_a, prism_a) = make(e, first);
    let (node_b, prism_b) = make(e, second);
    (node_a, prism_a, node_b, prism_b)
}

fn prism_shape(e: &mut Engine) -> u32 {
    let prism = e.mem.alloc(0x20);
    let vertices = [
        ([0.0f32, 0.0, 0.0, 9.0], [1.0f32, 0.0, 0.0, 0.0], 2.0f32),
        ([0.0, 1.0, 0.0, 9.0], [0.0, 0.0, 0.0, 0.0], 1.0),
        ([0.0, 0.0, 1.0, 9.0], [0.0, 0.0, 3.0, 0.0], 1.0),
    ];
    for (slot, (position, step, spread)) in vertices.into_iter().enumerate() {
        let vertex = e.mem.alloc(0x50);
        put_vec(e, vertex + 0x10, position);
        put_vec(e, vertex + 0x20, step);
        e.mem.set_f32(vertex + 0x34, spread);
        e.mem.set_u32(prism + 8 + 4 * slot as u32, vertex);
    }
    let shape = e.mem.alloc(0x10);
    e.mem.set_u32(shape + 4, prism);
    shape
}

fn put_vec(e: &mut Engine, address: u32, value: [f32; 4]) {
    for (lane, word) in value.iter().enumerate() {
        e.mem.set_f32(address + 4 * lane as u32, *word);
    }
}

fn ray_caster(
    e: &mut Engine,
    inside: bool,
) -> (u32, u32, u32, Rc<RefCell<Vec<(Vec<u32>, [f32; 4])>>>) {
    e.mem.set_f32(0x0104_da4c, 1.0e-20);
    e.mem.set_u32(0x010c_8440, 0x3a83_126f);
    let seen: Rc<RefCell<Vec<(Vec<u32>, [f32; 4])>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    e.register_double(CHECK_POINT_INSIDE_TRIANGLE, move |e, a| {
        log.borrow_mut().push((a.to_vec(), vec_at(e, a[0])));
        Ret {
            eax: u32::from(inside),
            ..Ret::default()
        }
    });
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 0.0]);
    let b = add_vertex(e, mesh, [1.0, 0.0, 0.0, 0.0]);
    let c = add_vertex(e, mesh, [0.0, 1.0, 0.0, 0.0]);
    let triangle = add_triangle(e, mesh, a, b, c);
    put_vec(e, triangle + 0x20, [0.0, 0.0, 1.0, 0.0]);
    let node = e.mem.alloc(0x30);
    e.mem.set_u32(node + 0x20, triangle);
    let caster = e.mem.alloc(0x40);
    put_vec(e, caster + 0x10, [0.25, 0.25, 1.0, 0.0]);
    put_vec(e, caster + 0x20, [0.0, 0.0, -2.0, 0.0]);
    e.mem.set_f32(caster + 0x34, 1.0);
    (caster, node, triangle, seen)
}

fn square_triangulation(e: &mut Engine) -> (u32, [u32; 4], u32, u32) {
    let triangulator = new_mesh(e);
    let vertices: Vec<u32> = [(0, 0), (100, 0), (100, 100), (0, 100)]
        .iter()
        .map(|(x, y)| {
            let vertex = e.mem.alloc(0x50);
            e.mem.set_i32(vertex + 8, *x);
            e.mem.set_i32(vertex + 0xc, *y);
            vertex
        })
        .collect();
    let (t0, t1) = (e.mem.alloc(0x50), e.mem.alloc(0x50));
    for (triangle, corners) in [(t0, [0usize, 1, 2]), (t1, [0, 2, 3])] {
        for (slot, index) in corners.into_iter().enumerate() {
            e.mem
                .set_u32(triangle + 8 + 4 * slot as u32, vertices[index]);
        }
    }
    e.mem.set_u32(t0, t1);
    e.mem.set_u32(t0 + 0x1c, t1);
    e.mem.set_u32(t1 + 0x14, t0 + 2);
    e.mem.set_u32(triangulator + 0x34, t0);
    e.mem.set_u32(triangulator + 0x38, 2);
    (
        triangulator,
        [vertices[0], vertices[1], vertices[2], vertices[3]],
        t0,
        t1,
    )
}

fn triangle_shape(e: &mut Engine, positions: [[f32; 4]; 3]) -> (u32, u32) {
    let mesh = new_mesh(e);
    let vertices = positions.map(|position| add_vertex(e, mesh, position));
    let triangle = add_triangle(e, mesh, vertices[0], vertices[1], vertices[2]);
    let shape = e.mem.alloc(0x10);
    e.mem.set_u32(shape + 4, triangle);
    (shape, triangle)
}

fn triangulation_from(
    e: &mut Engine,
    points: &[(i32, i32)],
    corners: &[[usize; 3]],
) -> (u32, Vec<u32>, Vec<u32>) {
    let triangulator = new_mesh(e);
    let vertices: Vec<u32> = points
        .iter()
        .map(|(x, y)| {
            let vertex = e.mem.alloc(0x50);
            e.mem.set_i32(vertex + 8, *x);
            e.mem.set_i32(vertex + 0xc, *y);
            vertex
        })
        .collect();
    let triangles: Vec<u32> = corners
        .iter()
        .map(|corner| {
            let triangle = e.mem.alloc(0x50);
            for (slot, index) in corner.iter().enumerate() {
                e.mem
                    .set_u32(triangle + 8 + 4 * slot as u32, vertices[*index]);
            }
            triangle
        })
        .collect();
    for pair in triangles.windows(2) {
        e.mem.set_u32(pair[0], pair[1]);
    }
    e.mem.set_u32(triangulator + 0x34, triangles[0]);
    e.mem.set_u32(triangulator + 0x38, triangles.len() as u32);
    link_triangles(e, &triangles);
    (triangulator, vertices, triangles)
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

fn vec_at(e: &Engine, address: u32) -> [f32; 4] {
    std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
}

fn words_array(e: &mut Engine, words: &[u32]) -> u32 {
    let array = e.mem.alloc(0x10);
    let storage = e.mem.alloc(4 * words.len().max(1) as u32);
    for (index, word) in words.iter().enumerate() {
        e.mem.set_u32(storage + 4 * index as u32, *word);
    }
    e.mem.set_u32(array, storage);
    e.mem.set_u32(array + 4, words.len() as u32);
    e.mem.set_u32(array + 8, words.len() as u32);
    array
}

fn prepare_hkgp_abstract_mesh_reset_releases_both_pools(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let mesh = new_mesh(e);
    if stage == 0 {
        return args![mesh + 0x08].to_vec();
    }

    e.call(0x00e2_3530, &args![mesh + 0x08]);
    args![mesh + 0x20].to_vec()
}

fn prepare_pool_allocator_release_moves_the_last_block_into_the_freed_slot(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let pool = e.mem.alloc(0x14);
    if stage == 0 {
        return args![pool].to_vec();
    }

    let _ = e.call(0x00e2_3530, &args![pool]).u32();
    if stage == 1 {
        return args![pool].to_vec();
    }

    let b = e.call(0x00e2_3530, &args![pool]).u32();

    e.mem.set_u32(b + 0xa04, 1);
    args![pool, b + 0x50].to_vec()
}

fn prepare_pool_allocator_release_reports_an_element_outside_every_block(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    let _ = install_reporter(e, 0);
    let pool = e.mem.alloc(0x14);
    if stage == 0 {
        return args![pool].to_vec();
    }

    e.call(0x00e2_3530, &args![pool]);
    args![pool, 0x1234_5678u32].to_vec()
}

fn prepare_release_triangle_empties_the_element_array_and_releases_the_element(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = install_heap(e);
    let pool = e.mem.alloc(0x14);
    if stage == 0 {
        return args![pool].to_vec();
    }

    let block = e.call(0x00e2_35d0, &args![pool]).u32();
    let element = block + 0x1c;
    let storage = e.mem.alloc(0x10);
    e.mem.set_u32(element, storage);
    e.mem.set_u32(element + 4, 2);
    e.mem.set_u32(element + 8, 4);
    e.mem.set_u32(block + 0x384, 2);
    log.borrow_mut().clear();
    if stage == 1 {
        return args![pool, element].to_vec();
    }

    e.call(0x00e2_4e40, &args![pool, element]);

    if stage == 2 {
        return args![pool, element].to_vec();
    }

    e.call(0x00e2_4e40, &args![pool, element]);

    let _ = log.borrow().len();
    args![pool, 0u32].to_vec()
}

fn prepare_hkgp_abstract_mesh_reset_releases_the_vertex_and_triangle_pools(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let mesh = new_mesh(e);
    if stage == 0 {
        return args![mesh + 0x08].to_vec();
    }

    e.call(0x00e2_3670, &args![mesh + 0x08]);
    args![mesh + 0x20].to_vec()
}

fn prepare_pool_allocator_release_frees_the_block_with_its_last_element(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = install_heap(e);
    let pool = e.mem.alloc(0x14);
    let source = e.mem.alloc(0x50);
    if stage == 0 {
        return args![pool, source].to_vec();
    }

    let first = e.call(0x00e2_4140, &args![pool, source]).u32();
    if stage == 1 {
        return args![pool, source].to_vec();
    }

    let second = e.call(0x00e2_4140, &args![pool, source]).u32();
    let _ = e.mem.u32(e.mem.u32(pool));
    log.borrow_mut().clear();
    if stage == 2 {
        return args![pool, 0u32].to_vec();
    }

    e.call(0x00e2_2f90, &args![pool, 0u32]);
    if stage == 3 {
        return args![pool, first].to_vec();
    }

    e.call(0x00e2_2f90, &args![pool, first]);

    args![pool, second].to_vec()
}

fn prepare_add_vertex_copy_adds_a_copy_of_a_vertex_to_the_pool(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let pool = e.mem.alloc(0x14);
    let source = e.mem.alloc(0x50);
    for word in 0..20 {
        e.mem.set_u32(source + 4 * word, 0x500 + word);
    }
    if stage == 0 {
        return args![pool, source].to_vec();
    }

    let _ = e.call(0x00e2_4140, &args![pool, source]).u32();

    let _ = e.mem.u32(e.mem.u32(pool));

    args![pool, source].to_vec()
}

fn prepare_add_vertex_copy_makes_a_new_block_when_the_first_one_has_no_free_element(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let (pool, block) = pool_with_one_block(e, 0x00e2_3530);
    let source = e.mem.alloc(0x50);

    e.mem.set_u32(block + 0xa00, 0);
    args![pool, source].to_vec()
}

fn prepare_add_triangle_copy_adds_a_copy_of_a_triangle_to_the_pool(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let pool = e.mem.alloc(0x14);
    let source = e.mem.alloc(0x50);
    for word in 0..20 {
        e.mem.set_u32(source + 4 * word, 0x600 + word);
    }
    args![pool, source].to_vec()
}

fn prepare_split_triangle_at_vertex_splits_a_triangle_into_three(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let mesh = new_mesh(e);
    let source = e.mem.alloc(0x50);
    if stage == 0 {
        return args![mesh + 0x20, source].to_vec();
    }

    let triangle = e.call(0x00e2_41a0, &args![mesh + 0x20, source]).u32();
    let _ = e.mem.u32(triangle + 0x14);

    let (north, west) = (e.mem.alloc(0x50), e.mem.alloc(0x50));

    e.mem.set_u32(triangle + 0x14, north | 1);
    e.mem.set_u32(triangle + 0x1c, west | 2);
    let position = e.mem.alloc(0x10);
    put_vec(e, position, [1.0, 2.0, 3.0, 4.0]);
    put_vec(e, 0x0126_7e30, [5.0; 4]);
    args![mesh, triangle, position, 0u32].to_vec()
}

fn prepare_split_triangle_at_vertex_without_neighbours_only_links_the_three_triangles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let mesh = new_mesh(e);
    let source = e.mem.alloc(0x50);
    if stage == 0 {
        return args![mesh + 0x20, source].to_vec();
    }

    let triangle = e.call(0x00e2_41a0, &args![mesh + 0x20, source]).u32();
    let position = e.mem.alloc(0x10);
    args![mesh, triangle, position, 0u32].to_vec()
}

fn prepare_add_link_copy_adds_a_copy_of_a_0x24_byte_element_to_the_pool(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let pool = e.mem.alloc(0x14);
    let source = e.mem.alloc(0x28);
    for word in 0..9 {
        e.mem.set_u32(source + 4 * word, 0x800 + word);
    }
    e.mem.set_u16(source + 0x20, 0x5a5a);
    e.mem.set_u16(source + 0x22, 0x3c3c);
    args![pool, source].to_vec()
}

fn prepare_set_vertex_channel_stores_a_float_in_one_slot_of_every_vertex(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    let _ = add_vertex(e, mesh, [0.0; 4]);
    let _ = add_vertex(e, mesh, [0.0; 4]);
    if stage == 0 {
        return args![mesh, 2u32, 2.5f32].to_vec();
    }

    e.call(0x00e1_1d80, &args![mesh, 2u32, 2.5f32]);

    if stage == 1 {
        return args![mesh, 0u32, 0x7f80_0001u32].to_vec();
    }

    e.call(0x00e1_1d80, &args![mesh, 0u32, 0x7f80_0001u32]);

    let empty = new_mesh(e);
    args![empty, 0u32, 1.0f32].to_vec()
}

fn prepare_flip_until_stable_flips_edges_until_the_triangulation_is_stable(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (triangulator, _v, triangles) = flat_quadrilateral(e);
    let (t0, _t1) = (triangles[0], triangles[1]);

    e.mem.set_u16(t0 + 0x20, 1);
    if stage == 0 {
        return args![triangulator].to_vec();
    }

    e.call(0x00e2_4fa0, &args![triangulator]);

    assert_links_symmetric(&e, &triangles);

    if stage == 1 {
        return args![triangulator].to_vec();
    }

    e.call(0x00e2_4fa0, &args![triangulator]);

    let (triangulator, _v, triangles) = flat_quadrilateral(e);

    e.mem.set_u16(triangles[1] + 0x20, 4);
    if stage == 2 {
        return args![triangulator].to_vec();
    }

    e.call(0x00e2_4fa0, &args![triangulator]);

    let empty = new_mesh(e);
    args![empty].to_vec()
}

fn prepare_initialize_mesh_record_initialises_the_record_and_its_static_pair_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    put_vec(e, 0x0126_7e30, [1.0, 2.0, 3.0, 4.0]);
    e.mem.set_f32(0x0104_da48, 5.0);
    e.mem.set_u32(0x0126_ebe8, 0x77);
    e.mem.set_u32(0x0126_ebec, 0x88);
    let record = e.mem.alloc(0x60);
    e.mem.set_u8(record + 0x44, 9);
    if stage == 0 {
        return args![record].to_vec();
    }

    let _ = e.call(0x00e2_2ca0, &args![record]).u32();

    e.mem.set_u32(0x0126_ebe8, 0x77);
    e.mem.set_u32(0x0126_ebec, 0x88);
    args![record].to_vec()
}

fn prepare_remove_triangle_pair_removes_two_triangles_and_joins_their_neighbours(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let corners = [0usize, 1, 2];
    let (mesh, _, triangles) = pooled_mesh(
        e,
        &[[0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]],
        &[corners, corners, corners, corners],
    );
    let (a, b, p, q) = (triangles[0], triangles[1], triangles[2], triangles[3]);
    e.mem.set_u32(a + 0x14, p);
    e.mem.set_u32(p + 0x14, a);
    e.mem.set_u32(b + 0x14, q + 1);
    e.mem.set_u32(q + 0x18, b);
    args![mesh, a, 0u32, b, 0u32].to_vec()
}

fn prepare_apply_edge_records_runs_the_apply_step_for_each_flagged_record(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let seen: Rc<RefCell<Vec<(Vec<u32>, u32, u32)>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    e.register_double(0x00e2_5cd0, move |e, a| {
        log.borrow_mut()
            .push((a.to_vec(), e.mem.u32(a[1]), e.mem.u32(a[1] + 4)));
        Ret::default()
    });
    let mesh = new_mesh(e);
    let first = add_triangle(e, mesh, 0x100, 0x200, 0x300);
    let second = add_triangle(e, mesh, 0x400, 0x500, 0x600);
    e.mem.set_u32(first + 0x1c, second | 2);
    let records = e.mem.alloc(0x40);
    e.mem.set_u8(records, 1);
    e.mem.set_u8(records + 0x20, 1);
    args![mesh, first, 2u32, records].to_vec()
}

fn prepare_apply_edge_records_skips_unflagged_records_and_stops_at_an_unset_neighbour(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    e.register_double(0x00e2_5cd0, |_, _| Ret::default());
    let mesh = new_mesh(e);
    let first = add_triangle(e, mesh, 0x100, 0x200, 0x300);
    let second = add_triangle(e, mesh, 0x400, 0x500, 0x600);
    e.mem.set_u32(first + 0x14, second | 1);
    let records = e.mem.alloc(0x40);
    e.mem.set_u8(records + 0x20, 1);
    args![mesh, first, 0u32, records].to_vec()
}

fn prepare_triangle_edge_from_vertex_finds_the_edge_between_two_vertices(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    let [a, b, c, d] = [0x100u32, 0x200, 0x300, 0x400];
    let _ = add_triangle(e, mesh, a, b, c);
    let out = e.mem.alloc(8);

    for (start, end, _index) in [(a, b, 0u32), (b, c, 1), (c, a, 2)] {
        e.mem.set_u32(out, 0);
        e.call(0x00e1_22d0, &args![mesh, out, start, end]);
    }

    let _ = add_triangle(e, mesh, a, b, d);
    if stage == 0 {
        return args![mesh, out, a, b].to_vec();
    }

    e.call(0x00e1_22d0, &args![mesh, out, a, b]);

    e.mem.set_u32(0x0126_ebe8, 0x77);
    if stage == 1 {
        return args![mesh, out, c, d].to_vec();
    }

    e.call(0x00e1_22d0, &args![mesh, out, c, d]);

    e.mem.set_u32(0x0126_ebe8, 5);
    args![mesh, out, c, d].to_vec()
}

fn prepare_hkgp_mesh_prism_shape_get_bounding_box_boxes_the_six_points(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = install_calc_aabb(e);
    let shape = prism_shape(e);
    let out = e.mem.alloc(0x20);
    args![shape, out].to_vec()
}

fn prepare_vertex_bounds_gives_the_bounding_box_of_the_vertices(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    add_vertex(e, mesh, [1.0, 5.0, -2.0, 1.0]);
    add_vertex(e, mesh, [-3.0, 2.0, 4.0, 1.0]);
    add_vertex(e, mesh, [0.0, 9.0, 0.5, 1.0]);
    let out = e.mem.alloc(0x20);
    args![mesh, out].to_vec()
}

fn prepare_vertex_bounds_answers_its_out_box(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    add_vertex(e, mesh, [1.0, 5.0, -2.0, 1.0]);
    let out = e.mem.alloc(0x20);
    args![mesh, out].to_vec()
}

fn prepare_add_corner_copy_adds_a_copy_of_a_0x14_byte_element_to_the_pool(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let pool = e.mem.alloc(0x14);
    let source = e.mem.alloc(0x20);
    for word in 0..5 {
        e.mem.set_u32(source + 4 * word, 0x700 + word);
    }
    args![pool, source].to_vec()
}

fn prepare_flip_queued_edges_flips_the_edges_of_the_queue(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let (triangulator, _v, triangles) = flat_quadrilateral(e);
    let (t0, _t1) = (triangles[0], triangles[1]);

    let data = e.mem.alloc(0x40);
    e.mem.set_u32(data, t0);
    e.mem.set_u32(data + 4, 1);
    e.mem.set_u32(triangulator + 0x40, data);
    e.mem.set_u32(triangulator + 0x44, 1);
    e.mem.set_u32(triangulator + 0x48, 8);
    if stage == 0 {
        return args![triangulator].to_vec();
    }

    e.call(0x00e2_5570, &args![triangulator]);

    assert_links_symmetric(&e, &triangles);

    let (triangulator, _v, triangles) = flat_quadrilateral(e);
    let data = e.mem.alloc(0x40);
    e.mem.set_u32(data, triangles[0]);
    e.mem.set_u32(data + 4, 0);
    e.mem.set_u32(triangulator + 0x40, data);
    e.mem.set_u32(triangulator + 0x44, 1);
    e.mem.set_u32(triangulator + 0x48, 8);
    args![triangulator].to_vec()
}

fn prepare_read_edge_record_reads_the_table_values_of_an_edge_and_its_neighbour(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    let seen: Rc<RefCell<Vec<(u32, u32, u32)>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    e.register_double(0x00e2_7450, move |e, a| {
        log.borrow_mut()
            .push((a[0], e.mem.u32(a[1]), e.mem.u32(a[1] + 4)));
        Ret::default()
    });
    let mesh = new_mesh(e);
    let vertices: Vec<u32> = (0..6).map(|_| e.mem.alloc(0x50)).collect();
    let first = add_triangle(e, mesh, vertices[0], vertices[1], vertices[2]);
    let second = add_triangle(e, mesh, vertices[3], vertices[4], vertices[5]);

    e.mem.set_u32(first + 0x14, second | 1);
    let ours = words_array(e, &[10, 20]);
    let theirs = words_array(e, &[30]);
    edge_table(
        e,
        mesh,
        &[
            (vertices[0], vertices[1], ours),
            (vertices[4], vertices[5], theirs),
        ],
    );
    let out = e.mem.alloc(0x40);
    e.mem.set_u8(out, 9);
    e.mem.set_u8(out + 0x20, 9);
    args![mesh, first, 0u32, out].to_vec()
}

fn prepare_read_edge_record_stops_at_an_unset_neighbour_and_skips_missing_values(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    e.register_double(0x00e2_7450, |_, _| Ret::default());
    let mesh = new_mesh(e);
    let vertices: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x50)).collect();
    let triangle = add_triangle(e, mesh, vertices[0], vertices[1], vertices[2]);
    edge_table(e, mesh, &[]);
    let out = e.mem.alloc(0x40);
    e.mem.set_u8(out + 0x20, 5);
    args![mesh, triangle, 0u32, out].to_vec()
}

fn prepare_corner_at_vertex_finds_the_corner_of_a_vertex(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let (triangulator, vertices, t0, t1) = square_triangulation(e);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![triangulator, out, t0, 1u32, vertices[1]].to_vec();
    }

    let _ = e
        .call(
            0x00e2_3df0,
            &args![triangulator, out, t0, 1u32, vertices[1]],
        )
        .u32();

    if stage == 1 {
        return args![triangulator, out, t0, 0u32, vertices[3]].to_vec();
    }

    e.call(
        0x00e2_3df0,
        &args![triangulator, out, t0, 0u32, vertices[3]],
    );
    args![triangulator, out, t1, 0u32, vertices[2]].to_vec()
}

fn prepare_edge_between_grid_points_finds_the_edge_between_two_grid_points(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (triangulator, _, _t0, _t1) = square_triangulation(e);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![triangulator, out, 0u32, 0u32, 100u32, 100u32].to_vec();
    }

    let _ = e
        .call(
            0x00e2_4aa0,
            &args![triangulator, out, 0u32, 0u32, 100u32, 100u32],
        )
        .u32();

    if stage == 1 {
        return args![triangulator, out, 0u32, 0u32, 100u32, 0u32].to_vec();
    }

    e.call(
        0x00e2_4aa0,
        &args![triangulator, out, 0u32, 0u32, 100u32, 0u32],
    );
    args![triangulator, out, 0u32, 0u32, 50u32, 50u32].to_vec()
}

fn prepare_collect_triangles_collects_and_sorts_the_triangles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    e.register_double(0x00e2_2a50, |_, _| Ret::default());
    let mesh = new_mesh(e);
    let _triangles: Vec<u32> = (0..3)
        .map(|_| {
            let triangle = add_triangle(e, mesh, 0, 0, 0);
            e.mem.set_u32(triangle + 0x34, 4);
            triangle
        })
        .collect();
    e.mem.set_u32(mesh + 0x30, 3);
    let array = new_array(e);
    e.mem.set_u32(array + 4, 99);
    if stage == 0 {
        return args![mesh, array, 0u32].to_vec();
    }

    e.call(0x00e1_2890, &args![mesh, array, 0u32]);

    let data = e.mem.u32(array);
    let _collected: Vec<u32> = (0..3).map(|index| e.mem.u32(data + 4 * index)).collect();

    let single = new_mesh(e);
    let only = add_triangle(e, single, 0, 0, 0);
    e.mem.set_u32(only + 0x34, 4);
    e.mem.set_u32(single + 0x30, 1);
    let array = new_array(e);
    args![single, array, 1u32].to_vec()
}

fn prepare_extreme_vertex_finds_the_vertex_furthest_along_the_direction(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
    add_vertex(e, mesh, [3.0, 0.0, 0.0, 1.0]);
    add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [1.0, 0.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x10);
    args![mesh, out, direction].to_vec()
}

fn prepare_extreme_vertex_keeps_the_head_copy_when_nothing_is_better(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
    add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [-1.0, 0.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x10);
    if stage == 0 {
        return args![mesh, out, direction].to_vec();
    }

    e.call(0x00e1_1570, &args![mesh, out, direction]);

    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [1.0, 0.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x10);
    args![mesh, out, direction].to_vec()
}

fn prepare_vertex_center_averages_the_vertex_positions(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    add_vertex(e, mesh, [1.0, 2.0, 3.0, 0.0]);
    add_vertex(e, mesh, [3.0, 4.0, 5.0, 0.0]);
    let out = e.mem.alloc(0x10);
    args![mesh, out].to_vec()
}

fn prepare_vertex_center_without_vertices_uses_the_hull_or_the_zero_vector(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    let centre = e.mem.alloc(0x10);
    put_vec(e, centre, [7.0, 8.0, 9.0, 1.0]);
    e.register_double(0x00d7_52d0, move |_, _| Ret {
        eax: centre,
        ..Ret::default()
    });
    let mesh = new_mesh(e);
    put_vec(e, 0x0126_7e30, [1.0, 2.0, 3.0, 4.0]);
    let out = e.mem.alloc(0x10);
    if stage == 0 {
        return args![mesh, out].to_vec();
    }

    e.call(0x00e1_1670, &args![mesh, out]);

    let hull = e.mem.alloc(0x10);
    e.mem.set_u32(mesh + 0xe4, hull);
    args![mesh, out].to_vec()
}

fn prepare_hkgp_mesh_triangle_shape_get_supporting_vertex_unordered_dots_pick_vertex_2(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (shape, _) = triangle_shape(e, [[1.0, 0.0, 0.0, 1.0]; 3]);
    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [f32::NAN, 0.0, 0.0, 0.0]);
    let out = e.mem.alloc(0x10);
    args![shape, direction, out].to_vec()
}

fn prepare_convex_overlap_impl_distance_has_the_exes_frame(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.mem.set_f32(LARGEST_FLOAT, 1.0e30);
    e.mem.set_f32(SMALLEST_FLOAT, -1.0e30);
    let _ = e.next_stack_local(0x1f0);
    e.register_double(GSK_CLOSEST_POINT, move |_, _a| Ret::default());
    args![VCALL_THIS, 0x1111u32, 0x2222u32, 0u8].to_vec()
}

fn prepare_convex_overlap_impl_distance_builds_the_bridge_shape_and_reads_the_distance(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);
    e.mem.set_f32(LARGEST_FLOAT, 1.0e30);
    e.mem.set_f32(SMALLEST_FLOAT, -1.0e30);
    for (slot, base) in [0x0126_8370u32, 0x0126_8380, 0x0126_8390, 0x0126_83a0]
        .into_iter()
        .enumerate()
    {
        put_vec(e, base, [slot as f32 + 1.0; 4]);
    }

    let found: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let answer = Rc::clone(&found);
    let seen: Rc<RefCell<Vec<[u32; 12]>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    e.register_double(GSK_CLOSEST_POINT, move |e, a| {
        let shape = a[1] - 0x10;
        let words: [u32; 12] = [
            e.mem.u32(shape),
            e.mem.u32(shape + 4),
            e.mem.u32(shape + 8),
            e.mem.u32(shape + 0xc),
            e.mem.u32(shape + 0x50) - shape,
            e.mem.u32(shape + 0x54) - shape,
            e.mem.u32(a[0] + 0x18),
            e.mem.u32(shape + 0x60),
            e.mem.u32(shape + 0x68),
            a[2],
            a[3] - shape,
            e.mem.u32(shape + 0x10),
        ];
        log.borrow_mut().push(words);
        e.mem.set_f32(a[3] + 0xc, 3.5);
        Ret {
            eax: answer.get(),
            ..Ret::default()
        }
    });
    if stage == 0 {
        return args![VCALL_THIS, 0x1111u32, 0x2222u32, 0u8].to_vec();
    }

    let _ = e
        .call(0x00e2_2de0, &args![VCALL_THIS, 0x1111u32, 0x2222u32, 0u8])
        .f32();

    found.set(1);
    args![VCALL_THIS, 0x1111u32, 0x2222u32, 1u8].to_vec()
}

fn prepare_remove_triangle_unlinks_and_releases_a_triangle(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log = install_heap(e);
    let (mesh, _, triangles) = pooled_mesh(e, &[[0.0; 4]; 3], &[[0, 1, 2], [0, 1, 2], [0, 1, 2]]);

    let (t0, t1, t2) = (triangles[0], triangles[1], triangles[2]);
    e.mem.set_u32(t1 + 0x18, t0 | 2);
    e.mem.set_u32(t0 + 0x1c, t1 | 1);
    e.mem.set_u32(t1 + 0x14, 0x3);
    log.borrow_mut().clear();
    if stage == 0 {
        return args![mesh, t1].to_vec();
    }

    e.call(0x00e1_3f10, &args![mesh, t1]);

    let _ = e.mem.u32(e.mem.u32(mesh + 0x20));
    if stage == 1 {
        return args![mesh, t2].to_vec();
    }

    e.call(0x00e1_3f10, &args![mesh, t2]);

    args![mesh, t0].to_vec()
}

fn prepare_hkgp_mesh_prism_shape_get_supporting_vertex_picks_the_extreme_of_six_points(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let shape = prism_shape(e);
    let direction = e.mem.alloc(0x10);
    let out = e.mem.alloc(0x10);
    put_vec(e, direction, [1.0, 0.0, 0.0, 0.0]);
    if stage == 0 {
        return args![shape, direction, out].to_vec();
    }

    e.call(0x00e2_26b0, &args![shape, direction, out]);

    put_vec(e, direction, [0.0, 0.0, 1.0, 0.0]);
    if stage == 1 {
        return args![shape, direction, out].to_vec();
    }

    e.call(0x00e2_26b0, &args![shape, direction, out]);

    put_vec(e, direction, [-1.0, 0.0, 0.0, 0.0]);
    args![shape, direction, out].to_vec()
}

fn prepare_hkgp_mesh_prism_policy_add_hit_returns_true_for_prisms_sharing_a_vertex(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let policy = e.mem.alloc(0x20);
    let (node_a, _, node_b, _) = prism_nodes(e, [0x100, 0x200, 0x300], [0x400, 0x300, 0x500]);
    args![policy, node_a, node_b].to_vec()
}

fn prepare_hkgp_mesh_prism_policy_add_hit_asks_the_overlap_check_for_other_prisms(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let vertices: Vec<u32> = (0..6).map(|_| e.mem.alloc(0x50)).collect();
    let policy = e.mem.alloc(0x20);
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + 8, 0x0900_0500);
    let checker = e.mem.alloc(0x10);
    e.mem.set_u32(checker, vtable);
    e.mem.set_u32(policy + 0xc, checker);
    let answers = Rc::new(RefCell::new(vec![0u32, 1]));
    let list = Rc::clone(&answers);
    let seen: Rc<RefCell<Vec<(Vec<u32>, u32, u32, u32, u32)>>> = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    e.register_double(0x0900_0500, move |e, a| {
        log.borrow_mut().push((
            a.to_vec(),
            e.mem.u32(a[1]),
            e.mem.u32(a[1] + 4),
            e.mem.u32(a[2]),
            e.mem.u32(a[2] + 4),
        ));
        Ret {
            eax: list.borrow_mut().remove(0),
            ..Ret::default()
        }
    });
    let (node_a, _prism_a, node_b, _prism_b) = prism_nodes(
        e,
        [vertices[0], vertices[1], vertices[2]],
        [vertices[3], vertices[4], vertices[5]],
    );
    for vertex in &vertices {
        e.mem.set_f32(vertex + 0x3c, 7.0);
    }
    if stage == 0 {
        return args![policy, node_a, node_b].to_vec();
    }

    e.call(0x00e2_2580, &args![policy, node_a, node_b]);

    args![policy, node_a, node_b].to_vec()
}

fn prepare_delete_edge_record_array_empties_the_nested_arrays(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let outer = e.mem.alloc(0x10);
    let entries = e.mem.alloc(0x20);
    let first_storage = e.mem.alloc(0x30);
    let second_storage = e.mem.alloc(0x30);
    e.mem.set_u32(outer, entries);
    e.mem.set_u32(outer + 4, 2);
    e.mem.set_u32(outer + 8, 2);

    e.mem.set_u32(entries, first_storage);
    e.mem.set_u32(entries + 4, 1);
    e.mem.set_u32(entries + 8, 2);
    e.mem.set_u32(entries + 12, second_storage);
    e.mem.set_u32(entries + 16, 1);
    e.mem.set_u32(entries + 20, 0x8000_0002);
    if stage == 0 {
        return args![outer, 0u32].to_vec();
    }

    let _ = e.call(0x00e2_5f00, &args![outer, 0u32]).u32();

    args![outer, 1u32].to_vec()
}

fn prepare_locate_grid_point_locates_a_grid_point_in_the_triangulation(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let reports = install_reporter(e, 0);
    let (triangulator, _, _t0, t1) = square_triangulation(e);
    let out = e.mem.alloc(0xc);
    let locate = |e: &mut Engine, x: i32, y: i32| {
        e.call(0x00e2_4200, &args![triangulator, out, x as u32, y as u32]);
        (e.mem.u32(out), e.mem.u32(out + 4), e.mem.u32(out + 8))
    };

    e.mem.set_u32(triangulator + 0x25c, t1);

    e.mem.set_u32(triangulator + 0x38, 0);
    let (_kind, _low, _high) = locate(e, 80, 20);

    let reports = reports.borrow();

    drop(reports);

    let degenerate = new_mesh(e);
    let corners: Vec<u32> = (0..3)
        .map(|index| {
            let vertex = e.mem.alloc(0x50);
            e.mem.set_i32(vertex + 8, 10 * index);
            vertex
        })
        .collect();
    let flat = e.mem.alloc(0x50);
    for (slot, vertex) in corners.into_iter().enumerate() {
        e.mem.set_u32(flat + 8 + 4 * slot as u32, vertex);
    }
    e.mem.set_u32(degenerate + 0x34, flat);
    e.mem.set_u32(degenerate + 0x38, 1);
    args![degenerate, out, 5u32, 0u32].to_vec()
}

fn prepare_locate_grid_point_answers_its_out_record(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_reporter(e, 0);
    let (triangulator, _, _, _) = square_triangulation(e);
    let out = e.mem.alloc(0xc);
    args![triangulator, out, 80u32, 20u32].to_vec()
}

fn prepare_triangulator_insert_point_respects_marked_edges(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_reporter(e, 0);
    let triangulator = new_triangulator(e);
    let located = e.mem.alloc(0xc);
    let _ = e.mem.alloc(0xc);
    args![triangulator, located, 0x7fffu32, 5000u32].to_vec()
}

fn prepare_classify_vertices_classifies_the_vertices_against_a_plane(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x104, 0.25);
    let _ = add_vertex(e, mesh, [-2.0, 0.0, 0.0, 1.0]);
    let _ = add_vertex(e, mesh, [1.25, 0.0, 0.0, 1.0]);
    let _ = add_vertex(e, mesh, [3.0, 0.0, 0.0, 1.0]);
    let plane = e.mem.alloc(0x10);
    put_vec(e, plane, [1.0, 0.0, 0.0, -1.0]);
    args![mesh, plane, 1u32].to_vec()
}

fn prepare_classify_vertices_reports_one_side_at_a_time(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x104, 0.25);
    add_vertex(e, mesh, [3.0, 0.0, 0.0, 1.0]);
    let plane = e.mem.alloc(0x10);
    put_vec(e, plane, [1.0, 0.0, 0.0, -1.0]);
    if stage == 0 {
        return args![mesh, plane, 0u32].to_vec();
    }

    e.call(0x00e1_1990, &args![mesh, plane, 0u32]);
    put_vec(e, plane, [-1.0, 0.0, 0.0, -1.0]);
    if stage == 1 {
        return args![mesh, plane, 0u32].to_vec();
    }

    e.call(0x00e1_1990, &args![mesh, plane, 0u32]);

    put_vec(e, plane, [f32::NAN, 0.0, 0.0, 0.0]);
    if stage == 2 {
        return args![mesh, plane, 0u32].to_vec();
    }

    e.call(0x00e1_1990, &args![mesh, plane, 0u32]);
    let empty = new_mesh(e);
    args![empty, plane, 0u32].to_vec()
}

fn prepare_corner_determinant_takes_the_determinant_of_the_edge_vectors(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    let columns: Rc<RefCell<Vec<Vec<f32>>>> = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&columns);
    e.register_double(GET_DETERMINANT, move |e, a| {
        seen.borrow_mut()
            .push((0..12).map(|word| e.mem.f32(a[0] + 4 * word)).collect());
        put_vec(e, a[1], [2.5, 0.0, 0.0, 0.0]);
        Ret {
            eax: a[1],
            ..Ret::default()
        }
    });
    let mesh = new_mesh(e);
    let own: Vec<u32> = (0..3)
        .map(|index| add_vertex(e, mesh, [index as f32, 0.0, 0.0, 0.0]))
        .collect();
    let other: Vec<u32> = (0..3)
        .map(|index| add_vertex(e, mesh, [0.0, 10.0 + index as f32, 0.0, 0.0]))
        .collect();
    let first = add_triangle(e, mesh, own[0], own[1], own[2]);
    let second = add_triangle(e, mesh, other[0], other[1], other[2]);

    e.mem.set_u32(first + 0x14, second | 1);
    if stage == 0 {
        return args![first, 0u32].to_vec();
    }

    let _ = e.call(0x00e1_3870, &args![first, 0u32]).f32();

    let _columns = columns.borrow();

    args![first, 1u32].to_vec()
}

fn prepare_lookup_edge_finds_the_value_stored_for_an_edge(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    let vertices: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x50)).collect();
    for (index, vertex) in vertices.iter().enumerate() {
        e.mem.set_u32(vertex + 8, 0x1000 + index as u32 * 0x77);
        e.mem.set_u32(vertex + 0xc, 0x2000 + index as u32 * 0x1313);
    }
    let triangle = add_triangle(e, mesh, vertices[0], vertices[1], vertices[2]);
    let buckets = 5u32;
    let table = e.mem.alloc(0x10);
    let bucket_array = e.mem.alloc(12 * buckets);
    e.mem.set_u32(table, bucket_array);
    e.mem.set_u32(table + 4, buckets);
    e.mem.set_u32(mesh + 0x24c, table);

    for (key, value) in [((0usize, 1usize), 0x77u32), ((2, 0), 0x99)] {
        let (a, b) = (vertices[key.0], vertices[key.1]);
        let bucket = bucket_array + 12 * (edge_hash(&e, a, b) % buckets);
        let entries = e.mem.alloc(24);
        let _ = e.mem.u32(bucket + 4);

        e.mem.set_u32(bucket, entries);
        e.mem.set_u32(bucket + 4, 1);
        e.mem.set_u32(entries, a);
        e.mem.set_u32(entries + 4, b);
        e.mem.set_u32(entries + 8, value);
    }
    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, triangle);
    for (index, _expected) in [(0u32, 0x77u32), (1, 0), (2, 0x99)] {
        e.mem.set_u32(edge + 4, index);
        e.call(0x00e2_3900, &args![mesh, edge]);
    }

    e.mem.set_u32(edge, 0);
    if stage == 0 {
        return args![mesh, edge].to_vec();
    }

    e.call(0x00e2_3900, &args![mesh, edge]);
    e.mem.set_u32(edge, triangle);
    e.mem.set_u32(mesh + 0x24c, 0);
    args![mesh, edge].to_vec()
}

fn prepare_lookup_edge_matches_both_vertices_of_the_key(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    let vertices: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x50)).collect();
    let triangle = add_triangle(e, mesh, vertices[0], vertices[1], vertices[2]);
    let table = e.mem.alloc(0x10);
    let bucket_array = e.mem.alloc(12);
    e.mem.set_u32(table, bucket_array);
    e.mem.set_u32(table + 4, 1);
    e.mem.set_u32(mesh + 0x24c, table);

    let entries = e.mem.alloc(24);
    e.mem.set_u32(bucket_array, entries);
    e.mem.set_u32(bucket_array + 4, 2);
    e.mem.set_u32(entries, vertices[0]);
    e.mem.set_u32(entries + 4, vertices[2]);
    e.mem.set_u32(entries + 8, 0x11);
    e.mem.set_u32(entries + 12, vertices[0]);
    e.mem.set_u32(entries + 16, vertices[1]);
    e.mem.set_u32(entries + 20, 0x22);
    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, triangle);
    e.mem.set_u32(edge + 4, 0);
    if stage == 0 {
        return args![mesh, edge].to_vec();
    }

    e.call(0x00e2_3900, &args![mesh, edge]);

    e.mem.set_u32(bucket_array + 4, 0);
    args![mesh, edge].to_vec()
}

fn prepare_append_edge_words_adds_words_to_the_list_kept_for_an_edge(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let (triangulator, _, t0, _) = square_triangulation(e);
    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, t0);
    let list = |e: &mut Engine, words: &[u32]| {
        let array = e.mem.alloc(0xc);
        let data = e.mem.alloc(4 * words.len() as u32);
        for (slot, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * slot as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        array
    };
    let _ = |e: &Engine, element: u32| -> Vec<u32> {
        (0..e.mem.u32(element + 4))
            .map(|slot| e.mem.u32(e.mem.u32(element) + 4 * slot))
            .collect()
    };

    let first = list(e, &[0x11, 0x22]);
    if stage == 0 {
        return args![triangulator, edge, first].to_vec();
    }

    e.call(0x00e2_5cd0, &args![triangulator, edge, first]);
    let _ = e.mem.u32(triangulator + 0x24c);

    if stage == 1 {
        return args![triangulator, edge].to_vec();
    }

    let _ = e.call(0x00e2_3900, &args![triangulator, edge]).u32();

    let second = list(e, &[0x22, 0x33, 0x44, 0x55, 0x11]);
    if stage == 2 {
        return args![triangulator, edge, second].to_vec();
    }

    e.call(0x00e2_5cd0, &args![triangulator, edge, second]);
    if stage == 3 {
        return args![triangulator, edge].to_vec();
    }

    let _ = e.call(0x00e2_3900, &args![triangulator, edge]).u32();

    e.mem.set_u32(edge + 4, 1);
    let third = list(e, &[0x66]);
    if stage == 4 {
        return args![triangulator, edge, third].to_vec();
    }

    e.call(0x00e2_5cd0, &args![triangulator, edge, third]);
    args![triangulator, edge].to_vec()
}

fn prepare_erase_table_edge_takes_an_edge_out_of_the_table(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let triangulator = new_triangulator(e);
    let list = triangulator_triangles(&e, triangulator);
    let triangle = list[1];
    let words = e.mem.alloc(0xc);
    let data = e.mem.alloc(8);
    e.mem.set_u32(words, data);
    e.mem.set_u32(words + 4, 0);
    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, triangle);
    if stage == 0 {
        return args![triangulator, edge].to_vec();
    }

    e.call(0x00e2_7450, &args![triangulator, edge]);

    for index in [0u32, 1] {
        e.mem.set_u32(edge + 4, index);
        e.call(0x00e2_5cd0, &args![triangulator, edge, words]);
    }
    let _ = e.mem.u32(triangulator + 0x24c);

    e.mem.set_u32(edge + 4, 0);
    if stage == 1 {
        return args![triangulator, edge].to_vec();
    }

    e.call(0x00e2_7450, &args![triangulator, edge]);
    if stage == 2 {
        return args![triangulator, edge].to_vec();
    }

    e.call(0x00e2_3900, &args![triangulator, edge]);
    e.mem.set_u32(edge + 4, 1);
    if stage == 3 {
        return args![triangulator, edge].to_vec();
    }

    e.call(0x00e2_3900, &args![triangulator, edge]);
    args![triangulator, edge].to_vec()
}

fn prepare_triangulator_insert_edge_inserts_a_constraint_edge(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_reporter(e, 0);
    let triangulator = new_triangulator(e);
    for (x, y) in [
        (5000u32, 5000u32),
        (25000, 5000),
        (25000, 25000),
        (5000, 25000),
    ] {
        insert_grid_point(e, triangulator, x, y, 1, 0);
    }
    let out = e.mem.alloc(0xc);
    let insert = |e: &mut Engine, from: (u32, u32), to: (u32, u32), list: u32| {
        let _ = e
            .call(
                0x00e2_6010,
                &args![triangulator, out, from.0, from.1, to.0, to.1, 1u8, list],
            )
            .u32();

        (e.mem.u32(out), e.mem.u32(out + 4), e.mem.u32(out + 8))
    };

    let (_code, triangle, corner) = insert(e, (5000, 5000), (25000, 25000), 0);

    let from = corner_vertex(&e, triangle, corner);
    let to = corner_vertex(&e, triangle, next_corner(corner));

    let (_owner, _owner_edge) = edge_mark_owner(&e, triangle, corner, from, to);

    let words = e.mem.alloc(0xc);
    let data = e.mem.alloc(8);
    e.mem.set_u32(data, 0x77);
    e.mem.set_u32(words, data);
    e.mem.set_u32(words + 4, 1);
    let (_code, triangle, corner) = insert(e, (25000, 5000), (25000, 25000), words);

    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, triangle);
    e.mem.set_u32(edge + 4, corner);
    args![triangulator, edge].to_vec()
}

fn prepare_edge_from_vertex_turns_around_a_vertex_to_the_edge_towards_another(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (triangulator, vertices, t0, t1) = square_triangulation(e);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![triangulator, out, t0, 0u32, vertices[0], vertices[1]].to_vec();
    }

    e.call(
        0x00e2_4650,
        &args![triangulator, out, t0, 0u32, vertices[0], vertices[1]],
    );
    if stage == 1 {
        return args![triangulator, out, t0, 0u32, vertices[0], vertices[2]].to_vec();
    }

    e.call(
        0x00e2_4650,
        &args![triangulator, out, t0, 0u32, vertices[0], vertices[2]],
    );
    args![triangulator, out, t1, 0u32, vertices[2], vertices[0]].to_vec()
}

fn prepare_hkgp_mesh_constructor_sets_up_the_empty_mesh(e: &mut Engine) -> Vec<u32> {
    engine(e);

    e.register_double(0x00d9_c110, |_, _| Ret::default());
    e.register_double(0x00ec_6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
    e.mem.set_u32(0x010d_51c4, 0x358637bd);
    e.mem.set_f64(0x0102_1928, 3.0);
    e.mem.set_f64(0x0102_90b0, 0.25);
    e.mem.set_f64(0x0109_cc78, 1.0e-3);
    let mesh = e.mem.alloc(0x260);

    e.mem.set_u32(mesh + 0xe4, 0x77);
    e.mem.set_u8(mesh + 0x100, 1);
    args![mesh].to_vec()
}

fn prepare_sort_triangles_sorts_the_triangles_by_decreasing_area(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    let legs = [2.0f32, 5.0, 1.0, 4.0, 3.0, 6.0, 1.5];
    let triangles: Vec<u32> = legs
        .iter()
        .map(|leg| add_right_triangle(e, mesh, *leg))
        .collect();
    let array = e.mem.alloc(4 * triangles.len() as u32);
    for (slot, triangle) in triangles.iter().enumerate() {
        e.mem.set_u32(array + 4 * slot as u32, *triangle);
    }
    if stage == 0 {
        return args![array, 0u32, 6u32, 0u32].to_vec();
    }

    e.call(0x00e2_2a50, &args![array, 0u32, 6u32, 0u32]);
    let _sorted: Vec<u32> = (0..7).map(|slot| e.mem.u32(array + 4 * slot)).collect();
    let mut expected: Vec<(f32, u32)> = legs
        .iter()
        .copied()
        .zip(triangles.iter().copied())
        .collect();
    expected.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

    e.mem.set_u32(array, triangles[2]);
    if stage == 1 {
        return args![array, 0u32, 0u32, 0u32].to_vec();
    }

    e.call(0x00e2_2a50, &args![array, 0u32, 0u32, 0u32]);
    args![array, 1u32, 2u32, 0u32].to_vec()
}

fn prepare_sort_by_decreasing_area_sorts_the_triangles_by_decreasing_area(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    let _ = add_right_triangle(e, mesh, 1.0);
    let _ = add_right_triangle(e, mesh, 3.0);
    let _ = add_right_triangle(e, mesh, 2.0);
    if stage == 0 {
        return args![mesh, 1.0f32].to_vec();
    }

    e.call(0x00e1_2360, &args![mesh, 1.0f32]);

    let other = new_mesh(e);
    let _ = add_right_triangle(e, other, 1.0);
    args![other, 1.0f32].to_vec()
}

fn prepare_mesh_enumerate_triangle_overlaps_collects_the_triangles_that_overlap(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    let _ = install_heap(e);
    install_calc_aabb(e);
    let mesh = new_mesh(e);
    let leaves: Vec<u32> = [1.0f32, 2.0, 3.0]
        .iter()
        .map(|x| {
            let a = add_vertex(e, mesh, [*x, 0.0, 0.0, 1.0]);
            let b = add_vertex(e, mesh, [*x, 1.0, 0.0, 1.0]);
            let c = add_vertex(e, mesh, [*x, 0.0, 1.0, 1.0]);
            add_triangle(e, mesh, a, b, c)
        })
        .collect();

    let all = leaves.clone();
    let storage = Rc::new(RefCell::new(0u32));
    let kept = Rc::clone(&storage);
    e.register_double(QUERY_AABB, move |e, a| {
        let collector = a[2];
        let data = e.mem.alloc(16);
        for (index, leaf) in all.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *leaf);
        }
        e.mem.set_u32(collector + 4, data);
        e.mem.set_u32(collector + 8, 3);
        e.mem.set_u32(collector + 0xc, 4);
        *kept.borrow_mut() = data;
        Ret::default()
    });

    e.register_double(0x00de_ab10, |e, a| Ret {
        eax: u32::from(e.mem.f32(a[1]) != 2.0),
        ..Ret::default()
    });
    let query = e.mem.alloc(0x30);
    put_vec(e, query, [0.0, 0.0, 0.0, 1.0]);
    put_vec(e, query + 0x10, [0.0, 1.0, 0.0, 1.0]);
    put_vec(e, query + 0x20, [0.0, 0.0, 1.0, 1.0]);
    let out = new_array(e);
    args![mesh, query, query + 0x10, query + 0x20, out].to_vec()
}

fn prepare_mesh_remove_orphan_vertices_removes_vertices_no_triangle_uses(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);

    let log = install_heap(e);

    let (mesh, _vertices, _) = pooled_mesh(e, &[[0.0; 4]; 4], &[[0, 1, 2]]);
    let _ = install_hull(e, mesh);
    log.borrow_mut().clear();
    if stage == 0 {
        return args![mesh].to_vec();
    }

    e.call(0x00e1_4a90, &args![mesh]);

    install_hull(e, mesh);
    let _ = calls(&e, 0x0900_0020).len();
    args![mesh].to_vec()
}

fn prepare_mesh_remove_orphan_vertices_unlinks_an_orphan_in_the_middle_and_at_the_tail(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);

    let (mesh, vertices, triangles) = pooled_mesh(e, &[[0.0; 4]; 4], &[[3, 1, 0]]);
    if stage == 0 {
        return args![mesh].to_vec();
    }

    e.call(0x00e1_4a90, &args![mesh]);

    e.mem.set_u32(triangles[0] + 8, vertices[3]);
    e.mem.set_u32(triangles[0] + 0xc, vertices[3]);
    e.mem.set_u32(triangles[0] + 0x10, vertices[1]);
    if stage == 1 {
        return args![mesh].to_vec();
    }

    e.call(0x00e1_4a90, &args![mesh]);

    let (mesh, _, _) = pooled_mesh(e, &[[0.0; 4]; 2], &[]);
    if stage == 2 {
        return args![mesh].to_vec();
    }

    e.call(0x00e1_4a90, &args![mesh]);

    let empty = new_mesh(e);
    args![empty].to_vec()
}

fn prepare_mesh_rebuild_convex_hull_builds_a_hull_from_the_positions(e: &mut Engine) -> Vec<u32> {
    engine(e);

    let _ = install_heap(e);
    let _ = install_hull_functions(e, 3);
    let mesh = new_mesh(e);
    for index in 0..4 {
        add_vertex(e, mesh, [index as f32, 0.0, 0.0, 1.0]);
    }
    args![mesh].to_vec()
}

fn prepare_mesh_rebuild_convex_hull_deletes_a_hull_that_is_not_three_dimensional(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    install_hull_functions(e, 2);
    let mesh = new_mesh(e);
    for _ in 0..4 {
        add_vertex(e, mesh, [0.0; 4]);
    }
    args![mesh].to_vec()
}

fn prepare_mesh_rebuild_convex_hull_does_nothing_for_three_vertices_or_fewer(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    let _ = install_heap(e);
    install_hull_functions(e, 3);
    let mesh = new_mesh(e);
    for _ in 0..3 {
        add_vertex(e, mesh, [0.0; 4]);
    }

    let _ = install_hull(e, mesh);
    args![mesh].to_vec()
}

fn prepare_sum_projected_distances_sums_the_distances_of_vertices_then_triangles(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let _ = install_locate_by_height(e);
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 2.0, 1.0]);
    let b = add_vertex(e, mesh, [0.0, 0.0, 4.0, 1.0]);
    add_triangle(e, mesh, a, b, b);
    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [0.0, 0.0, 1.0, 0.0]);
    args![mesh, direction, 1000.0f32].to_vec()
}

fn prepare_sum_projected_distances_stops_the_vertex_loop_at_the_limit_but_still_adds_one_triangle(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let points = install_locate_by_height(e);
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 2.0, 1.0]);
    let b = add_vertex(e, mesh, [0.0, 0.0, 4.0, 1.0]);
    add_triangle(e, mesh, a, b, b);
    add_triangle(e, mesh, a, b, b);
    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [0.0, 0.0, 1.0, 0.0]);

    let limit = 6.0f64.sqrt() as f32;
    if stage == 0 {
        return args![mesh, direction, limit].to_vec();
    }

    let _ = e.call(0x00e1_4160, &args![mesh, direction, limit]).f32();

    points.borrow_mut().clear();
    if stage == 1 {
        return args![mesh, direction, f32::NAN].to_vec();
    }

    e.call(0x00e1_4160, &args![mesh, direction, f32::NAN]);

    let empty = new_mesh(e);
    args![empty, direction, 1.0f32].to_vec()
}

fn prepare_move_toward_mesh_moves_the_point_along_the_direction_by_the_clamped_distance(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
    e.mem.set_f64(0x0101_1588, 0.5);

    let side: Rc<Cell<u8>> = Rc::new(Cell::new(0));
    let flag = Rc::clone(&side);
    e.register_double(0x00e1_3210, move |e, a| {
        put_vec(e, a[2], [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(a[2] + 0x40, 4.0);
        e.mem.set_u8(a[2] + 0x44, flag.get());
        Ret::default()
    });
    let mesh = new_mesh(e);
    let direction = e.mem.alloc(0x10);
    put_vec(e, direction, [0.0, 0.0, 1.0, 0.0]);
    let point = e.mem.alloc(0x10);
    put_vec(e, point, [0.0, 0.0, 5.0, 0.0]);
    if stage == 0 {
        return args![mesh, 1.0f32, direction, point, 2i32].to_vec();
    }

    let _got = e
        .call(0x00e1_44d0, &args![mesh, 1.0f32, direction, point, 2i32])
        .f32();

    side.set(1);
    if stage == 1 {
        return args![mesh, 1.0f32, direction, point, 1i32].to_vec();
    }

    let _ = e
        .call(0x00e1_44d0, &args![mesh, 1.0f32, direction, point, 1i32])
        .f32();

    args![mesh, 1.0f32, direction, point, 0i32].to_vec()
}

fn prepare_hkgp_mesh_internals_ray_caster_add_leaf_records_a_nearer_hit(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (caster, node, _triangle, _seen) = ray_caster(e, true);
    args![caster, node].to_vec()
}

fn prepare_hkgp_mesh_internals_ray_caster_add_leaf_ignores_what_cannot_be_nearer(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (caster, node, _, _seen) = ray_caster(e, false);
    if stage == 0 {
        return args![caster, node].to_vec();
    }

    e.call(0x00e2_2320, &args![caster, node]);

    e.mem.set_f32(caster + 0x34, 0.25);
    if stage == 1 {
        return args![caster, node].to_vec();
    }

    e.call(0x00e2_2320, &args![caster, node]);

    put_vec(e, caster + 0x20, [1.0, 0.0, 0.0, 0.0]);
    e.mem.set_f32(caster + 0x34, 1.0);
    if stage == 2 {
        return args![caster, node].to_vec();
    }

    e.call(0x00e2_2320, &args![caster, node]);
    put_vec(e, caster + 0x20, [0.0, 0.0, 2.0, 0.0]);
    args![caster, node].to_vec()
}

fn prepare_get_loop_surface_area_sums_the_extent_of_the_edge_positions(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = install_heap(e);
    install_calc_aabb(e);
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 3.0, 0.0, 1.0]);
    let triangle = add_triangle(e, mesh, a, b, c);
    let edges = e.mem.alloc(0x10);
    let data = e.mem.alloc(0x20);
    e.mem.set_u32(edges, data);
    e.mem.set_u32(edges + 4, 2);
    e.mem.set_u32(edges + 8, 2);
    for (index, (owner, edge)) in [(triangle, 0u32), (triangle, 1)].into_iter().enumerate() {
        e.mem.set_u32(data + 8 * index as u32, owner);
        e.mem.set_u32(data + 8 * index as u32 + 4, edge);
    }
    if stage == 0 {
        return args![edges].to_vec();
    }

    let _ = e.call(0x00e1_53f0, &args![edges]).f32();

    let _ = log.borrow().clone();

    e.mem.set_u32(edges + 4, 0);
    args![edges].to_vec()
}

fn prepare_build_edge_table_makes_the_edge_table_of_1031_buckets(e: &mut Engine) -> Vec<u32> {
    engine(e);

    let _ = install_heap(e);
    let mesh = new_mesh(e);
    args![mesh].to_vec()
}

fn prepare_build_edge_table_leaves_the_pointer_zero_when_the_allocation_fails(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    e.register_double(0x0900_0004, |_, _| Ret::default());
    let mesh = new_mesh(e);
    e.mem.set_u32(mesh + 0x24c, 0x1234);
    args![mesh].to_vec()
}

fn prepare_flip_part_triangles_flips_the_triangles_of_a_part(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    e.mem.set_f32(0x0101_2054, -1.0);
    let seen: Rc<RefCell<Vec<(u32, Vec<u32>, u32, u32)>>> = Rc::new(RefCell::new(Vec::new()));
    let record = Rc::clone(&seen);
    e.register_double(0x00e1_24d0, move |e, a| {
        let array = a[1];
        let data = e.mem.u32(array);
        let words: Vec<u32> = (0..6).map(|word| e.mem.u32(data + 4 * word)).collect();
        record
            .borrow_mut()
            .push((e.mem.u32(array + 4), words, e.mem.u32(a[0] + 0x101), 0));
        Ret::default()
    });
    let mesh = new_mesh(e);
    let triangle_b = add_triangle(e, mesh, 0x11, 0x22, 0x33);
    let triangle_a = add_triangle(e, mesh, 0x44, 0x55, 0x66);
    e.mem.set_u32(triangle_a + 0x30, 5);
    e.mem.set_u32(triangle_b + 0x30, 9);
    put_vec(e, triangle_a + 0x20, [1.0, 2.0, 3.0, 4.0]);
    put_vec(e, triangle_b + 0x20, [7.0, 7.0, 7.0, 7.0]);
    e.mem.set_u32(triangle_a + 0x14, triangle_b | 1);
    e.mem.set_u32(triangle_a + 0x1c, triangle_b | 2);
    e.mem.set_u32(triangle_b + 0x18, triangle_a);
    e.mem.set_u32(triangle_b + 0x1c, triangle_a | 2);
    e.mem.set_u8(mesh + 0x101, 1);
    args![mesh, 5u32].to_vec()
}

fn prepare_mesh_flood_fill_detached_parts_numbers_the_connected_parts(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let mesh = new_mesh(e);
    let first = add_triangle(e, mesh, 0, 0, 0);
    let second = add_triangle(e, mesh, 0, 0, 0);
    let third = add_triangle(e, mesh, 0, 0, 0);
    e.mem.set_u32(first + 0x14, second);
    e.mem.set_u32(second + 0x14, first);
    for triangle in [first, second, third] {
        e.mem.set_u32(triangle + 0x30, 99);
    }
    if stage == 0 {
        return args![mesh].to_vec();
    }

    let _ = e.call(0x00e1_2960, &args![mesh]).i32();

    let empty = new_mesh(e);
    args![empty].to_vec()
}

fn prepare_build_projection_builds_the_transform_of_a_projection_and_resets(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let triangulator = new_triangulator(e);

    e.register_double(CRT_SINE, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sin(),
        ..Ret::default()
    });
    e.register_double(CRT_COSINE, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).cos(),
        ..Ret::default()
    });
    e.register_double(MATRIX_CALL, |_, _| Ret::default());
    e.mem.set_f64(0x0102_9790, 32767.0);
    for (row, base) in [0x0126_a3e0u32, 0x0126_a3f0, 0x0126_a400, 0x0126_a410]
        .into_iter()
        .enumerate()
    {
        put_vec(e, base, [row as f32 + 10.0; 4]);
    }
    let from = e.mem.alloc(0x10);
    let to = e.mem.alloc(0x10);
    put_vec(e, from, [1.0, 2.0, 0.0, 0.0]);

    put_vec(e, to, [32766.0, 16384.5, 0.0, 0.0]);
    args![triangulator, from, to, 0.0f32, 1u8].to_vec()
}

fn prepare_center_on_surface_moves_the_point_to_the_mean_of_its_steps(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);
    let _ = install_heap(e);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });

    let found: Rc<Cell<u8>> = Rc::new(Cell::new(0));
    let flag = Rc::clone(&found);
    e.register_double(0x00e1_3210, move |e, a| {
        put_vec(e, a[2], [0.0, 0.0, 1.0, 0.0]);
        e.mem.set_f32(a[2] + 0x40, 4.0);
        e.mem.set_u8(a[2] + 0x44, flag.get());
        Ret::default()
    });
    let mesh = new_mesh(e);
    let point = e.mem.alloc(0x10);
    put_vec(e, point, [0.0, 0.0, 0.0, 0.0]);
    if stage == 0 {
        return args![mesh, 4.0f32, point, 2i32].to_vec();
    }

    let _got = e.call(0x00e1_6e50, &args![mesh, 4.0f32, point, 2i32]).f32();

    found.set(1);
    put_vec(e, point, [0.0; 4]);
    if stage == 1 {
        return args![mesh, 4.0f32, point, 1i32].to_vec();
    }

    let _ = e.call(0x00e1_6e50, &args![mesh, 4.0f32, point, 1i32]).f32();

    found.set(0);
    put_vec(e, point, [0.0; 4]);
    args![mesh, 4.0f32, point, 40i32].to_vec()
}

fn prepare_mesh_cut_and_cap_ov2_gives_the_big_enough_parts_of_the_cut_clone(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    use std::cell::Cell;
    engine(e);

    install_heap(e);
    install_hk_map(e);
    install_vector_math(e);
    install_projection(e);
    install_rotated_dir(e);
    install_hull_functions(e, 3);
    e.register_double(TREE_CONSTRUCTOR, |_, _| Ret::default());
    e.mem.set_f32(0x0104_da4c, 1.0e-7);
    e.mem.set_f32(0x0106_ea1c, 2.0);
    install_reporter(e, 0);

    e.mem.set_u32(0x010e_b000, 0x0900_00b0);
    e.register_double(0x0900_00b0, |_, _| Ret::default());
    let sphericity: Rc<Cell<f64>> = Rc::new(Cell::new(0.9));
    let volume: Rc<Cell<f64>> = Rc::new(Cell::new(2.0));
    let value = Rc::clone(&sphericity);
    e.register_double(HULL_SPHERICITY, move |_, _| Ret {
        st0: value.get(),
        ..Ret::default()
    });
    let value = Rc::clone(&volume);
    e.register_double(HULL_VOLUME, move |_, _| Ret {
        st0: value.get(),
        ..Ret::default()
    });
    let plane = e.mem.alloc(0x10);
    put_vec(e, plane, [0.0, 0.0, 1.0, 0.0]);
    let out = e.mem.alloc(4);
    let mesh = clockwise_octahedron(e);
    let parts = new_empty_array(e);
    if stage == 0 {
        return args![mesh, out, plane, parts, 1.0f32, 0.5f32].to_vec();
    }

    let _ = e
        .call(0x00e1_f360, &args![mesh, out, plane, parts, 1.0f32, 0.5f32])
        .u32();

    let _halves: Vec<u32> = (0..2)
        .map(|index| e.mem.u32(e.mem.u32(parts) + 4 * index))
        .collect();

    volume.set(0.5);
    let parts = new_empty_array(e);
    if stage == 1 {
        return args![mesh, out, plane, parts, 1.0f32, 0.5f32].to_vec();
    }

    e.call(0x00e1_f360, &args![mesh, out, plane, parts, 1.0f32, 0.5f32]);

    volume.set(2.0);
    sphericity.set(0.1);
    let _ = calls(&e, HULL_VOLUME).len();
    if stage == 2 {
        return args![mesh, out, plane, parts, 1.0f32, 0.5f32].to_vec();
    }

    e.call(0x00e1_f360, &args![mesh, out, plane, parts, 1.0f32, 0.5f32]);

    sphericity.set(0.9);
    put_vec(e, plane, [0.0, 0.0, 1.0, -5.0]);
    args![mesh, out, plane, parts, 1.0f32, 0.5f32].to_vec()
}

fn prepare_validate_edges_checks_that_every_record_triangle_is_covered(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let stack_block = e.mem.alloc(0x200);
    e.mem.set_u32(router, stack_block);
    let mesh = new_mesh(e);
    let triangles: Vec<u32> = (0..5).map(|_| add_triangle(e, mesh, 0, 0, 0)).collect();
    let [one, two, three, four, five] = [
        triangles[0],
        triangles[1],
        triangles[2],
        triangles[3],
        triangles[4],
    ];

    e.mem.set_u32(two + 0x14, three);
    e.mem.set_u32(four + 0x1c, five + 1);
    let record = |e: &mut Engine, kind: u32, triangle: u32, edge: u32| {
        let at = e.mem.alloc(0xc);
        e.mem.set_u32(at, kind);
        e.mem.set_u32(at + 4, triangle);
        e.mem.set_u32(at + 8, edge);
        at
    };
    let covering = [
        record(e, 1, one, 0),
        record(e, 2, two, 0),
        record(e, 3, four, 0),
        record(e, 1, three, 0),
        record(e, 1, five, 0),
    ];
    let list = e.mem.alloc(0x20);
    for (slot, at) in covering.iter().enumerate() {
        e.mem.set_u32(list + 4 * slot as u32, *at);
    }
    if stage == 0 {
        return args![list, 5i32].to_vec();
    }

    e.call(0x00e1_55b0, &args![list, 5i32]);

    let missing = record(e, 0, one, 0);
    e.mem.set_u32(list, missing);
    if stage == 1 {
        return args![list, 1i32].to_vec();
    }

    e.call(0x00e1_55b0, &args![list, 1i32]);
    args![list, 0i32].to_vec()
}

fn prepare_join_free_edges_links_opposite_edges_and_drops_both_pairs(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0; 4]);
    let b = add_vertex(e, mesh, [1.0, 0.0, 0.0, 0.0]);
    let c = add_vertex(e, mesh, [0.0, 1.0, 0.0, 0.0]);
    let d = add_vertex(e, mesh, [0.0, -1.0, 0.0, 0.0]);
    let first = add_triangle(e, mesh, a, b, c);
    let second = add_triangle(e, mesh, b, a, d);
    let lone = add_triangle(e, mesh, c, d, a);
    let array = e.mem.alloc(0xc);
    let data = e.mem.alloc(0x30);
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, 3);
    e.mem.set_u32(array + 8, 4);
    for (slot, (triangle, edge)) in [(first, 0u32), (second, 0), (lone, 1)]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(data + 8 * slot as u32, triangle);
        e.mem.set_u32(data + 8 * slot as u32 + 4, edge);
    }
    if stage == 0 {
        return args![mesh, array].to_vec();
    }

    e.call(0x00e1_24d0, &args![mesh, array]);

    let array = e.mem.alloc(0xc);
    let data = e.mem.alloc(0x10);
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, 2);
    e.mem.set_u32(data, lone);
    e.mem.set_u32(data + 4, 2);
    e.mem.set_u32(data + 8, 0);
    e.mem.set_u32(data + 12, 0);
    args![mesh, array].to_vec()
}

fn prepare_hkgp_mesh_collide_shape_triangle_add_leaf_flags_a_collision(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let (this, node, _directions, _queries) =
        collide_fixture(e, vec![[0.0, 0.0, 2.0, 0.0], [0.0, 0.0, -2.0, 0.0]], 0.05);
    args![this, node].to_vec()
}

fn prepare_hkgp_mesh_collide_shape_triangle_add_leaf_gives_1_when_the_shape_is_clear(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let (this, node, _directions, _) = collide_fixture(e, vec![[0.0, 0.0, -1.0, 0.0]], 0.05);
    if stage == 0 {
        return args![this, node].to_vec();
    }

    e.call(0x00e2_2050, &args![this, node]);

    engine(e);
    let (this, node, _directions, _) =
        collide_fixture(e, vec![[0.0, 0.0, 2.0, 0.0], [0.0, 0.0, 5.0, 0.0]], 0.05);
    if stage == 1 {
        return args![this, node].to_vec();
    }

    e.call(0x00e2_2050, &args![this, node]);

    engine(e);
    let (this, node, _, _queries) =
        collide_fixture(e, vec![[0.0, 0.0, 2.0, 0.0], [0.0, 0.0, -2.0, 0.0]], 0.2);
    args![this, node].to_vec()
}

fn prepare_hkgp_mesh_collide_shape_triangle_add_leaf_replaces_a_very_negative_margin(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let (this, node, _, _) = collide_fixture(e, vec![[0.0, 0.0, -10.0, 0.0]], 0.05);
    e.mem.set_f32(this + 4, 2000.0);
    args![this, node].to_vec()
}

fn prepare_mesh_check_consistency_finds_each_inconsistency(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let _ = install_hk_map(e);

    let (mesh, _) = octahedron(e);
    if stage == 0 {
        return args![mesh, 1u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 1u8]);

    e.mem.set_u32(mesh + 0x18, 7);
    if stage == 1 {
        return args![mesh, 1u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 1u8]);
    if stage == 2 {
        return args![mesh, 0u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 0u8]);

    let vertices = |e: &mut Engine, mesh: u32| -> [u32; 4] {
        [
            add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]),
            add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]),
            add_vertex(e, mesh, [0.0, 1.0, 0.0, 1.0]),
            add_vertex(e, mesh, [0.0, -1.0, 0.0, 1.0]),
        ]
    };

    let mesh = new_mesh(e);
    let [a, b, _, _] = vertices(e, mesh);
    let foreign = e.mem.alloc(0x50);
    add_triangle(e, mesh, a, b, foreign);
    if stage == 3 {
        return args![mesh, 0u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 0u8]);

    let mesh = new_mesh(e);
    let [a, b, _, _] = vertices(e, mesh);
    add_triangle(e, mesh, a, a, b);
    if stage == 4 {
        return args![mesh, 0u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 0u8]);

    let mesh = new_mesh(e);
    let [a, b, c, _] = vertices(e, mesh);
    let triangle = add_triangle(e, mesh, a, b, c);
    e.mem.set_u32(triangle + 0x14, triangle + 1);
    if stage == 5 {
        return args![mesh, 0u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 0u8]);

    let mesh = new_mesh(e);
    let [a, b, c, _] = vertices(e, mesh);
    let triangle = add_triangle(e, mesh, a, b, c);
    let stranger = e.mem.alloc(0x50);
    e.mem.set_u32(triangle + 0x14, stranger);
    if stage == 6 {
        return args![mesh, 0u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 0u8]);

    let mesh = new_mesh(e);
    let [a, b, c, d] = vertices(e, mesh);
    let first = add_triangle(e, mesh, a, b, c);
    let second = add_triangle(e, mesh, b, c, d);
    e.mem.set_u32(first + 0x14, second);
    e.mem.set_u32(second + 0x14, first);
    if stage == 7 {
        return args![mesh, 0u8].to_vec();
    }

    e.call(0x00e2_30f0, &args![mesh, 0u8]);

    let mesh = new_mesh(e);
    let [a, b, c, _] = vertices(e, mesh);
    let first = add_triangle(e, mesh, a, b, c);
    let second = add_triangle(e, mesh, b, a, c);
    e.mem.set_u32(first + 0x14, second);
    e.mem.set_u32(second + 0x14, first);
    args![mesh, 0u8].to_vec()
}

fn prepare_substitute_vertex_replaces_a_vertex_joins_the_new_edges_and_releases_it(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let (mesh, vertices, triangles) = pooled_mesh(
        e,
        &[
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
        ],
        &[[0, 1, 2], [1, 0, 3]],
    );
    let (_a, _b, c, duplicate) = (vertices[0], vertices[1], vertices[2], vertices[3]);
    let (_x, _y) = (triangles[0], triangles[1]);
    args![mesh, duplicate, c].to_vec()
}

fn prepare_fit_plane_searches_the_best_plane_over_seven_refinements(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_vector_math(e);
    e.mem.set_f64(0x0102_90b0, 0.25);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f32(0x0104_da48, 1.0e9);
    e.mem.set_f32(0x0104_a494, 0.5);
    e.mem.set_f32(0x0106_c2e0, 0.5);

    let plane_vector = e.mem.alloc(0x10);
    put_vec(e, plane_vector, [0.0, 1.0, 0.0, 0.0]);
    e.register_double(HULL_PLANE_VECTOR, move |_, _| Ret {
        eax: plane_vector,
        ..Ret::default()
    });
    e.register_double(SQUARE_TO_DIRECTION, |e, a| {
        let point = vec_at(e, a[0]);
        put_vec(e, a[1], [point[0], point[1], 0.0, 0.0]);
        Ret::default()
    });

    e.register_double(0x00e1_3210, |e, a| {
        let point = vec_at(e, a[1]);
        e.mem.set_f32(a[2] + 0x40, point[0]);
        Ret::default()
    });
    let mesh = new_mesh(e);
    e.mem.set_u32(mesh + 0xe4, 0x1234);
    add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
    let out = e.mem.alloc(0x10);
    args![mesh, out].to_vec()
}

fn prepare_mesh_normalize_centres_and_scales_the_mesh(e: &mut Engine) -> Vec<u32> {
    engine(e);

    install_translation_only(e);
    let mesh = new_mesh(e);
    let _ = add_vertex(e, mesh, [3.0, 2.0, 1.0, 1.0]);
    let _ = add_vertex(e, mesh, [-1.0, -2.0, -3.0, 1.0]);
    let _ = install_hull(e, mesh);
    let centre = e.mem.alloc(0x10);
    let extent = e.mem.alloc(0x10);
    args![mesh, centre, extent, 2.0f32].to_vec()
}

fn prepare_mesh_normalize_leaves_an_empty_mesh_alone(e: &mut Engine) -> Vec<u32> {
    engine(e);
    install_translation_only(e);
    let mesh = new_mesh(e);
    let centre = e.mem.alloc(0x10);
    let extent = e.mem.alloc(0x10);
    put_vec(e, centre, [9.0; 4]);
    args![mesh, centre, extent, 3.0f32].to_vec()
}

fn prepare_mesh_set_plane_gives_the_unit_normal_and_offset(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x104, 1.0e-6);
    e.mem.set_f32(mesh + 0x108, 1.0e-3);
    let (a, b, c, out) = plane_inputs(e);

    e.mem.set_f32(a + 8, 2.0);
    e.mem.set_f32(b + 8, 2.0);
    e.mem.set_f32(c + 8, 2.0);
    args![mesh, a, b, c, out, 1u32].to_vec()
}

fn prepare_mesh_set_plane_scales_the_normal_to_unit_length(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x104, 1.0e-6);
    e.mem.set_f32(mesh + 0x108, 1.0e-3);
    let (a, b, c, out) = plane_inputs(e);
    put_vec(e, b, [4.0, 0.0, 0.0, 0.0]);
    put_vec(e, c, [0.0, 2.0, 0.0, 0.0]);
    args![mesh, a, b, c, out, 0u32].to_vec()
}

fn prepare_mesh_set_plane_reports_a_degenerate_triangle_when_checking(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x104, 1.0e-6);
    e.mem.set_f32(mesh + 0x108, 1.0e-3);
    let (a, b, c, out) = plane_inputs(e);
    put_vec(e, b, [0.0, 0.0, 0.0, 0.0]);
    if stage == 0 {
        return args![mesh, a, b, c, out, 1u32].to_vec();
    }

    let _ = e.call(0x00e1_1710, &args![mesh, a, b, c, out, 1u32]).u8();

    e.mem.set_u8(mesh + 0x100, 0);
    args![mesh, a, b, c, out, 0u32].to_vec()
}

fn prepare_mesh_set_plane_unordered_tolerances_never_report(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x104, f32::NAN);
    e.mem.set_f32(mesh + 0x108, f32::NAN);
    let (a, b, c, out) = plane_inputs(e);
    put_vec(e, b, [0.0, 0.0, 0.0, 0.0]);
    args![mesh, a, b, c, out, 1u32].to_vec()
}

fn prepare_mesh_set_plane_reports_a_short_normal(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let mesh = new_mesh(e);
    e.mem.set_f32(mesh + 0x104, 1.0e-12);
    e.mem.set_f32(mesh + 0x108, 1.0);
    let (a, b, c, out) = plane_inputs(e);

    put_vec(e, b, [0.5, 0.0, 0.0, 0.0]);
    put_vec(e, c, [0.0, 0.5, 0.0, 0.0]);
    args![mesh, a, b, c, out, 1u32].to_vec()
}

fn prepare_mesh_append_copies_the_vertices_and_triangles_with_their_links(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let _ = install_hk_map(e);
    let other = new_mesh(e);
    let a = add_vertex(e, other, [1.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, other, [2.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, other, [3.0, 0.0, 0.0, 1.0]);
    let first = add_triangle(e, other, a, b, c);
    let second = add_triangle(e, other, c, b, a);
    e.mem.set_u32(first + 0x14, second);
    e.mem.set_u32(second + 0x14, first);
    put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 5.0]);
    e.mem.set_u32(first + 0x30, 7);
    let this = new_mesh(e);
    args![this, other].to_vec()
}

fn prepare_label_regions_labels_the_regions_between_marked_edges(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    let (triangulator, _, t0, t1) = square_triangulation(e);
    e.mem.set_u16(t0 + 0x20, 0x0008);
    if stage == 0 {
        return args![triangulator].to_vec();
    }

    e.call(0x00e2_4b70, &args![triangulator]);

    e.mem.set_u16(t0 + 0x20, 0);
    e.mem.set_u16(t1 + 0x20, 1);
    args![triangulator].to_vec()
}

fn prepare_collapse_edge_collapses_an_edge_and_removes_the_two_triangles(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);

    let positions = [
        [0.0, 0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0, 1.0],
        [0.0, -1.0, 0.0, 1.0],
        [-1.0, 0.0, 0.0, 1.0],
    ];
    let corners = [[0usize, 1, 2], [1, 0, 3], [0, 2, 4]];
    let build = |e: &mut Engine| {
        let (mesh, vertices, triangles) = pooled_mesh(e, &positions, &corners);
        let (t, u, v) = (triangles[0], triangles[1], triangles[2]);
        e.mem.set_u32(t + 0x14, u);
        e.mem.set_u32(u + 0x14, t);
        e.mem.set_u32(t + 0x1c, v);
        e.mem.set_u32(v + 0x14, t + 2);
        (mesh, vertices, triangles)
    };
    let (mesh, _vertices, triangles) = build(e);
    let (t, _v) = (triangles[0], triangles[2]);
    if stage == 0 {
        return args![mesh, t, 0u32, 0u8].to_vec();
    }

    e.call(0x00e1_5ab0, &args![mesh, t, 0u32, 0u8]);

    let (mesh, _, triangles) = build(e);
    args![mesh, triangles[0], 0u32, 1u8].to_vec()
}

fn prepare_triangulator_reset_makes_the_starting_rectangle(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let log = install_heap(e);
    let triangulator = new_triangulator(e);

    let mut corners = Vec::new();
    let mut vertex = e.mem.u32(triangulator + 0x1c);
    while vertex != 0 {
        corners.push((e.mem.u32(vertex + 8), e.mem.u32(vertex + 0xc)));
        vertex = e.mem.u32(vertex);
    }
    corners.sort_unstable();

    let list = triangulator_triangles(&e, triangulator);

    let (second, first) = (list[0], list[1]);

    assert_links_symmetric(&e, &[first, second]);

    let edge = e.mem.alloc(8);
    e.mem.set_u32(edge, first);
    let words = e.mem.alloc(8);
    let data = e.mem.alloc(8);
    e.mem.set_u32(words, data);
    e.mem.set_u32(words + 4, 0);
    if stage == 0 {
        return args![triangulator, edge, words].to_vec();
    }

    e.call(0x00e2_5cd0, &args![triangulator, edge, words]);
    let _ = e.mem.u32(triangulator + 0x24c);

    log.borrow_mut().clear();
    args![triangulator, 0u8].to_vec()
}

fn prepare_mesh_append_to_geometry_appends_positions_and_vertex_indices(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_heap(e);
    install_hk_map(e);
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [3.0, 0.0, 0.0, 1.0]);
    let triangle = add_triangle(e, mesh, a, b, c);
    e.mem.set_u32(triangle + 0x38, 7);

    let geometry = e.mem.alloc(0x18);
    let old = e.mem.alloc(0x20);
    e.mem.set_u32(geometry, old);
    e.mem.set_u32(geometry + 4, 2);
    e.mem.set_u32(geometry + 8, 2);
    e.mem.set_u32(geometry + 0x14, 0x8000_0000);
    if stage == 0 {
        return args![mesh, geometry, 0u8].to_vec();
    }

    e.call(0x00e1_26c0, &args![mesh, geometry, 0u8]);

    let _ = e.mem.u32(geometry);

    let triangles = e.mem.u32(geometry + 0xc);
    let _words: Vec<u32> = (0..4).map(|word| e.mem.u32(triangles + 4 * word)).collect();

    let flipped = e.mem.alloc(0x18);
    e.mem.set_u32(flipped + 8, 0x8000_0000);
    e.mem.set_u32(flipped + 0x14, 0x8000_0000);
    if stage == 1 {
        return args![mesh, flipped, 1u8].to_vec();
    }

    e.call(0x00e1_26c0, &args![mesh, flipped, 1u8]);
    let triangles = e.mem.u32(flipped + 0xc);
    let _words: Vec<u32> = (0..4).map(|word| e.mem.u32(triangles + 4 * word)).collect();

    let empty = new_mesh(e);
    let untouched = e.mem.alloc(0x18);
    args![empty, untouched, 0u8].to_vec()
}

fn prepare_mesh_clone_copies_the_mesh_with_its_links(e: &mut Engine) -> Vec<u32> {
    engine(e);
    let _ = install_heap(e);
    let _ = install_hk_map(e);
    e.register_double(0x00d9_c110, |_, _| Ret::default());
    e.register_double(CRT_SQRT, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32)).sqrt(),
        ..Ret::default()
    });
    let source = new_mesh(e);
    e.mem.set_u32(source + 0x38, 0x1234);
    let a = add_vertex(e, source, [1.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, source, [2.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, source, [3.0, 0.0, 0.0, 1.0]);
    let first = add_triangle(e, source, a, b, c);
    let second = add_triangle(e, source, c, b, a);
    e.mem.set_u32(first + 0x14, second);
    e.mem.set_u32(second + 0x14, first);
    put_vec(e, first + 0x20, [0.0, 0.0, 1.0, 5.0]);
    args![source].to_vec()
}

fn prepare_weighted_vertex_normals_adds_angle_weighted_planes_into_unit_vertex_normals(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    install_vector_math(e);
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 1.0, 0.0, 1.0]);
    let lonely = add_vertex(e, mesh, [5.0, 5.0, 5.0, 1.0]);
    let good = add_triangle(e, mesh, a, b, c);
    put_vec(e, good + 0x20, [0.0, 0.0, 1.0, 0.0]);

    let bad = add_triangle(e, mesh, a, b, lonely);
    put_vec(e, bad + 0x20, [0.0, 0.0, 2.0, 0.0]);
    for vertex in [a, b, c, lonely] {
        put_vec(e, vertex + 0x20, [9.0, 9.0, 9.0, 9.0]);
    }
    args![mesh].to_vec()
}

fn prepare_mesh_internals_create_ring_walks_the_boundary_loop(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let log = install_heap(e);
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [1.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 1.0, 0.0, 1.0]);
    let triangle = add_triangle(e, mesh, a, b, c);
    if stage == 0 {
        return args![triangle, 0u32].to_vec();
    }

    let ring = e.call(0x00e2_48b0, &args![triangle, 0u32]).u32();

    let data = e.mem.u32(ring);
    let _entries: Vec<(u32, u32)> = (0..3)
        .map(|index| {
            (
                e.mem.u32(data + 0x40 * index),
                e.mem.u32(data + 0x40 * index + 4),
            )
        })
        .collect();

    let other = add_triangle(e, mesh, b, a, c);
    e.mem.set_u32(triangle + 0x14, other);
    if stage == 1 {
        return args![triangle, 0u32].to_vec();
    }

    e.call(0x00e2_48b0, &args![triangle, 0u32]);

    e.mem.set_u32(other + 0x14, triangle);
    if stage == 2 {
        return args![triangle, 1u32].to_vec();
    }

    let _ = e.call(0x00e2_48b0, &args![triangle, 1u32]).u32();

    let degenerate = add_triangle(e, mesh, a, a, c);
    log.borrow_mut().clear();
    args![degenerate, 0u32].to_vec()
}

fn prepare_mesh_rebuild_triangles_tree_builds_the_tree_from_padded_boxes(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);

    install_heap(e);
    install_vector_math(e);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_6408, 0.01);
    e.register_double(TREE_CLEAR, |_, _| Ret::default());

    e.register_double(CALC_AABB_OF_POINTERS, |e, a| {
        let points: Vec<[f32; 4]> = (0..a[1])
            .map(|index| vec_at(e, e.mem.u32(a[0] + 4 * index)))
            .collect();
        let lane = |f: fn(f32, f32) -> f32, lane: usize| {
            points
                .iter()
                .map(|point| point[lane])
                .fold(points[0][lane], f)
        };
        let low: [f32; 4] = std::array::from_fn(|index| lane(f32::min, index));
        let high: [f32; 4] = std::array::from_fn(|index| lane(f32::max, index));
        put_vec(e, a[2], low);
        put_vec(e, a[2] + 0x10, high);
        Ret::default()
    });

    e.register_double(TREE_BUILD, |e, a| {
        let (remap, count) = (a[4], a[3]);
        let table = e.mem.alloc(4 * count.max(1));
        for index in 0..count {
            e.mem.set_u32(table + 4 * index, 100 + index);
        }
        e.mem.set_u32(remap, table);
        e.mem.set_u32(remap + 4, count);
        Ret::default()
    });
    let mesh = new_mesh(e);
    let a = add_vertex(e, mesh, [0.0, 0.0, 0.0, 1.0]);
    let b = add_vertex(e, mesh, [2.0, 0.0, 0.0, 1.0]);
    let c = add_vertex(e, mesh, [0.0, 2.0, 0.0, 1.0]);
    let flat = add_triangle(e, mesh, a, b, c);
    put_vec(e, flat + 0x20, [0.0, 0.0, 1.0, 0.0]);
    let skipped = add_triangle(e, mesh, a, b, c);
    put_vec(e, skipped + 0x20, [0.0, 0.0, 3.0, 0.0]);
    args![mesh].to_vec()
}

#[test]
fn mesh_allocate_vertex_block() {
    Diff::new(entry!(0x00e2_3530, mesh_pools::allocate_vertex_block(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_hkgp_abstract_mesh_reset_releases_both_pools(e, 0),
            1 => prepare_hkgp_abstract_mesh_reset_releases_both_pools(e, 1),
            2 => prepare_pool_allocator_release_moves_the_last_block_into_the_freed_slot(e, 0),
            3 => prepare_pool_allocator_release_moves_the_last_block_into_the_freed_slot(e, 1),
            4 => prepare_pool_allocator_release_reports_an_element_outside_every_block(e, 0),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_allocate_triangle_block() {
    Diff::new(entry!(0x00e2_35d0, mesh_pools::allocate_triangle_block(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| {
            prepare_release_triangle_empties_the_element_array_and_releases_the_element(e, 0)
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_allocate_corner_block() {
    Diff::new(entry!(0x00e2_3670, mesh_pools::allocate_corner_block(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_hkgp_abstract_mesh_reset_releases_the_vertex_and_triangle_pools(e, 0))
        .run()
        .assert_same();
}

#[test]
fn mesh_allocate_link_block() {
    Diff::new(entry!(0x00e2_3710, mesh_pools::allocate_link_block(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_hkgp_abstract_mesh_reset_releases_the_vertex_and_triangle_pools(e, 1))
        .run()
        .assert_same();
}

#[test]
fn mesh_release_pool_element() {
    Diff::new(entry!(
        0x00e2_2f90,
        mesh_pools::release_pool_element(Ptr, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_pool_allocator_release_moves_the_last_block_into_the_freed_slot(e, 2),
        1 => prepare_pool_allocator_release_reports_an_element_outside_every_block(e, 1),
        2 => prepare_pool_allocator_release_frees_the_block_with_its_last_element(e, 2),
        3 => prepare_pool_allocator_release_frees_the_block_with_its_last_element(e, 3),
        4 => prepare_pool_allocator_release_frees_the_block_with_its_last_element(e, 4),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_add_vertex_copy() {
    Diff::new(entry!(0x00e2_4140, mesh_pools::add_vertex_copy(Ptr, Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_2ec0, 0x00e2_3530])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_pool_allocator_release_frees_the_block_with_its_last_element(e, 0),
            1 => prepare_pool_allocator_release_frees_the_block_with_its_last_element(e, 1),
            2 => prepare_add_vertex_copy_adds_a_copy_of_a_vertex_to_the_pool(e, 0),
            3 => prepare_add_vertex_copy_adds_a_copy_of_a_vertex_to_the_pool(e, 1),
            4 => {
                prepare_add_vertex_copy_makes_a_new_block_when_the_first_one_has_no_free_element(e)
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_add_triangle_copy() {
    Diff::new(entry!(0x00e2_41a0, mesh_pools::add_triangle_copy(Ptr, Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_2f20, 0x00e2_3530])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_add_triangle_copy_adds_a_copy_of_a_triangle_to_the_pool(e),
            1 => prepare_split_triangle_at_vertex_splits_a_triangle_into_three(e, 0),
            2 => {
                prepare_split_triangle_at_vertex_without_neighbours_only_links_the_three_triangles(
                    e, 0,
                )
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_add_link_copy() {
    Diff::new(entry!(0x00e2_4850, mesh_pools::add_link_copy(Ptr, Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_3080, 0x00e2_3710])
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_add_link_copy_adds_a_copy_of_a_0x24_byte_element_to_the_pool(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_set_vertex_channel() {
    Diff::new(entry!(
        0x00e1_1d80,
        mesh_pools::set_vertex_channel(Ptr, u32, f32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_set_vertex_channel_stores_a_float_in_one_slot_of_every_vertex(e, 0),
        1 => prepare_set_vertex_channel_stores_a_float_in_one_slot_of_every_vertex(e, 1),
        2 => prepare_set_vertex_channel_stores_a_float_in_one_slot_of_every_vertex(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_flip_until_stable() {
    Diff::new(entry!(0x00e2_4fa0, mesh_pools::flip_until_stable(Ptr)))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_flip_until_stable_flips_edges_until_the_triangulation_is_stable(e, 0),
            1 => prepare_flip_until_stable_flips_edges_until_the_triangulation_is_stable(e, 1),
            2 => prepare_flip_until_stable_flips_edges_until_the_triangulation_is_stable(e, 2),
            3 => prepare_flip_until_stable_flips_edges_until_the_triangulation_is_stable(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_initialize_mesh_record() {
    Diff::new(entry!(0x00e2_2ca0, mesh_pools::initialize_mesh_record(Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => {
                prepare_initialize_mesh_record_initialises_the_record_and_its_static_pair_once(e, 0)
            }
            1 => {
                prepare_initialize_mesh_record_initialises_the_record_and_its_static_pair_once(e, 1)
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_release_triangle() {
    Diff::new(entry!(0x00e2_4e40, mesh_pools::release_triangle(Ptr, u32)))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_release_triangle_empties_the_element_array_and_releases_the_element(e, 1),
            1 => prepare_release_triangle_empties_the_element_array_and_releases_the_element(e, 2),
            2 => prepare_release_triangle_empties_the_element_array_and_releases_the_element(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_remove_triangle_pair() {
    Diff::new(
        entry!(0x00e1_2e10, mesh_pools::remove_triangle_pair(Ptr, u32, u32, u32, u32) -> bool),
    )
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_2f90])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_remove_triangle_pair_removes_two_triangles_and_joins_their_neighbours(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_apply_edge_records() {
    Diff::new(entry!(
        0x00e2_5fb0,
        mesh_pools::apply_edge_records(Ptr, u32, u32, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_apply_edge_records_runs_the_apply_step_for_each_flagged_record(e),
        1 => prepare_apply_edge_records_skips_unflagged_records_and_stops_at_an_unset_neighbour(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_triangle_edge_from_vertex() {
    Diff::new(entry!(
        0x00e1_22d0,
        mesh_pools::triangle_edge_from_vertex(Ptr, Ptr, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_triangle_edge_from_vertex_finds_the_edge_between_two_vertices(e, 0),
        1 => prepare_triangle_edge_from_vertex_finds_the_edge_between_two_vertices(e, 1),
        2 => prepare_triangle_edge_from_vertex_finds_the_edge_between_two_vertices(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hkgp_mesh_prism_shape_get_bounding_box() {
    Diff::new(
        entry!(0x00e2_27f0, mesh_pools::hkgp_mesh_prism_shape_get_bounding_box(Ptr, Ptr) -> Ptr),
    )
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_hkgp_mesh_prism_shape_get_bounding_box_boxes_the_six_points(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_vertex_bounds() {
    Diff::new(entry!(0x00e1_1530, mesh_pools::vertex_bounds(Ptr, Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_vertex_bounds_gives_the_bounding_box_of_the_vertices(e),
            1 => prepare_vertex_bounds_answers_its_out_box(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_add_corner_copy() {
    Diff::new(entry!(0x00e2_47c0, mesh_pools::add_corner_copy(Ptr, Ptr)))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_3670])
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_add_corner_copy_adds_a_copy_of_a_0x14_byte_element_to_the_pool(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_flip_queued_edges() {
    Diff::new(entry!(0x00e2_5570, mesh_pools::flip_queued_edges(Ptr)))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_flip_queued_edges_flips_the_edges_of_the_queue(e, 0),
            1 => prepare_flip_queued_edges_flips_the_edges_of_the_queue(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_read_edge_record() {
    Diff::new(entry!(
        0x00e2_7ae0,
        mesh_pools::read_edge_record(Ptr, u32, u32, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_3900, 0x00e2_3a60])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_read_edge_record_reads_the_table_values_of_an_edge_and_its_neighbour(e),
        1 => prepare_read_edge_record_stops_at_an_unset_neighbour_and_skips_missing_values(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_corner_at_vertex() {
    Diff::new(entry!(0x00e2_3df0, mesh_pools::corner_at_vertex(Ptr, Ptr, u32, u32, u32) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_corner_at_vertex_finds_the_corner_of_a_vertex(e, 0),
            1 => prepare_corner_at_vertex_finds_the_corner_of_a_vertex(e, 1),
            2 => prepare_corner_at_vertex_finds_the_corner_of_a_vertex(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_edge_between_grid_points() {
    Diff::new(entry!(0x00e2_4aa0, mesh_pools::edge_between_grid_points(Ptr, Ptr, i32, i32, i32, i32) -> Ptr))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00e2_3df0, 0x00e2_4200, 0x00e2_4650])

       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_edge_between_grid_points_finds_the_edge_between_two_grid_points(e, 0),
1=>prepare_edge_between_grid_points_finds_the_edge_between_two_grid_points(e, 1),
2=>prepare_edge_between_grid_points_finds_the_edge_between_two_grid_points(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_collect_triangles() {
    Diff::new(entry!(
        0x00e1_2890,
        mesh_pools::collect_triangles(Ptr, Ptr, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collect_triangles_collects_and_sorts_the_triangles(e, 0),
        1 => prepare_collect_triangles_collects_and_sorts_the_triangles(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_extreme_vertex() {
    Diff::new(entry!(0x00e1_1570, mesh_pools::extreme_vertex(Ptr, Ptr, Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_extreme_vertex_finds_the_vertex_furthest_along_the_direction(e),
            1 => prepare_extreme_vertex_keeps_the_head_copy_when_nothing_is_better(e, 0),
            2 => prepare_extreme_vertex_keeps_the_head_copy_when_nothing_is_better(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_vertex_center() {
    Diff::new(entry!(0x00e1_1670, mesh_pools::vertex_center(Ptr, Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_vertex_center_averages_the_vertex_positions(e),
            1 => prepare_vertex_center_without_vertices_uses_the_hull_or_the_zero_vector(e, 0),
            2 => prepare_vertex_center_without_vertices_uses_the_hull_or_the_zero_vector(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_hkgp_mesh_triangle_shape_get_supporting_vertex() {
    Diff::new(entry!(
        0x00e2_1ed0,
        mesh_pools::hkgp_mesh_triangle_shape_get_supporting_vertex(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_hkgp_mesh_triangle_shape_get_supporting_vertex_unordered_dots_pick_vertex_2(e)
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_convex_overlap_impl_distance() {
    Diff::new(
        entry!(0x00e2_2de0, mesh_pools::convex_overlap_impl_distance(u32, u32, u32, u8) -> f32),
    )
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_convex_overlap_impl_distance_has_the_exes_frame(e),
        1 => prepare_convex_overlap_impl_distance_builds_the_bridge_shape_and_reads_the_distance(
            e, 0,
        ),
        2 => prepare_convex_overlap_impl_distance_builds_the_bridge_shape_and_reads_the_distance(
            e, 1,
        ),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_remove_triangle() {
    Diff::new(entry!(0x00e1_3f10, mesh_pools::remove_triangle(Ptr, u32)))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_2f90])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_remove_triangle_unlinks_and_releases_a_triangle(e, 0),
            1 => prepare_remove_triangle_unlinks_and_releases_a_triangle(e, 1),
            2 => prepare_remove_triangle_unlinks_and_releases_a_triangle(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_hkgp_mesh_prism_shape_get_supporting_vertex() {
    Diff::new(entry!(
        0x00e2_26b0,
        mesh_pools::hkgp_mesh_prism_shape_get_supporting_vertex(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hkgp_mesh_prism_shape_get_supporting_vertex_picks_the_extreme_of_six_points(
            e, 0,
        ),
        1 => prepare_hkgp_mesh_prism_shape_get_supporting_vertex_picks_the_extreme_of_six_points(
            e, 1,
        ),
        2 => prepare_hkgp_mesh_prism_shape_get_supporting_vertex_picks_the_extreme_of_six_points(
            e, 2,
        ),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hkgp_mesh_prism_policy_add_hit() {
    Diff::new(
        entry!(0x00e2_2580, mesh_pools::hkgp_mesh_prism_policy_add_hit(Ptr, Ptr, Ptr) -> bool),
    )
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hkgp_mesh_prism_policy_add_hit_returns_true_for_prisms_sharing_a_vertex(e),
        1 => prepare_hkgp_mesh_prism_policy_add_hit_asks_the_overlap_check_for_other_prisms(e, 0),
        2 => prepare_hkgp_mesh_prism_policy_add_hit_asks_the_overlap_check_for_other_prisms(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_delete_edge_record_array() {
    Diff::new(entry!(0x00e2_5f00, mesh_pools::delete_edge_record_array(Ptr, u8) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_delete_edge_record_array_empties_the_nested_arrays(e, 0),
            1 => prepare_delete_edge_record_array_empties_the_nested_arrays(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_locate_grid_point() {
    Diff::new(entry!(0x00e2_4200, mesh_pools::locate_grid_point(Ptr, Ptr, i32, i32) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_locate_grid_point_locates_a_grid_point_in_the_triangulation(e),
            1 => prepare_locate_grid_point_answers_its_out_record(e),
            2 => prepare_triangulator_insert_point_respects_marked_edges(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_classify_vertices() {
    Diff::new(entry!(0x00e1_1990, mesh_pools::classify_vertices(Ptr, Ptr, u32) -> u32))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_classify_vertices_classifies_the_vertices_against_a_plane(e),
            1 => prepare_classify_vertices_reports_one_side_at_a_time(e, 0),
            2 => prepare_classify_vertices_reports_one_side_at_a_time(e, 1),
            3 => prepare_classify_vertices_reports_one_side_at_a_time(e, 2),
            4 => prepare_classify_vertices_reports_one_side_at_a_time(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_corner_determinant() {
    Diff::new(entry!(0x00e1_3870, mesh_pools::corner_determinant(Ptr, u32) -> f32))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_corner_determinant_takes_the_determinant_of_the_edge_vectors(e, 0),
            1 => prepare_corner_determinant_takes_the_determinant_of_the_edge_vectors(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_lookup_edge() {
    Diff::new(entry!(0x00e2_3900, mesh_pools::lookup_edge(Ptr, Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_lookup_edge_finds_the_value_stored_for_an_edge(e, 0),
            1 => prepare_lookup_edge_finds_the_value_stored_for_an_edge(e, 1),
            2 => prepare_lookup_edge_matches_both_vertices_of_the_key(e, 0),
            3 => prepare_lookup_edge_matches_both_vertices_of_the_key(e, 1),
            4 => prepare_append_edge_words_adds_words_to_the_list_kept_for_an_edge(e, 1),
            5 => prepare_append_edge_words_adds_words_to_the_list_kept_for_an_edge(e, 3),
            6 => prepare_append_edge_words_adds_words_to_the_list_kept_for_an_edge(e, 5),
            7 => prepare_erase_table_edge_takes_an_edge_out_of_the_table(e, 2),
            8 => prepare_erase_table_edge_takes_an_edge_out_of_the_table(e, 3),
            9 => prepare_triangulator_insert_edge_inserts_a_constraint_edge(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_edge_from_vertex() {
    Diff::new(entry!(
        0x00e2_4650,
        mesh_pools::edge_from_vertex(Ptr, Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_3df0])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_edge_from_vertex_turns_around_a_vertex_to_the_edge_towards_another(e, 0),
        1 => prepare_edge_from_vertex_turns_around_a_vertex_to_the_edge_towards_another(e, 1),
        2 => prepare_edge_from_vertex_turns_around_a_vertex_to_the_edge_towards_another(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_hkgp_mesh_constructor() {
    Diff::new(entry!(0x00e1_b750, mesh_pools::hkgp_mesh_constructor(Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e1_57f0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_hkgp_mesh_constructor_sets_up_the_empty_mesh(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_sort_triangles() {
    Diff::new(entry!(
        0x00e2_2a50,
        mesh_pools::sort_triangles(u32, i32, i32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sort_triangles_sorts_the_triangles_by_decreasing_area(e, 0),
        1 => prepare_sort_triangles_sorts_the_triangles_by_decreasing_area(e, 1),
        2 => prepare_sort_triangles_sorts_the_triangles_by_decreasing_area(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_split_triangle_at_vertex() {
    Diff::new(entry!(0x00e1_9200, mesh_pools::split_triangle_at_vertex(Ptr, u32, Ptr, u32) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00e2_2ec0,
            0x00e2_2f20,
            0x00e2_3530,
            0x00e2_4140,
            0x00e2_41a0,
        ])
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_split_triangle_at_vertex_splits_a_triangle_into_three(e, 1),
            1 => {
                prepare_split_triangle_at_vertex_without_neighbours_only_links_the_three_triangles(
                    e, 1,
                )
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_sort_by_decreasing_area() {
    Diff::new(entry!(
        0x00e1_2360,
        mesh_pools::sort_by_decreasing_area(Ptr, f32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sort_by_decreasing_area_sorts_the_triangles_by_decreasing_area(e, 0),
        1 => prepare_sort_by_decreasing_area_sorts_the_triangles_by_decreasing_area(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_enumerate_triangle_overlaps() {
    Diff::new(entry!(
        0x00e1_5220,
        mesh_pools::mesh_enumerate_triangle_overlaps(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mesh_enumerate_triangle_overlaps_collects_the_triangles_that_overlap(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_remove_orphan_vertices() {
    Diff::new(entry!(0x00e1_4a90, mesh_pools::mesh_remove_orphan_vertices(Ptr) -> u32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_2f90])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_remove_orphan_vertices_removes_vertices_no_triangle_uses(e, 0),
            1 => prepare_mesh_remove_orphan_vertices_removes_vertices_no_triangle_uses(e, 1),
            2 => {
                prepare_mesh_remove_orphan_vertices_unlinks_an_orphan_in_the_middle_and_at_the_tail(
                    e, 0,
                )
            }
            3 => {
                prepare_mesh_remove_orphan_vertices_unlinks_an_orphan_in_the_middle_and_at_the_tail(
                    e, 1,
                )
            }
            4 => {
                prepare_mesh_remove_orphan_vertices_unlinks_an_orphan_in_the_middle_and_at_the_tail(
                    e, 2,
                )
            }
            5 => {
                prepare_mesh_remove_orphan_vertices_unlinks_an_orphan_in_the_middle_and_at_the_tail(
                    e, 3,
                )
            }
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_rebuild_convex_hull() {
    Diff::new(entry!(0x00e1_3750, mesh_pools::mesh_rebuild_convex_hull(Ptr) -> bool))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e1_2640])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_rebuild_convex_hull_builds_a_hull_from_the_positions(e),
            1 => prepare_mesh_rebuild_convex_hull_deletes_a_hull_that_is_not_three_dimensional(e),
            2 => prepare_mesh_rebuild_convex_hull_does_nothing_for_three_vertices_or_fewer(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_sum_projected_distances() {
    Diff::new(entry!(0x00e1_4160, mesh_pools::sum_projected_distances(Ptr, Ptr, f32) -> f32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00e1_3660])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_sum_projected_distances_sums_the_distances_of_vertices_then_triangles(e),
1=>prepare_sum_projected_distances_stops_the_vertex_loop_at_the_limit_but_still_adds_one_triangle(e, 0),
2=>prepare_sum_projected_distances_stops_the_vertex_loop_at_the_limit_but_still_adds_one_triangle(e, 1),
3=>prepare_sum_projected_distances_stops_the_vertex_loop_at_the_limit_but_still_adds_one_triangle(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_move_toward_mesh() {
    Diff::new(entry!(0x00e1_44d0, mesh_pools::move_toward_mesh(Ptr, f32, Ptr, Ptr, i32) -> f32))
       .goes_by_address(MESH_CALLS)
       .translation_calls_plainly(&[0x00e1_3660])
       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_move_toward_mesh_moves_the_point_along_the_direction_by_the_clamped_distance(e, 0),
1=>prepare_move_toward_mesh_moves_the_point_along_the_direction_by_the_clamped_distance(e, 1),
2=>prepare_move_toward_mesh_moves_the_point_along_the_direction_by_the_clamped_distance(e, 2),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn mesh_hkgp_mesh_internals_ray_caster_add_leaf() {
    Diff::new(
        entry!(0x00e2_2320, mesh_pools::hkgp_mesh_internals_ray_caster_add_leaf(Ptr, Ptr) -> f32),
    )
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hkgp_mesh_internals_ray_caster_add_leaf_records_a_nearer_hit(e),
        1 => prepare_hkgp_mesh_internals_ray_caster_add_leaf_ignores_what_cannot_be_nearer(e, 0),
        2 => prepare_hkgp_mesh_internals_ray_caster_add_leaf_ignores_what_cannot_be_nearer(e, 1),
        3 => prepare_hkgp_mesh_internals_ray_caster_add_leaf_ignores_what_cannot_be_nearer(e, 2),
        4 => prepare_hkgp_mesh_internals_ray_caster_add_leaf_ignores_what_cannot_be_nearer(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_get_loop_surface_area() {
    Diff::new(entry!(0x00e1_53f0, mesh_pools::get_loop_surface_area(Ptr) -> f32))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_get_loop_surface_area_sums_the_extent_of_the_edge_positions(e, 0),
            1 => prepare_get_loop_surface_area_sums_the_extent_of_the_edge_positions(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_build_edge_table() {
    Diff::new(entry!(0x00e2_5ba0, mesh_pools::build_edge_table(Ptr)))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_build_edge_table_makes_the_edge_table_of_1031_buckets(e),
            1 => prepare_build_edge_table_leaves_the_pointer_zero_when_the_allocation_fails(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_flip_part_triangles() {
    Diff::new(entry!(
        0x00e1_50e0,
        mesh_pools::flip_part_triangles(Ptr, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_flip_part_triangles_flips_the_triangles_of_a_part(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_flood_fill_detached_parts() {
    Diff::new(entry!(0x00e1_2960, mesh_pools::mesh_flood_fill_detached_parts(Ptr) -> i32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_flood_fill_detached_parts_numbers_the_connected_parts(e, 0),
            1 => prepare_mesh_flood_fill_detached_parts_numbers_the_connected_parts(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_build_projection() {
    Diff::new(entry!(
        0x00e2_7b50,
        mesh_pools::build_projection(Ptr, Ptr, Ptr, f32, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00e2_3080,
        0x00e2_3670,
        0x00e2_3710,
        0x00e2_47c0,
        0x00e2_4850,
        0x00e2_5f00,
        0x00e2_75d0,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_build_projection_builds_the_transform_of_a_projection_and_resets(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_center_on_surface() {
    Diff::new(entry!(0x00e1_6e50, mesh_pools::center_on_surface(Ptr, f32, Ptr, i32) -> f32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e1_3660])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_center_on_surface_moves_the_point_to_the_mean_of_its_steps(e, 0),
            1 => prepare_center_on_surface_moves_the_point_to_the_mean_of_its_steps(e, 1),
            2 => prepare_center_on_surface_moves_the_point_to_the_mean_of_its_steps(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_cut_and_cap_parts() {
    Diff::new(
        entry!(0x00e1_f360, mesh_pools::cut_and_cap_parts(Ptr, Ptr, Ptr, Ptr, f32, f32) -> Ptr),
    )
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[
        0x00e1_2960,
        0x00e1_57f0,
        0x00e1_b750,
        0x00e1_b820,
        0x00e1_c5e0,
        0x00e1_de00,
        0x00e2_3530,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_cut_and_cap_ov2_gives_the_big_enough_parts_of_the_cut_clone(e, 0),
        1 => prepare_mesh_cut_and_cap_ov2_gives_the_big_enough_parts_of_the_cut_clone(e, 1),
        2 => prepare_mesh_cut_and_cap_ov2_gives_the_big_enough_parts_of_the_cut_clone(e, 2),
        3 => prepare_mesh_cut_and_cap_ov2_gives_the_big_enough_parts_of_the_cut_clone(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_validate_edges() {
    Diff::new(entry!(0x00e1_55b0, mesh_pools::validate_edges(Ptr, i32) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_validate_edges_checks_that_every_record_triangle_is_covered(e, 0),
            1 => prepare_validate_edges_checks_that_every_record_triangle_is_covered(e, 1),
            2 => prepare_validate_edges_checks_that_every_record_triangle_is_covered(e, 2),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_join_free_edges() {
    Diff::new(entry!(0x00e1_24d0, mesh_pools::join_free_edges(Ptr, Ptr)))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_join_free_edges_links_opposite_edges_and_drops_both_pairs(e, 0),
            1 => prepare_join_free_edges_links_opposite_edges_and_drops_both_pairs(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_erase_table_edge() {
    Diff::new(entry!(0x00e2_7450, mesh_pools::erase_table_edge(Ptr, Ptr)))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_4e40])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_erase_table_edge_takes_an_edge_out_of_the_table(e, 0),
            1 => prepare_erase_table_edge_takes_an_edge_out_of_the_table(e, 1),
            2 => prepare_erase_table_edge_takes_an_edge_out_of_the_table(e, 4),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_hkgp_mesh_collide_shape_triangle_add_leaf() {
    Diff::new(
        entry!(0x00e2_2050, mesh_pools::hkgp_mesh_collide_shape_triangle_add_leaf(Ptr, Ptr) -> f32),
    )
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_hkgp_mesh_collide_shape_triangle_add_leaf_flags_a_collision(e),
        1 => {
            prepare_hkgp_mesh_collide_shape_triangle_add_leaf_gives_1_when_the_shape_is_clear(e, 0)
        }
        2 => {
            prepare_hkgp_mesh_collide_shape_triangle_add_leaf_gives_1_when_the_shape_is_clear(e, 1)
        }
        3 => {
            prepare_hkgp_mesh_collide_shape_triangle_add_leaf_gives_1_when_the_shape_is_clear(e, 2)
        }
        4 => prepare_hkgp_mesh_collide_shape_triangle_add_leaf_replaces_a_very_negative_margin(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_check_consistency() {
    Diff::new(entry!(0x00e2_30f0, mesh_pools::mesh_check_consistency(Ptr, u8) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 0),
            1 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 1),
            2 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 2),
            3 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 3),
            4 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 4),
            5 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 5),
            6 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 6),
            7 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 7),
            8 => prepare_mesh_check_consistency_finds_each_inconsistency(e, 8),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_substitute_vertex() {
    Diff::new(entry!(
        0x00e1_2bc0,
        mesh_pools::substitute_vertex(Ptr, u32, u32)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_2f90])
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_substitute_vertex_replaces_a_vertex_joins_the_new_edges_and_releases_it(e)
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_fit_plane() {
    Diff::new(entry!(0x00e1_42d0, mesh_pools::fit_plane(Ptr, Ptr) -> f32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e1_3660, 0x00e1_4160])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_fit_plane_searches_the_best_plane_over_seven_refinements(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_normalize() {
    Diff::new(entry!(0x00e1_3fa0, mesh_pools::mesh_normalize(Ptr, Ptr, Ptr, f32) -> f32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00e1_1a60,
            0x00e1_1b00,
            0x00e1_1ca0,
            0x00e1_2640,
            0x00e1_3750,
        ])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_normalize_centres_and_scales_the_mesh(e),
            1 => prepare_mesh_normalize_leaves_an_empty_mesh_alone(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_set_plane() {
    Diff::new(entry!(0x00e1_1710, mesh_pools::mesh_set_plane(Ptr, Ptr, Ptr, Ptr, Ptr, u8) -> u8))
        .goes_by_address(MESH_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_set_plane_gives_the_unit_normal_and_offset(e),
            1 => prepare_mesh_set_plane_scales_the_normal_to_unit_length(e),
            2 => prepare_mesh_set_plane_reports_a_degenerate_triangle_when_checking(e, 0),
            3 => prepare_mesh_set_plane_reports_a_degenerate_triangle_when_checking(e, 1),
            4 => prepare_mesh_set_plane_unordered_tolerances_never_report(e),
            5 => prepare_mesh_set_plane_reports_a_short_normal(e),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_append() {
    Diff::new(entry!(0x00e1_92c0, mesh_pools::mesh_append(Ptr, Ptr)))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_3530])
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_mesh_append_copies_the_vertices_and_triangles_with_their_links(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_label_regions() {
    Diff::new(entry!(0x00e2_4b70, mesh_pools::label_regions(Ptr) -> i32))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e2_4200])
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_label_regions_labels_the_regions_between_marked_edges(e, 0),
            1 => prepare_label_regions_labels_the_regions_between_marked_edges(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_collapse_edge() {
    Diff::new(entry!(
        0x00e1_5ab0,
        mesh_pools::collapse_edge(Ptr, u32, u32, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e1_1910, 0x00e2_2f90])
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_collapse_edge_collapses_an_edge_and_removes_the_two_triangles(e, 0),
        1 => prepare_collapse_edge_collapses_an_edge_and_removes_the_two_triangles(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_triangulator_reset() {
    Diff::new(entry!(0x00e2_75d0, mesh_pools::triangulator_reset(Ptr, u8)))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[
            0x00e2_3080,
            0x00e2_3670,
            0x00e2_3710,
            0x00e2_47c0,
            0x00e2_4850,
            0x00e2_5f00,
        ])
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_triangulator_reset_makes_the_starting_rectangle(e, 1))
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_append_to_geometry() {
    Diff::new(entry!(
        0x00e1_26c0,
        mesh_pools::mesh_append_to_geometry(Ptr, Ptr, u8)
    ))
    .goes_by_address(MESH_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_mesh_append_to_geometry_appends_positions_and_vertex_indices(e, 0),
        1 => prepare_mesh_append_to_geometry_appends_positions_and_vertex_indices(e, 1),
        2 => prepare_mesh_append_to_geometry_appends_positions_and_vertex_indices(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_clone() {
    Diff::new(entry!(0x00e1_c5e0, mesh_pools::mesh_clone(Ptr) -> Ptr))
        .goes_by_address(MESH_CALLS)
        .translation_calls_plainly(&[0x00e1_57f0, 0x00e1_b750, 0x00e2_3530])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_mesh_clone_copies_the_mesh_with_its_links(e))
        .run()
        .assert_same();
}

#[test]
fn mesh_weighted_vertex_normals() {
    Diff::new(entry!(
        0x00e1_1e10,
        mesh_pools::weighted_vertex_normals(Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_weighted_vertex_normals_adds_angle_weighted_planes_into_unit_vertex_normals(e)
    })
    .run()
    .assert_same();
}

#[test]
fn mesh_mesh_internals_create_ring() {
    Diff::new(entry!(0x00e2_48b0, mesh_pools::mesh_internals_create_ring(u32, u32) -> u32))
        .goes_by_address(MESH_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_mesh_internals_create_ring_walks_the_boundary_loop(e, 0),
            1 => prepare_mesh_internals_create_ring_walks_the_boundary_loop(e, 1),
            2 => prepare_mesh_internals_create_ring_walks_the_boundary_loop(e, 2),
            3 => prepare_mesh_internals_create_ring_walks_the_boundary_loop(e, 3),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn mesh_mesh_rebuild_triangles_tree() {
    Diff::new(entry!(
        0x00e1_5e50,
        mesh_pools::mesh_rebuild_triangles_tree(Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_mesh_rebuild_triangles_tree_builds_the_tree_from_padded_boxes(e))
    .run()
    .assert_same();
}

#[test]
fn mesh_append_edge_words() {
    Diff::new(entry!(
        0x00e2_5cd0,
        mesh_pools::append_edge_words(Ptr, Ptr, Ptr)
    ))
    .goes_by_address(MESH_CALLS)
    .translation_calls_plainly(&[0x00e2_35d0, 0x00e2_5ba0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_append_edge_words_adds_words_to_the_list_kept_for_an_edge(e, 0),
        1 => prepare_append_edge_words_adds_words_to_the_list_kept_for_an_edge(e, 2),
        2 => prepare_append_edge_words_adds_words_to_the_list_kept_for_an_edge(e, 4),
        3 => prepare_triangulator_reset_makes_the_starting_rectangle(e, 0),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}
